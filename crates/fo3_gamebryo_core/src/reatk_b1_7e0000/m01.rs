//! Module m01: smallest bodies, batches 1-2 (list copy, serializers, misc).
use super::Stream;

// ---- v007ea980: base init, clear head list, deep-copy source, then splice
// the copy's values into this list head-first. Insert seam = event log.
pub fn v007ea980(
    head_value: Option<u32>,
    copy_values: Option<&[Option<u32>]>,
    log: &mut Vec<&'static str>,
) -> Vec<Option<u32>> {
    log.push("base_init");
    log.push("clear_head");
    let mut list: Vec<Option<u32>> = vec![head_value];
    if let Some(values) = copy_values {
        for &value in values {
            let value = match value { Some(v) => v, None => break };
            if list[0].is_some() {
                let old = list[0];
                list.insert(1, old);
                log.push("insert_after_head");
            }
            list[0] = Some(value);
        }
    }
    list
}

// ---- v007eca70: constructor zeroing five fields in order 10,14,04,08,0c.
#[derive(Default, PartialEq, Debug)]
pub struct CtorEca70 { pub f10: i32, pub f14: i32, pub f04: i32, pub f08: i32, pub f0c: i32 }
pub fn v007eca70() -> CtorEca70 { CtorEca70::default() }

// ---- v007e23e0: ratio getter: nonpositive scale -> 1.0, else clamp01(v/scale).
pub fn v007e23e0(scale: f32, value: f32) -> f32 {
    if scale <= 0.0 { return 1.0; }
    let mut v = value / scale;
    if v > 1.0 { v = 1.0; } else if v < 0.0 { v = 0.0; }
    v
}

// ---- v007ecfd0: exactly one lock owner in chain and it is the global owner
// whose name query fails -> true.
pub fn v007ecfd0(owners: &[i32], global_owner: i32, name_query_ok: bool) -> bool {
    let mut count = 0i32;
    for &o in owners { if o != 0 { count += 1; } }
    if count != 1 { return false; }
    let head_owner = owners.first().copied().unwrap_or(0);
    if head_owner == global_owner && !name_query_ok { return true; }
    false
}

// ---- v007ea4f0: per non-null list value: classify seam, write flag (1 byte)
// then result (2 bytes); finally write count+tick header seam.
pub fn v007ea4f0(
    values: &[Option<(u8, i32)>],
    tick: u32,
    classify: &dyn Fn(u8, i32) -> u16,
    out: &mut Stream,
    footer: &mut Vec<(i32, u32)>,
) {
    let mut count = 0i32;
    for v in values {
        if let Some((flag, value)) = v {
            let result = classify(*flag, *value) as u64;
            out.write(*flag as u64, 1);
            out.write(result, 2);
            count += 1;
        }
    }
    footer.push((count, tick));
}

// ---- v007e9bb0: size = base + (save-flag ? 6 : 0); debug report seam only
// when the debug global is set and a header exists. Returns size.
pub fn v007e9bb0(base: u16, save_flag: bool, debug_on: bool, has_header: bool, report: &mut Vec<u16>) -> u16 {
    let mut size = base;
    let start = size;
    if save_flag { size += 6; }
    if debug_on && has_header { report.push(size - start); }
    size
}

// ---- v007ed020: size = base + (save-flag ? 6) + item-count*4 + 0x1f.
pub fn v007ed020(base: u16, save_flag: bool, items: &[bool], debug_on: bool, has_header: bool, report: &mut Vec<u16>) -> u16 {
    let mut size = base;
    let old = size;
    if save_flag { size += 6; }
    let mut count: u32 = 0;
    for &it in items { if it { count += 1; } }
    size = size + (count as u16) * 4 + 0x1f;
    if debug_on && has_header { report.push(size - old); }
    size
}

// ---- v007fb1e0: release current (notify+free seams, cur=0); then if still
// empty and pending exists, promote pending and notify with its first field.
pub fn v007fb1e0(cur: Option<(i32,)>, pending: Option<(i32,)>, log: &mut Vec<String>) -> (Option<(i32,)>, Option<(i32,)>) {
    let (mut cur, mut pending) = (cur, pending);
    if let Some(old) = cur {
        log.push(format!("notify:{}", old.0));
        log.push("free".into());
        cur = None;
    }
    if cur.is_none() {
        if let Some(p) = pending {
            cur = Some(p);
            pending = None;
            log.push(format!("activate:{}", p.0));
        }
    }
    (cur, pending)
}

// ---- v007f0b70: if current set, zero the m8 field of every entry whose key
// matches current; then run the tail seam exactly once.
pub fn v007f0b70(entries: &mut [(u32, i32)], current: Option<u32>, tail_calls: &mut u32) {
    if let Some(cur) = current {
        for e in entries.iter_mut() { if e.0 == cur { e.1 = 0; } }
    }
    *tail_calls += 1;
}

// ---- v007f1490: copy count records of 0x34 bytes; forward when dst<src,
// backward when dst>src, nothing when equal or count==0. Seam records order.
pub fn v007f1490(dst: usize, src: usize, count: u32, order: &mut Vec<i32>) {
    if count == 0 { return; }
    if dst < src {
        for i in 0..count { order.push(i as i32); }
    } else if dst > src {
        let mut i = count as i32 - 1;
        while i >= 0 { order.push(i); i -= 1; }
    }
}

// ---- v007f1200: save threat info: field, elapsed=tick-perceived, field,
// position 12B, direction 12B, two 1-byte flags, then two ref writes.
pub fn v007f1200(s: &mut Stream, unk08: u32, perceived: u32, tick: u32, unk10: u32, pos: [u32; 3], dir: [u32; 3], f2c: u8, f2d: u8, refs: &mut Vec<&'static str>) {
    s.write(unk08 as u64, 4);
    s.write(tick.wrapping_sub(perceived) as u64, 4);
    s.write(unk10 as u64, 4);
    for v in pos { s.write(v as u64, 4); }
    for v in dir { s.write(v as u64, 4); }
    s.write(f2c as u64, 1);
    s.write(f2d as u64, 1);
    refs.push("threat");
    refs.push("source");
}

// ---- v007f12a0: load counterpart: perceived = tick - elapsed.
pub fn v007f12a0(s: &mut Stream, tick: u32) -> (u32, u32, u32, [u32; 3], [u32; 3], u8, u8) {
    let unk08 = s.read(4) as u32;
    let elapsed = s.read(4) as u32;
    let perceived = tick.wrapping_sub(elapsed);
    let unk10 = s.read(4) as u32;
    let mut pos = [0u32; 3]; for v in pos.iter_mut() { *v = s.read(4) as u32; }
    let mut dir = [0u32; 3]; for v in dir.iter_mut() { *v = s.read(4) as u32; }
    let f2c = s.read(1) as u8;
    let f2d = s.read(1) as u8;
    let _ = s.read(4); let _ = s.read(4); // two ref reads (seam: consumed)
    (unk08, perceived, unk10, pos, dir, f2c, f2d)
}

// ---- v007fb160: free every map value in iteration order (seam list), then
// clear the map seam.
pub fn v007fb160(values_in_order: &[u32], freed: &mut Vec<u32>, cleared: &mut bool) {
    for &v in values_in_order { freed.push(v); }
    *cleared = true;
}

// ---- v007f00c0: reset slot at seam index to (0,-1,0,0), then overwrite it
// with the four source words; returns the index.
pub fn v007f00c0(slots: &mut [[u32; 4]], index: usize, source: [u32; 4], seen_reset: &mut Vec<[u32; 4]>) -> usize {
    slots[index] = [0, 0xFFFF_FFFF, 0, 0];
    seen_reset.push(slots[index]);
    slots[index] = source;
    index
}

// ---- v007f9d80: priority map 0..5 -> -2,-1,0,1,2,15 (default 0); store the
// original priority, then apply via seam.
pub fn v007f9d80(priority: i32, applied: &mut Vec<i32>) -> i32 {
    let prio = match priority { 0 => -2, 1 => -1, 2 => 0, 3 => 1, 4 => 2, 5 => 15, _ => 0 };
    applied.push(prio);
    priority
}

// ---- v007facb0: create suspended thread seam, name it, store flag, apply
// priority (global default seam when -1), resume, zero id, wait on signal.
pub fn v007facb0(flag: bool, priority: i32, default_priority: i32, log: &mut Vec<String>) {
    log.push("create_suspended".into());
    log.push("name_thread".into());
    log.push(format!("flag:{}", flag));
    let p = if priority == -1 { default_priority } else { priority };
    log.push(format!("priority:{}", p));
    log.push("resume".into());
    log.push("wait".into());
}

// ---- v007f2eb0: load: base seam, stamp-> start=now-stamp, three u32, one
// byte, 12-byte vector, count seam, resize seam, then per-element load seam.
pub fn v007f2eb0(s: &mut Stream, now: i32, count: u32, log: &mut Vec<String>) -> (i32, i32, i32, i32, u8, [u32; 3], u32) {
    log.push("base_load".into());
    let t = s.read(4) as i32;
    let m80 = now - t;
    let m84 = s.read(4) as i32;
    let m88 = s.read(4) as i32;
    let m8c = s.read(4) as i32;
    let m90 = s.read(1) as u8;
    let mut m94 = [0u32; 3]; for v in m94.iter_mut() { *v = s.read(4) as u32; }
    log.push(format!("resize:{}", count));
    for _ in 0..count { log.push("elem_load".into()); }
    (m80, m84, m88, m8c, m90, m94, count)
}

// ---- v007eff10: package load: exact read order incl. procedureTime read
// twice, 1-byte booleans, stamp->startDay=now-stamp, flags 6 bytes, three
// ref reads, count seam, resize(count,true), per-item 3 words + ref.
pub fn v007eff10(s: &mut Stream, now: u32, count: u32, log: &mut Vec<usize>, start_day: &mut u32) -> Vec<usize> {
    let mut sizes = Vec::new();
    for sz in [4usize, 4, 4, 4, 4, 4, 4, 4, 1, 1, 1, 1, 4, 1] { s.read(sz); sizes.push(sz); }
    let stamp = s.read(4) as u32; sizes.push(4);
    *start_day = now.wrapping_sub(stamp);
    for sz in [4usize, 4, 4, 4] { s.read(sz); sizes.push(sz); }
    s.read(6); sizes.push(6);
    for _ in 0..3 { log.push(0); } // three ref reads (seam)
    for _ in 0..count { for sz in [4usize, 4, 4] { s.read(sz); } log.push(1); }
    sizes
}
