//! Batch 6 drafts (addresses in MAPPING.md).

pub struct CollectItem { pub id: i32, pub bits: u32, pub info_byte: u8, pub info_id: i32 }

/// 0x004db330: null target returns; under the lock, items with
/// neither bit11 nor bit5 set whose info byte is 0x1c and whose info
/// is not the global sentinel are added when either the item check or
/// the info check (short-circuit or, in that order) passes.
pub fn locked_collect<FC, FI, FA>(has_target: bool,
    items: &[Option<CollectItem>], sentinel: i32, lock_count: &mut i32,
    events: &mut Vec<String>, mut item_check: FC, mut info_check: FI, mut add: FA)
where FC: FnMut(i32) -> bool, FI: FnMut(i32) -> bool, FA: FnMut(i32) {
    if !has_target { return; }
    events.push("lock".into());
    for item in items {
        if let Some(it) = item {
            if ((it.bits >> 11) & 1) == 0 && ((it.bits >> 5) & 1) == 0 {
                if it.info_byte == 0x1c && it.info_id != sentinel {
                    if item_check(it.id) || info_check(it.id) {
                        add(it.id);
                    }
                }
            }
        }
    }
    *lock_count -= 1;
    if *lock_count == 0 { events.push("cas-release".into()); }
}

pub struct Response { pub f00: i32, pub f04: i32, pub target: i32, pub ty: i32, pub f10: i32 }

/// 0x004c94b0: a null response returns; f00 is zeroed before the event
/// null check. Event types 3/5 answer type 6 when the target matches
/// the source's current seam; type 6 answers type 9 when the target
/// is the source id. Filled fields use the global tag seam value.
pub fn handle_event<FC>(response: Option<&mut Response>, event: Option<(i32, i32)>,
    source_id: i32, tag: i32, mut current: FC)
where FC: FnMut() -> i32 {
    let Some(resp) = response else { return };
    resp.f00 = 0;
    let Some((target, ty)) = event else { return };
    let id = source_id;
    match ty {
        3 | 5 => {
            if target == current() {
                resp.f00 = tag;
                resp.ty = 6;
                resp.target = id;
                resp.f04 = 0;
                resp.f10 = 0;
            }
        }
        6 => {
            if target == id {
                resp.f00 = tag;
                resp.ty = 9;
                resp.target = source_id;
                resp.f04 = 0;
                resp.f10 = 0;
            }
        }
        _ => {}
    }
}

pub struct FlagMachine { pub flags: u32, pub slot0: i32 }

/// 0x004d1680: under the TLS tag guard (0x1b, events recorded), the
/// effective flag is the argument unless the global check seam forces
/// false. The three branches follow the body's flag tests exactly.
pub fn flag_machine<FG, FC, FR, FQ, FP>(m: &mut FlagMachine, arg: bool,
    events: &mut Vec<String>, mut global_check: FG, mut create: FC,
    mut rebuild: FR, mut query: FQ, mut probe: FP) -> bool
where FG: FnMut() -> bool, FC: FnMut(), FR: FnMut(), FQ: FnMut() -> bool, FP: FnMut(i32) -> bool {
    events.push("tag:27".into());
    let b = if global_check() { false } else { arg };
    let result;
    if (m.flags & 8) != 0 {
        if m.slot0 == 0 && b { create(); }
        result = true;
    } else if (m.flags & 0x400) != 0 || ((m.flags & 7) != 0 && probe(-1)) {
        rebuild();
        let r = query();
        m.flags |= 8;
        if b { create(); }
        result = r;
    } else {
        rebuild();
        if b { create(); }
        result = true;
    }
    events.push("tag:restore".into());
    result
}

pub struct LandCopy { pub flags: u32, pub cell: i32, pub base_textures: [i32; 4],
    pub cell_x: i32, pub cell_y: i32 }

/// 0x004d21b0: full land copy: a failed cast does nothing. An unloaded
/// source is loaded first and finished afterwards; the cell, the
/// rebuild seam, the per-layer block copies (sizes in events), the
/// base textures, the flags word and the cell coords copy in body
/// order; the destination is marked loaded at the end.
pub fn copy_land_full<FL, FR, FF>(cast: Option<LandCopy>, dest: &mut LandCopy,
    events: &mut Vec<String>, mut load: FL, mut rebuild: FR, mut finish: FF)
where FL: FnMut(bool), FR: FnMut(), FF: FnMut() {
    let Some(src) = cast else { return };
    let loaded = (src.flags & 8) != 0;
    if !loaded { load(false); }
    dest.cell = src.cell;
    rebuild();
    for i in 0..4 {
        events.push(format!("copy:{}:d8c", i));
        events.push(format!("copy:{}:d8c", i));
        events.push(format!("copy:{}:1210", i));
        events.push(format!("copy:{}:121", i));
        events.push(format!("copy:{}:2420", i));
        events.push(format!("layer:{}:18", i));
        dest.base_textures[i] = src.base_textures[i];
    }
    dest.flags = src.flags;
    dest.cell_x = src.cell_x;
    dest.cell_y = src.cell_y;
    if !loaded { finish(); }
    dest.flags |= 8;
}

/// 0x004df240: with flag bit0 clear, fetch the rendered texture
/// through the cell seam, take element 0 as the result and release
/// the texture seam; the output receives the result either way.
pub fn get_texture<FT, FE, FR>(flags: u8, events: &mut Vec<String>,
    mut fetch: FT, mut element: FE, mut release: FR) -> Option<i32>
where FT: FnMut() -> i32, FE: FnMut(i32, i32) -> Option<i32>, FR: FnMut(i32) {
    let mut result = None;
    if (flags & 1) == 0 {
        let tex = fetch();
        result = element(tex, 0);
        release(tex);
    }
    let _ = events;
    result
}

/// 0x004d3740: lock, hand the embedded list to the manager seam,
/// unlock.
pub fn locked_purge(lock_count: &mut i32, events: &mut Vec<String>) {
    events.push("lock".into());
    events.push("mgr-purge".into());
    *lock_count -= 1;
    if *lock_count == 0 { events.push("cas-release".into()); }
}

/// 0x004c92e0: form match predicate. Accepted-type forms go through
/// the cast seam: an identical sub-form dispatches on type (the
/// 0x3a..0x40 group needs the second cast's check to be false; 0x43
/// is true), a different one goes to the inner check seam, as does
/// any non-accepted form directly.
pub fn form_matches<FP, FA, FB, FI>(ty: u8, form: i32, inner_id: i32,
    mut pred: FP, mut cast_a: FA, mut cast_b: FB, mut inner_check: FI) -> bool
where FP: FnMut(u8) -> bool, FA: FnMut(i32) -> Option<(i32, i32)>,
      FB: FnMut(i32) -> Option<bool>, FI: FnMut(i32) -> bool {
    let mut res = false;
    if pred(ty) {
        if let Some((_, sub_form)) = cast_a(form) {
            if sub_form == inner_id {
                match ty {
                    0x3a | 0x3b | 0x3c | 0x3d | 0x3e | 0x3f | 0x40 => {
                        res = matches!(cast_b(form), Some(false));
                    }
                    0x43 => { res = true; }
                    _ => {}
                }
            } else {
                res = inner_check(sub_form);
            }
        }
    } else {
        res = inner_check(form);
    }
    res
}

pub enum BlockKind { A([f32; 3], [i32; 4]), B }

/// 0x004d33b0: release the old block when present, then allocate the
/// A block (defaults include the two 1.0 floats) when flag bit0 is
/// set, else the B block.
pub fn realloc_block(block: &mut Option<BlockKind>, flags: u8, events: &mut Vec<String>) {
    if block.is_some() {
        events.push("dealloc".into());
        *block = None;
    }
    if (flags & 1) != 0 {
        *block = Some(BlockKind::A([0.0, 1.0, 1.0], [0, 0, 0, 0]));
        events.push("alloc:A".into());
    } else {
        *block = Some(BlockKind::B);
        events.push("alloc:B".into());
    }
}

/// 0x004d46b0: clear the list (seam), free the data block (the seam
/// runs identically in both flag branches in the body), then null the
/// pointer and zero count and size.
pub fn clear_owner<FC, FF>(data: &mut Option<i32>, count: &mut i32, size: &mut i32,
    mut clear: FC, mut free: FF)
where FC: FnMut(), FF: FnMut(Option<i32>) {
    clear();
    free(*data);
    *data = None;
    *count = 0;
    *size = 0;
}

/// Shared trace of 0x004d4ee0 / 0x004d4f20 / 0x004d4fa0: gated by
/// flag bit0 and a present source; the runtime seam wins when the
/// shifted flag bit (per-function shift) is set and a runtime exists;
/// otherwise the source value; otherwise 0.
pub fn gated_runtime_value<FR>(flags24: u8, source: Option<f32>, flags_dc: u32,
    shift: u32, has_runtime: bool, mut runtime: FR) -> f32
where FR: FnMut() -> f32 {
    if (flags24 & 1) != 0 {
        if let Some(v) = source {
            let bits = flags_dc >> shift;
            if ((bits as u8) & 1) != 0 && has_runtime {
                return runtime();
            }
            return v;
        }
    }
    0.0
}
