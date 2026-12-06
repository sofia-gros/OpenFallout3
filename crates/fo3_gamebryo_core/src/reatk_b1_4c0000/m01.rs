//! Pure computation and value gates (addresses in MAPPING.md).

/// Thread-local flag byte returned verbatim.
pub fn tls_flag(value: u8) -> u8 { value }

/// First non-zero element, scanning in order; 0 when none.
pub fn list_first(items: &[i32]) -> i32 {
    for &v in items { if v != 0 { return v; } }
    0
}

pub struct ListSets { pub fallback: Vec<i32>, pub first: Vec<i32>, pub second: Vec<i32> }
pub struct SelectState { pub keep: i32, pub list_index: usize }

/// Zeroes the scratch fields, selects the list by type (0x28 first,
/// 0x29 second, otherwise none -> fallback), returns its first element.
pub fn run_select(state: &mut SelectState, kind: i32, sets: &ListSets) -> i32 {
    state.keep = 0;
    state.list_index = 0;
    let selected = match kind {
        0x28 => &sets.first,
        0x29 => &sets.second,
        _ => &sets.fallback,
    };
    list_first(selected)
}

/// Standalone selection (same trace as run_select).
pub fn select_first(kind: i32, sets: &ListSets) -> i32 {
    let mut st = SelectState { keep: 0, list_index: 0 };
    run_select(&mut st, kind, sets)
}

pub struct SlotMap { pub buckets: Vec<Vec<(i32, i32)>>, pub count: usize }

/// Hash-map insert: walk the bucket chain; on a key match release then
/// assign in place and return; otherwise allocate, assign, link at the
/// bucket head and grow the count. Events: "alloc", "release:<key>",
/// "assign:<key>:<value>" are emitted through the closures by the caller
/// in the tests; here the structural trace is the bucket/count change
/// plus the callback order (release before assign on replace; alloc
/// before assign on insert).
pub fn map_insert<FB, FE, FA, FR, FL>(map: &mut SlotMap, key: i32, value: i32,
    bucket: FB, equal: FE, mut assign: FA, mut release: FR, mut alloc: FL)
where FB: Fn(i32) -> usize, FE: Fn(i32, i32) -> bool,
      FA: FnMut(i32, i32), FR: FnMut(i32), FL: FnMut() {
    let index = bucket(key);
    for entry in map.buckets[index].iter_mut() {
        if equal(key, entry.0) {
            release(key);
            assign(key, value);
            entry.1 = value;
            return;
        }
    }
    alloc();
    assign(key, value);
    map.buckets[index].insert(0, (key, value));
    map.count += 1;
}

pub struct CellRect { pub flagged: bool, pub cell: Option<(i32, i32)> }

/// Distance from a point to the cell rectangle [x, x+extent) by
/// [y, y+extent), where x = cell_x << 12 and y = cell_y << 12. The
/// flagged state (or a missing cell) uses cell (0, 0). Corner cases go
/// through the distance seam; the right-edge non-corner case keeps the
/// original's `x - px` result exactly as written in the body.
pub fn cell_distance<FD>(cell: &CellRect, px: f32, py: f32, extent: f32, dist: FD) -> f32
where FD: Fn(f32, f32, f32, f32) -> f32 {
    let (ix, iy) = if !cell.flagged { cell.cell.unwrap_or((0, 0)) } else { (0, 0) };
    let x = (ix << 12) as f32;
    let maxx = x + extent;
    let y = (iy << 12) as f32;
    let maxy = y + extent;
    if px < x {
        if py > maxy { return dist(px, py, x, maxy); }
        if py < y { return dist(px, py, x, y); }
        return x - px;
    }
    if px > maxx {
        if py > maxy { return dist(px, py, maxx, maxy); }
        if py < y { return dist(px, py, maxx, y); }
        return x - px;
    }
    if py > maxy { return py - maxy; }
    if py < y { return y - py; }
    0.0
}

/// Centroid of triangle `tri`: starts from a copy of the first vertex,
/// then each component is (a + b + c) * 0.33333298563957214 evaluated in
/// the body's order (x fully first; y uses b.y + original out.y; z uses
/// b.z + original out.z).
pub fn tri_centroid(verts: &[[f32; 3]], tris: &[[u16; 3]], tri: usize) -> [f32; 3] {
    let t = tris[tri];
    let mut out = verts[t[0] as usize];
    let b = verts[t[1] as usize];
    let c = verts[t[2] as usize];
    const K: f32 = 0.33333298563957214;
    let mut s = out[0] + b[0];
    s += c[0];
    out[0] = s * K;
    s = b[1] + out[1];
    s += c[1];
    out[1] = s * K;
    s = b[2] + out[2];
    s += c[2];
    out[2] = s * K;
    out
}

/// Gated float: only when (flags & 2) && !(flags & 1). Then a stored
/// value other than FLT_MAX wins; the sentinel falls back to the source
/// seam, then to 0. Otherwise returns -FLT_MAX.
pub fn gated_float(flags: u8, _unused: bool, stored: f32, source: Option<f32>) -> f32 {
    if (flags & 2) != 0 && (flags & 1) == 0 {
        if stored != f32::MAX { return stored; }
        if let Some(v) = source { return v; }
        return 0.0;
    }
    -f32::MAX
}

/// Branch value: flag set -> (sign set ? sub seam value : 0);
/// flag clear -> other seam value. Seam results arrive pre-resolved.
pub fn branch_value(flag: bool, sign: bool, sub: i32, other: i32) -> i32 {
    if flag {
        if !sign { return 0; }
        return sub;
    }
    other
}

/// Min/max of the z component over 0x121 fetched triples, but only for
/// group < 0x10; the range starts at (FLT_MAX, -FLT_MAX).
pub fn z_range<FF>(group: i32, mut fetch: FF) -> (f32, f32)
where FF: FnMut(i32, i32) -> [f32; 3] {
    let mut range = (f32::MAX, -f32::MAX);
    if group < 0x10 {
        for i in 0..0x121 {
            let t = fetch(group, i);
            let value = t[2];
            if value < range.0 { range.0 = value; }
            if value > range.1 { range.1 = value; }
        }
    }
    range
}

/// Shift-remove entry `index` of row `group` (guard: group < 4,
/// index < 6, data present): ids shift left and slot 5 zeroes; when a
/// weights table is present, every one of its 0x121 rows shifts the
/// same way and zeroes slot 5.
pub fn shift_remove(ids: &mut Vec<Vec<i32>>, weights: &mut Option<&mut Vec<Vec<Vec<f32>>>>,
    group: usize, index: usize) {
    if group < 4 && index < 6 {
        let row = &mut ids[group];
        for i in index..5 { row[i] = row[i + 1]; }
        row[5] = 0;
        if let Some(w) = weights.as_deref_mut() {
            for j in 0..0x121usize {
                if j < w[group].len() {
                    for i in index..5 { w[group][j][i] = w[group][j][i + 1]; }
                    w[group][j][5] = 0.0;
                }
            }
        }
    }
}

/// Value gated by flags & 1: 0.0 unless the flag is set and a value
/// was resolved through the data seam.
pub fn flag_value(flags: u32, resolved: Option<f32>) -> f32 {
    let mut result = 0.0f32;
    if (flags & 1) != 0 {
        if let Some(v) = resolved { result = v; }
    }
    result
}

/// Gated int: requires (flags & 1) and a data record; then the target
/// seam wins only when the DC bit-5 flag is set and a target exists,
/// otherwise the record's stored value; 0 when the gate fails.
pub fn gated_int(flags: u32, stored: Option<i32>, target: Option<i32>, dc_bit5: bool) -> i32 {
    if (flags & 1) != 0 {
        if let Some(v) = stored {
            if dc_bit5 {
                if let Some(t) = target { return t; }
            }
            return v;
        }
    }
    0
}

/// Lookup-then-resolve: result starts 0; only a successful lookup
/// resolves (field18, field3c) through the seam.
pub fn lookup_resolve<FR>(found: bool, a: i32, b: i32, resolve: FR) -> i32
where FR: FnOnce(i32, i32) -> i32 {
    let mut result = 0;
    if found { result = resolve(a, b); }
    result
}

pub struct LookupCtx { pub ok: bool, pub index: usize }
pub struct EntryRec { pub count: u16, pub items: Vec<i32> }

/// First stored item of the looked-up entry, with every link of the
/// chain (lookup ok, table present, entry present, count > 0) checked
/// in order; 0 when any link is missing.
pub fn first_entry_value(ctx: &LookupCtx, entries: Option<&Vec<Option<EntryRec>>>, _key: i32) -> i32 {
    if ctx.ok {
        if let Some(table) = entries {
            if let Some(Some(entry)) = table.get(ctx.index) {
                if entry.count > 0 {
                    return entry.items[0];
                }
            }
        }
    }
    0
}
