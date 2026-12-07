//! Module m02: batch 3 (search, path step, sizes, ctor, release, save fields).
use super::Stream;

// ---- v007ecf20: gated search: flag off or no target -> false without side
// effects; else publish target seam, maybe run finder seam (when the actor
// predicate holds) with radius constant seam twice, read found seam, clear
// both seams, return found.is_some().
pub fn v007ecf20(
    flag: bool,
    has_target: bool,
    predicate: bool,
    finder: &dyn Fn(&mut Option<u32>),
    seams: &mut (Option<u32>, Option<u32>),
) -> bool {
    if !flag { return false; }
    if !has_target { return false; }
    seams.0 = Some(1); // target published (identity seam)
    if predicate { finder(&mut seams.1); }
    let found = seams.1;
    seams.0 = None;
    seams.1 = None;
    found.is_some()
}

// ---- v007f9ed0: destructor: only when copy-flag set, walk every bucket
// chain and free each key (values are not freed here).
pub fn v007f9ed0(copy: bool, buckets: &[Vec<u32>], freed_keys: &mut Vec<u32>) {
    if copy {
        for bucket in buckets {
            for &key in bucket { freed_keys.push(key); }
        }
    }
}

// ---- v007e3130: path step: no path points or last index -> no-op; else set
// duration from seam, reset elapsed, previous=current, active=false, sample
// seam (sign-aware), commit time/current/index, notify seam.
pub fn v007e3130(
    count: usize,
    index: usize,
    time: f32,
    current: [f32; 3],
    step: f32,
    duration_of: &dyn Fn(f32) -> f32,
    sample: &dyn Fn(f32, f32, bool) -> (f32, [f32; 3]),
    state: &mut (f32, f32, [f32; 3], [f32; 3], usize, bool, u32),
    time_out: &mut f32,
) {
    if count == 0 || index + 1 >= count { return; }
    state.0 = duration_of(time);
    state.1 = 0.0;
    state.3 = current;
    state.5 = false;
    let (next, point) = if step >= 0.0 { sample(time, step, true) } else { sample(time, -step, false) };
    *time_out = next;
    state.2 = point;
    state.4 = next as usize;
    state.6 += 1; // notify seam count
}

// ---- v007eedf0: refresh cached pointer when stamp is set, not -1, and the
// global clock is strictly newer; adopt seam result when non-null and
// different, reset stamp to -1, return true.
pub fn v007eedf0(ptr: Option<u32>, stamp: i32, clock: u32, resolve: &dyn Fn(u32) -> Option<u32>, state: &mut (Option<u32>, i32)) -> bool {
    if let Some(p) = ptr {
        if stamp != -1 && clock > stamp as u32 {
            if let Some(c) = resolve(p) {
                if Some(c) != state.0 {
                    state.0 = Some(c);
                    state.1 = -1;
                    return true;
                }
            }
        }
    }
    false
}

// ---- v007f24d0: save: base seam, elapsed=now-field80, three u32 fields,
// 1-byte field, 12-byte field, count via seam writer, per-element save seam.
pub fn v007f24d0(s: &mut Stream, f80: i32, now: i32, f84: u32, f88: u32, f8c: u32, f90: u8, f94: [u32; 3], count: u32, elems: &mut Vec<u32>, base: &mut dyn FnMut(&mut Stream)) {
    base(s);
    s.write(now.wrapping_sub(f80) as u64, 4);
    s.write(f84 as u64, 4);
    s.write(f88 as u64, 4);
    s.write(f8c as u64, 4);
    s.write(f90 as u64, 1);
    for v in f94 { s.write(v as u64, 4); }
    s.write(count as u64, 4); // count writer seam
    for i in 0..count { elems.push(i); }
}

// ---- v007ea5b0: ctor: refcount seam on the ref arg, id from the post-
// increment global counter seam, packed timestamp from three clock seams
// ((a<<4 | b) <<9 | c), float field from the global float seam.
pub fn v007ea5b0(
    a: i32, has_ref: bool, c: i32, d: i32, e: i32, f: i32,
    counter: &mut u32, clock: (i32, i32, i32), global_float: f32,
    refcounted: &mut bool,
) -> (i32, bool, i32, i32, i32, i32, u32, i32, f32) {
    if has_ref { *refcounted = true; }
    let id = *counter; *counter += 1;
    let v = ((clock.0 << 4) | clock.1) << 9 | clock.2;
    (a, has_ref, c, d, e, f, id, v, global_float)
}

// ---- v007eb0e0: package size: base + (save?6) + 4 + (version>=0x6a ? 1)
// + 0x12 + (conditions ? cond_size+4 : 0).
pub fn v007eb0e0(base: u16, save_flag: bool, version: u32, cond_size: Option<u16>, debug_on: bool, has_header: bool, report: &mut Vec<(u16, u32)>) -> u16 {
    let mut size = base;
    if save_flag { size += 6; }
    size += 4;
    if version >= 0x6a { size += 1; }
    size += 0x12;
    if let Some(cs) = cond_size { size += cs + 4; }
    if debug_on && has_header { report.push((size - base, 0x1cf)); }
    size
}

// ---- v007fb550: duplicate the text (strlen+1 bytes via alloc seam) and
// hand key+copy to the sub-object seam.
pub fn v007fb550(key: i32, text: &str, inserted: &mut Vec<(i32, String)>) {
    let copy = text.to_string(); // allocation seam: strlen+1 bytes incl. NUL
    inserted.push((key, copy));
}

// ---- v007f99f0: when the array pointer is set: release each non-null
// element in order, null the pointer, and free the owner block seam.
// (The original frees the owner struct itself, not the array: kept as seam.)
pub fn v007f99f0(has_array: bool, elems: &[Option<u32>], count: usize, released: &mut Vec<u32>, owner_freed: &mut bool) {
    if has_array {
        for i in 0..count {
            if let Some(v) = elems.get(i).copied().flatten() { released.push(v); }
        }
        *owner_freed = true;
    }
}

// ---- v007f32b0: save fields in order 80,84,90 (4B each); when version
// >= 0x6c also 94,98; then the two referenced form ids (0 when absent)
// through the id-writer seam.
pub fn v007f32b0(s: &mut Stream, fields: [u32; 5], version: u32, ref88: Option<u32>, ref8c: Option<u32>, ids: &mut Vec<u32>, base: &mut dyn FnMut()) {
    base();
    s.write(fields[0] as u64, 4);
    s.write(fields[1] as u64, 4);
    s.write(fields[2] as u64, 4);
    if version >= 0x6c {
        s.write(fields[3] as u64, 4);
        s.write(fields[4] as u64, 4);
    }
    ids.push(ref88.unwrap_or(0));
    ids.push(ref8c.unwrap_or(0));
}
