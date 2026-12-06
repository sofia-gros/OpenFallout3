//! 足跡解析情報群の下書き: 記録の初期化、解析情報の生成、破棄時の
//! 解放順序、生成と追加、一覧の消去、配列の破棄。

/// 記録の初期化: 第1フィールドは -1、他は 0。
pub fn footstep_record_init() -> (i32, u8, i32) {
    (-1, 0, 0)
}

/// 解析情報の配列初期値（6配列ぶんの埋め値）。
/// 並びは +最大、-最大、+最大、-最大、0、1（単精度最大値の近似リテラル）。
pub fn analysis_array_fill_values() -> [f32; 6] {
    [3.40282e38, -3.40282e38, 3.40282e38, -3.40282e38, 0.0, 1.0]
}

/// 解析情報の中核。
#[derive(Clone, Debug, PartialEq)]
pub struct FootstepAnalysisInfo {
    /// 6配列（各 aiSize 件）
    pub arrays: [Vec<f32>; 6],
    /// フィールド +0x8c（第2引数）
    pub value_8c: f32,
    /// フィールド +0x90（第3引数）
    pub value_90: f32,
    /// フィールド +0x94（第1引数）
    pub value_94: f32,
    /// 5つの名前
    pub names: [String; 5],
}

/// 解析情報の生成: 6配列を件数と埋め値で初期化し、3値を
/// （第2, 第3, 第1引数）の順でフィールドへ入れ、5名を設定する。
pub fn create_analysis_info(
    size: usize,
    value1: f32,
    value2: f32,
    value3: f32,
    names: [&str; 5],
) -> FootstepAnalysisInfo {
    let fills = analysis_array_fill_values();
    FootstepAnalysisInfo {
        arrays: [
            vec![fills[0]; size],
            vec![fills[1]; size],
            vec![fills[2]; size],
            vec![fills[3]; size],
            vec![fills[4]; size],
            vec![fills[5]; size],
        ],
        value_8c: value2,
        value_90: value3,
        value_94: value1,
        names: names.map(|s| s.to_string()),
    }
}

/// 標識設定だけを行う生成の中核（テーブル差し替えシーム）: 常に真。
pub fn mark_analysis_object() -> bool {
    true
}

/// 破棄時の解放順序: 点配列を index 10 から 0 へ降順に解放する。
/// 解放パラメータは index 10..5 が 4、index 4..0 が 1。
pub fn release_order() -> Vec<(usize, u32)> {
    (0..=10usize)
        .rev()
        .map(|i| (i, if i >= 5 { 4 } else { 1 }))
        .collect()
}

/// 生成と追加の中核: 解析情報を作って一覧へ追加し、登録呼出し
/// （シーム）の後、一覧の最終要素の位置を返す。
pub fn create_and_add(
    list: &mut Vec<FootstepAnalysisInfo>,
    size: usize,
    value1: f32,
    value2: f32,
    value3: f32,
    names: [&str; 5],
) -> usize {
    list.push(create_analysis_info(size, value1, value2, value3, names));
    list.len() - 1
}

/// 一覧消去の結果。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClearResult {
    /// 参照を外した件数
    pub released: usize,
    /// 解放バイト数（容量ビットが負でない場合のみ）
    pub freed_bytes: u32,
    /// 消去後のサイズ標識
    pub size_marker: u32,
}

/// 一覧消去の中核: 各要素があれば参照を外して空にし、件数を 0 にする。
/// 旧サイズの最上位ビットが立っていなければ
/// (旧サイズ & 0x3fffffff) × 4 バイトを解放する。サイズ標識は 0x80000000。
pub fn clear_items(items: &mut [Option<u32>], old_size_bits: u32) -> ClearResult {
    let mut released = 0usize;
    for it in items.iter_mut() {
        if it.is_some() {
            released += 1;
        }
        *it = None;
    }
    let freed = if old_size_bits & 0x8000_0000 == 0 {
        (old_size_bits & 0x3fff_ffff) * 4
    } else {
        0
    };
    ClearResult { released, freed_bytes: freed, size_marker: 0x8000_0000 }
}

/// スカラー削除デストラクタの中核: 破棄処理（シーム）の後、
/// フラグ bit0 が立っていれば確保元へ解放を依頼する。
pub fn deleting_destructor(flags: u32) -> bool {
    flags & 1 != 0
}

/// 配列破棄の中核: 長さを 0 にし、容量ビットの最上位が立っていなければ
/// (容量 & 0x3fffffff) × 4 バイトを解放し、容量標識を 0x80000000 にする。
/// 戻り値は解放バイト数。
pub fn destroy_array(cap_bits: u32) -> u32 {
    if cap_bits & 0x8000_0000 == 0 {
        (cap_bits & 0x3fff_ffff) * 4
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn create_info_fields() {
        let info = create_analysis_info(2, 10.0, 20.0, 30.0, ["a", "b", "c", "d", "e"]);
        assert_eq!(info.value_94, 10.0);
        assert_eq!(info.value_8c, 20.0);
        assert_eq!(info.value_90, 30.0);
        assert_eq!(info.arrays[0], vec![3.40282e38, 3.40282e38]);
        assert_eq!(info.arrays[1][0], -3.40282e38);
        assert_eq!(info.arrays[5], vec![1.0, 1.0]);
        assert_eq!(footstep_record_init(), (-1, 0, 0));
    }
    #[test]
    fn release_and_clear() {
        let order = release_order();
        assert_eq!(order.len(), 11);
        assert_eq!(order[0], (10, 4));
        assert_eq!(order[10], (0, 1));
        let mut items = [Some(1u32), None, Some(3u32)];
        let r = clear_items(&mut items, 3);
        assert_eq!(r.released, 2);
        assert_eq!(r.freed_bytes, 12);
        assert_eq!(items, [None, None, None]);
        let r2 = clear_items(&mut items, 0x8000_0003);
        assert_eq!(r2.freed_bytes, 0);
        assert_eq!(destroy_array(5), 20);
        assert_eq!(destroy_array(0x8000_0005), 0);
        assert!(deleting_destructor(1));
        assert!(!deleting_destructor(2));
    }
    #[test]
    fn add_returns_last() {
        let mut list = Vec::new();
        assert_eq!(create_and_add(&mut list, 1, 1.0, 2.0, 3.0, ["a", "b", "c", "d", "e"]), 0);
        assert_eq!(create_and_add(&mut list, 1, 1.0, 2.0, 3.0, ["a", "b", "c", "d", "e"]), 1);
    }
}
