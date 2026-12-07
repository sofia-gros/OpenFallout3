//! Module m06: batch 7 (frame copy, best-actor scan, stepping, loads).
use super::Stream;

// ---- v007f9be0: video frame pump: do-frame seam; when the tile query seam
// first succeeds, loop: copy seam with flags (copyAll ? 0x80000000 : 0)|3,
// unlock the LAST texture seam, re-query; result starts at 1 and takes the
// last copy result; returns result != 0.
pub fn v007f9be0(copy_all: bool, tiles: &[i32], log: &mut Vec<String>) -> bool {
    log.push("do_frame".into());
    let mut result = 1i32;
    let flags = if copy_all { 0x8000_0000u32 } else { 0 } | 3;
    for &r in tiles {
        result = r;
        log.push(format!("copy:flags={:#x}", flags));
        log.push("unlock_last".into());
    }
    result != 0
}

// ---- v007ede60: best-actor scan: gated by the manager flag and the
// target predicate seam. Walk the list; a null item stops the walk. For
// each actor compute the distance seam; persistent or check-seam actors go
// through the purge seam (which may rewrite the list) and the walk restarts
// from the head; otherwise keep the strictly closest. Returns the best id.
pub fn v007ede60(
    enabled: bool,
    target_ok: bool,
    mut list: Vec<u32>,
    dist: &dyn Fn(u32) -> f32,
    persistent: &dyn Fn(u32) -> bool,
    purge: &dyn Fn(u32, Vec<u32>) -> Vec<u32>,
) -> Option<u32> {
    if !(enabled && target_ok) { return None; }
    let mut best_dist = f32::MAX; // global threshold seam value
    let mut best: Option<u32> = None;
    let mut i = 0usize;
    while i < list.len() {
        let actor = list[i];
        if actor == 0 { break; }
        i += 1;
        let d = dist(actor);
        if persistent(actor) {
            list = purge(actor, list);
            i = 0;
        } else if best_dist > d {
            best_dist = d;
            best = Some(actor);
        }
    }
    best
}

// ---- v007ed2d0: save: base seam; writes 1,1,12,4,1,1,1 bytes, two refs,
// then the counted list (non-null items as refs, count backpatched seam).
pub fn v007ed2d0(s: &mut Stream, vals: [u32; 2], bytes: [u8; 5], items: &[u32], refs: &mut Vec<&'static str>, patches: &mut Vec<u32>, base: &mut dyn FnMut(&mut Stream)) {
    base(s);
    s.write(bytes[0] as u64, 1);
    s.write(bytes[1] as u64, 1);
    s.write(vals[0] as u64, 12);
    s.write(vals[1] as u64, 4);
    s.write(bytes[2] as u64, 1);
    s.write(bytes[3] as u64, 1);
    s.write(bytes[4] as u64, 1);
    refs.push("ref_a0");
    refs.push("ref_a4");
    let mut count = 0u32;
    for &it in items { if it != 0 { refs.push("item"); count += 1; } }
    patches.push(count);
}

// ---- v007edd50 / v007edc30 / v007eccc0: resolve-and-prune variants.
// edd50: base seam, resolve two side refs (null stays null), prune list.
// edc30: no side refs resolved first; instead after the prune, resolve the
// a4 ref (type B seam) then the a0 ref (type A seam).
// eccc0: prune list, then store the target's slot result seam in field 04.
pub fn v007edd50(side: [Option<u32>; 2], items: Vec<Option<u32>>, resolve: &dyn Fn(u32) -> Option<u32>, log: &mut Vec<String>) -> ([Option<u32>; 2], Vec<Option<u32>>) {
    log.push("base".into());
    let side = [side[0].and_then(resolve), side[1].and_then(resolve)];
    let (_, list) = super::m04::prune_resolve(None, items, resolve, log);
    (side, list)
}
pub fn v007edc30(side: [Option<u32>; 2], items: Vec<Option<u32>>, resolve: &dyn Fn(u32) -> Option<u32>, log: &mut Vec<String>) -> ([Option<u32>; 2], Vec<Option<u32>>) {
    log.push("base".into());
    let (_, list) = super::m04::prune_resolve(None, items, resolve, log);
    let side = [side[0].and_then(resolve), side[1].and_then(resolve)];
    (side, list)
}
pub fn v007eccc0(items: Vec<Option<u32>>, resolve: &dyn Fn(u32) -> Option<u32>, slot_result: i32, log: &mut Vec<String>) -> (Vec<Option<u32>>, i32) {
    let (_, list) = super::m04::prune_resolve(None, items, resolve, log);
    (list, slot_result)
}

// ---- v007ee450: index stepping with wrap rules (transliterated).
// State: (forward unk0c, index unk34, count unk24, alt unk2c, alt_index
// unk30, key unk10). wraps comes from the flag object seam.
pub struct StepState {
    pub forward: bool,
    pub index: i32,
    pub count: u32,
    pub alt: bool,
    pub alt_index: i32,
    pub key: i32,
}
pub fn v007ee450(
    st: &mut StepState,
    wraps: bool,
    apply: bool,
    try_index: &dyn Fn(i32) -> bool,
    accepts: &dyn Fn(usize) -> bool,
) -> bool {
    let mut apply = apply;
    loop {
        let mut next = st.index;
        let current = st.index;
        let mut ok = true;
        if st.forward {
            next += 1;
            if next == st.count as i32 {
                if !wraps {
                    next = 0;
                    ok = false;
                } else if st.alt {
                    next = st.alt_index;
                } else if st.count == 1 {
                    next = 0;
                    st.forward = false;
                } else {
                    next -= 2;
                    st.forward = false;
                }
            }
        } else {
            next -= 1;
            if next == -1 {
                if wraps {
                    next = 0;
                    if !st.alt {
                        st.forward = true;
                        next = (st.count != 1) as i32;
                    } else {
                        ok = next != 0;
                    }
                } else {
                    next = 0;
                    ok = false;
                }
            }
        }
        if !apply {
            st.index = next;
            return ok;
        }
        if next == current || try_index(next) { return ok; }
        let count = st.count;
        let mut others = count - 1;
        for i in 0..count {
            if i != st.index as u32 && !accepts(i as usize) { others -= 1; }
        }
        if others > 0 { return ok; }
        apply = false;
    }
}

// ---- v007f9fe0: texture creation fallback: try (usage 0x200, pool 0);
// on failure retry with (usage 0, pool 1) — the body's two bool locals are
// both false, fixing those values. On success of either, lock and zero
// height rows of width*bpp bytes advancing by pitch, then unlock.
pub fn v007f9fe0(
    create_results: [bool; 2],
    lock_ok: bool,
    width: u32,
    bpp: u32,
    height: u32,
    pitch: u32,
    log: &mut Vec<String>,
) -> bool {
    let created = if create_results[0] {
        log.push("create:usage=0x200,pool=0".into());
        true
    } else if create_results[1] {
        log.push("create:usage=0,pool=1".into());
        true
    } else {
        false
    };
    if created && lock_ok {
        let row_size = width * bpp;
        for y in 0..height {
            log.push(format!("zero_row:{}:{}", y, row_size));
            let _ = pitch;
        }
        log.push("unlock".into());
    }
    created
}

// ---- v007fa6c0: module load: empty name -> false. Resolve path seam; on
// miss, prefix with the default directory seam. Flags: (check||force) and
// stat seam succeeds and (timestamp <= global seam or force) -> 0x2000;
// caller on another thread seam -> worker + 0x8000000. Begin seam, load
// seam; failure: error seam unless quiet, state=0, success=false. Worker
// wakes the manager seam. End seam always. Returns success.
pub fn v007fa6c0(
    name: &str,
    quiet: bool,
    check: bool,
    force: bool,
    resolved: Option<String>,
    stat_ts: Option<i32>,
    global_ts: i32,
    other_thread: bool,
    load_ok: bool,
    state: &mut i32,
    log: &mut Vec<String>,
) -> (bool, u32, Option<String>) {
    if name.is_empty() { return (false, 0, None); }
    let path = match resolved {
        Some(p) => p,
        None => format!("<default_dir>{}", name),
    };
    let mut flags = 0u32;
    if (check || force) {
        if let Some(ts) = stat_ts {
            if ts <= global_ts || force { flags = 0x2000; }
        }
    }
    let worker = other_thread;
    if worker { flags |= 0x800_0000; }
    log.push("begin".into());
    let mut success = true;
    if !load_ok {
        if !quiet { log.push(format!("error:{}", name)); }
        *state = 0;
        success = false;
    }
    if worker { log.push("wake".into()); }
    log.push("end".into());
    (success, flags, Some(path))
}

// ---- v007e2090: path flag probe: without a path: build a filter from the
// flags, probe the triangle at the actor seam (flag 0x1000 feeds f10),
// run the trace seam, return any of f8/f9/f10. With a path: when the path
// already contains the flags return true; else step t by 0.5 while
// t < count-1, probing each segment the same way, true on any hit.
pub fn v007e2090(
    has_path: bool,
    path_contains: bool,
    path_count: u32,
    probe: &dyn Fn(f32) -> (bool, bool, bool),
) -> bool {
    if !has_path {
        let (f8, f9, f10) = probe(0.0);
        return f8 || f9 || f10;
    }
    if path_contains { return true; }
    let mut t = 0.0f32;
    while t < path_count as f32 - 1.0 {
        let (f8, f9, f10) = probe(t);
        if f8 || f9 || f10 { return true; }
        t += 0.5;
    }
    false
}
