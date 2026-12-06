//! Batch 5 drafts (addresses in MAPPING.md).

pub struct CellFields {
    pub flags: u8, pub fdc: i32, pub fd8: i32, pub f4c: f32,
    pub interior: bool,
    pub lighting: Option<[u8; 44]>, pub coords: Option<[u8; 12]>,
}

/// 0x004d49b0: cell difference chain in body order: cast, base,
/// flags, fdc, fd8, f4c, then interior lighting (44 bytes, only when
/// both sides have it) or exterior coords (12 bytes, same rule), the
/// extra seam, and finally the regions seam result.
pub fn cell_differs<FB, FE, FR>(cast_ok: bool, a: &CellFields, b: &CellFields,
    mut base: FB, mut extra: FE, mut regions: FR) -> bool
where FB: FnMut() -> bool, FE: FnMut() -> bool, FR: FnMut() -> bool {
    if !cast_ok { return true; }
    if base() { return true; }
    if a.flags != b.flags { return true; }
    if a.fdc != b.fdc { return true; }
    if a.fd8 != b.fd8 { return true; }
    if a.f4c != b.f4c { return true; }
    if a.interior {
        if let (Some(x), Some(y)) = (a.lighting, b.lighting) {
            if x != y { return true; }
        }
    } else if let (Some(x), Some(y)) = (a.coords, b.coords) {
        if x != y { return true; }
    }
    if extra() { return true; }
    regions()
}

/// 0x004ddd90: hash-map insert: on a key match in the bucket chain,
/// assign into the existing item and return; otherwise create, set,
/// link at the bucket head and grow the count.
pub fn map_insert_b<FH, FE, FN, FS>(buckets: &mut Vec<Vec<(i32, i32)>>, count: &mut usize,
    key: i32, value: i32, mut hash: FH, mut equal: FE, mut new_item: FN, mut set_value: FS)
where FH: FnMut(i32) -> usize, FE: FnMut(i32, i32) -> bool,
      FN: FnMut() -> i32, FS: FnMut(i32, i32, i32) {
    let index = hash(key);
    for entry in buckets[index].iter_mut() {
        if equal(key, entry.0) {
            entry.1 = value;
            return;
        }
    }
    let item = new_item();
    set_value(item, key, value);
    buckets[index].insert(0, (key, value));
    *count += 1;
}

/// 0x004de3b0: with a child, forward the value to the second sub-object
/// first, then to the first with the value's address (modelled as a
/// second event carrying the same value).
pub fn child_forward_b(has_child: bool, value: i32, events: &mut Vec<String>) {
    if has_child {
        events.push(format!("second:{}", value));
        events.push(format!("first:{}", value));
    }
}

pub struct Emitter {
    pub volume: f32, pub time: f32, pub mode: i32, pub range: f32,
    pub min_dist: f32, pub max_dist: f32,
    pub source: Option<Option<String>>,
}

/// 0x004c2330: play when volume > 0; a time below -10000 is replaced
/// by the global seam value; with a source, prepare it and play by
/// name (the default-name seam string when unnamed), else play ranged.
pub fn play_emitter<FP, FN, FR>(e: &mut Emitter, global_time: f32, default_name: &str,
    events: &mut Vec<String>, mut prepare: FP, mut named: FN, mut ranged: FR)
where FP: FnMut(), FN: FnMut(f32, i32, f32, String), FR: FnMut(f32, i32, f32, f32, f32) {
    if e.volume > 0.0 {
        if e.time < -10000.0 { e.time = global_time; }
        match &e.source {
            Some(name) => {
                prepare();
                let n = name.clone().unwrap_or_else(|| default_name.to_string());
                named(e.volume, e.mode, e.range, n);
            }
            None => {
                ranged(e.volume, e.mode, e.range, e.min_dist, e.max_dist);
            }
        }
    }
    let _ = events;
}

pub struct DefaultObj {
    pub zeros: [i32; 5], pub ptr_null: bool, pub range: (f32, f32),
    pub boxes: [f32; 4], pub arr: [i32; 8], pub fa0: f32, pub f50: i32,
}

/// 0x004d0220: default construction: five zero fields, empty smart
/// pointer, range (FLT_MAX, -FLT_MAX), four copies of the global box
/// seam value, a zeroed 8-int array, fA0 = 0 and f50 = 0.
pub fn default_construct(global_box: f32) -> DefaultObj {
    DefaultObj { zeros: [0; 5], ptr_null: true,
        range: (f32::MAX, -f32::MAX), boxes: [global_box; 4],
        arr: [0; 8], fa0: 0.0, f50: 0 }
}

/// 0x004dce00: apply the argument to every ref of child group 0 in
/// reverse order; then walk group 7 forward: node-or-exact-kind
/// children have their leaves converted (seam) and applied only when
/// active. (A null conversion result is dereferenced by the original;
/// that undefined case is modelled as a skip, see MAPPING.)
pub fn apply_to_groups<FR, FI>(group0: &[Option<i32>],
    group7: &[(bool, bool, Vec<Option<i32>>)], arg: i32, events: &mut Vec<String>,
    mut to_ref: FR, mut is_active: FI)
where FR: FnMut(i32) -> Option<i32>, FI: FnMut(i32) -> bool {
    let _ = arg;
    for child in group0.iter().rev() {
        if let Some(c) = child {
            if let Some(r) = to_ref(*c) {
                events.push(format!("apply:{}", r));
            }
        }
    }
    for (present, is_node_or_kind, leaves) in group7 {
        if !present { continue; }
        if !is_node_or_kind { continue; }
        for leaf in leaves {
            if let Some(l) = leaf {
                if let Some(r) = to_ref(*l) {
                    if is_active(r) {
                        events.push(format!("apply:{}", r));
                    }
                }
            }
        }
    }
}

/// 0x004df8d0: cell description formatting: interior cells use the
/// short form; exterior cells name their worldspace with coordinates,
/// or report an invalid worldspace.
pub fn describe_cell(interior: bool, name: &str, id: u32, pos: (i32, i32),
    world: Option<(&str, u32)>) -> String {
    if interior {
        return format!("'{}' ({:08X})", name, id);
    }
    match world {
        Some((wn, wid)) => format!("'{}' ({:08X}) ({}, {}) in WorldSpace '{}' ({:08X})",
            name, id, pos.0, pos.1, wn, wid),
        None => format!("'{}' ({:08X}) Invalid WorldSpace", name, id),
    }
}

/// 0x004d3c10: the base seam runs first with the argument; then the
/// tail slot (arg 1) fires only when bit14 is clear, bit1 is set, the
/// byte flag bit0 is clear, and the sub-object exists.
pub fn gated_tail<FB, FT>(flags: u32, flag24: u8, has_sub: bool, arg: i32,
    mut base: FB, mut tail: FT)
where FB: FnMut(i32), FT: FnMut(i32) {
    base(arg);
    if ((flags >> 14) & 1) != 0 { return; }
    if ((flags >> 1) & 1) == 0 { return; }
    if (flag24 & 1) != 0 { return; }
    if !has_sub { return; }
    tail(1);
}

pub enum StartNode { Internal(Vec<usize>), Leaf }

/// 0x004d7050: start the object's controller (found through the type
/// seam) with the standard params, then recurse into node children in
/// order. A null object returns at once.
pub fn start_tree(nodes: &[StartNode], ctrls: &[Option<i32>], root: Option<usize>,
    time: f32, events: &mut Vec<String>, start: &mut dyn FnMut(i32, f32)) {
    let Some(idx) = root else { return };
    if let Some(c) = ctrls[idx] {
        start(c, time);
        events.push(format!("start:{}:{}", c, time));
    }
    if let StartNode::Internal(children) = &nodes[idx] {
        let children = children.clone();
        for ch in children { start_tree(nodes, ctrls, Some(ch), time, events, start); }
    }
}

pub struct PairObj { pub f24: u8, pub pair: Option<(i32, i32)> }

/// 0x004d34f0: resync the helper when the settings bit1 is clear, the
/// value is zero, or forced. A non-zero value notifies 0x40000000 and,
/// unless f24 bit0 is set, a range notify (0x20000000 when both pair
/// components + 0x80 fit in a byte as unsigned, else 0x10000000). A
/// zero value notifies 0x70000000 on the other slot.
pub fn set_pair_flags<FH, FN>(obj: &PairObj, value: i32, force: bool, settings_bit1: bool,
    mut helper: FH, mut notify: FN)
where FH: FnMut(i32), FN: FnMut(&str, u32) {
    if !settings_bit1 || value == 0 || force {
        helper(value);
    }
    if value != 0 {
        notify("a", 0x40000000);
        if (obj.f24 & 1) == 0 {
            let (first, second) = obj.pair.unwrap_or((0, 0));
            if (first.wrapping_add(0x80) as u32) <= 0xff && (second.wrapping_add(0x80) as u32) <= 0xff {
                notify("a", 0x20000000);
            } else {
                notify("a", 0x10000000);
            }
        }
    } else {
        notify("b", 0x70000000);
    }
}

pub struct LockedVal { pub found: i32, pub result: i32 }

/// 0x004d55b0: under the lock, initialise the default point once
/// (guard flag seam, modelled by `guard`); when the holder seam finds
/// nothing and the flag bit0 is clear, a present child supplies the
/// result, which is also stored to the global seam slot. Unlock in
/// both paths; the found path returns the holder value.
pub fn locked_value<FF, FC>(flags: u32, guard: &mut bool, has_child: bool,
    lock_count: &mut i32, events: &mut Vec<String>, mut find: FF, mut child_val: FC) -> i32
where FF: FnMut() -> i32, FC: FnMut() -> i32 {
    events.push("lock".into());
    if !*guard {
        *guard = true;
        events.push("init-point".into());
    }
    let mut result = 0;
    let found = find();
    if found == 0 && (flags & 1) == 0 {
        if has_child {
            result = child_val();
            events.push(format!("global-store:{}", result));
        }
        *lock_count -= 1;
        if *lock_count == 0 { events.push("cas-release".into()); }
        return result;
    }
    *lock_count -= 1;
    if *lock_count == 0 { events.push("cas-release".into()); }
    found
}

/// 0x004d5760: create the scratch texture: output cleared first;
/// guards (owner, its flag bit0, the global context) return 0. The
/// globals are set (busy true, value 50, flag false), the texture is
/// created at 64x64 through the seams, globals restored (busy false,
/// flag true), the texture attaches, its surface locks, and
/// pitch * height bytes are zeroed. Returns 1.
pub fn create_scratch_texture<FC, FA, FL, FH>(owner: Option<u32>, has_ctx: bool,
    events: &mut Vec<String>, mut create: FC, mut attach: FA,
    mut lock: FL, mut height: FH) -> i32
where FC: FnMut() -> i32, FA: FnMut(i32), FL: FnMut(i32) -> i32, FH: FnMut(i32) -> i32 {
    events.push("out:0".into());
    let Some(flags) = owner else { return 0 };
    if (flags & 1) != 0 || !has_ctx { return 0; }
    events.push("busy:true".into());
    events.push("gval:50".into());
    events.push("gflag:false".into());
    let t = create();
    events.push("busy:false".into());
    events.push("gflag:true".into());
    attach(t);
    let pitch = lock(t);
    let count = pitch * height(t);
    events.push(format!("zero:{}", count));
    1
}
