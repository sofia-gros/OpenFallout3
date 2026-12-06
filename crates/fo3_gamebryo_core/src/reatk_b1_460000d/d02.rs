//! d02: 0x00464330, 0x0046f470, 0x004613b0 の下書き。
//! 未同定の呼び出し先・全域値は named seam（トレイト／クロージャ／引数）として差し込む。
use std::collections::HashSet;

// ---------- 0x00464330: アニメーション読み込み ----------

/// ノード。local_rotate は 3x3 行列。
#[derive(Clone, Copy, Debug, Default)]
pub struct AnimNode {
    /// ノード識別トークン。
    pub id: usize,
    /// フラグ。
    pub flags: u32,
    /// ローカル回転行列。
    pub local_rotate: [[f32; 3]; 3],
}

/// 読み込まれたモデルの情報。
#[derive(Clone, Copy, Debug)]
pub struct ModelInfo {
    /// モデル識別トークン。
    pub id: usize,
    /// コントローラシーケンスを持つか。
    pub has_controller_sequence: bool,
}

/// ファイル名の単方向リスト（原典の連結リストに対応）。
pub struct FileList {
    /// 現在の項目。
    pub item: Option<String>,
    /// 後続ノード。
    pub next: Option<Box<FileList>>,
}

impl FileList {
    /// 先頭を取り除く: 後続があればその項目を引き上げ、なければ項目を空にする。
    pub fn remove_head(&mut self) {
        if let Some(mut node) = self.next.take() {
            self.next = node.next.take();
            self.item = node.item.take();
        } else {
            self.item = None;
        }
    }
}

/// アニメーション所有者の状態。
#[derive(Clone, Debug, Default)]
pub struct AnimationState {
    /// 接続先参照トークン。
    pub attached_reference: Option<usize>,
    /// ルートノード。
    pub root: Option<AnimNode>,
    /// オブジェクトノード。
    pub object_node: Option<AnimNode>,
    /// 名前引きで得たノード列（8枠）。
    pub nodes: [Option<usize>; 8],
    /// コントローラマネージャのトークン。
    pub controller_manager: Option<usize>,
    /// シーケンスマップを持つか。
    pub has_sequences: bool,
}

/// 0x00464330 が使う外部呼び出しの seam 群。
pub trait LoadAnimSeams {
    /// 名前でノードを探す（再帰フラグ付き）。
    fn find_node(&mut self, root: usize, name: &str, recursive: bool) -> Option<usize>;
    /// コントローラマネージャを生成する。
    fn make_manager(&mut self, root: usize, cumulative: bool) -> usize;
    /// キュー可否を返す。
    fn can_queue(&mut self) -> bool;
    /// モデルを読み込む。
    fn load_model(&mut self, file: &str) -> Option<ModelInfo>;
    /// モデルを登録する。
    fn register_model(&mut self, model: usize, queue: bool);
    /// ファイル名バッファを解放する。
    fn free_file(&mut self, file: &str);
    /// シーケンスマップを引く。見つかればシーケンス基底トークン。
    fn seq_lookup(&mut self, key: u16) -> Option<usize>;
    /// 基底からシーケンスを得る。
    fn get_sequence(&mut self, base: usize, index: i32) -> Option<usize>;
    /// シーケンスを有効化する。
    fn seq_activate(&mut self, seq: usize, priority: i32, start_over: i32, weight: f32, ease_in: f32, time_sync: i32, dest_frame: i32);
    /// シーケンスを無効化する。
    fn seq_deactivate(&mut self, seq: usize, ease_out: f32, transition: bool);
    /// ノードを更新する（時刻・コントローラ有無）。
    fn node_update(&mut self, root: usize, time: f32, controllers: bool);
}

/// 0x00464330: メモリタグ 0x33 のスコープ内で、ファイル列のモデルを読み込んで登録する。
/// 終端判定は is_done seam（原典のリストメンバ関数の意味論は未同定）。
/// 末尾のシーケンス引きは原典ではマップ不在でも無条件に行われる（未定義動作のため、
/// ここではマップが有る場合のみ引き、不在時は偽として記録する）。
#[allow(clippy::too_many_arguments)]
pub fn load_animation(
    state: &mut AnimationState,
    files: Option<FileList>,
    root_node: Option<AnimNode>,
    actor: Option<usize>,
    activate: bool,
    names: &[Option<String>; 8],
    identity: [[f32; 3]; 3],
    seams: &mut dyn LoadAnimSeams,
    tls_tag: &mut i32,
    is_done: &mut dyn FnMut(&FileList) -> bool,
) -> bool {
    let saved = *tls_tag;
    *tls_tag = 0x33;
    let result = load_animation_inner(state, files, root_node, actor, activate, names, identity, seams, is_done);
    *tls_tag = saved;
    result
}

#[allow(clippy::too_many_arguments)]
fn load_animation_inner(
    state: &mut AnimationState,
    files: Option<FileList>,
    root_node: Option<AnimNode>,
    actor: Option<usize>,
    activate: bool,
    names: &[Option<String>; 8],
    identity: [[f32; 3]; 3],
    seams: &mut dyn LoadAnimSeams,
    is_done: &mut dyn FnMut(&FileList) -> bool,
) -> bool {
    if files.is_none() || root_node.is_none() || actor.is_none() {
        return false;
    }
    state.attached_reference = actor;
    if state.has_sequences && seams.seq_lookup(0).is_some() {
        return false;
    }
    let root_node = root_node.unwrap();
    let root_id = root_node.id;
    state.root = Some(root_node);
    for (i, name) in names.iter().enumerate() {
        if let Some(name) = name {
            state.nodes[i] = seams.find_node(root_id, name, true);
        }
    }
    if let Some(root) = &mut state.root {
        root.flags &= !2;
    }
    state.controller_manager = Some(seams.make_manager(root_id, true));
    let queue = seams.can_queue();
    let mut files = files.unwrap();
    while !is_done(&files) {
        let file = files.item.clone().unwrap_or_default();
        if let Some(model) = seams.load_model(&file) {
            if model.has_controller_sequence {
                seams.register_model(model.id, queue);
            }
        }
        seams.free_file(&file);
        files.remove_head();
    }
    drop(files);
    if let Some(obj) = &mut state.object_node {
        obj.local_rotate = identity;
    }
    let sequence = if state.has_sequences { seams.seq_lookup(0) } else { None };
    let result = sequence.is_some();
    if result && activate {
        if let Some(anim) = seams.get_sequence(sequence.unwrap(), -1) {
            seams.seq_activate(anim, 100, 1, 1.0, 0.0, 0, 0);
            seams.node_update(root_id, 0.0, true);
            seams.seq_deactivate(anim, 0.0, false);
        }
    }
    result
}

// ---------- 0x0046f470: セル内参照の集計 ----------

/// セル項目。
#[derive(Clone, Copy, Debug)]
pub struct CellItem {
    /// 項目トークン。
    pub id: usize,
    /// 参照先トークン。
    pub ref_id: usize,
}

/// 集計所有者の状態。
#[derive(Clone, Debug, Default)]
pub struct CellOwner {
    /// 一致した参照の数（オフセット 0x24 のカウンタ）。
    pub count24: i32,
    /// 水ジオメトリのバイト数合計（オフセット 0x30 の加算先）。
    pub total30: i32,
    /// 参照キー削除 seam の呼び出し回数。
    pub erase_calls: usize,
}

/// 水ジオメトリのストリーム情報。
#[derive(Clone, Copy, Debug)]
pub struct WaterGeom {
    /// 頂点数。
    pub vertex_count: u32,
    /// 頂点ストリーム有無。
    pub has_vertices: bool,
    /// 色ストリーム有無。
    pub has_colors: bool,
    /// 法線ストリーム有無。
    pub has_normals: bool,
    /// テクスチャ座標ストリーム有無。
    pub has_textures: bool,
}

/// 水リストの1要素が辿る先の情報。
#[derive(Clone, Copy, Debug)]
pub struct WaterData {
    /// ルートオブジェクトの有無。
    pub has_root: bool,
    /// ルートの有効性。
    pub root_valid: bool,
    /// 先頭子ジオメトリの形状（無い場合もある）。
    pub shape: Option<WaterGeom>,
}

/// 0x0046f470: セルの全項目を走査して対象参照と一致する項目を数え（重複は
/// 項目マップで1回のみ）、続いて水リストの各ジオメトリのバイト数を加算する。
/// 参照集合は外側ノードごとに消去され、項目マップは最後まで保持される。
/// 水リストはデータが空の要素に当たった時点で走査を終える。
pub fn count_cell_references(
    owner: &mut CellOwner,
    cell: &[Option<Vec<CellItem>>],
    ref_id: usize,
    water: &[Option<WaterData>],
) {
    let mut seen_refs: HashSet<usize> = HashSet::new();
    let mut seen_items: HashSet<usize> = HashSet::new();
    for node_items in cell {
        if let Some(items) = node_items {
            for item in items {
                let _ = seen_refs.contains(&item.ref_id);
                if !seen_items.contains(&item.id) && item.ref_id == ref_id {
                    owner.count24 += 1;
                    seen_items.insert(item.id);
                }
                seen_refs.insert(item.ref_id);
            }
            owner.erase_calls += 1;
            seen_refs.remove(&ref_id);
        }
        seen_refs.clear();
    }
    for entry in water {
        let w = match entry {
            None => break,
            Some(w) => w,
        };
        if w.has_root && w.root_valid {
            if let Some(g) = w.shape {
                let mut size: i32 = 0;
                let vc = g.vertex_count as i32;
                if g.has_vertices {
                    size += vc * 12;
                }
                if g.has_colors {
                    size += vc * 16;
                }
                if g.has_normals {
                    size += vc * 12;
                }
                if g.has_textures {
                    size += vc * 8;
                }
                owner.total30 += size;
            }
        }
    }
}

