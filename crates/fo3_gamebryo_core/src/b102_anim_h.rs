//! B102 補遺：テーブル登録の残りと小物。
/// G344:237/248/259/286 で共通の7スロット書込の検証用ヘルパ。
pub fn table_slots_filled(slot: &[u64; 7]) -> usize { slot.iter().filter(|&&v| v != 0).count() }
