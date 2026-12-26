//! プレイヤーの年齢状態 (SetPCYoung / SetPCToddler / AgeRace / SetScale) の
//! エンジン側消費者 (シーム S17-3 の解消)。
//!
//! 原典では各スクリプト関数がプレイヤーシングルトンへ即時に作用する:
//! - SetPCYoung ハンドラ FUN_0052f5a0: 整数引数 != 0 を若年フラグとして設定。
//! - SetPCToddler ハンドラ FUN_0052f600: 幼児フラグを設定するセッター
//!   FUN_0076e040 は、フラグ変更時にアニメーションリセットを伴う。
//! - AgeRace 本体 FUN_0052f3b0: 種族フォームの年齢連鎖 (年長 = ONAM、
//!   年少 = YNAM) を引数の段数だけ辿り、連鎖の終端でクランプしてから
//!   種族を設定し、アクターをリフレッシュする (FUN_00729880)。
//! - SetScale はアクターのスケールになり、モデルのワールド変換と
//!   GetScale (FUN_004e6d80) に反映される。カメラ高 (cameraHeight) は
//!   ロード済みモデルの Camera1st ノードのワールド Z であり
//!   (FUN_0076f560)、アクタールートのスケールを含むため、実効の
//!   目線の高さは バインド Z × scale になる。
//!
//! 本ポートでは VM が要求を記録し (fo3_script::PlayerAgeRequest)、
//! 本モジュールが毎フレームのアクター更新冒頭で適用する。種族の
//! 切替時は種族レコードからパーツ群を解決してモデルを組み立て直す。
//! 状態適用 (apply_player_age_state) とモデル再構築を分離してあり、
//! 前者は GPU なしで検証できる。
//!
//! 実スクリプト根拠 (Fallout3.esm 実測): CG00 ステージ 100 の
//! `SetPCYoung 1`、CG01 ステージ 0 の `player.setscale .4`、
//! ステージ 5 の `SetPCToddler 1` + `SetPCYoung 1`、ステージ 100 の
//! `player.setscale 1` + `SetPCToddler 0`、CG02 ステージ 100 の
//! `player.AgeRace 1`。種族連鎖の実測: Caucasian (0x00000019) の
//! 年少リンクは CaucasianChild (0x000042C2)、その年長リンクは
//! Caucasian に戻る。

use fo3_esm::{EsmMasterContext, FormId};
use fo3_script::PlayerAgeRequest;

use crate::frame::FrameSeams;
use crate::GameState;

/// プレイヤーベース NPC の FormID (基本種族の初期化元)。
const PLAYER_BASE_NPC_FORM_ID: u32 = 0x00000007;
/// プレイヤー参照の FormID (SetScale が VM ローカルへ書くキーの対象)。
const PLAYER_REF_FORM_ID: u32 = 0x00000014;

/// 種族の年少リンク (RACE の YNAM) を返す。
pub fn younger_race(master: &EsmMasterContext, race: FormId) -> Option<FormId> {
    master.race_map.get(&race).and_then(|r| r.younger_race)
}

/// 種族の年長リンク (RACE の ONAM) を返す。
pub fn older_race(master: &EsmMasterContext, race: FormId) -> Option<FormId> {
    master.race_map.get(&race).and_then(|r| r.older_race)
}

/// 年齢連鎖を steps 段辿る (正 = 年長方向、負 = 年少方向)。
///
/// 原典 FUN_0052f3b0 と同じく、連鎖の終端 (リンク無し) でクランプする。
pub fn walk_age_chain(master: &EsmMasterContext, from: FormId, steps: i32) -> FormId {
    let mut current = from;
    let mut remaining = steps;
    while remaining > 0 {
        match older_race(master, current) {
            Some(next) => current = next,
            None => break,
        }
        remaining -= 1;
    }
    while remaining < 0 {
        match younger_race(master, current) {
            Some(next) => current = next,
            None => break,
        }
        remaining += 1;
    }
    current
}

/// 実効種族: 若年フラグが立ち年少リンクが存在すればその種族、
/// それ以外は基本種族。
pub fn effective_race_for(master: &EsmMasterContext, base: FormId, young: bool) -> FormId {
    if young {
        younger_race(master, base).unwrap_or(base)
    } else {
        base
    }
}

/// 種族の身長係数 (ベースフォーム係数) を返す。
///
/// 原典の実効スケールは Ref::FUN_004e6d80 が「REFR スケール ×
/// ベースフォーム係数」で、NPC の係数はフォーム保持値
/// (NpcForm::FUN_00944300) である。その源は種族 DATA の性別身長
/// 倍率でしかあり得ない: 実 Fallout3.esm 全 30 種族の実測では
/// 成人種族が全て 1.0、Child 系種族が全て 0.8 で、NPC レコード側に
/// 個体差を与える欄 (NAM6/NAM7) は大半の NPC で 0.0 のため係数の
/// 源にはならない。種族レコードが無い・DATA が無い場合は 1.0。
pub fn race_height_factor(master: &EsmMasterContext, race: FormId, is_female: bool) -> f32 {
    match master.race_map.get(&race).and_then(|r| r.data) {
        Some(data) => {
            if is_female {
                data.female_height
            } else {
                data.male_height
            }
        }
        None => 1.0,
    }
}

/// 指定種族でプレイヤーの三人称モデルを構成するパーツ NIF パスを解決する。
///
/// 頭部部位は種族レコードの部位リスト (race_head_part_models)、髪は
/// 種族の既定髪 (DNAM → HAIR レコードのモデル) から解決する
/// (CG00/CG01 の実スクリプトは SetPCYoung と対で "; default hair" と
/// 明記し、種族切替時に既定髪へ戻す原典仕様を示す)。
///
/// 胴体と手は、実効種族が基本種族と異なる上半身モデルを体部部位
/// (NAM1 以降、INDX 0) に持つ場合は種族レコードの体部部位から
/// 解決する。実測 (Fallout3.esm): CaucasianChild (0x000042C2) の
/// 体部 INDX 0 は `Characters\_Male\ChildUpperBody.NIF` (女は
/// ChildFemaleUpperBody.NIF) で、成人 Caucasian の UpperBody.nif
/// とは別モデルであり、手 (INDX 1/2) は成人と共通の
/// LeftHand/RightHand を指す。旧実装は年齢状態でも成人男性の
/// Vault 101 ジャンプスーツ (outfit.nif) を固定で使っていたため、
/// 幼児の体が成人体型の衣装メッシュになっていた
/// (TODDLER-CONTROLLER-REPORT)。実効種族 = 基本種族の場合
/// (成人の再構築) は従来どおり衣装側の固定ジャンプスーツを使う
/// (胴体の衣装は装備システム側の管轄という現行の割り切り)。
/// 種族レコードが無い場合は None。
pub fn resolve_player_third_person_parts(
    master: &EsmMasterContext,
    race_id: FormId,
    is_female: bool,
    base_race: Option<FormId>,
) -> Option<Vec<String>> {
    let race = master.race_map.get(&race_id)?;
    // 体部部位 (INDX 0 = 上半身、1 = 左手、2 = 右手) のモデル。
    let body_model = |r: &fo3_esm::RaceRecord, index: u32| -> Option<String> {
        let list = if is_female {
            &r.body_parts.female
        } else {
            &r.body_parts.male
        };
        list.iter()
            .find(|e| e.index == index)
            .and_then(|e| e.model.clone())
    };
    let upper = body_model(race, 0);
    let base_upper = base_race
        .and_then(|id| master.race_map.get(&id))
        .and_then(|r| body_model(r, 0));
    // 実効種族が基本種族と異なる上半身を持つ場合のみ種族体部を使う。
    let use_race_body = match (&upper, &base_upper) {
        (Some(u), Some(b)) => u != b,
        _ => false,
    };
    let mut parts = Vec::new();
    let (right_hand, left_hand) = if use_race_body {
        parts.push(format!("meshes\\{}", upper.as_deref().unwrap_or("")));
        // 手は種族の体部部位 (INDX 1 = 左手、2 = 右手) から。
        // 引けない場合は従来の固定手へフォールバックする。
        let sex_dir = if is_female { "female" } else { "" };
        let left = body_model(race, 1)
            .map(|m| format!("meshes\\{}", m))
            .unwrap_or_else(|| {
                format!("meshes\\characters\\_male\\{}lefthand.nif", sex_dir)
            });
        let right = body_model(race, 2)
            .map(|m| format!("meshes\\{}", m))
            .unwrap_or_else(|| {
                format!("meshes\\characters\\_male\\{}righthand.nif", sex_dir)
            });
        (right, left)
    } else {
        parts.push("meshes\\armor\\vaultsuit\\m\\outfit.nif".to_string());
        if is_female {
            (
                "meshes\\characters\\_male\\femalerighthand.nif".to_string(),
                "meshes\\characters\\_male\\femalelefthand.nif".to_string(),
            )
        } else {
            (
                "meshes\\characters\\_male\\righthand.nif".to_string(),
                "meshes\\characters\\_male\\lefthand.nif".to_string(),
            )
        }
    };
    // 髪: 種族の既定髪 (DNAM は [男, 女] の順)。解決できない場合は
    // 現行の組み立てと同じ既定の髪へフォールバックする。
    let hair_index = if is_female { 1 } else { 0 };
    let hair_path = race
        .default_hair
        .and_then(|ids| ids.get(hair_index).copied())
        .and_then(|id| master.hair_map.get(&id))
        .map(|hair| format!("meshes\\{}", hair.model))
        .unwrap_or_else(|| "meshes\\characters\\hair\\hairwastelandm.nif".to_string());
    parts.push(hair_path);
    parts.extend(crate::types::race_head_part_models(race, is_female));
    parts.push(right_hand);
    parts.push(left_hand);
    Some(parts)
}

/// 指定種族でプレイヤーの一人称モデルのパーツ NIF パスを解決する。
///
/// 原典の一人称モデルは一人称スケルトンへ Biped の付属物を付けた
/// ものであり (モデル再構築 FUN_0076f560 が一人称ノードと Biped を
/// 生成する)、付属物は種族の体部部位と装備中の防具モデルで決まる。
/// 一人称スケルトン自体は形状を持たない (Meshes.bsa 実測:
/// NiTriShape 0 件) ため、腕の見た目は胴体パーツ側の Arms 形状が
/// 担う。出荷データに一人称専用の腕/衣装ファイルは存在しない
/// (候補列にあった 1stpersonarms.nif / 1stpersonoutfit.nif は
/// BSA 内に実在せず、常時読み込み失敗だった — 実測)。
///
/// 解決規則 (三人称側 resolve_player_third_person_parts と対称):
/// - 胴体: 装備中の防具モデルがあればそれ (FO3 では同一モデルが
///   一人称にも付属する)。無ければ、実効種族が基本種族と異なる
///   上半身を持つ形態 (幼児・子供) では種族の体部 (INDX 0)、
///   成人形態では従来の Vault スーツ衣装列。
/// - 手: 種族体部を使う形態では種族の INDX 1/2、それ以外は
///   性別別の成人の手。
///
/// 旧実装の一人称組み立ては形態・装備によらず成人 Vault スーツ
/// 衣装 (outfit.nif、胴体と Pip-Boy を含む) を固定で付けていた
/// ため、無装備の幼児でも一人称視点に成人の体と Pip-Boy が
/// 見えていた (BABY-FORM-REPORT 項目 1)。
pub fn resolve_player_first_person_parts(
    master: &EsmMasterContext,
    race_id: FormId,
    is_female: bool,
    base_race: Option<FormId>,
    equipped_outfit: Option<&str>,
) -> Vec<String> {
    let body_model = |r: &fo3_esm::RaceRecord, index: u32| -> Option<String> {
        let list = if is_female {
            &r.body_parts.female
        } else {
            &r.body_parts.male
        };
        list.iter()
            .find(|e| e.index == index)
            .and_then(|e| e.model.clone())
    };
    let race = master.race_map.get(&race_id);
    let upper = race.and_then(|r| body_model(r, 0));
    let base_upper = base_race
        .and_then(|id| master.race_map.get(&id))
        .and_then(|r| body_model(r, 0));
    // 三人称側と同じ規則: 実効種族が基本種族と異なる上半身を
    // 持つ場合のみ種族体部を使う。
    let use_race_body = match (&upper, &base_upper) {
        (Some(u), Some(b)) => u != b,
        _ => false,
    };
    let sex_dir = if is_female { "female" } else { "" };
    let (right, left) = if use_race_body {
        let race = race.expect("use_race_body は種族レコードの存在を含む");
        let left = body_model(race, 1)
            .map(|m| format!("meshes\\{}", m))
            .unwrap_or_else(|| {
                format!("meshes\\characters\\_male\\{}lefthand.nif", sex_dir)
            });
        let right = body_model(race, 2)
            .map(|m| format!("meshes\\{}", m))
            .unwrap_or_else(|| {
                format!("meshes\\characters\\_male\\{}righthand.nif", sex_dir)
            });
        (right, left)
    } else if is_female {
        (
            "meshes\\characters\\_male\\femalerighthand.nif".to_string(),
            "meshes\\characters\\_male\\femalelefthand.nif".to_string(),
        )
    } else {
        (
            "meshes\\characters\\_male\\righthand.nif".to_string(),
            "meshes\\characters\\_male\\lefthand.nif".to_string(),
        )
    };
    let mut parts = Vec::new();
    match equipped_outfit {
        Some(outfit) => parts.push(outfit.to_string()),
        // 幼児・子供形態で無装備の一人称は手のみ（上半身 NIF を入れると
        // 裸の胴体が視界下に表示され続けてしまうため除外）。
        None if use_race_body => {}
        None => {
            parts.push("meshes\\armor\\vaultsuit\\m\\1stpersonoutfit.nif".to_string());
            parts.push("meshes\\armor\\vaultsuit\\m\\outfit.nif".to_string());
        }
    }
    parts.push(right);
    parts.push(left);
    parts
}

impl GameState {
    /// 年齢状態リクエストと SetScale を適用し (状態のみ)、実効種族が
    /// 変わった場合は新しい実効種族を返す。
    fn apply_player_age_state(&mut self) -> Option<FormId> {
        // アクター不在のフレームで要求を drain すると、年齢状態の変更が
        // 無言で失われる (遷移時の状態消失と同型の欠陥)。アクターが
        // 居ることを確認してから要求を取り出す。
        if self.player.player_actor.is_none() {
            return None;
        }
        let requests: Vec<PlayerAgeRequest> = self.vm.player_age_requests.drain(..).collect();
        let scale_now = self
            .vm
            .locals
            .get(&format!("{:08X}.scale", PLAYER_REF_FORM_ID))
            .copied();
        let master = self.master_context.clone();
        let actor = self.player.player_actor.as_mut()?;

        // 基本種族の初期化 (プレイヤー NPC レコードの RACE 由来)。
        if actor.base_race.is_none() {
            if let Some(npc) = master.npc_map.get(&FormId(PLAYER_BASE_NPC_FORM_ID)) {
                actor.base_race = Some(npc.race);
                actor.effective_race = Some(npc.race);
            }
        }

        for request in requests {
            match request {
                PlayerAgeRequest::SetYoung(on) => {
                    actor.young = on;
                }
                PlayerAgeRequest::SetToddler(on) => {
                    if actor.toddler != on {
                        actor.toddler = on;
                        // 原典セッターの変更時アニメーションリセットに相当。
                        actor.state_machine.set_toddler(on);
                    }
                }
                PlayerAgeRequest::AgeRace(steps) => {
                    if let Some(base) = actor.base_race {
                        // AgeRace は実効種族から辿る (CG02 ステージ 100:
                        // 幼年 (実効 = 子供種族) から AgeRace 1 で成人へ戻る)。
                        let effective = effective_race_for(&master, base, actor.young);
                        actor.base_race = Some(walk_age_chain(&master, effective, steps));
                        actor.young = false;
                    }
                }
            }
        }

        // SetScale の適用: VM が対象 FormID のローカルへ記録した値を
        // アクターの REFR スケール係数へ写す (ポーリングは冪等)。
        // 比較は実効値ではなく係数側と行う (種族係数が 1.0 でない区間では
        // 実効値と比較すると毎フレーム再設定し続ける)。
        if let Some(scale) = scale_now {
            if (scale - actor.script_scale).abs() > f32::EPSILON {
                actor.set_scale(scale);
            }
        }

        let base = actor.base_race?;
        let effective = effective_race_for(&master, base, actor.young);
        // ベースフォーム係数を実効種族へ追随させる (FUN_004e6d80 の
        // 導管)。若年区間では実効種族 = 子供種族のため係数 0.8 になり、
        // 目線の高さは バインド Z × SetScale 係数 × 0.8 になる。
        let factor = race_height_factor(&master, effective, self.vm.player_is_female);
        if (factor - actor.race_scale).abs() > f32::EPSILON {
            actor.set_race_scale(factor);
        }
        if actor.effective_race != Some(effective) {
            actor.effective_race = Some(effective);
            return Some(effective);
        }
        None
    }

    /// プレイヤーモデルを新しい実効種族で組み立て直す。
    ///
    /// シーン側に cell_id を持たないアクターの除去 API が無いため、
    /// 旧アクターは全メッシュ不可視で引退させて残す (年齢切替は
    /// プレイ中最大で数回しか起きない)。再構築に失敗した場合は
    /// 旧モデルを維持する。
    fn rebuild_player_model(&mut self, seams: &mut FrameSeams, race: FormId) {
        let is_female = self.vm.player_is_female;
        let base_race = self
            .player
            .player_actor
            .as_ref()
            .and_then(|a| a.base_race);
        let parts =
            resolve_player_third_person_parts(&self.master_context, race, is_female, base_race);
        let first_parts = resolve_player_first_person_parts(
            &self.master_context,
            race,
            is_female,
            base_race,
            None,
        );
        let Some(old) = self.player.player_actor.as_ref() else {
            return;
        };
        let (pos, yaw, view_mode) = (old.position, old.yaw, old.view_mode);
        let built = match &parts {
            Some(parts) => crate::player_build::build_player_actor_with_form_parts(
                seams.device,
                seams.queue,
                seams.render_context.as_ref(),
                &mut self.vfs,
                seams.nif_cache,
                seams.texture_cache,
                &mut *seams.scene,
                pos,
                yaw,
                parts,
                &first_parts,
            ),
            None => crate::player_build::build_player_actor(
                seams.device,
                seams.queue,
                seams.render_context.as_ref(),
                &mut self.vfs,
                seams.nif_cache,
                seams.texture_cache,
                &mut *seams.scene,
                pos,
                yaw,
            ),
        };
        let Some(mut new_actor) = built else {
            eprintln!(
                "[PlayerAge] モデル再構築に失敗したため旧モデルを維持します (race={:08X})",
                race.0
            );
            return;
        };
        // 年齢状態とスケールの引き継ぎ (組立側は既定状態で生成される)。
        // 引き継ぎ規則は PlayerActor 側に集約する (S19-7)。
        if let Some(old) = self.player.player_actor.as_ref() {
            new_actor.inherit_age_state_from(old);
            old.retire(seams.scene.meshes_mut());
        }
        // RaceSexMenu で確定した目の色 (vm.player_face.eyes -> EYES ICON テクスチャ) を
        // 再構築されたプレイヤーの目メッシュへ永続適用する (03節 UM-12 是正)。
        if let Some(eye_tex_path) = self
            .vm
            .player_face
            .as_ref()
            .and_then(|f| f.eyes)
            .and_then(|id| self.master_context.eyes_map.get(&id))
            .and_then(|e| e.icon.as_deref())
            .filter(|s| !s.is_empty())
            .map(fo3_render::scene::mesh::normalize_texture_path)
        {
            let eye_opt = Some(eye_tex_path.clone());
            fo3_render::scene::mesh::ensure_texture_cached(
                &eye_opt,
                &mut self.vfs,
                seams.device,
                seams.queue,
                seams.texture_cache,
            );
            if let Some(eye_tex) = seams.texture_cache.get(&eye_tex_path) {
                let default_normal =
                    fo3_render::GpuTexture::create_default_normal(seams.device, seams.queue);
                let default_black =
                    fo3_render::GpuTexture::create_default_black(seams.device, seams.queue);
                let meshes = seams.scene.meshes_mut();
                for m in meshes.iter_mut() {
                    if m.name.to_ascii_lowercase().contains("eye") {
                        m.texture_bind_group =
                            seams.device.create_bind_group(&wgpu::BindGroupDescriptor {
                                label: Some("Player Eye Override BindGroup"),
                                layout: &seams.render_context.texture_bind_group_layout,
                                entries: &[
                                    wgpu::BindGroupEntry {
                                        binding: 0,
                                        resource: wgpu::BindingResource::TextureView(&eye_tex.view),
                                    },
                                    wgpu::BindGroupEntry {
                                        binding: 1,
                                        resource: wgpu::BindingResource::Sampler(&eye_tex.sampler),
                                    },
                                    wgpu::BindGroupEntry {
                                        binding: 2,
                                        resource: wgpu::BindingResource::TextureView(
                                            &default_normal.view,
                                        ),
                                    },
                                    wgpu::BindGroupEntry {
                                        binding: 3,
                                        resource: wgpu::BindingResource::TextureView(
                                            &default_black.view,
                                        ),
                                    },
                                ],
                            });
                    }
                }
            }
        }
        new_actor.set_view_mode(view_mode, seams.scene.meshes_mut());
        self.player.player_actor = Some(new_actor);
        println!(
            "[PlayerAge] プレイヤーモデルを再構築しました (race={:08X})",
            race.0
        );
    }

    /// フレーム冒頭の年齢状態適用 (update_actors から呼ばれる)。
    pub fn apply_player_age_requests(&mut self, seams: &mut FrameSeams) {
        if let Some(race) = self.apply_player_age_state() {
            self.rebuild_player_model(seams, race);
        }
        // 年齢フラグをロコモーションのセット選択へ同期する
        // (S-PLR-3)。再構築で作り直されたアクターにも同じ入口で
        // 反映され、構成が変わっていないフレームでは無コスト。
        if let Some(actor) = self.player.player_actor.as_mut() {
            actor.sync_locomotion_age(&mut self.vfs);
        }
    }
}

#[cfg(test)]
#[path = "player_age_test_support.rs"]
mod test_support;

#[cfg(test)]
#[path = "player_age_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "player_age_rebuild_tests.rs"]
mod rebuild_tests;
