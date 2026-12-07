//! Module m03: batch 4 (writers, resize, watch check, token loop).
use super::Stream;

// ---- v007ee3a0: save: v04,v08,v34 (4B), flag0c,flag2c (1B), v30 (4B),
// object ref, count seam, then one ref per array element in order.
pub fn v007ee3a0(s: &mut Stream, vals: [u32; 4], flags: [u8; 2], count: u32, refs: &mut Vec<&'static str>) {
    s.write(vals[0] as u64, 4);
    s.write(vals[1] as u64, 4);
    s.write(vals[2] as u64, 4);
    s.write(flags[0] as u64, 1);
    s.write(flags[1] as u64, 1);
    s.write(vals[3] as u64, 4);
    refs.push("object");
    s.write(count as u64, 4); // count writer seam
    for _ in 0..count { refs.push("elem"); }
}

// ---- v007f93f0: reset seam; copy path truncated to 0x7f chars when given;
// then initialize six sub-utilities in fixed order (second takes arg+value).
pub fn v007f93f0(path: Option<&str>, log: &mut Vec<String>) -> String {
    log.push("reset".into());
    let mut stored = String::new();
    if let Some(p) = path {
        // Truncation is by byte count (strlen/strncpy semantics), cap 0x7f bytes.
        let bytes = p.as_bytes();
        let n = bytes.len().min(0x7f);
        stored = String::from_utf8_lossy(&bytes[..n]).into_owned();
    }
    log.push("init1".into());
    log.push("init2_args".into());
    log.push("init3".into());
    log.push("init4".into());
    log.push("init5".into());
    log.push("init6".into());
    stored
}

// ---- v007ea3c0: block write: base seam; when chunked mode: write tag
// 0x424c4f4b and a 2-byte length placeholder; write 2-byte count (always 0
// in this body); debug report seam; in chunked mode backpatch the length
// and raise the overflow error seam when end passes placeholder+0xffff.
// Modelled on a cursor stream: returns (bytes, backpatched_len, overflow).
pub fn v007ea3c0(chunked: bool, debug_on: bool, has_header: bool, extra_payload: usize, report: &mut Vec<usize>, base: &mut dyn FnMut()) -> (Vec<u8>, Option<u16>, bool) {
    base();
    let mut out: Vec<u8> = Vec::new();
    let start = 0usize;
    let mut len_pos: Option<usize> = None;
    if chunked {
        out.extend_from_slice(&0x424c4f4bu32.to_le_bytes());
        len_pos = Some(out.len());
        out.extend_from_slice(&[0, 0]);
    }
    let count_pos = out.len();
    out.extend_from_slice(&[0, 0]); // count placeholder, then *countField = 0
    out[count_pos] = 0; out[count_pos + 1] = 0;
    out.extend(std::iter::repeat(0u8).take(extra_payload));
    if debug_on && has_header { report.push(out.len() - start); }
    let mut backpatched = None;
    let mut overflow = false;
    if chunked {
        let lp = len_pos.unwrap();
        let end = out.len();
        if end > lp + 0xffff { overflow = true; }
        let len = (end - lp) as u16;
        out[lp] = len as u8; out[lp + 1] = (len >> 8) as u8;
        backpatched = Some(len);
    }
    (out, backpatched, overflow)
}

// ---- v007eda90: erase seam on the map with the id; if a current value
// exists and equals the id and the map is non-empty (either field), adopt
// the map's first field into both sinks, else adopt 0 in the same case;
// finally clear the cached id field when it equals the id.
pub fn v007eda90(
    id: u32,
    map_first: u32,
    map_second: u32,
    current: Option<u32>,
    cached: &mut u32,
    log: &mut Vec<String>,
) -> (Option<u32>, Option<u32>) {
    log.push(format!("erase:{}", id));
    let mut adopted = (None, None);
    if let Some(cur) = current {
        if cur != 0 && cur == id {
            if map_second != 0 || map_first != 0 {
                adopted = (Some(map_first), Some(map_first));
            } else {
                adopted = (Some(0), Some(0));
            }
        }
    }
    if id == *cached { *cached = 0; }
    adopted
}

// ---- v007e9f80: size = (save?6:0) + 0x20 + item-count*4 + 2 (u32 math,
// returned truncated to u16); debug report seam carries (u16)size.
pub fn v007e9f80(save_flag: bool, items: &[bool], debug_on: bool, has_header: bool, form_id: u32, editor_id: u32, flags: u32, report: &mut Vec<(u16, u32, u32, u32, u32)>) -> u16 {
    let mut size: u32 = 0;
    if save_flag { size += 6; }
    size += 0x20;
    let mut count: u32 = 0;
    for &it in items { if it { count += 1; } }
    size += count * 4 + 2;
    if debug_on && has_header {
        report.push((size as u16, form_id, editor_id, flags, 0xf5));
    }
    size as u16
}

// ---- v007ed950: load: base seam; reads 1,1,12,4,1,1,1 bytes, two refs,
// count seam; then count times: read a ref and head-insert it when non-zero
// (head-insert pushes the old head value into a new second node).
pub fn v007ed950(s: &mut Stream, items: &[u32], base: &mut dyn FnMut(&mut Stream)) -> Vec<u32> {
    base(s);
    for sz in [1usize, 1, 12, 4, 1, 1, 1] { s.read(sz); }
    let _ = s.read(4); let _ = s.read(4); // two ref reads (seam)
    let mut list: Vec<u32> = vec![0];
    for &item in items {
        if item != 0 {
            if list[0] != 0 { list.insert(1, list[0]); list[0] = item; } else { list[0] = item; }
        }
    }
    list
}

// ---- v007fb3a0: token loop: for each token (seam-split copy of the input),
// when not busy and the check seam passes: tokens ending with the suffix
// seam register, others raise the error seam. Afterwards free the copy,
// clear busy; when not the owner flag, clear the counter field; signal the
// semaphore seam when the caller thread differs and nothing was registered.
pub fn v007fb3a0(
    tokens: &[&str],
    busy: bool,
    check_ok: bool,
    ends_with_suffix: &dyn Fn(&str) -> bool,
    is_other_thread: bool,
    owner_flag: bool,
    signal_state: &mut bool,
    log: &mut Vec<String>,
) -> (bool, Option<u32>, bool) {
    log.push("lock".into());
    *signal_state = false;
    let mut registered_any = false;
    for tok in tokens {
        if !busy && check_ok {
            if ends_with_suffix(tok) { log.push(format!("register:{}", tok)); registered_any = true; }
            else { log.push(format!("error:{}", tok)); }
        }
    }
    log.push("free_copy".into());
    let counter = if owner_flag { None } else { Some(0) };
    let _ = registered_any;
    let mut signalled = false;
    if is_other_thread && !*signal_state { log.push("signal".into()); signalled = true; *signal_state = true; }
    log.push("unlock".into());
    (false, counter, signalled)
}

// ---- v007efc90: array resize state machine (alloc/grow/shrink/init seams
// recorded as events; state = (has_data, size, capacity)).
pub fn v007efc90(state: &mut (bool, u32, u32), new_size: u32, free_flag: bool, events: &mut Vec<String>) {
    let (has_data, size, capacity) = *state;
    if new_size == 0 {
        if has_data {
            if free_flag {
                events.push("free".into());
                *state = (false, 0, 0);
                return;
            }
            *state = (true, 0, capacity);
        }
        return;
    }
    if new_size > capacity {
        if capacity == 0 { events.push("alloc".into()); } else { events.push("grow".into()); }
        events.push("init_tail".into());
        *state = (true, new_size, new_size);
        return;
    }
    if new_size < size {
        *state = (true, new_size, capacity);
        if free_flag && new_size <= capacity / 4 {
            events.push("shrink".into());
            *state = (true, new_size, new_size);
        }
        return;
    }
    events.push("init_tail".into());
    *state = (true, new_size, capacity);
}

// ---- v007e9e80: watch check: packed clock value from three seams
// ((a*16 | b) * 512) | c; true when value-stamp >= threshold seam, or the
// counter field < 1, or the watch list is empty, or every item is disabled.
pub fn v007e9e80(clock: (i32, i32, i32), stamp: i32, threshold: i32, counter: i32, items: &[bool]) -> bool {
    let value = ((clock.0 * 16 | clock.1) * 512) | clock.2;
    if value - stamp >= threshold { return true; }
    if counter < 1 { return true; }
    if items.is_empty() { return true; }
    items.iter().all(|&disabled| disabled)
}

// ---- v007fa960: close handle seam when set, release block seam when set,
// then reset the whole struct (ints 0, scale 1.0, other floats 0.0, flag
// false) via the reset seam applied to this object.
pub fn v007fa960(handle: i32, block: i32, log: &mut Vec<String>) -> (i32, f32, bool) {
    if handle != 0 { log.push("close".into()); }
    if block != 0 { log.push("release_block".into()); }
    log.push("reset".into());
    (0, 1.0, false)
}
