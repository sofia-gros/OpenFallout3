// ---- 0x005bdde0: any-match query over a global id list -------------------
// Trace: fetch list via seam; if list present, read count once, iterate ids
// in order, return true at the first per-id test that passes; else false.
pub fn query_any_match<S, T>(
    fetch_list: S,
    test_id: T,
) -> bool
where
    S: FnOnce() -> Option<Vec<u16>>,
    T: Fn(u16) -> bool,
{
    if let Some(list) = fetch_list() {
        let n = list.len();
        for i in 0..n {
            if test_id(list[i]) {
                return true;
            }
        }
    }
    false
}

