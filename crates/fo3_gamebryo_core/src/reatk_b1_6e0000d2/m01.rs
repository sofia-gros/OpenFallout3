//! m01: 対リストからの要素除去（2行）。

/// 0x006e8740: 値で検索し、見つかれば first/second の同位置を除去して true。
/// 検索結果が「なし」なら何もせず false。除去は first → second の順。
pub fn remove_paired_entry(
    find: &mut dyn FnMut() -> Option<usize>,
    remove_first: &mut dyn FnMut(usize),
    remove_second: &mut dyn FnMut(usize),
) -> bool {
    let index = match find() {
        Some(i) => i,
        None => return false,
    };
    remove_first(index);
    remove_second(index);
    true
}

/// 0x006e8670: キーで検索し、見つかれば entries/paired の同位置を除去して true。
/// 検索結果が「なし」なら何もせず false。除去は entries → paired の順。
pub fn remove_keyed_pair(
    find: &mut dyn FnMut() -> Option<usize>,
    remove_entries: &mut dyn FnMut(usize),
    remove_paired: &mut dyn FnMut(usize),
) -> bool {
    let index = match find() {
        Some(i) => i,
        None => return false,
    };
    remove_entries(index);
    remove_paired(index);
    true
}
