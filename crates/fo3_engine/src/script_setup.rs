//! セルスクリプト登録 (`GameState`)。
//!
//! セル内の配置オブジェクトにアタッチされたスクリプトを抽出し、
//! イベントディスパッチャーとスクリプト VM へ登録する。シーン内
//! アクター分は、殻が所有する `RenderScene` のアクター列を引数で
//! 受ける (描画側の所有物に中核が直接触れないための継ぎ目)。
//! Step 8 S8-6 で `fo3_viewer` の `app/state.rs` から移送。
//!
//! 参照元: Gamebryo 2.6 セル遷移 & `references/openmw/components/esm4/loadrefr.cpp`

use std::path::Path;

use fo3_esm::FormId;

use crate::GameState;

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
                for (_, refrs, _) in cells {
                    for refr in refrs {
                        if !refr.edid.is_empty() {
                            self.vm
                                .edid_map
                                .insert(refr.edid.to_ascii_uppercase(), refr.form_id);
                            self.vm
                                .edid_map
                                .insert(refr.edid.clone(), refr.form_id);
                        }
                        if let Some(scpt_id) = refr.script {
                            self.dispatcher.attach_script(refr.form_id, scpt_id);
                            self.vm.attached_scripts.insert(refr.form_id, scpt_id);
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
