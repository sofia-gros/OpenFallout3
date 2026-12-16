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
                        // 全配置をベース解決表へ登録する。有効な配置だけを
                        // 登録すると、初期無効の配置は Enable された後も
                        // Say の話者解決 (声種・GetIsID) で引けなくなる。
                        self.vm.refr_base_map.insert(refr.form_id, refr.base_object);
                        if let Some(scpt_id) = refr.script {
                            self.dispatcher.attach_script(refr.form_id, scpt_id);
                            self.vm.attached_scripts.insert(refr.form_id, scpt_id);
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
                                });
                            if let Some(script_id) = base_script {
                                self.dispatcher.attach_script(refr.form_id, script_id);
                                self.vm.attached_scripts.insert(refr.form_id, script_id);
                            }
                        }
                        // 初期無効状態を VM へ種付けする。disabled_objects は
                        // Enable / Disable の各実行経路が維持するが、レコード
                        // 由来の初期値はこれまで誰も入れていなかった。
                        if !refr_enabled_static(
                            refr.form_id.0,
                            &refr_index,
                            &mut enable_cache,
                            0,
                        ) {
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
            }
        }
    }
}
