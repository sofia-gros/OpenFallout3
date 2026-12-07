//! Module m05: batch 6 (load lists, element copy, player swap, bounds).
use super::Stream;

// ---- v007ecb30: load: resolve package seam from the id-read seam; owner =
// package's owner seam (null when no package); count seam; per id read:
// skip zero ids; head-insert non-zero ids (old head pushed to a new node).
pub fn v007ecb30(ids: &[u32], package: Option<u32>, owner_of: &dyn Fn(u32) -> Option<u32>) -> (Option<u32>, Option<u32>, Vec<u32>) {
    let owner = package.and_then(owner_of);
    let mut list: Vec<u32> = vec![0];
    for &id in ids {
        if id != 0 {
            if list[0] != 0 { list.insert(1, list[0]); list[0] = id; } else { list[0] = id; }
        }
    }
    (package, owner, list)
}

// ---- v007f1680: element copy assignment: copy the 13 value members in
// body order, then reassign the refcounted pointer: when different, release
// the old (delete seam at zero), store, incref the new. Modelled on a
// (values, ptr, refs) state; returns seam events.
pub fn v007f1680(
    dst_vals: &mut [i32; 11],
    dst_bools: &mut [bool; 2],
    dst_ptr: &mut Option<(u32, i32)>,
    src_vals: [i32; 11],
    src_bools: [bool; 2],
    src_ptr: Option<(u32, i32)>,
    events: &mut Vec<String>,
) {
    *dst_vals = src_vals;
    *dst_bools = src_bools;
    if *dst_ptr != src_ptr {
        if let Some((id, refs)) = *dst_ptr {
            if refs - 1 == 0 { events.push(format!("delete:{}", id)); }
        }
        *dst_ptr = src_ptr;
        if let Some((id, _)) = *dst_ptr { events.push(format!("incref:{}", id)); }
    }
}

// ---- v007fb230: player rotation: when not keeping: pause current into
// pending (notify seam with 1); restore the saved player when present,
// else create one (ctor seam). Open seam on the current player; then close
// + free it and clear current; then promote pending (notify seam with 0).
// Returns the open result.
pub fn v007fb230(
    keep: bool,
    cur: Option<i32>,
    saved: Option<i32>,
    pending: Option<i32>,
    open_ok: bool,
    log: &mut Vec<String>,
) -> (bool, Option<i32>, Option<i32>, Option<i32>) {
    let (mut cur, mut saved, mut pending) = (cur, saved, pending);
    if !keep {
        if let Some(c) = cur {
            log.push(format!("pause:{}", c));
            pending = Some(c);
            cur = None;
        }
        if saved.is_some() {
            cur = saved;
            saved = None;
            log.push("restore_saved".into());
        } else {
            cur = Some(-1);
            log.push("create".into());
        }
    }
    let result = open_ok;
    if let Some(old) = cur {
        log.push(format!("close:{}", old));
        log.push("free".into());
        cur = None;
    }
    if cur.is_none() {
        if let Some(p) = pending {
            cur = Some(p);
            pending = None;
            log.push(format!("resume:{}", p));
        }
    }
    (result, cur, saved, pending)
}

// ---- v007e6200: conditional copy: only when src exists and its gate seam
// passes. Copy five fields; mode 2 copies mode+two floats; mode 3 becomes
// 4, copies one float, zeroes the other, and drains the source list into
// this list via the take seam (head-pull loop); then copy flag and float;
// when the source flag is set, copy it and the four extra fields.
pub fn v007e6200(
    gate: bool,
    mode: i32,
    src_items: Vec<u32>,
    src_flag: bool,
    dst: &mut (i32, f32, f32, Vec<u32>, bool),
    log: &mut Vec<String>,
) {
    if !gate { return; }
    log.push("copy5".into());
    if mode == 2 {
        dst.0 = 2;
        log.push("copy_mode2_floats".into());
    } else if mode == 3 {
        dst.0 = 4;
        dst.2 = 0.0;
        let mut items = src_items;
        while !items.is_empty() {
            let v = items[0];
            dst.3.push(v);
            if items.len() > 1 { items[0] = items[1]; items.remove(1); } else { items.clear(); }
        }
    }
    log.push("copy_flag_float".into());
    if src_flag {
        dst.4 = true;
        log.push("copy_extra4".into());
    }
}

// ---- v007ef850: save: fields a,b,c,d,e,f, then c AGAIN, g, four 1-byte
// fields, l (4B), m (1B), elapsed = clock - time, n,o,p,q, tail 6B, three
// refs, count seam, per item three words + ref.
pub fn v007ef850(
    s: &mut Stream,
    fields: [u32; 12],
    bytes4: [u8; 4],
    m: u8,
    time: u32,
    clock: u32,
    tail: [u8; 6],
    items: &[[u32; 3]],
    refs: &mut Vec<&'static str>,
) {
    for i in [0usize, 1, 2, 3, 4, 5, 2] { s.write(fields[i] as u64, 4); }
    s.write(fields[6] as u64, 4); // g
    for b in bytes4 { s.write(b as u64, 1); }
    s.write(fields[7] as u64, 4); // l
    s.write(m as u64, 1);
    s.write(clock.wrapping_sub(time) as u64, 4);
    for i in [8usize, 9, 10, 11] { s.write(fields[i] as u64, 4); }
    s.write_bytes(&tail);
    for r in ["first", "second", "third"] { refs.push(r); }
    s.write(items.len() as u64, 4); // count seam
    for it in items {
        for v in it { s.write(*v as u64, 4); }
        refs.push("item_object");
    }
}

// ---- v007ee300: select watch entry: when count==0 or the byte flag is 0,
// store the index verbatim and return true. Else clamp the index into
// [0, count-1]; a null entry returns true without changes; when the entry's
// check seam passes: reset seam, apply seam, store the clamped index;
// when it fails return false.
pub fn v007ee300(
    count: i32,
    flag: u8,
    index: i32,
    entry_present: bool,
    check_ok: bool,
    stored: &mut i32,
    log: &mut Vec<String>,
) -> bool {
    if count == 0 || flag == 0 {
        *stored = index;
        return true;
    }
    let last = count - 1;
    let mut i = index;
    if i > last { i = last; } else if i < 0 { i = 0; }
    if !entry_present { return true; }
    if check_ok {
        log.push("reset".into());
        log.push("apply".into());
        *stored = i;
    } else {
        return false;
    }
    true
}

// ---- v007f1830: bounds recompute, exactly as written in the body: the
// first valid entry seeds lo with the componentwise MAX of its points and
// hi with the MIN (valid=2 when both points, else 1); later entries fold
// max into lo and min into hi; no valid points -> empty flag; centre is
// (lo+hi)*0.5 per component, radius is sqrt of the max squared distance
// from the centre over all valid points (ties adopt, >=).
pub fn v007f1830(entries: &[(Option<[f32; 3]>, Option<[f32; 3]>)]) -> Option<([f32; 3], f32)> {
    let n = entries.len();
    if n == 0 { return None; }
    let mut lo = [0.0f32; 3];
    let mut hi = [0.0f32; 3];
    let mut valid = 0i32;
    let mut i = 0usize;
    while i < n {
        let (a, b) = entries[i];
        if a.is_some() && b.is_some() {
            let (a, b) = (a.unwrap(), b.unwrap());
            for k in 0..3 { lo[k] = a[k].max(b[k]); hi[k] = a[k].min(b[k]); }
            valid = 2;
            i += 1;
            break;
        }
        if let Some(a) = a { lo = a; hi = a; valid = 1; i += 1; break; }
        if let Some(b) = b { lo = b; hi = b; valid = 1; i += 1; break; }
        i += 1;
    }
    while i < n {
        let (a, b) = entries[i];
        if let Some(a) = a { for k in 0..3 { lo[k] = lo[k].max(a[k]); hi[k] = hi[k].min(a[k]); } valid += 1; }
        if let Some(b) = b { for k in 0..3 { lo[k] = lo[k].max(b[k]); hi[k] = hi[k].min(b[k]); } valid += 1; }
        i += 1;
    }
    if valid == 0 { return None; }
    let mut mid = [0.0f32; 3];
    for k in 0..3 { mid[k] = (lo[k] + hi[k]) * 0.5; }
    let mut max_dist = 0.0f32;
    for (a, b) in entries {
        for p in [a, b] {
            if let Some(p) = p {
                let d = (mid[0] - p[0]).powi(2) + (mid[1] - p[1]).powi(2) + (mid[2] - p[2]).powi(2);
                if d >= max_dist { max_dist = d; }
            }
        }
    }
    Some((mid, (max_dist as f64).sqrt() as f32))
}

// ---- v007ea710: load: reads 4,4,1,4,4,1,4; sub-load seam; two ref reads;
// bound-object resolve seam; one ref read; count seam + that many ref
// reads head-inserted when non-null; a fresh faction list is allocated,
// filled the same way from id resolves, and deleted again when it ends up
// empty (head null). Returns (form list, faction list or none).
pub fn v007ea710(
    s: &mut Stream,
    form_ids: &[u32],
    faction_ids: &[u32],
    log: &mut Vec<String>,
) -> (Vec<u32>, Option<Vec<u32>>) {
    for sz in [4usize, 4, 1, 4, 4, 1, 4] { s.read(sz); }
    log.push("sub_load".into());
    let _ = s.read(4); let _ = s.read(4);
    log.push("resolve_bound".into());
    let _ = s.read(4);
    let mut forms: Vec<u32> = Vec::new();
    for &id in form_ids { if id != 0 { forms.insert(0, id); } }
    let mut factions: Vec<u32> = Vec::new();
    for &id in faction_ids { if id != 0 { factions.insert(0, id); } }
    if factions.is_empty() {
        log.push("delete_empty_faction_list".into());
        (forms, None)
    } else {
        (forms, Some(factions))
    }
}

// ---- v007e6840: per-frame rebuild: when the cached frame equals the
// clock seam, return false untouched. Else rebuild: clear the array seam,
// count non-null refs, reserve seam, then filter in order: skip null refs,
// refs without a base form, and refs whose base lacks flag bit 14; when
// the ref has info and bit 20 is set, skip when info value > threshold
// seam. Returns true with the accepted list.
pub fn v007e6840(
    cached_frame: &mut i32,
    frame: i32,
    refs: &[(u32, Option<u32>, bool, bool, Option<f32>)],
    threshold: f32,
    log: &mut Vec<String>,
) -> (bool, Vec<u32>) {
    if *cached_frame == frame { return (false, Vec::new()); }
    *cached_frame = frame;
    log.push("clear".into());
    let count = refs.iter().filter(|r| r.0 != 0).count();
    log.push(format!("reserve:{}", count));
    let mut accepted = Vec::new();
    for r in refs {
        if r.0 == 0 { continue; }
        let base_flags = match r.1 { Some(f) => f, None => continue };
        if (base_flags >> 14) & 1 == 0 { continue; }
        if let Some(info) = r.4 {
            if (base_flags >> 20) & 1 == 1 && info > threshold { continue; }
        }
        accepted.push(r.0);
    }
    (true, accepted)
}

// ---- v007ea260: save candidate: seven scalar writes (4,4,1,4,4,1,4), aux
// seam, four form refs, then two counted lists: write each non-null item
// as a ref and backpatch the count at the recorded position seam.
pub fn v007ea260(
    s: &mut Stream,
    scalars: [u32; 5],
    flags: [u8; 2],
    list1: &[u32],
    list2: &[u32],
    refs: &mut Vec<&'static str>,
    patches: &mut Vec<(u32, usize)>,
) {
    s.write(scalars[0] as u64, 4);
    s.write(scalars[1] as u64, 4);
    s.write(flags[0] as u64, 1);
    s.write(scalars[2] as u64, 4);
    s.write(scalars[3] as u64, 4);
    s.write(flags[1] as u64, 1);
    s.write(scalars[4] as u64, 4);
    refs.push("aux");
    for r in ["form08", "form0c", "form14", "form24"] { refs.push(r); }
    let mut c1 = 0u32;
    for &it in list1 { if it != 0 { refs.push("item"); c1 += 1; } }
    patches.push((c1, 1));
    let mut c2 = 0u32;
    for &it in list2 { if it != 0 { refs.push("item"); c2 += 1; } }
    patches.push((c2, 2));
}
