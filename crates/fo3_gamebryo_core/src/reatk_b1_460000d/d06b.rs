//! d06b: 0x00472310 の下書き。
//! 未同定の呼び出し先・全域値は named seam として差し込む。

// ---------- 0x00472310: アクター後片付け ----------

/// シーン情報。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SceneInfo {
    /// シーントークン。
    pub id: usize,
    /// フラグ（オフセット 0x100）。
    pub flags100: u32,
    /// 所有者（オフセット 0x18）。
    pub owner18: Option<usize>,
}

/// エントリ。
#[derive(Clone, Copy, Debug, Default)]
pub struct CleanEntry {
    /// キー。
    pub key: Option<usize>,
    /// シーン。
    pub scene: Option<SceneInfo>,
    /// モデル。
    pub model: Option<usize>,
}

/// プロセス情報。
#[derive(Clone, Copy, Debug, Default)]
pub struct ProcessInfo {
    /// オブジェクトトークン。
    pub id: usize,
    /// 仮想チェックの結果。
    pub check: bool,
    /// フィールド 0x60 の有無。
    pub field60: bool,
}

/// 後片付け対象の状態。
#[derive(Clone, Debug)]
pub struct CleanupState {
    /// シーン（オフセット 0x7C）。
    pub unk7c_scene: Option<SceneInfo>,
    /// エントリとして重なるキー（オフセット 0x7C の再解釈）。
    pub unk7c_entry_key: Option<usize>,
    /// エントリとして重なるモデル（オフセット 0x7C の再解釈）。
    pub unk7c_entry_model: Option<usize>,
    /// フィールド 0x30 の保持先（オフセット 0xA4 の先）。
    pub unka4_field30: Option<u32>,
    /// エントリ列（20件）。
    pub entries: Vec<CleanEntry>,
    /// シーン（オフセット 0x84）。
    pub unk84: Option<SceneInfo>,
    /// モデル（オフセット 0x80）。
    pub unk80_model: Option<usize>,
    /// プロセス（オフセット 0x2B0）。
    pub unk2b0: ProcessInfo,
    /// ルート（オフセット 0x00）。
    pub unk00_root: usize,
    /// 自身のトークン。
    pub self_token: usize,
}

impl Default for CleanupState {
    fn default() -> Self {
        Self {
            unk7c_scene: None,
            unk7c_entry_key: None,
            unk7c_entry_model: None,
            unka4_field30: None,
            entries: vec![CleanEntry::default(); 20],
            unk84: None,
            unk80_model: None,
            unk2b0: ProcessInfo::default(),
            unk00_root: 0,
            self_token: 0,
        }
    }
}

/// 0x00472310 が使う外部呼び出しの seam 群。
pub trait CleanupSeams {
    /// シーンの解放前処理。
    fn release_scene(&mut self, scene: usize);
    /// 新経路を使うかの判定。
    fn use_new_path(&mut self) -> bool;
    /// シーンの切り離し A。
    fn detach_scene_a(&mut self, scene: usize);
    /// シーンの切り離し（新経路）。
    fn detach_new(&mut self, scene: usize);
    /// モデルのパス取得。
    fn model_path(&mut self, model: Option<usize>) -> String;
    /// レジストリからの読み込み解除。
    fn registry_unload(&mut self, path: &str, a: bool, b: bool);
    /// シーンの切り離し B。
    fn detach_scene_b(&mut self, scene: usize);
    /// シングルトンからの登録解除。
    fn singleton_unregister(&mut self, scene: usize);
    /// 2引数の通知。
    fn notify_two(&mut self, scene: usize, a: i32, b: i32);
    /// 所有者への変更通知。
    fn on_changed(&mut self, owner: usize, scene: usize);
    /// プロセスのアクション。
    fn process_action(&mut self, process: usize, arg: i32);
    /// 特殊ノードの取得。
    fn special_node(&mut self, a: i32) -> usize;
    /// バックパックノードの検索。
    fn find_backpack(&mut self, root: usize) -> Option<SceneInfo>;
}

/// 0x00472310: フラグビットの消去、キー一致エントリの一括解放、
/// 保持シーンの解放、プロセスの後処理を順に行う。
/// 引数 global_flag は全域状態のフラグ（オフセット 0x5A9）。
pub fn cleanup_actor(
    state: &mut CleanupState,
    global_flag: bool,
    seams: &mut dyn CleanupSeams,
) {
    if let Some(scene) = state.unk7c_scene {
        if scene.flags100 & 0x10 != 0 {
            if let Some(v) = &mut state.unka4_field30 {
                *v &= !1;
            }
        }
    }
    let key = state.entries[5].key;
    if let Some(key) = key {
        for i in 0..20 {
            if state.entries[i].key == Some(key) {
                if let Some(scene) = state.entries[i].scene {
                    seams.release_scene(scene.id);
                    if !seams.use_new_path() {
                        seams.detach_scene_a(scene.id);
                    } else {
                        seams.detach_new(scene.id);
                    }
                    let path = seams.model_path(state.entries[i].model);
                    seams.registry_unload(&path, true, true);
                    state.entries[i].scene = None;
                }
                state.entries[i].key = None;
                state.entries[i].model = None;
            }
        }
    }
    if let Some(scene) = state.unk84 {
        seams.release_scene(scene.id);
        if !seams.use_new_path() {
            seams.detach_scene_b(scene.id);
            seams.singleton_unregister(scene.id);
            if let Some(owner) = scene.owner18 {
                seams.notify_two(scene.id, 1, 0);
                seams.on_changed(owner, scene.id);
            }
        } else {
            seams.detach_new(scene.id);
        }
        let path = seams.model_path(state.unk80_model);
        seams.registry_unload(&path, true, true);
        state.unk84 = None;
    }
    state.unk7c_entry_key = None;
    state.unk7c_entry_model = None;
    if state.unk2b0.check {
        if state.unk2b0.field60 && !global_flag && state.self_token != seams.special_node(1) {
            seams.process_action(state.unk2b0.id, 0);
        }
        if let Some(bp) = seams.find_backpack(state.unk00_root) {
            if let Some(owner) = bp.owner18 {
                seams.on_changed(owner, bp.id);
            }
        }
    }
}
