//! VV-101 batch 4: swap tables, vtable-seating constructors, save bodies
//! with conditional tags, and recursive/convert bodies. Same seam style.

pub type SeamLog = Vec<String>;

fn note(log: &mut SeamLog, s: String) {
    log.push(s);
}

// 004ab1b0: byte-swap the u32 fields at offsets 0x00..=0x3c (all sixteen)
// in canon order: 00,04,...,20,2c,24,30,34,38,3c (0x2c before 0x24).
pub fn swap_block_ab1b0(fields: &mut [u32; 16]) {
    for idx in [0usize, 1, 2, 3, 4, 5, 6, 7, 8, 11, 9, 10, 12, 13, 14, 15] {
        fields[idx] = fields[idx].swap_bytes();
    }
}

// 004ab2e0: byte-swap the u32 fields at offsets
// 04,08,0c,10,14,18,1c,20,28,2c,30,38,3c,48,4c,58,50 in canon order
// (0x58 before 0x50). Array covers offsets 0x00..0x5c (index = off/4).
pub fn swap_block_ab2e0(fields: &mut [u32; 23]) {
    for idx in [1usize, 2, 3, 4, 5, 6, 7, 8, 10, 11, 12, 14, 15, 18, 19, 22, 20] {
        fields[idx] = fields[idx].swap_bytes();
    }
}

// 004b46d0: constructor seating thirteen vtable pointers (seam tokens in
// canon field order 00,30,3c,48,58,60,68,70,14c,154,15c,164,16c), then
// field04 = 0x60 and field178 = 0.
#[derive(Default, Clone, PartialEq, Debug)]
pub struct VtableRecord {
    pub seats: [u32; 13],
    pub field04: u32,
    pub field178: u32,
}

pub fn construct_vtable_record(tokens: [u32; 13]) -> VtableRecord {
    let mut rec = VtableRecord { seats: tokens, field04: 0, field178: 0 };
    rec.field04 = 0x60;
    rec.field178 = 0;
    rec
}

// 004ad320: constructor seating seven vtable pointers (seam tokens in
// canon assignment order: this+00, inner+00, 3c, 48, 68, 74, 7c), with the
// guard construction first and the inner base call last.
pub fn construct_guard_record(seats: &mut [u32; 7], tokens: [u32; 7], log: &mut SeamLog) {
    note(log, "guard_construct".into());
    *seats = tokens;
    note(log, "inner_base_call".into());
}

// 004aeaa0: constructor assigning global seam values and constants in
// canon order: value54, vptr, value58, vptr+30, type=0x24, value5c,
// first=0x1e, second=0, value60, third=0x5a, count=0, flags=0, active=0.
#[derive(Default, Clone, PartialEq, Debug)]
pub struct GlobalInitRecord {
    pub value54: u32,
    pub vptr: u32,
    pub value58: u32,
    pub vptr30: u32,
    pub type_id: u32,
    pub value5c: u32,
    pub first: u32,
    pub second: u32,
    pub value60: u32,
    pub third: u32,
    pub count: u32,
    pub flags: u32,
    pub active: u32,
}

pub fn construct_global_init(globals: [u32; 6]) -> GlobalInitRecord {
    // globals: [value54, vptr, value58, vptr30, value5c, value60]
    let mut r = GlobalInitRecord::default();
    r.value54 = globals[0];
    r.vptr = globals[1];
    r.value58 = globals[2];
    r.vptr30 = globals[3];
    r.type_id = 0x24;
    r.value5c = globals[4];
    r.first = 0x1e;
    r.second = 0;
    r.value60 = globals[5];
    r.third = 0x5a;
    r.count = 0;
    r.flags = 0;
    r.active = 0;
    r
}

// 004b0c30: global settings normalisation, in canon order.
#[derive(Default, Clone, PartialEq, Debug)]
pub struct GlobalSettings {
    pub mode_ec: u32,
    pub flag_9c: u32,
    pub flag_38: u32,
    pub flag_68: u32,
    pub value_90: u32,
    pub value_b8: u32,
    pub scale_fc: f32,
    pub scale_a8: f32,
}

pub fn normalize_global_settings(g: &mut GlobalSettings) -> bool {
    g.mode_ec = 0;
    if g.flag_9c == 1 {
        g.mode_ec = 1;
    }
    if g.flag_38 == 1 {
        g.mode_ec |= 2;
    }
    if g.flag_68 == 1 {
        g.mode_ec |= 4;
    }
    if g.mode_ec == 0 {
        g.mode_ec = 4;
    }
    if g.value_90 != 0 && g.value_90 != 1 && g.value_90 != 2 {
        g.value_90 = 1;
    }
    if g.value_b8 != 0 && g.value_b8 != 1 && g.value_b8 != 2 {
        g.value_b8 = 2;
    }
    if g.scale_fc == 0.0 {
        g.scale_fc = 1.0;
    }
    if g.scale_a8 == 0.0 {
        g.scale_a8 = 1.0;
    }
    true
}

// 004bc870: sound level switch over three global setting values
// (seam-supplied in canon case order 0=loud, 1=normal, 2=silent).
pub fn sound_level_value(level: i32, values: [i32; 3]) -> i32 {
    match level {
        0 => values[0],
        1 => values[1],
        2 => values[2],
        _ => 0,
    }
}

// 004a08a0: region sound save: base call; optional music tag; with a
// nonzero count, copy the entries, optionally Swap() them (sound+flags),
// write them under tag 0x44534452, then optionally swap all three fields
// of the copies again (the copies are discarded afterwards).
pub fn save_region_sounds(music: Option<u32>, entries: &[[u32; 3]], big_endian: bool, log: &mut SeamLog) -> Vec<[u32; 3]> {
    note(log, "call_0049e910".into());
    if let Some(id) = music {
        note(log, format!("save_tag(0x4f4d4452,{id})"));
    }
    let mut copies: Vec<[u32; 3]> = entries.to_vec();
    if !copies.is_empty() {
        if big_endian {
            for e in copies.iter_mut() {
                e[0] = e[0].swap_bytes();
                e[1] = e[1].swap_bytes();
            }
        }
        note(log, format!("save_tag_data(0x44534452,entries,{})", copies.len() * 12));
        if big_endian {
            for e in copies.iter_mut() {
                e[0] = e[0].swap_bytes();
                e[1] = e[1].swap_bytes();
                e[2] = e[2].swap_bytes();
            }
        }
    }
    copies
}

// 004a2370: copy the point pair into the destination; a null destination
// is allocated through the heap seam (8 bytes) and zeroed before the copy.
// Canon writes through the null pointer when allocation fails (a crash
// in the original); the port reports that path as None instead of
// dereferencing — see implemented.tsv note for this row.
pub fn copy_point_pair(point: [f32; 2], destination: Option<&mut [f32; 2]>, alloc_ok: bool, log: &mut SeamLog) -> Option<[f32; 2]> {
    if let Some(d) = destination {
        *d = point;
        return Some(*d);
    }
    note(log, "heap_alloc(8)".into());
    if alloc_ok {
        let mut fresh = [0.0f32; 2];
        fresh = point;
        return Some(fresh);
    }
    None
}

// 004ba8a0: inequality with element-wise list comparison; the final
// result is the emptiness-query seam on the other record.
pub fn list_record_differs(cast: Option<(bool, bool, bool, &[u32], &[u32], bool)>) -> bool {
    // (block_differs, f8c_differs, f90_differs, own_list, other_list, empty_query)
    match cast {
        None => true,
        Some((block_diff, f8c_diff, f90_diff, own, other, empty)) => {
            if block_diff {
                return true;
            }
            if f8c_diff {
                return true;
            }
            if f90_diff {
                return true;
            }
            if own.len() != other.len() {
                return true;
            }
            for i in 0..own.len() {
                if own[i] != other[i] {
                    return true;
                }
            }
            empty
        }
    }
}

// 004a4240: debris save: for each node whose data exists with a non-empty
// model path, build the packed buffer (percentage byte, path, flags byte
// after the NUL), write it under tag 0x41544144, free it, then forward
// the textures call; finish at the end.
pub fn save_debris_list(nodes: &[Option<(u8, &str, u8)>], log: &mut SeamLog) {
    note(log, "save_begin".into());
    for node in nodes {
        if let Some((pct, path, flags)) = node {
            if !path.is_empty() {
                let size = path.len() + 3;
                note(log, format!("heap_alloc({size})"));
                note(log, format!("buf[0]={pct}"));
                note(log, format!("copy_path({path})"));
                note(log, format!("buf[{}]={flags}", path.len() + 2));
                note(log, format!("save_tag_data(0x41544144,buf,{size})"));
                note(log, "heap_free(buf)".into());
                note(log, format!("textures_save(0x54444f4d,{path})"));
            }
        }
    }
    note(log, "save_finish".into());
}

// 004a63e0: reference dispatch: null returns; when the mode bits are not
// 0x40000, try the holder->node3d->node chain and register it; every
// other path delegates to the fallback call.
pub fn dispatch_reference(mode60: u32, ref_present: bool, holder_node: Option<u32>, log: &mut SeamLog) {
    if !ref_present {
        return;
    }
    if (mode60 & 0xf0000) != 0x40000 {
        if let Some(node) = holder_node {
            note(log, format!("register_node({node},true,true)"));
            return;
        }
        note(log, "call_004b2830(ref)".into());
        return;
    }
    note(log, "call_004b2830(ref)".into());
}

// 004aa430: save with ICON/MICO parts, a swap-write-swap of the 8-byte
// data value, and a conditional name text write (length+1).
pub fn save_record_with_name(big_endian: bool, data_value: &mut u64, name: &str, log: &mut SeamLog) {
    note(log, "save_begin".into());
    note(log, "sub30_init".into());
    note(log, "sub3c_save(0x4c444f4d,0x54444f4d,0x53444f4d)".into());
    note(log, "sub5c_save(0x4e4f4349)".into());
    note(log, "sub68_save(0x4f43494d)".into());
    note(log, "sub88_init".into());
    note(log, "sub90_init".into());
    if big_endian {
        *data_value = data_value.swap_bytes();
    }
    note(log, "write_raw(data,8)".into());
    if big_endian {
        *data_value = data_value.swap_bytes();
    }
    if !name.is_empty() {
        note(log, format!("save_tag_text(0x4d414e4f,{name},{})", name.len() + 1));
    }
    note(log, "save_finish".into());
}

// 004b38b0: save with four conditional SNAM-family tags in order
// 0x53, 0x56, 0x57, 0x52 (values are the linked records' value fields).
pub fn save_with_linked_tags(linked: [Option<u32>; 4], log: &mut SeamLog) {
    note(log, "save_begin".into());
    note(log, "sub30_init".into());
    note(log, "sub3c_save(0x4c444f4d,0x54444f4d,0x53444f4d)".into());
    note(log, "sub5c_init".into());
    note(log, "sub68_init".into());
    let tags = [0x4d414e53u32, 0x4d414e56, 0x4d414e57, 0x4d414e52];
    for (tag, value) in tags.iter().zip(linked.iter()) {
        if let Some(v) = value {
            note(log, format!("save_tag({tag:#x},{v})"));
        }
    }
    note(log, "save_finish".into());
}

// 004b8100: door save: parts, three conditional form tags, the flags
// write, then one SNAM-family tag (0x4d414e54) per list item.
pub fn save_door(forms: [Option<u32>; 3], flags: u32, items: &[u32], log: &mut SeamLog) {
    note(log, "save_begin".into());
    note(log, "part30_init".into());
    note(log, "part3c_save(0x4c444f4d,0x54444f4d,0x53444f4d)".into());
    note(log, "part5c_init".into());
    note(log, "part68_init".into());
    let tags = [0x4d414e53u32, 0x4d414e41, 0x4d414e42];
    for (tag, form) in tags.iter().zip(forms.iter()) {
        if let Some(id) = form {
            note(log, format!("save_tag({tag:#x},{id})"));
        }
    }
    note(log, format!("save_tag_byte(0x4d414e46,{flags})"));
    for item in items {
        note(log, format!("save_tag(0x4d414e54,{item})"));
    }
    note(log, "save_finish".into());
}

// 004b9ca0: save with the wider part set including the 0x55860 call
// before the finish.
pub fn save_wide_record(log: &mut SeamLog) {
    note(log, "save_begin".into());
    note(log, "sub30_init".into());
    note(log, "sub3c_save(0x4c444f4d,0x54444f4d,0x53444f4d)".into());
    note(log, "sub5c_save(0x4e4f4349)".into());
    note(log, "sub8c_save(0x4f43494d)".into());
    note(log, "sub68_init".into());
    note(log, "sub84_init".into());
    note(log, "sub9c_init".into());
    note(log, "call_00455860".into());
    note(log, "save_finish".into());
}

// 004ad610: save variant whose extra part sits at -0x0c and whose finish
// is the plain save-finish call.
pub fn save_record_offset_part(log: &mut SeamLog) {
    note(log, "save_begin".into());
    note(log, "sub30_init".into());
    note(log, "sub3c_save(0x4c444f4d,0x54444f4d,0x53444f4d)".into());
    note(log, "sub5c_init".into());
    note(log, "sub68_init".into());
    note(log, "sub-0c_call_00459640".into());
    note(log, "save_finish".into());
}

// 004ab600: three swap-write-swap blocks in order (tags 0x44545343,
// 0x44415343, 0x44535343), each swap applied only under the global flag.
pub fn save_three_blocks(big_endian: bool, swapped: &mut [bool; 3], log: &mut SeamLog) {
    note(log, "save_begin".into());
    let tags = [0x44545343u32, 0x44415343, 0x44535343];
    let names = ["data58_swap_ab2e0", "datab4_swap_ab230", "data18_swap_ab1b0"];
    for i in 0..3 {
        if big_endian {
            swapped[i] = !swapped[i];
            note(log, names[i].into());
        }
        note(log, format!("save_tag_data({:#x},block{i})", tags[i]));
        if big_endian {
            swapped[i] = !swapped[i];
            note(log, names[i].into());
        }
    }
    note(log, "save_finish".into());
}

// 004b44d0: save returning the finish result; the 4-byte DNAM write uses
// a u16 swap of only the first half when big-endian.
pub fn save_armor_variant(big_endian: bool, half178: &mut u16, finish_result: bool, log: &mut SeamLog) -> bool {
    note(log, "save_begin".into());
    note(log, "sub30_init".into());
    note(log, "sub70_init".into());
    note(log, "sub154_init".into());
    note(log, "call_00455860".into());
    if big_endian {
        *half178 = half178.swap_bytes();
    }
    note(log, "save_tag_data(0x4d414e44,178,4)".into());
    if big_endian {
        *half178 = half178.swap_bytes();
    }
    note(log, "save_finish".into());
    finish_result
}

// 004b0360: resolve body: deleted returns; three part inits; the sound
// pointer is resolved through id registration and lookup, with a warning
// when the cast result is null; finish runs last (not when deleted).
pub fn resolve_sound(deleted: bool, sound: &mut u32, looked_up: u32, log: &mut SeamLog) {
    if deleted {
        return;
    }
    note(log, "part78_init(this)".into());
    note(log, "part94_init(this)".into());
    note(log, "part3c_init(this)".into());
    if *sound != 0 {
        note(log, format!("resolve_id({})", *sound));
        note(log, "lookup_form".into());
        *sound = looked_up;
        if *sound == 0 {
            note(log, "warn(MASTERFILE: Unable to find sound)".into());
        }
    }
    note(log, "finish(true)".into());
}

// 004a7660: activator resolve: same shape as 004b0360 but with the reset
// call first, field 0x84 zeroed before the voice-type resolution, and a
// MASTERFILE voice-type warning.
pub fn resolve_voice_type(deleted: bool, field84: &mut u32, voice: &mut u32, looked_up: u32, log: &mut SeamLog) {
    if deleted {
        return;
    }
    note(log, "call_004b3430".into());
    *field84 = 0;
    if *voice != 0 {
        note(log, format!("resolve_id({})", *voice));
        note(log, "lookup_form".into());
        *voice = looked_up;
        if *voice == 0 {
            note(log, "warn(MASTERFILE: Could not find voice type)".into());
        }
    }
    note(log, "finish(true)".into());
}

// 004bf910: encounter-zone resolve: deleted returns; a nonzero owner is
// resolved, warning when not found; finish runs last.
pub fn resolve_owner(deleted: bool, owner: &mut u32, looked_up: Option<u32>, log: &mut SeamLog) {
    if deleted {
        return;
    }
    if *owner != 0 {
        let id = *owner;
        note(log, format!("resolve_id({id})"));
        note(log, "lookup_form".into());
        match looked_up {
            None => {
                note(log, format!("warn(Unable to find owner form ({id:08X}))"));
                *owner = 0;
            }
            Some(f) => *owner = f,
        }
    }
    note(log, "finish(true)".into());
}

// 004a9ea0: conversion: field from source; sub-object query yields the
// cell pointer or 0; the optional record is created when missing and
// filled, or deleted when the source has none; three trailing queries.
#[derive(Default, Clone, PartialEq, Debug)]
pub struct ConvertedState {
    pub field00: u32,
    pub field04: u32,
    pub record: Option<[u32; 3]>,
    pub field0c: u32,
    pub field10: u32,
    pub field14: u32,
}

pub fn convert_from_source(
    src_field3c: u32,
    sub_cell: Option<u32>,
    src_record: Option<[u32; 3]>,
    queries: [u32; 3],
    initial_record: Option<[u32; 3]>,
    log: &mut SeamLog,
) -> ConvertedState {
    let mut out = ConvertedState::default();
    out.record = initial_record;
    out.field00 = src_field3c;
    note(log, "src_sub_query".into());
    out.field04 = sub_cell.unwrap_or(0);
    note(log, "src_record_query".into());
    match src_record {
        Some(r) => {
            if out.record.is_none() {
                note(log, "alloc_record".into());
            }
            out.record = Some(r);
        }
        None => {
            if out.record.is_some() {
                note(log, "delete_record".into());
                out.record = None;
            }
        }
    }
    out.field0c = queries[0];
    out.field10 = queries[1];
    out.field14 = queries[2];
    out
}

// 004b8870: door copy: clear the reference list, append each source item
// in order, copy the four trailing fields, base copy LAST.
pub fn copy_door(dst_items: &mut Vec<u32>, src_items: &[Option<u32>], dst_tail: &mut [u32; 4], src_tail: [u32; 4], cast_ok: bool, log: &mut SeamLog) {
    if !cast_ok {
        return;
    }
    note(log, "references_clear".into());
    dst_items.clear();
    for item in src_items {
        if let Some(v) = item {
            dst_items.push(*v);
            note(log, format!("append({v})"));
        }
    }
    *dst_tail = src_tail;
    note(log, "copy_base".into());
}

// 004a7c10: indirect-call body: with a nonzero argument, call its vtable
// slot 64 first and return its result when the low byte is zero; then
// store the argument at +0x84 and call slot 0x48 (arg nonzero) or slot
// 0x4c with 0x800000.
pub fn indirect_dispatch(arg: u32, slot64_result: i32, slot_result: i32, stored: &mut u32, log: &mut SeamLog) -> i32 {
    if arg != 0 {
        note(log, "vcall64(arg)".into());
        let result = slot64_result;
        if (result as u8) == 0 {
            return result;
        }
    }
    *stored = arg;
    if arg != 0 {
        note(log, "vcall48(0x800000)".into());
    } else {
        note(log, "vcall4c(0x800000)".into());
    }
    slot_result
}
