// ---------- 0x005a6a10 ----------
pub struct SavePackageInput {
    pub stream_active: bool,
    pub first_present: bool,
    pub second_present: bool,
    pub debug_enabled: bool,
    pub debug_record: Option<(u32, u32)>, // (form id, data word)
    pub cursor_start: usize,
    pub sub_save_bytes: usize, // extra cursor advance from sub-saves
}

pub fn save_package(input: &SavePackageInput, events: &mut Vec<String>) -> Vec<String> {
    let mut reports = Vec::new();
    let start = input.cursor_start;
    let mut cursor = start;
    let mut size_addr: Option<usize> = None;
    if input.stream_active {
        events.push("write:tag:4".into()); // tag value 0x424c4f4b
        cursor += 4;
        size_addr = Some(cursor);
        events.push("write:placeholder:2".into());
        cursor += 2;
    }
    events.push("write:payload:12".into());
    cursor += 12;
    let flags: u8 = (if input.first_present { 1 } else { 0 }) | (if input.second_present { 2 } else { 0 });
    events.push(format!("write_flags:{flags}:1"));
    cursor += 1;
    if input.first_present {
        events.push("save_first".into());
    }
    if input.second_present {
        events.push("save_second".into());
    }
    cursor += input.sub_save_bytes;
    events.push("write:value:4".into());
    cursor += 4;
    if input.debug_enabled {
        if let Some((form_id, data)) = input.debug_record {
            reports.push(format!("debug:{}:{form_id:08X}:{data}:7503", cursor - start)); // 0x1d4f
        }
    }
    if input.stream_active {
        let sa = size_addr.unwrap();
        if cursor > sa + 0xffff {
            reports.push("overflow:7503".into());
        }
        events.push(format!("write_size_at:{sa}:{}", (cursor - sa) as u16));
    }
    reports
}
