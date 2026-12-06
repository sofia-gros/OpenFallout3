//! Batch 4 drafts (addresses in MAPPING.md).

/// 0x004d7360: when the global current object exists, call its final
/// slot (seam).
pub fn call_current_slot<FC>(current: Option<i32>, mut call: FC)
where FC: FnMut(i32) {
    if let Some(c) = current { call(c); }
}

/// 0x004d3260: 1 when none of flag bits 3, 6, 7, 8 is set (checked in
/// that short-circuit order), else 0.
pub fn any_flag_clear(flags: u32) -> i32 {
    if ((flags >> 3) & 1) != 0 || ((flags >> 6) & 1) != 0
        || ((flags >> 7) & 1) != 0 || ((flags >> 8) & 1) != 0 {
        return 0;
    }
    1
}

/// 0x004c4d60: same trace as the sibling update (0x004c4ca0) with its
/// own configure callee; delegated to the shared model.
pub fn update_item_b<FC, FS>(ptr: &mut Option<i32>, dirty: &mut i32, a1: i32, a2: u32, a3: i32,
    create: FC, configure: FS)
where FC: FnMut() -> i32, FS: FnMut(i32, i32, u32, i32) {
    crate::reatk_b1_4c0000b::m03::update_item(ptr, dirty, a1, a2, a3, create, configure);
}

pub struct PtrArray { pub data: Vec<Option<i32>>, pub count: usize, pub cap: u32 }

/// 0x004d9280: with a live self, the node seam receives the item
/// before the append and the item's field-0x14 address after it; the
/// array grows by the grow seam (amount 4) when count reaches
/// cap & 0x3fffffff; the owner field is stored last.
pub fn add_item<FG, FA, FL>(self_present: bool, arr: &mut PtrArray, x: Option<i32>,
    x_field14: i32, stored: &mut Option<i32>, events: &mut Vec<String>,
    mut get_node: FG, mut node_add: FA, mut node_link: FL)
where FG: FnMut() -> Option<i32>, FA: FnMut(i32, Option<i32>), FL: FnMut(i32, Option<i32>) {
    if self_present {
        if let Some(n) = get_node() { node_add(n, x); }
    }
    if arr.count as u32 == (arr.cap & 0x3fffffff) {
        events.push("grow:4".into());
        arr.cap += 4;
        arr.data.resize(arr.cap as usize, None);
    }
    if arr.data.len() <= arr.count { arr.data.resize(arr.count + 1, None); }
    arr.data[arr.count] = x;
    arr.count += 1;
    if self_present {
        if let Some(n) = get_node() {
            node_link(n, if x.is_some() { Some(x_field14) } else { None });
        }
    }
    *stored = x;
}

/// 0x004c3050: climate difference chain: cast, base compare, the two
/// sun textures in order, the stars model, the weather list, then the
/// 6-byte time settings; first difference wins.
pub fn climate_differs<FB, FW>(cast_ok: bool, mut base: FB,
    sun: [bool; 2], stars: bool, mut weather: FW, time_a: [u8; 6], time_b: [u8; 6]) -> bool
where FB: FnMut() -> bool, FW: FnMut() -> bool {
    if !cast_ok { return true; }
    if base() { return true; }
    for i in 0..2 { if sun[i] { return true; } }
    if stars { return true; }
    if weather() { return true; }
    if time_a != time_b { return true; }
    false
}

pub struct FlagObj { pub f25: u8 }

/// 0x004d75b0: forward the flags to the global seam first; a zero
/// global field clears f25; the top bit runs helper A, clears f25
/// bit0 and notifies with the same value; the next bit runs helper B
/// and notifies with 0x70000000.
pub fn apply_flags<FG, FA, FB, FN>(obj: &mut FlagObj, flags: u32, global48: i32,
    events: &mut Vec<String>, mut global_set: FG, mut help_a: FA, mut help_b: FB, mut notify: FN)
where FG: FnMut(u32), FA: FnMut(i32), FB: FnMut(i32), FN: FnMut(u32) {
    global_set(flags);
    if global48 == 0 { obj.f25 = 0; }
    if (flags & 0x80000000) != 0 {
        help_a(0);
        obj.f25 &= 0xfe;
        notify(0x80000000);
    }
    if (flags & 0x40000000) != 0 {
        help_b(0);
        notify(0x70000000);
    }
    let _ = events;
}

/// 0x004c1230: task state machine. States 0/5: CAS to 6 then run.
/// State 1: CAS to 6, incref, enqueue, run, decref (delete at zero is
/// the seam's business, event recorded). State 2: spin while the state
/// reads 3. States 3/4: false. State 6 and any other: true.
pub fn task_dispatch<FR, FC, FRU, FE>(mut read_state: FR, mut cas: FC,
    mut run: FRU, mut enqueue: FE, events: &mut Vec<String>) -> bool
where FR: FnMut() -> i32, FC: FnMut(i32, i32) -> bool, FRU: FnMut(i32), FE: FnMut() {
    loop {
        let state = read_state();
        match state {
            0 | 5 => {
                if cas(state, 6) { run(state); return true; }
            }
            1 => {
                if cas(state, 6) {
                    events.push("incref".into());
                    enqueue();
                    run(state);
                    events.push("decref".into());
                    return true;
                }
            }
            2 => {
                while read_state() == 3 { events.push("sleep0".into()); }
            }
            3 | 4 => return false,
            _ => return true,
        }
    }
}

/// 0x004c1a50: count the entries whose dispatch seam reports failure;
/// iteration ends when the iterator flags gain bit 1 (value 2).
pub fn count_failed<FN, FD>(mut next: FN, mut dispatch: FD) -> i32
where FN: FnMut() -> (bool, Option<i32>, u8), FD: FnMut(i32) -> bool {
    let mut count = 0;
    loop {
        let (found, task, flags) = next();
        if found {
            if let Some(t) = task {
                if !dispatch(t) { count += 1; }
            }
        }
        if (flags & 2) != 0 { break; }
    }
    count
}

pub struct NormalData {
    pub normals: Option<Vec<[f32; 3]>>,
    pub res_valid: bool,
    pub locked: Option<Vec<[f32; 3]>>,
}

/// 0x004cae90: normal fetch with three sources in order: the cache
/// table, the first geometry's own normals, then a locked read through
/// the resource (begin seam with mode 1, unlock seam after). Every
/// miss falls back to (0, 0, 1).
pub fn fetch_normal<FB, FE>(cache: Option<(usize, Option<Vec<Option<Vec<[f32; 3]>>>>,
    Option<Vec<Option<NormalData>>>)>, i: usize, j: usize,
    mut begin: FB, mut end: FE) -> [f32; 3]
where FB: FnMut(i32) -> bool, FE: FnMut() {
    let fallback = [0.0, 0.0, 1.0];
    let Some((count, normals, shapes)) = cache else { return fallback };
    if count == 0 { return fallback; }
    if let Some(table) = &normals {
        if let Some(Some(rows)) = table.get(i) {
            return rows[j];
        }
    }
    if let Some(shapes) = &shapes {
        if let Some(Some(d)) = shapes.get(i) {
            if let Some(n) = &d.normals {
                return n[j];
            }
            if d.res_valid && begin(1) {
                let v = d.locked.as_ref().map(|l| l[j]).unwrap_or(fallback);
                end();
                return v;
            }
        }
    }
    fallback
}

/// 0x004d4690: the first child, or nothing when the count is zero.
pub fn first_child(children: &[i32], count: usize) -> Option<i32> {
    if count == 0 { return None; }
    children.first().copied()
}

/// 0x004da900: gated map lookup: both the sub-object and the key must
/// exist, and the key tag must equal one of the two global seam
/// values; a found non-empty value wins, otherwise the create seam
/// result is returned.
pub fn map_get_or_create<FL, FC>(has_sub: bool, key: Option<(i32, i32)>,
    globals: (i32, i32), mut lookup: FL, mut create: FC) -> Option<i32>
where FL: FnMut(i32) -> Option<i32>, FC: FnMut(i32) -> i32 {
    let (_, tag) = key?;
    if !has_sub { return None; }
    if tag != globals.0 && tag != globals.1 { return None; }
    if let Some(v) = lookup(tag) {
        return Some(v);
    }
    Some(create(tag))
}

pub struct FadeState {
    pub f0c: f32, pub f14: f32, pub f24: f32, pub f2c: f32,
    pub flag08: bool, pub has_sub: bool, pub other: Option<i32>, pub own: i32,
}

/// 0x004c2170: fade update. Only when f0c or f24 is positive and the
/// sub-object exists: a start below -10000 is replaced by the global
/// seam value; with a pending other object, the ratio decides between
/// the blend seam and clearing + direct dispatch; dispatch is the
/// two-arg call when flag08 is set, else the three-arg call.
pub fn update_fade<FB, FA, FC>(st: &mut FadeState, global: f32, events: &mut Vec<String>,
    mut blend: FB, mut call_a: FA, mut call_c: FC)
where FB: FnMut(f32), FA: FnMut(f32, f32), FC: FnMut(f32, f32, i32) {
    if st.f0c > 0.0 || st.f24 > 0.0 {
        if !st.has_sub { return; }
        if st.f14 < -10000.0 { st.f14 = global; }
        if st.other.is_some() {
            let r = (global - st.f14) / st.f2c;
            if r < 1.0 {
                blend(r);
                return;
            }
            st.f24 = 0.0;
            st.other = None;
            if st.flag08 { call_a(st.f14, st.f0c); } else { call_c(st.f14, st.f0c, st.own); }
            return;
        }
        if st.flag08 { call_a(st.f14, st.f0c); } else { call_c(st.f14, st.f0c, st.own); }
    }
    let _ = events;
}
