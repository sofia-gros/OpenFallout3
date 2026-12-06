//! Small math, mesh and agent-entry bodies: transpose swaps,
//! temporary-object pipelines, guarded stores and entry thunks.

/// Matrix stored as three rows of four floats; the transpose swaps
/// the three off-diagonal pairs through the swap helper.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct Matrix3Rows {
    pub rows: [[f32; 4]; 3],
}

impl Matrix3Rows {
    pub fn transpose_in_place(&mut self) {
        fn swap(a: &mut f32, b: &mut f32) {
            let t = *a;
            *a = *b;
            *b = t;
        }
        let m = &mut self.rows;
        // Split the rows so the three swaps can borrow disjointly.
        let (r0, rest) = m.split_at_mut(1);
        let (r1, r2) = rest.split_at_mut(1);
        swap(&mut r1[0][0], &mut r0[0][1]);
        swap(&mut r2[0][0], &mut r0[0][2]);
        swap(&mut r2[0][1], &mut r1[0][2]);
    }
}

/// A twelve-word blob produced by the pair query and then consumed
/// by the owner update.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct PairBlob {
    pub words: [u32; 12],
}

/// Fills a fresh blob through the pair query, then passes it to the
/// owner update.
pub fn cd_pair_update(
    owner: usize,
    value: u32,
    pair_query: &mut dyn FnMut(usize, u32, &mut PairBlob),
    owner_update: &mut dyn FnMut(u32, &PairBlob),
) {
    let mut blob = PairBlob::default();
    pair_query(owner, value, &mut blob);
    owner_update(value, &blob);
}

/// A four-by-four matrix value (sixteen floats).
pub type Matrix4Values = [f32; 16];

/// Multiply-assign: compute the product into a temporary through
/// the multiply seam, then copy the temporary over this matrix.
pub fn matrix4_mul_assign(
    this: &mut Matrix4Values,
    other: &Matrix4Values,
    multiply: &mut dyn FnMut(&Matrix4Values, &Matrix4Values, &mut Matrix4Values),
) {
    let mut t = Matrix4Values::default();
    multiply(this, other, &mut t);
    *this = t;
}

/// A sixteen-word aligned snapshot of an object.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct ObjectSnapshot {
    pub words: [u32; 4],
}

/// Builds a snapshot of the object and hands it to the processor.
pub fn snapshot_and_process(
    object: usize,
    snapshot_ctor: &mut dyn FnMut(usize, &mut ObjectSnapshot),
    process: &mut dyn FnMut(&mut ObjectSnapshot),
) {
    let mut snapshot = ObjectSnapshot::default();
    snapshot_ctor(object, &mut snapshot);
    process(&mut snapshot);
}

/// Builds a spawned snapshot from a value and a scale, then hands
/// it to the processor.
pub fn spawn_snapshot_and_process(
    value: i32,
    scale: f32,
    snapshot_ctor: &mut dyn FnMut(i32, f32, &mut ObjectSnapshot),
    process: &mut dyn FnMut(&mut ObjectSnapshot),
) {
    let mut snap = ObjectSnapshot::default();
    snapshot_ctor(value, scale, &mut snap);
    process(&mut snap);
}

/// A four-by-three matrix value (twelve floats).
pub type Matrix43Values = [f32; 12];

/// Converts a transform into a temporary matrix, then combines the
/// temporary with the second matrix into this one.
pub fn transform_to_matrix_combine(
    this: usize,
    transform: usize,
    matrix: usize,
    convert: &mut dyn FnMut(usize, &mut Matrix43Values),
    combine: &mut dyn FnMut(usize, &Matrix43Values, usize),
) {
    let mut temp = Matrix43Values::default();
    convert(transform, &mut temp);
    combine(this, &temp, matrix);
}

/// Builds a temporary matrix from the right operand, then combines
/// the left operand with the temporary into this one.
pub fn matrix44_combine(
    this: usize,
    left: usize,
    right: usize,
    build_temp: &mut dyn FnMut(usize, &mut Matrix4Values),
    combine: &mut dyn FnMut(usize, usize, &Matrix4Values),
) {
    let mut temp = Matrix4Values::default();
    build_temp(right, &mut temp);
    combine(this, left, &temp);
}

/// Writes two floats into an int-addressed target at word offsets
/// 19 and 23.
pub fn swept_transform_store_pair(target: &mut [i32], value1: f32, value2: f32) {
    target[19] = value1.to_bits() as i32;
    target[23] = value2.to_bits() as i32;
}

/// Forwards to the swept-transform helper with the second argument
/// widened by 48.
pub fn swept_transform_forward(
    value: u32,
    arg: u32,
    helper: &mut dyn FnMut(i32, i32, i32) -> i32,
) -> i32 {
    let result = helper((arg + 48) as i32, value as i32, arg as i32) as u32;
    result as i32
}

/// A member descriptor carrying its bit offset.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct MemberDescriptor {
    pub pad_0x00: [u8; 0x08],
    pub bit_offset: i32,
}

/// A bit-offset field initializer: the descriptor starts null and
/// the offset zero; a found descriptor sets the offset to the base
/// plus the descriptor's own bit offset.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct BitOffsetField {
    pub offset: i32,
    pub descriptor: usize,
}

impl BitOffsetField {
    pub fn init(
        &mut self,
        base_offset: i32,
        class: usize,
        name: usize,
        lookup: &mut dyn FnMut(usize, usize) -> Option<MemberDescriptor>,
    ) {
        self.offset = 0;
        if let Some(descriptor) = lookup(class, name) {
            self.descriptor = 1;
            self.offset = base_offset + descriptor.bit_offset;
        } else {
            self.descriptor = 0;
        }
    }
}

/// Builds a temporary key object from zero and passes it to the
/// enum registration call.
pub fn enum_register_temp(register: &mut dyn FnMut(&[u32; 4])) {
    let tmp = [0u32; 4];
    register(&tmp);
}

/// The world teardown step: notifies the broadphase listener, then
/// runs the two cleanup calls in order.
pub fn world_teardown_steps(
    listener: usize,
    notify_listener: &mut dyn FnMut(usize),
    cleanup_a: &mut dyn FnMut(),
    cleanup_b: &mut dyn FnMut(),
) {
    notify_listener(listener);
    cleanup_a();
    cleanup_b();
}

/// An AABB-tree node header whose two counters start at zero.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct AabbTreeHeader {
    pub pad_0x00: [u8; 0x04],
    pub field_0x04: i32,
    pub pad_0x08: [u8; 0x08],
    pub field_0x10: i32,
}

impl AabbTreeHeader {
    pub fn clear_counters(&mut self) {
        self.field_0x04 = 0;
        self.field_0x10 = 0;
    }
}

/// Absolute-difference comparison against a threshold.
pub fn float_within_threshold(value: f32, first_field: f32, threshold: f32) -> bool {
    let d = (value - first_field).abs();
    d < threshold
}

/// Forwards four pointers to the geometry-processing worker with
/// two trailing zero arguments.
pub fn geometry_processing_forward(
    first: usize,
    second: usize,
    third: usize,
    fourth: usize,
    worker: &mut dyn FnMut(usize, usize, usize, usize, i32, i32),
) {
    worker(first, second, third, fourth, 0, 0);
}

/// A four-float vector value.
pub type Vector4Values = [f32; 4];

/// Median interpolation of two vectors using the shared constant.
pub fn median_interpolate_vectors(
    first: &Vector4Values,
    second: &Vector4Values,
    constant: f32,
    interpolate: &mut dyn FnMut(&mut Vector4Values, &Vector4Values, &Vector4Values, f32),
) -> Vector4Values {
    let mut result = Vector4Values::default();
    interpolate(&mut result, first, second, constant);
    result
}

/// A mesh subobject header whose first field is a worker pointer.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct MeshWorkerOwner {
    pub worker: usize,
}

impl MeshWorkerOwner {
    pub fn forward_to_worker(&self, value: i32, forward: &mut dyn FnMut(usize, i32)) {
        forward(self.worker, value);
    }
}

/// A mesh object with two item containers at offsets 8 and 0x20.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct MeshContainers {
    pub pad_0x00: [u8; 0x08],
    pub first_offset: usize,
    pub pad_0x10: [u8; 0x10],
    pub second_offset: usize,
}

impl MeshContainers {
    pub fn free_all_items(&self, free_all: &mut dyn FnMut(usize)) {
        free_all(self.base() + 8);
        free_all(self.base() + 0x20);
    }

    pub fn process_entries(&self, process: &mut dyn FnMut(usize), process_second: &mut dyn FnMut(usize)) {
        process(self.base() + 8);
        process_second(self.base() + 0x20);
    }

    fn base(&self) -> usize {
        self as *const Self as usize
    }
}

/// A mesh object whose first field is reset to the class table
/// address on destruction, with a conditional deallocation.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct MeshTableObject {
    pub table: usize,
}

pub fn mesh_table_address() -> usize {
    static TABLE: u8 = 0;
    &TABLE as *const u8 as usize
}

impl MeshTableObject {
    pub fn destroy(&mut self, flags: u8, deallocate: &mut dyn FnMut(usize)) {
        self.table = mesh_table_address();
        if flags & 1 != 0 {
            deallocate(self as *mut Self as usize);
        }
    }

    pub fn destroy_returning_this(
        &mut self,
        flags: u8,
        run_destructor: &mut dyn FnMut(usize),
        deallocate: &mut dyn FnMut(usize),
    ) -> usize {
        run_destructor(self as *mut Self as usize);
        if flags & 1 != 0 {
            deallocate(self as *mut Self as usize);
        }
        self as *mut Self as usize
    }
}

/// Registered agent entry thunk: forwards all four arguments
/// unchanged to the process implementation.
pub fn bvtree_agent_process_entry(
    a: usize,
    b: usize,
    c: usize,
    d: usize,
    process_impl: &mut dyn FnMut(usize, usize, usize, usize),
) {
    process_impl(a, b, c, d);
}

/// Registered agent entry thunk: forwards all four arguments
/// unchanged to the get-penetrations implementation.
pub fn bvtree_agent_penetrations_entry(
    a: usize,
    b: usize,
    c: usize,
    d: usize,
    impl_: &mut dyn FnMut(usize, usize, usize, usize),
) {
    impl_(a, b, c, d);
}

/// Reads a float from the global clock object (with its fallback
/// rule inside the getter) and passes it as the extra argument to
/// the mapper call.
pub fn skeleton_mapper_call(
    object: usize,
    a: i32,
    b: f32,
    clock_value: &mut dyn FnMut() -> f32,
    call: &mut dyn FnMut(usize, i32, f32, f32),
) {
    let c = clock_value();
    call(object, a, b, c);
}

/// A footstep-analysis info object: construction only installs the
/// class table.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct FootstepAnalysisInfo {
    pub table: usize,
}

pub fn footstep_info_table_address() -> usize {
    static TABLE: u8 = 0;
    &TABLE as *const u8 as usize
}

impl FootstepAnalysisInfo {
    pub fn new_info() -> Self {
        Self { table: footstep_info_table_address() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transpose_swaps_pairs() {
        let mut m = Matrix3Rows { rows: [[1.0, 2.0, 3.0, 0.0], [4.0, 5.0, 6.0, 0.0], [7.0, 8.0, 9.0, 0.0]] };
        m.transpose_in_place();
        assert_eq!(m.rows, [[1.0, 4.0, 7.0, 0.0], [2.0, 5.0, 8.0, 0.0], [3.0, 6.0, 9.0, 0.0]]);
    }

    #[test]
    fn swept_pair_offsets() {
        let mut target = [0i32; 24];
        swept_transform_store_pair(&mut target, 1.5, -2.5);
        assert_eq!(target[19], 1.5f32.to_bits() as i32);
        assert_eq!(target[23], (-2.5f32).to_bits() as i32);
    }

    #[test]
    fn threshold_check() {
        assert!(float_within_threshold(1.05, 1.0, 0.1));
        assert!(!float_within_threshold(1.5, 1.0, 0.1));
    }
}
