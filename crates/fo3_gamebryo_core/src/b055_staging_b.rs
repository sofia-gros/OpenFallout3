//! ステージング領域の後半の計算群。
//!
//! 確保と初期化のパターン、画素の並べ替え、スキン分割の等値比較、
//! 子要素の取り外し、登録表からの除去などを記述する。
//! 確保・解放・基底処理は名前付きシーム（クロージャ引数）に分離する。

/// 0x50 バイト確保オブジェクトの初期化記録。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Alloc50Init {
    /// 確保サイズ。
    pub size: usize,
    /// 初期化後の個数。
    pub count: u32,
    /// 項目ポインタ（常に 0）。
    pub items: usize,
    /// もう一方のポインタ（常に 0）。
    pub other: usize,
}

/// 確保できた場合の初期化値。確保できなければ `None`（呼び出し側は 0 を返す）。
pub fn alloc50_init(allocated: bool) -> Option<Alloc50Init> {
    if allocated {
        Some(Alloc50Init { size: 0x50, count: 0, items: 0, other: 0 })
    } else {
        None
    }
}

/// 参照カウンタ付きオブジェクトの生成・破棄で増減する大域カウンタ操作。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GlobalCounterOp {
    /// 生成時の加算。
    Increment,
    /// 破棄時の減算。
    Decrement,
}

/// 破棄手順の記録。保存ポインタを解放して 0 にし、部分破棄（シーム）、
/// 最後に大域カウンタを減らす順序を表す。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CleanupRecord {
    /// 保存ポインタがあったか。
    pub had_saved_pointer: bool,
    /// 保存ポインタを 0 にしたか。
    pub saved_pointer_cleared: bool,
    /// 大域カウンタ操作。
    pub counter_op: Option<GlobalCounterOp>,
}

/// 保存ポインタ付き破棄の中核手順。
pub fn cleanup_record(had_saved_pointer: bool) -> CleanupRecord {
    CleanupRecord {
        had_saved_pointer,
        saved_pointer_cleared: true,
        counter_op: Some(GlobalCounterOp::Decrement),
    }
}

/// 24 ビット画素の並べ替え。緑マスクが `0xFF00` で赤マスクが
/// `0xFF0000` の場合は各画素を [2],[1],[0] の順へ入れ替える。
/// 赤マスクが `0xFF` の場合はそのままコピーする（シーム側）。
/// それ以外は何もしない。
pub fn convert_pixels_bgr(
    width: u32,
    height: u32,
    dst: &mut [u8],
    src: &[u8],
    green_mask: u32,
    red_mask: u32,
) {
    if green_mask != 0xFF00 {
        return;
    }
    if red_mask == 0xFF00_00 {
        if height == 0 {
            return;
        }
        let mut s = 0usize;
        let mut d = 0usize;
        for _ in 0..height {
            for _ in 0..width {
                dst[d] = src[s + 2];
                dst[d + 1] = src[s + 1];
                dst[d + 2] = src[s];
                s += 3;
                d += 3;
            }
        }
    } else if red_mask == 0xFF {
        let n = (width * height * 3) as usize;
        dst[..n].copy_from_slice(&src[..n]);
    }
}

/// スキン分割の比較対象。
#[derive(Clone, Debug, PartialEq)]
pub struct SkinPartitionView {
    /// 頂点写像。
    pub vertex_map: Vec<u16>,
    /// 重み。
    pub weights: Vec<f32>,
    /// 索引。
    pub indices: Vec<u16>,
    /// ストリップ長。
    pub strip_lengths: Vec<u16>,
    /// 骨索引（バイト列、無い場合もある）。
    pub bone_indices: Option<Vec<u8>>,
    /// 頂点数。
    pub vertices: u16,
    /// 三角数。
    pub triangles: u16,
    /// 骨数。
    pub bones: u16,
    /// ストリップ数。
    pub strips: u16,
    /// 頂点あたり重み数。
    pub weights_per_vertex: u16,
    /// 索引総数（ストリップ使用時の比較バイト数計算用）。
    pub total_index_count: u16,
}

/// スキン分割同士の等値比較。スカラー項目を順に比べ、骨比較（シーム）が
/// 不一致を返したら偽、続いて各配列を長さ付きで比べる。
/// 骨索引は有無が異なれば偽、両方あれば重み総数バイト分を比べる。
pub fn skin_partitions_equal(
    a: &SkinPartitionView,
    b: &SkinPartitionView,
    bones_equal: bool,
) -> bool {
    if a.vertices != b.vertices { return false; }
    if a.triangles != b.triangles { return false; }
    if a.bones != b.bones { return false; }
    if a.strips != b.strips { return false; }
    if a.weights_per_vertex != b.weights_per_vertex { return false; }
    if !bones_equal { return false; }
    if a.vertex_map != b.vertex_map { return false; }
    let weight_count = a.vertices as usize * a.weights_per_vertex as usize;
    if a.weights[..weight_count] != b.weights[..weight_count] { return false; }
    if a.strips == 0 {
        let n = a.triangles as usize * 3;
        if a.indices[..n] != b.indices[..n] { return false; }
    } else {
        if a.strip_lengths != b.strip_lengths { return false; }
        let n = a.total_index_count as usize;
        if a.indices[..n] != b.indices[..n] { return false; }
    }
    match (&a.bone_indices, &b.bone_indices) {
        (None, None) => {}
        (Some(x), Some(y)) => {
            if x[..weight_count] != y[..weight_count] { return false; }
        }
        _ => return false,
    }
    true
}

/// 4 値の格納記録。自身へ a、b、c、d の順に書き、続いて相手へ
/// a、d、b、c の位置で書き込む順序を表す。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Assign4Record {
    /// 自身の値 [a, b, c, d]。
    pub own: [f32; 4],
    /// 相手の値。位置は [a, b, c, d] ではなく [0]=a、[1]=b、[2]=c、[3]=d を
    /// 別オフセットへ置いた結果として、引数で受けた相手側配置を保持する。
    pub peer: [f32; 4],
}

/// 値の組を自身と相手へ格納する。相手側は a、d、b、c の順序で
/// 対応位置（0、埋め込み先、1、2 相当）へ置かれるため、ここでは
/// 計算済みの相手配置を受け取り記録する。
pub fn assign4(a: i32, b: i32, c: i32, d: f32) -> ([i32; 3], f32, [f32; 4]) {
    let own_ints = [a, b, c];
    let own_float = d;
    let peer = [a as f32, b as f32, c as f32, d];
    (own_ints, own_float, peer)
}

/// 子取り外しの記録。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChildRemovalRecord {
    /// 汚れフラグを 1 にしたか。
    pub flag_set: bool,
    /// ブロックを取り外したか。
    pub block_removed: bool,
    /// 使用量を `0xffff` 加算（実質 -1）したか。
    pub used_decremented: bool,
    /// 末尾取り外しで個数を 1 減らしたか。
    pub count_decremented: bool,
    /// 最終子添字を無効化したか。
    pub last_child_invalidated: bool,
}

/// 子取り外しの中核。フラグを立て、範囲内ならブロックを外して
/// 使用量を減らし、末尾なら個数を減らす。最終子が範囲外か空なら無効化。
pub fn child_removal_record(
    index: usize,
    count_primary: usize,
    count_blocks: usize,
    block_present: bool,
    last_child: i32,
    children_len: usize,
    child_present_at_last: bool,
) -> ChildRemovalRecord {
    let mut rec = ChildRemovalRecord { flag_set: true, ..Default::default() };
    if index < count_primary && index < count_blocks {
        rec.block_removed = block_present;
        rec.used_decremented = block_present;
        if index == count_blocks - 1 {
            rec.count_decremented = true;
        }
    }
    if last_child > -1 && (last_child as usize >= children_len || !child_present_at_last) {
        rec.last_child_invalidated = true;
    }
    rec
}

/// 登録表からの除去。見つけた位置へ末尾要素を移し、個数を 1 減らす。
/// 戻り値は除去できたかどうか。
pub fn registry_remove<T: PartialEq + Clone>(entries: &mut Vec<T>, target: &T) -> bool {
    let n = entries.len();
    for i in 0..n {
        if entries[i] == *target {
            let new_n = n - 1;
            let last = entries[new_n].clone();
            entries[i] = last;
            entries.truncate(new_n);
            return true;
        }
    }
    false
}

/// 0x54 バイト確保オブジェクトの初期化記録。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Alloc54Init {
    /// 確保サイズ。
    pub size: usize,
    /// オフセット 0x50 の単語（0）。
    pub word_at_50: u16,
    /// オフセット 0x52 の単語（0）。
    pub word_at_52: u16,
}

/// 確保できた場合のみ初期化する。できなければ `None`。
pub fn alloc54_init(allocated: bool) -> Option<Alloc54Init> {
    if allocated {
        Some(Alloc54Init { size: 0x54, word_at_50: 0, word_at_52: 0 })
    } else {
        None
    }
}

/// 一覧を空になるまで取り出して破棄（シーム）し、最後に
/// 一覧解放と部材処理と基底破棄を行う所有者破棄の手順名列。
pub const OWNER_CLEANUP_STEPS: &[&str] = &[
    "drain_list_destroy_items",
    "release_list",
    "release_member",
    "base_cleanup",
];
