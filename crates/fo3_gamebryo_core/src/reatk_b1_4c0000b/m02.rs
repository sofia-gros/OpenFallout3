//! Batch 2 drafts (addresses in MAPPING.md).

/// Shared drain trace for 0x004c18d0 / 0x004c1990: repeatedly pull the
/// next entry under lock; the loop ends when the iterator flags gain
/// bit 1 (value 2). `step` returns (found, value, flags).
pub fn drain_map<FN, FH>(mut step: FN, mut on_found: FH, events: &mut Vec<String>)
where FN: FnMut() -> (bool, Option<i32>, u8), FH: FnMut(i32, bool) {
    loop {
        let (found, value, flags) = step();
        on_found(value.unwrap_or(0), found);
        if let Some(v) = value {
            events.push(format!("decref:{}", v));
        }
        if (flags & 2) != 0 { break; }
    }
}

/// 0x004c18d0: on a successful pull the manager seam removes the value
/// (flag 0) before the local reference is decremented.
pub fn drain_map_remove<FN, FR>(step: FN, mut remove: FR, events: &mut Vec<String>)
where FN: FnMut() -> (bool, Option<i32>, u8), FR: FnMut(i32, i32) {
    drain_map(step, |v, found| { if found { remove(v, 0); } }, events);
}

/// 0x004c1990: on a successful pull, an item of type 5 receives its
/// apply call before the reference decrement (delete at zero, modelled
/// by the same decref event).
pub fn drain_map_typed<FN, FA>(step: FN, item_type: &dyn Fn(i32) -> i32,
    mut apply: FA, events: &mut Vec<String>)
where FN: FnMut() -> (bool, Option<i32>, u8), FA: FnMut(i32) {
    drain_map(step, |v, found| {
        if found && item_type(v) == 5 { apply(v); }
    }, events);
}

pub struct ImodData {
    pub header: Vec<u8>,
    /// (bytes, element count) in body order for the 13 key arrays.
    pub arrays: Vec<(Vec<u8>, usize)>,
    /// [21][2] grid of (bytes, element count).
    pub grid: Vec<(Vec<u8>, usize)>,
}

/// Byte comparison of the first `count` elements of size `elem`.
fn cmp_prefix(a: &[u8], b: &[u8], count: usize, elem: usize) -> bool {
    let n = count * elem;
    a.get(..n) == b.get(..n)
}

/// 0x004c3bd0: returns true on any difference. A failed cast is a
/// difference; both sides are prepared (seam events) before the base
/// comparison; then header, the 13 arrays in body order, and the
/// 21x2 grid, each short-circuiting on the first mismatch.
pub fn imod_differs<FP, FB>(cast_ok: bool, a: &ImodData, b: &ImodData,
    elem: usize, events: &mut Vec<String>, mut prepare: FP, mut base_diff: FB) -> bool
where FP: FnMut(&str), FB: FnMut() -> bool {
    if !cast_ok { return true; }
    prepare("self");
    prepare("other");
    if base_diff() { return true; }
    if a.header != b.header { return true; }
    for i in 0..a.arrays.len() {
        if !cmp_prefix(&a.arrays[i].0, &b.arrays[i].0, a.arrays[i].1, elem) { return true; }
    }
    for i in 0..a.grid.len() {
        if !cmp_prefix(&a.grid[i].0, &b.grid[i].0, a.grid[i].1, elem) { return true; }
    }
    let _ = events;
    false
}

pub struct EndianData {
    pub f04: u32, pub grid: [[u32; 2]; 21],
    pub b4: u32, pub b8: u32, pub b0: u32, pub ec: u32, pub bc: u32,
    pub c0: u32, pub c4: u32, pub e4: u32, pub e8: u32, pub cc: u32,
    pub d0: u32, pub d4: u32, pub d8: u32, pub dc: u32, pub f0: u32,
}

/// 0x004c45e0: byte-swap f04, the whole 21x2 grid (i outer, j inner),
/// then b4, b8, b0, ec, bc, c0, c4, e4, e8, cc, d0, d4, d8, dc, f0 in
/// exactly the body's order.
pub fn endian_swap_all(d: &mut EndianData) {
    d.f04 = d.f04.swap_bytes();
    for i in 0..21 { for j in 0..2 { d.grid[i][j] = d.grid[i][j].swap_bytes(); } }
    d.b4 = d.b4.swap_bytes();
    d.b8 = d.b8.swap_bytes();
    d.b0 = d.b0.swap_bytes();
    d.ec = d.ec.swap_bytes();
    d.bc = d.bc.swap_bytes();
    d.c0 = d.c0.swap_bytes();
    d.c4 = d.c4.swap_bytes();
    d.e4 = d.e4.swap_bytes();
    d.e8 = d.e8.swap_bytes();
    d.cc = d.cc.swap_bytes();
    d.d0 = d.d0.swap_bytes();
    d.d4 = d.d4.swap_bytes();
    d.d8 = d.d8.swap_bytes();
    d.dc = d.dc.swap_bytes();
    d.f0 = d.f0.swap_bytes();
}

pub struct EnableData { pub pt: [f32; 3], pub w: f32 }
pub struct EnableObj { pub flags: u32, pub data: Option<EnableData> }

/// 0x004d4380: set or clear flag 0x800; if the data block is missing,
/// allocate (0x20 bytes, seam), install it (seam) and initialise it
/// (point := global point seam value, w := 0); finally, when enabling,
/// set w = 1.0.
pub fn set_enabled<FA, FI>(obj: &mut EnableObj, enable: bool, global_pt: [f32; 3],
    mut alloc: FA, mut install: FI)
where FA: FnMut(u32), FI: FnMut() {
    if enable { obj.flags |= 0x800; } else { obj.flags &= !0x800; }
    if obj.data.is_none() {
        alloc(0x20);
        install();
        obj.data = Some(EnableData { pt: global_pt, w: 0.0 });
    }
    if enable {
        if let Some(d) = obj.data.as_mut() { d.w = 1.0; }
    }
}

pub type Mat3 = [f32; 9];

/// Row-major 3x3 multiply as the body's operator*.
pub fn mat_mul(a: &Mat3, b: &Mat3) -> Mat3 {
    let mut o = [0.0f32; 9];
    for r in 0..3 { for c in 0..3 {
        o[r * 3 + c] = a[r * 3] * b[c] + a[r * 3 + 1] * b[3 + c] + a[r * 3 + 2] * b[6 + c];
    } }
    o
}

/// 0x004ddb90: sweep 3 X-rotations (starting at 45 degrees, stepping
/// -45) against 8 Z-rotations (0..315 step 45); every combined matrix
/// mz * mx goes to the probe seam; any failure clears the result but
/// the sweep always runs to completion.
pub fn sweep_orientations<FS, FP>(mut sincos: FS, mut probe: FP) -> bool
where FS: FnMut(f64) -> (f32, f32), FP: FnMut(&Mat3) -> bool {
    let mut ok = true;
    let mut ang: i32 = 45;
    for _ in 0..3 {
        let (sx, cx) = sincos(ang as f64 * 0.01745329238474369);
        let mx: Mat3 = [1.0, 0.0, 0.0, 0.0, cx, sx, 0.0, -sx, cx];
        ang -= 45;
        let mut off: i32 = 0;
        for _ in 0..8 {
            let (sz, cz) = sincos(off as f64 * 0.01745329238474369);
            let mz: Mat3 = [cz, sz, 0.0, -sz, cz, 0.0, 0.0, 0.0, 1.0];
            off += 45;
            let out = mat_mul(&mz, &mx);
            if !probe(&out) { ok = false; }
        }
    }
    ok
}

pub struct ResolveObj { pub field: i32 }

/// 0x004c0f50: prepare the argument object (size 12), fetch and
/// classify its result, store it; a present result is kept only for
/// type 'A' (0x41), or type '9' (0x39) with flag bit0 set; otherwise
/// the stored field is cleared again.
pub fn resolve_result<FP, FF, FC>(owner: &mut ResolveObj,
    mut prepare: FP, mut fetch: FF, mut classify: FC)
where FP: FnMut(i32), FF: FnMut() -> Option<i32>, FC: FnMut(Option<i32>) -> Option<(i32, u8, u8)> {
    prepare(12);
    let raw = fetch();
    let result = classify(raw);
    owner.field = result.map(|r| r.0).unwrap_or(0);
    if let Some((_, ty, flags)) = result {
        match ty {
            0x39 => { if (flags & 1) != 0 { return; } }
            0x41 => { return; }
            _ => {}
        }
        owner.field = 0;
    }
}

pub struct SampleData {
    pub points: Option<Vec<Option<Vec<[f32; 3]>>>>,
    pub nodes: Option<Vec<Option<Vec<[f32; 3]>>>>,
    pub offset: f32,
}

/// Base height for 0x004cad60: the global seam value, replaced by the
/// source chain value when both links are present.
pub fn base_height<FS, FV>(global: f32, source: Option<i32>,
    mut get_value: FS, mut value_of: FV) -> f32
where FS: FnMut(i32) -> Option<i32>, FV: FnMut(i32) -> f32 {
    let mut h = global;
    if let Some(s) = source {
        if let Some(v) = get_value(s) { h = value_of(v); }
    }
    h
}

/// 0x004cad60: with no data or no point table, the point is
/// (0, 0, base height) with NO offset added. Otherwise the indexed
/// point (direct table, else node vertices, else base fallback) gets
/// the data offset added to z.
pub fn sample_point(data: Option<&SampleData>, index: usize, vert: usize,
    base: f32) -> [f32; 3] {
    let Some(d) = data else { return [0.0, 0.0, base] };
    let Some(points) = &d.points else { return [0.0, 0.0, base] };
    let mut out: [f32; 3];
    if let Some(p) = &points[index] {
        out = p[vert];
    } else if let Some(nodes) = &d.nodes {
        if let Some(n) = &nodes[index] {
            out = n[vert];
        } else {
            out = [0.0, 0.0, base];
        }
    } else {
        out = [0.0, 0.0, base];
    }
    out[2] += d.offset;
    out
}

/// 0x004d6cb0: under the named lock, walk the list from its head for
/// the first item whose base equals the global seam value; then the
/// lock count decrement / compare-exchange release, as in the body.
pub fn locked_find(items: &[Option<(i32, i32)>], target: i32,
    lock_count: &mut i32, events: &mut Vec<String>) -> Option<i32> {
    let mut found = None;
    events.push("lock".into());
    for item in items {
        if let Some((id, base)) = item {
            if *base == target { found = Some(*id); break; }
        }
    }
    *lock_count -= 1;
    if *lock_count == 0 { events.push("cas-release".into()); }
    found
}

/// 0x004c11d0: a present form passing the manager-A check (flag 0) is
/// handed to manager-B; the sink always receives compute(base, count).
pub fn form_dispatch<FC, FH, FS>(form: Option<i32>, base: i32, count: i32,
    mut check: FC, mut handle: FH, mut compute: FS, events: &mut Vec<String>)
where FC: FnMut(i32, i32) -> bool, FH: FnMut(i32), FS: FnMut(i32, i32) -> i32 {
    if let Some(f) = form {
        if check(f, 0) { handle(f); }
    }
    let value = compute(base, count);
    events.push(format!("apply:{}", value));
}

/// 0x004c3500: initialise self (seam); when the global flag byte is
/// non-zero, release the pool block; serialise the block with the tag
/// 0x4d414e44 and size 0x98; release again under the same condition;
/// return the self-view seam result.
pub fn pool_serialize<FI, FR, FS, FV>(global_on: bool, events: &mut Vec<String>,
    mut init: FI, mut release: FR, mut serialize: FS, mut view: FV) -> i32
where FI: FnMut(), FR: FnMut(), FS: FnMut(u32, u32), FV: FnMut() -> i32 {
    init();
    if global_on { release(); }
    serialize(0x4d414e44, 0x98);
    if global_on { release(); }
    view()
}

/// 0x004c9f80: grid point from explicit or resolved grid coords times
/// 4096, plus the flag-derived offsets and the index cell (17-wide)
/// offsets; z is 0. Evaluation order matches the body.
pub fn grid_point<FX, FY>(flags: u8, index: u16, gx: Option<i32>, gy: Option<i32>,
    mut resolve_x: FX, mut resolve_y: FY) -> [f32; 3]
where FX: FnMut() -> i32, FY: FnMut() -> i32 {
    let mut x = 4096.0f32;
    let mut y = 4096.0f32;
    x = (gx.unwrap_or_else(|| resolve_x())) as f32 * x;
    y = (gy.unwrap_or_else(|| resolve_y())) as f32 * y;
    let col = (index % 17) as i32;
    let row = (index / 17) as i32;
    x = (((flags & 1) as i32) << 11) as f32 + x;
    x += (col << 7) as f32;
    y += (((flags & 2) as i32) << 10) as f32;
    y += (row << 7) as f32;
    [x, y, 0.0]
}
