// Group g1j: procedural branch generation.
// Evidence: 0x00bacd10.
use crate::g1g::{Mat3, V3};

#[derive(Clone, Copy, Debug, Default)]
pub struct CurveSet {
    pub orientation: usize,
    pub bend: usize,
    pub material: usize,
    pub variation: usize,
    pub length: usize,
    pub thickness: usize,
    pub radius: usize,
    pub base: usize,
    pub noise: usize,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct BranchConfig {
    pub sides: i32,
    pub segments: i32,
    pub lower: f32,
    pub upper: f32,
    pub children: f32,
    pub width: f32,
    pub height: f32,
    pub fixed_width: bool,
    pub fixed_height: bool,
    pub animate: bool,
    pub twist: f32,
    pub exponent: f32,
    pub curves: CurveSet,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct BranchEntry {
    pub direction: V3,
    pub position: V3,
    pub radius: f32,
    pub matrix: Mat3,
    pub distance: f32,
    pub weight: f32,
}

impl Default for Mat3 {
    fn default() -> Self { Mat3::identity() }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ChildRef {
    pub idx: i32,
    pub t: f32,
    pub object: Option<usize>,
}

pub trait BranchHost {
    fn animation_active(&self) -> bool; // seam: manager animation query + level threshold (combined in canon as two calls; recorded as one seam)
    fn animation_level(&self) -> i32; // seam: manager animation level
    fn global_id(&self) -> i32; // seam: global id at 0x01068b34
    fn next_seed_id(&mut self) -> u32; // seam: global seed counter post-increment
    fn config(&self, level: usize) -> BranchConfig; // seam: config list access
    fn config_count(&self) -> usize; // seam: config list size
    fn curve(&self, curve: usize, t: f32) -> f32; // seam: curve evaluation (first family)
    fn curve2(&self, curve: usize, t: f32) -> f32; // seam: curve evaluation (second family)
    fn rng_range(&mut self, lo: f32, hi: f32) -> f32; // seam: random range
    fn rng_seed(&mut self, seed: u32); // seam: generator seeding
    fn rng_angle_min(&self) -> f32; // seam constant at 0x00e00d60
    fn rng_angle_max(&self) -> f32; // seam constant at 0x00de7c24
    fn degrees_factor(&self) -> f64; // seam constant at 0x00e31f80
    fn width_factor(&self) -> f32; // seam constant at 0x01068b40
    fn axis_angle(&self, m: &mut Mat3, angle: f32, axis: V3); // seam: axis-angle post-multiply (0x00ba9890)
    fn pitch_roll(&self, m: &mut Mat3, pitch: f32, roll: f32); // seam: pitch/roll rotation (0x00ba97a0)
    fn gravity_rotate(&self, m: &mut Mat3, angle: f32, axis: V3); // seam: gravity rotation (0x00ba99a0)
    fn mat_mul(&self, a: &Mat3, b: &Mat3) -> Mat3; // seam: matrix product (0x00ba9610)
    fn transform_vector(&self, m: &Mat3, v: V3) -> V3; // seam: matrix vector transform
    fn rotate_by(&self, m: &Mat3, v: V3) -> V3; // seam: transposed transform of the global forward vector
    fn forward_vector(&self) -> V3; // seam: global forward vector at 0x01068b44
    fn up_vector(&self) -> V3; // seam: global up vector at 0x01068b50
    fn angle_between(&self, a: V3, b: V3) -> f32; // seam: vector angle helper (0x00baa4e0 family)
    fn mesh_vertices(&self) -> u16; // seam: mesh vertex count
    fn mesh_set_vertices(&mut self, n: u16); // seam: mesh vertex count set
    fn mesh_set_diameter(&mut self, f: f32); // seam: mesh diameter set
    fn mesh_set_start(&mut self, f: f32); // seam: mesh start set
    fn mesh_submit(&mut self, kind: i32, indices: &[u16], count: u16); // seam: mesh index submit (0x00bb0850)
    fn mesh_groups_inc(&mut self); // seam: mesh group counter increment
    fn emit_entry(&mut self, entry: &BranchEntry, fraction: f32, factor: f32, sides: u16, shape: V3, weight: f32, id: u32, step: f32, level: i32); // seam: entry emission (0x00baa6d0)
    fn anim_reset(&mut self); // seam: animation reset (manager)
    fn anim_emit(&mut self, pos: V3, matrix: Mat3, weight: f32, id: u32); // seam: animation emission (manager)
    fn anim_finish(&mut self, bend: f32); // seam: animation finish (manager, 0x00bb4860)
    fn compute_normals(&mut self, sides: u16); // seam: branch normals (0x00ba9fe0)
    fn prepare_node(&mut self); // seam: node preparation at level 0
    fn prepare_entries(&mut self, cfg: &BranchConfig); // seam: entry preparation (0x00bac610 of the node)
    fn find_child(&mut self, offset: f32) -> ChildRef; // seam: child placement search (0x00ba9f60)
    fn spawn_leaf(&mut self, scale: f32, level: i32, origin: V3, age: f32, matrix: Mat3, entry: usize, weight: f32, id: u32); // seam: leaf spawn (0x00bac830 form)
    fn clear_markers(&mut self); // seam: marker list clear
    fn finish_node(&mut self); // seam: node finish (0x00ba9ed0)
    fn blend_flag(&self) -> bool; // seam flag at 0x011782c0
    fn modern_flag(&self) -> bool; // seam flag at 0x01068b30
}

pub struct BranchNode {
    pub parent: Option<usize>,
    pub time: f32,
    pub children: Vec<ChildRef>,
    pub entries: Vec<BranchEntry>,
    pub kind: u16,
    pub first_vertex: u32,
}

impl BranchNode {
    pub fn new(parent: Option<usize>) -> Self {
        BranchNode {
            parent,
            time: 0.0,
            children: Vec::new(),
            entries: Vec::new(),
            kind: 0,
            first_vertex: (-1i32) as u32,
        }
    }
}

pub fn base_weight(id_level: i32, global_id: i32, a: f32, b: f32) -> f32 {
    let mut result = 1.0f32;
    if id_level == global_id {
        result = result - a * b;
    }
    result
}

pub fn blend_weight(value: f32, factor: f32) -> f32 {
    factor * (0.0 - value) + value
}

pub fn interpolate(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

