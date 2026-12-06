//! Seen-data sections, picking, border mesh, grid painting, cell gates.
use crate::reatk_b1_4c0000d::{push, Ev};

/// Section index from a coordinate: (float_to_int(x) - 0x800) >> 12.
pub fn section_of(x: f32) -> i32 { ((x as i32) - 0x800) >> 12 }
/// Section minimum coordinate: ((s << 12) + 0x800) as float.
pub fn section_min(s: i32) -> f32 { ((s << 12) + 0x800) as f32 }

/// 0x004d7680: update seen data. Interior with rotation: the position
/// is rotated by the seam, then all 9 neighbouring sections (i,j in
/// -1..=1, i outer) are fetched and applied in order, stopping at the
/// first missing section. Interior without rotation: the home section
/// is fetched, the corner offsets are computed against the margin seam
/// (note the body's max corner uses (sec + 0x1000) << 12), extra
/// sections are appended in x, y, xy order, and up to 4 are applied,
/// stopping at the first missing. Exterior: seen data is created and
/// attached (modified flag 0x80000000) when missing; a successful apply
/// clears it and marks the cell fully seen.
pub fn update_seen(ev: &mut Ev, interior: bool, rotation: f32, pos: [f32; 3],
                   margin: f32, has_seen: bool, apply_ok: bool,
                   present: &dyn Fn(i32, i32) -> bool, data_xy: (i32, i32)) {
    if interior {
        let adj = pos;
        if rotation != 0.0 {
            push(ev, "rotate_pos".into());
            let sx = section_of(adj[0]); let sy = section_of(adj[1]);
            let mut count = 0usize;
            let mut secs: Vec<(i32, i32)> = Vec::new();
            for i in -1..=1 { for j in -1..=1 { secs.push((sx + i, sy + j)); count += 1; } }
            let _ = count;
            for (i, s) in secs.iter().enumerate() {
                if present(s.0, s.1) {
                    push(ev, format!("apply:{i}:{}:{}", section_min(s.0), section_min(s.1)));
                } else { break; }
            }
        } else {
            let sx = section_of(adj[0]); let sy = section_of(adj[1]);
            let minx = section_min(sx); let miny = section_min(sy);
            let maxx = (((sx + 0x1000) << 12) + 0x800) as f32;
            let maxy = (((sy + 0x1000) << 12) + 0x800) as f32;
            let mut xo = 0; let mut yo = 0;
            if adj[0] - margin <= minx { xo = -1; } else if adj[0] + margin >= maxx { xo = 1; }
            if adj[1] - margin <= miny { yo = -1; } else if adj[1] + margin >= maxy { yo = 1; }
            let mut secs: Vec<(i32, i32)> = vec![(sx, sy)];
            if xo != 0 { secs.push((sx + xo, sy)); }
            if yo != 0 { secs.push((sx, sy + yo)); }
            if xo != 0 && yo != 0 { secs.push((sx + xo, sy + yo)); }
            for (i, s) in secs.iter().enumerate() {
                if present(s.0, s.1) {
                    push(ev, format!("apply:{i}:{}:{}", section_min(s.0), section_min(s.1)));
                } else { break; }
            }
        }
    } else {
        if !has_seen {
            push(ev, "create_seen".into());
            push(ev, "attach_seen".into());
            push(ev, "modified:2147483648".into());
        }
        push(ev, format!("apply_exterior:{}:{}", (data_xy.0 << 12) as f32, (data_xy.1 << 12) as f32));
        if apply_ok {
            push(ev, "clear_seen".into());
            push(ev, "fully_seen:1".into());
        }
    }
}

/// 0x004d7180: pick test. A null pick returns false. Refs are walked in
/// list order; refs with a node are pick-tested through the seam; on a
/// hit the first processed position's distance to the target is
/// compared (< distance) and success breaks the walk.
pub fn pick_test(has_pick: bool, refs: &[Option<bool>], hit: &dyn Fn(usize) -> Option<f32>,
                 distance: f32) -> bool {
    if !has_pick { return false; }
    for (i, r) in refs.iter().enumerate() {
        if r.is_none() { continue; }
        if let Some(d) = hit(i) {
            if d < distance { return true; }
        }
    }
    false
}

/// Border index mapping from 0x004cea70: only border cells are used;
/// column 0 -> row; row 32 -> 32 + col; column 32 -> 64 + (32 - row);
/// row 0 -> 96 + (32 - col), evaluated in this priority order.
pub fn border_index(row: usize, col: usize) -> Option<usize> {
    if !(row == 0 || col == 0 || row == 32 || col == 32) { return None; }
    if col == 0 { Some(row) }
    else if row == 32 { Some(32 + col) }
    else if col == 32 { Some(64 + (32 - row)) }
    else { Some(96 + (32 - col)) }
}

/// 0x004cea70: build the border mesh. Not loaded or no root -> nothing.
/// An existing mesh is detached and cleared. When hidden, stop there.
/// Border vertices (33x33 scan) alternate the two global colour sets by
/// index parity (each channel / 255, alpha 1), flag 1, height from the
/// height seam + 5. The mesh (128 verts) is created, translated,
/// given texture and light properties (light field set from 33),
/// updated and attached.
pub fn build_border(ev: &mut Ev, loaded: bool, has_root: bool, has_mesh: bool, show: bool,
                    even: [i32; 3], odd: [i32; 3], height: &dyn Fn(f32, f32) -> f32) {
    if !loaded { return; }
    if !has_root { return; }
    if has_mesh { push(ev, "detach_mesh".into()); push(ev, "clear_mesh".into()); }
    if !show { return; }
    for row in 0..33usize { for col in 0..33usize {
        if let Some(idx) = border_index(row, col) {
            let src = if idx % 2 != 0 { odd } else { even };
            push(ev, format!("vert:{idx}:{}:{}", height(row as f32 * 128.0, col as f32 * 128.0) + 5.0,
                (src[0] as f32) / 255.0));
        }
    } }
    push(ev, "create_mesh:128".into());
    push(ev, "set_translate".into());
    push(ev, "attach_texture".into());
    push(ev, "attach_light:33".into());
    push(ev, "update_mesh".into());
    push(ev, "attach_mesh".into());
    push(ev, "update_scene".into());
    push(ev, "update:0".into());
}

/// Alpha for a grid paint cell in 0x004d5980:
/// (255.0 - rand_seam - distance / radius * falloff_seam) truncated.
pub fn grid_alpha(rand: f32, falloff: f32, distance: f32, radius: f32) -> u8 {
    (255.0 - rand - distance / radius * falloff) as u8
}

/// Neighbour quadrant classification in 0x004d5980, in body order:
/// returns (name, adjusted index) for an out-of-range cell, or None for
/// an in-range cell (handled by direct pixel write).
pub fn grid_quadrant(x: i32, y: i32, stride: i32) -> Option<(&'static str, i32)> {
    if (0..64).contains(&y) && (0..64).contains(&x) { return None; }
    if y >= 64 && x < 0 { Some(("up_left", (y - 64) * stride + x + 64)) }
    else if y >= 64 && x >= 64 { Some(("up_right", (y - 64) * stride + x - 64)) }
    else if y < 0 && x < 0 { Some(("down_left", (y + 64) * stride + x + 64)) }
    else if y < 0 && x >= 64 { Some(("down_right", (y + 64) * stride + x - 64)) }
    else if y >= 64 { Some(("up", (y - 64) * stride + x)) }
    else if y < 0 { Some(("down", (y + 64) * stride + x)) }
    else if x >= 64 { Some(("right", y * stride + x - 64)) }
    else { Some(("left", y * stride + x + 64)) }
}

/// 0x004d5980: paint the local map. Guards: global disable flag, cell
/// flag bit 0, empty world name. A set global triggers the seam call.
/// Radius 0, > 0x400, or (as unsigned) huge becomes 300; the centre is
/// the cell position / 64 and the radius shifts right by 6. Inside the
/// lock, an empty pixel buffer is initialised; cells within the radius
/// (euclidean, f64 sqrt in the body — modelled in f32 here with the
/// seam constants) write 0xff over existing pixels or the computed
/// alpha into empty ones; out-of-range cells go to the neighbour seam
/// with the quadrant-adjusted index.
#[allow(clippy::too_many_arguments)]
pub fn paint_grid(ev: &mut Ev, disabled: bool, flags: u32, world_empty: bool,
                  global_set: bool, mut radius: u32, has_texture: bool,
                  cell_ok: bool, centre: (f32, f32), stride: i32,
                  pixels: &mut [u8], rand: f32, falloff: f32) {
    if disabled { return; }
    if flags & 1 != 0 || world_empty { return; }
    if global_set { push(ev, "global_call".into()); }
    if radius == 0 || radius > 0x400 { radius = 300; }
    if !has_texture { push(ev, "create_texture".into()); }
    if !cell_ok { return; }
    let cx = centre.0 / 64.0; let cy = centre.1 / 64.0;
    let r = (radius >> 6) as i32;
    let rf = r as f32;
    push(ev, "lock".into());
    if pixels.iter().all(|&p| p == 0) { push(ev, "init_pixels".into()); }
    let (icx, icy) = (cx as i32, cy as i32);
    for y in (icy - r)..(icy + r) {
        for x in (icx - r)..(icx + r) {
            let d = ((cx - x as f32) * (cx - x as f32) + (cy - y as f32) * (cy - y as f32)).sqrt();
            if d <= rf {
                let alpha = grid_alpha(rand, falloff, d, rf);
                match grid_quadrant(x, y, stride) {
                    None => {
                        let idx = (y * stride + x) as usize;
                        if pixels[idx] != 0 { pixels[idx] = 0xff; } else { pixels[idx] = alpha; }
                    }
                    Some((name, idx)) => push(ev, format!("neighbour:{name}:{idx}:{alpha}")),
                }
            }
        }
    }
    push(ev, "unlock".into());
}

/// 0x004df450: cell load gate. Flag 0x10 already set returns true at
/// once. Otherwise each file (counted from the list first) that is
/// present and loaded contributes: the special attach seam when both
/// counters are zero and a payload exists, else the file load seam;
/// failure of either, or of the follow-up seam, clears ok. Flag 0x10 is
/// then set, the global toggle is flipped around the virtual seam, and
/// ok is returned.
pub fn load_gate(ev: &mut Ev, flags: u32, files: &[(bool, bool, bool, bool, bool)],
                 state: &mut u32) -> bool {
    if flags & 0x10 != 0 { return true; }
    let mut ok = true;
    for (present, loaded, counters_zero, has_payload, seam_ok) in files {
        if *present && *loaded {
            let b = if *counters_zero && *has_payload {
                push(ev, "attach_payload".into()); *seam_ok
            } else {
                push(ev, "file_load".into()); *seam_ok
            };
            if !b || !*seam_ok { ok = false; }
            push(ev, "followup".into());
        }
    }
    *state |= 0x10;
    push(ev, "toggle_around_virtual".into());
    ok
}

/// 0x004de880: remove one ref. Null returns. The counter decrements
/// when the ref reports loaded. Context assignment happens only when
/// the ref is not flagged and the global byte is clear (context seam or
/// the global default). After removal, type 6 or 5 forwards to the
/// global seam. The loaded block runs its ordered sub-steps. Flag 0x400
/// clears the extra list, forwards to the parent when flag bit 0 is
/// clear, and returns early. Otherwise the ref is flagged 0, the
/// four-slot cross-clear runs for the global base form, and the final
/// seam fires unless bit14 / flagged / global byte conditions hold.
#[allow(clippy::too_many_arguments)]
pub fn remove_ref(ev: &mut Ev, has_ref: bool, loaded_flag: bool, flagged: bool,
                  global_byte: bool, cell_type: i32, loaded_cell: bool,
                  ctx_bit2: bool, ref_loaded2: bool, ref_flag3: bool,
                  flags08: u32, flags24: u32, has_parent: bool,
                  is_global_base: bool, slots: &[Option<[Option<usize>; 4]>],
                  self_idx: usize, bit14: bool, ref_flagged2: bool,
                  counter: &mut i32) {
    if !has_ref { return; }
    if loaded_flag { *counter -= 1; }
    if !flagged && !global_byte { push(ev, "assign_context".into()); }
    push(ev, "remove".into());
    if cell_type == 6 || cell_type == 5 { push(ev, "global_forward".into()); }
    if loaded_cell {
        if ctx_bit2 || ref_loaded2 { push(ev, "remove_loaded_first".into()); }
        if ref_flag3 { push(ev, "loaded_seam".into()); }
        push(ev, "remove_loaded_second".into());
        push(ev, "loaded_tail".into());
    }
    if flags08 & 0x400 != 0 {
        push(ev, "clear_extra".into());
        if flags24 & 1 == 0 && has_parent { push(ev, "parent_forward".into()); }
        return;
    }
    push(ev, "flag_ref:0".into());
    if is_global_base {
        for s in slots.iter().flatten() {
            for inner in s.iter() {
                if let Some(j) = inner { if *j == self_idx { push(ev, format!("cross_clear:{j}")); } }
            }
        }
    }
    if !bit14 && !ref_flagged2 && !global_byte { push(ev, "final_seam:1".into()); }
}
