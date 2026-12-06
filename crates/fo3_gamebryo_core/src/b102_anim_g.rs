//! B102 残り：キー探索・補間の基礎（G344:348/349 の断片行の扱いを含む）。
/// 浮動小数配列の等価判定シームの基礎形：要素ごとの等価（トレース断片からは
/// AreRecordsEqual と同じ「浮動小数部→m_04」構造しか読み取れないため、
/// 348 はこの基礎形＋レコード等価（a::records_equal）で部分着地とする。
pub fn floats_equal(a: &[f32], b: &[f32]) -> bool { a == b }
/// キー探索の基礎形（349 の本来の対象）：時刻配列がソート済み前提で、
/// 挿入位置と既存一致を返す二分探索。断片トレースは挿入本体のため、
/// 349 はこの探索＋挿入本体（b::insert_tcb_pos_key）で部分着地とする。
pub fn find_key_index(times: &[f32], t: f32) -> (bool, usize) {
    let mut lo = 0usize; let mut hi = times.len();
    while lo < hi { let mid = (lo + hi) / 2; if times[mid] < t { lo = mid + 1; } else { hi = mid; } }
    (lo < times.len() && times[lo] == t, lo)
}
