//! Small physics-layer bodies from the residual pool: field
//! getters, single stores, short-circuit validity checks and
//! one-call forwards. Callees that are separate work rows are
//! reached through seam closures; the call order, the constants
//! handed over and the value returned follow the original bodies
//! element for element.

// ----------------------------------------------------------------
// Wavelet-compressed animation (animation layer, physics crate
// grouping used by this wave).

/// Wavelet animation block-size selector state: the divisor the
/// block index arithmetic uses.
#[derive(Debug, Clone, Copy, Default)]
pub struct WaveletBlockSelector {
    /// Divisor applied to the incoming value.
    pub divisor: u32,
}

impl WaveletBlockSelector {
    /// Returns 4 when the value sits in the last slot of a
    /// divisor block, otherwise 3. The second argument is never
    /// read.
    pub fn block_size_for(&self, value: u32, _unused: i32) -> i32 {
        if value % self.divisor + 1 == self.divisor {
            4
        } else {
            3
        }
    }
}

/// Wavelet-compressed animation counters proven by the quotient
/// body: a divisor word at offset 0x2c and a base-count word at
/// offset 0x64.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct WaveletAnimationCounters {
    _pad_0x00: [u8; 0x2c],
    /// Unsigned divisor word at offset 0x2c.
    pub divisor_word: u32,
    _pad_0x30: [u8; 0x34],
    /// Signed base-count word at offset 0x64.
    pub base_count: i32,
}

impl WaveletAnimationCounters {
    /// Returns `a / divisor_word + base_count`, computed in
    /// unsigned arithmetic exactly as the original does. The
    /// middle fastcall argument is never read.
    pub fn scaled_index(&self, _unused: i32, a: u32) -> u32 {
        a / self.divisor_word + self.base_count as u32
    }
}

// ----------------------------------------------------------------
// Geometry processing.

/// Geometry-processing state proven by the float getter: a word
/// at offset 0 and the float field at offset 4.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct GeometryProcessingState {
    _pad_0x00: [u8; 4],
    /// Float field at offset 4.
    pub field_0x04: f32,
}

impl GeometryProcessingState {
    /// Returns the float field at offset 4. The test-flag
    /// argument is never read.
    pub fn float_field(&self, _test_flag: i32) -> f32 {
        self.field_0x04
    }
}

// ----------------------------------------------------------------
// Sphere-capsule agent.

/// Evaluates its argument and discards it: no observable effect.
pub fn sphere_capsule_agent_touch(_value: i32) {}

// ----------------------------------------------------------------
// Convex-list agent forward.

/// Forwards all five pointer arguments, in order, to the
/// five-pointer worker and returns its result verbatim.
pub fn convex_list_agent_forward(
    a: usize,
    b: usize,
    c: usize,
    d: usize,
    e: usize,
    worker: &mut dyn FnMut(usize, usize, usize, usize, usize) -> usize,
) -> usize {
    worker(a, b, c, d, e)
}

// ----------------------------------------------------------------
// Phantom agent virtual call.

/// Calls the target object's first virtual slot with the first
/// two arguments and returns its result. The third argument is
/// declared but never read.
pub fn phantom_agent_call_virtual(
    a1: i32,
    a2: i32,
    _unused: i32,
    target: &mut dyn FnMut(i32, i32) -> i32,
) -> i32 {
    target(a1, a2)
}

// ----------------------------------------------------------------
// 3-axis sweep broadphase.

/// Broadphase state proven by the size formula: signed words at
/// offsets 0xa4 and 0xd0.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ThreeAxisSweepState {
    _pad_0x00: [u8; 0xa4],
    /// Signed word at offset 0xa4.
    pub word_0xa4: i32,
    _pad_0xa8: [u8; 0x28],
    /// Signed word at offset 0xd0.
    pub word_0xd0: i32,
}

impl ThreeAxisSweepState {
    /// Returns `8 * (3 * (word_0xa4 - word_0xd0)) + 0x24`, with
    /// the original's wrapping machine arithmetic.
    pub fn axis_storage_size(&self) -> i32 {
        8i32.wrapping_mul(
            3i32.wrapping_mul(self.word_0xa4.wrapping_sub(self.word_0xd0)),
        )
        .wrapping_add(0x24)
    }
}

// ----------------------------------------------------------------
// Remove-terminals MOPP modifier.

/// Returns the negation of the bit set's `get(index)`. The
/// second argument is never read.
pub fn mopp_modifier_is_bit_clear(
    bit_get: &dyn Fn(i32) -> bool,
    index: i32,
    _unused: i32,
) -> bool {
    !bit_get(index)
}

// ----------------------------------------------------------------
// Triangle shape.

/// Triangle shape state proven by the welding-size body: the
/// welding padding byte.
#[derive(Debug, Clone, Copy, Default)]
pub struct TriangleShapeWelding {
    /// Welding padding, counted in vertex slots.
    pub welding_padding: u8,
}

impl TriangleShapeWelding {
    /// Returns `(welding_padding + 1) * 3`.
    pub fn welding_vertex_count(&self) -> i32 {
        (self.welding_padding as i32 + 1) * 3
    }
}

// ----------------------------------------------------------------
// Convex-list shape indexed read.

/// Reads the integer table pointer stored at offset 0x30 of the
/// shape and returns the table element at `key`. Memory is
/// reached through the read seam, which returns the 32-bit word
/// at a byte address.
pub fn convex_list_shape_indexed_value(
    shape_address: usize,
    _edx: i32,
    key: i32,
    _pad: i32,
    read_word: &dyn Fn(usize) -> i32,
) -> i32 {
    let table = read_word(shape_address + 0x30) as u32 as usize;
    read_word(table + (key as u32 as usize) * 4)
}

// ----------------------------------------------------------------
// Convex-piece shape copy.

/// Copy state for the convex-piece shape: the 16-byte source
/// vector the copy body reads.
#[derive(Debug, Clone, Copy, Default)]
pub struct ConvexPieceCopySource {
    /// Source 16-byte vector.
    pub source: [u32; 4],
}

impl ConvexPieceCopySource {
    /// Copies the 16-byte source vector into the destination.
    pub fn copy_to(&self, dst: &mut [u32; 4]) {
        *dst = self.source;
    }
}

// ----------------------------------------------------------------
// Multi-sphere shape getter.

/// Multi-sphere shape state proven by the getter: the word at
/// offset 0x10.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct MultiSphereShapeState {
    _pad_0x00: [u8; 0x10],
    /// Word at offset 0x10.
    pub word_0x10: i32,
}

impl MultiSphereShapeState {
    /// Returns the word at offset 0x10.
    pub fn word_at_0x10(&self) -> i32 {
        self.word_0x10
    }
}

// ----------------------------------------------------------------
// Compressed sampled heightfield shape class.

/// One-byte flag wrapper returned by the shape-class getter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ByteFlag(pub u8);

/// Shape-class state proven by the flag getter: the flag byte.
#[derive(Debug, Clone, Copy, Default)]
pub struct CompressedHeightfieldClassState {
    /// The stored flag byte.
    pub flag: u8,
}

impl CompressedHeightfieldClassState {
    /// Returns the stored flag byte wrapped in a `ByteFlag`.
    pub fn byte_flag(&self) -> ByteFlag {
        ByteFlag(self.flag)
    }
}

// ----------------------------------------------------------------
// Phantom callback shape.

/// Stores 0 into the first byte pointed to. The two integer
/// arguments are never read.
pub fn phantom_callback_shape_clear(p: &mut i8, _a: i32, _b: i32) {
    *p = 0;
}

// ----------------------------------------------------------------
// Mesh welding utility.

/// A transform holder for the welding comparison: three column
/// vectors of three floats each.
#[derive(Debug, Clone, Copy, Default)]
pub struct WeldingTransformHolder {
    /// The three columns, in comparison order.
    pub columns: [[f32; 3]; 3],
}

/// Returns true when all three columns of `a` equal the matching
/// columns of `b`, compared column 0 first, then column 1, then
/// column 2, with short-circuiting in that order.
pub fn welding_transforms_equal(a: &WeldingTransformHolder, b: &WeldingTransformHolder) -> bool {
    a.columns[0] == b.columns[0] && a.columns[1] == b.columns[1] && a.columns[2] == b.columns[2]
}

// ----------------------------------------------------------------
// Jacobian chain schemas.

/// Jacobian schema object proven by the address body: its data
/// word.
#[derive(Debug, Clone, Copy, Default)]
pub struct JacobianSchemaObject {
    /// The data word whose address the body returns.
    pub data: i32,
}

/// Returns a reference to the schema object's data word.
pub fn jacobian_schema_data_ref(object: &JacobianSchemaObject) -> &i32 {
    &object.data
}

/// Returns `base + 0x20 + ((index * 9) << 4)`: the address of a
/// Jacobian schema slot.
pub fn jacobian_schema_slot_address(base: usize, index: i32) -> usize {
    let offset = index.wrapping_mul(9) << 4;
    (base as isize + 0x20 + offset as isize) as usize
}

/// Returns `base + 0x20`: the address of the first Jacobian
/// schema slot block.
pub fn jacobian_schema_block_address(base: usize) -> usize {
    base + 0x20
}

// ----------------------------------------------------------------
// Solver scalar helpers.

/// Adds the scalar (lowest) lanes of two 4-float vectors: the
/// result's lowest lane is `left[0] + right[0]` and the upper
/// three lanes are copied from `left`.
pub fn add_scalar_float(result: &mut [f32; 4], left: &[f32; 4], right: &[f32; 4]) {
    *result = [left[0] + right[0], left[1], left[2], left[3]];
}

/// Subtracts the scalar (lowest) lanes of two 4-float vectors:
/// the result's lowest lane is `left[0] - right[0]` and the
/// upper three lanes are copied from `left`.
pub fn subtract_scalar_float(result: &mut [f32; 4], left: &[f32; 4], right: &[f32; 4]) {
    *result = [left[0] - right[0], left[1], left[2], left[3]];
}

// ----------------------------------------------------------------
// End-of-step callback util.

/// End-of-step key proven by the equality body: two words at
/// offsets 0 and 4 and the word at offset 8.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct EndOfStepKey {
    /// Word at offset 0.
    pub word_at_00: i32,
    /// Word at offset 4.
    pub word_at_04: i32,
    /// Word at offset 8.
    pub word_at_08: i32,
}

impl EndOfStepKey {
    /// Returns true when the other key's word at 0, word at 4
    /// and word at 8 all equal this key's, compared in that
    /// order.
    pub fn equals(&self, other: &EndOfStepKey) -> bool {
        other.word_at_00 == self.word_at_00
            && other.word_at_04 == self.word_at_04
            && other.word_at_08 == self.word_at_08
    }
}

// ----------------------------------------------------------------
// Simple constraint contact manager.

/// Contact-manager state proven by the address body: the two
/// stored base pointers at offsets 0x20 and 0x3c.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct SimpleConstraintContactManager {
    _pad_0x00: [u8; 0x20],
    /// Byte-table base address stored at offset 0x20.
    pub table_base: usize,
    _pad_0x28: [u8; 0x18],
    /// Record base address stored at offset 0x3c.
    pub record_base: usize,
}

impl SimpleConstraintContactManager {
    /// Returns `record_base + 0x30 + byte_at(table_base + index)
    /// * 32`, reading the byte through the read seam.
    pub fn record_address(&self, index: u16, read_byte: &dyn Fn(usize) -> u8) -> usize {
        self.record_base + 0x30 + read_byte(self.table_base + index as usize) as usize * 32
    }
}

// ----------------------------------------------------------------
// Constraint-data validity checks and info forwards.

/// Ball-and-socket constraint data: the validity query always
/// returns true.
#[derive(Debug, Clone, Copy, Default)]
pub struct BallAndSocketConstraintData;

impl BallAndSocketConstraintData {
    /// Always returns true.
    pub fn is_valid(&self) -> bool {
        true
    }
}

/// Hinge constraint data validity: both pivot frames must be
/// orthonormal at tolerance 0.001, checked frame A first.
pub fn hinge_constraint_frames_valid(
    frame_a_is_orthonormal: &dyn Fn(f32) -> bool,
    frame_b_is_orthonormal: &dyn Fn(f32) -> bool,
) -> bool {
    frame_a_is_orthonormal(0.001) && frame_b_is_orthonormal(0.001)
}

/// Limited-hinge info forward: calls the schema worker with the
/// argument, the address 0xcc bytes into the object, and the
/// constant 1, and returns the worker's result.
pub fn limited_hinge_populate_info(
    object_address: usize,
    arg: i32,
    worker: &mut dyn FnMut(i32, usize, i32) -> usize,
) -> usize {
    worker(arg, object_address + 0xcc, 1)
}

/// Limited-hinge validity state: whether the optional third
/// frame exists and whether it is marked valid.
#[derive(Debug, Clone, Copy, Default)]
pub struct LimitedHingeValidity {
    /// Whether the optional third frame exists.
    pub has_third_frame: bool,
    /// Whether the third frame is marked valid.
    pub third_frame_valid: bool,
}

/// Limited-hinge validity: both pivot frames must be
/// orthonormal at tolerance 0.001 (frame A first), and either
/// there is no third frame or the third frame is valid.
pub fn limited_hinge_is_valid(
    validity: &LimitedHingeValidity,
    frame_a_is_orthonormal: &dyn Fn(f32) -> bool,
    frame_b_is_orthonormal: &dyn Fn(f32) -> bool,
) -> bool {
    frame_a_is_orthonormal(0.001)
        && frame_b_is_orthonormal(0.001)
        && (!validity.has_third_frame || validity.third_frame_valid)
}

/// Hinge-limits validity: both rotation frames must be
/// orthonormal at tolerance 0.001, checked frame A first.
pub fn hinge_limits_frames_valid(
    frame_a_is_orthonormal: &dyn Fn(f32) -> bool,
    frame_b_is_orthonormal: &dyn Fn(f32) -> bool,
) -> bool {
    frame_a_is_orthonormal(0.001) && frame_b_is_orthonormal(0.001)
}

/// Shared info-population forward used by several constraint
/// data classes: calls the schema worker with the address
/// `data_offset` bytes into the object, the class's schema size
/// constant, and the index argument, and returns its result.
pub fn populate_info_forward(
    object_address: usize,
    data_offset: usize,
    schema_size: i32,
    index: i32,
    worker: &mut dyn FnMut(usize, i32, i32) -> usize,
) -> usize {
    worker(object_address + data_offset, schema_size, index)
}

// ----------------------------------------------------------------
// Linear parametric curve.

/// Linear parametric curve state proven by the count body: the
/// signed word at offset 0x24.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct LinearParametricCurveState {
    _pad_0x00: [u8; 0x24],
    /// Signed word at offset 0x24.
    pub word_0x24: i32,
}

impl LinearParametricCurveState {
    /// Returns the word at offset 0x24 minus 1, widened to a
    /// double.
    pub fn count_as_double(&self) -> f64 {
        (self.word_0x24.wrapping_sub(1)) as f64
    }
}

/// Returns 0.0f.
pub fn zero_float() -> f32 {
    0.0
}

// ----------------------------------------------------------------
// Point-to-path constraint data validity.

/// Point-to-path state proven by the validity body: the word at
/// offset 0x18 and the flag word at offset 0x20.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct PointToPathValidity {
    _pad_0x00: [u8; 0x18],
    /// Word at offset 0x18.
    pub word_0x18: i32,
    _pad_0x1c: [u8; 4],
    /// Flag word at offset 0x20; any nonzero value counts as set.
    pub word_0x20: i32,
}

impl PointToPathValidity {
    /// Returns true when the word at 0x18 is nonzero and the
    /// flag at 0x20 is set, checked in that order.
    pub fn is_valid(&self) -> bool {
        self.word_0x18 != 0 && self.word_0x20 != 0
    }
}

// ----------------------------------------------------------------
// Generic constraint data.

/// Stores 1 into the output byte.
pub fn generic_constraint_data_write_flag(out: &mut u8) {
    *out = 1;
}

/// Generic constraint data state proven by the item-address
/// body: the base address of the item array.
#[derive(Debug, Clone, Copy, Default)]
pub struct GenericConstraintItems {
    /// Base address of the item array.
    pub items_address: usize,
}

impl GenericConstraintItems {
    /// Returns the address of item group `index`: the array
    /// base advanced by `index * 4` elements of 4 bytes each
    /// (16 bytes per step).
    pub fn item_address(&self, index: u32) -> usize {
        self.items_address + (index as usize) * 4 * 4
    }
}

// ----------------------------------------------------------------
// Simple contact constraint data.

/// Stores `true` into the pointed-to flag.
pub fn simple_contact_write_flag(p: &mut bool) {
    *p = true;
}

// ----------------------------------------------------------------
// Pulley constraint data validity.

/// Pulley state proven by the validity body: the float fields
/// at offsets 0x70 and 0x74.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct PulleyConstraintValidity {
    _pad_0x00: [u8; 0x70],
    /// Float field at offset 0x70.
    pub field_0x70: f32,
    /// Float field at offset 0x74.
    pub field_0x74: f32,
}

impl PulleyConstraintValidity {
    /// Returns true when both float fields are greater than
    /// 0.0, checked field 0x70 first.
    pub fn is_valid(&self) -> bool {
        self.field_0x70 > 0.0 && self.field_0x74 > 0.0
    }
}

// ----------------------------------------------------------------
// Physics system / world.

/// Stores 0 into the output byte.
pub fn physics_system_write_zero(output: &mut u8) {
    *output = 0;
}

/// World listener-bundle object proven by the constructor body:
/// the member at offset 0x20 starts at 0; the body itself is
/// empty.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct WorldListenerBundle {
    _pad_0x00: [u8; 0x20],
    /// Member at offset 0x20, initialized to 0.
    pub field_0x20: i32,
}

impl WorldListenerBundle {
    /// Constructs the bundle with the member at 0x20 set to 0
    /// by the member initializer; no further work is done.
    pub fn new() -> Self {
        Self {
            _pad_0x00: [0; 0x20],
            field_0x20: 0,
        }
    }
}

/// The unique simulation-island global the getter returns the
/// address of.
static SIMULATION_ISLAND_GLOBAL: EndOfStepKey = EndOfStepKey {
    word_at_00: 0,
    word_at_04: 0,
    word_at_08: 0,
};

/// Returns the address of the unique simulation-island global
/// object.
pub fn simulation_island_global_address() -> usize {
    &SIMULATION_ISLAND_GLOBAL as *const EndOfStepKey as usize
}

// ----------------------------------------------------------------
// Continuous simulation forward.

/// Placeholder identity for the init-and-dispatch callback the
/// continuous-simulation forwarder passes to its worker. The
/// callback body is a separate work row; only its identity is
/// handed over here, exactly as the original passes the
/// function's address.
pub fn continuous_sim_init_and_dispatch(_a: usize, _b: usize, _c: usize) -> usize {
    0
}

/// Forwards three pointer arguments to the dispatch worker,
/// together with the init-and-dispatch callback identity and
/// the constant 0, and returns the worker's result.
pub fn continuous_sim_dispatch_forward(
    a: usize,
    b: usize,
    c: usize,
    worker: &mut dyn FnMut(usize, usize, usize, usize, i32) -> usize,
) -> usize {
    worker(
        a,
        b,
        c,
        continuous_sim_init_and_dispatch as usize,
        0,
    )
}

// ----------------------------------------------------------------
// MOPP shape mediator.

/// Copies the source record into the destination record. The
/// three integer arguments are never read.
pub fn mopp_mediator_copy_record<T: Copy>(src: &T, _a1: i32, _a2: i32, _a3: i32, dst: &mut T) {
    *dst = *src;
}

// ----------------------------------------------------------------
// Constrained-system filter.

/// Constrained-system filter (system-list form): returns true
/// when no filter object is installed; otherwise returns the
/// filter's collision-enabled answer for the seven arguments,
/// in order.
pub fn constrained_system_is_collision_enabled_7(
    filter: Option<&mut dyn FnMut(usize, usize, usize, usize, usize, usize, usize) -> bool>,
    a: usize,
    b: usize,
    c: usize,
    d: usize,
    e: usize,
    f: usize,
    g: usize,
) -> bool {
    match filter {
        None => true,
        Some(is_enabled) => is_enabled(a, b, c, d, e, f, g),
    }
}

/// Constrained-system filter (pair-list form): returns true
/// when no filter object is installed; otherwise returns the
/// filter's collision-enabled answer for the four arguments, in
/// order.
pub fn constrained_system_is_collision_enabled_4(
    filter: Option<&mut dyn FnMut(usize, usize, usize, usize) -> bool>,
    a: usize,
    b: usize,
    c: usize,
    d: usize,
) -> bool {
    match filter {
        None => true,
        Some(is_enabled) => is_enabled(a, b, c, d),
    }
}

/// World-filter query: returns true when the object has no
/// owning world; otherwise returns the owning world's filter
/// answer for the two arguments.
pub fn world_filter_is_collision_enabled(
    world_filter: Option<&mut dyn FnMut(usize, usize) -> bool>,
    a: usize,
    b: usize,
) -> bool {
    match world_filter {
        None => true,
        Some(is_enabled) => is_enabled(a, b),
    }
}

/// The unique constrained-system filter global the getter
/// returns the address of.
static CONSTRAINED_FILTER_GLOBAL: u32 = 0;

/// Returns the address of the unique constrained-system filter
/// global object.
pub fn constrained_system_filter_global_address() -> usize {
    &CONSTRAINED_FILTER_GLOBAL as *const u32 as usize
}

// ----------------------------------------------------------------
// Constraint utils forward.

/// Forwards the output pointer, holder, tolerance and blend to
/// the implementation in the sibling unit and returns its
/// result (the output pointer it hands back).
pub fn constraint_utils_orthonormalize_forward(
    out: usize,
    holder: usize,
    tolerance: f32,
    blend: f32,
    implementation: &mut dyn FnMut(usize, usize, f32, f32) -> usize,
) -> usize {
    implementation(out, holder, tolerance, blend)
}

// ----------------------------------------------------------------
// Disable-entity collision filter flag stores.

/// Stores 1 into the flag byte. The five integer arguments are
/// never read.
pub fn disable_entity_write_flag_five(
    flag: &mut u8,
    _p2: i32,
    _p3: i32,
    _p4: i32,
    _p5: i32,
    _p6: i32,
) {
    *flag = 1;
}

/// Stores 1 into the flag byte. The seven integer arguments are
/// never read.
pub fn disable_entity_write_flag_seven(
    flag: &mut i8,
    _a1: i32,
    _a2: i32,
    _a3: i32,
    _a4: i32,
    _a5: i32,
    _a6: i32,
    _a7: i32,
) {
    *flag = 1;
}

/// Stores 1 into the flag byte. The two integer arguments are
/// never read.
pub fn disable_entity_write_flag_two(flag: &mut i8, _a: i32, _b: i32) {
    *flag = 1;
}

// ----------------------------------------------------------------
// Save-contact-points util.

/// Looks the key up in the hash table embedded at offset 4 of
/// the owner object, with the default-entry marker 0, and
/// returns the stored value. The lookup itself is a separate
/// work row, reached through the seam.
pub fn save_contact_points_value_or_default(
    key: u32,
    lookup: &mut dyn FnMut(u32, i32) -> u32,
) -> u32 {
    lookup(key, 0)
}

// ----------------------------------------------------------------
// First-person gun.

/// First-person gun state proven by the mask body: the word at
/// offset 0x0c.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct FirstPersonGunState {
    _pad_0x00: [u8; 0x0c],
    /// Word at offset 0x0c.
    pub word_0x0c: u32,
}

impl FirstPersonGunState {
    /// Returns the word at 0x0c with its lowest bit cleared.
    pub fn masked_word(&self) -> u32 {
        self.word_0x0c & 0xffff_fffe
    }
}

// ----------------------------------------------------------------
// Vehicle instance.

/// Vehicle state proven by the value body: its stored float
/// value.
#[derive(Debug, Clone, Copy, Default)]
pub struct VehicleValue {
    /// The stored float value.
    pub value: f32,
}

impl VehicleValue {
    /// Returns the stored float value.
    pub fn value(&self) -> f32 {
        self.value
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wavelet_block_size() {
        let s = WaveletBlockSelector { divisor: 4 };
        assert_eq!(s.block_size_for(3, 0), 4);
        assert_eq!(s.block_size_for(4, 0), 3);
        assert_eq!(s.block_size_for(7, 0), 4);
    }

    #[test]
    fn wavelet_scaled_index() {
        let mut c = WaveletAnimationCounters::default();
        c.divisor_word = 2;
        c.base_count = 10;
        assert_eq!(c.scaled_index(0, 9), 14);
    }

    #[test]
    fn sweep_size_formula() {
        let mut s = ThreeAxisSweepState::default();
        s.word_0xa4 = 10;
        s.word_0xd0 = 4;
        assert_eq!(s.axis_storage_size(), 8 * (3 * 6) + 0x24);
    }

    #[test]
    fn scalar_float_ops() {
        let mut r = [0.0; 4];
        add_scalar_float(&mut r, &[1.0, 2.0, 3.0, 4.0], &[10.0, 20.0, 30.0, 40.0]);
        assert_eq!(r, [11.0, 2.0, 3.0, 4.0]);
        subtract_scalar_float(&mut r, &[1.0, 2.0, 3.0, 4.0], &[10.0, 20.0, 30.0, 40.0]);
        assert_eq!(r, [-9.0, 2.0, 3.0, 4.0]);
    }

    #[test]
    fn end_of_step_equals() {
        let a = EndOfStepKey { word_at_00: 1, word_at_04: 2, word_at_08: 3 };
        let b = EndOfStepKey { word_at_00: 1, word_at_04: 2, word_at_08: 3 };
        let c = EndOfStepKey { word_at_00: 1, word_at_04: 2, word_at_08: 4 };
        assert!(a.equals(&b));
        assert!(!a.equals(&c));
    }

    #[test]
    fn jacobian_addresses() {
        assert_eq!(jacobian_schema_block_address(0x1000), 0x1020);
        assert_eq!(jacobian_schema_slot_address(0x1000, 2), 0x1000 + 0x20 + ((2 * 9) << 4));
    }

    #[test]
    fn populate_info_forwards() {
        let mut seen = (0usize, 0i32, 0i32);
        let mut worker = |addr: usize, size: i32, idx: i32| {
            seen = (addr, size, idx);
            77usize
        };
        let r = populate_info_forward(0x5000, 0x10, 0x94, 3, &mut worker);
        assert_eq!(r, 77);
        assert_eq!(seen, (0x5010, 0x94, 3));
    }

    #[test]
    fn filter_short_circuits() {
        assert!(constrained_system_is_collision_enabled_7(None, 0, 0, 0, 0, 0, 0, 0));
        assert!(constrained_system_is_collision_enabled_4(None, 0, 0, 0, 0));
        assert!(world_filter_is_collision_enabled(None, 0, 0));
        let mut f = |_: usize, _: usize| false;
        assert!(!world_filter_is_collision_enabled(Some(&mut f), 1, 2));
    }

    #[test]
    fn flag_stores() {
        let mut b = 0u8;
        generic_constraint_data_write_flag(&mut b);
        assert_eq!(b, 1);
        let mut f = false;
        simple_contact_write_flag(&mut f);
        assert!(f);
        let mut o = 9u8;
        physics_system_write_zero(&mut o);
        assert_eq!(o, 0);
        let mut c = 0i8;
        phantom_callback_shape_clear(&mut c, 1, 2);
        assert_eq!(c, 0);
    }

    #[test]
    fn misc_getters() {
        assert_eq!(zero_float(), 0.0);
        let g = FirstPersonGunState { word_0x0c: 0b1011, ..Default::default() };
        assert_eq!(g.masked_word(), 0b1010);
        let v = VehicleValue { value: 2.5 };
        assert_eq!(v.value(), 2.5);
        let t = TriangleShapeWelding { welding_padding: 2 };
        assert_eq!(t.welding_vertex_count(), 9);
        assert!(BallAndSocketConstraintData.is_valid());
        let bundle = WorldListenerBundle::new();
        assert_eq!(bundle.field_0x20, 0);
    }
}

impl Default for WaveletAnimationCounters {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}
impl Default for ThreeAxisSweepState {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}
impl Default for LinearParametricCurveState {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}
impl Default for PulleyConstraintValidity {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}
