//! Group g1h: resource scan, input device initialisation.

// ---- 00be7910: enumerate localisation resources and load records ----
#[derive(Clone, PartialEq, Debug)]
pub struct ScanRecord {
    pub path: String,
    pub time_parts: [u16; 6], // month, day, year, hour, minute, second
    pub flags: i64,
    pub resource: usize,
}

#[derive(Clone, PartialEq, Debug)]
pub enum ScanEvent {
    LoadRecord(String, bool),
}

/// Canon query-result remap: positive results become (r & 0xffff) | 0x80070000 as i32.
pub fn remap_query_result(result: i32) -> i32 {
    if result > 0 {
        (result & 65535) | (0x80070000u32 as i32)
    } else {
        result
    }
}

/// Parse one 3-line record group: date line "a/b/c/d/e/f" into parts in
/// canon order (parts[0..6] as scanned; the SYSTEMTIME assignment order is
/// year=parts[2], month=parts[0], day=parts[1], hour=parts[3], minute=parts[4], second=parts[5]).
pub fn parse_date_parts(line: &str) -> [u16; 6] {
    let mut parts = [0u16; 6];
    let mut tokens = line.split('/');
    for slot in parts.iter_mut() {
        if let Some(tok) = tokens.next() {
            *slot = tok.trim().parse::<i64>().unwrap_or(0) as u16;
        }
    }
    parts
}

pub fn scan_resources(
    query_result: i32,
    enum_result: i32,
    resource_count: usize,
    file_records: &[Vec<String>], // per-resource data-file lines (empty = use find-files branch)
    find_records: &[Vec<String>],  // per-resource file names for the fallback branch
    content_of: &dyn Fn(usize) -> String,
    ext_seam: &str,
    events: &mut Vec<ScanEvent>,
) -> Vec<ScanRecord> {
    let mut records: Vec<ScanRecord> = Vec::new();
    let result = remap_query_result(query_result);
    let mut count = 0usize;
    if result >= 0 {
        count = resource_count;
        if enum_result == 0x80070012u32 as i32 {
            count = 0;
        }
    }
    if count == 0 {
        return records;
    }
    for index in 0..count {
        let content = content_of(index);
        let lines = &file_records[index];
        if !lines.is_empty() {
            let mut field = 0usize;
            let mut current: Option<ScanRecord> = None;
            for line in lines {
                match field {
                    0 => {
                        current = Some(ScanRecord {
                            path: format!("{}\\\\{}{}", content, "", line),
                            time_parts: [0; 6],
                            flags: 0,
                            resource: index,
                        });
                        // canon path = content + separator + line
                        if let Some(r) = &mut current {
                            r.path = format!("{}{}{}", content, "\\", line);
                        }
                    }
                    1 => {
                        if let Some(r) = &mut current {
                            r.time_parts = parse_date_parts(line);
                        }
                    }
                    _ => {
                        if let Some(r) = &mut current {
                            r.flags = line.trim().parse::<i64>().unwrap_or(0);
                        }
                    }
                }
                field += 1;
                if field >= 3 {
                    if let Some(r) = current.take() {
                        records.push(r);
                    }
                    field = 0;
                }
            }
        } else {
            for name in &find_records[index] {
                records.push(ScanRecord {
                    path: format!("{}{}{}", content, "\\", name),
                    time_parts: [0; 6],
                    flags: 0,
                    resource: index,
                });
            }
        }
    }
    for record in &records {
        if record.path.len() >= 3 {
            let ext = &record.path[record.path.len() - 3..];
            if ext.eq_ignore_ascii_case(ext_seam) {
                events.push(ScanEvent::LoadRecord(record.path.clone(), record.flags & 1 != 0));
            }
        }
    }
    records
}

// ---- 00be9e80: initialise input devices ----
#[derive(Clone, PartialEq, Debug, Default)]
pub struct InputState {
    pub flags: u32, // m04
    pub has_keyboard: bool,
    pub has_mouse: bool,
    pub sensitivity: u8, // m1b50, default 6
    pub swapped: i32,
    pub double_click_time: u32,
    pub coop_keyboard: u32,
    pub coop_mouse: u32,
    pub prop_data: u32,
    pub enabled_called: bool,
    pub apply_arg: i32,
}

pub struct InputSeams {
    pub flag_enabled: bool,   // global seam: auto-enable
    pub flag_coop: bool,      // global seam: coop level selector for keyboard
    pub flag_mouse_extra: bool,
    pub create_keyboard_ok: bool,
    pub create_mouse_ok: bool,
    pub mouse_hr: i32, // seam result of mouse SetCooperativeLevel
    pub registry_sensitivity: Option<String>,
    pub swap_result: i32,
    pub double_click: u32,
}

/// Canon remap of mouse cooperative-level result.
pub fn remap_mouse_hr(hr: i32) -> i32 {
    match hr as u32 {
        0x80070057 | 0x80070015 | 0x80070006 => 1,
        _ => hr,
    }
}

pub fn init_input_devices(seams: &InputSeams) -> InputState {
    let mut st = InputState { sensitivity: 6, ..Default::default() };
    if seams.flag_enabled {
        st.enabled_called = true;
        st.flags |= 1; // SetEnabled seam side effect on m04 bit0 (then may clear)
        st.flags &= !1;
    }
    if seams.create_keyboard_ok {
        st.flags |= 4;
        st.has_keyboard = true;
        st.coop_keyboard = if seams.flag_coop { 0x16 } else { 0x15 };
        st.prop_data = 0x20;
    }
    if let Some(s) = &seams.registry_sensitivity {
        st.sensitivity = s.trim().parse::<i32>().unwrap_or(0) as u8;
    }
    st.swapped = seams.swap_result;
    st.double_click_time = seams.double_click;
    if seams.flag_mouse_extra {
        st.flags |= 8;
    }
    if seams.create_mouse_ok {
        st.flags |= 2;
        st.has_mouse = true;
        st.coop_mouse = if st.flags & 8 != 0 { 6 } else { 5 };
        let _ = remap_mouse_hr(seams.mouse_hr);
    }
    st.apply_arg = 4;
    st
}
