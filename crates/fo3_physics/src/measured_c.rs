// Module C: mid-size bodies of f3blk_009c0000_o2.cpp (trace-faithful, named seams).
use crate::measured_a::Vec4;

// Shared Havok vector helpers. normalize3 scales ALL FOUR components by
// 1/sqrt(x^2+y^2+z^2), or by 0 for a zero vector (mul4 semantics).
pub fn normalize3(v: &Vec4) -> Vec4 {
    let l2 = v.x * v.x + v.y * v.y + v.z * v.z;
    let s = if l2 != 0.0 { 1.0 / l2.sqrt() } else { 0.0 };
    Vec4 { x: v.x * s, y: v.y * s, z: v.z * s, w: v.w * s }
}
pub fn cross3(a: &Vec4, b: &Vec4) -> Vec4 {
    Vec4 { x: a.y * b.z - a.z * b.y, y: a.z * b.x - a.x * b.z,
           z: a.x * b.y - a.y * b.x, w: 0.0 }
}
pub fn neg3(v: &Vec4) -> Vec4 { Vec4 { x: -v.x, y: -v.y, z: -v.z, w: v.w } }

// --- 0x009d49a0: grid shape construction from a source shape.
// setSize growth rule: if capacity < n, grow to max(2*capacity, n)
// (element size 4 bytes). Values are filled row-major: slot[width*y + x].
pub struct FloatArr { pub data: Vec<f32>, pub cap_flags: u32 }
impl FloatArr {
    pub fn capacity(&self) -> i32 { (self.cap_flags & 0x3fffffff) as i32 }
    pub fn set_size(&mut self, n: i32, grow: &mut dyn FnMut(i32)) {
        if self.capacity() < n {
            let cap2 = 2 * self.capacity();
            grow(if n < cap2 { cap2 } else { n });
        }
        self.data.resize(n as usize, 0.0);
    }
}
pub struct Grid { pub vtable: usize, pub refs: u16, pub shape_type: i32,
    pub width: i32, pub height: i32, pub f18: f32, pub rows: [Vec4; 4],
    pub values: FloatArr, pub type_code: u8 }
pub fn grid_new(vtable: usize, width: i32, height: i32, f18: f32, rows: [Vec4; 4],
                type_code: u8, get_value: &mut dyn FnMut(i32, i32) -> f32,
                grow: &mut dyn FnMut(i32)) -> Grid {
    let mut g = Grid { vtable, refs: 1, shape_type: 14, width, height, f18, rows,
        values: FloatArr { data: Vec::new(), cap_flags: 0x80000000 }, type_code };
    g.values.set_size(width * height, grow);
    for y in 0..height {
        for x in 0..width {
            let v = get_value(x, y);
            g.values.data[(width * y + x) as usize] = v;
        }
    }
    g
}

// --- 0x009da010: gated object creation (size 0x60, tag 0x29); the type word
// is set to 0x60, init seam receives (ref0, ref1, self unk10), then the nine
// floats and two bytes are copied from self.
#[derive(Clone, Copy, Default)]
pub struct ObjRec { pub type_word: u16, pub floats: [f32; 9], pub b5c: u8, pub b5d: u8 }
pub fn gated_create60(kind: i32, second_flag: i32, record: (i32, i32),
                      self_floats: [f32; 9], self_bytes: (u8, u8), self_unk10: i32,
                      alloc: &mut dyn FnMut(i32, i32) -> ObjRec,
                      init: &mut dyn FnMut(&mut ObjRec, i32, i32, i32)) -> Option<ObjRec> {
    if kind != 2 { return None; }
    if second_flag != 0 { return None; }
    let mut obj = alloc(0x60, 0x29);
    obj.type_word = 0x60;
    init(&mut obj, record.0, record.1, self_unk10);
    obj.floats = self_floats;
    obj.b5c = self_bytes.0; obj.b5d = self_bytes.1;
    Some(obj)
}

// --- 0x009dc3d0: ragdoll limits frames in body space.
// Per body: col0 = normalize(twist), col1 = normalize(plane), col2 = cross.
pub fn ragdoll_frames(plane_a: &Vec4, plane_b: &Vec4, twist_a: &Vec4, twist_b: &Vec4)
    -> ([Vec4; 3], [Vec4; 3]) {
    let frame = |twist: &Vec4, plane: &Vec4| {
        let c0 = normalize3(twist);
        let c1 = normalize3(plane);
        [c0, c1, cross3(&c0, &c1)]
    };
    (frame(twist_a, plane_a), frame(twist_b, plane_b))
}

// --- 0x009dcdc0: limited hinge frames; translations are the pivots.
pub fn hinge_frames(pivot_a: &Vec4, pivot_b: &Vec4, axis_a: &Vec4, axis_b: &Vec4,
                    perp_a: &Vec4, perp_b: &Vec4)
    -> (Vec4, [Vec4; 3], Vec4, [Vec4; 3]) {
    let frame = |axis: &Vec4, perp: &Vec4| {
        let c0 = normalize3(axis);
        let c1 = normalize3(perp);
        [c0, c1, cross3(&c0, &c1)]
    };
    (*pivot_a, frame(axis_a, perp_a), *pivot_b, frame(axis_b, perp_b))
}

// --- Contact point flip shared by 0x009c0630 / 0x009ce030 / 0x009c7ed0:
// position += normal.w * normal (all four), then normal xyz negated (w kept).
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct CdPoint { pub position: Vec4, pub normal: Vec4 }
pub fn flip_point(p: &mut CdPoint) {
    let d = p.normal.w;
    p.position = Vec4 { x: p.position.x + d * p.normal.x, y: p.position.y + d * p.normal.y,
        z: p.position.z + d * p.normal.z, w: p.position.w + d * p.normal.w };
    p.normal = neg3(&p.normal);
}
fn swap_vertices(vertices: &mut [u16; 4], dim_a: u8, dim_b: u8) {
    let i = (dim_a + dim_b - 1) as usize;
    vertices.swap(0, i);
    if dim_a & dim_b == 2 { vertices.swap(1, 2); }
}

// --- 0x009c0630: symmetric GSK agent. Runs the swapped agent, flips the new
// points, and if the distance changed: negate the stored normal (xyz only),
// swap lo/hi nibbles, swap dims, then the vertex swap rule.
pub struct GskOut { pub points: Vec<CdPoint>, pub first_free: usize,
    pub normal3020: Vec4, pub dist3030: f32, pub vertices: [u16; 4],
    pub dim_a: u8, pub dim_b: u8, pub lo: u8, pub hi: u8 }
pub fn symmetric_gsk(out: &mut GskOut, agent: &mut dyn FnMut(&mut GskOut)) {
    let old_dist = out.dist3030;
    let start = out.first_free;
    agent(out);
    for i in start..out.first_free { flip_point(&mut out.points[i]); }
    if old_dist != out.dist3030 {
        out.normal3020 = Vec4 { x: -out.normal3020.x, y: -out.normal3020.y,
            z: -out.normal3020.z, w: out.normal3020.w };
        std::mem::swap(&mut out.lo, &mut out.hi);
        std::mem::swap(&mut out.dim_a, &mut out.dim_b);
        let (a, b) = (out.dim_a, out.dim_b);
        swap_vertices(&mut out.vertices, a, b);
    }
}

// --- 0x009da5d0: gated node creation; source count must equal 2 (not 2-or-0),
// alloc (0x60, 0x29), type word at +4 = 0x60, init seam, then 14 floats copied
// (offsets 0x20..0x44 and 0x50..0x5c; the int fields at 0x48/0x4c are skipped).
pub fn gated_create_count2(count: i32, flag: i32, record: (i32, i32),
                           self_floats: [f32; 14], self_unk10: i32,
                           alloc: &mut dyn FnMut(i32, i32) -> u16,
                           init: &mut dyn FnMut(i32, i32, i32)) -> Option<([f32; 14], u16)> {
    if count != 2 { return None; }
    if flag != 0 { return None; }
    let type_word = alloc(0x60, 0x29);
    init(record.0, record.1, self_unk10);
    Some((self_floats, type_word))
}

// --- 0x009c7ed0: symmetric TOI agent. Like the GSK variant but the change
// test is on the TOI time; on change the TOI contact normal is negated and
// the GSK cache flips (maxDim nibbles swap, dims swap, vertex rule).
#[derive(Clone, Copy, Default)]
pub struct GskCache { pub vertices: [u16; 4], pub dim_a: u8, pub dim_b: u8,
    pub max_a: u8, pub max_b: u8 }
pub struct ToiOut { pub points: Vec<CdPoint>, pub first_free: usize,
    pub contact: CdPoint, pub time: f32, pub cache: GskCache }
pub fn symmetric_toi(out: &mut ToiOut, agent: &mut dyn FnMut(&mut ToiOut)) {
    let start = out.first_free;
    let toi = out.time;
    agent(out);
    for i in start..out.first_free { flip_point(&mut out.points[i]); }
    if toi != out.time {
        out.contact.normal = neg3(&out.contact.normal);
        std::mem::swap(&mut out.cache.max_a, &mut out.cache.max_b);
        std::mem::swap(&mut out.cache.dim_a, &mut out.cache.dim_b);
        let (a, b) = (out.cache.dim_a, out.cache.dim_b);
        swap_vertices(&mut out.cache.vertices, a, b);
    }
}

// --- 0x009dbf00: wheel data validity. Four orthonormality checks at epsilon
// 0.001 (short-circuit &&), then suspensionMin <= suspensionMax. The two
// extra transforms pair each stored rotation with the global zero vector.
pub fn wheel_valid(check: &mut dyn FnMut(u8) -> bool, susp_min: f32, susp_max: f32) -> bool {
    check(0) && check(1) && check(2) && check(3) && (susp_min <= susp_max)
}

// --- 0x009ce030: linear-cast symmetric agent. Point flips as above; on a
// distance change: normal negated (w kept), the two sub-shape nibbles swap,
// byte3048/byte3049 swap with idx = old48 + old49 - 1 computed from the OLD
// values, keys[0] swaps with keys[idx], and if the NEW bytes AND to 2 the
// keys[1]/keys[2] swap follows.
pub struct CastOut { pub points: Vec<CdPoint>, pub current: usize,
    pub normal3020: Vec4, pub dist3030: f32, pub keys: [u16; 4],
    pub byte48: u8, pub byte49: u8, pub point_a: u8, pub point_b: u8 }
pub fn symmetric_cast(out: &mut CastOut, agent: &mut dyn FnMut(&mut CastOut)) {
    let saved = out.dist3030;
    let start = out.current;
    agent(out);
    for i in start..out.current { flip_point(&mut out.points[i]); }
    if saved != out.dist3030 {
        out.normal3020 = neg3(&out.normal3020);
        std::mem::swap(&mut out.point_a, &mut out.point_b);
        let c48 = out.byte48;
        let old49 = out.byte49;
        out.byte49 = c48;
        let idx = (c48 as usize + old49 as usize - 1) as usize;
        out.byte48 = old49;
        out.keys.swap(0, idx);
        if out.byte48 & out.byte49 == 2 { out.keys.swap(1, 2); }
    }
}

// --- 0x009c0d40: multi-sphere vs triangle pair test. The triangle cache is
// built from the LOCAL triangle vertices; spheres are tested in forward
// order and the first hit adds the pair and breaks.
pub fn sphere_triangle_pairs(cols_tri: &[Vec4; 4], tri_verts: &[Vec4; 3],
                             cols_sph: &[Vec4; 4], local_spheres: &[Vec4], tri_radius: f32,
                             build_cache: &mut dyn FnMut(&[Vec4; 3]) -> u32,
                             closest: &mut dyn FnMut(&Vec4, &[Vec4; 3], u32) -> f32,
                             add_pair: &mut dyn FnMut()) -> bool {
    let mut world_tri = [Vec4::default(); 3];
    for i in (0..3).rev() { world_tri[i] = crate::measured_b::transform_point(cols_tri, &tri_verts[i]); }
    let mut world_sph: Vec<Vec4> = Vec::new();
    for i in (0..local_spheres.len()).rev() {
        let p = crate::measured_b::transform_point(cols_sph, &local_spheres[i]);
        world_sph.push(p);
    }
    world_sph.reverse();
    let cache = build_cache(tri_verts);
    for (i, s) in local_spheres.iter().enumerate() {
        let radius_sum = s.w + tri_radius;
        let d = closest(&world_sph[i], &world_tri, cache);
        if d < radius_sum { add_pair(); return true; }
    }
    false
}

// --- 0x009c0a30: same pair test, but the closest-point cache is the agent's
// own member (no build call).
pub fn sphere_triangle_pairs_cached(cols_tri: &[Vec4; 4], tri_verts: &[Vec4; 3],
                                    cols_sph: &[Vec4; 4], local_spheres: &[Vec4],
                                    tri_radius: f32, cache: u32,
                                    closest: &mut dyn FnMut(&Vec4, &[Vec4; 3], u32) -> f32,
                                    add_pair: &mut dyn FnMut()) -> bool {
    let mut world_tri = [Vec4::default(); 3];
    for i in (0..3).rev() { world_tri[i] = crate::measured_b::transform_point(cols_tri, &tri_verts[i]); }
    let mut world_sph: Vec<Vec4> = Vec::new();
    for s in local_spheres.iter() {
        world_sph.push(crate::measured_b::transform_point(cols_sph, s));
    }
    for (i, s) in local_spheres.iter().enumerate() {
        let radius_sum = s.w + tri_radius;
        let d = closest(&world_sph[i], &world_tri, cache);
        if d < radius_sum { add_pair(); return true; }
    }
    false
}

// --- 0x009d2540: multi-sphere linear cast. The sphere index counts DOWN
// from numAgents-1 while the agent pointer is NEVER advanced (canon quirk:
// every call goes to the first agent entry).
pub fn multi_sphere_cast(cols: &[Vec4; 3], base_pos: Vec4, spheres: &[Vec4],
                         agents: &[u32], cast: &mut dyn FnMut(u32, Vec4, f32, i32)) {
    let n = agents.len() as i32;
    for i in (0..n).rev() {
        let b = spheres[i as usize];
        let rotated = Vec4 {
            x: cols[0].x * b.x + cols[1].x * b.y + cols[2].x * b.z,
            y: cols[0].y * b.x + cols[1].y * b.y + cols[2].y * b.z,
            z: cols[0].z * b.x + cols[1].z * b.y + cols[2].z * b.z, w: 0.0 };
        let pos = Vec4 { x: base_pos.x + rotated.x, y: base_pos.y + rotated.y,
            z: base_pos.z + rotated.z, w: base_pos.w + rotated.w };
        cast(agents[0], pos, b.w, i);
    }
}

// --- 0x009d2b40: multi-sphere agent construction. Reserve rule: if
// capacity < count, grow to max(2*capacity, count) with element size 8.
// Entries are appended in forward order; the dispatcher index comes from
// table[typeA * 32 + typeB] of the mode-selected table (byte elements).
pub struct InlineArr { pub entries: Vec<(i32, u32)>, pub cap_flags: u32 }
impl InlineArr {
    pub fn reserve(&mut self, count: i32, grow: &mut dyn FnMut(i32, i32)) {
        let old = (self.cap_flags & 0x3fffffff) as i32;
        if old < count {
            let target = old * 2;
            grow(if count < target { target } else { count }, 8);
            self.cap_flags = (self.cap_flags & 0xc0000000) | (if count < target { target } else { count }) as u32;
        }
    }
}
#[derive(Clone, Copy)]
pub struct Xform { pub cols: [Vec4; 3], pub pos: Vec4, pub center0: Vec4, pub center1: Vec4 }
pub fn multi_sphere_agent_new(spheres: &[Vec4], original: &Xform, built: Xform,
                              mode: i32, primary: &[u8], secondary: &[u8],
                              child_type: usize, second_type: usize,
                              grow: &mut dyn FnMut(i32, i32),
                              create: &mut dyn FnMut(usize) -> u32) -> InlineArr {
    let mut arr = InlineArr { entries: Vec::new(), cap_flags: 0x80000004 };
    arr.reserve(spheres.len() as i32, grow);
    let mut t = built;
    for (i, s) in spheres.iter().enumerate() {
        let rotated = Vec4 {
            x: t.cols[0].x * s.x + t.cols[1].x * s.y + t.cols[2].x * s.z,
            y: t.cols[0].y * s.x + t.cols[1].y * s.y + t.cols[2].y * s.z,
            z: t.cols[0].z * s.x + t.cols[1].z * s.y + t.cols[2].z * s.z, w: 0.0 };
        let add = |a: Vec4, b: Vec4| Vec4 { x: a.x + b.x, y: a.y + b.y, z: a.z + b.z, w: a.w + b.w };
        t.pos = add(original.pos, rotated);
        t.center0 = add(original.center0, rotated);
        t.center1 = add(original.center1, rotated);
        let table = if mode != 0 { secondary } else { primary };
        let idx = table[child_type * 32 + second_type] as usize;
        let agent = create(idx);
        arr.entries.push((i as i32, agent));
    }
    arr
}

