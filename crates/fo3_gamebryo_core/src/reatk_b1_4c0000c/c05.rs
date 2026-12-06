//! Neighbour gathering, land-texture finalisation, lazy object
//! creation, form selection, reference counting and region
//! weighting (addresses in MAPPING.md).

/// The eight neighbour offsets of 0x004d1770, in body order.
pub fn neighbour_offsets() -> [(i32, i32); 8] {
    [(-1, 1), (0, 1), (1, 1), (-1, 0), (1, 0), (-1, -1), (0, -1), (1, -1)]
}

/// 0x004d1770: for each of the eight offsets in body order: a cell
/// whose data exists is taken directly; else, when the cell exists,
/// initialisation is allowed and the output flag array is present,
/// the cell's data is taken, its initialise seam runs with 0 and
/// the flag is set; otherwise the slot is None. A null output array
/// in the body returns immediately (modelled: caller passes cells).
pub struct Neighbour { pub has_data: bool, pub id: i32 }
pub fn collect_neighbours(cells: &[Option<Neighbour>; 8], initialize: bool) -> ([Option<i32>; 8], [bool; 8]) {
    let mut out = [None; 8];
    let mut init = [false; 8];
    for i in 0..8 {
        if let Some(cell) = &cells[i] {
            if cell.has_data {
                out[i] = Some(cell.id);
            } else if initialize {
                out[i] = Some(cell.id);
                init[i] = true;
            }
        }
    }
    (out, init)
}

/// 0x004d2fb0: land-texture finalisation. When already initialised
/// it returns at once. Otherwise it walks the grass list: each
/// entry's id is remapped through the file seam, cast to grass;
/// failures log the exact MASTERFILE message (modelled as an
/// event), then unlink via the previous node or remove the head;
/// successes store the grass pointer and advance. Then the texture
/// set is remapped/cast the same way, with its three possible log
/// lines, and specular is cleared. Finally the initialised flag is
/// set. Events record the trace order.
pub struct GrassEntry { pub remapped_ok: bool }
pub fn finalise_land_texture(initialised: bool, grass: &[GrassEntry], texture_set: Option<(bool, bool, bool)>) -> Vec<String> {
    if initialised { return Vec::new(); }
    let mut ev = Vec::new();
    let mut previous = false;
    for (i, g) in grass.iter().enumerate() {
        if !g.remapped_ok {
            ev.push(format!("log-grass:{}", i));
            if previous { ev.push(format!("unlink:{}", i)); } else { ev.push("remove-head".into()); }
        } else {
            ev.push(format!("store-grass:{}", i));
            previous = true;
        }
    }
    if let Some((ok, has_diffuse, has_normal)) = texture_set {
        if !ok {
            ev.push("log-textureset".into());
        } else {
            if !has_diffuse { ev.push("log-diffuse".into()); }
            if !has_normal { ev.push("log-normal".into()); }
            ev.push("clear-specular".into());
        }
    }
    ev.push("set-initialised".into());
    ev
}

/// 0x004d5120: lazy sub-object creation. When the slot is already
/// filled it is returned as-is; otherwise the object is created by
/// the direct constructor when flag bit 0 is set, else through the
/// helper seam, stored into the slot via the slot seam, and the
/// slot content returned.
pub fn lazy_create(slot: Option<i32>, flag_bit0: bool, direct_id: i32, helper_id: i32, ev: &mut Vec<String>) -> i32 {
    if let Some(p) = slot { return p; }
    let p = if flag_bit0 { ev.push("create-direct".into()); direct_id } else { ev.push("create-helper".into()); helper_id };
    ev.push(format!("store-slot:{}", p));
    p
}

/// 0x004d5710: form selection. The slot form wins; when absent,
/// the parent's form is used only when state bit 0 is clear and a
/// parent exists; when still absent, the global default token seam
/// is used. Finally, when the alternate flag (flags bit 3, passed
/// as `alt_enabled`) is set and the result has an alternate, the
/// alternate replaces it.
pub fn select_form(slot: Option<i32>, state: u32, alt_enabled: bool, parent: Option<i32>, default_token: i32, alternate: Option<i32>) -> i32 {
    let mut result = slot;
    if result.is_none() {
        if (state & 1) == 0 {
            if let Some(p) = parent { result = Some(p); }
        }
        if result.is_none() { result = Some(default_token); }
    }
    if let (Some(r), Some(alt)) = (result, alternate) {
        if alt_enabled { return alt; }
        return r;
    }
    result.unwrap()
}

/// 0x004d6190: under the cell lock, counts list items whose base
/// form type is 0x1e (null items skipped), then unlocks.
pub fn count_type_refs(items: &[Option<u8>]) -> (i32, Vec<String>) {
    let mut ev = vec!["lock".to_string()];
    let mut count = 0;
    for item in items {
        if let Some(ty) = item {
            if *ty == 0x1e { count += 1; }
        }
    }
    ev.push("unlock".into());
    (count, ev)
}

/// 0x004d6810: region weight at a point. Interior cells and empty
/// lists return 0. The walk skips flagged items and items without
/// valid data; a priority item (the 0x004f1540 seam) must beat the
/// best priority so far or the item is skipped, and once a priority
/// was seen, non-priority items are skipped. Boundary factors are
/// folded with the min seam: the first loop runs while s == 0, the
/// second (after the type checks) unconditionally; each factor is
/// clamped to 1.0 before folding. Priority items reset f to FLT_MAX
/// and record the priority. Type 2 / type 6 items with a matching
/// query run their record checks and may skip. The result folds f
/// with s via the max seam, and is clamped: negative -> 0, > 1 -> 0.
pub struct RegionItem {
    pub flagged: bool, pub valid: bool, pub priority: Option<i32>,
    pub kind: i32, pub boundary: Vec<f32>, pub check_ok: bool,
}
pub fn region_weight(interior: bool, items: &[RegionItem], query: Option<(i32, bool)>) -> f32 {
    if interior || items.is_empty() { return 0.0; }
    let mut eb: i32 = -1;
    let mut f = f32::MAX;
    for item in items {
        if item.flagged { continue; }
        if !item.valid { continue; }
        if let Some(p) = item.priority {
            if p <= eb { continue; }
        } else if eb >= 0 { continue; }
        let mut s = 0.0f32;
        for &h0 in &item.boundary {
            if s > 0.0 { break; }
            let h = if h0 > 1.0 { 1.0 } else { h0 };
            s = s.min(h);
        }
        if s <= 0.0 { continue; }
        if let Some(p) = item.priority {
            f = f32::MAX;
            eb = p;
        }
        if item.kind == 2 {
            if let Some((qk, has_form)) = query {
                if has_form && qk == 0 && !item.check_ok { continue; }
            }
        } else if item.kind == 6 {
            if let Some((qk, has_form)) = query {
                if has_form && qk == 1 && !item.check_ok { continue; }
            }
        }
        for &h0 in &item.boundary {
            let h = if h0 > 1.0 { 1.0 } else { h0 };
            s = s.min(h);
        }
        f = f.max(s);
    }
    if f < 0.0 { f = 0.0; }
    if f > 1.0 { f = 0.0; }
    f
}
