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

/// 指定種族でプレイヤーの三人称モデルを構成するパーツ NIF パスを解決する。
///
/// 頭部部位は種族レコードの部位リスト (race_head_part_models)、髪は
/// 種族の既定髪 (DNAM → HAIR レコードのモデル) から解決する
/// (CG00/CG01 の実スクリプトは SetPCYoung と対で "; default hair" と
/// 明記し、種族切替時に既定髪へ戻す原典仕様を示す)。胴体の衣装は
/// 装備システム側の管轄のため、現行の組み立てと同じ固定の
/// Vault 101 ジャンプスーツを維持する。種族レコードが無い場合は None。
pub fn resolve_player_third_person_parts(
    master: &EsmMasterContext,
    race_id: FormId,
    is_female: bool,
) -> Option<Vec<String>> {
    let race = master.race_map.get(&race_id)?;
    let mut parts = vec!["meshes\\armor\\vaultsuit\\m\\outfit.nif".to_string()];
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
    let (right_hand, left_hand) = if is_female {
        (
            "meshes\\characters\\_male\\femalerighthand.nif",
            "meshes\\characters\\_male\\femalelefthand.nif",
        )
    } else {
        (
            "meshes\\characters\\_male\\righthand.nif",
            "meshes\\characters\\_male\\lefthand.nif",
        )
    };
    parts.push(right_hand.to_string());
    parts.push(left_hand.to_string());
    Some(parts)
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
        // アクターのスケールへ写す (ポーリングは冪等)。
        if let Some(scale) = scale_now {
            if (scale - actor.scale).abs() > f32::EPSILON {
                actor.set_scale(scale);
            }
        }

        let base = actor.base_race?;
        let effective = effective_race_for(&master, base, actor.young);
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
        let parts = resolve_player_third_person_parts(&self.master_context, race, is_female);
        let Some(old) = self.player.player_actor.as_ref() else {
            return;
        };
        let (pos, yaw, view_mode) = (old.position, old.yaw, old.view_mode);
        let built = match &parts {
            Some(parts) => crate::player_build::build_player_actor_with_parts(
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
        if let Some(old) = self.player.player_actor.as_ref() {
            new_actor.young = old.young;
            new_actor.toddler = old.toddler;
            new_actor.base_race = old.base_race;
            new_actor.effective_race = old.effective_race;
            let scale = old.scale;
            new_actor.set_scale(scale);
            if new_actor.toddler {
                new_actor.state_machine.set_toddler(true);
            }
            old.retire(seams.scene.meshes_mut());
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
