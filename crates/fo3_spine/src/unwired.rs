//! Placeholder body for canon slots whose judged implementation has
//! not been connected yet. Panics if actually called.
pub fn unwired<T>() -> T {
    panic!("unwired canon slot")
}

/// 未配線スロットの明示的な拒否。VA と、配線マップに基づく
/// 「なぜまだ点灯できないか」の理由を添えて panic する。
/// スタブではない: 実行を続けることは決してしない。
pub fn unwired_slot<T>(va: u32, reason: &str) -> T {
    panic!("unwired canon slot 0x{va:08x}: {reason}")
}
