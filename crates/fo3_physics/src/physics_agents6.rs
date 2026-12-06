//! More small physics bodies from the residual pool: vector
//! copies, statistics registrations, table lookups, guarded
//! member calls and two-word stores. Callees that are separate
//! work rows are reached through seam closures; guards,
//! argument order and store order follow the original bodies
//! element for element.

// ----------------------------------------------------------------
// Mesh shape scaling and statistics.

/// Mesh shape scaling state: the scaling vector the setter
/// overwrites.
#[derive(Debug, Clone, Copy, Default)]
pub struct MeshScaling {
    /// The scaling vector.
    pub scaling: [f32; 4],
}

impl MeshScaling {
    /// Copies the argument vector into the scaling vector,
    /// all four lanes in one vector copy.
    pub fn set_scaling(&mut self, value: &[f32; 4]) {
        self.scaling = *value;
    }
}

/// Placeholder identity for the statistics class global the
/// registration calls pass. Only its identity is handed over,
/// exactly as the original passes the global's address.
static STATISTICS_CLASS_GLOBAL: u32 = 0;

/// Mesh statistics: registers the "SubParts" array with the
/// collector (name first, then the array address), then calls
/// the registration step with the collector and the statistics
/// class global's address. The class argument is never read.
pub fn mesh_collect_subpart_stats(
    collector: usize,
    _class: usize,
    subparts_address: usize,
    add_array: &mut dyn FnMut(usize, &str, usize),
    register: &mut dyn FnMut(usize, usize),
) {
    add_array(collector, "SubParts", subparts_address);
    register(collector, &STATISTICS_CLASS_GLOBAL as *const u32 as usize);
}

/// Multi-ray statistics: registers the "Rays" array with the
/// collector (name first, then the array address), then calls
/// the registration step with the collector and the statistics
/// class global's address. The class argument is never read.
pub fn multi_ray_collect_stats(
    collector: usize,
    _class: usize,
    rays_address: usize,
    add_array: &mut dyn FnMut(usize, &str, usize),
    register: &mut dyn FnMut(usize, usize),
) {
    add_array(collector, "Rays", rays_address);
    register(collector, &STATISTICS_CLASS_GLOBAL as *const u32 as usize);
}

// ----------------------------------------------------------------
// Compressed heightfield table lookup.

/// Compressed heightfield state proven by the table body: the
/// sample table, its row stride word, and the two scale
/// floats.
#[derive(Debug, Clone, Default)]
pub struct CompressedHeightfieldTable {
    /// Sample table, row-major with `stride` samples per row.
    pub table: Vec<u16>,
    /// Row stride (samples per row).
    pub stride: i32,
    /// Additive scale float.
    pub offset: f32,
    /// Multiplicative scale float.
    pub scale: f32,
}

impl CompressedHeightfieldTable {
    /// Returns `table[stride * row + col] * scale + offset`,
    /// with the sample widened to float before the multiply.
    pub fn table_value(&self, col: i32, row: i32) -> f32 {
        let v = self.table[(self.stride * row + col) as usize];
        v as f32 * self.scale + self.offset
    }
}

// ----------------------------------------------------------------
// Sampled heightfield hit query.

/// Collector built by the sampled-heightfield query: it is
/// constructed from the info record and carries the hit flag
/// the query returns.
#[derive(Debug, Clone, Copy, Default)]
pub struct SampledHeightfieldCollector {
    /// The info record the collector was built from.
    pub info: usize,
    /// Set by the query step when a hit was found.
    pub has_hit: bool,
}

/// Sampled-heightfield hit query: builds a collector from the
/// info record, calls the query step with the object, the
/// constant 0, false, 0.0 and the collector, then returns the
/// collector's hit flag.
pub fn sampled_heightfield_has_hit(
    object: usize,
    info: usize,
    query: &mut dyn FnMut(usize, i32, bool, f32, &mut SampledHeightfieldCollector),
) -> bool {
    let mut collector = SampledHeightfieldCollector { info, has_hit: false };
    query(object, 0, false, 0.0, &mut collector);
    collector.has_hit
}

// ----------------------------------------------------------------
// BV shape dispatch.

/// BV shape method-7 dispatch: calls the child shape's
/// method 7 with the value, the current time and the query
/// filter, in that order.
pub fn bv_shape_dispatch_method7(
    value: i32,
    current_time: f32,
    query_filter: usize,
    method7: &mut dyn FnMut(i32, f32, usize),
) {
    method7(value, current_time, query_filter);
}

// ----------------------------------------------------------------
// Multi-ray shape byte clear.

/// Stores 0 into the output byte and returns the output
/// pointer unchanged. The two integer arguments are never
/// read.
pub fn multi_ray_clear_byte(out: &mut u8, _a1: i32, _a2: i32) -> &mut u8 {
    *out = 0;
    out
}

// ----------------------------------------------------------------
// Transform shape packed dispatch.

/// Packed transform record built by the transform-shape body:
/// a local record the build step fills from the index argument
/// and the object's quaternion member.
#[derive(Debug, Clone, Copy, Default)]
pub struct PackedTransform {
    /// Opaque packed words; the build step owns their content.
    pub words: [u32; 8],
}

/// Transform-shape dispatch: builds a packed transform from
/// the index argument and the object's quaternion member
/// (through the build seam), then calls the dispatch member's
/// slot-0x1c with the packed record's address, the factor and
/// the flags, in that order.
pub fn transform_shape_dispatch(
    a: i32,
    factor: f32,
    flags: i32,
    object_address: usize,
    build: &mut dyn FnMut(i32, usize, &mut PackedTransform),
    dispatch: &mut dyn FnMut(usize, f32, i32),
) {
    let mut transformed = PackedTransform::default();
    build(a, object_address, &mut transformed);
    dispatch(&transformed as *const PackedTransform as usize, factor, flags);
}

// ----------------------------------------------------------------
// Mesh welding splice family.

/// Welding dynamic-array splice: calls the splice step with
/// the two range arguments, the constant 0, and the two tail
/// arguments, in that order.
pub fn welding_splice_elements(
    a: i32,
    b: i32,
    c: i32,
    d: i32,
    splice: &mut dyn FnMut(i32, i32, i32, i32, i32),
) {
    splice(a, b, 0, c, d);
}

/// Welding splice wrapper: forwards its three arguments plus
/// the constant 1 to the four-argument splice body above,
/// which inserts the constant 0 in the middle.
pub fn welding_splice_wrapper(
    a1: i32,
    a2: i32,
    a3: i32,
    splice: &mut dyn FnMut(i32, i32, i32, i32, i32),
) {
    welding_splice_elements(a1, a2, a3, 1, splice);
}

// ----------------------------------------------------------------
// Solver byte copy.

/// Copies one byte from the source to the destination and
/// returns the destination pointer unchanged.
pub fn solver_copy_byte<'a>(dst: &'a mut i8, src: &i8) -> &'a mut i8 {
    *dst = *src;
    dst
}

// ----------------------------------------------------------------
// Binary / unary action pointer processing.

/// Binary action: reads the pointer stored 8 bytes into the
/// object; when it is non-null, calls its process-pointer step
/// with the object's own address. The argument is never read.
pub fn binary_action_process(
    object_address: usize,
    _arg: usize,
    read_pointer: &dyn Fn(usize) -> usize,
    process_pointer: &mut dyn FnMut(usize, usize),
) {
    let p = read_pointer(object_address + 8);
    if p != 0 {
        process_pointer(p, object_address);
    }
}

/// Unary action entity-removed callback: when the stored
/// member pointer is present, calls its process-pointer step
/// with the object's own address. The integer argument is
/// never read.
pub fn unary_action_entity_removed(
    object_address: usize,
    _unused: i32,
    member: Option<usize>,
    process_pointer: &mut dyn FnMut(usize, usize),
) {
    if let Some(p) = member {
        process_pointer(p, object_address);
    }
}

// ----------------------------------------------------------------
// End-of-step callback util forwards.

/// End-of-step clear forward: calls the world's clear-value
/// step with this object's address.
pub fn end_of_step_clear_value(world: usize, object: usize, clear: &mut dyn FnMut(usize, usize)) {
    clear(world, object);
}

/// Pass-object forward: calls the target's pass step with the
/// object. The middle register argument is never read.
pub fn end_of_step_pass_object(
    object: usize,
    _unused: usize,
    target: usize,
    pass: &mut dyn FnMut(usize, usize),
) {
    pass(target, object);
}

/// Strip-arrays forward: calls the strip step with the two
/// array addresses, in order.
pub fn end_of_step_strip_arrays(first: usize, second: usize, strip: &mut dyn FnMut(usize, usize)) {
    strip(first, second);
}

// ----------------------------------------------------------------
// Report contact manager construction.

/// Placeholder identity for the report manager's method-table
/// global the constructor installs. Only its identity is
/// stored, exactly as the original stores the global's
/// address.
static REPORT_MANAGER_TABLE: u32 = 0;

/// Report contact manager built by the constructor body: the
/// flag word is set to 1, the method-table word is set to the
/// table global's address, and the data word stores the
/// constructor argument, in that order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReportContactManager {
    /// Flag word: 1.
    pub flag: i32,
    /// Method-table word: the table global's address.
    pub method_table: usize,
    /// Data word: the constructor argument.
    pub data: usize,
}

/// Constructs a report contact manager from its data pointer.
pub fn new_report_contact_manager(data: usize) -> ReportContactManager {
    ReportContactManager {
        flag: 1,
        method_table: &REPORT_MANAGER_TABLE as *const u32 as usize,
        data,
    }
}

// ----------------------------------------------------------------
// Constraint collision filter owner.

/// Constraint-filter owner state proven by the mask body: the
/// table word at offset 0 and the mask word at offset 0x34.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ConstraintFilterOwner {
    /// Table base word at offset 0.
    pub table: usize,
    _pad_0x04: [u8; 0x30],
    /// Mask word at offset 0x34.
    pub mask: i32,
}

impl ConstraintFilterOwner {
    /// When `mode` is set, ORs the value into the mask word;
    /// otherwise ANDs the complement of the value into it.
    /// Then calls the function word stored 0x48 bytes into the
    /// table with this object's address and the constant 2.
    /// The function word is read through the read seam and
    /// called through the call seam.
    pub fn apply_mask(
        &mut self,
        object_address: usize,
        value: i32,
        mode: bool,
        read_word: &dyn Fn(usize) -> usize,
        call: &mut dyn FnMut(usize, usize, i32),
    ) {
        if mode {
            self.mask |= value;
        } else {
            self.mask &= !value;
        }
        let function = read_word(self.table + 0x48);
        call(function, object_address, 2);
    }
}

// ----------------------------------------------------------------
// Simple constraint contact manager construction.

/// Contact manager built by the constructor body: it stores
/// the owning-world pointer and nothing else.
#[derive(Debug, Clone, Copy, Default)]
pub struct ContactManagerRecord {
    /// The owning world pointer.
    pub owning_world: usize,
}

/// Constructs a contact manager record from its world pointer.
pub fn new_contact_manager_record(world: usize) -> ContactManagerRecord {
    ContactManagerRecord { owning_world: world }
}

// ----------------------------------------------------------------
// Constraint atom byte computation.

/// Constraint atom state proven by the computation body: the
/// bytes at offsets 8, 9 and 0x0a.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct ConstraintAtomBytes {
    _pad_0x00: [u8; 8],
    /// Byte at offset 8.
    pub byte_0x08: u8,
    /// Byte at offset 9.
    pub byte_0x09: u8,
    /// Byte at offset 0x0a, written by the computation.
    pub byte_0x0a: u8,
}

impl ConstraintAtomBytes {
    /// Computes the byte at 0x0a as
    /// `((byte_0x09 + byte_0x08 + 5) * 4)` truncated to a byte,
    /// stores it, and returns the object's own address. The
    /// integer argument is never read.
    pub fn compute_byte(&mut self, object_address: usize, _unused: i32) -> usize {
        self.byte_0x0a = ((self.byte_0x09 as i32 + self.byte_0x08 as i32 + 5) * 4) as u8;
        object_address
    }
}

// ----------------------------------------------------------------
// Limited hinge size record.

/// Writes the limited-hinge size record: first stores 8 into
/// element 1, then stores 80 into element 0. The first pointer
/// argument is never read.
pub fn limited_hinge_write_sizes(_unused: usize, record: &mut [i32; 2]) {
    record[1] = 8;
    record[0] = 80;
}

// ----------------------------------------------------------------
// Linear parametric curve byte write.

/// Linear-curve state proven by the byte body: its stored byte
/// value.
#[derive(Debug, Clone, Copy, Default)]
pub struct LinearCurveByte {
    /// The stored byte value.
    pub value: u8,
}

impl LinearCurveByte {
    /// Stores the value byte into the output and returns the
    /// output pointer unchanged.
    pub fn write_value<'a>(&self, output: &'a mut u8) -> &'a mut u8 {
        *output = self.value;
        output
    }
}

// ----------------------------------------------------------------
// Point-to-path forwards and data record.

/// Point-to-path register forward: calls the owner's register
/// step with the value and the address of this object's member
/// at offset 0x60, in that order.
pub fn point_to_path_register(
    object_address: usize,
    value: u32,
    owner: usize,
    register: &mut dyn FnMut(usize, u32, usize),
) {
    register(owner, value, object_address + 0x60);
}

/// Point-to-path data record initialization: stores 7 into the
/// record's second word first, then stores 0x3c into its first
/// word. The first argument is never read.
pub fn point_to_path_init_record(_unused: i32, record: &mut [i32; 2]) {
    record[1] = 7;
    record[0] = 0x3c;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heightfield_table_value() {
        let t = CompressedHeightfieldTable {
            table: vec![0, 10, 20, 30],
            stride: 2,
            offset: 1.0,
            scale: 0.5,
        };
        assert_eq!(t.table_value(1, 1), 30.0 * 0.5 + 1.0);
    }

    #[test]
    fn atom_byte_computation() {
        let mut atom = ConstraintAtomBytes { byte_0x08: 10, byte_0x09: 20, ..Default::default() };
        assert_eq!(atom.compute_byte(0x777, 0), 0x777);
        assert_eq!(atom.byte_0x0a, ((20 + 10 + 5) * 4) as u8);
    }

    #[test]
    fn record_stores_in_order() {
        let mut rec = [0i32; 2];
        limited_hinge_write_sizes(0, &mut rec);
        assert_eq!(rec, [80, 8]);
        let mut rec2 = [0i32; 2];
        point_to_path_init_record(0, &mut rec2);
        assert_eq!(rec2, [0x3c, 7]);
    }

    #[test]
    fn mask_application() {
        let mut owner = ConstraintFilterOwner { table: 0x1000, mask: 0, ..Default::default() };
        let read = |addr: usize| addr + 1;
        use std::cell::Cell;
        let seen = Cell::new((0usize, 0usize, 0i32));
        let mut call = |f: usize, t: usize, v: i32| seen.set((f, t, v));
        owner.apply_mask(0x500, 0b110, true, &read, &mut call);
        assert_eq!(owner.mask, 0b110);
        assert_eq!(seen.get(), (0x1000 + 0x48 + 1, 0x500, 2));
        owner.apply_mask(0x500, 0b010, false, &read, &mut call);
        assert_eq!(owner.mask, 0b100);
    }

    #[test]
    fn hit_query_uses_collector() {
        let mut q = |_: usize, _: i32, _: bool, _: f32, c: &mut SampledHeightfieldCollector| {
            c.has_hit = true;
        };
        assert!(sampled_heightfield_has_hit(1, 2, &mut q));
    }
}

impl Default for ConstraintFilterOwner {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}
