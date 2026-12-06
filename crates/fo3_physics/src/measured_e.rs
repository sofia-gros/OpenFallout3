// Module E: extended-mesh subpart build, world-space ragdoll and angular dashpot
// (split from module C for the 400-line module rule).
use crate::measured_a::Vec4;
use crate::measured_c::{cross3, normalize3};

// --- 0x009d5910: extended-mesh subpart storage build.
// Arrays use the shared append/grow rules (element sizes: pointer 4, byte 1,
// material 4, word 2). Index handling: type 1 = byte indices, else word;
// stride 0 copies a single element, otherwise a strided gather of
// childCount elements; a nonzero stride is afterwards normalised to the
// element size (1 or 2). Materials are handled only when indices exist:
// stride 0 -> single copy and count forced to 1; otherwise a strided
// gather of materialCount u32s and stride normalised to 4.
pub struct Arr<T> { pub data: Vec<T>, pub cap_flags: u32 }
impl<T: Clone> Arr<T> {
    pub fn new() -> Self { Arr { data: Vec::new(), cap_flags: 0x80000000 } }
    pub fn capacity(&self) -> usize { (self.cap_flags & 0x3fffffff) as usize }
    pub fn append(&mut self, v: T, elem: i32, grow: &mut dyn FnMut(i32)) {
        if self.data.len() == self.capacity() { grow(elem); self.cap_flags =
            (self.cap_flags & 0xc0000000) | (self.capacity() + 1) as u32; }
        self.data.push(v);
    }
    pub fn grow_by(&mut self, extra: usize, elem: i32, grow_to: &mut dyn FnMut(i32, i32)) -> usize {
        let prev = self.data.len();
        let required = prev + extra;
        let mut cap = self.capacity();
        if cap < required {
            cap += cap;
            let target = if required < cap { cap } else { required };
            grow_to(target as i32, elem);
            self.cap_flags = (self.cap_flags & 0xc0000000) | target as u32;
        }
        self.data.resize_with(required, || unsafe { std::mem::zeroed() });
        prev
    }
}
pub struct ChildShape { pub size_flags: u16, pub refs: u16 }
pub struct SubpartIn { pub index_type: i8, pub index_stride: u16,
    pub index_bytes: Option<Vec<u8>>, pub material_stride: u16,
    pub material_count: u16, pub material_bytes: Option<Vec<u8>>,
    pub children: Vec<usize> }
pub struct SubpartOut { pub index_type: i8, pub index_stride: u16,
    pub indices: Vec<u32>, pub has_indices: bool,
    pub material_stride: u16, pub material_count: u16,
    pub materials: Vec<u32>, pub children_from_storage: usize }
pub struct Storage { pub shapes: Arr<usize>, pub byte_indices: Arr<u8>,
    pub materials: Arr<u32>, pub word_indices: Arr<u16>,
    pub size_word: u16, pub refs: u16, pub table: usize }
fn read_u16(b: &[u8], off: usize) -> u16 { u16::from_le_bytes([b[off], b[off + 1]]) }
fn read_u32(b: &[u8], off: usize) -> u32 { u32::from_le_bytes([b[off], b[off + 1], b[off + 2], b[off + 3]]) }
pub fn subpart_build(input: &SubpartIn, shapes: &mut [ChildShape], table: usize,
                     grow: &mut dyn FnMut(i32), grow_to: &mut dyn FnMut(i32, i32),
                     finish: &mut dyn FnMut()) -> (Storage, SubpartOut) {
    let mut st = Storage { shapes: Arr::new(), byte_indices: Arr::new(),
        materials: Arr::new(), word_indices: Arr::new(),
        size_word: 0x38, refs: 1, table };
    let mut out = SubpartOut { index_type: 0, index_stride: 0, indices: Vec::new(),
        has_indices: false, material_stride: 0, material_count: 0,
        materials: Vec::new(), children_from_storage: 0 };
    for &ci in &input.children {
        st.shapes.append(ci, 4, grow);
        if shapes[ci].size_flags != 0 { shapes[ci].refs += 1; }
    }
    out.children_from_storage = st.shapes.data.len();
    out.index_type = input.index_type;
    if let Some(bytes) = &input.index_bytes {
        out.has_indices = true;
        let child_count = input.children.len();
        if input.index_type == 1 {
            if input.index_stride == 0 {
                st.byte_indices.append(bytes[0], 1, grow);
                out.indices = vec![*st.byte_indices.data.last().unwrap() as u32];
            } else {
                let start = st.byte_indices.grow_by(child_count, 1, grow_to);
                for i in 0..child_count {
                    st.byte_indices.data[start + i] = bytes[i * input.index_stride as usize];
                }
                out.indices = st.byte_indices.data[start..start + child_count].iter().map(|&b| b as u32).collect();
            }
        } else if input.index_stride == 0 {
            st.word_indices.append(read_u16(bytes, 0), 2, grow);
            out.indices = vec![*st.word_indices.data.last().unwrap() as u32];
        } else {
            let start = st.word_indices.grow_by(child_count, 2, grow_to);
            for i in 0..child_count {
                st.word_indices.data[start + i] = read_u16(bytes, i * input.index_stride as usize);
            }
            out.indices = st.word_indices.data[start..start + child_count].iter().map(|&w| w as u32).collect();
        }
        out.index_stride = input.index_stride;
        if out.index_stride != 0 {
            match out.index_type { 1 => out.index_stride = 1, 2 => out.index_stride = 2, _ => {} }
        }
    }
    if out.has_indices {
        let mbytes = input.material_bytes.as_ref().unwrap();
        if input.material_stride == 0 {
            st.materials.append(read_u32(mbytes, 0), 4, grow);
            out.material_stride = 0;
            out.material_count = 1;
        } else {
            let start = st.materials.grow_by(input.material_count as usize, 4, grow_to);
            for i in 0..input.material_count as usize {
                st.materials.data[start + i] = read_u32(mbytes, i * input.material_stride as usize);
            }
            out.material_stride = 4;
            out.material_count = input.material_count;
        }
        out.materials = st.materials.data.clone();
    }
    finish();
    (st, out)
}

// --- 0x009dca10: ragdoll limits in world space. World basis first
// (normalised twist, normalised plane, cross), then each body's frame is
// the inverse rotation applied to the basis (descending order irrelevant to
// values; w set to 0 by the inverse-dir form).
pub fn ragdoll_world(rot_a: &[Vec4; 3], rot_b: &[Vec4; 3], twist_w: &Vec4, plane_w: &Vec4)
    -> ([Vec4; 3], [Vec4; 3]) {
    let c0 = normalize3(twist_w);
    let c1 = normalize3(plane_w);
    let basis = [c0, c1, cross3(&c0, &c1)];
    let inv = |cols: &[Vec4; 3], v: &Vec4| Vec4 {
        x: cols[0].x * v.x + cols[0].y * v.y + cols[0].z * v.z,
        y: cols[1].x * v.x + cols[1].y * v.y + cols[1].z * v.z,
        z: cols[2].x * v.x + cols[2].y * v.y + cols[2].z * v.z, w: 0.0 };
    let apply = |cols: &[Vec4; 3]| [inv(cols, &basis[0]), inv(cols, &basis[1]), inv(cols, &basis[2])];
    (apply(rot_a), apply(rot_b))
}

// --- 0x009da980: angular dashpot action. weight = (stepTime * global) as
// f32 (global is a double seam). product = qmul(b, rotation) then
// qmul(a, conjugate-like temporary (-x,-y,-z,w)); correction is the product
// scaled by its angle when |angle| > 0.001, then by weight*strength;
// temporary (velocity difference) is scaled by weight*damping; the impulse
// is applied to b first, then negated and applied to a (wake before each).
pub fn angular_dashpot(step_time: f32, global: f64, rotation: &Vec4,
                       orient_a: &Vec4, orient_b: &Vec4,
                       angvel_a: &Vec4, angvel_b: &Vec4,
                       strength: f32, damping: f32,
                       qmul: &mut dyn FnMut(&Vec4, &Vec4) -> Vec4,
                       angle_of: &mut dyn FnMut(&Vec4) -> f32,
                       wake: &mut dyn FnMut(u8), apply: &mut dyn FnMut(u8, &Vec4)) {
    let weight = (step_time as f64 * global) as f32;
    let mut product = qmul(orient_b, rotation);
    let temporary = Vec4 { x: -product.x, y: -product.y, z: -product.z, w: product.w };
    product = qmul(orient_a, &temporary);
    let mut temp = Vec4 { x: angvel_a.x - angvel_b.x, y: angvel_a.y - angvel_b.y,
        z: angvel_a.z - angvel_b.z, w: angvel_a.w - angvel_b.w };
    let angle = angle_of(&product);
    let mut correction = Vec4::default();
    if (angle as f64).abs() as f32 > 0.001 {
        correction = Vec4 { x: product.x * angle, y: product.y * angle,
            z: product.z * angle, w: product.w * angle };
    }
    let spring_weight = weight * strength;
    correction = Vec4 { x: correction.x * spring_weight, y: correction.y * spring_weight,
        z: correction.z * spring_weight, w: correction.w * spring_weight };
    let damping_weight = weight * damping;
    temp = Vec4 { x: temp.x * damping_weight, y: temp.y * damping_weight,
        z: temp.z * damping_weight, w: temp.w * damping_weight };
    let mut impulse = Vec4 { x: correction.x + temp.x, y: correction.y + temp.y,
        z: correction.z + temp.z, w: correction.w + temp.w };
    wake(1);
    apply(1, &impulse);
    impulse = Vec4 { x: -impulse.x, y: -impulse.y, z: -impulse.z, w: -impulse.w };
    wake(0);
    apply(0, &impulse);
}
