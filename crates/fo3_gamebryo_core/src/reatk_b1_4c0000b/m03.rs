//! Batch 3 drafts (addresses in MAPPING.md).
use crate::reatk_b1_4c0000b::m01::list_append;

pub type V3 = [f32; 3];
pub fn vsub(a: V3, b: V3) -> V3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
pub fn vcross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// 0x004ca180: gated (flags & 8) normal recompute over 4 groups of 289
/// vertices and 512 index triples (index table is a seam slice). The
/// filter predicate is skipped entirely when no filter object exists.
pub fn recompute_normals<FI, FN, FS>(flags: u32, has_filter: bool,
    pos: &mut [Vec<V3>; 4], disp: &mut [Vec<V3>; 4], cell_flags: &mut [Vec<u8>; 4],
    indices: &[u16], zero: V3, mut inside: FI, mut normalize: FN, mut smooth: FS)
where FI: FnMut(usize) -> bool, FN: FnMut(&mut V3), FS: FnMut(usize) {
    if (flags & 8) == 0 { return; }
    for j in 0..4 {
        for i in 0..289 {
            if !has_filter || inside(i) {
                disp[j][i] = zero;
                cell_flags[j][i] = 0;
            }
        }
        let mut t = 0usize;
        while t < 512 {
            let a = indices[t * 3] as usize;
            let b = indices[t * 3 + 1] as usize;
            let c = indices[t * 3 + 2] as usize;
            t += 1;
            let d1 = vsub(pos[j][b], pos[j][a]);
            let d2 = vsub(pos[j][c], pos[j][b]);
            let mut n = vcross(d1, d2);
            normalize(&mut n);
            if !has_filter || inside(a) {
                disp[j][a][0] += n[0]; disp[j][a][1] += n[1]; disp[j][a][2] += n[2];
            }
            if !has_filter || inside(b) {
                disp[j][b][0] += n[0]; disp[j][b][1] += n[1]; disp[j][b][2] += n[2];
            }
            if !has_filter || inside(c) {
                disp[j][c][0] += n[0]; disp[j][c][1] += n[1]; disp[j][c][2] += n[2];
            }
        }
        smooth(j);
    }
}

pub struct BestTables {
    pub a20: Vec<Option<i32>>,
    pub a30: Vec<Option<Vec<i32>>>,
    pub a40: Vec<Option<Vec<Vec<f32>>>>,
}

/// 0x004cb170: pick the best of 6 weights for (type, idx); index 0
/// selects the a20 entry, any other index selects a30[best-1]. The
/// initial best value is the named constant seam parameter.
pub fn best_entry(table: Option<&BestTables>, ty: u8, idx: u16, initial_best: f32) -> Option<i32> {
    let mut result = None;
    if ty < 4 && idx < 0x121 {
        let mut best = initial_best;
        let mut best_idx: i32 = 0;
        for i in 0..6i32 {
            let mut cur = 0.0f32;
            if let Some(t) = table {
                if let Some(Some(rows)) = t.a40.get(ty as usize) {
                    cur = rows[idx as usize][i as usize];
                }
            }
            if cur > best { best = cur; best_idx = i; }
        }
        if best_idx == 0 {
            if let Some(t) = table { result = t.a20[ty as usize]; }
        } else {
            let j = (best_idx - 1) as usize;
            if j < 6 {
                if let Some(t) = table {
                    if let Some(Some(row)) = t.a30.get(ty as usize) {
                        result = Some(row[j]);
                    }
                }
            }
        }
    }
    result
}

/// 0x004cc400: bounds-checked slot query; the query seam writes its
/// output over the index argument, and that overwritten value is the
/// result on success, 0 on any failure.
pub fn slot_lookup<FQ>(has_table: bool, index: i32, value: i32, mut query: FQ) -> i32
where FQ: FnMut(i32) -> (bool, i32) {
    if has_table && index < 4 && value + 18 < 289 && value - 18 >= 0 {
        let (ok, out) = query(value);
        return if ok { out } else { 0 };
    }
    0
}

/// 0x004d2c10: serialise in tag order: optional object tag, the
/// 3-byte block tag, the byte tag, then one tag per list node until
/// the empty tail node; finish seam last. Events carry the writes.
pub fn serialize_b(obj: Option<i32>, bytes3: [u8; 3], byte1f: u8,
    nodes: &[(Option<i32>, bool)], events: &mut Vec<String>) {
    events.push("init".into());
    if let Some(v) = obj { events.push(format!("w2:4d414e54:{}", v)); }
    events.push(format!("w3:4d414e48:{:?}", bytes3));
    events.push(format!("w2b:4d414e53:{}", byte1f));
    for (item, has_next) in nodes {
        if !has_next && item.is_none() { break; }
        events.push(format!("w2:4d414e47:{}", item.unwrap_or(0)));
    }
    events.push("finish".into());
}

/// 0x004daae0: the extra-list count seam wins when non-zero; otherwise
/// resolve a target (extra seam, then the parent's when not flagged),
/// skipping the sentinel target, and return its field 0x18.
pub fn resolve_value<FC, FT>(flags: u8, parent_target: Option<i32>, sentinel: i32,
    field18: &dyn Fn(i32) -> i32, mut count: FC, mut target: FT) -> i32
where FC: FnMut() -> i32, FT: FnMut() -> Option<i32> {
    let mut result = count();
    if result == 0 {
        let mut t = target();
        if t.is_none() && (flags & 1) == 0 {
            t = parent_target;
        }
        if let Some(tv) = t {
            if tv != sentinel { result = field18(tv); }
        }
    }
    result
}

/// 0x004c2f50: shader init sequence with the exact tag constants and
/// order; returns the init-passes seam result.
pub fn shader_init<FR, FL, FT, FM, FG, FI>(events: &mut Vec<String>,
    mut reset: FR, mut load: FL, mut tag: FT, mut setup: FM, mut reg: FG, mut init: FI) -> bool
where FR: FnMut(), FL: FnMut(u32), FT: FnMut(usize, u32), FM: FnMut(u32, u32),
      FG: FnMut(u32, u32), FI: FnMut() -> bool {
    reset();
    load(0x54534c57);
    for i in 0..2usize { tag(i, 0x4d414e46 + i as u32); }
    setup(0x4c444f4d, 0x54444f4d);
    reg(0x4d414e54, 6);
    let _ = events;
    init()
}

/// 0x004d61f0: lock, run the scope seam, unlock; lock again and walk
/// the refs: reset each, and for flagged (bit 6 of the shifted flags)
/// refs with loaded 3D and a present process, attach through the
/// process node seam and set its flag; final unlock.
pub fn process_refs<FG, FA>(items: &[Option<(i32, u32, bool)>], lock_count: &mut i32,
    events: &mut Vec<String>, mut get_process: FG, mut attach: FA)
where FG: FnMut() -> Option<i32>, FA: FnMut(i32, i32) {
    events.push("lock".into());
    events.push("scope".into());
    *lock_count -= 1;
    if *lock_count == 0 { events.push("cas-release".into()); }
    events.push("lock".into());
    for item in items {
        let Some((id, form_flags, has3d)) = item else { continue };
        events.push(format!("reset:{}", id));
        if ((form_flags >> 6) & 1) != 0 && *has3d {
            if let Some(p) = get_process() {
                attach(p, *id);
                events.push("proc-flag".into());
            }
        }
    }
    *lock_count -= 1;
    if *lock_count == 0 { events.push("cas-release".into()); }
}

/// 0x004db2a0: null visitor returns at once; otherwise under the lock,
/// items passing their check with neither bit5 nor bit11 set are
/// visited in list order.
pub fn visit_items<FC, FV>(has_visitor: bool, items: &[Option<(i32, u32)>],
    lock_count: &mut i32, events: &mut Vec<String>, mut check: FC, mut visit: FV)
where FC: FnMut(i32) -> bool, FV: FnMut(i32) {
    if !has_visitor { return; }
    events.push("lock".into());
    for item in items {
        if let Some((id, bits)) = item {
            if check(*id) && (*bits >> 5) & 1 == 0 && (*bits >> 11) & 1 == 0 {
                visit(*id);
            }
        }
    }
    *lock_count -= 1;
    if *lock_count == 0 { events.push("cas-release".into()); }
}

pub struct LandFields { pub f18: i32, pub f1c: u16, pub f1e: u8, pub f1f: u8 }

/// 0x004d2d90: failed cast returns; the destination list is cleared,
/// the base copy seam runs, scalar fields copy in body order, then the
/// source list items append with the shared list-append trace.
pub fn copy_land<FC, FB>(cast: Option<(LandFields, Vec<(Option<i32>, bool)>)>,
    dest_list: &mut Vec<Option<i32>>, events: &mut Vec<String>,
    mut clear: FC, mut base_copy: FB) -> Option<LandFields>
where FC: FnMut(), FB: FnMut() {
    let (fields, src_nodes) = cast?;
    clear();
    base_copy();
    let out = LandFields { f18: fields.f18, f1c: fields.f1c, f1e: fields.f1e, f1f: fields.f1f };
    for (item, has_next) in &src_nodes {
        if !has_next && item.is_none() { break; }
        if let Some(v) = item {
            list_append(dest_list, *v, events);
        }
    }
    Some(out)
}

pub struct DofFields { pub v1c: f32, pub v20: f32, pub v24: f32, pub v28: f32,
    pub mode: i32, pub strength: f32, pub start: f32 }

/// 0x004c29d0: construct the depth-of-field effect (start -10001.0,
/// target empty) and append it to the manager list; always returns it.
pub fn create_dof(v20: f32, v24: f32, mode: i32, strength: f32, v28: f32, v1c: f32,
    list: &mut Vec<Option<i32>>, events: &mut Vec<String>, id: i32) -> DofFields {
    let f = DofFields { v1c, v20, v24, v28, mode, strength, start: -10001.0 };
    list_append(list, id, events);
    f
}

/// 0x004c4ca0: positive count ensures the item exists (create seam),
/// configures it with the arguments and clears the dirty field; zero
/// count configures an existing item with zeros.
pub fn update_item<FC, FS>(ptr: &mut Option<i32>, dirty: &mut i32, a1: i32, a2: u32, a3: i32,
    mut create: FC, mut configure: FS)
where FC: FnMut() -> i32, FS: FnMut(i32, i32, u32, i32) {
    if a2 > 0 {
        if ptr.is_none() { *ptr = Some(create()); }
        configure(ptr.unwrap(), a1, a2, a3);
        *dirty = 0;
    } else if let Some(p) = *ptr {
        configure(p, 0, 0, 0);
    }
}

/// 0x004d6120: under the lock, items whose info byte equals 0x1e fetch
/// a value through their sub seam and publish it (flag 0) when present.
pub fn locked_publish<FG, FP>(items: &[Option<(i32, u8)>], lock_count: &mut i32,
    events: &mut Vec<String>, mut get: FG, mut publish: FP)
where FG: FnMut(i32) -> Option<i32>, FP: FnMut(i32, i32, i32) {
    events.push("lock".into());
    for item in items {
        if let Some((id, byte)) = item {
            if *byte == 0x1e {
                if let Some(v) = get(*id) { publish(*id, v, 0); }
            }
        }
    }
    *lock_count -= 1;
    if *lock_count == 0 { events.push("cas-release".into()); }
}
