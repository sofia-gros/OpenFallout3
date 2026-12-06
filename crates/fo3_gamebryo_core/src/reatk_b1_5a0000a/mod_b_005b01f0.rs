// ---------- 0x005b01f0 ----------
pub fn compute_single_entry_size(
    stream_active: bool,
    debug_enabled: bool,
    entry: Option<(u32, u32)>, // (form id, word at byte offset 5)
    reports: &mut Vec<String>,
) -> u16 {
    let size: u16 = if stream_active { 6 } else { 0 };
    if debug_enabled {
        if let Some((form_id, word)) = entry {
            reports.push(format!("entry:{size}:{form_id:08X}:{word}:1839")); // 0x72f
        }
    }
    size
}

