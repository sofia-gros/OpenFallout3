// ---- 0x005b8e40: entry accessor ------------------------------------------
// Trace: return &entries[index] (unchecked indexing in canon).
pub fn entry_at<T>(entries: &[T], index: i32) -> &T {
    &entries[index as usize]
}

