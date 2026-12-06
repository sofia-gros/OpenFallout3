// ---------- 0x005a6960 ----------
pub struct RecordSizeOutcome {
    pub size: u16,
    pub reported: bool,
}

pub fn compute_record_size(
    stream_active: bool,
    first: Option<u16>,
    second: Option<u16>,
    debug_enabled: bool,
    info: Option<(u32, u32)>, // (id, value word)
) -> RecordSizeOutcome {
    let mut full: u32 = 0;
    if stream_active {
        full = 6;
    }
    full += 13;
    let mut low = full as u16;
    if let Some(v) = first {
        low = low.wrapping_add(v);
    }
    if let Some(v) = second {
        low = low.wrapping_add(v);
    }
    full += 4;
    let _ = full;
    let reported = debug_enabled && info.is_some();
    RecordSizeOutcome { size: low, reported }
}

