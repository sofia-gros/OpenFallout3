//! セルスクリプト登録 (`GameState`)。
//!
//! セル内の配置オブジェクトにアタッチされたスクリプトを抽出し、
//! イベントディスパッチャーとスクリプト VM へ登録する。シーン内
//! アクター分は、殻が所有する `RenderScene` のアクター列を引数で
//! 受ける (描画側の所有物に中核が直接触れないための継ぎ目)。
//! Step 8 S8-6 で `fo3_viewer` の `app/state.rs` から移送。
//!
//! 参照元: Gamebryo 2.6 セル遷移 & `references/openmw/components/esm4/loadrefr.cpp`

use std::collections::HashMap;
use std::path::Path;

use fo3_esm::FormId;

use crate::interact::InteractableKind;
use crate::loader::ScriptRegistration;
use crate::GameState;

/// 配置の有効状態の静的評価。ローダー (loader/cell.rs の D-A4) と
/// 同じ規則: XESP (有効化親) を持つ配置は親の状態に従い (XESP
/// フラグ 0x01 で反転)、親が走査範囲に無い場合は有効として扱う。
/// XESP を持たない配置はレコードフラグ 0x800 (初期無効) で判定する。
/// スクリプト登録側は「無効でも存在する」配置を扱うため、描画・
/// 衝突の除外判定 (ローダー) とは別に初期無効の種付けに使う。
pub fn refr_enabled_static(
    form_id: u32,
    index: &HashMap<u32, &fo3_esm::RefrRecord>,
    cache: &mut HashMap<u32, bool>,
    depth: u32,
) -> bool {
    if let Some(&enabled) = cache.get(&form_id) {
        return enabled;
    }
    let Some(refr) = index.get(&form_id) else {
        return true;
    };
    let enabled = if let Some(xesp) = refr.enable_parent {
        if depth >= 16 {
            true
        } else {
            let parent_enabled = refr_enabled_static(xesp.parent.0, index, cache, depth + 1);
            if xesp.flags & 0x01 != 0 {
                !parent_enabled
            } else {
                parent_enabled
            }
        }
    } else {
        !refr.initially_disabled()
    };
    cache.insert(form_id, enabled);
    enabled
}

impl GameState {
    /// セル内の配置オブジェクトにアタッチされたスクリプトを抽出し、イベントディスパッチャーへ登録する。
    /// `cell_edid`: 現在ロード中のセルの EditorID (例: "Vault101Infirmary", "MegatonSaloon")
    /// `scene_actors`: 殻側シーンのアクター列 (ベーススクリプトのアタッチ対象)。
    /// 参照元: `AGENTS.md Rule 1` — ハードコード禁止 / `knowledge/new_game_and_quest_engine_architecture.md`
    pub fn setup_scripts_for_cell(
        &mut self,
        cell_edid: &str,
        scene_actors: &[fo3_render::RenderActorInstance],
    ) {
        // 0.0 常駐配置 (ヘッダーフラグ 0x400) の初期有効状態を
        // 種付けする (初回のみ、persistent_seed モジュール)。
        // 未ロードセルの常駐配置が「有効」と誤読されると、DLC
        // 開始クエスト群のゲートが開いてしまうため、セル側の
        // 登録に先立って全マスター横断で済ませる。
        self.seed_persistent_ref_states();

        // 0. クエスト EditorID -> FormID マップを VM へ登録
        for (edid, form_id) in &self.master_context.quest_edid_map {
            self.vm.edid_map.insert(edid.clone(), *form_id);
        }

        // メッセージ (MESG) と サウンド (SOUN) のマップを登録
        for (edid, form_id) in &self.master_context.mesg_edid_map {
            self.vm.edid_map.insert(edid.clone(), *form_id);
        }
        for (edid, form_id) in &self.master_context.soun_edid_map {
            self.vm.edid_map.insert(edid.clone(), *form_id);
        }

        // パッケージ (PACK) とアイドル (IDLE) の EDID も VM で解決できるようにする
        for (form_id, pack) in &self.master_context.pack_map {
            if let Some(edid) = &pack.editor_id {
                self.vm.edid_map.insert(edid.to_ascii_uppercase(), *form_id);
            }
        }
        for (form_id, idle) in &self.master_context.idle_map {
            if let Some(edid) = &idle.editor_id {
                self.vm.edid_map.insert(edid.to_ascii_uppercase(), *form_id);
            }
        }
        // 0.1 セル内の配置参照 (REFR / ACHR) の EditorID およびスクリプトを登録
        // 参照元: `references/openmw/components/esm4/loadrefr.cpp` — REFR スクリプトアタッチ
        let esm_path = Path::new(&self.data_dir).join("Fallout3.esm");
        if let Ok(mut reader) = fo3_esm::EsmReader::open(&esm_path) {
            if let Ok(Some(cells)) = reader.find_cell_and_neighbors(cell_edid, 0) {
                // 有効状態の静的評価用インデックス (ローダー D-A4 と同じ
                // 規則: レコードフラグ 0x800 と XESP 親チェーン)。
                let refr_index: std::collections::HashMap<u32, &fo3_esm::RefrRecord> = cells
                    .iter()
                    .flat_map(|(_, refrs, _)| refrs.iter().map(|r| (r.form_id.0, r)))
                    .collect();
                let mut enable_cache: std::collections::HashMap<u32, bool> =
                    std::collections::HashMap::new();
                for (_, refrs, _) in &cells {
                    for refr in refrs {
                        if !refr.edid.is_empty() {
                            self.vm
                                .edid_map
                                .insert(refr.edid.to_ascii_uppercase(), refr.form_id);
                            self.vm
                                .edid_map
                                .insert(refr.edid.clone(), refr.form_id);
                        }
                        // 登録済み判定はベース解決表への挿入前に取る
                        // (下記の初期無効の種付けガードで使う)。
                        let previously_registered =
                            self.vm.refr_base_map.contains_key(&refr.form_id);
                        // 全配置をベース解決表へ登録する。有効な配置だけを
                        // 登録すると、初期無効の配置は Enable された後も
                        // Say の話者解決 (声種・GetIsID) で引けなくなる。
                        self.vm.refr_base_map.insert(refr.form_id, refr.base_object);
                        // XESP (有効化親) の対応を VM へ登録する。
                        // 親への Enable / Disable が子へ連動する
                        // 実行時導出 (ScriptVm::sync_xesp_states)
                        // の入力になる。
                        if let Some(xesp) = refr.enable_parent {
                            self.vm.xesp_parents.insert(
                                refr.form_id,
                                (xesp.parent, xesp.flags & 0x01 != 0),
                            );
                        }
                        if let Some(scpt_id) = refr.script {
                            self.dispatcher.attach_script(refr.form_id, scpt_id);
                            self.vm.attached_scripts.insert(refr.form_id, scpt_id);
                            // トリガー体積 (XPRM) の台帳登録。侵入検出は
                            // 原典では物理ファントムが担うが、移植側には
                            // 存在しなかったため triggers が専任する。
                            self.register_trigger_volume(refr, scpt_id);
                        } else {
                            // 配置自身の SCRI が無い場合はベース側スクリプトを
                            // 有効状態によらずアタッチする。原典では配置の
                            // スクリプトはレコードとして存在し、初期無効でも
                            // Enable された瞬間から GameMode が走る (実測:
                            // CG01DadREF 0x0002EA4D はフラグ 0xC00 = 初期無効、
                            // ベース NPC の CG01DadSCRIPT が doTalk を読む。
                            // ステージ 5 が enable → set doTalk の順で書く
                            // 設計はこの意味論が前提)。本番ローダは無効な配置を
                            // interactables / シーンから除外するため、従来の
                            // 2 / 3 節の経路では彼のアタッチが永遠に起きず、
                            // CG01 が停止した (2026-12-16 実機実測)。
                            // 無効の間の実行抑止はディスパッチャ側の
                            // disabled_objects ゲートが担う。
                            let base_script = self
                                .master_context
                                .npc_map
                                .get(&refr.base_object)
                                .and_then(|npc| npc.script)
                                .or_else(|| {
                                    self.master_context
                                        .model_map
                                        .get(&refr.base_object)
                                        .and_then(|m| m.script)
                                })
                                .or_else(|| {
                                    // クリーチャーのベーススクリプトも
                                    // 対象 (model_map は CREA を含まない
                                    // ため、従来はラッドローチ等の
                                    // ベーススクリプトが一切アタッチ
                                    // されなかった。実測: CG02Radroach
                                    // の OnDeath が発火しなかった)。
                                    self.master_context
                                        .creature_map
                                        .get(&refr.base_object)
                                        .and_then(|c| c.script)
                                });
                            if let Some(script_id) = base_script {
                                self.dispatcher.attach_script(refr.form_id, script_id);
                                self.vm.attached_scripts.insert(refr.form_id, script_id);
                                self.register_trigger_volume(refr, script_id);
                            }
                        }
                        // 初期無効状態を VM へ種付けする。disabled_objects は
                        // Enable / Disable の各実行経路が維持するが、レコード
                        // 由来の初期値はこれまで誰も入れていなかった。
                        // 種付けは初回登録時のみ: セル再入場の再登録で静的
                        // 評価を再適用すると、実行時に Enable された状態が
                        // 初期無効へ巻き戻る (原典では配置の有効状態は
                        // オブジェクト状態として存続する。S19-6 往復で実測)。
                        if !previously_registered
                            && !refr_enabled_static(
                                refr.form_id.0,
                                &refr_index,
                                &mut enable_cache,
                                0,
                            )
                        {
                            self.vm.disabled_objects.insert(refr.form_id);
                        }
                        // 錠データ (XLOC) を VM へ登録する (Step 13)。
                        // 原典では錠は参照のロックエクストラとして存在し、
                        // GetLocked / GetLockLevel / Lock はその実体を読む。
                        if let Some(lock) = refr.lock {
                            self.vm.register_lock_data(
                                refr.form_id,
                                lock.lock_level,
                                lock.key,
                                lock.flags,
                            );
                        }
                        // リンク先参照 (XLKR) を VM へ登録する
                        // (GetLinkedRef 用、F-23)。
                        if let Some(linked) = refr.linked_ref {
                            self.vm.register_linked_ref(refr.form_id, linked);
                        }
                        // 所有情報 (XOWN / XRNK) を AI 管理へ登録する
                        // (NPC の所有ドア・派閥ドア開閉判定用)。
                        if let Some(owner) = refr.owner {
                            self.ai
                                .refr_owners
                                .insert(refr.form_id, (owner, refr.faction_rank.unwrap_or(0)));
                        }
                    }
                }
            }
        }

        // 1. master_context に存在する全スクリプトを dispatcher および VM に登録
        for scpt in self.master_context.script_map.values() {
            self.dispatcher.register_script(scpt.clone());
            self.vm.scripts.insert(scpt.form_id, scpt.clone());
        }

        // 2. セル内の配置オブジェクト (interactables / actors) のスクリプトをアタッチ
        for obj in &self.interactables {
            let obj_id = FormId(obj.form_id);
            let base_id = FormId(obj.base_id);
            self.vm.refr_base_map.insert(obj_id, base_id);

            if let Some(base_info) = self.master_context.model_map.get(&base_id) {
                if let Some(script_id) = base_info.script {
                    self.dispatcher.attach_script(obj_id, script_id);
                    self.vm.attached_scripts.insert(obj_id, script_id);
                }
            } else if let Some(npc) = self.master_context.npc_map.get(&base_id) {
                if let Some(script_id) = npc.script {
                    self.dispatcher.attach_script(obj_id, script_id);
                    self.vm.attached_scripts.insert(obj_id, script_id);
                }
            } else if let Some(crea) = self.master_context.creature_map.get(&base_id) {
                if let Some(script_id) = crea.script {
                    self.dispatcher.attach_script(obj_id, script_id);
                    self.vm.attached_scripts.insert(obj_id, script_id);
                }
            }
        }

        // シーン内のアクターに対してもベーススクリプトをアタッチ
        for actor in scene_actors {
            let obj_id = fo3_esm::FormId(actor.form_id);
            let base_id = fo3_esm::FormId(actor.base_id);
            self.vm.refr_base_map.insert(obj_id, base_id);

            if let Some(npc) = self.master_context.npc_map.get(&base_id) {
                if let Some(script_id) = npc.script {
                    self.dispatcher.attach_script(obj_id, script_id);
                    self.vm.attached_scripts.insert(obj_id, script_id);
                }
            } else if let Some(crea) = self.master_context.creature_map.get(&base_id) {
                if let Some(script_id) = crea.script {
                    self.dispatcher.attach_script(obj_id, script_id);
                    self.vm.attached_scripts.insert(obj_id, script_id);
                }
            }
        }
    }

    /// ロード結果の配置台帳へ初期ロード経路 (setup_scripts_for_cell の
    /// 0.1 節) と同じ登録規則を適用する (ストリーミングのマージ用)。
    ///
    /// 規則: 全配置を EDID 解決表とベース解決表へ登録し、配置自身の
    /// SCRI があればそれを、無ければベース側スクリプト (NPC → モデル
    /// の順) を有効状態によらずアタッチし、初期無効は
    /// `disabled_objects` へ種付けし、錠データ (XLOC) を登録する。
    /// ローダーは初期無効の配置を描画・物理・インタラクトから除外
    /// するため、従来のマージ (有効なアクター / interactables /
    /// SCRI のみ) では屋外の初期無効配置が Enable 後も走らなかった
    /// (S19-5)。
    pub fn apply_script_registrations(&mut self, registrations: &[ScriptRegistration]) {
        for reg in registrations {
            let obj_id = FormId(reg.refr_id);
            let base_id = FormId(reg.base_id);
            // 登録済み判定はベース解決表への挿入前に取る (種付けガード用)。
            let previously_registered = self.vm.refr_base_map.contains_key(&obj_id);
            if !reg.edid.is_empty() {
                self.vm.edid_map.insert(reg.edid.to_ascii_uppercase(), obj_id);
                self.vm.edid_map.insert(reg.edid.clone(), obj_id);
            }
            self.vm.refr_base_map.insert(obj_id, base_id);
            if let Some((parent, opposite)) = reg.enable_parent {
                self.vm
                    .xesp_parents
                    .insert(obj_id, (FormId(parent), opposite));
            }
            if let Some(scpt_id) = reg.script {
                let scpt_id = FormId(scpt_id);
                self.dispatcher.attach_script(obj_id, scpt_id);
                self.vm.attached_scripts.insert(obj_id, scpt_id);
            } else {
                let base_script = self
                    .master_context
                    .npc_map
                    .get(&base_id)
                    .and_then(|npc| npc.script)
                    .or_else(|| {
                        self.master_context
                            .model_map
                            .get(&base_id)
                            .and_then(|m| m.script)
                    })
                    .or_else(|| {
                        self.master_context
                            .creature_map
                            .get(&base_id)
                            .and_then(|c| c.script)
                    });
                if let Some(script_id) = base_script {
                    self.dispatcher.attach_script(obj_id, script_id);
                    self.vm.attached_scripts.insert(obj_id, script_id);
                }
            }
            // 種付けは初回登録時のみ (setup_scripts_for_cell 0.1 節と
            // 同じ規則: 再登録で実行時の Enable 状態を巻き戻さない)。
            if !previously_registered && !reg.enabled {
                self.vm.disabled_objects.insert(obj_id);
            }
            if let Some(lock) = &reg.lock {
                self.vm
                    .register_lock_data(obj_id, lock.lock_level, lock.key, lock.flags);
            }
            if let Some(linked) = reg.linked_ref {
                self.vm.register_linked_ref(obj_id, FormId(linked));
            }
            if let Some((owner, rank)) = reg.owner {
                self.ai.refr_owners.insert(obj_id, (FormId(owner), rank));
            }
        }
    }

    /// セル離脱時のスクリプト停止と AI 登録解除 (ドア遷移・世界再構築用)。
    ///
    /// 現在の世界に属する全配置 (refrs_by_cell 台帳とインタラクト
    /// 対象) と、引数で渡されたシーンアクターのスクリプトを停止し、
    /// シーンアクターの AI 登録を解除する。インスタンス状態は保持
    /// され、再入場時は setup_scripts_for_cell の attach が停止を
    /// 解除する (ストリーミングのアンロード
    /// `unload_streamed_cells` と同じ意味論: 原典ではアンロード
    /// されたセルのオブジェクトはスクリプト実行対象から外れる)。
    /// クエストオブジェクト等のセルに属さないアタッチは対象外で、
    /// 原典どおりセルを跨いで走り続ける。
    pub fn suspend_departed_cell_scripts(&mut self, scene_actor_ids: &[u32]) {
        let refr_ids: Vec<u32> = self
            .refrs_by_cell
            .values()
            .flat_map(|ids| ids.iter().copied())
            .collect();
        for id in refr_ids {
            self.dispatcher.suspend_script(FormId(id));
        }
        let interactable_ids: Vec<u32> =
            self.interactables.iter().map(|o| o.form_id).collect();
        for id in interactable_ids {
            self.dispatcher.suspend_script(FormId(id));
        }
        for &id in scene_actor_ids {
            self.dispatcher.suspend_script(FormId(id));
            self.ai.actors.remove(&FormId(id));
        }
    }

    /// 現在のインタラクト対象のうちアクター種別のものを AI へ登録する。
    /// 初期ロード (fo3_game app/init) とドア遷移・世界再構築で共用する
    /// 登録規則 (対象セルの NPC がパッケージ評価を受けるための前提)。
    pub fn register_interactable_actors_ai(&mut self) {
        let targets: Vec<(u32, u32)> = self
            .interactables
            .iter()
            .filter_map(|obj| match obj.kind {
                InteractableKind::Actor {
                    form_id,
                    base_form_id,
                    ..
                } => Some((form_id, base_form_id)),
                _ => None,
            })
            .collect();
        for (form_id, base_form_id) in targets {
            self.ai.register_actor(
                FormId(form_id),
                FormId(base_form_id),
                &self.master_context,
            );
        }
    }
}
