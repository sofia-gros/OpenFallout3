//! Miscellaneous single-class destructor cores: the two
//! addon-node destructor variants, the primitive, the ragdoll,
//! the collision mopp holder, the multiple animation sequence,
//! the message handler, the archive, the binary file, the actor
//! mover and the patrol package data.
//!
//! Every body was read from its own bytes. The shared element
//! is the checked reference release (decrement the count word
//! at offset 0x04 of the item through the interlocked decrement
//! entry; only a decrement to zero runs the item's deleting
//! entry, the second word of its table). That helper is used at
//! seven call sites across three bodies; at every site the item
//! pointer is the member pointer itself, except the actor
//! mover's first site, where the item is the member pointer
//! plus 0x14. Each site is pinned by its own tests.

use std::ptr;

/// Signature of a teardown entry called with the object itself
/// or with a member pointer.
pub type ObjectTeardownFn = fn(*mut u8);

/// Signature of a teardown entry called with a member pointer
/// and one extra word argument.
pub type MemberWordFn = fn(*mut u8, u32);

/// Signature of the memory manager's block release entry. It
/// receives the block to release.
pub type MemoryManagerFreeFn = fn(*mut u8);

/// Signature of the interlocked decrement entry. It receives
/// the counter word and returns its value after the decrement.
pub type InterlockedDecrementFn = fn(&mut u32) -> u32;

/// Signature of the deleting entry run on a reference-counted
/// item whose count has reached zero (the second word of the
/// item's table). It receives the item pointer.
pub type ItemDeletingCallFn = fn(*mut u8);

/// Signature of an entry that receives one address word (a
/// global slot address or a registry address).
pub type AddressWordFn = fn(usize);

/// The checked reference release shared by the primitive, the
/// animation sequence loop and the actor mover. The steps run
/// in exactly this order:
///
/// 1. The count word at offset 0x04 of `item` is decremented
///    through the interlocked decrement entry.
/// 2. Only when the decrement returns zero, the item's deleting
///    entry runs on `item`.
fn checked_release(
    item: *mut u8,
    decrement: InterlockedDecrementFn,
    deleting_call: ItemDeletingCallFn,
) {
    // The caller guarantees the item carries its count word at
    // byte offset 4, as every reference-counted item in these
    // bodies does.
    let count_word = unsafe { &mut *(item.add(4) as *mut u32) };
    if decrement(count_word) == 0 {
        deleting_call(item);
    }
}

// ----------------------------------------------------------------
// Addon node (two destructor variants)
// ----------------------------------------------------------------

/// Own class table word of the addon node class.
pub const ADDON_NODE_TABLE_WORD: usize = 0xdc3bcc;

/// Table word of the addon node's form sub-object at offset
/// 0x30.
pub const ADDON_NODE_SUB_TABLE_WORD: usize = 0xdc3ba4;

/// Value stored at offset 0x50 by the second variant: the
/// all-ones word.
pub const ADDON_NODE_VARIANT2_FIELD_0X50: u32 = 0xffff_ffff;

/// Byte stored at offset 0x04 by the second variant.
pub const ADDON_NODE_VARIANT2_BYTE_0X04: u8 = 0x58;

/// The hooks the first addon node destructor variant uses.
pub struct AddonNodeTeardownHooks {
    /// Shared registry hook, run with the object when the TES
    /// singleton is present.
    pub registry_hook: ObjectTeardownFn,
    /// Member hook, run on the sub-object at offset 0x30.
    pub member_hook: ObjectTeardownFn,
    /// TES object base teardown, tail-called last with the
    /// object.
    pub tes_object_base_destroy: ObjectTeardownFn,
}

/// The hooks the second addon node destructor variant uses.
pub struct AddonNodeVariant2TeardownHooks {
    /// TES object family sibling entry, run first with the
    /// object, before any store of this body.
    pub sibling_hook: ObjectTeardownFn,
    /// Member hook, run on the sub-object at offset 0x30.
    pub member_hook: ObjectTeardownFn,
}

/// State of an addon node. The first variant writes only the
/// two table words; the second variant additionally writes the
/// word at offset 0x50, the byte at offset 0x04 and the three
/// words at offsets 0x54, 0x58 and 0x5c.
#[repr(C)]
pub struct AddonNodeState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Byte at offset 0x04; the second variant stores 0x58
    /// here, the first variant never touches it.
    pub byte_0x04: u8,
    /// Bytes neither variant touches (offsets 0x05..0x30).
    pub reserved_0x05: [u8; 43],
    /// Sub-object table word (offset 0x30).
    pub sub_vtable_0x30: usize,
    /// Bytes neither variant touches (offsets 0x34..0x50).
    pub reserved_0x34: [u8; 28],
    /// Word at offset 0x50; the second variant stores the
    /// all-ones word here.
    pub field_0x50: u32,
    /// Word at offset 0x54; the second variant zeroes it.
    pub field_0x54: u32,
    /// Word at offset 0x58; the second variant zeroes it.
    pub field_0x58: u32,
    /// Word at offset 0x5c; the second variant zeroes it.
    pub field_0x5c: u32,
}

impl AddonNodeState {
    /// An empty addon node: no table words and zero fields.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            byte_0x04: 0,
            reserved_0x05: [0; 43],
            sub_vtable_0x30: 0,
            reserved_0x34: [0; 28],
            field_0x50: 0,
            field_0x54: 0,
            field_0x58: 0,
            field_0x5c: 0,
        }
    }
}

/// Teardown for the first addon node destructor variant. The
/// steps run in exactly this order:
///
/// 1. The own table word is stored at offset 0 and the
///    sub-object table word at offset 0x30.
/// 2. When the TES singleton is present, the shared registry
///    hook runs with the object.
/// 3. The member hook runs on the sub-object at offset 0x30.
/// 4. The TES object base teardown is tail-called with the
///    object.
pub fn destroy_addon_node(
    state: &mut AddonNodeState,
    tes_singleton_present: bool,
    hooks: &AddonNodeTeardownHooks,
) {
    let this = state as *mut AddonNodeState as *mut u8;
    state.vtable = ADDON_NODE_TABLE_WORD;
    state.sub_vtable_0x30 = ADDON_NODE_SUB_TABLE_WORD;
    if tes_singleton_present {
        (hooks.registry_hook)(this);
    }
    let member = unsafe { this.add(0x30) };
    (hooks.member_hook)(member);
    (hooks.tes_object_base_destroy)(this);
}

/// Teardown for the second addon node destructor variant. The
/// steps run in exactly this order:
///
/// 1. The TES object family sibling entry runs with the
///    object, before any store of this body.
/// 2. The member hook runs on the sub-object at offset 0x30.
/// 3. The own table word is stored at offset 0 and the
///    sub-object table word at offset 0x30.
/// 4. The all-ones word is stored at offset 0x50, the byte
///    0x58 at offset 0x04, and the words at offsets 0x54, 0x58
///    and 0x5c are zeroed, in that order. There is no base
///    call.
pub fn destroy_addon_node_variant2(
    state: &mut AddonNodeState,
    hooks: &AddonNodeVariant2TeardownHooks,
) {
    let this = state as *mut AddonNodeState as *mut u8;
    (hooks.sibling_hook)(this);
    let member = unsafe { this.add(0x30) };
    (hooks.member_hook)(member);
    state.vtable = ADDON_NODE_TABLE_WORD;
    state.sub_vtable_0x30 = ADDON_NODE_SUB_TABLE_WORD;
    state.field_0x50 = ADDON_NODE_VARIANT2_FIELD_0X50;
    state.byte_0x04 = ADDON_NODE_VARIANT2_BYTE_0X04;
    state.field_0x54 = 0;
    state.field_0x58 = 0;
    state.field_0x5c = 0;
}

// ----------------------------------------------------------------
// Primitive
// ----------------------------------------------------------------

/// Own class table word of the primitive class.
pub const PRIMITIVE_TABLE_WORD: usize = 0xdbf074;

/// The hooks the primitive teardown uses.
pub struct PrimitiveTeardownHooks {
    /// Primitive-shape member hook, run first with the object.
    pub shape_hook: ObjectTeardownFn,
    /// The interlocked decrement entry used by the checked
    /// reference releases.
    pub decrement: InterlockedDecrementFn,
    /// The deleting entry run when a member's count reaches
    /// zero.
    pub deleting_call: ItemDeletingCallFn,
}

/// State of a primitive. The destructor reads the three
/// reference-counted members at offsets 0x24, 0x28 and 0x2c
/// and writes only the table word; the member slots themselves
/// are never written.
#[repr(C)]
pub struct PrimitiveState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Bytes the destructor never touches (offsets 0x04..0x24).
    pub reserved_0x04: [u8; 32],
    /// Reference-counted member (offset 0x24), released last.
    pub member_0x24: *mut u8,
    /// Reference-counted member (offset 0x28), released second.
    pub member_0x28: *mut u8,
    /// Reference-counted member (offset 0x2c), released first.
    pub member_0x2c: *mut u8,
}

impl PrimitiveState {
    /// An empty primitive: no table word and no members.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 32],
            member_0x24: ptr::null_mut(),
            member_0x28: ptr::null_mut(),
            member_0x2c: ptr::null_mut(),
        }
    }
}

/// Teardown for the primitive. The steps run in exactly this
/// order:
///
/// 1. The own table word is stored at offset 0.
/// 2. The primitive-shape member hook runs with the object.
/// 3. The members at offsets 0x2c, 0x28 and 0x24 are released
///    in that order, each with the checked reference release
///    when non-null.
pub fn destroy_primitive(state: &mut PrimitiveState, hooks: &PrimitiveTeardownHooks) {
    let this = state as *mut PrimitiveState as *mut u8;
    state.vtable = PRIMITIVE_TABLE_WORD;
    (hooks.shape_hook)(this);
    let member = state.member_0x2c;
    if !member.is_null() {
        checked_release(member, hooks.decrement, hooks.deleting_call);
    }
    let member = state.member_0x28;
    if !member.is_null() {
        checked_release(member, hooks.decrement, hooks.deleting_call);
    }
    let member = state.member_0x24;
    if !member.is_null() {
        checked_release(member, hooks.decrement, hooks.deleting_call);
    }
}

// ----------------------------------------------------------------
// Ragdoll
// ----------------------------------------------------------------

/// Own class table word of the ragdoll class.
pub const RAGDOLL_TABLE_WORD: usize = 0xde21ec;

/// Table word of the ragdoll's sub-object at offset 0x18.
pub const RAGDOLL_SUB_TABLE_WORD: usize = 0xde21c8;

/// Table word stored into the array member at offset 0x80
/// before its data release.
pub const RAGDOLL_ARRAY_TABLE_WORD: usize = 0xde216c;

/// The hooks the ragdoll teardown uses.
pub struct RagdollTeardownHooks {
    /// First ragdoll-part hook, run with the object.
    pub first_part_hook: ObjectTeardownFn,
    /// Memory manager block release, run on the string buffer
    /// at offset 0x11c when it is non-null.
    pub memory_free: MemoryManagerFreeFn,
    /// Ragdoll-part hook run on the member at offset 0xf4.
    pub part_hook_0xf4: ObjectTeardownFn,
    /// Ragdoll-part hook run on the member at offset 0xd0.
    pub part_hook_0xd0: ObjectTeardownFn,
    /// Ragdoll-part hook run on the member at offset 0x90.
    pub part_hook_0x90: ObjectTeardownFn,
    /// Array data destroy entry, run on the array member at
    /// offset 0x80 with its data pointer when the data pointer
    /// is non-null.
    pub array_destroy: fn(*mut u8, *mut u8),
    /// Shared form-member hook, run on the sub-object at
    /// offset 0x18.
    pub shared_member_hook: ObjectTeardownFn,
    /// TES form base teardown, tail-called last with the
    /// object.
    pub form_base_destroy: ObjectTeardownFn,
}

/// State of a ragdoll. The destructor extent is 0x124 bytes.
#[repr(C)]
pub struct RagdollState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Bytes the destructor never touches (offsets 0x04..0x18).
    pub reserved_0x04: [u8; 20],
    /// Sub-object table word (offset 0x18).
    pub sub_vtable_0x18: usize,
    /// Bytes the destructor never touches (offsets 0x1c..0x80).
    pub reserved_0x1c: [u8; 100],
    /// Array member table word (offset 0x80).
    pub array_vtable_0x80: usize,
    /// Array member data pointer (offset 0x84).
    pub array_data_0x84: *mut u8,
    /// Array member word (offset 0x88).
    pub array_word_0x88: u32,
    /// Array member word (offset 0x8c).
    pub array_word_0x8c: u32,
    /// Bytes the destructor never touches (offsets 0x90..0x11c);
    /// the part hooks receive pointers into this range.
    pub reserved_0x90: [u8; 140],
    /// String buffer pointer (offset 0x11c), released through
    /// the memory manager when non-null, then zeroed.
    pub string_data_0x11c: *mut u8,
    /// String length half-word (offset 0x120), zeroed after the
    /// release step.
    pub string_length_0x120: u16,
    /// String capacity half-word (offset 0x122), zeroed after
    /// the release step, before the length half-word.
    pub string_capacity_0x122: u16,
}

impl RagdollState {
    /// An empty ragdoll: no table words and no members.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 20],
            sub_vtable_0x18: 0,
            reserved_0x1c: [0; 100],
            array_vtable_0x80: 0,
            array_data_0x84: ptr::null_mut(),
            array_word_0x88: 0,
            array_word_0x8c: 0,
            reserved_0x90: [0; 140],
            string_data_0x11c: ptr::null_mut(),
            string_length_0x120: 0,
            string_capacity_0x122: 0,
        }
    }
}

/// Teardown for the ragdoll. The steps run in exactly this
/// order:
///
/// 1. The own table word is stored at offset 0 and the
///    sub-object table word at offset 0x18.
/// 2. The first ragdoll-part hook runs with the object.
/// 3. When the string buffer at offset 0x11c is non-null, it
///    is released through the memory manager. The buffer slot
///    is zeroed, then the capacity half-word at offset 0x122,
///    then the length half-word at offset 0x120 (the two
///    half-word stores run whether or not the buffer was
///    present).
/// 4. The part hooks run on the members at offsets 0xf4, 0xd0
///    and 0x90, in that order.
/// 5. The array table word is stored into the member at
///    offset 0x80. When its data pointer at offset 0x84 is
///    non-null, the array data destroy entry runs on the
///    member with the data pointer, and the member words at
///    offsets 0x84, 0x8c and 0x88 are zeroed in that order.
/// 6. The shared form-member hook runs on the sub-object at
///    offset 0x18.
/// 7. The TES form base teardown is tail-called with the
///    object.
pub fn destroy_ragdoll(state: &mut RagdollState, hooks: &RagdollTeardownHooks) {
    let this = state as *mut RagdollState as *mut u8;
    state.vtable = RAGDOLL_TABLE_WORD;
    state.sub_vtable_0x18 = RAGDOLL_SUB_TABLE_WORD;
    (hooks.first_part_hook)(this);
    let string_data = state.string_data_0x11c;
    if !string_data.is_null() {
        (hooks.memory_free)(string_data);
    }
    state.string_data_0x11c = ptr::null_mut();
    state.string_capacity_0x122 = 0;
    state.string_length_0x120 = 0;
    (hooks.part_hook_0xf4)(unsafe { this.add(0xf4) });
    (hooks.part_hook_0xd0)(unsafe { this.add(0xd0) });
    (hooks.part_hook_0x90)(unsafe { this.add(0x90) });
    state.array_vtable_0x80 = RAGDOLL_ARRAY_TABLE_WORD;
    let array_data = state.array_data_0x84;
    if !array_data.is_null() {
        let member = unsafe { this.add(0x80) };
        (hooks.array_destroy)(member, array_data);
        state.array_data_0x84 = ptr::null_mut();
        state.array_word_0x8c = 0;
        state.array_word_0x88 = 0;
    }
    (hooks.shared_member_hook)(unsafe { this.add(0x18) });
    (hooks.form_base_destroy)(this);
}

// ----------------------------------------------------------------
// Collision mopp holder
// ----------------------------------------------------------------

/// Own class table word of the collision mopp holder class.
pub const CELL_MOPP_TABLE_WORD: usize = 0xde7094;

/// Table word of the holder's sub-object at offset 0x08.
pub const CELL_MOPP_SUB_TABLE_WORD: usize = 0xde7084;

/// Base (reference-object) table word stored at offset 0 at
/// the end of the body.
pub const CELL_MOPP_BASE_TABLE_WORD: usize = 0xdb7764;

/// Address of the shared global reference counter word handed
/// to the interlocked decrement entry at the end of the body.
pub const SHARED_GLOBAL_COUNTER_ADDRESS: usize = 0x108ed80;

/// Deleting-entry word recorded for the mopp vector teardown:
/// the element destructor address the body passes to the
/// vector deleting iterator.
pub const CELL_MOPP_ELEMENT_DESTRUCTOR_WORD: usize = 0x424aa0;

/// Element size the body passes to the vector deleting
/// iterator for the mopp vector.
pub const CELL_MOPP_ELEMENT_SIZE: u32 = 4;

/// Signature of the vector deleting iterator entry. It
/// receives the data pointer, the element size, the element
/// count stored in the word just before the data, and the
/// element destructor word.
pub type VectorDeletingIteratorFn = fn(*mut u8, u32, u32, usize);

/// The hooks the collision mopp holder teardown uses.
pub struct CellMoppTeardownHooks {
    /// Mopp-data hook, run with the object.
    pub mopp_data_hook: ObjectTeardownFn,
    /// Shared hook, run on the sub-object at offset 0x08.
    pub shared_hook: ObjectTeardownFn,
    /// Vector deleting iterator entry for the sub-object's
    /// vector data.
    pub vector_deleting_iterator: VectorDeletingIteratorFn,
    /// Memory manager block release, run on the vector buffer
    /// base (the data pointer minus four).
    pub memory_free: MemoryManagerFreeFn,
    /// Interlocked decrement entry, run last on the shared
    /// global counter address.
    pub global_decrement: AddressWordFn,
}

/// State of a collision mopp holder.
#[repr(C)]
pub struct CellMoppState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Bytes the destructor never touches (offsets 0x04..0x08).
    pub reserved_0x04: [u8; 4],
    /// Sub-object table word (offset 0x08).
    pub sub_vtable_0x08: usize,
    /// Sub-object vector data pointer (offset 0x0c). The word
    /// just before the data holds the element count. The slot
    /// itself is never written.
    pub sub_data_0x0c: *mut u8,
}

impl CellMoppState {
    /// An empty holder: no table words and no vector data.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 4],
            sub_vtable_0x08: 0,
            sub_data_0x0c: ptr::null_mut(),
        }
    }
}

/// Teardown for the collision mopp holder. The steps run in
/// exactly this order:
///
/// 1. The own table word is stored at offset 0.
/// 2. The caller-supplied global mopp counter is decremented
///    by one.
/// 3. The mopp-data hook runs with the object.
/// 4. The shared hook runs on the sub-object at offset 0x08.
/// 5. The sub-object table word is stored at offset 0x08.
/// 6. When the vector data pointer at offset 0x0c is non-null,
///    the vector deleting iterator runs on it with the element
///    size four, the element count stored in the word just
///    before the data, and the element destructor word; then
///    the buffer base (data minus four) is released through
///    the memory manager.
/// 7. The base table word is stored at offset 0.
/// 8. The interlocked decrement entry runs on the shared
///    global counter address.
pub fn destroy_cell_mopp(
    state: &mut CellMoppState,
    global_counter: &mut u32,
    hooks: &CellMoppTeardownHooks,
) {
    let this = state as *mut CellMoppState as *mut u8;
    state.vtable = CELL_MOPP_TABLE_WORD;
    *global_counter = global_counter.wrapping_sub(1);
    (hooks.mopp_data_hook)(this);
    (hooks.shared_hook)(unsafe { this.add(0x08) });
    state.sub_vtable_0x08 = CELL_MOPP_SUB_TABLE_WORD;
    let data = state.sub_data_0x0c;
    if !data.is_null() {
        // The caller guarantees the word just before the data
        // holds the element count, as the body reads it there.
        let count = unsafe { *(data.sub(4) as *const u32) };
        (hooks.vector_deleting_iterator)(
            data,
            CELL_MOPP_ELEMENT_SIZE,
            count,
            CELL_MOPP_ELEMENT_DESTRUCTOR_WORD,
        );
        (hooks.memory_free)(unsafe { data.sub(4) });
    }
    state.vtable = CELL_MOPP_BASE_TABLE_WORD;
    (hooks.global_decrement)(SHARED_GLOBAL_COUNTER_ADDRESS);
}

// ----------------------------------------------------------------
// Multiple animation sequence
// ----------------------------------------------------------------

/// Own class table word of the multiple animation sequence
/// class.
pub const ANIM_SEQUENCE_MULTIPLE_TABLE_WORD: usize = 0xdbe448;

/// Base (listener) table word stored at offset 0 at the end
/// of the body.
pub const ANIM_SEQUENCE_MULTIPLE_BASE_TABLE_WORD: usize = 0xdbdfe0;

/// Size of the local name buffer the body copies each
/// element's name into.
pub const ANIM_SEQUENCE_NAME_BUFFER_SIZE: u32 = 0x104;

/// Signature of the name copy entry. It receives the local
/// buffer, the buffer size and the source name pointer.
pub type NameCopyFn = fn(*mut u8, u32, *const u8);

/// Signature of the per-element sequence hook. It receives the
/// animation registry value, the flag word one, and the local
/// name buffer.
pub type SequenceElementFn = fn(usize, u32, *mut u8);

/// One node of the sequence list. The body reads the next
/// pointer at offset 0 and the target pointer at offset 0x08.
#[repr(C)]
pub struct AnimSequenceNode {
    /// Next node (offset 0); null ends the walk.
    pub next_0x00: *mut AnimSequenceNode,
    /// Bytes the body never touches (offsets 0x04..0x08).
    pub reserved_0x04: [u8; 4],
    /// Reference-counted target (offset 0x08).
    pub target_0x08: *mut AnimSequenceTarget,
}

/// A reference-counted sequence target. The body reads the
/// count word at offset 0x04 and the name pointer at offset
/// 0x08.
#[repr(C)]
pub struct AnimSequenceTarget {
    /// Table word (offset 0); the body never reads it directly.
    pub vtable: u32,
    /// Reference count word (offset 0x04).
    pub ref_count_0x04: u32,
    /// Name pointer (offset 0x08), copied into the local buffer
    /// before the release.
    pub name_0x08: *const u8,
}

/// The list slot the sequence object points at: its first word
/// holds the head node.
#[repr(C)]
pub struct AnimSequenceListSlot {
    /// Head node (offset 0 of the slot).
    pub head_0x00: *mut AnimSequenceNode,
}

/// The hooks the multiple animation sequence teardown uses.
pub struct AnimSequenceMultipleTeardownHooks {
    /// Name copy entry, run per element into the local buffer.
    pub name_copy: NameCopyFn,
    /// The interlocked decrement entry used by the checked
    /// reference release of each element target.
    pub decrement: InterlockedDecrementFn,
    /// The deleting entry run when a target's count reaches
    /// zero.
    pub deleting_call: ItemDeletingCallFn,
    /// Per-element sequence hook, run after each release with
    /// the registry value, flag one and the local buffer.
    pub sequence_element: SequenceElementFn,
    /// Listener base teardown, run on the list pointer when it
    /// is non-null, before its release.
    pub listener_base_destroy: ObjectTeardownFn,
    /// Memory manager block release, run on the list pointer
    /// after the listener base teardown.
    pub memory_free: MemoryManagerFreeFn,
}

/// State of a multiple animation sequence.
#[repr(C)]
pub struct AnimSequenceMultipleState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// List slot pointer (offset 0x04). The slot itself is
    /// never written; the pointer is later handed to the
    /// listener base teardown and the memory manager.
    pub list_0x04: *mut AnimSequenceListSlot,
}

impl AnimSequenceMultipleState {
    /// An empty sequence: no table word and no list.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            list_0x04: ptr::null_mut(),
        }
    }
}

/// Teardown for the multiple animation sequence. The steps run
/// in exactly this order:
///
/// 1. The own table word is stored at offset 0.
/// 2. When the list pointer at offset 0x04 is non-null, the
///    body walks the node list from the head stored in the
///    slot. For each node, in list order: the target's name
///    pointer (target offset 0x08) is copied into a fresh
///    local buffer of size 0x104, the target is released with
///    the checked reference release, and the per-element
///    sequence hook runs with the caller-supplied registry
///    value, the flag one and the local buffer. The walk
///    advances through the next pointer at node offset 0 and
///    stops at a null node.
/// 3. When the list pointer is non-null (whether or not the
///    walk ran), the listener base teardown runs on the list
///    pointer and the list pointer is released through the
///    memory manager.
/// 4. The base table word is stored at offset 0.
pub fn destroy_anim_sequence_multiple(
    state: &mut AnimSequenceMultipleState,
    anim_registry: usize,
    hooks: &AnimSequenceMultipleTeardownHooks,
) {
    state.vtable = ANIM_SEQUENCE_MULTIPLE_TABLE_WORD;
    let list = state.list_0x04;
    if !list.is_null() {
        // The caller guarantees the slot holds the head node
        // pointer as its first word.
        let mut node = unsafe { (*list).head_0x00 };
        while !node.is_null() {
            let target = unsafe { (*node).target_0x08 };
            let name = unsafe { (*target).name_0x08 };
            let mut buffer = [0u8; 0x104];
            (hooks.name_copy)(buffer.as_mut_ptr(), ANIM_SEQUENCE_NAME_BUFFER_SIZE, name);
            checked_release(
                target as *mut u8,
                hooks.decrement,
                hooks.deleting_call,
            );
            (hooks.sequence_element)(anim_registry, 1, buffer.as_mut_ptr());
            node = unsafe { (*node).next_0x00 };
        }
    }
    if !list.is_null() {
        (hooks.listener_base_destroy)(list as *mut u8);
        (hooks.memory_free)(list as *mut u8);
    }
    state.vtable = ANIM_SEQUENCE_MULTIPLE_BASE_TABLE_WORD;
}

// ----------------------------------------------------------------
// Message handler
// ----------------------------------------------------------------

/// Own class table word of the message handler class.
pub const MESSAGE_HANDLER_TABLE_WORD: usize = 0xe89930;

/// Address of the message registry the body looks the handler
/// up in and unregisters it from.
pub const MESSAGE_REGISTRY_ADDRESS: usize = 0x116d5a0;

/// First result word value that, together with a zero return
/// and a zero second word, makes the body unregister.
pub const MESSAGE_LOOKUP_MATCH_WORD: u32 = 0x46;

/// The two result words the registry lookup writes.
#[repr(C)]
pub struct MessageLookupResult {
    /// First result word (offset 0 of the result).
    pub word_0x00: u32,
    /// Second result word (offset 0x04 of the result).
    pub word_0x04: u32,
}

impl MessageLookupResult {
    /// A zeroed result.
    pub const fn new() -> Self {
        Self {
            word_0x00: 0,
            word_0x04: 0,
        }
    }
}

/// Signature of the registry lookup entry. It receives the
/// result block and the registry address, and returns a status
/// word.
pub type MessageLookupFn = fn(&mut MessageLookupResult, usize) -> u32;

/// The hooks the message handler teardown uses.
pub struct MessageHandlerTeardownHooks {
    /// Registry lookup entry.
    pub lookup: MessageLookupFn,
    /// Registry unregister entry, run with the registry address
    /// when the lookup matches.
    pub unregister: AddressWordFn,
    /// Critical-section delete entry, tail-called last with the
    /// object.
    pub critical_section_delete: ObjectTeardownFn,
}

/// State of a message handler. The destructor writes only the
/// table word.
#[repr(C)]
pub struct MessageHandlerState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Bytes the destructor never touches (offsets 0x04..0x24).
    pub reserved_0x04: [u8; 32],
}

impl MessageHandlerState {
    /// An empty handler: no table word.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 32],
        }
    }
}

/// Teardown for the message handler. The steps run in exactly
/// this order:
///
/// 1. The own table word is stored at offset 0.
/// 2. The registry lookup runs with a fresh result block and
///    the registry address. When it returns zero and the first
///    result word is 0x46 and the second result word equals
///    the return value (zero), the unregister entry runs with
///    the registry address.
/// 3. When the caller-supplied current-handler global equals
///    this object, the global is cleared to zero.
/// 4. The critical-section delete entry is tail-called with
///    the object.
pub fn destroy_message_handler(
    state: &mut MessageHandlerState,
    current_handler_global: &mut usize,
    hooks: &MessageHandlerTeardownHooks,
) {
    let this = state as *mut MessageHandlerState as *mut u8;
    state.vtable = MESSAGE_HANDLER_TABLE_WORD;
    let mut result = MessageLookupResult::new();
    let status = (hooks.lookup)(&mut result, MESSAGE_REGISTRY_ADDRESS);
    if status == 0 && result.word_0x00 == MESSAGE_LOOKUP_MATCH_WORD && result.word_0x04 == status {
        (hooks.unregister)(MESSAGE_REGISTRY_ADDRESS);
    }
    if *current_handler_global == this as usize {
        *current_handler_global = 0;
    }
    (hooks.critical_section_delete)(this);
}

// ----------------------------------------------------------------
// Archive
// ----------------------------------------------------------------

/// Own class table word of the archive class.
pub const ARCHIVE_TABLE_WORD: usize = 0xea8264;

/// Table word of the archive's sub-object at offset 0x158.
pub const ARCHIVE_SUB_TABLE_WORD: usize = 0xea8258;

/// Base (reference-object) table word stored into the
/// sub-object at offset 0x158 before the final steps.
pub const ARCHIVE_SUB_BASE_TABLE_WORD: usize = 0xdb7764;

/// Signature of the critical-section delete entry. It receives
/// the critical-section member pointer.
pub type CriticalSectionDeleteFn = fn(*mut u8);

/// The hooks the archive teardown uses.
pub struct ArchiveTeardownHooks {
    /// First archive-member hook, run with the object.
    pub member_hook_a: ObjectTeardownFn,
    /// Second archive-member hook, run with the object and the
    /// word argument zero.
    pub member_hook_b: MemberWordFn,
    /// Third archive-member hook, run with the object.
    pub member_hook_c: ObjectTeardownFn,
    /// Critical-section delete entry, run on the member at
    /// offset 0x19c.
    pub critical_section_delete: CriticalSectionDeleteFn,
    /// Interlocked decrement entry, run on the shared global
    /// counter address after the sub-object table reset.
    pub global_decrement: AddressWordFn,
    /// File base teardown, tail-called last with the object.
    pub file_base_destroy: ObjectTeardownFn,
}

/// State of an archive. The destructor extent is 0x1a0 bytes.
#[repr(C)]
pub struct ArchiveState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Bytes the destructor never touches (offsets 0x04..0x158).
    pub reserved_0x04: [u8; 340],
    /// Sub-object table word (offset 0x158).
    pub sub_vtable_0x158: usize,
    /// Bytes the destructor never touches (offsets 0x15c..0x19c);
    /// the critical-section member sits at offset 0x19c.
    pub reserved_0x15c: [u8; 64],
}

impl ArchiveState {
    /// An empty archive: no table words.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 340],
            sub_vtable_0x158: 0,
            reserved_0x15c: [0; 64],
        }
    }
}

/// Teardown for the archive. The steps run in exactly this
/// order:
///
/// 1. The own table word is stored at offset 0 and the
///    sub-object table word at offset 0x158.
/// 2. The first archive-member hook runs with the object.
/// 3. The second archive-member hook runs with the object and
///    the word argument zero.
/// 4. The third archive-member hook runs with the object.
/// 5. The critical-section delete entry runs on the member at
///    offset 0x19c.
/// 6. The base table word is stored into the sub-object at
///    offset 0x158.
/// 7. The interlocked decrement entry runs on the shared
///    global counter address.
/// 8. The file base teardown is tail-called with the object.
pub fn destroy_archive(state: &mut ArchiveState, hooks: &ArchiveTeardownHooks) {
    let this = state as *mut ArchiveState as *mut u8;
    state.vtable = ARCHIVE_TABLE_WORD;
    state.sub_vtable_0x158 = ARCHIVE_SUB_TABLE_WORD;
    (hooks.member_hook_a)(this);
    (hooks.member_hook_b)(this, 0);
    (hooks.member_hook_c)(this);
    (hooks.critical_section_delete)(unsafe { this.add(0x19c) });
    state.sub_vtable_0x158 = ARCHIVE_SUB_BASE_TABLE_WORD;
    (hooks.global_decrement)(SHARED_GLOBAL_COUNTER_ADDRESS);
    (hooks.file_base_destroy)(this);
}

// ----------------------------------------------------------------
// Binary file
// ----------------------------------------------------------------

/// Own class table word of the binary file class.
pub const FUT_BINARY_FILE_TABLE_WORD: usize = 0xea90d4;

/// Capacity word value at or above which a string buffer is
/// heap-held and must be released.
pub const FUT_BINARY_FILE_HEAP_CAPACITY: u32 = 0x10;

/// Capacity word stored after a string teardown: the
/// small-string capacity the empty state reports.
pub const FUT_BINARY_FILE_EMPTY_CAPACITY: u32 = 0x0f;

/// The hooks the binary file teardown uses.
pub struct FutBinaryFileTeardownHooks {
    /// File base teardown, run first with the object, right
    /// after the table store.
    pub file_base_destroy: ObjectTeardownFn,
    /// Memory manager block release, run on a string buffer
    /// pointer when its capacity gate passes.
    pub memory_free: MemoryManagerFreeFn,
}

/// State of a binary file. It carries two string members: the
/// first at offset 0x24 (length at 0x34, capacity at 0x38) and
/// the second at offset 0x08 (length at 0x18, capacity at
/// 0x1c).
#[repr(C)]
pub struct FutBinaryFileState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Bytes the destructor never touches (offsets 0x04..0x08).
    pub reserved_0x04: [u8; 4],
    /// Second string buffer pointer (offset 0x08); its lowest
    /// byte is zeroed at the end of its teardown.
    pub string2_data_0x08: *mut u8,
    /// Bytes the destructor never touches (offsets 0x0c..0x18).
    pub reserved_0x0c: [u8; 12],
    /// Second string length word (offset 0x18).
    pub string2_length_0x18: u32,
    /// Second string capacity word (offset 0x1c).
    pub string2_capacity_0x1c: u32,
    /// Bytes the destructor never touches (offsets 0x20..0x24).
    pub reserved_0x20: [u8; 4],
    /// First string buffer pointer (offset 0x24); its lowest
    /// byte is zeroed at the end of its teardown.
    pub string1_data_0x24: *mut u8,
    /// Bytes the destructor never touches (offsets 0x28..0x34).
    pub reserved_0x28: [u8; 12],
    /// First string length word (offset 0x34).
    pub string1_length_0x34: u32,
    /// First string capacity word (offset 0x38).
    pub string1_capacity_0x38: u32,
}

impl FutBinaryFileState {
    /// An empty binary file: no table word and empty strings.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 4],
            string2_data_0x08: ptr::null_mut(),
            reserved_0x0c: [0; 12],
            string2_length_0x18: 0,
            string2_capacity_0x1c: 0,
            reserved_0x20: [0; 4],
            string1_data_0x24: ptr::null_mut(),
            reserved_0x28: [0; 12],
            string1_length_0x34: 0,
            string1_capacity_0x38: 0,
        }
    }
}

/// One string teardown of the binary file body: when the
/// capacity is at least 0x10 the buffer is released through
/// the memory manager, then the capacity is stored as 0x0f,
/// the length is zeroed, and the lowest byte of the buffer
/// pointer slot is zeroed, in that order.
fn destroy_fut_string(
    data: &mut *mut u8,
    length: &mut u32,
    capacity: &mut u32,
    memory_free: MemoryManagerFreeFn,
) {
    if *capacity >= FUT_BINARY_FILE_HEAP_CAPACITY {
        memory_free(*data);
    }
    *capacity = FUT_BINARY_FILE_EMPTY_CAPACITY;
    *length = 0;
    // The body zeroes the single lowest byte of the data
    // pointer slot, not the whole slot.
    let slot_low_byte = ptr::addr_of_mut!(*data) as *mut u8;
    unsafe {
        ptr::write(slot_low_byte, 0);
    }
}

/// Teardown for the binary file. The steps run in exactly
/// this order:
///
/// 1. The own table word is stored at offset 0.
/// 2. The file base teardown runs with the object.
/// 3. The first string (offsets 0x24/0x34/0x38) is torn down:
///    its buffer is released when its capacity is at least
///    0x10, then capacity 0x0f, length zero and the lowest
///    byte of the buffer slot zero are stored.
/// 4. The second string (offsets 0x08/0x18/0x1c) is torn down
///    the same way.
pub fn destroy_fut_binary_file(
    state: &mut FutBinaryFileState,
    hooks: &FutBinaryFileTeardownHooks,
) {
    let this = state as *mut FutBinaryFileState as *mut u8;
    state.vtable = FUT_BINARY_FILE_TABLE_WORD;
    (hooks.file_base_destroy)(this);
    destroy_fut_string(
        &mut state.string1_data_0x24,
        &mut state.string1_length_0x34,
        &mut state.string1_capacity_0x38,
        hooks.memory_free,
    );
    destroy_fut_string(
        &mut state.string2_data_0x08,
        &mut state.string2_length_0x18,
        &mut state.string2_capacity_0x1c,
        hooks.memory_free,
    );
}

// ----------------------------------------------------------------
// Actor mover
// ----------------------------------------------------------------

/// Own class table word of the actor mover class.
pub const ACTOR_MOVER_TABLE_WORD: usize = 0xe1e764;

/// Table word of the mover's sub-object at offset 0x44 (the
/// shared package-data table word).
pub const ACTOR_MOVER_SUB_TABLE_WORD: usize = 0xdc4dc0;

/// Offset added to the first member pointer to form the item
/// pointer of its checked reference release.
pub const ACTOR_MOVER_FIRST_MEMBER_ITEM_OFFSET: usize = 0x14;

/// The hooks the actor mover teardown uses.
pub struct ActorMoverTeardownHooks {
    /// Mover member hook, run first with the object.
    pub mover_member_hook: ObjectTeardownFn,
    /// The interlocked decrement entry used by the checked
    /// reference releases.
    pub decrement: InterlockedDecrementFn,
    /// The deleting entry run when a member's count reaches
    /// zero.
    pub deleting_call: ItemDeletingCallFn,
}

/// State of an actor mover.
#[repr(C)]
pub struct ActorMoverState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Bytes the destructor never touches (offsets 0x04..0x1c).
    pub reserved_0x04: [u8; 24],
    /// Reference-counted member (offset 0x1c), released last,
    /// with the member pointer itself as the item.
    pub member_0x1c: *mut u8,
    /// Reference-counted member (offset 0x20), released second,
    /// with the member pointer itself as the item.
    pub member_0x20: *mut u8,
    /// Bytes the destructor never touches (offsets 0x24..0x30).
    pub reserved_0x24: [u8; 12],
    /// Reference-counted member (offset 0x30), released first,
    /// with the member pointer plus 0x14 as the item.
    pub member_0x30: *mut u8,
    /// Bytes the destructor never touches (offsets 0x34..0x44).
    pub reserved_0x34: [u8; 16],
    /// Sub-object table word (offset 0x44).
    pub sub_vtable_0x44: usize,
}

impl ActorMoverState {
    /// An empty mover: no table words and no members.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 24],
            member_0x1c: ptr::null_mut(),
            member_0x20: ptr::null_mut(),
            reserved_0x24: [0; 12],
            member_0x30: ptr::null_mut(),
            reserved_0x34: [0; 16],
            sub_vtable_0x44: 0,
        }
    }
}

/// Teardown for the actor mover. The steps run in exactly
/// this order:
///
/// 1. The own table word is stored at offset 0.
/// 2. The mover member hook runs with the object.
/// 3. The sub-object table word is stored at offset 0x44.
/// 4. The members at offsets 0x30, 0x20 and 0x1c are released
///    in that order, each with the checked reference release
///    when non-null. The item of the first release is the
///    member pointer plus 0x14; the other two items are the
///    member pointers themselves.
pub fn destroy_actor_mover(state: &mut ActorMoverState, hooks: &ActorMoverTeardownHooks) {
    let this = state as *mut ActorMoverState as *mut u8;
    state.vtable = ACTOR_MOVER_TABLE_WORD;
    (hooks.mover_member_hook)(this);
    state.sub_vtable_0x44 = ACTOR_MOVER_SUB_TABLE_WORD;
    let member = state.member_0x30;
    if !member.is_null() {
        let item = unsafe { member.add(ACTOR_MOVER_FIRST_MEMBER_ITEM_OFFSET) };
        checked_release(item, hooks.decrement, hooks.deleting_call);
    }
    let member = state.member_0x20;
    if !member.is_null() {
        checked_release(member, hooks.decrement, hooks.deleting_call);
    }
    let member = state.member_0x1c;
    if !member.is_null() {
        checked_release(member, hooks.decrement, hooks.deleting_call);
    }
}

// ----------------------------------------------------------------
// Patrol actor package data
// ----------------------------------------------------------------

/// Own class table word of the patrol package data class.
pub const PATROL_PACKAGE_DATA_TABLE_WORD: usize = 0xe1f59c;

/// Base table word stored at offset 0 at the end of the body.
pub const PATROL_PACKAGE_DATA_BASE_TABLE_WORD: usize = 0xdfeae0;

/// Table word stored into the array member at offset 0x1c
/// between its two data releases.
pub const PATROL_ARRAY_TABLE_WORD: usize = 0xdd8fd0;

/// Word stored at offset 0x04 after the first array release.
pub const PATROL_FIELD_0X04_VALUE: u32 = 4;

/// Offset added to a patrol element pointer to form the
/// argument of the shared package-data hook.
pub const PATROL_ELEMENT_HOOK_OFFSET: usize = 0x40;

/// Signature of the shared package-data hook. It receives the
/// element pointer plus 0x40 and the word argument zero.
pub type PatrolSharedHookFn = fn(*mut u8, u32);

/// Signature of an array data destroy entry. It receives the
/// array member pointer and its data pointer.
pub type ArrayDestroyFn = fn(*mut u8, *mut u8);

/// The hooks the patrol package data teardown uses.
pub struct PatrolPackageDataTeardownHooks {
    /// Shared package-data hook, run on a gated element.
    pub shared_hook: PatrolSharedHookFn,
    /// Array destroy entry reached through the array member's
    /// current table (its second-plus-one word), used by the
    /// first data release.
    pub array_destroy_indirect: ArrayDestroyFn,
    /// Array destroy entry stored in the patrol array table,
    /// used by the second data release.
    pub array_destroy_table: ArrayDestroyFn,
}

/// State of a patrol actor package data object.
#[repr(C)]
pub struct PatrolPackageDataState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Word at offset 0x04; the body stores four here after the
    /// first array release.
    pub field_0x04: u32,
    /// Bytes the body never touches (offsets 0x08..0x10).
    pub reserved_0x08: [u8; 8],
    /// Word at offset 0x10; zeroed after the first array
    /// release.
    pub field_0x10: u32,
    /// Word at offset 0x14; zeroed after the first array
    /// release.
    pub field_0x14: u32,
    /// Word at offset 0x18; zeroed after the first array
    /// release.
    pub field_0x18: u32,
    /// Array member table word (offset 0x1c).
    pub array_vtable_0x1c: usize,
    /// Array member data pointer (offset 0x20).
    pub array_data_0x20: *mut u8,
    /// Array member bound word (offset 0x24): the gated element
    /// step runs only while the index word is below this word
    /// (unsigned), and the array releases zero it as the
    /// member word at member offset 0x08.
    pub array_bound_0x24: u32,
    /// Array member word (offset 0x28); the array releases zero
    /// it as the member word at member offset 0x0c.
    pub array_word_0x28: u32,
    /// Bytes the body never touches (offsets 0x2c..0x34).
    pub reserved_0x2c: [u8; 8],
    /// Index word (offset 0x34) selecting the gated element.
    pub index_0x34: u32,
}

impl PatrolPackageDataState {
    /// An empty patrol package data: no table words, no array
    /// and zero fields.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            field_0x04: 0,
            reserved_0x08: [0; 8],
            field_0x10: 0,
            field_0x14: 0,
            field_0x18: 0,
            array_vtable_0x1c: 0,
            array_data_0x20: ptr::null_mut(),
            array_bound_0x24: 0,
            array_word_0x28: 0,
            reserved_0x2c: [0; 8],
            index_0x34: 0,
        }
    }
}

/// One array data release of the patrol body: when the data
/// pointer at offset 0x20 is non-null, the destroy entry runs
/// on the array member at offset 0x1c with the data pointer,
/// and the member words at offsets 0x20, 0x28 and 0x24 are
/// zeroed in that order.
fn patrol_array_release(state: &mut PatrolPackageDataState, destroy: ArrayDestroyFn) {
    let data = state.array_data_0x20;
    if !data.is_null() {
        let this = state as *mut PatrolPackageDataState as *mut u8;
        let member = unsafe { this.add(0x1c) };
        destroy(member, data);
        state.array_data_0x20 = ptr::null_mut();
        state.array_word_0x28 = 0;
        state.array_bound_0x24 = 0;
    }
}

/// Teardown for the patrol actor package data. The steps run
/// in exactly this order:
///
/// 1. The own table word is stored at offset 0.
/// 2. Gated element step: when the caller-supplied TES flag
///    byte (the byte at offset 0x5a9 of the TES singleton) is
///    zero, the index word at offset 0x34 is below the bound
///    word at offset 0x24 (unsigned), the element stored at
///    that index in the array at offset 0x20 is non-null, and
///    the element pointer plus 0x40 is non-null, the shared
///    package-data hook runs on the element pointer plus 0x40
///    with the word argument zero.
/// 3. The first array release runs through the array member's
///    current table entry.
/// 4. The word four is stored at offset 0x04 and the words at
///    offsets 0x10, 0x14 and 0x18 are zeroed, in that order.
/// 5. The patrol array table word is stored into the member
///    at offset 0x1c.
/// 6. The second array release runs through the patrol array
///    table entry (it re-reads the data pointer, which the
///    first release has normally already zeroed).
/// 7. The base table word is stored at offset 0.
pub fn destroy_patrol_package_data(
    state: &mut PatrolPackageDataState,
    tes_flag_byte: u8,
    hooks: &PatrolPackageDataTeardownHooks,
) {
    state.vtable = PATROL_PACKAGE_DATA_TABLE_WORD;
    if tes_flag_byte == 0 {
        let index = state.index_0x34;
        if index < state.array_bound_0x24 {
            // The caller guarantees the array holds at least
            // the bound number of element pointers.
            let element = unsafe { *(state.array_data_0x20 as *const *mut u8).add(index as usize) };
            if !element.is_null() {
                let target = element.wrapping_add(PATROL_ELEMENT_HOOK_OFFSET);
                if !target.is_null() {
                    (hooks.shared_hook)(target, 0);
                }
            }
        }
    }
    patrol_array_release(state, hooks.array_destroy_indirect);
    state.field_0x04 = PATROL_FIELD_0X04_VALUE;
    state.field_0x10 = 0;
    state.field_0x14 = 0;
    state.field_0x18 = 0;
    state.array_vtable_0x1c = PATROL_ARRAY_TABLE_WORD;
    patrol_array_release(state, hooks.array_destroy_table);
    state.vtable = PATROL_PACKAGE_DATA_BASE_TABLE_WORD;
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static TEST_LOCK: Mutex<()> = Mutex::new(());
    static EVENTS: Mutex<Vec<String>> = Mutex::new(Vec::new());

    fn reset_events() {
        EVENTS.lock().unwrap().clear();
    }

    fn events() -> Vec<String> {
        EVENTS.lock().unwrap().clone()
    }

    fn push(event: String) {
        EVENTS.lock().unwrap().push(event);
    }

    /// Reads the table word of the object a hook receives.
    fn table_of(p: *mut u8) -> usize {
        unsafe { *(p as *const usize) }
    }

    fn rec_registry(p: *mut u8) {
        push(format!("registry:{}:{:#x}", p as usize, table_of(p)));
    }
    fn rec_member(p: *mut u8) {
        push(format!("member:{}", p as usize));
    }
    fn rec_tes_object_base(p: *mut u8) {
        push(format!("tes_object_base:{}:{:#x}", p as usize, table_of(p)));
    }
    fn rec_sibling(p: *mut u8) {
        push(format!("sibling:{}:{:#x}", p as usize, table_of(p)));
    }
    fn rec_shape(p: *mut u8) {
        push(format!("shape:{}:{:#x}", p as usize, table_of(p)));
    }
    fn rec_free(p: *mut u8) {
        push(format!("free:{}", p as usize));
    }
    fn rec_decrement(count: &mut u32) -> u32 {
        push(format!(
            "decref:{}",
            count as *mut u32 as usize
        ));
        *count -= 1;
        *count
    }
    fn rec_deleting(p: *mut u8) {
        push(format!("delete:{}", p as usize));
    }
    fn rec_address(address: usize) {
        push(format!("address:{:#x}", address));
    }
    fn rec_first_part(p: *mut u8) {
        push(format!("first_part:{}:{:#x}", p as usize, table_of(p)));
    }
    fn rec_part_f4(p: *mut u8) {
        push(format!("part_f4:{}", p as usize));
    }
    fn rec_part_d0(p: *mut u8) {
        push(format!("part_d0:{}", p as usize));
    }
    fn rec_part_90(p: *mut u8) {
        push(format!("part_90:{}", p as usize));
    }
    fn rec_array_destroy(member: *mut u8, data: *mut u8) {
        push(format!("array_destroy:{}:{}", member as usize, data as usize));
    }
    fn rec_array_destroy_table(member: *mut u8, data: *mut u8) {
        push(format!(
            "array_destroy_table:{}:{}",
            member as usize, data as usize
        ));
    }
    fn rec_shared_member(p: *mut u8) {
        push(format!("shared_member:{}", p as usize));
    }
    fn rec_form_base(p: *mut u8) {
        push(format!("form_base:{}:{:#x}", p as usize, table_of(p)));
    }
    fn rec_mopp(p: *mut u8) {
        push(format!("mopp:{}:{:#x}", p as usize, table_of(p)));
    }
    fn rec_shared(p: *mut u8) {
        push(format!("shared:{}", p as usize));
    }
    fn rec_vec_del(data: *mut u8, size: u32, count: u32, destructor: usize) {
        push(format!(
            "vec_del:{}:{}:{}:{:#x}",
            data as usize, size, count, destructor
        ));
    }
    fn rec_name_copy(dst: *mut u8, size: u32, src: *const u8) {
        push(format!("copy:{}:{}:{}", dst as usize, size, src as usize));
    }
    fn rec_sequence_element(registry: usize, flag: u32, buffer: *mut u8) {
        push(format!(
            "seq_element:{:#x}:{}:{}",
            registry, flag, buffer as usize
        ));
    }
    fn rec_listener_base(p: *mut u8) {
        push(format!("listener_base:{}", p as usize));
    }
    fn rec_lookup_match(result: &mut MessageLookupResult, address: usize) -> u32 {
        push(format!("lookup:{:#x}", address));
        result.word_0x00 = MESSAGE_LOOKUP_MATCH_WORD;
        result.word_0x04 = 0;
        0
    }
    fn rec_lookup_word_mismatch(result: &mut MessageLookupResult, address: usize) -> u32 {
        push(format!("lookup:{:#x}", address));
        result.word_0x00 = 0x45;
        result.word_0x04 = 0;
        0
    }
    fn rec_lookup_status_nonzero(result: &mut MessageLookupResult, address: usize) -> u32 {
        push(format!("lookup:{:#x}", address));
        result.word_0x00 = MESSAGE_LOOKUP_MATCH_WORD;
        result.word_0x04 = 0;
        7
    }
    fn rec_unregister(address: usize) {
        push(format!("unregister:{:#x}", address));
    }
    fn rec_crit_delete(p: *mut u8) {
        push(format!("crit_delete:{}", p as usize));
    }
    fn rec_member_a(p: *mut u8) {
        push(format!("member_a:{}:{:#x}", p as usize, table_of(p)));
    }
    fn rec_member_b(p: *mut u8, word: u32) {
        push(format!("member_b:{}:{}", p as usize, word));
    }
    fn rec_member_c(p: *mut u8) {
        push(format!("member_c:{}", p as usize));
    }
    fn rec_file_base(p: *mut u8) {
        // Observes the archive sub-object table word and the
        // binary file table word, whichever object it receives.
        push(format!("file_base:{}:{:#x}", p as usize, table_of(p)));
    }
    fn rec_file_base_archive(p: *mut u8) {
        // Reads the sub-object table word through the state
        // field (the model struct's field for canon offset
        // 0x158).
        let sub = unsafe {
            *(p.add(std::mem::offset_of!(ArchiveState, sub_vtable_0x158)) as *const usize)
        };
        push(format!("file_base:{}:sub={:#x}", p as usize, sub));
    }
    fn rec_mover(p: *mut u8) {
        push(format!("mover:{}:{:#x}", p as usize, table_of(p)));
    }
    fn rec_patrol_shared(p: *mut u8, word: u32) {
        push(format!("patrol_shared:{}:{}", p as usize, word));
    }

    /// A reference-counted fake item: a 32-bit table word then
    /// the count word at byte offset 4, as in the canon items.
    #[repr(C)]
    struct CountedItem {
        vtable: u32,
        count: u32,
    }

    fn counted(count: u32) -> CountedItem {
        CountedItem { vtable: 0, count }
    }

    // ------------------------------------------------------------
    // Addon node variant 1
    // ------------------------------------------------------------

    fn addon_hooks() -> AddonNodeTeardownHooks {
        AddonNodeTeardownHooks {
            registry_hook: rec_registry,
            member_hook: rec_member,
            tes_object_base_destroy: rec_tes_object_base,
        }
    }

    #[test]
    fn addon_node_present_singleton_runs_registry_member_base_in_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = AddonNodeState::new();
        let this = &mut state as *mut AddonNodeState as usize;
        destroy_addon_node(&mut state, true, &addon_hooks());
        assert_eq!(
            events(),
            vec![
                format!("registry:{}:{:#x}", this, ADDON_NODE_TABLE_WORD),
                format!("member:{}", this + 0x30),
                format!("tes_object_base:{}:{:#x}", this, ADDON_NODE_TABLE_WORD),
            ]
        );
        assert_eq!(state.vtable, ADDON_NODE_TABLE_WORD);
        assert_eq!(state.sub_vtable_0x30, ADDON_NODE_SUB_TABLE_WORD);
    }

    #[test]
    fn addon_node_absent_singleton_skips_registry_only() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = AddonNodeState::new();
        let this = &mut state as *mut AddonNodeState as usize;
        destroy_addon_node(&mut state, false, &addon_hooks());
        assert_eq!(
            events(),
            vec![
                format!("member:{}", this + 0x30),
                format!("tes_object_base:{}:{:#x}", this, ADDON_NODE_TABLE_WORD),
            ]
        );
    }

    #[test]
    fn addon_node_variant1_leaves_variant2_fields_untouched() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = AddonNodeState::new();
        state.byte_0x04 = 0x11;
        state.field_0x50 = 0x2222;
        state.field_0x54 = 0x3333;
        destroy_addon_node(&mut state, true, &addon_hooks());
        assert_eq!(state.byte_0x04, 0x11);
        assert_eq!(state.field_0x50, 0x2222);
        assert_eq!(state.field_0x54, 0x3333);
    }

    // ------------------------------------------------------------
    // Addon node variant 2
    // ------------------------------------------------------------

    fn addon2_hooks() -> AddonNodeVariant2TeardownHooks {
        AddonNodeVariant2TeardownHooks {
            sibling_hook: rec_sibling,
            member_hook: rec_member,
        }
    }

    #[test]
    fn addon_node_variant2_sibling_runs_before_any_store() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = AddonNodeState::new();
        state.vtable = 0xdead;
        let this = &mut state as *mut AddonNodeState as usize;
        destroy_addon_node_variant2(&mut state, &addon2_hooks());
        // The sibling entry observes the table word the object
        // arrived with, because this body stores its own table
        // words only after the sibling and member steps.
        assert_eq!(
            events(),
            vec![
                format!("sibling:{}:{:#x}", this, 0xdead_usize),
                format!("member:{}", this + 0x30),
            ]
        );
    }

    #[test]
    fn addon_node_variant2_stores_exact_final_fields() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = AddonNodeState::new();
        state.field_0x50 = 1;
        state.field_0x54 = 2;
        state.field_0x58 = 3;
        state.field_0x5c = 4;
        state.byte_0x04 = 0;
        destroy_addon_node_variant2(&mut state, &addon2_hooks());
        assert_eq!(state.vtable, ADDON_NODE_TABLE_WORD);
        assert_eq!(state.sub_vtable_0x30, ADDON_NODE_SUB_TABLE_WORD);
        assert_eq!(state.field_0x50, ADDON_NODE_VARIANT2_FIELD_0X50);
        assert_eq!(state.byte_0x04, ADDON_NODE_VARIANT2_BYTE_0X04);
        assert_eq!(state.field_0x54, 0);
        assert_eq!(state.field_0x58, 0);
        assert_eq!(state.field_0x5c, 0);
    }

    #[test]
    fn addon_node_variant2_has_no_base_call_and_leaves_reserved() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = AddonNodeState::new();
        state.reserved_0x05 = [0x5a; 43];
        state.reserved_0x34 = [0xa5; 28];
        destroy_addon_node_variant2(&mut state, &addon2_hooks());
        assert_eq!(events().len(), 2);
        assert_eq!(state.reserved_0x05, [0x5a; 43]);
        assert_eq!(state.reserved_0x34, [0xa5; 28]);
    }

    // ------------------------------------------------------------
    // Primitive
    // ------------------------------------------------------------

    fn primitive_hooks() -> PrimitiveTeardownHooks {
        PrimitiveTeardownHooks {
            shape_hook: rec_shape,
            decrement: rec_decrement,
            deleting_call: rec_deleting,
        }
    }

    #[test]
    fn primitive_all_null_members_runs_shape_only() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = PrimitiveState::new();
        let this = &mut state as *mut PrimitiveState as usize;
        destroy_primitive(&mut state, &primitive_hooks());
        assert_eq!(
            events(),
            vec![format!("shape:{}:{:#x}", this, PRIMITIVE_TABLE_WORD)]
        );
        assert_eq!(state.vtable, PRIMITIVE_TABLE_WORD);
    }

    #[test]
    fn primitive_releases_in_2c_28_24_order_without_deletes() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut item_24 = counted(2);
        let mut item_28 = counted(3);
        let mut item_2c = counted(4);
        let mut state = PrimitiveState::new();
        state.member_0x24 = &mut item_24 as *mut CountedItem as *mut u8;
        state.member_0x28 = &mut item_28 as *mut CountedItem as *mut u8;
        state.member_0x2c = &mut item_2c as *mut CountedItem as *mut u8;
        let p24 = state.member_0x24 as usize;
        let p28 = state.member_0x28 as usize;
        let p2c = state.member_0x2c as usize;
        destroy_primitive(&mut state, &primitive_hooks());
        assert_eq!(
            events()[1..],
            vec![
                format!("decref:{}", p2c + 4),
                format!("decref:{}", p28 + 4),
                format!("decref:{}", p24 + 4),
            ]
        );
        assert_eq!(item_24.count, 1);
        assert_eq!(item_28.count, 2);
        assert_eq!(item_2c.count, 3);
    }

    #[test]
    fn primitive_zero_count_deletes_only_that_member() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut item_24 = counted(2);
        let mut item_28 = counted(1);
        let mut item_2c = counted(2);
        let mut state = PrimitiveState::new();
        state.member_0x24 = &mut item_24 as *mut CountedItem as *mut u8;
        state.member_0x28 = &mut item_28 as *mut CountedItem as *mut u8;
        state.member_0x2c = &mut item_2c as *mut CountedItem as *mut u8;
        let p28 = state.member_0x28 as usize;
        destroy_primitive(&mut state, &primitive_hooks());
        let deletes: Vec<String> = events()
            .into_iter()
            .filter(|e| e.starts_with("delete:"))
            .collect();
        assert_eq!(deletes, vec![format!("delete:{}", p28)]);
        // The delete follows its own decrement immediately.
        let all = events();
        let pos = all.iter().position(|e| *e == format!("delete:{}", p28)).unwrap();
        assert_eq!(all[pos - 1], format!("decref:{}", p28 + 4));
    }

    // ------------------------------------------------------------
    // Ragdoll
    // ------------------------------------------------------------

    fn ragdoll_hooks() -> RagdollTeardownHooks {
        RagdollTeardownHooks {
            first_part_hook: rec_first_part,
            memory_free: rec_free,
            part_hook_0xf4: rec_part_f4,
            part_hook_0xd0: rec_part_d0,
            part_hook_0x90: rec_part_90,
            array_destroy: rec_array_destroy,
            shared_member_hook: rec_shared_member,
            form_base_destroy: rec_form_base,
        }
    }

    #[test]
    fn ragdoll_full_order_with_string_and_array() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut block = 0_usize;
        let mut state = RagdollState::new();
        state.string_data_0x11c = &mut block as *mut usize as *mut u8;
        state.string_length_0x120 = 7;
        state.string_capacity_0x122 = 9;
        state.array_data_0x84 = &mut block as *mut usize as *mut u8;
        state.array_word_0x88 = 5;
        state.array_word_0x8c = 6;
        let data = state.string_data_0x11c;
        let this = &mut state as *mut RagdollState as usize;
        destroy_ragdoll(&mut state, &ragdoll_hooks());
        assert_eq!(
            events(),
            vec![
                format!("first_part:{}:{:#x}", this, RAGDOLL_TABLE_WORD),
                format!("free:{}", data as usize),
                format!("part_f4:{}", this + 0xf4),
                format!("part_d0:{}", this + 0xd0),
                format!("part_90:{}", this + 0x90),
                format!("array_destroy:{}:{}", this + 0x80, data as usize),
                format!("shared_member:{}", this + 0x18),
                format!("form_base:{}:{:#x}", this, RAGDOLL_TABLE_WORD),
            ]
        );
        assert_eq!(state.sub_vtable_0x18, RAGDOLL_SUB_TABLE_WORD);
        assert_eq!(state.array_vtable_0x80, RAGDOLL_ARRAY_TABLE_WORD);
        assert!(state.string_data_0x11c.is_null());
        assert_eq!(state.string_length_0x120, 0);
        assert_eq!(state.string_capacity_0x122, 0);
        assert!(state.array_data_0x84.is_null());
        assert_eq!(state.array_word_0x88, 0);
        assert_eq!(state.array_word_0x8c, 0);
    }

    #[test]
    fn ragdoll_null_string_skips_free_but_still_zeroes() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = RagdollState::new();
        state.string_length_0x120 = 3;
        state.string_capacity_0x122 = 4;
        destroy_ragdoll(&mut state, &ragdoll_hooks());
        assert!(!events().iter().any(|e| e.starts_with("free:")));
        assert_eq!(state.string_length_0x120, 0);
        assert_eq!(state.string_capacity_0x122, 0);
    }

    #[test]
    fn ragdoll_null_array_data_skips_destroy_and_zeroing() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = RagdollState::new();
        state.array_word_0x88 = 0x88;
        state.array_word_0x8c = 0x8c;
        destroy_ragdoll(&mut state, &ragdoll_hooks());
        assert!(!events().iter().any(|e| e.starts_with("array_destroy:")));
        // The zeroing stores sit inside the non-null branch.
        assert_eq!(state.array_word_0x88, 0x88);
        assert_eq!(state.array_word_0x8c, 0x8c);
        assert_eq!(state.array_vtable_0x80, RAGDOLL_ARRAY_TABLE_WORD);
    }

    #[test]
    fn ragdoll_part_hooks_observe_string_already_released() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut block = 0_usize;
        let mut state = RagdollState::new();
        state.string_data_0x11c = &mut block as *mut usize as *mut u8;
        destroy_ragdoll(&mut state, &ragdoll_hooks());
        let all = events();
        let free_pos = all.iter().position(|e| e.starts_with("free:")).unwrap();
        let f4_pos = all.iter().position(|e| e.starts_with("part_f4:")).unwrap();
        assert!(free_pos < f4_pos);
        assert_eq!(all.last().unwrap().starts_with("form_base:"), true);
    }

    // ------------------------------------------------------------
    // Collision mopp holder
    // ------------------------------------------------------------

    fn mopp_hooks() -> CellMoppTeardownHooks {
        CellMoppTeardownHooks {
            mopp_data_hook: rec_mopp,
            shared_hook: rec_shared,
            vector_deleting_iterator: rec_vec_del,
            memory_free: rec_free,
            global_decrement: rec_address,
        }
    }

    #[test]
    fn cell_mopp_full_order_and_vec_args() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        // Buffer layout: count word then four data words; the
        // data pointer handed to the body is base + 4.
        let mut buffer: [u32; 5] = [3, 10, 20, 30, 0];
        let base = buffer.as_mut_ptr() as *mut u8;
        let data = unsafe { base.add(4) };
        let mut counter: u32 = 5;
        let mut state = CellMoppState::new();
        state.sub_data_0x0c = data;
        let this = &mut state as *mut CellMoppState as usize;
        destroy_cell_mopp(&mut state, &mut counter, &mopp_hooks());
        assert_eq!(counter, 4);
        assert_eq!(
            events(),
            vec![
                format!("mopp:{}:{:#x}", this, CELL_MOPP_TABLE_WORD),
                format!("shared:{}", this + 0x08),
                format!(
                    "vec_del:{}:{}:{}:{:#x}",
                    data as usize,
                    CELL_MOPP_ELEMENT_SIZE,
                    3,
                    CELL_MOPP_ELEMENT_DESTRUCTOR_WORD
                ),
                format!("free:{}", base as usize),
                format!("address:{:#x}", SHARED_GLOBAL_COUNTER_ADDRESS),
            ]
        );
        assert_eq!(state.vtable, CELL_MOPP_BASE_TABLE_WORD);
        assert_eq!(state.sub_vtable_0x08, CELL_MOPP_SUB_TABLE_WORD);
    }

    #[test]
    fn cell_mopp_null_data_skips_vec_and_free_only() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut counter: u32 = 1;
        let mut state = CellMoppState::new();
        let this = &mut state as *mut CellMoppState as usize;
        destroy_cell_mopp(&mut state, &mut counter, &mopp_hooks());
        assert_eq!(counter, 0);
        assert_eq!(
            events(),
            vec![
                format!("mopp:{}:{:#x}", this, CELL_MOPP_TABLE_WORD),
                format!("shared:{}", this + 0x08),
                format!("address:{:#x}", SHARED_GLOBAL_COUNTER_ADDRESS),
            ]
        );
        assert_eq!(state.vtable, CELL_MOPP_BASE_TABLE_WORD);
    }

    #[test]
    fn cell_mopp_counter_decrements_by_exactly_one_from_zero_wrapping() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut counter: u32 = 0;
        let mut state = CellMoppState::new();
        destroy_cell_mopp(&mut state, &mut counter, &mopp_hooks());
        // The body is a plain subtract of one on the global
        // word, with no zero check.
        assert_eq!(counter, u32::MAX);
    }

    // ------------------------------------------------------------
    // Multiple animation sequence
    // ------------------------------------------------------------

    fn anim_hooks() -> AnimSequenceMultipleTeardownHooks {
        AnimSequenceMultipleTeardownHooks {
            name_copy: rec_name_copy,
            decrement: rec_decrement,
            deleting_call: rec_deleting,
            sequence_element: rec_sequence_element,
            listener_base_destroy: rec_listener_base,
            memory_free: rec_free,
        }
    }

    #[test]
    fn anim_sequence_null_list_only_stores_tables() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = AnimSequenceMultipleState::new();
        destroy_anim_sequence_multiple(&mut state, 0x1111, &anim_hooks());
        assert!(events().is_empty());
        assert_eq!(state.vtable, ANIM_SEQUENCE_MULTIPLE_BASE_TABLE_WORD);
    }

    #[test]
    fn anim_sequence_null_head_still_destroys_and_frees_list() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut slot = AnimSequenceListSlot {
            head_0x00: ptr::null_mut(),
        };
        let mut state = AnimSequenceMultipleState::new();
        state.list_0x04 = &mut slot as *mut AnimSequenceListSlot;
        let list = state.list_0x04 as usize;
        destroy_anim_sequence_multiple(&mut state, 0x2222, &anim_hooks());
        assert_eq!(
            events(),
            vec![
                format!("listener_base:{}", list),
                format!("free:{}", list),
            ]
        );
    }

    #[test]
    fn anim_sequence_two_nodes_run_per_element_steps_in_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let name1 = b"first\0";
        let name2 = b"second\0";
        let mut target2 = AnimSequenceTarget {
            vtable: 0,
            ref_count_0x04: 1,
            name_0x08: name2.as_ptr(),
        };
        let mut target1 = AnimSequenceTarget {
            vtable: 0,
            ref_count_0x04: 2,
            name_0x08: name1.as_ptr(),
        };
        // (table word is 32-bit so the count sits at byte 4)
        let mut node2 = AnimSequenceNode {
            next_0x00: ptr::null_mut(),
            reserved_0x04: [0; 4],
            target_0x08: &mut target2 as *mut AnimSequenceTarget,
        };
        let mut node1 = AnimSequenceNode {
            next_0x00: &mut node2 as *mut AnimSequenceNode,
            reserved_0x04: [0; 4],
            target_0x08: &mut target1 as *mut AnimSequenceTarget,
        };
        let mut slot = AnimSequenceListSlot {
            head_0x00: &mut node1 as *mut AnimSequenceNode,
        };
        let mut state = AnimSequenceMultipleState::new();
        state.list_0x04 = &mut slot as *mut AnimSequenceListSlot;
        let list = state.list_0x04 as usize;
        let t1 = &mut target1 as *mut AnimSequenceTarget as usize;
        let t2 = &mut target2 as *mut AnimSequenceTarget as usize;
        destroy_anim_sequence_multiple(&mut state, 0x3333, &anim_hooks());
        let all = events();
        // Per node: copy, decref, (delete only on zero), then
        // the sequence element hook. Node 1 keeps a count of
        // one; node 2 reaches zero and is deleted.
        assert_eq!(all.len(), 9);
        assert!(all[0].starts_with("copy:"));
        assert!(all[0].contains(&format!(":{}", ANIM_SEQUENCE_NAME_BUFFER_SIZE)));
        assert!(all[0].ends_with(&format!(":{}", name1.as_ptr() as usize)));
        assert_eq!(all[1], format!("decref:{}", t1 + 4));
        assert!(all[2].starts_with("seq_element:0x3333:1:"));
        assert!(all[3].starts_with("copy:"));
        assert!(all[3].ends_with(&format!(":{}", name2.as_ptr() as usize)));
        assert_eq!(all[4], format!("decref:{}", t2 + 4));
        assert_eq!(all[5], format!("delete:{}", t2));
        assert!(all[6].starts_with("seq_element:0x3333:1:"));
        assert_eq!(all[7], format!("listener_base:{}", list));
        assert_eq!(all[8], format!("free:{}", list));
        assert_eq!(target1.ref_count_0x04, 1);
        assert_eq!(target2.ref_count_0x04, 0);
    }

    #[test]
    fn anim_sequence_single_node_buffer_is_fresh_per_element() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let name = b"only\0";
        let mut target = AnimSequenceTarget {
            vtable: 0,
            ref_count_0x04: 5,
            name_0x08: name.as_ptr(),
        };
        let _ = &target;
        let mut node = AnimSequenceNode {
            next_0x00: ptr::null_mut(),
            reserved_0x04: [0; 4],
            target_0x08: &mut target as *mut AnimSequenceTarget,
        };
        let mut slot = AnimSequenceListSlot {
            head_0x00: &mut node as *mut AnimSequenceNode,
        };
        let mut state = AnimSequenceMultipleState::new();
        state.list_0x04 = &mut slot as *mut AnimSequenceListSlot;
        destroy_anim_sequence_multiple(&mut state, 0, &anim_hooks());
        let all = events();
        // Copy and the element hook receive the same local
        // buffer address for this element.
        let copy_dst = all[0].split(':').nth(1).unwrap().to_string();
        let elem_buf = all[2].rsplit(':').next().unwrap().to_string();
        assert_eq!(copy_dst, elem_buf);
        assert_eq!(target.ref_count_0x04, 4);
        assert!(!all.iter().any(|e| e.starts_with("delete:")));
    }

    // ------------------------------------------------------------
    // Message handler
    // ------------------------------------------------------------

    fn handler_hooks(lookup: MessageLookupFn) -> MessageHandlerTeardownHooks {
        MessageHandlerTeardownHooks {
            lookup,
            unregister: rec_unregister,
            critical_section_delete: rec_crit_delete,
        }
    }

    #[test]
    fn message_handler_match_unregisters_then_clears_global() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = MessageHandlerState::new();
        let this = &mut state as *mut MessageHandlerState as usize;
        let mut global = this;
        destroy_message_handler(&mut state, &mut global, &handler_hooks(rec_lookup_match));
        assert_eq!(global, 0);
        assert_eq!(
            events(),
            vec![
                format!("lookup:{:#x}", MESSAGE_REGISTRY_ADDRESS),
                format!("unregister:{:#x}", MESSAGE_REGISTRY_ADDRESS),
                format!("crit_delete:{}", this),
            ]
        );
        assert_eq!(state.vtable, MESSAGE_HANDLER_TABLE_WORD);
    }

    #[test]
    fn message_handler_mismatched_word_skips_unregister() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = MessageHandlerState::new();
        let this = &mut state as *mut MessageHandlerState as usize;
        let mut global = this;
        destroy_message_handler(
            &mut state,
            &mut global,
            &handler_hooks(rec_lookup_word_mismatch),
        );
        assert!(!events().iter().any(|e| e.starts_with("unregister:")));
        // The global clear does not depend on the lookup.
        assert_eq!(global, 0);
        assert_eq!(
            events().last().cloned(),
            Some(format!("crit_delete:{}", this))
        );
    }

    #[test]
    fn message_handler_nonzero_status_and_other_global() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = MessageHandlerState::new();
        let mut global: usize = 0x9999;
        destroy_message_handler(
            &mut state,
            &mut global,
            &handler_hooks(rec_lookup_status_nonzero),
        );
        assert!(!events().iter().any(|e| e.starts_with("unregister:")));
        // A global naming a different handler is left alone.
        assert_eq!(global, 0x9999);
    }

    // ------------------------------------------------------------
    // Archive
    // ------------------------------------------------------------

    fn archive_hooks() -> ArchiveTeardownHooks {
        ArchiveTeardownHooks {
            member_hook_a: rec_member_a,
            member_hook_b: rec_member_b,
            member_hook_c: rec_member_c,
            critical_section_delete: rec_crit_delete,
            global_decrement: rec_address,
            file_base_destroy: rec_file_base_archive,
        }
    }

    #[test]
    fn archive_full_order_and_member_args() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = ArchiveState::new();
        let this = &mut state as *mut ArchiveState as usize;
        destroy_archive(&mut state, &archive_hooks());
        assert_eq!(
            events(),
            vec![
                format!("member_a:{}:{:#x}", this, ARCHIVE_TABLE_WORD),
                format!("member_b:{}:0", this),
                format!("member_c:{}", this),
                format!("crit_delete:{}", this + 0x19c),
                format!("address:{:#x}", SHARED_GLOBAL_COUNTER_ADDRESS),
                format!(
                    "file_base:{}:sub={:#x}",
                    this, ARCHIVE_SUB_BASE_TABLE_WORD
                ),
            ]
        );
        assert_eq!(state.vtable, ARCHIVE_TABLE_WORD);
        assert_eq!(state.sub_vtable_0x158, ARCHIVE_SUB_BASE_TABLE_WORD);
    }

    #[test]
    fn archive_critical_section_member_is_at_0x19c_not_this() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = ArchiveState::new();
        let this = &mut state as *mut ArchiveState as usize;
        destroy_archive(&mut state, &archive_hooks());
        assert!(events().contains(&format!("crit_delete:{}", this + 0x19c)));
        assert!(!events().contains(&format!("crit_delete:{}", this)));
    }

    #[test]
    fn archive_sub_table_reset_happens_before_global_decrement() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = ArchiveState::new();
        destroy_archive(&mut state, &archive_hooks());
        let all = events();
        let dec_pos = all
            .iter()
            .position(|e| e.starts_with("address:"))
            .unwrap();
        let base_pos = all
            .iter()
            .position(|e| e.starts_with("file_base:"))
            .unwrap();
        assert!(dec_pos < base_pos);
        // The base entry observes the sub table already reset.
        assert!(all[base_pos].contains(&format!("{:#x}", ARCHIVE_SUB_BASE_TABLE_WORD)));
    }

    // ------------------------------------------------------------
    // Binary file
    // ------------------------------------------------------------

    fn fut_hooks() -> FutBinaryFileTeardownHooks {
        FutBinaryFileTeardownHooks {
            file_base_destroy: rec_file_base,
            memory_free: rec_free,
        }
    }

    #[test]
    fn fut_binary_file_both_heap_strings_freed_in_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = FutBinaryFileState::new();
        state.string1_data_0x24 = 0x1111_1101_usize as *mut u8;
        state.string1_length_0x34 = 0x20;
        state.string1_capacity_0x38 = 0x20;
        state.string2_data_0x08 = 0x2222_2202_usize as *mut u8;
        state.string2_length_0x18 = 0x10;
        state.string2_capacity_0x1c = 0x10;
        let this = &mut state as *mut FutBinaryFileState as usize;
        destroy_fut_binary_file(&mut state, &fut_hooks());
        assert_eq!(
            events(),
            vec![
                format!("file_base:{}:{:#x}", this, FUT_BINARY_FILE_TABLE_WORD),
                format!("free:{}", 0x1111_1101_usize),
                format!("free:{}", 0x2222_2202_usize),
            ]
        );
        assert_eq!(state.string1_capacity_0x38, FUT_BINARY_FILE_EMPTY_CAPACITY);
        assert_eq!(state.string2_capacity_0x1c, FUT_BINARY_FILE_EMPTY_CAPACITY);
        assert_eq!(state.string1_length_0x34, 0);
        assert_eq!(state.string2_length_0x18, 0);
        // Only the lowest byte of each data slot is zeroed.
        assert_eq!(state.string1_data_0x24 as usize, 0x1111_1100);
        assert_eq!(state.string2_data_0x08 as usize, 0x2222_2200);
    }

    #[test]
    fn fut_binary_file_below_capacity_skips_frees_but_resets() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = FutBinaryFileState::new();
        state.string1_data_0x24 = 0x3333_3303_usize as *mut u8;
        state.string1_length_0x34 = 5;
        state.string1_capacity_0x38 = 0x0f;
        state.string2_data_0x08 = 0x4444_4404_usize as *mut u8;
        state.string2_length_0x18 = 6;
        state.string2_capacity_0x1c = 0x0f;
        destroy_fut_binary_file(&mut state, &fut_hooks());
        assert!(!events().iter().any(|e| e.starts_with("free:")));
        assert_eq!(state.string1_capacity_0x38, FUT_BINARY_FILE_EMPTY_CAPACITY);
        assert_eq!(state.string1_data_0x24 as usize, 0x3333_3300);
        assert_eq!(state.string2_data_0x08 as usize, 0x4444_4400);
    }

    #[test]
    fn fut_binary_file_mixed_capacities_free_only_heap_string() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = FutBinaryFileState::new();
        state.string1_data_0x24 = 0x5555_5505_usize as *mut u8;
        state.string1_capacity_0x38 = 0x0f;
        state.string2_data_0x08 = 0x6666_6606_usize as *mut u8;
        state.string2_capacity_0x1c = 0x40;
        destroy_fut_binary_file(&mut state, &fut_hooks());
        let frees: Vec<String> = events()
            .into_iter()
            .filter(|e| e.starts_with("free:"))
            .collect();
        assert_eq!(frees, vec![format!("free:{}", 0x6666_6606_usize)]);
    }

    // ------------------------------------------------------------
    // Actor mover
    // ------------------------------------------------------------

    fn mover_hooks() -> ActorMoverTeardownHooks {
        ActorMoverTeardownHooks {
            mover_member_hook: rec_mover,
            decrement: rec_decrement,
            deleting_call: rec_deleting,
        }
    }

    #[test]
    fn actor_mover_all_null_runs_hook_and_stores_sub_table() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = ActorMoverState::new();
        let this = &mut state as *mut ActorMoverState as usize;
        destroy_actor_mover(&mut state, &mover_hooks());
        assert_eq!(
            events(),
            vec![format!("mover:{}:{:#x}", this, ACTOR_MOVER_TABLE_WORD)]
        );
        assert_eq!(state.sub_vtable_0x44, ACTOR_MOVER_SUB_TABLE_WORD);
    }

    #[test]
    fn actor_mover_first_member_item_is_member_plus_0x14() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        // The item lives at member + 0x14, so its count word is
        // at member + 0x18; build a backing block large enough.
        let mut backing = [0_u8; 64];
        let member = backing.as_mut_ptr();
        // Count word at item + 4 = member + 0x18.
        unsafe {
            *(member.add(0x18) as *mut u32) = 1;
        }
        let mut state = ActorMoverState::new();
        state.member_0x30 = member;
        destroy_actor_mover(&mut state, &mover_hooks());
        let item = member as usize + ACTOR_MOVER_FIRST_MEMBER_ITEM_OFFSET;
        assert_eq!(
            events()[1..],
            vec![
                format!("decref:{}", item + 4),
                format!("delete:{}", item),
            ]
        );
    }

    #[test]
    fn actor_mover_releases_in_30_20_1c_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut backing = [0_u8; 64];
        let member30 = backing.as_mut_ptr();
        unsafe {
            *(member30.add(0x18) as *mut u32) = 3;
        }
        let mut item_20 = counted(2);
        let mut item_1c = counted(2);
        let mut state = ActorMoverState::new();
        state.member_0x30 = member30;
        state.member_0x20 = &mut item_20 as *mut CountedItem as *mut u8;
        state.member_0x1c = &mut item_1c as *mut CountedItem as *mut u8;
        let p20 = state.member_0x20 as usize;
        let p1c = state.member_0x1c as usize;
        destroy_actor_mover(&mut state, &mover_hooks());
        assert_eq!(
            events()[1..],
            vec![
                format!("decref:{}", member30 as usize + 0x18),
                format!("decref:{}", p20 + 4),
                format!("decref:{}", p1c + 4),
            ]
        );
        assert!(!events().iter().any(|e| e.starts_with("delete:")));
        assert_eq!(item_20.count, 1);
        assert_eq!(item_1c.count, 1);
    }

    #[test]
    fn actor_mover_zero_count_on_last_member_deletes_it() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut item_1c = counted(1);
        let mut state = ActorMoverState::new();
        state.member_0x1c = &mut item_1c as *mut CountedItem as *mut u8;
        let p1c = state.member_0x1c as usize;
        destroy_actor_mover(&mut state, &mover_hooks());
        assert_eq!(
            events()[1..],
            vec![
                format!("decref:{}", p1c + 4),
                format!("delete:{}", p1c),
            ]
        );
    }

    // ------------------------------------------------------------
    // Patrol actor package data
    // ------------------------------------------------------------

    fn patrol_hooks() -> PatrolPackageDataTeardownHooks {
        PatrolPackageDataTeardownHooks {
            shared_hook: rec_patrol_shared,
            array_destroy_indirect: rec_array_destroy,
            array_destroy_table: rec_array_destroy_table,
        }
    }

    fn patrol_state_with_element(
    ) -> (PatrolPackageDataState, Box<[*mut u8]>, Box<CountedItem>) {
        // Boxed so the element pointer stays valid across the
        // return.
        let element = Box::new(counted(0));
        let element_ptr = &*element as *const CountedItem as *mut u8;
        let elements: Box<[*mut u8]> = vec![element_ptr].into_boxed_slice();
        let mut state = PatrolPackageDataState::new();
        state.array_data_0x20 = elements.as_ptr() as *mut u8;
        state.array_bound_0x24 = 1;
        state.index_0x34 = 0;
        (state, elements, element)
    }

    #[test]
    fn patrol_gated_element_calls_shared_with_element_plus_0x40() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let (mut state, _elements, _element) = patrol_state_with_element();
        let element_ptr = _elements[0] as usize;
        let data = state.array_data_0x20;
        let this = &mut state as *mut PatrolPackageDataState as usize;
        destroy_patrol_package_data(&mut state, 0, &patrol_hooks());
        assert_eq!(
            events(),
            vec![
                format!(
                    "patrol_shared:{}:0",
                    element_ptr + PATROL_ELEMENT_HOOK_OFFSET
                ),
                format!("array_destroy:{}:{}", this + 0x1c, data as usize),
            ]
        );
        assert_eq!(state.field_0x04, PATROL_FIELD_0X04_VALUE);
        assert_eq!(state.array_vtable_0x1c, PATROL_ARRAY_TABLE_WORD);
        assert_eq!(state.vtable, PATROL_PACKAGE_DATA_BASE_TABLE_WORD);
        assert!(state.array_data_0x20.is_null());
        assert_eq!(state.array_bound_0x24, 0);
        assert_eq!(state.array_word_0x28, 0);
    }

    #[test]
    fn patrol_nonzero_flag_skips_shared_but_still_releases() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let (mut state, _elements, _element) = patrol_state_with_element();
        destroy_patrol_package_data(&mut state, 1, &patrol_hooks());
        assert!(!events().iter().any(|e| e.starts_with("patrol_shared:")));
        assert!(events().iter().any(|e| e.starts_with("array_destroy:")));
    }

    #[test]
    fn patrol_index_at_bound_skips_shared() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let (mut state, _elements, _element) = patrol_state_with_element();
        state.index_0x34 = 1;
        state.array_bound_0x24 = 1;
        destroy_patrol_package_data(&mut state, 0, &patrol_hooks());
        assert!(!events().iter().any(|e| e.starts_with("patrol_shared:")));
    }

    #[test]
    fn patrol_null_array_skips_both_releases_and_stores_fields() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = PatrolPackageDataState::new();
        state.field_0x10 = 9;
        state.field_0x14 = 9;
        state.field_0x18 = 9;
        destroy_patrol_package_data(&mut state, 0, &patrol_hooks());
        assert!(events().is_empty());
        assert_eq!(state.field_0x04, PATROL_FIELD_0X04_VALUE);
        assert_eq!(state.field_0x10, 0);
        assert_eq!(state.field_0x14, 0);
        assert_eq!(state.field_0x18, 0);
        assert_eq!(state.array_vtable_0x1c, PATROL_ARRAY_TABLE_WORD);
        assert_eq!(state.vtable, PATROL_PACKAGE_DATA_BASE_TABLE_WORD);
    }

    #[test]
    fn patrol_second_release_never_fires_after_first_zeroes_data() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let (mut state, _elements, _element) = patrol_state_with_element();
        destroy_patrol_package_data(&mut state, 1, &patrol_hooks());
        // The first release zeroes the data slot, so the second
        // release's re-read finds null and its entry never runs:
        // exactly one array destroy event, through the indirect
        // entry.
        let all = events();
        let destroys: Vec<&String> = all
            .iter()
            .filter(|e| e.starts_with("array_destroy"))
            .collect();
        assert_eq!(destroys.len(), 1);
        assert!(destroys[0].starts_with("array_destroy:"));
        assert!(!events()
            .iter()
            .any(|e| e.starts_with("array_destroy_table:")));
    }
}
