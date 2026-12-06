//! Seen-data, markers, file records and land save/load helpers.
use crate::reatk_b1_4c0000d::{push, Ev};

/// 0x004d3aa0: owner match test. False unless the ref exists and its
/// gate passes. Then: flag bit 0 set -> the data object's payload is
/// forwarded when both exist; otherwise the secondary object seam runs
/// with the two data values. True exactly when the ref's type byte is
/// 0x39 and its field equals the owner's field.
pub fn owner_match(ev: &mut Ev, has_ref: bool, gate: bool, flags: u32, has_data: bool,
                   data_payload: bool, has_secondary: bool, ref_type: u8, ref_field: i32,
                   owner_field: i32) -> bool {
    if has_ref && gate {
        if flags & 1 != 0 {
            if has_data && data_payload { push(ev, "forward_payload".into()); }
        } else if has_secondary {
            push(ev, "secondary_call".into());
        }
        if ref_type == 0x39 && ref_field == owner_field { return true; }
    }
    false
}

/// 0x004dda30: find "CellLocationMarker" entries. The owner chain
/// (owner -> object -> container -> manager) must be fully present,
/// each null returns silently. Entries are scanned in index order;
/// null entries and null texts are skipped; an exact string match
/// fires the manager seam with that index.
pub fn scan_markers(ev: &mut Ev, chain: [bool; 4], entries: &[Option<Option<&str>>]) {
    if !chain[0] || !chain[1] || !chain[3] { return; }
    let _ = chain[2];
    for (i, e) in entries.iter().enumerate() {
        if let Some(Some(text)) = e {
            if *text == "CellLocationMarker" { push(ev, format!("activate:{i}")); }
        }
    }
}

/// 0x004d3f20: write one RTF record line. A null record clears the
/// global current-cell and returns. The filename is INT-<name> for
/// interior cells (flag bit 0) else EXT-<world>-<x, y>. When the cell
/// differs from the global, the file is reset, opened in mode 1, the
/// header line is written and the global updated; otherwise mode 2.
/// The record line carries the cell id (%08X), position, euler angles
/// scaled by 57.2957763671875, and the five counters.
pub fn write_record(ev: &mut Ev, has_record: bool, interior: bool, same_cell: bool,
                    cell_id: u32, pos: [f32; 3], euler: [f32; 3], counts: [i32; 5],
                    name: &str, world: &str, xy: (i32, i32)) {
    if !has_record { push(ev, "clear_global".into()); return; }
    push(ev, "ensure_dir".into());
    let file = if interior { format!(".\\RTF\\INT-{name}.txt") }
               else { format!(".\\RTF\\EXT-{world}-({}, {}).txt", xy.0, xy.1) };
    push(ev, format!("file:{file}"));
    if !same_cell {
        push(ev, "reset_file".into());
        push(ev, "open:1".into());
        push(ev, "header_line".into());
        push(ev, "set_global".into());
    } else {
        push(ev, "open:2".into());
    }
    push(ev, format!("record:{cell_id:08X}:{},{},{}:{},{},{}:{:?}",
        pos[0], pos[1], pos[2],
        euler[0] * 57.2957763671875, euler[1] * 57.2957763671875, euler[2] * 57.2957763671875,
        counts));
    push(ev, "close".into());
}

/// 0x004dd130: cell load. The new-id block runs first when the stream
/// version is >= 90 and flag 0x40000000 is set. The base load seam runs.
/// In stream mode a tag is read; a mismatch with 0x424c4f4b logs through
/// the header or version form of the error seam; the chunk size is then
/// read. Flag 2 reads a byte: flags keep 0x9f and gain (v & 0x60), the
/// other-flags byte becomes v & 0x9f. Flag 0x80000000 ensures seen data
/// (interior -> zeroed variant) and loads it with 0xffff. The legacy-id
/// block runs when version < 90 and flag 0x40000000. Flag 4 reads a
/// length-prefixed name; flag 8 reads a pointer and marks changed 8.
/// In stream mode the consumed-vs-declared size difference is logged
/// (over or under) through the matching seam form.
#[allow(clippy::too_many_arguments)]
pub fn load_cell(ev: &mut Ev, version: u32, changed: u32, stream_mode: bool,
                 tag: u32, has_header: bool, flag2_byte: u8, has_data: bool,
                 interior: bool, name_len: u8, consumed: i64, chunk_size: i64,
                 state: &mut (u32, u8)) {
    if version >= 90 && changed & 0x40000000 != 0 {
        push(ev, "read_id".into());
        push(ev, "set_id".into());
    }
    push(ev, "base_load".into());
    let mut start = 0i64;
    if stream_mode {
        if tag != 0x424c4f4b {
            push(ev, if has_header { "log_bad_tag:header".into() } else { "log_bad_tag:version".into() });
        }
        start = consumed;
        push(ev, "read_chunk_size".into());
    }
    if changed & 2 != 0 {
        state.0 = (state.0 & 0x9f) | ((flag2_byte as u32) & 0x60);
        state.1 = flag2_byte & 0x9f;
        push(ev, format!("flags:{}:{}", state.0, state.1));
    }
    if changed & 0x80000000 != 0 {
        if !has_data { push(ev, if interior { "new_seen_zeroed".into() } else { "new_seen".into() }); push(ev, "attach_seen".into()); }
        push(ev, "load_seen:65535".into());
    }
    if version < 90 && changed & 0x40000000 != 0 {
        push(ev, "read_legacy_id".into());
        push(ev, "set_id".into());
    }
    if changed & 4 != 0 {
        push(ev, format!("read_name:{name_len}"));
        push(ev, "set_name".into());
    }
    if changed & 8 != 0 {
        push(ev, "read_pointer".into());
        push(ev, "set_pointer".into());
        push(ev, "changed:8".into());
    }
    if stream_mode {
        let end = consumed;
        if end > start + chunk_size {
            push(ev, format!("log_over:{}", end - chunk_size - start));
        } else if end < start + chunk_size {
            push(ev, format!("log_under:{}", chunk_size - end + start));
        }
    }
}

/// 0x004d2e60: texture record load. Form type must be 0x12. Then the
/// base seam, and a do-while chunk loop: editor id, bounds, texture id
/// (stored as pointer), 3-byte parameters, 1-byte tiling, grass id
/// (added only when non-zero). The loop repeats while the stream seam
/// reports more; the close seam runs with false and true is returned.
/// Chunk tags are the fourcc values as written in the body.
pub fn load_texture_record(ev: &mut Ev, form_type: u8, chunks: &[i32],
                           grass_ids: &[u32], more: &dyn Fn(usize) -> bool) -> bool {
    if form_type != 0x12 { return false; }
    push(ev, "base".into());
    let mut i = 0usize;
    loop {
        match chunks.get(i).copied().unwrap_or(0) {
            0x44494445 => push(ev, "editor_id".into()), // 'DIDE' as written
            0x444e424f => push(ev, "bounds".into()),    // 'DNBO' as written
            0x4d414e54 => push(ev, "texture_id".into()), // 'MANT' as written
            0x4d414e48 => push(ev, "params:3".into()),   // 'MANH' as written
            0x4d414e53 => push(ev, "tiling:1".into()),   // 'MANS' as written
            0x4d414e47 => {                              // 'MANG' as written
                let g = grass_ids.get(i).copied().unwrap_or(0);
                if g != 0 { push(ev, format!("add_grass:{g}")); }
            }
            _ => {}
        }
        i += 1;
        if !more(i) { break; }
        if i > chunks.len() + 16 { break; }
    }
    push(ev, "close:0".into());
    true
}

/// 0x004d63a0: find a spawn position. Locked walk over non-deleted refs:
/// the first ref matching each global form seam (three marker kinds, in
/// body check order B, fallback, D) whose position is visible (interior
/// or the visibility seam) is kept; the first linked-data chain that
/// resolves writes the position directly and sets the found flag; the
/// first door-form (type 0x20) ref is kept; every visible ref replaces
/// the any-ref. After unlocking: marker B wins (position + angle), else
/// D (position + angle), else fallback (position only), else — when the
/// direct flag is unset — door then any (position only). Outdoors, the
/// land seam raises z to max(water, land height) when that exceeds z.
#[allow(clippy::too_many_arguments)]
pub fn find_spawn(ev: &mut Ev, interior: bool, refs: &[(bool, i32, bool, bool, [f32; 3])],
                  form_b: i32, form_fb: i32, form_d: i32,
                  direct: Option<[f32; 3]>, land: Option<(f32, f32)>,
                  pos: &mut [f32; 3], angle: &mut [f32; 3], angles: &[[f32; 3]]) {
    push(ev, "lock".into());
    let mut fb: Option<usize> = None;
    let mut mb: Option<usize> = None;
    let mut md: Option<usize> = None;
    let mut door: Option<usize> = None;
    let mut any: Option<usize> = None;
    let mut found_direct = false;
    for (idx, r) in refs.iter().enumerate() {
        let (deleted, form, form_is_door, visible, p) = r;
        if *deleted { continue; }
        let vis = interior || *visible;
        if mb.is_none() && *form == form_b && vis { mb = Some(idx); }
        if fb.is_none() && *form == form_fb && vis { fb = Some(idx); }
        if md.is_none() && *form == form_d && vis { md = Some(idx); }
        if !found_direct {
            if let Some(dp) = direct {
                if vis { *pos = dp; found_direct = true; }
            }
        }
        if door.is_none() && *form_is_door && vis { door = Some(idx); }
        if vis { any = Some(idx); }
        let _ = p;
    }
    push(ev, "unlock".into());
    if let Some(i) = mb { *pos = refs[i].4; *angle = angles[i]; }
    else if let Some(i) = md { *pos = refs[i].4; *angle = angles[i]; }
    else if let Some(i) = fb { *pos = refs[i].4; }
    else if !found_direct {
        if let Some(i) = door { *pos = refs[i].4; }
        else if let Some(i) = any { *pos = refs[i].4; }
    }
    if !interior {
        if let Some((water, height)) = land {
            push(ev, "land_query".into());
            let mut w = water;
            if w < height { w = height; }
            if w > pos[2] { pos[2] = w; }
        }
    }
}
