//! Live reference / world-object runtime helpers.
//!
//! Element-level port of the Havok and Gamebryo helper bodies that the
//! original executable groups into the reference and cell translation
//! units. Each function below follows the canon element trace for its
//! body: variable order, branch conditions, assignment order, call
//! order and constants are preserved. Collaborator operations that
//! belong to other translation units are expressed as closures or
//! small traits so this module stays independent of those types.
//!
//! Binding audit (TESOBJREFR-BIND lane): every closure below was
//! checked against the canon bodies and against the TESCORE
//! foundation (the form registry, the file record/chunk reader and
//! the data-handler core in the ESM crate). None of these bodies
//! calls any of those three collaborators: every collaborator here
//! is a Havok or Gamebryo serialization, physics-world, container,
//! string-formatting or allocator operation, which the foundation
//! does not provide. The closures therefore stay as they are, and
//! this crate deliberately takes no dependency on the ESM crate.

/// Swaps the byte order of a 32-bit value (canon byteswap operation).
pub fn swap_bytes_u32(value: u32) -> u32 {
    value.swap_bytes()
}

/// Swaps the byte order of a 16-bit value (canon byteswap operation).
pub fn swap_bytes_u16(value: u16) -> u16 {
    value.swap_bytes()
}

// ---------------------------------------------------------------------------
// tesobjectrefr.cpp row: pooled buffer release
// ---------------------------------------------------------------------------

/// Owner of an optional pooled buffer plus a trailing counter word.
pub struct PooledBufferOwner {
    pub buffer: Option<Vec<u8>>,
    pub counter: u32,
}

impl PooledBufferOwner {
    /// If a buffer is held, deallocate it, then clear the pointer and
    /// the counter, in that order. With no buffer, nothing changes.
    pub fn release_pooled_buffer(&mut self, deallocate: impl FnOnce(Vec<u8>)) {
        if let Some(buffer) = self.buffer.take() {
            deallocate(buffer);
            self.buffer = None;
            self.counter = 0;
        }
    }
}

// ---------------------------------------------------------------------------
// tesobjectcell_o2_variant.cpp row: fixed-capacity word copy
// ---------------------------------------------------------------------------

/// Destination holding a word buffer of capacity 192.
pub struct FixedWordBuffer {
    pub words: Option<Vec<u32>>,
}

impl FixedWordBuffer {
    /// Copies `count` words from `source` into the buffer. The count is
    /// clamped to 192; when fewer than 192 words are copied the rest of
    /// the buffer is zero-filled. Does nothing when either the source
    /// or the destination buffer is absent, or the count is zero.
    pub fn copy_words_clamped(&mut self, source: Option<&[u32]>, count: usize) {
        if let (Some(source), Some(buffer)) = (source, self.words.as_mut()) {
            if count != 0 {
                let count = if count >= 192 { 192 } else { count };
                buffer[..count].copy_from_slice(&source[..count]);
                if count < 192 {
                    buffer[count..192].fill(0);
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// tesobjectrefr_o2_nood_variant.cpp rows
// ---------------------------------------------------------------------------

/// Copies eight floats produced by a transform query into the block
/// starting at word offset 8 of the argument record (32 bytes in),
/// after running the base fill operation on the same record.
pub fn fill_argument_transform_block(
    argument_words: &mut [f32; 16],
    base_fill: impl FnOnce(&mut [f32; 16]),
    transform_query: impl FnOnce() -> [f32; 8],
) {
    base_fill(argument_words);
    let produced = transform_query();
    argument_words[8..16].copy_from_slice(&produced);
}

/// Builds a query from an integer argument and the owner reference,
/// then submits it.
pub fn submit_owner_query<Owner, Query>(
    argument: i32,
    owner: &Owner,
    build_query: impl FnOnce(i32, &Owner) -> Query,
    submit: impl FnOnce(&Query),
) {
    let query = build_query(argument, owner);
    submit(&query);
}

/// Target object held by a motion object, receiving an applied vector.
pub struct MotionTargetObject {
    /// Vector field at offset 0x20 of the target; zeroed after the
    /// summed vector has been applied to the target.
    pub stored_vector: [f32; 4],
}

/// Motion object state used by the vector-application body.
pub struct MotionObject {
    /// Held target object (field at offset 0x08); may be absent.
    pub target: Option<MotionTargetObject>,
    /// Local nine-word block at offset 0x570, handed to the vector
    /// load helper together with the linked block address.
    pub local_block: [u32; 9],
    /// Base address taken from the pointer at offset 0x08 of the
    /// linked record at offset 0x594; absent when no linked record
    /// is held, in which case the base is 0.
    pub linked_base: Option<u64>,
}

impl MotionObject {
    /// Loads a four-component vector from the block 0xb0 bytes past
    /// the linked base, combined with the local block, adds the input
    /// vector to it component-wise, and, when a target object is
    /// held, brackets the target application with the guard
    /// operation: guard, apply the sum to the target, zero the
    /// target's stored vector, guard again. With no target held,
    /// nothing further happens.
    pub fn apply_offset_vector(
        &mut self,
        input: [f32; 4],
        load_vector: impl FnOnce(u64, &[u32; 9]) -> [f32; 4],
        guard: &mut impl FnMut(),
        apply_to_target: impl FnOnce(&mut MotionTargetObject, &[f32; 4]),
    ) {
        let block_address = self.linked_base.unwrap_or(0) + 0xb0;
        let loaded = load_vector(block_address, &self.local_block);
        let sum = [
            input[0] + loaded[0],
            input[1] + loaded[1],
            input[2] + loaded[2],
            input[3] + loaded[3],
        ];
        if let Some(target) = self.target.as_mut() {
            guard();
            apply_to_target(target, &sum);
            target.stored_vector = [0.0; 4];
            guard();
        }
    }
}

// ---------------------------------------------------------------------------
// tesobjectrefr_o2_variant.cpp rows
// ---------------------------------------------------------------------------

/// Holder that forwards a reset call to its held peer holder.
pub struct ForwardingHolder<'a> {
    pub peer: Option<&'a mut ForwardingHolder<'a>>,
}

impl ForwardingHolder<'_> {
    /// If a peer is held, call the peer's reset operation.
    pub fn reset_peer(&mut self, reset: &mut impl FnMut(&mut ForwardingHolder<'_>)) {
        if let Some(peer) = self.peer.as_deref_mut() {
            reset(peer);
        }
    }
}

/// Guarded view used by the scoped-destroy body.
pub struct GuardedObjectView {
    pub guarded_object: Option<u64>,
    pub destroy_flag: bool,
}

/// Enters the guard scope for the view; if the destroy flag is set and
/// a guarded object exists, destroys that object with flag 1.
pub fn destroy_guarded_object_if_flagged(
    view: &GuardedObjectView,
    enter_guard: impl FnOnce(&GuardedObjectView),
    destroy_object: impl FnOnce(u64, u32),
) {
    enter_guard(view);
    if view.destroy_flag {
        if let Some(object) = view.guarded_object {
            destroy_object(object, 1);
        }
    }
}

/// Listener holding an optional bound target identifier.
pub struct ProjectileListener {
    pub bound_target: u64,
}

impl ProjectileListener {
    /// If a target is bound, invokes virtual slot 35 with argument 0;
    /// then unconditionally invokes virtual slot 41 with argument 1.
    pub fn notify_projectile_event(
        &self,
        call_slot_35: impl FnOnce(u64),
        call_slot_41: impl FnOnce(u64),
    ) {
        if self.bound_target != 0 {
            call_slot_35(0);
        }
        call_slot_41(1);
    }
}

/// Delegates the boolean query to the reinterpreted query object.
pub fn delegate_boolean_query(query_result: bool) -> bool {
    query_result
}

/// Two-phase lookup: a null value pointer is replaced by the shared
/// zero sentinel; the primary lookup runs first and, on success, the
/// secondary fill runs when a child object exists; independently, when
/// a result pointer is supplied and a child exists, the export step
/// runs with the value, result and a flag.
pub struct LookupOwner {
    pub child_present: bool,
}

pub fn run_two_phase_lookup(
    owner: &LookupOwner,
    result: Option<&mut i32>,
    value: Option<&i32>,
    zero_sentinel: &i32,
    primary_lookup: impl FnOnce(&i32) -> bool,
    secondary_fill: impl FnOnce(&i32),
    export_step: impl FnOnce(&i32, &mut i32, bool),
) {
    let value = value.unwrap_or(zero_sentinel);
    if primary_lookup(value) && owner.child_present {
        secondary_fill(value);
    }
    if let Some(result) = result {
        if owner.child_present {
            export_step(value, result, false);
        }
    }
}

/// Stream header used by the Havok load bodies.
#[derive(Clone, Copy)]
pub struct LoadStreamInfo {
    pub endian: u8,
    pub version: u32,
}

/// Havok data block whose flags word is fixed up during load.
pub struct HavokDataBlock {
    pub flags: u32,
}

/// Loads a world object: prepares the stream, runs the base load,
/// fetches the Havok data, swaps its endian when the stream endian is
/// not 1, clears the inline data array, swaps the flags word under the
/// same endian condition, migrates the pre-version-9 flag bit 0x20 to
/// 0x8000, and clears bit 0x4000 when the low 7 flag bits equal 8 or
/// 0x1d.
pub fn load_world_object(
    stream: &LoadStreamInfo,
    prepare: impl FnOnce(),
    load_base: impl FnOnce(),
    havok_data: Option<&mut HavokDataBlock>,
    swap_object_endian: impl FnOnce(&mut HavokDataBlock),
    clear_data_array: impl FnOnce(&mut HavokDataBlock),
) {
    prepare();
    load_base();
    if let Some(data) = havok_data {
        if stream.endian != 1 {
            swap_object_endian(data);
        }
        clear_data_array(data);
        if stream.endian != 1 {
            data.flags = swap_bytes_u32(data.flags);
        }
        if stream.version < 9 && (data.flags & 0x20) != 0 {
            data.flags = (data.flags & !0x20) | 0x8000;
        }
        let kind = data.flags & 0x7f;
        if kind == 8 || kind == 0x1d {
            data.flags &= !0x4000;
        }
    }
}

/// Info block used by the single-object save body.
pub struct SaveInfoBlock {
    pub value: u32,
    pub link_ref: u64,
    pub has_link: bool,
}

/// Saves one object: fetches its info, and when the stream mode is not
/// 1 computes the kind, runs the endian fixup on the info and swaps
/// its value word; then clears the info array, writes the linked
/// reference (0 when there is no link), runs the base serializer and
/// releases the handle.
pub fn save_single_object(
    stream_mode: u8,
    info: &mut SaveInfoBlock,
    compute_kind: impl FnOnce() -> u32,
    endian_fixup: impl FnOnce(&mut SaveInfoBlock, u32),
    clear_array: impl FnOnce(&mut SaveInfoBlock),
    write_ref: impl FnOnce(u64),
    serialize_base: impl FnOnce(),
    release: impl FnOnce(),
) {
    if stream_mode != 1 {
        let kind = compute_kind();
        endian_fixup(info, kind);
        info.value = swap_bytes_u32(info.value);
    }
    clear_array(info);
    let reference = if info.has_link { info.link_ref } else { 0 };
    write_ref(reference);
    serialize_base();
    release();
}

/// Appends world-object debug strings: base info first, then the
/// header line, then the body debug helper output, then, when a body
/// with a collision shape carrying user data exists, a formatted
/// "Shape = <name>: 0x<address>" line: the name/address buffer
/// composed under the "Shape" label (MakeDebugLine).
pub fn collect_world_object_debug_strings(
    strings: &mut Vec<String>,
    base_debug_info: impl FnOnce(&mut Vec<String>),
    header_line: String,
    body_debug_value: u64,
    fill_body_debug: impl FnOnce(&mut Vec<String>, u64),
    shape_type_name_and_id: Option<(&str, usize)>,
) {
    base_debug_info(strings);
    strings.push(header_line);
    fill_body_debug(strings, body_debug_value);
    if let Some((type_name, shape_id)) = shape_type_name_and_id {
        let buf = format!("{}: 0x{:8X}", type_name, shape_id);
        strings.push(format!("Shape = {buf}"));
    }
}

/// Returns the shared static registry entry identifier.
pub fn shared_registry_entry() -> u64 {
    0
}

/// Loads through the base load body, then, when the stream endian byte
/// at offset 0x1e5 is not 1 and a record is returned by the virtual
/// getter, swaps the 16-bit word at record offset 0x1a.
pub fn load_then_swap_record_word<'a>(
    load_base: impl FnOnce(),
    endian_byte: u8,
    virtual_get: impl FnOnce() -> Option<&'a mut [u8]>,
) {
    load_base();
    if endian_byte != 1 {
        if let Some(record) = virtual_get() {
            let word = u16::from_ne_bytes([record[0x1a], record[0x1b]]);
            let swapped = swap_bytes_u16(word);
            record[0x1a..0x1c].copy_from_slice(&swapped.to_ne_bytes());
        }
    }
}

/// Swaps the 16-bit word at offset 0x1a of the record handed over by
/// the record accessor (when present), runs the save body, then
/// repeats the same swap. Each swap only happens when the argument
/// endian byte at offset 0x1e4 is not 1. The accessor uses the
/// callback form: it is called once per swap and, when a record is
/// present, passes the record to the supplied swap closure, because
/// a shared getter closure cannot hand out two successive exclusive
/// borrows of the same caller buffer.
pub fn swap_save_swap_record_word(
    endian_byte: u8,
    mut with_record: impl FnMut(&mut dyn FnMut(&mut [u8])),
    save_body: impl FnOnce(),
) {
    let mut swap_word = |record: &mut [u8]| {
        let word = u16::from_ne_bytes([record[0x1a], record[0x1b]]);
        record[0x1a..0x1c].copy_from_slice(&swap_bytes_u16(word).to_ne_bytes());
    };
    if endian_byte != 1 {
        with_record(&mut swap_word);
    }
    save_body();
    if endian_byte != 1 {
        with_record(&mut swap_word);
    }
}

/// Holder whose retrieved target receives a call with the held value,
/// 0 and 1, when retrieval succeeds.
pub fn call_retrieved_target(
    held_value: u64,
    retrieve: impl FnOnce() -> Option<u64>,
    call_target: impl FnOnce(u64, u64, u32, u32),
) {
    if let Some(target) = retrieve() {
        call_target(target, held_value, 0, 1);
    }
}

/// Appends the extended world-object debug strings after the base
/// collection: a plain string, an active-state string, a motion-type
/// string (true when the body byte at offset 0xd8 equals 7) and an
/// island string formatted into a 64-byte buffer.
pub fn collect_extended_debug_strings(
    strings: &mut Vec<String>,
    collect_base: impl FnOnce(&mut Vec<String>),
    plain_string: String,
    body_state: Option<(bool, u8, u64)>,
    format_bool: impl Fn(&str, bool) -> String,
    format_pointer: impl Fn(&str, &str) -> String,
) {
    collect_base(strings);
    strings.push(plain_string);
    let (is_active, motion_byte, island) = body_state.unwrap_or((false, 0, 0));
    strings.push(format_bool("active", is_active));
    strings.push(format_bool("motion", motion_byte == 7));
    let buffer = format!("{:p}", island as *const u8);
    strings.push(format_pointer("island", &buffer));
}

/// Phantom that asks its world to update it with flag 1 when a world
/// is present.
pub fn update_phantom_in_world(world_present: bool, phantom_id: u64, update: impl FnOnce(u64, u32)) {
    if world_present {
        update(phantom_id, 1);
    }
}

/// Fills an output record from a source object: runs the base fill,
/// then copies the linked field at offset 0x10 when a link exists,
/// otherwise writes the shared default float bits.
pub fn fill_output_from_source(
    base_fill: impl FnOnce(&mut u32),
    linked_field: Option<u32>,
    default_bits: u32,
    output_field: &mut u32,
) {
    base_fill(output_field);
    if let Some(value) = linked_field {
        *output_field = value;
        return;
    }
    *output_field = default_bits;
}

/// Saves through the base save body, then, when the endian byte at
/// offset 0x1e5 is not 1 and a record exists, swaps its 32-bit word at
/// offset 4.
pub fn save_then_swap_record_dword<'a>(
    save_base: impl FnOnce(),
    endian_byte: u8,
    get_record: impl FnOnce() -> Option<&'a mut [u8]>,
) {
    save_base();
    if endian_byte != 1 {
        if let Some(record) = get_record() {
            let word = u32::from_ne_bytes([record[4], record[5], record[6], record[7]]);
            record[4..8].copy_from_slice(&swap_bytes_u32(word).to_ne_bytes());
        }
    }
}

/// Appends sphere-shape viewer strings: base strings, the type-name
/// string, and a "Radius" string built from the radius multiplied by
/// the canon unit-scale factor supplied by the caller.
pub fn collect_sphere_viewer_strings(
    strings: &mut Vec<String>,
    collect_base: impl FnOnce(&mut Vec<String>),
    type_name: String,
    radius: f32,
    unit_scale: f32,
    make_radius_string: impl FnOnce(&str, f32) -> String,
) {
    collect_base(strings);
    strings.push(type_name);
    strings.push(make_radius_string("Radius", radius * unit_scale));
}

/// Factory: creates a new heap projectile object.
pub fn create_projectile_object() -> Box<ProjectileObject> {
    Box::new(ProjectileObject)
}

/// Default projectile object body.
pub struct ProjectileObject;

/// Creates a projectile through the creator: enters the critical
/// section, allocates the object, initializes it with the mode, leaves
/// the critical section and returns the object.
pub fn create_projectile_with_mode(
    enter_section: impl FnOnce(),
    allocate: impl FnOnce() -> Box<ProjectileObject>,
    initialize: impl FnOnce(&mut ProjectileObject, i32),
    leave_section: impl FnOnce(),
    mode: i32,
) -> Box<ProjectileObject> {
    enter_section();
    let mut projectile = allocate();
    initialize(&mut projectile, mode);
    leave_section();
    projectile
}

/// Loads through the base load body, fetches the associated record
/// (returning early when there is none) and, when the endian byte at
/// offset 0x1e5 is not 1, swaps the eight 32-bit words at offsets
/// 0x30, 0x34, 0x38, 0x3c, 0x20, 0x24, 0x28 and 0x2c in that order.
pub fn load_then_swap_eight_record_words<'a>(
    load_base: impl FnOnce(),
    endian_byte: u8,
    get_record: impl FnOnce() -> Option<&'a mut [u8]>,
) {
    load_base();
    let record = match get_record() {
        Some(record) => record,
        None => return,
    };
    if endian_byte != 1 {
        for offset in [0x30usize, 0x34, 0x38, 0x3c, 0x20, 0x24, 0x28, 0x2c] {
            let word = u32::from_ne_bytes([
                record[offset],
                record[offset + 1],
                record[offset + 2],
                record[offset + 3],
            ]);
            record[offset..offset + 4].copy_from_slice(&swap_bytes_u32(word).to_ne_bytes());
        }
    }
}

/// Saves a constraint: fetches its Havok data; when data exists and
/// the stream endian is not 1, swaps pivot B then pivot A; runs the
/// base binary save; then repeats the two swaps under the same
/// conditions.
pub fn save_constraint_with_pivot_swaps(
    endian: u8,
    havok_data_present: bool,
    swap_pivot_b: &mut impl FnMut(),
    swap_pivot_a: &mut impl FnMut(),
    save_base: impl FnOnce(),
) {
    if havok_data_present && endian != 1 {
        swap_pivot_b();
        swap_pivot_a();
    }
    save_base();
    if havok_data_present && endian != 1 {
        swap_pivot_b();
        swap_pivot_a();
    }
}

/// Factory: creates a new controller object.
pub fn create_controller_object() -> Box<ControllerObject> {
    Box::new(ControllerObject)
}

/// Default controller object body.
pub struct ControllerObject;

/// Broad-phase pair dispatch: walks the context item list from the
/// last index down to zero, stopping early when the output range is
/// exhausted (begin equals end), and for each item dispatches through
/// the type-pair table indexed by the sum of the first shape type
/// plus 13 and the second shape type.
pub fn dispatch_broad_phase_pairs(
    item_count: i32,
    range_begin: usize,
    range_end: usize,
    shape_type_of_first: u32,
    shape_type_at: impl Fn(usize) -> u32,
    table_index: impl Fn(u32, u32) -> usize,
    dispatch: impl Fn(usize, usize),
) {
    let mut range_len = range_end - range_begin;
    let mut i = item_count - 1;
    while i >= 0 {
        if range_len == 0 {
            break;
        }
        let slot = i as usize;
        let pair_type = table_index(shape_type_of_first + 13, shape_type_at(slot));
        dispatch(pair_type, slot);
        range_len -= 1;
        i -= 1;
    }
}

/// Factory: creates a new plain data object.
pub fn create_plain_data_object() -> Box<PlainDataObject> {
    Box::new(PlainDataObject)
}

/// Default plain data object body.
pub struct PlainDataObject;

/// Builds sphere geometry for a shape: the radius is the child value
/// at offset 0x10 when a child exists, otherwise the shared default;
/// the scaled radius is the radius times the unit-scale factor cast
/// to float; geometry is created with 10 by 10 segments and flag 0;
/// when creation fails the body returns; otherwise the geometry is
/// applied, named "bhkSphereShape", and handed to the target with
/// flag 1.
pub fn build_sphere_geometry(
    child_radius: Option<f32>,
    default_radius: f32,
    unit_scale: f64,
    create_geometry: impl FnOnce(f32, u32, u32, u32) -> Option<u64>,
    apply_geometry: impl FnOnce(u64),
    assign_name: impl FnOnce(u64, &str),
    submit: impl FnOnce(u64, u32),
) {
    let radius = child_radius.unwrap_or(default_radius);
    let scaled_radius = (radius as f64 * unit_scale) as f32;
    let geometry = match create_geometry(scaled_radius, 10, 10, 0) {
        Some(geometry) => geometry,
        None => return,
    };
    apply_geometry(geometry);
    assign_name(geometry, "bhkSphereShape");
    submit(geometry, 1);
}

/// Builds a shape from an argument: when the argument is present,
/// creates the shape from its word at offset 4, installs it, releases
/// the temporary reference (deleting through the virtual destructor
/// with flag 1 when the count reaches zero and the flags word is
/// nonzero), then finishes with the argument.
pub fn build_shape_from_argument(
    argument: Option<u32>,
    create_shape: impl FnOnce(u32) -> u64,
    install_shape: impl FnOnce(u64),
    release_temp: impl FnOnce(u64),
    finish: impl FnOnce(u32),
) {
    if let Some(argument_word) = argument {
        let shape = create_shape(argument_word);
        install_shape(shape);
        release_temp(shape);
        finish(argument_word);
    }
}

/// Scales sphere fields: resolves the target fields; when present,
/// multiplies the four consecutive float fields starting at offset
/// 0x20 by the scale taken from the second argument's offset 0x10;
/// then runs the trailing base call with both arguments.
pub fn scale_sphere_fields(
    fields: Option<&mut [f32; 4]>,
    scale: f32,
    trailing_call: impl FnOnce(),
) {
    if let Some(fields) = fields {
        fields[0] *= scale;
        fields[1] *= scale;
        fields[2] *= scale;
        fields[3] *= scale;
    }
    trailing_call();
}

/// Factory: creates a new callback object.
pub fn create_callback_object() -> Box<CallbackObject> {
    Box::new(CallbackObject)
}

/// Default callback object body.
pub struct CallbackObject;

/// Saves through the wrapped save body, then, when the endian byte at
/// offset 0x1e5 is not 1 and a record is returned, swaps its four
/// 32-bit words at indices 4, 5, 6 and 7.
pub fn save_wrapped_then_swap_four_words<'a>(
    save_wrapped: impl FnOnce(),
    endian_byte: u8,
    get_record: impl FnOnce() -> Option<&'a mut [u32]>,
) {
    save_wrapped();
    if endian_byte != 1 {
        if let Some(record) = get_record() {
            record[4] = swap_bytes_u32(record[4]);
            record[5] = swap_bytes_u32(record[5]);
            record[6] = swap_bytes_u32(record[6]);
            record[7] = swap_bytes_u32(record[7]);
        }
    }
}

/// Swaps the same four record words before and after the wrapped save
/// body, each time only when the endian byte at offset 0x1e4 is not 1.
/// The record accessor uses the callback form: it is called once per
/// swap and, when a record is present, passes the record to the
/// supplied swap closure, because a shared getter closure cannot
/// hand out two successive exclusive borrows of the same caller
/// buffer.
pub fn swap_save_swap_four_words(
    endian_byte: u8,
    mut with_record: impl FnMut(&mut dyn FnMut(&mut [u32])),
    save_wrapped: impl FnOnce(),
) {
    let mut swap_words = |record: &mut [u32]| {
        record[4] = swap_bytes_u32(record[4]);
        record[5] = swap_bytes_u32(record[5]);
        record[6] = swap_bytes_u32(record[6]);
        record[7] = swap_bytes_u32(record[7]);
    };
    if endian_byte != 1 {
        with_record(&mut swap_words);
    }
    save_wrapped();
    if endian_byte != 1 {
        with_record(&mut swap_words);
    }
}

/// Global counter incremented by the rigid-body wrapper constructor.
pub static mut RIGID_BODY_WRAPPER_COUNT: u32 = 0;

/// Constructs a rigid-body wrapper from a source body: increments the
/// global counter, retains the source Havok object, resolves the
/// collision shape through the collidable and takes its user-data
/// wrapper (retaining it when present), clears the source Havok
/// object, installs the object on the wrapper, releases the wrapper
/// reference and removes the object reference, in that order.
pub fn construct_rigid_body_wrapper(
    retain_object: impl FnOnce(),
    shape_wrapper: Option<u64>,
    retain_wrapper: impl FnOnce(u64),
    clear_source_object: impl FnOnce(),
    install_object: impl FnOnce(),
    release_wrapper: impl FnOnce(Option<u64>),
    remove_object_reference: impl FnOnce(),
) {
    unsafe {
        RIGID_BODY_WRAPPER_COUNT += 1;
    }
    retain_object();
    if let Some(wrapper) = shape_wrapper {
        retain_wrapper(wrapper);
    }
    clear_source_object();
    install_object();
    release_wrapper(shape_wrapper);
    remove_object_reference();
}

/// Placement-constructs the 0x50-byte singleton helper object in the
/// shared allocator storage; the four pointer arguments are unused.
pub fn construct_singleton_helper() -> [u64; 10] {
    [0; 10]
}

/// Initializes a task record: clears the word at offset 0x1c, runs the
/// helper initialization with the integer argument, stores the target
/// at offset 0x18, and when a target exists resolves its owner (the
/// pointer at target offset 0x424) and runs the secondary helper with
/// the owner's query result (or 0 when there is no owner) and 0.
pub fn initialize_task_record(
    record: &mut [u32; 8],
    argument: i32,
    target: Option<u64>,
    target_owner_query: Option<i32>,
    helper_init: impl FnOnce(i32),
    secondary_helper: impl FnOnce(Option<i32>, i32),
) {
    record[7] = 0;
    helper_init(argument);
    record[6] = target.unwrap_or(0) as u32;
    if target.is_some() {
        secondary_helper(target_owner_query, 0);
    }
}
