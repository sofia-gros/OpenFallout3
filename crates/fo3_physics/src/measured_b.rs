// Module B: next Havok-side bodies of f3blk_009c0000_o2.cpp (trace-faithful, named seams).
use crate::measured_a::Vec4;

// --- 0x009dda40: ensure object exists; return the class size 0x58.
pub fn ensure_sized(obj: &mut Option<u32>, create: &mut dyn FnMut() -> u32) -> usize {
    if obj.is_none() { *obj = Some(create()); }
    0x58
}

// --- 0x009de870: subdivide a face into three emitted triangles.
// Triangle ctor (x,y,z) stores a=x, b=y, c=z in canon field order a,c,b:
// first=(a,c,e) means fields (a, c, e) assigned as a<-a, b<-c, c<-e via the
// ctor's internal permutation (a=x; c=z; b=y).
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Triangle { pub a: Vec4, pub b: Vec4, pub c: Vec4 }
fn tri(x: Vec4, y: Vec4, z: Vec4) -> Triangle { Triangle { a: x, b: y, c: z } }
pub struct FaceShape { pub a: Vec4, pub b: Vec4, pub c: Vec4, pub d: Vec4,
    pub e: Vec4, pub f: Vec4, pub triangle_count: i32 }
pub fn subdivide(shape: &mut FaceShape, emit: &mut dyn FnMut(&Triangle)) {
    let first = tri(shape.a, shape.c, shape.e);
    emit(&first);
    let mut second = tri(shape.b, first.a, shape.f);
    emit(&second);
    second.c = shape.d;
    second.b = second.a;
    second.a = first.b;
    emit(&second);
    shape.triangle_count += 3;
}

// --- 0x009d6340: array-carrying object construction; array starts
// (no data, size 0, capacity flags 0x80000000); base seam receives (a, b).
pub fn array_object_new(a: f32, b: i32, base_init: &mut dyn FnMut(f32, i32))
    -> (usize, i32, u32) {
    base_init(a, b);
    (0, 0, 0x80000000)
}

// --- 0x009d41e0: build a negated copy and two records, dispatch with swapped
// leading arguments; second record pointer is null when p5 == 0.
#[derive(Clone, Copy, Default)]
pub struct BigBlock { pub words: [i32; 20], pub q: Vec4, pub tail: [i32; 4] }
#[derive(Clone, Copy, Default)]
pub struct CallRecord { pub ptr: usize, pub f: f32, pub q: Vec4, pub e: i32 }
pub fn dispatch_negated(a1: i32, a2: i32, src: &BigBlock, p4: i32, p5: i32,
                        global_ptr: usize, global_float: f32,
                        call: &mut dyn FnMut(i32, i32, &BigBlock, &CallRecord, Option<&CallRecord>)) {
    let mut buf = *src;
    buf.q = Vec4 { x: -src.q.x, y: -src.q.y, z: -src.q.z, w: -src.q.w };
    let b = CallRecord { ptr: global_ptr, f: global_float, q: src.q, e: p4 };
    if p5 != 0 {
        let a = CallRecord { ptr: global_ptr, f: global_float, q: src.q, e: p5 };
        call(a2, a1, &buf, &b, Some(&a));
    } else {
        call(a2, a1, &buf, &b, None);
    }
}

// --- 0x009d5cb0: copy construction. Two array headers at the tail are reset
// to (0, 0, 0x80000000) each; element seams append copies; the short array is
// reallocated only when the destination capacity (cap_flags & 0x3fffffff)
// is below the source count; free is skipped when the 0x80000000 flag is set.
pub struct CopySrc { pub base_float: f32, pub base_int: i32,
    pub f20: [f32; 4], pub unk08: i32, pub unk14: u8,
    pub elems50: Vec<i32>, pub elems58: Vec<i32>,
    pub shorts: Vec<i16>, pub shorts_count: i32, pub flag6c: u8 }
pub struct CopyDst { pub hdr1: (usize, i32, u32), pub hdr2: (usize, i32, u32),
    pub f20: [f32; 4], pub unk08: i32, pub unk14: u8,
    pub shorts: Vec<i16>, pub shorts_count: i32, pub cap_flags: u32, pub flag6c: u8 }
pub fn copy_construct(src: &CopySrc, dst_cap_flags: u32, dst_old: Vec<i16>,
                      base_init: &mut dyn FnMut(f32, i32),
                      push50: &mut dyn FnMut(i32), push58: &mut dyn FnMut(i32),
                      free_old: &mut dyn FnMut(i32), alloc: &mut dyn FnMut(i32) -> Vec<i16>,
                      finish: &mut dyn FnMut()) -> CopyDst {
    base_init(src.base_float, src.base_int);
    let mut dst = CopyDst { hdr1: (0, 0, 0x80000000), hdr2: (0, 0, 0x80000000),
        f20: src.f20, unk08: src.unk08, unk14: src.unk14,
        shorts: dst_old, shorts_count: 0, cap_flags: dst_cap_flags, flag6c: 0 };
    for &e in &src.elems50 { push50(e); }
    for &e in &src.elems58 { push58(e); }
    let cap = dst_cap_flags & 0x3fffffff;
    if (cap as i32) < src.shorts_count {
        if dst_cap_flags & 0x80000000 == 0 { free_old(cap as i32 * 2); }
        dst.shorts = alloc(src.shorts_count * 2);
        dst.cap_flags = (dst_cap_flags & 0x40000000) | (src.shorts_count as u32);
    }
    dst.shorts_count = src.shorts_count;
    for i in 0..src.shorts.len() { dst.shorts[i] = src.shorts[i]; }
    dst.flag6c = src.flag6c;
    finish();
    dst
}

// --- 0x009c4e40: capsule vs capsule. Points are transformed in reverse
// order (i = n-1 down to 0); transformed w is set to 0.
pub fn transform_point(cols: &[Vec4; 4], p: &Vec4) -> Vec4 {
    Vec4 { x: cols[0].x * p.x + cols[1].x * p.y + cols[2].x * p.z + cols[3].x,
           y: cols[0].y * p.x + cols[1].y * p.y + cols[2].y * p.z + cols[3].y,
           z: cols[0].z * p.x + cols[1].z * p.y + cols[2].z * p.z + cols[3].z, w: 0.0 }
}
pub fn capsule_capsule(cols_a: &[Vec4; 4], verts_a: &[Vec4; 2], radius_a: f32,
                       cols_b: &[Vec4; 4], verts_b: &[Vec4; 2], radius_b: f32,
                       tolerance: f32,
                       collide: &mut dyn FnMut(&[Vec4; 2], f32, &[Vec4; 2], f32, f32) -> i32) -> i32 {
    let mut out_a = [Vec4::default(); 2];
    let mut out_b = [Vec4::default(); 2];
    for i in (0..2).rev() { out_a[i] = transform_point(cols_a, &verts_a[i]); }
    for i in (0..2).rev() { out_b[i] = transform_point(cols_b, &verts_b[i]); }
    collide(&out_a, radius_a, &out_b, radius_b, tolerance)
}

// --- 0x009d1540: shape-collection agent fan-out. Agents are visited in
// forward order while the loop counter counts down from numAgents-1.
pub fn collection_process(agents: &[(u32, u32)], motion: u32,
                          get_container: &mut dyn FnMut() -> u32,
                          get_child: &mut dyn FnMut(u32) -> u32,
                          process: &mut dyn FnMut(u32, u32, u32, u32),
                          mark: &mut dyn FnMut(u8)) {
    mark(0);
    let _container = get_container();
    for &(key, agent) in agents.iter() {
        let shape = get_child(key);
        process(agent, shape, key, motion);
    }
    mark(1);
}

// --- 0x009da340: direction owner construction; normalise over all four
// components (w included); zero sum yields scale 0.
pub struct DirOwner { pub vtable: usize, pub dir: Vec4, pub a: f32, pub b: f32, pub active: u8 }
pub fn dir_owner_new(vtable: usize, direction: &Vec4, first: f32, second: f32,
                     base_init: &mut dyn FnMut()) -> DirOwner {
    base_init();
    let mut o = DirOwner { vtable, dir: *direction, a: first, b: second, active: 1 };
    let sum = o.dir.x * o.dir.x + o.dir.y * o.dir.y + o.dir.z * o.dir.z + o.dir.w * o.dir.w;
    let scale = if sum != 0.0 { 1.0 / sum.sqrt() } else { 0.0 };
    o.dir.x *= scale; o.dir.y *= scale; o.dir.z *= scale; o.dir.w *= scale;
    o
}

// --- 0x009d20a0: multi-sphere fan-out. Entries are visited forward while
// the key written into the operand counts down from count-1.
#[derive(Clone, Copy, Default)]
pub struct MotionState { pub cols: [Vec4; 3], pub pos: Vec4, pub center0: Vec4, pub center1: Vec4 }
pub fn multi_sphere_process(motion: &MotionState, spheres: &[Vec4], entries: &[(i32, u32)],
                            process: &mut dyn FnMut(&MotionState, f32, i32, u32)) {
    let mut ms = *motion;
    let n = entries.len() as i32;
    for (k, &(index, child)) in entries.iter().enumerate() {
        let v = spheres[index as usize];
        let rotated = Vec4 {
            x: ms.cols[1].x * v.y + ms.cols[0].x * v.x + ms.cols[2].x * v.z,
            y: ms.cols[1].y * v.y + ms.cols[0].y * v.x + ms.cols[2].y * v.z,
            z: ms.cols[1].z * v.y + ms.cols[0].z * v.x + ms.cols[2].z * v.z, w: 0.0 };
        let add = |a: Vec4, b: Vec4| Vec4 { x: a.x + b.x, y: a.y + b.y, z: a.z + b.z, w: a.w + b.w };
        ms.pos = add(motion.pos, rotated);
        ms.center0 = add(motion.center0, rotated);
        ms.center1 = add(motion.center1, rotated);
        process(&ms, v.w, n - 1 - k as i32, child);
    }
}

// --- 0x009dc860: copy the 12 floats at offset 0x50..0x80 out.
pub struct FloatBlock50 { pub fields: [f32; 12] }
impl FloatBlock50 { pub fn copy_out(&self, out: &mut [f32; 12]) { *out = self.fields; } }

// --- 0x009c2b90: transform 2 points of A and 3 of B (both descending), then
// hand world points and radii to the collision seam.
pub fn points_collide(cols_a: &[Vec4; 4], pts_a: &[Vec4; 3], radius_a: f32,
                      cols_b: &[Vec4; 4], pts_b: &[Vec4; 3], radius_b: f32,
                      p3: i32, p2f: f32, p4: i32, p5: i32,
                      collide: &mut dyn FnMut(&[Vec4; 2], f32, &[Vec4; 3], f32, i32, f32, i32, i32)) {
    let mut out_a = [Vec4::default(); 2];
    for i in (0..2).rev() { out_a[i] = transform_point(cols_a, &pts_a[i]); }
    let mut out_b = [Vec4::default(); 3];
    for i in (0..3).rev() { out_b[i] = transform_point(cols_b, &pts_b[i]); }
    collide(&out_a, radius_a, &out_b, radius_b, p3, p2f, p4, p5);
}

// --- 0x009dde10: build one quad record from the matrix rows and emit it.
// i = stream value + 2; A = rows[0] - rows[1] with w computed in double;
// the value cursor yields one Vec4 whose x becomes the record's scalar.
#[derive(Clone, Copy, Default)]
pub struct QuadRec { pub a: Vec4, pub b: Vec4, pub f_c: f32, pub p_d_index: i32 }
pub fn build_quad(stream: &[i32], pos: &mut usize, values: &[Vec4], vpos: &mut usize,
                  rows: &[Vec4], index: &mut i32, emit: &mut dyn FnMut(&QuadRec)) {
    *pos += 1;
    let i = (stream[*pos] + 2) as usize;
    let mut q = QuadRec::default();
    q.b = rows[i];
    q.a = Vec4 { x: rows[0].x - rows[1].x, y: rows[0].y - rows[1].y,
        z: rows[0].z - rows[1].z, w: (rows[0].w as f64 - rows[1].w as f64) as f32 };
    let v = values[*vpos];
    *vpos += 1;
    q.f_c = v.x;
    q.p_d_index = *index;
    emit(&q);
    *index += 1;
}

// --- 0x009da900: gated node creation. kind must be 2 and second flag 0.
#[derive(Clone, Copy, Default)]
pub struct NodeRec { pub unk04: u16, pub floats: [f32; 6] }
pub fn gated_create(kind: i32, second_flag: i32, record: (i32, i32), self_floats: [f32; 6],
                    self_unk10: i32, alloc: &mut dyn FnMut(i32, i32) -> NodeRec,
                    init: &mut dyn FnMut(&mut NodeRec, i32, i32, i32)) -> Option<NodeRec> {
    if kind != 2 { return None; }
    if second_flag != 0 { return None; }
    let mut node = alloc(0x40, 0x29);
    node.unk04 = 0x40;
    init(&mut node, record.0, record.1, self_unk10);
    node.floats = self_floats;
    Some(node)
}

// --- 0x009d9960: clone with two array assignments then a post-copy seam.
// Array assignment: grow (free old unless 0x80000000 flag, alloc new, keep
// 0x40000000 flag bit) only when capacity < source size; then copy elements.
#[derive(Clone, PartialEq, Debug)]
pub struct HkArr { pub data: Vec<u32>, pub cap_flags: u32 }
impl HkArr {
    pub fn capacity(&self) -> u32 { self.cap_flags & 0x3fffffff }
    pub fn assign(&mut self, src: &HkArr, free: &mut dyn FnMut(usize),
                  alloc: &mut dyn FnMut(usize) -> Vec<u32>) {
        if self.capacity() < src.data.len() as u32 {
            if self.cap_flags & 0x80000000 == 0 { free(self.capacity() as usize * 4); }
            self.data = alloc(src.data.len() * 4);
            self.cap_flags = (self.cap_flags & 0x40000000) | src.data.len() as u32;
        }
        self.data.clear();
        self.data.extend_from_slice(&src.data);
    }
}
pub struct CloneObj { pub unk10: i32, pub unk2c: i32, pub info: [u32; 48],
    pub arr80: HkArr, pub arr8c: HkArr }
pub fn clone_object(src: &CloneObj, alloc_obj: &mut dyn FnMut(usize) -> u32,
                    construct: &mut dyn FnMut(i32, &[u32; 48], i32) -> CloneObj,
                    free: &mut dyn FnMut(usize), alloc: &mut dyn FnMut(usize) -> Vec<u32>,
                    post: &mut dyn FnMut()) -> CloneObj {
    let _storage = alloc_obj(0x160); // sizeof: fields to 0xa0 + info 0xc0 bytes
    let mut copy = construct(src.unk10, &src.info, src.unk2c);
    copy.arr80.assign(&src.arr80, free, alloc);
    copy.arr8c.assign(&src.arr8c, free, alloc);
    post();
    copy
}

// --- 0x009d9880: three-argument construction; base seam takes (a, b),
// the third argument lands in the unk2c field; details array starts empty
// with the 0x80000000 capacity flag.
pub fn triple_new(a: i32, b: i32, c: i32, base_init: &mut dyn FnMut(i32, i32))
    -> (i32, (usize, i32, u32)) {
    base_init(a, b);
    (c, (0, 0, 0x80000000))
}

// --- 0x009d96f0: add a body pair. Gate: shape present and checker returns 0.
// The input copy's predictive flag is forced to 0 before dispatch, so the
// normal (non-predictive) table is used: idx = table[ta * 32 + tb]
// (element size 1 byte; type stride 32).
pub struct PairArr { pub pairs: Vec<(i32, u32)>, pub cap_flags: u32 }
pub fn add_pair(arr: &mut PairArr, self_type: usize, a_type: usize, a_id: u32,
                a_present: bool, table: &[u8],
                check: &mut dyn FnMut() -> i32, grow: &mut dyn FnMut(),
                create: &mut dyn FnMut(usize) -> i32) -> bool {
    if !a_present { return false; }
    if check() != 0 { return false; }
    if arr.pairs.len() as u32 == (arr.cap_flags & 0x3fffffff) { grow(); }
    let idx = table[self_type * 32 + a_type] as usize;
    let agent = create(idx);
    arr.pairs.push((agent, a_id));
    true
}
