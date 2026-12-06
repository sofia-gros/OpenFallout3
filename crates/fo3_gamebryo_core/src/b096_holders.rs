//! Bundle B096, part 6: held accessor rows, factory rows,
//! reference-count helpers and small constructors of the
//! 0x00CA staging block.
//!
//! The four HELD accessor rows (lines 288-291) are drafted
//! because their traces are pure field/address computations
//! with no unmodelled value; see the lane STATUS for the
//! reasoning. Allocation rows return the seam allocator's
//! result, mirroring the original's `new` expressions.

use std::ptr;

use crate::b096_entries::RefCounted;

// ---------------------------------------------------------------------------
// Line 288 (HELD, drafted): field address at +0x74 (VA 0091dd50).
// ---------------------------------------------------------------------------

/// Returns the address of the int field at offset 0x74.
pub unsafe fn field_0x74_ref(this: *mut u8) -> *mut i32 {
    unsafe { this.add(0x74) as *mut i32 }
}

// ---------------------------------------------------------------------------
// Line 289 (HELD, drafted): this + 16 as char pointer (VA 0091dda0).
// ---------------------------------------------------------------------------

/// Returns `this + 16` as a byte pointer.
pub unsafe fn this_plus_16(this: *mut u8) -> *mut u8 {
    unsafe { this.add(16) }
}

// ---------------------------------------------------------------------------
// Lines 290 / 291 (HELD, drafted): word at 0x30 (VA 0091ddd0 / 0091dde0).
// ---------------------------------------------------------------------------

/// Owner with the returned word at 0x30.
#[repr(C)]
pub struct Word30Owner {
    pub _pad_0x00: [u8; 0x30],
    pub word_0x30: usize,
}

/// Line 290: returns the pointer word at 0x30.
pub unsafe fn get_word30_ptr(this: *const Word30Owner) -> *mut u8 {
    unsafe { (*this).word_0x30 as *mut u8 }
}

/// Line 291: returns the int word at 0x30.
pub unsafe fn get_word30_int(this: *const Word30Owner) -> i32 {
    unsafe { (*this).word_0x30 as i32 }
}

// ---------------------------------------------------------------------------
// Line 292: pack bytes big-endian style (VA 00921850).
// ---------------------------------------------------------------------------

/// Packs the bytes in the trace's exact arithmetic order:
/// start from d, then shift-and-add a, b, c.
pub fn pack_bytes_big_endian(a: u8, b: u8, c: u8, d: u8) -> u32 {
    let mut result: u32 = d as u32;
    result = (result << 8) + a as u32;
    result = (result << 8) + b as u32;
    result = (result << 8) + c as u32;
    result
}

// ---------------------------------------------------------------------------
// Line 294: table value computation (VA 00922550).
// ---------------------------------------------------------------------------

/// Owner of line 294: words at 0x10, 0x60, 0x64, 0x68.
#[repr(C)]
pub struct TableValueOwner {
    pub _pad_0x00: [u8; 0x10],
    pub f_0x10: f32,
    pub _pad_0x14: [u8; 0x4c],
    pub table_0x60: *const f32,
    pub i_0x64: i32,
    pub f_0x68: f32,
}

/// Computes `table[2 + ((i64 - p3) * f10 + p2) * 3] + f68`
/// with the trace's exact intermediate order.
pub unsafe fn get_table_value(this: *const TableValueOwner, p2: i32, p3: i32) -> f32 {
    unsafe {
        let v64 = (*this).i_0x64;
        let v10 = (*this).f_0x10;
        let diff = v64 - p3;
        let product = (diff as f32) * v10;
        let index = product + (p2 as f32);
        let table = (*this).table_0x60;
        let val = *table.add(2 + (index as i32 * 3) as usize);
        val + (*this).f_0x68
    }
}

// ---------------------------------------------------------------------------
// Line 295: bounds from elements (VA 00922580).
// ---------------------------------------------------------------------------

/// Element with the compared word `ez`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BoundElem {
    pub ez: f32,
}

/// Owner of line 295: element pointer at 0x30, extents at
/// 0x10/0x14, base at 0x34, results at 0x18/0x1c.
#[repr(C)]
pub struct BoundsOwner {
    pub _pad_0x00: [u8; 0x10],
    pub count_0x10: i32,
    pub count_0x14: i32,
    pub min_0x18: f32,
    pub max_0x1c: f32,
    pub _pad_0x20: [u8; 0x10],
    pub first_0x30: *const BoundElem,
    pub base_0x34: f32,
}

/// Walks the element grid row-major, tracking the running
/// minimum in `a` (replaced when not less) and maximum in
/// `b` (replaced when not greater), both seeded from the
/// first element's word; stores base+b at 0x1c and base+a at
/// 0x18, in that order.
pub unsafe fn update_bounds_from_elements(this: *mut BoundsOwner) {
    unsafe {
        let mut p = (*this).first_0x30;
        if !p.is_null() {
            let mut a = (*p).ez;
            let mut b = (*p).ez;
            let mut i: i32 = 0;
            while i < (*this).count_0x10 {
                let mut j: i32 = 0;
                while j < (*this).count_0x14 {
                    let c = (*p).ez;
                    if !(a < c) {
                        a = c;
                    }
                    if !(b > c) {
                        b = c;
                    }
                    p = p.add(1);
                    j += 1;
                }
                i += 1;
            }
            (*this).max_0x1c = (*this).base_0x34 + b;
            (*this).min_0x18 = (*this).base_0x34 + a;
        }
    }
}

// ---------------------------------------------------------------------------
// Line 305: stream forward through resolved object (VA 0092ab00).
// ---------------------------------------------------------------------------

/// Owner whose word at 0x08 resolves through the accessor
/// seam (the line 290 body).
#[repr(C)]
pub struct StreamForwardOwner {
    pub _pad_0x00: [u8; 0x08],
    pub inner_0x08: *mut u8,
}

/// When this and the inner word are non-null, resolves the
/// object; when the resolved pointer and the object word at
/// its +0x0c are non-null, calls the object's slot-21 entry
/// with the stream.
pub unsafe fn stream_forward_resolved(
    this: *const StreamForwardOwner,
    stream: *mut u8,
    resolve: fn(*mut u8) -> *mut u8,
    slot21: fn(*mut u8, *mut u8),
) {
    unsafe {
        if !this.is_null() && !(*this).inner_0x08.is_null() {
            let resolved = resolve((*this).inner_0x08);
            if !resolved.is_null() {
                let object = *(resolved.add(0x0c) as *const *mut u8);
                if !object.is_null() {
                    slot21(object, stream);
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Line 306: node value to argument (VA 0092ab40).
// ---------------------------------------------------------------------------

/// Owner of line 306.
#[repr(C)]
pub struct NodeValueOwner {
    pub _pad_0x00: [u8; 0x08],
    pub inner_0x08: *mut u8,
}

/// Resolves the node (null when this or the inner word is
/// null), passes its word at 0x0c (or 0) to the argument's
/// slot-0x0c seam, then runs the save call.
pub unsafe fn node_value_to_arg(
    this: *const NodeValueOwner,
    arg: *mut u8,
    resolve: fn(*mut u8) -> *mut u8,
    arg_v0c: fn(*mut u8, u32),
    save: fn(*mut u8),
) {
    unsafe {
        let mut node: *mut u8 = ptr::null_mut();
        if !this.is_null() && !(*this).inner_0x08.is_null() {
            node = resolve((*this).inner_0x08);
        }
        let value = if node.is_null() {
            0
        } else {
            *(node.add(0x0c) as *const u32)
        };
        arg_v0c(arg, value);
        save(arg);
    }
}

// ---------------------------------------------------------------------------
// Line 308: result value (VA 0092ac20).
// ---------------------------------------------------------------------------

/// Returns the result object's word at 0x08, or 0 when any
/// link in the chain is null.
pub unsafe fn get_result_value(
    this: *const NodeValueOwner,
    resolve: fn(*mut u8) -> *mut u8,
) -> i32 {
    unsafe {
        let mut value: i32 = 0;
        if !this.is_null() && !(*this).inner_0x08.is_null() {
            let result = resolve((*this).inner_0x08);
            if !result.is_null() {
                value = *(result.add(0x08) as *const i32);
            }
        }
        value
    }
}

// ---------------------------------------------------------------------------
// Line 307: shape reference add/remove (VA 0092ab80).
// ---------------------------------------------------------------------------

/// Shape with the reference counter.
#[repr(C)]
pub struct RefShape {
    pub ref_count: i32,
}

/// Holder: the shape pointer.
#[repr(C)]
pub struct ShapeHolder {
    pub shape: *mut RefShape,
}

/// Havok object: user data word.
#[repr(C)]
pub struct HavokObject {
    pub user_data: *mut u8,
    pub holder_source: *mut u8,
}

/// Adds or removes a shape reference following the trace:
/// the add path increments when holder and shape exist; the
/// remove path decrements and destroys through slot 1 at
/// zero. The object's user data is then set to `this` or 0,
/// and the base update call runs last.
pub unsafe fn shape_ref_update(
    this: *mut u8,
    add: bool,
    get_object: fn(*mut u8) -> *mut HavokObject,
    resolve_holder: fn(*mut u8) -> *mut ShapeHolder,
    destroy_shape: fn(*mut RefShape),
    base_update: fn(*mut u8, bool),
) {
    unsafe {
        let object = get_object(this);
        if add {
            let havok = get_object(this);
            if !havok.is_null() {
                let holder = resolve_holder((*havok).holder_source);
                if !holder.is_null() && !(*holder).shape.is_null() {
                    (*(*holder).shape).ref_count += 1;
                }
            }
        } else {
            let havok = get_object(this);
            if !havok.is_null() {
                let holder = resolve_holder((*havok).holder_source);
                if !holder.is_null() {
                    let shape = (*holder).shape;
                    if !shape.is_null() {
                        (*shape).ref_count -= 1;
                        if (*shape).ref_count == 0 {
                            destroy_shape(shape);
                        }
                    }
                }
            }
        }
        if !object.is_null() {
            (*object).user_data = if add { this } else { ptr::null_mut() };
        }
        base_update(this, add);
    }
}

// ---------------------------------------------------------------------------
// Line 309: self-recursive virtual body (VA 0092ac40).
// ---------------------------------------------------------------------------

/// The trace body is an unconditional call to itself through
/// the virtual table — a non-terminating body in the
/// original. It is modelled as a single seam dispatch so the
/// draft carries the call shape without embedding an
/// unbounded recursion in the port.
pub unsafe fn self_recursive_virtual(this: *mut u8, dispatch: fn(*mut u8)) {
    dispatch(this);
}

// ---------------------------------------------------------------------------
// Line 310: update active state (VA 0092bf20).
// ---------------------------------------------------------------------------

/// Owner of line 310.
#[repr(C)]
pub struct ActiveState {
    pub _pad_0x00: [u8; 0x08],
    pub flags_0x08: u32,
    pub _pad_0x0c: [u8; 0x0c],
    pub value_0x18: f32,
    pub _pad_0x1c: [u8; 0x04],
    pub current_0x20: f32,
    pub _pad_0x24: [u8; 0x08],
    pub gate_0x2c: u32,
    pub _pad_0x30: [u8; 0x20],
    pub out_0x50: f32,
}

/// Stores the sentinel seam value at 0x50; when active and
/// the gate word is non-zero: computes the difference against
/// the sentinel seam constant (resetting to the sentinel
/// when negative), runs the virtual-41 seam and the follow
/// call, and clears flag bits 0xfff7's complement when the
/// result equals the stored value at 0x18.
pub unsafe fn update_active_state(
    this: *mut ActiveState,
    value: *const f32,
    sentinel: f32,
    zero_constant: f32,
    is_active: fn(*const ActiveState) -> bool,
    v41: fn(*const ActiveState, f32) -> f32,
    follow: fn(*mut ActiveState),
) {
    unsafe {
        (*this).out_0x50 = sentinel;
        if is_active(this) && (*this).gate_0x2c != 0 {
            if (*this).current_0x20 != zero_constant {
                let diff = *value - (*this).current_0x20;
                (*this).out_0x50 = diff;
                if diff < 0.0 {
                    (*this).out_0x50 = sentinel;
                }
            }
            let result = v41(this, *value);
            follow(this);
            if result == (*this).value_0x18 {
                (*this).flags_0x08 &= 0xfff7;
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Lines 250 / 260 / 282 / 285 / 287 / 312 / 325 / 333 / 338:
// allocation factory rows.
// ---------------------------------------------------------------------------

/// Line 250: allocate a packed tri-strips shape.
pub fn create_packed_shape(allocate: fn() -> *mut u8) -> *mut u8 {
    allocate()
}

/// Line 260: allocate a spawned object.
pub fn create_spawned_object(allocate: fn() -> *mut u8) -> *mut u8 {
    allocate()
}

/// Line 282: allocate a constraint object.
pub fn create_constraint_a(allocate: fn() -> *mut u8) -> *mut u8 {
    allocate()
}

/// Line 285: allocate a constraint object (second site).
pub fn create_constraint_b(allocate: fn() -> *mut u8) -> *mut u8 {
    allocate()
}

/// Line 287: allocate a spawned object (size-20 variant).
pub fn create_spawned_object20(allocate: fn() -> *mut u8) -> *mut u8 {
    allocate()
}

/// Line 312: allocate the line-312 object; the trace returns
/// the pointer when non-null and 0 otherwise — the seam
/// result is returned unchanged, which is the same value.
pub fn create_object_c0c0(allocate: fn() -> *mut u8) -> *mut u8 {
    let p = allocate();
    if !p.is_null() {
        return p;
    }
    ptr::null_mut()
}

/// Line 325: allocate a BA2D0 object.
pub fn create_ba2d0_object(allocate: fn() -> *mut u8) -> *mut u8 {
    allocate()
}

/// Line 333: allocate the line-332 class through its factory.
pub fn create_cbc550(allocate: fn() -> *mut u8) -> *mut u8 {
    allocate()
}

/// Line 338: allocate a constraint object (third site).
pub fn create_constraint_c(allocate: fn() -> *mut u8) -> *mut u8 {
    allocate()
}

// ---------------------------------------------------------------------------
// Line 313: critical-section guarded creation (VA 0092c160).
// ---------------------------------------------------------------------------

/// Enters the critical section seam, allocates the object,
/// runs the slot-49 registration with the argument, leaves
/// the section and returns the object.
pub fn guarded_create(
    this: *mut u8,
    arg: i32,
    enter: fn(),
    leave: fn(),
    allocate: fn() -> *mut u8,
    register: fn(*mut u8, *mut u8, i32),
) -> *mut u8 {
    enter();
    let p = allocate();
    register(this, p, arg);
    leave();
    p
}

// ---------------------------------------------------------------------------
// Line 314: conditional endian swap of an object (VA 0092c220).
// ---------------------------------------------------------------------------

/// Runs the prepare call on the object (taken from the
/// argument slot by value in the original); when its flag
/// byte at 0x1e5 is not 1, produces the swapped block through
/// the seam and swaps it when non-null.
pub unsafe fn conditional_swap(
    arg_slot: *mut u8,
    prepare: fn(*mut u8),
    flag_byte: fn(*mut u8) -> u8,
    produce: fn(*mut u8) -> *mut u8,
    swap_all: fn(*mut u8),
) {
    {
        let p = arg_slot;
        prepare(p);
        if flag_byte(p) != 1 {
            let out = produce(arg_slot);
            if !out.is_null() {
                swap_all(out);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Line 315: create shape and apply (VA 0092c440).
// ---------------------------------------------------------------------------

/// Input record of line 315: five constructor arguments.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HingeInput {
    pub source: usize,
    pub start: usize,
    pub end: usize,
    pub near_value: usize,
    pub far_value: usize,
}

/// Returns immediately on null parameters; otherwise creates
/// the shape through the seam with a trailing 0 argument,
/// sets it as the current object, releases it, and applies
/// with the parameters pointer cast to int.
pub unsafe fn create_shape_and_apply(
    this: *mut u8,
    parameters: *mut u8,
    create: fn(usize, usize, usize, usize, usize, i32) -> *mut u8,
    set_object: fn(*mut u8, *mut u8),
    release: fn(*mut u8),
    apply: fn(*mut u8, i32),
) {
    unsafe {
        if parameters.is_null() {
            return;
        }
        let input = *(parameters as *const HingeInput);
        let shape = create(
            input.source,
            input.start,
            input.end,
            input.near_value,
            input.far_value,
            0,
        );
        set_object(this, shape);
        release(shape);
        apply(this, parameters as i32);
    }
}

// ---------------------------------------------------------------------------
// Line 316: string-named constructor (VA 0092c5e0).
// ---------------------------------------------------------------------------

/// Owner of line 316: table word at 0.
#[repr(C)]
pub struct NamedCtor {
    pub vtable: usize,
}

/// Runs the base constructors (seams), stores the table word
/// seam, spawns with `source + 4` (or null) and increments
/// the global counter seam.
pub unsafe fn named_ctor(
    this: *mut NamedCtor,
    source: *const u8,
    table_word: usize,
    spawn_and_attach: fn(*mut NamedCtor, *const u8),
    counter: &mut u32,
) {
    unsafe {
        (*this).vtable = table_word;
        spawn_and_attach(this, if source.is_null() { ptr::null() } else { source.add(4) });
        *counter += 1;
    }
}

// ---------------------------------------------------------------------------
// Line 317: derived constructor (VA 0092c650).
// ---------------------------------------------------------------------------

/// Runs the base constructor seam with the value, stores the
/// table word seam and increments the counter seam.
pub unsafe fn derived_ctor(
    this: *mut NamedCtor,
    value: i32,
    table_word: usize,
    base_ctor: fn(*mut NamedCtor, i32),
    counter: &mut u32,
) {
    unsafe {
        base_ctor(this, value);
        (*this).vtable = table_word;
        *counter += 1;
    }
}

// ---------------------------------------------------------------------------
// Line 318: info constructor (VA 0092c740).
// ---------------------------------------------------------------------------

/// Runs the init seam with the info pointer and increments
/// the class counter seam.
pub fn info_ctor(info: *mut u8, init: fn(*mut u8), counter: &mut u32) {
    init(info);
    *counter += 1;
}

// ---------------------------------------------------------------------------
// Line 321: assign refcounted array from argument (VA 0092cbf0).
// ---------------------------------------------------------------------------

/// Owner of line 321: slot array at 0x10, count at 0x14.
#[repr(C)]
pub struct RefArrayOwner {
    pub _pad_0x00: [u8; 0x10],
    pub slots: *mut *mut RefCounted,
    pub count: u32,
}

/// Runs the base call, then for each slot pulls the next
/// pointer from the argument seam and applies the standard
/// release/assign/add-ref sequence.
pub unsafe fn assign_ref_counted_array(
    this: *mut RefArrayOwner,
    arg: *mut u8,
    base_call: fn(*mut u8),
    next_pointer: fn(*mut u8) -> *mut RefCounted,
    delete_this: fn(*mut RefCounted),
) {
    unsafe {
        base_call(arg);
        let mut i: u32 = 0;
        while i < (*this).count {
            let slot = (*this).slots.add(i as usize);
            let new_ptr = next_pointer(arg);
            let old = *slot;
            if old != new_ptr {
                if !old.is_null() {
                    (*old).count_0x04 -= 1;
                    if (*old).count_0x04 == 0 {
                        delete_this(old);
                    }
                }
                *slot = new_ptr;
                if !new_ptr.is_null() {
                    (*new_ptr).count_0x04 += 1;
                }
            }
            i += 1;
        }
    }
}

// ---------------------------------------------------------------------------
// Line 322: checked fan-out (VA 0092cc70).
// ---------------------------------------------------------------------------

/// Owner of line 322: item array and count.
#[repr(C)]
pub struct CheckedFanout {
    pub items: *const *mut u8,
    pub count: u32,
}

/// When the check seam passes, calls slot-21 on every item;
/// returns the check result either way.
pub unsafe fn checked_fanout(
    this: *const CheckedFanout,
    value: i32,
    check: fn(*const CheckedFanout, i32) -> bool,
    call: fn(*mut u8, i32),
) -> bool {
    unsafe {
        let result = check(this, value);
        if result {
            let count = (*this).count;
            let mut i: u32 = 0;
            while i < count {
                call(*(*this).items.add(i as usize), value);
                i += 1;
            }
        }
        result
    }
}

// ---------------------------------------------------------------------------
// Line 323: link data save (VA 0092ccc0).
// ---------------------------------------------------------------------------

/// Owner of line 323: object pointer array and count.
#[repr(C)]
pub struct LinkSaveOwner {
    pub objects: *const *mut u8,
    pub count: u32,
}

/// Runs the base save, saves the count, then saves a link id
/// for each object in order.
pub unsafe fn link_data_save(
    this: *const LinkSaveOwner,
    stream: *mut u8,
    base_save: fn(*mut u8),
    save_count: fn(*mut u8, u32),
    save_link: fn(*mut u8, *mut u8),
) {
    unsafe {
        base_save(stream);
        let count = (*this).count;
        save_count(stream, count);
        let mut i: u32 = 0;
        while i < count {
            save_link(stream, *(*this).objects.add(i as usize));
            i += 1;
        }
    }
}

// ---------------------------------------------------------------------------
// Line 324: smart-pointer member constructor (VA 0092cd30).
// ---------------------------------------------------------------------------

/// Member smart pointer: the held pointer.
#[repr(C)]
pub struct SmartMember {
    pub p: *mut u8,
}

/// When the member holds a pointer, replaces it with the
/// seam-produced empty value; when the old pointer differs
/// from the sentinel seam value, runs the release-check seam
/// on `p - 8`.
pub unsafe fn smart_member_ctor(
    member: *mut SmartMember,
    sentinel: *mut u8,
    empty_value: fn(i32) -> *mut u8,
    release_check: fn(*mut u8),
) {
    unsafe {
        let p = (*member).p;
        if !p.is_null() {
            (*member).p = empty_value(0);
            if p != sentinel {
                release_check(p.sub(8));
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Lines 327 / 329: named object creation (VA 0092da00 / 0092db30).
// ---------------------------------------------------------------------------

/// Allocates the object through the seam and assigns the
/// fixed-string seam value to it; returns the object. Both
/// trace rows (327 and 329) have this identical body.
pub fn create_named_object(
    allocate: fn() -> *mut u8,
    assign_fixed_string: fn(*mut u8),
) -> *mut u8 {
    let obj = allocate();
    assign_fixed_string(obj);
    obj
}

// ---------------------------------------------------------------------------
// Line 332: multi-stage constructor (VA 0092f490).
// ---------------------------------------------------------------------------

/// State written by the line 332 constructor.
#[repr(C)]
pub struct MultiCtor {
    pub vtable: usize,
    pub word_0x10: u32,
    pub f_0x14: f32,
    pub f_0x18: f32,
    pub f_0x1c: f32,
    pub f_0x20: f32,
    pub vec_0x24: [f32; 3],
    pub vec_0x30: [f32; 3],
    pub word_0x3c: u32,
    pub third_0x04: i32,
}

/// Runs the initialise seam, then stores the three table
/// words in sequence (incrementing the three counter seams
/// at the traced points), zeroes the scalar fields and
/// copies the seam point constants into both vectors.
/// Returns `this`.
pub unsafe fn multi_ctor(
    this: *mut MultiCtor,
    tables: [usize; 3],
    point_a: [f32; 3],
    counters: [&mut u32; 3],
    initialise: fn(*mut MultiCtor),
) -> *mut MultiCtor {
    unsafe {
        initialise(this);
        (*this).vtable = tables[0];
        (*this).third_0x04 = 0;
        *counters[0] += 1;
        (*this).vtable = tables[1];
        *counters[1] += 1;
        (*this).f_0x14 = 0.0;
        (*this).f_0x18 = 0.0;
        (*this).word_0x10 = 0;
        (*this).f_0x1c = 0.0;
        (*this).vtable = tables[2];
        (*this).f_0x20 = 0.0;
        (*this).vec_0x24 = point_a;
        (*this).vec_0x30 = point_a;
        (*this).word_0x3c = 1;
        *counters[2] += 1;
        this
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pack_bytes_matches_trace_order() {
        // result = ((d<<8 | a)<<8 | b)<<8 | c via adds
        assert_eq!(pack_bytes_big_endian(0x1e, 0x82, 0x00, 0x14), 0x141e_8200);
        assert_eq!(pack_bytes_big_endian(0, 0, 0, 0), 0);
        assert_eq!(pack_bytes_big_endian(0xff, 0xff, 0xff, 0xff), 0xffff_ffff);
    }

    #[test]
    fn held_accessors_compute_addresses_and_words() {
        let mut buf = [0u8; 0x80];
        assert_eq!(
            unsafe { field_0x74_ref(buf.as_mut_ptr()) },
            unsafe { buf.as_mut_ptr().add(0x74) } as *mut i32
        );
        assert_eq!(
            unsafe { this_plus_16(buf.as_mut_ptr()) },
            unsafe { buf.as_mut_ptr().add(16) }
        );
        let owner = Word30Owner { _pad_0x00: [0; 0x30], word_0x30: 0x1234 };
        assert_eq!(unsafe { get_word30_int(&owner) }, 0x1234);
        assert_eq!(unsafe { get_word30_ptr(&owner) }, 0x1234 as *mut u8);
    }

    #[test]
    fn bounds_track_min_and_max() {
        let elems = [
            BoundElem { ez: 5.0 },
            BoundElem { ez: 2.0 },
            BoundElem { ez: 9.0 },
            BoundElem { ez: 4.0 },
        ];
        let mut owner = BoundsOwner {
            _pad_0x00: [0; 0x10],
            count_0x10: 2,
            count_0x14: 2,
            min_0x18: 0.0,
            max_0x1c: 0.0,
            _pad_0x20: [0; 0x10],
            first_0x30: elems.as_ptr(),
            base_0x34: 100.0,
        };
        unsafe { update_bounds_from_elements(&mut owner) };
        assert_eq!(owner.min_0x18, 102.0);
        assert_eq!(owner.max_0x1c, 109.0);
    }

    #[test]
    fn table_value_index_math() {
        let table = [0.0f32; 16];
        let mut table = table;
        table[2 + 3] = 7.0; // index 1 -> slot 2 + 1*3 = 5
        let owner = TableValueOwner {
            _pad_0x00: [0; 0x10],
            f_0x10: 1.0,
            _pad_0x14: [0; 0x4c],
            table_0x60: table.as_ptr(),
            i_0x64: 10,
            f_0x68: 0.5,
        };
        // diff = 10-9 = 1; product = 1; index = 1 + 0 = 1
        assert_eq!(unsafe { get_table_value(&owner, 0, 9) }, 7.5);
    }

    #[test]
    fn result_value_null_chain() {
        let owner = NodeValueOwner { _pad_0x00: [0; 8], inner_0x08: ptr::null_mut() };
        assert_eq!(unsafe { get_result_value(&owner, |_| ptr::null_mut()) }, 0);
    }

    #[test]
    fn smart_member_replaces_and_releases() {
        static HIT: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);
        let mut member = SmartMember { p: 0x100 as *mut u8 };
        unsafe {
            smart_member_ctor(
                &mut member,
                0x200 as *mut u8,
                |_| ptr::null_mut(),
                |p| {
                    assert_eq!(p, 0xf8 as *mut u8);
                    HIT.store(1, std::sync::atomic::Ordering::SeqCst);
                },
            )
        };
        assert!(member.p.is_null());
        assert_eq!(HIT.load(std::sync::atomic::Ordering::SeqCst), 1);
    }
}
