//! Batch 9 drafts (addresses in MAPPING.md).

/// Shared colour unpack with a per-function flag shift
/// (0x004d4e60 uses shift 2 in m07; 0x004d4d60 uses shift 1 here).
pub fn color_out_shift<FR>(flags24: u32, source: Option<u32>, flags_dc: u32,
    shift: u32, has_runtime: bool, mut runtime: FR) -> [f32; 3]
where FR: FnMut() -> u32 {
    let value: u32;
    if (flags24 & 1) != 0 {
        if let Some(s) = source {
            if (((flags_dc >> shift) as u8) & 1) != 0 && has_runtime {
                value = runtime();
            } else {
                value = s;
            }
        } else {
            value = 0;
        }
    } else {
        value = 0;
    }
    let ch = value.to_le_bytes();
    [ch[0] as f32 / 255.0, ch[1] as f32 / 255.0, ch[2] as f32 / 255.0]
}

/// 0x004d4d60: colour unpack, flag shift 1.
pub fn color_out_b<FR>(flags24: u32, source: Option<u32>, flags_dc: u32,
    has_runtime: bool, runtime: FR) -> [f32; 3]
where FR: FnMut() -> u32 {
    color_out_shift(flags24, source, flags_dc, 1, has_runtime, runtime)
}

pub struct NeighborState { pub last: [f32; 3] }

/// 0x004dd7d0: player-position watch: no player returns; the position
/// is transformed (seam) and compared with the static last position
/// (seam predicate); unchanged returns. Exterior cells gather the
/// up-to-3 neighbour cells by the margin setting (seam, re-read per
/// comparison) and every gathered cell, in slot order until the first
/// empty slot, receives the position update; interior cells update
/// directly. The extent constant is a seam parameter.
pub fn update_neighbor_cells<FT, FD, FW, FU>(state: &mut NeighborState,
    player: Option<([f32; 3], Option<(i32, u8, Option<i32>)>)>, setting: f32,
    extent: f32, events: &mut Vec<String>, mut transform: FT, mut differs: FD,
    mut world_get: FW, mut update: FU)
where FT: FnMut(&mut [f32; 3]), FD: FnMut([f32; 3], [f32; 3]) -> bool,
      FW: FnMut(i32, i32) -> Option<i32>, FU: FnMut(i32) {
    let Some((raw_pos, cell_info)) = player else { return };
    let mut pos = raw_pos;
    transform(&mut pos);
    if !differs(pos, state.last) { return; }
    state.last = pos;
    let Some((cell, flags, world)) = cell_info else { return };
    if (flags & 1) == 0 {
        let mut cells: [Option<i32>; 4] = [None; 4];
        cells[0] = Some(cell);
        if let Some(_w) = world {
            let gx = (pos[0] as i32) >> 12;
            let gy = (pos[1] as i32) >> 12;
            let mnx = (gx << 12) as f32;
            let mny = (gy << 12) as f32;
            let mxx = mnx + extent;
            let mxy = mny + extent;
            let mut dx = 0;
            let mut dy = 0;
            if pos[0] - setting <= mnx { dx = -1; }
            else if pos[0] + setting >= mxx { dx = 1; }
            if pos[1] - setting <= mny { dy = -1; }
            else if pos[1] + setting >= mxy { dy = 1; }
            let mut n = 1usize;
            if dx != 0 {
                cells[1] = world_get(gx + dx, gy);
                n = 2;
            }
            if dy != 0 {
                cells[n] = world_get(gx, gy + dy);
                n += 1;
            }
            if dx != 0 && dy != 0 {
                cells[n] = world_get(gx + dx, gy + dy);
            }
        }
        for c in cells {
            let Some(cid) = c else { break };
            update(cid);
        }
    } else {
        update(cell);
    }
    let _ = events;
}

/// 0x004d4f60: gated float with default 1.0: the gate failing (flag
/// bit0 clear or no source) yields 1.0; the runtime seam wins when
/// flag DC bit (shift 8) is set and a runtime exists; else the source.
pub fn gated_value_default1<FR>(flags24: u32, source: Option<f32>, flags_dc: u32,
    has_runtime: bool, mut runtime: FR) -> f32
where FR: FnMut() -> f32 {
    if (flags24 & 1) == 0 {
        return 1.0;
    }
    let Some(v) = source else { return 1.0 };
    if (((flags_dc >> 8) as u8) & 1) != 0 && has_runtime {
        return runtime();
    }
    v
}

pub struct RefItem { pub id: i32, pub ty: i32, pub has3d: bool, pub check_a: bool,
    pub flags: u32 }

/// 0x004d81b0: two passes over the refs under the lock (first the two
/// named types, then everything else): an item with 3D failing its
/// check is cleared when disabled or deleted (clear flag true in
/// pass 1, false in pass 2); otherwise an enabled, present item
/// passing the optional gate is queued with the manager value x.
pub fn refresh_refs<FC, FQ>(items: &[Option<RefItem>], types: (i32, i32), check: bool,
    x: i32, lock_count: &mut i32, events: &mut Vec<String>,
    mut check_b: FC, mut queue: FQ)
where FC: FnMut(i32) -> bool, FQ: FnMut(i32, i32) {
    events.push("lock".into());
    for pass in 0..2 {
        for item in items {
            let Some(r) = item else { continue };
            let named = r.ty == types.0 || r.ty == types.1;
            if (pass == 0) != named { continue; }
            let disabled = ((r.flags >> 11) & 1) != 0;
            let deleted = ((r.flags >> 5) & 1) != 0;
            if r.has3d && !r.check_a {
                if disabled || deleted {
                    events.push(format!("clear3d:{}:{}", r.id, pass == 0));
                }
            } else if !disabled && !deleted && (!check || check_b(r.id)) {
                queue(r.id, x);
            }
        }
    }
    *lock_count -= 1;
    if *lock_count == 0 { events.push("cas-release".into()); }
}

/// 0x004c2910: remove list items whose form equals the parameter.
/// The body does not advance the node on a removal (the removed
/// item's slot is re-read); the model clears the slot on removal,
/// which reproduces the observable sequence and terminates.
pub fn remove_matching(param: Option<i32>, slots: &mut [Option<i32>],
    forms: &[Option<i32>], events: &mut Vec<String>) {
    let Some(p) = param else { return };
    let mut i = 0;
    while i < slots.len() {
        let matches = slots[i].is_some() && forms[i] == Some(p);
        if matches {
            events.push(format!("remove:{}", slots[i].unwrap()));
            slots[i] = None;
        } else {
            i += 1;
        }
    }
}

/// 0x004d7620: apply flags taken from a source object: the global
/// seam receives the source first; f25 is zeroed unconditionally;
/// the source's top bit and bit 30 drive the two helper/notify pairs
/// exactly as in 0x004d75b0.
pub fn apply_flags_from_source<FG, FA, FB, FN>(f25: &mut u8, source_value: u32,
    mut global_set: FG, mut help_a: FA, mut help_b: FB, mut notify: FN)
where FG: FnMut(u32), FA: FnMut(i32), FB: FnMut(i32), FN: FnMut(u32) {
    global_set(source_value);
    *f25 = 0;
    if (source_value & 0x80000000) != 0 {
        help_a(0);
        *f25 &= 0xfe;
        notify(0x80000000);
    }
    if ((source_value >> 30) & 1) != 0 {
        help_b(0);
        notify(0x70000000);
    }
}

/// 0x004d5690: image-space resolution: the extra-list seam wins; an
/// exterior cell falls back to its worldspace seam; then the form
/// lookup seam with id 0x160 for interior cells without flag 0x80,
/// else 0x161 (the cast result may be empty).
pub fn resolve_image_space<FE, FW, FL>(flags: u8, has_world: bool,
    mut extra: FE, mut world: FW, mut lookup: FL) -> Option<i32>
where FE: FnMut() -> Option<i32>, FW: FnMut() -> Option<i32>, FL: FnMut(u32) -> Option<i32> {
    if let Some(v) = extra() {
        return Some(v);
    }
    if (flags & 1) == 0 && has_world {
        if let Some(v) = world() {
            return Some(v);
        }
    }
    if (flags & 1) != 0 && (flags & 0x80) == 0 {
        return lookup(0x160);
    }
    lookup(0x161)
}

pub struct FadeSlot { pub ty: i32, pub flags: u32, pub b4: f32, pub b8: f32 }

/// 0x004d8880: reset the fade state (stateCF is re-assigned true when
/// already true, as written; CE and D0 cleared; C8 from the global
/// seam), then under the lock clear the 0x4000 flag and both floats
/// of every type-6 fade reachable from list items other than the
/// player global. The component comes from the TLS context when the
/// item is the context item, else from the item's loaded seam.
pub fn clear_fades<FC, FL>(state_cf: &mut bool, state_ce: &mut bool,
    state_c8: &mut f32, state_d0: &mut bool, global_c8: f32,
    items: &[Option<i32>], player: i32, ctx_item: i32, ctx_comp: Option<i32>,
    fades: &mut [FadeSlot], lock_count: &mut i32, events: &mut Vec<String>,
    mut comp_of: FC, mut slot_of: FL)
where FC: FnMut(i32) -> Option<usize>, FL: FnMut(usize) -> Option<usize> {
    if *state_cf { *state_cf = true; }
    *state_ce = false;
    *state_c8 = global_c8;
    *state_d0 = false;
    events.push("lock".into());
    for item in items {
        let Some(it) = item else { continue };
        if *it == player { continue; }
        let comp = if *it == ctx_item { ctx_comp } else { comp_of(*it).map(|v| v as i32) };
        if let Some(c) = comp {
            if let Some(si) = slot_of(c as usize) {
                let s = &mut fades[si];
                if s.ty == 6 {
                    s.flags &= !0x4000;
                    s.b4 = 0.0;
                    s.b8 = 0.0;
                }
            }
        }
    }
    *lock_count -= 1;
    if *lock_count == 0 { events.push("cas-release".into()); }
}
