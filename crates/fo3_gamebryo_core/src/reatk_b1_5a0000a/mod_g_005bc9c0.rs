//! Group G drafts: 0x005bc9c0, 0x005a0740, 0x005a6a10, 0x005a0840.

// ---------- 0x005bc9c0 ----------
pub struct CopySource {
    pub f24: i32,
    pub map_ptr_entries: Vec<(u16, u32)>,
    pub map_entries: Vec<(u16, u32)>,
}

pub fn copy_object_state(src: &CopySource, events: &mut Vec<String>) -> i32 {
    events.push(format!("copy_f24:{}", src.f24));
    for (name, kind) in [
        ("s28", "A"), ("s38", "B"), ("s48", "C"), ("s78", "D"),
        ("sA8", "E"), ("sD0", "F"), ("s68", "G"),
    ] {
        events.push(format!("sub_copy:{name}:{kind}"));
    }
    for (k, v) in &src.map_ptr_entries {
        events.push(format!("map_ptr_insert:{k}:{v}"));
    }
    for (k, v) in &src.map_entries {
        events.push(format!("map_insert:{k}:{v}"));
    }
    events.push("sub_copy:s98:D".into());
    events.push("sub_copy:sE4:D".into());
    0 // dst trailing field set to 0
}

