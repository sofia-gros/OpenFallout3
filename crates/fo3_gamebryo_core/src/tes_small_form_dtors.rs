//! Small TES form destructors: the region, the region list,
//! the climate, the image-space modifier, the landscape
//! object, the quest, the water listener, the package and the
//! model tree.
//!
//! Every body was read from its own bytes. Most tail the TES
//! form base teardown; the region list, the water listener and
//! the model tree end on their own family entries instead, and
//! the model tree body is a field-reset sequence behind three
//! member hooks. Two bodies touch global state: the landscape
//! object runs a gated teardown of the landscape global block
//! when its counter reaches zero, and the region list does the
//! same for its global pointer pairs when its counter reaches
//! zero. Both global blocks are caller-supplied, following the
//! caller-supplied-globals pattern. The package body only reads
//! its two global inputs (a singleton flag byte and a watched
//! flags word); it never writes a global. No body in this
//! module writes the form registry.

use std::ptr;

/// Signature of a teardown entry called with the object itself
/// or with a member pointer.
pub type ObjectTeardownFn = fn(*mut u8);

/// Signature of the memory manager's block release entry. It
/// receives the block to release, which may be null when a body
/// releases a member unconditionally.
pub type MemoryFreeFn = fn(*mut u8);

/// Signature of a deleting entry run on an object: it receives
/// the object and the deleting flag, fixed at one by every
/// body in this module.
pub type DeletingCallFn = fn(*mut u8, u32);

/// Signature of the shared vector teardown entry, called with
/// the object or a member sub-object.
pub type VectorTeardownFn = fn(*mut u8);

/// Signature of the vector deleting-iterator entry: it
/// receives the array address, the element size, the element
/// count and the address of the per-element teardown entry.
pub type VectorDeletingIteratorFn = fn(*mut u8, u32, u32, usize);

/// Signature of the interlocked decrement import: it receives
/// the address of the counter word and returns the new value.
pub type InterlockedDecrementFn = fn(*mut u32) -> u32;

// ----------------------------------------------------------------
// TES region
// ----------------------------------------------------------------

/// Own class table word of the region class.
pub const TES_REGION_TABLE_WORD: usize = 0xdc35ac;

/// One node of the region's member list. The list head itself
/// is stored in this same shape: the value word first, then
/// the next-node pointer.
#[repr(C)]
pub struct TesRegionListNode {
    /// Node value (offset 0); the walk runs while it is
    /// non-null.
    pub value: *mut u8,
    /// Next node (offset 4 in the original layout).
    pub next: *mut TesRegionListNode,
}

/// The hooks the region teardown uses.
pub struct TesRegionTeardownHooks {
    /// Member teardown entry, run on the member at offset
    /// 0x18 when it is non-null.
    pub member_destroy: ObjectTeardownFn,
    /// Shared list-head teardown entry, run on each spliced
    /// node and finally on the list head itself.
    pub list_head_teardown: ObjectTeardownFn,
    /// Value teardown entry, run on each popped list value.
    pub value_destroy: ObjectTeardownFn,
    /// Memory manager block release.
    pub memory_free: MemoryFreeFn,
    /// TES form base teardown, tail-called last with the
    /// object.
    pub form_base_destroy: ObjectTeardownFn,
}

/// State of a region object.
#[repr(C)]
pub struct TesRegionState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Bytes the destructor never touches (offsets 0x04..0x18).
    pub reserved_0x04: [u8; 20],
    /// Member (offset 0x18); torn down and released when
    /// non-null. The slot itself is never written.
    pub member_0x18: *mut u8,
    /// List head storage (offset 0x1c); walked, then torn down
    /// and released when non-null. The slot itself is never
    /// written.
    pub list_head_0x1c: *mut TesRegionListNode,
}

impl TesRegionState {
    /// An empty object: no table word and null members.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 20],
            member_0x18: ptr::null_mut(),
            list_head_0x1c: ptr::null_mut(),
        }
    }
}

/// Teardown for the region. The steps run in exactly this
/// order:
///
/// 1. The own table word is stored at offset 0.
/// 2. When the member at offset 0x18 is non-null, its teardown
///    entry runs on it and it is released through the memory
///    manager.
/// 3. The list walk: while the list head's value word is
///    non-null, one step runs — when the head's next node
///    exists, that node's value and next pointer are spliced
///    into the head, the node's own next word is zeroed, the
///    list-head teardown runs on the node and the node is
///    released; when there is no next node, the head's value
///    word is zeroed instead. Then, when the value the head
///    held at the start of the step is non-null, its teardown
///    entry runs on it and it is released. The head pointer is
///    reloaded from offset 0x1c for every step.
/// 4. When the list head pointer is non-null, the list-head
///    teardown runs on it and it is released.
/// 5. The TES form base teardown is tail-called with the
///    object.
pub fn destroy_tes_region(state: &mut TesRegionState, hooks: &TesRegionTeardownHooks) {
    let this = state as *mut TesRegionState as *mut u8;
    state.vtable = TES_REGION_TABLE_WORD;
    let member = state.member_0x18;
    if !member.is_null() {
        (hooks.member_destroy)(member);
        (hooks.memory_free)(member);
    }
    let mut head = state.list_head_0x1c;
    if !head.is_null() {
        let mut value = unsafe { (*head).value };
        if !value.is_null() {
            loop {
                let node = unsafe { (*head).next };
                if !node.is_null() {
                    let node_value = unsafe { (*node).value };
                    let node_next = unsafe { (*node).next };
                    unsafe {
                        (*head).next = node_next;
                        (*head).value = node_value;
                        (*node).next = ptr::null_mut();
                    }
                    (hooks.list_head_teardown)(node as *mut u8);
                    (hooks.memory_free)(node as *mut u8);
                } else {
                    unsafe {
                        (*head).value = ptr::null_mut();
                    }
                }
                if !value.is_null() {
                    (hooks.value_destroy)(value);
                    (hooks.memory_free)(value);
                }
                head = state.list_head_0x1c;
                value = unsafe { (*head).value };
                if value.is_null() {
                    break;
                }
            }
        }
    }
    let list = state.list_head_0x1c;
    if !list.is_null() {
        (hooks.list_head_teardown)(list as *mut u8);
        (hooks.memory_free)(list as *mut u8);
    }
    (hooks.form_base_destroy)(this);
}

// ----------------------------------------------------------------
// TES region list
// ----------------------------------------------------------------

/// Own class table word of the region list class.
pub const TES_REGION_LIST_TABLE_WORD: usize = 0xdc3ad4;

/// Number of pointer pairs in the region list global block.
pub const REGION_LIST_GLOBAL_PAIR_COUNT: usize = 8;

/// The region list global block: a counter word followed in
/// memory by eight pairs of global pointers. When the counter
/// reaches zero the pairs are torn down in address order.
pub struct TesRegionListGlobals {
    /// Counter word; decremented once per teardown whose
    /// owner flag byte is set.
    pub counter: u32,
    /// The eight global pointer pairs, in address order.
    pub pairs: [[*mut u8; 2]; REGION_LIST_GLOBAL_PAIR_COUNT],
}

impl TesRegionListGlobals {
    /// A zeroed block: counter zero and all pairs null.
    pub const fn new() -> Self {
        Self {
            counter: 0,
            pairs: [[ptr::null_mut(); 2]; REGION_LIST_GLOBAL_PAIR_COUNT],
        }
    }
}

/// The hooks the region list teardown uses.
pub struct TesRegionListTeardownHooks {
    /// Shared region-list element entry, called first with the
    /// object itself.
    pub element_hook: ObjectTeardownFn,
    /// Deleting entry run on each non-null global pair slot
    /// when the counter reaches zero, with the deleting flag
    /// one.
    pub pair_deleting_call: DeletingCallFn,
    /// Shared list-head teardown entry, run last on the list
    /// sub-object at offset 4.
    pub list_head_teardown: ObjectTeardownFn,
}

/// State of a region list object.
#[repr(C)]
pub struct TesRegionListState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// List sub-object value word (offset 4); only the
    /// sub-object address is handed to the list-head teardown.
    pub list_value_0x04: *mut u8,
    /// List sub-object next word (offset 8).
    pub list_next_0x08: *mut u8,
    /// Flag byte (offset 0x0c); the global counter step runs
    /// only when it is non-zero.
    pub flag_0x0c: u8,
    /// Bytes the destructor never touches (offsets 0x0d..0x14).
    pub reserved_0x0d: [u8; 7],
}

impl TesRegionListState {
    /// An empty object: no table word, an empty list and a
    /// clear flag byte.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            list_value_0x04: ptr::null_mut(),
            list_next_0x08: ptr::null_mut(),
            flag_0x0c: 0,
            reserved_0x0d: [0; 7],
        }
    }
}

/// Teardown for the region list. The steps run in exactly
/// this order:
///
/// 1. The own table word is stored at offset 0.
/// 2. The shared element entry runs with the object.
/// 3. When the flag byte at offset 0x0c is non-zero, the
///    global counter is decremented by one; when it thereby
///    reaches zero, each of the eight global pointer pairs is
///    visited in address order, first slot then second: a
///    non-null slot is zeroed and its deleting entry runs on
///    the pointer with the deleting flag one.
/// 4. The list-head teardown runs on the sub-object at
///    offset 4. There is no form base tail in this body.
pub fn destroy_tes_region_list(
    state: &mut TesRegionListState,
    globals: &mut TesRegionListGlobals,
    hooks: &TesRegionListTeardownHooks,
) {
    let this = state as *mut TesRegionListState as *mut u8;
    state.vtable = TES_REGION_LIST_TABLE_WORD;
    (hooks.element_hook)(this);
    if state.flag_0x0c != 0 {
        globals.counter = globals.counter.wrapping_sub(1);
        if globals.counter == 0 {
            for pair in globals.pairs.iter_mut() {
                for slot in pair.iter_mut() {
                    let pointer = *slot;
                    if !pointer.is_null() {
                        *slot = ptr::null_mut();
                        (hooks.pair_deleting_call)(pointer, 1);
                    }
                }
            }
        }
    }
    (hooks.list_head_teardown)(unsafe { this.add(0x04) });
}

// ----------------------------------------------------------------
// TES climate
// ----------------------------------------------------------------

/// Own class table word of the climate class.
pub const TES_CLIMATE_TABLE_WORD: usize = 0xdcbe94;

/// Address of the per-element teardown entry the climate's
/// vector deleting iterator runs over its member array.
pub const CLIMATE_ARRAY_ELEMENT_TEARDOWN: usize = 0x45bd00;

/// Element size of the climate member array.
pub const CLIMATE_ARRAY_ELEMENT_SIZE: u32 = 0x0c;

/// Element count of the climate member array.
pub const CLIMATE_ARRAY_ELEMENT_COUNT: u32 = 2;

/// The hooks the climate teardown uses.
pub struct TesClimateTeardownHooks {
    /// Shared vector teardown entry, called first with the
    /// object itself.
    pub vector_teardown: VectorTeardownFn,
    /// Vector deleting-iterator entry, run over the member
    /// array at offset 0x38.
    pub vector_deleting_iterator: VectorDeletingIteratorFn,
    /// Member teardown entry, run on the sub-object at
    /// offset 0x30.
    pub member_destroy_0x30: ObjectTeardownFn,
    /// Shared form-member teardown entry, run on the
    /// sub-object at offset 0x18.
    pub shared_member_destroy: ObjectTeardownFn,
    /// TES form base teardown, tail-called last with the
    /// object.
    pub form_base_destroy: ObjectTeardownFn,
}

/// State of a climate object. The destructor writes only the
/// table word and hands member sub-objects to its hooks.
#[repr(C)]
pub struct TesClimateState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Bytes the destructor never touches (offsets 0x04..0x40);
    /// the member sub-objects and the member array live here,
    /// addressed by offset from the object.
    pub reserved_0x04: [u8; 60],
}

impl TesClimateState {
    /// An empty object: no table word.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 60],
        }
    }
}

/// Teardown for the climate. The steps run in exactly this
/// order:
///
/// 1. The own table word is stored at offset 0.
/// 2. The shared vector teardown runs with the object.
/// 3. The vector deleting iterator runs over the array at
///    offset 0x38 with element size 0x0c, count 2 and the
///    shared form-member entry as the element teardown.
/// 4. The member teardown runs on the sub-object at
///    offset 0x30.
/// 5. The shared form-member teardown runs on the sub-object
///    at offset 0x18.
/// 6. The TES form base teardown is tail-called with the
///    object.
pub fn destroy_tes_climate(state: &mut TesClimateState, hooks: &TesClimateTeardownHooks) {
    let this = state as *mut TesClimateState as *mut u8;
    state.vtable = TES_CLIMATE_TABLE_WORD;
    (hooks.vector_teardown)(this);
    (hooks.vector_deleting_iterator)(
        unsafe { this.add(0x38) },
        CLIMATE_ARRAY_ELEMENT_SIZE,
        CLIMATE_ARRAY_ELEMENT_COUNT,
        CLIMATE_ARRAY_ELEMENT_TEARDOWN,
    );
    (hooks.member_destroy_0x30)(unsafe { this.add(0x30) });
    (hooks.shared_member_destroy)(unsafe { this.add(0x18) });
    (hooks.form_base_destroy)(this);
}

// ----------------------------------------------------------------
// TES image-space modifier
// ----------------------------------------------------------------

/// Own class table word of the image-space modifier class.
pub const TES_IMAGE_SPACE_MODIFIER_TABLE_WORD: usize = 0xdcc344;

/// Address of the first per-entry teardown entry, which is
/// also the element teardown of the body's vector deleting
/// iterator.
pub const IMAGE_SPACE_MODIFIER_ENTRY_TEARDOWN: usize = 0x4c4e20;

/// Member offsets torn down by the first entry teardown, in
/// body order. The two offsets torn down by the second entry
/// teardown sit between the two groups.
pub const IMAGE_SPACE_MODIFIER_FIRST_GROUP_OFFSETS: [usize; 9] = [
    0x634, 0x61c, 0x604, 0x5ec, 0x5d4, 0x5bc, 0x5a4, 0x58c, 0x574,
];

/// Member offsets torn down by the second entry teardown, in
/// body order.
pub const IMAGE_SPACE_MODIFIER_SECOND_GROUP_OFFSETS: [usize; 2] = [0x550, 0x52c];

/// Member offsets torn down by the first entry teardown after
/// the second group, in body order.
pub const IMAGE_SPACE_MODIFIER_THIRD_GROUP_OFFSETS: [usize; 2] = [0x514, 0x4fc];

/// Element size of the modifier entry array.
pub const IMAGE_SPACE_MODIFIER_ARRAY_ELEMENT_SIZE: u32 = 0x18;

/// Element count of the modifier entry array.
pub const IMAGE_SPACE_MODIFIER_ARRAY_ELEMENT_COUNT: u32 = 0x2a;

/// The hooks the image-space modifier teardown uses.
pub struct TesImageSpaceModifierTeardownHooks {
    /// Head entry, called first with the object itself.
    pub head_hook: ObjectTeardownFn,
    /// First per-entry teardown entry, run on eleven member
    /// sub-objects and used as the array element teardown.
    pub entry_teardown_first: ObjectTeardownFn,
    /// Second per-entry teardown entry, run on two member
    /// sub-objects between the first entry's two groups.
    pub entry_teardown_second: ObjectTeardownFn,
    /// Vector deleting-iterator entry, run over the entry
    /// array at offset 0x10c.
    pub vector_deleting_iterator: VectorDeletingIteratorFn,
    /// TES form base teardown, tail-called last with the
    /// object.
    pub form_base_destroy: ObjectTeardownFn,
}

/// State of an image-space modifier object. The destructor
/// writes only the table word and hands member sub-objects to
/// its hooks by offset.
#[repr(C)]
pub struct TesImageSpaceModifierState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Bytes the destructor never touches
    /// (offsets 0x04..0x64c); the member sub-objects and the
    /// entry array live here, addressed by offset.
    pub reserved_0x04: [u8; 0x648],
}

impl TesImageSpaceModifierState {
    /// An empty object: no table word.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 0x648],
        }
    }
}

/// Teardown for the image-space modifier. The steps run in
/// exactly this order; the member sequence is a fixed
/// sequence in the body, not a loop:
///
/// 1. The own table word is stored at offset 0.
/// 2. The head entry runs with the object.
/// 3. The first entry teardown runs on the members at
///    0x634, 0x61c, 0x604, 0x5ec, 0x5d4, 0x5bc, 0x5a4, 0x58c
///    and 0x574, in that order.
/// 4. The second entry teardown runs on the members at
///    0x550 and 0x52c.
/// 5. The first entry teardown runs on the members at 0x514
///    and 0x4fc.
/// 6. The vector deleting iterator runs over the array at
///    offset 0x10c with element size 0x18, count 0x2a and the
///    first entry teardown as the element teardown.
/// 7. The TES form base teardown is tail-called with the
///    object.
pub fn destroy_tes_image_space_modifier(
    state: &mut TesImageSpaceModifierState,
    hooks: &TesImageSpaceModifierTeardownHooks,
) {
    let this = state as *mut TesImageSpaceModifierState as *mut u8;
    state.vtable = TES_IMAGE_SPACE_MODIFIER_TABLE_WORD;
    (hooks.head_hook)(this);
    for offset in IMAGE_SPACE_MODIFIER_FIRST_GROUP_OFFSETS {
        (hooks.entry_teardown_first)(unsafe { this.add(offset) });
    }
    for offset in IMAGE_SPACE_MODIFIER_SECOND_GROUP_OFFSETS {
        (hooks.entry_teardown_second)(unsafe { this.add(offset) });
    }
    for offset in IMAGE_SPACE_MODIFIER_THIRD_GROUP_OFFSETS {
        (hooks.entry_teardown_first)(unsafe { this.add(offset) });
    }
    (hooks.vector_deleting_iterator)(
        unsafe { this.add(0x10c) },
        IMAGE_SPACE_MODIFIER_ARRAY_ELEMENT_SIZE,
        IMAGE_SPACE_MODIFIER_ARRAY_ELEMENT_COUNT,
        IMAGE_SPACE_MODIFIER_ENTRY_TEARDOWN,
    );
    (hooks.form_base_destroy)(this);
}

// ----------------------------------------------------------------
// TES landscape object
// ----------------------------------------------------------------

/// Own class table word of the landscape object class.
pub const TES_OBJECT_LAND_TABLE_WORD: usize = 0xdcc5ec;

/// Base class table word stored at offset 0x18.
pub const TES_OBJECT_LAND_BASE_TABLE_WORD: usize = 0xdcc5e4;

/// The landscape global block, in address order: four array
/// slots, five single slots, a flag byte, a counter word, two
/// deleting-destroy pointers and one reference-counted
/// pointer. The gated part of the landscape teardown runs
/// over this block when the counter reaches zero.
pub struct LandscapeGlobals {
    /// Four array slots, released in address order.
    pub array_slots: [*mut u8; 4],
    /// Five single slots, released in address order before
    /// the array slots.
    pub single_slots: [*mut u8; 5],
    /// Flag byte; cleared inside the gated part.
    pub flag_byte: u8,
    /// Counter word; decremented by one on every teardown.
    pub counter: u32,
    /// First deleting-destroy pointer; destroyed through its
    /// table entry at offset 0x10 with flag one, then cleared.
    pub destroy_ptr_first: *mut u8,
    /// Second deleting-destroy pointer; destroyed the same
    /// way, then cleared.
    pub destroy_ptr_second: *mut u8,
    /// Reference-counted pointer; its count word sits at
    /// offset 4. When the interlocked decrement reaches zero
    /// its table entry at offset 4 runs, and the slot is
    /// cleared.
    pub refcounted_ptr: *mut u8,
}

impl LandscapeGlobals {
    /// A zeroed block: all slots null, flag clear, counter
    /// zero.
    pub const fn new() -> Self {
        Self {
            array_slots: [ptr::null_mut(); 4],
            single_slots: [ptr::null_mut(); 5],
            flag_byte: 0,
            counter: 0,
            destroy_ptr_first: ptr::null_mut(),
            destroy_ptr_second: ptr::null_mut(),
            refcounted_ptr: ptr::null_mut(),
        }
    }
}

/// The hooks the landscape object teardown uses.
pub struct TesObjectLandTeardownHooks {
    /// Land-grid entry, called first with the object itself.
    pub land_grid_hook: ObjectTeardownFn,
    /// Memory manager block release, run on every global slot
    /// inside the gated part, unconditionally.
    pub memory_free: MemoryFreeFn,
    /// Interlocked decrement import, run on a counter word.
    pub interlocked_decrement: InterlockedDecrementFn,
    /// Table entry at offset 4 of the reference-counted global
    /// pointer, run on it when its count reaches zero; it
    /// takes no argument beyond the object.
    pub refcounted_release: ObjectTeardownFn,
    /// Table entry at offset 0x10 of a global destroy pointer,
    /// run on it with the deleting flag one.
    pub global_deleting_call: DeletingCallFn,
    /// Shared vector teardown entry, called with the object
    /// after the gated part.
    pub vector_teardown: VectorTeardownFn,
    /// Deleting entry of the member at offset 0x24, run on it
    /// with the deleting flag one when its count reaches zero.
    pub member_deleting_call: DeletingCallFn,
    /// TES form base teardown, tail-called last with the
    /// object.
    pub form_base_destroy: ObjectTeardownFn,
}

/// State of a landscape object.
#[repr(C)]
pub struct TesObjectLandState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Bytes the destructor never touches (offsets 0x04..0x18).
    pub reserved_0x04: [u8; 20],
    /// Second table word (offset 0x18).
    pub vtable_0x18: usize,
    /// Bytes the destructor never touches (offsets 0x1c..0x24).
    pub reserved_0x1c: [u8; 8],
    /// Reference-counted member (offset 0x24); its count word
    /// sits at offset 8. The slot itself is never written.
    pub member_0x24: *mut u8,
}

impl TesObjectLandState {
    /// An empty object: no table words and a null member.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 20],
            vtable_0x18: 0,
            reserved_0x1c: [0; 8],
            member_0x24: ptr::null_mut(),
        }
    }
}

/// Teardown for the landscape object. The steps run in
/// exactly this order:
///
/// 1. The own table word is stored at offset 0 and the base
///    table word at offset 0x18.
/// 2. The land-grid entry runs with the object.
/// 3. The global counter is decremented by one. Only when it
///    thereby reaches zero does the gated part run:
///    a. The five single global slots are released through
///       the memory manager in address order, then the four
///       array slots in address order — all unconditionally.
///    b. The global flag byte is cleared.
///    c. When the reference-counted global pointer is
///       non-null, the interlocked decrement runs on its
///       count word at offset 4; when that reaches zero, its
///       release entry runs on it. The slot is then cleared.
///    d. The first global destroy pointer is loaded; when
///       non-null, its deleting entry runs on it with flag
///       one. The second pointer is loaded, the first slot is
///       cleared, and when the second is non-null its
///       deleting entry runs on it with flag one. The second
///       slot is then cleared.
/// 4. The shared vector teardown runs with the object.
/// 5. When the member at offset 0x24 is non-null, the
///    interlocked decrement runs on its count word at
///    offset 8; when that reaches zero, its deleting entry
///    runs on it with flag one.
/// 6. The TES form base teardown is tail-called with the
///    object.
pub fn destroy_tes_object_land(
    state: &mut TesObjectLandState,
    globals: &mut LandscapeGlobals,
    hooks: &TesObjectLandTeardownHooks,
) {
    let this = state as *mut TesObjectLandState as *mut u8;
    state.vtable = TES_OBJECT_LAND_TABLE_WORD;
    state.vtable_0x18 = TES_OBJECT_LAND_BASE_TABLE_WORD;
    (hooks.land_grid_hook)(this);
    globals.counter = globals.counter.wrapping_sub(1);
    if globals.counter == 0 {
        for slot in globals.single_slots {
            (hooks.memory_free)(slot);
        }
        for slot in globals.array_slots {
            (hooks.memory_free)(slot);
        }
        let refcounted = globals.refcounted_ptr;
        globals.flag_byte = 0;
        if !refcounted.is_null() {
            let count_word = unsafe { (refcounted as *mut u32).add(1) };
            if (hooks.interlocked_decrement)(count_word) == 0 {
                (hooks.refcounted_release)(refcounted);
            }
            globals.refcounted_ptr = ptr::null_mut();
        }
        let first = globals.destroy_ptr_first;
        if !first.is_null() {
            (hooks.global_deleting_call)(first, 1);
        }
        let second = globals.destroy_ptr_second;
        globals.destroy_ptr_first = ptr::null_mut();
        if !second.is_null() {
            (hooks.global_deleting_call)(second, 1);
        }
        globals.destroy_ptr_second = ptr::null_mut();
    }
    (hooks.vector_teardown)(this);
    let member = state.member_0x24;
    if !member.is_null() {
        let count_word = unsafe { (member as *mut u32).add(2) };
        if (hooks.interlocked_decrement)(count_word) == 0 {
            (hooks.member_deleting_call)(member, 1);
        }
    }
    (hooks.form_base_destroy)(this);
}

// ----------------------------------------------------------------
// TES quest
// ----------------------------------------------------------------

/// Own class table word of the quest class.
pub const TES_QUEST_TABLE_WORD: usize = 0xde5364;

/// Table word stored at offset 0x18.
pub const TES_QUEST_TABLE_WORD_0X18: usize = 0xde534c;

/// Table word stored at offset 0x24.
pub const TES_QUEST_TABLE_WORD_0X24: usize = 0xde532c;

/// Table word stored at offset 0x30.
pub const TES_QUEST_TABLE_WORD_0X30: usize = 0xde5318;

/// The hooks the quest teardown uses.
pub struct TesQuestTeardownHooks {
    /// First entry of the sub-object at offset 0x54.
    pub sub_object_first: ObjectTeardownFn,
    /// First own entry, called with the object.
    pub own_first: ObjectTeardownFn,
    /// Second own entry, called with the object.
    pub own_second: ObjectTeardownFn,
    /// Member teardown entry, run on the member at offset
    /// 0x5c when it is non-null.
    pub member_destroy_0x5c: ObjectTeardownFn,
    /// Memory manager block release.
    pub memory_free: MemoryFreeFn,
    /// Second entry of the sub-object at offset 0x54.
    pub sub_object_second: ObjectTeardownFn,
    /// Shared list-head teardown entry, run on the sub-objects
    /// at offsets 0x4c and 0x44, in that order.
    pub list_head_teardown: ObjectTeardownFn,
    /// Shared form-member teardown entry, run on the
    /// sub-object at offset 0x24.
    pub shared_member_destroy: ObjectTeardownFn,
    /// TES form base teardown, tail-called last with the
    /// object.
    pub form_base_destroy: ObjectTeardownFn,
}

/// State of a quest object.
#[repr(C)]
pub struct TesQuestState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Bytes the destructor never touches (offsets 0x04..0x18).
    pub reserved_0x04: [u8; 20],
    /// Sub-object table word (offset 0x18).
    pub vtable_0x18: usize,
    /// Bytes the destructor never touches (offsets 0x1c..0x24).
    pub reserved_0x1c: [u8; 8],
    /// Sub-object table word (offset 0x24); the sub-object is
    /// handed to the shared member teardown.
    pub vtable_0x24: usize,
    /// Bytes the destructor never touches (offsets 0x28..0x30).
    pub reserved_0x28: [u8; 8],
    /// Sub-object table word (offset 0x30).
    pub vtable_0x30: usize,
    /// Member pointer (offset 0x34); released when non-null,
    /// then the slot is zeroed.
    pub member_0x34: *mut u8,
    /// Word at offset 0x38; zeroed near the end of the body.
    pub word_0x38: u16,
    /// Word at offset 0x3a; zeroed before the word at 0x38.
    pub word_0x3a: u16,
    /// Bytes the destructor never touches (offsets 0x3c..0x54);
    /// the list sub-objects at 0x44 and 0x4c live here,
    /// addressed by offset.
    pub reserved_0x3c: [u8; 24],
    /// Bytes of the sub-object at offset 0x54; only its
    /// address is handed to its two entries.
    pub reserved_0x54: [u8; 8],
    /// Member (offset 0x5c); torn down and released when
    /// non-null, then the slot is zeroed.
    pub member_0x5c: *mut u8,
    /// Member pointer (offset 0x64); released when non-null,
    /// then the slot is zeroed.
    pub member_0x64: *mut u8,
    /// Word at offset 0x68; zeroed after the word at 0x6a.
    pub word_0x68: u16,
    /// Word at offset 0x6a; zeroed before the word at 0x68.
    pub word_0x6a: u16,
}

impl TesQuestState {
    /// An empty object: no table words, null members and zero
    /// words.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 20],
            vtable_0x18: 0,
            reserved_0x1c: [0; 8],
            vtable_0x24: 0,
            reserved_0x28: [0; 8],
            vtable_0x30: 0,
            member_0x34: ptr::null_mut(),
            word_0x38: 0,
            word_0x3a: 0,
            reserved_0x3c: [0; 24],
            reserved_0x54: [0; 8],
            member_0x5c: ptr::null_mut(),
            member_0x64: ptr::null_mut(),
            word_0x68: 0,
            word_0x6a: 0,
        }
    }
}

/// Teardown for the quest. The steps run in exactly this
/// order:
///
/// 1. The four table words are stored at offsets 0, 0x18,
///    0x24 and 0x30.
/// 2. The sub-object at offset 0x54 runs its first entry, then
///    the object's two own entries run in order.
/// 3. When the member at offset 0x5c is non-null, its teardown
///    entry runs on it and it is released; the slot is zeroed
///    either way afterwards (the zero store is inside the
///    non-null branch in the body, so a null slot is simply
///    left as it is — it already reads null).
/// 4. When the member at offset 0x64 is non-null it is
///    released; then the slot is zeroed and the words at
///    0x6a and 0x68 are zeroed, in that order — these stores
///    run whether or not the member was present.
/// 5. The sub-object at offset 0x54 runs its second entry.
/// 6. The list-head teardown runs on the sub-objects at
///    offsets 0x4c and 0x44, in that order.
/// 7. When the member at offset 0x34 is non-null it is
///    released; then the slot is zeroed and the words at
///    0x3a and 0x38 are zeroed, in that order — again whether
///    or not the member was present.
/// 8. The shared form-member teardown runs on the sub-object
///    at offset 0x24.
/// 9. The TES form base teardown is tail-called with the
///    object.
pub fn destroy_tes_quest(state: &mut TesQuestState, hooks: &TesQuestTeardownHooks) {
    let this = state as *mut TesQuestState as *mut u8;
    state.vtable = TES_QUEST_TABLE_WORD;
    state.vtable_0x18 = TES_QUEST_TABLE_WORD_0X18;
    state.vtable_0x24 = TES_QUEST_TABLE_WORD_0X24;
    state.vtable_0x30 = TES_QUEST_TABLE_WORD_0X30;
    let sub_object = unsafe { this.add(0x54) };
    (hooks.sub_object_first)(sub_object);
    (hooks.own_first)(this);
    (hooks.own_second)(this);
    let member = state.member_0x5c;
    if !member.is_null() {
        (hooks.member_destroy_0x5c)(member);
        (hooks.memory_free)(member);
        state.member_0x5c = ptr::null_mut();
    }
    let member = state.member_0x64;
    if !member.is_null() {
        (hooks.memory_free)(member);
    }
    state.member_0x64 = ptr::null_mut();
    state.word_0x6a = 0;
    state.word_0x68 = 0;
    (hooks.sub_object_second)(sub_object);
    (hooks.list_head_teardown)(unsafe { this.add(0x4c) });
    (hooks.list_head_teardown)(unsafe { this.add(0x44) });
    let member = state.member_0x34;
    if !member.is_null() {
        (hooks.memory_free)(member);
    }
    state.member_0x34 = ptr::null_mut();
    state.word_0x3a = 0;
    state.word_0x38 = 0;
    (hooks.shared_member_destroy)(unsafe { this.add(0x24) });
    (hooks.form_base_destroy)(this);
}

// ----------------------------------------------------------------
// TES water listener
// ----------------------------------------------------------------

/// Own class table word of the water listener class.
pub const TES_WATER_LISTENER_TABLE_WORD: usize = 0xde75e0;

/// Table word stored at offset 0x14.
pub const TES_WATER_LISTENER_TABLE_WORD_0X14: usize = 0xde75d0;

/// Signature of the water listener family entry: it receives
/// the object and three argument words, all zero in this body.
pub type WaterListenerFamilyFn = fn(*mut u8, u32, u32, u32);

/// The hooks the water listener teardown uses.
pub struct TesWaterListenerTeardownHooks {
    /// Own-family entry, called first with the object and
    /// three zero arguments.
    pub family_hook: WaterListenerFamilyFn,
    /// Memory manager block release, run on the member at
    /// offset 0x20 unconditionally.
    pub memory_free: MemoryFreeFn,
    /// Shared listener base entry, run on the sub-object at
    /// offset 0x34.
    pub listener_base_destroy: ObjectTeardownFn,
    /// Teardown entry of the sub-object at offset 0x14.
    pub sub_object_destroy: ObjectTeardownFn,
    /// Final entry, tail-called last with the object. This
    /// family has no TES form base tail.
    pub tail_destroy: ObjectTeardownFn,
}

/// State of a water listener object.
#[repr(C)]
pub struct TesWaterListenerState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Bytes the destructor never touches (offsets 0x04..0x14).
    pub reserved_0x04: [u8; 16],
    /// Sub-object table word (offset 0x14); the sub-object is
    /// handed to its teardown entry by address.
    pub vtable_0x14: usize,
    /// Bytes the destructor never touches (offsets 0x18..0x20).
    pub reserved_0x18: [u8; 8],
    /// Member pointer (offset 0x20); released unconditionally.
    /// The slot itself is never written.
    pub member_0x20: *mut u8,
    /// Bytes the destructor never touches (offsets 0x24..0x34);
    /// the sub-object at 0x34 is addressed by offset.
    pub reserved_0x24: [u8; 16],
}

impl TesWaterListenerState {
    /// An empty object: no table words and a null member.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 16],
            vtable_0x14: 0,
            reserved_0x18: [0; 8],
            member_0x20: ptr::null_mut(),
            reserved_0x24: [0; 16],
        }
    }
}

/// Teardown for the water listener. The steps run in exactly
/// this order:
///
/// 1. The own table word is stored at offset 0 and the second
///    table word at offset 0x14.
/// 2. The own-family entry runs with the object and three zero
///    arguments.
/// 3. The member pointer at offset 0x20 is released through
///    the memory manager — unconditionally, even when null.
/// 4. The shared listener base entry runs on the sub-object
///    at offset 0x34.
/// 5. The sub-object teardown runs on the sub-object at
///    offset 0x14.
/// 6. The final entry is tail-called with the object.
pub fn destroy_tes_water_listener(
    state: &mut TesWaterListenerState,
    hooks: &TesWaterListenerTeardownHooks,
) {
    let this = state as *mut TesWaterListenerState as *mut u8;
    state.vtable = TES_WATER_LISTENER_TABLE_WORD;
    state.vtable_0x14 = TES_WATER_LISTENER_TABLE_WORD_0X14;
    (hooks.family_hook)(this, 0, 0, 0);
    (hooks.memory_free)(state.member_0x20);
    (hooks.listener_base_destroy)(unsafe { this.add(0x34) });
    (hooks.sub_object_destroy)(unsafe { this.add(0x14) });
    (hooks.tail_destroy)(this);
}

// ----------------------------------------------------------------
// TES package
// ----------------------------------------------------------------

/// Own class table word of the package class.
pub const TES_PACKAGE_TABLE_WORD: usize = 0xdfe6ec;

/// Address of the manager object the registration entry is
/// called on.
pub const TES_PACKAGE_MANAGER_ADDRESS: usize = 0x107c0a0;

/// Package type byte that always passes the registration gate.
pub const TES_PACKAGE_TYPE_ALWAYS_FIRST: u8 = 0x15;

/// Package type byte that always passes the registration gate.
pub const TES_PACKAGE_TYPE_ALWAYS_SECOND: u8 = 0x17;

/// Flag bit cleared in the word at offset 0x1c when the
/// singleton query returns non-zero.
pub const TES_PACKAGE_FLAG_BIT_TO_CLEAR: u32 = 0x800;

/// The package body's two global inputs. Both are reads only:
/// a flag byte inside the TES singleton and a flags word
/// inside a second global object. The body never writes a
/// global.
pub struct TesPackageGlobalInputs {
    /// The TES singleton pointer, handed to the singleton
    /// query entry.
    pub singleton: *mut u8,
    /// Flag byte read from the singleton at offset 0x5a9; the
    /// registration step runs only when it is zero.
    pub singleton_flag_byte: u8,
    /// Flags word read from the second global object at
    /// offset 0x244; bit 1 of its halved value gates the
    /// registration call.
    pub watched_flags: u32,
}

/// Signature of the registration entry: it is called on the
/// manager object and receives the package object.
pub type PackageRegisterFn = fn(*mut u8, *mut u8);

/// Signature of the singleton query entry: it is called on
/// the singleton, receives a word argument and returns a byte
/// result.
pub type PackageSingletonQueryFn = fn(*mut u8, u32) -> u8;

/// The hooks the package teardown uses.
pub struct TesPackageTeardownHooks {
    /// Registration entry, called on the manager object with
    /// the package when the gate passes.
    pub register: PackageRegisterFn,
    /// Singleton query entry, called on the singleton with the
    /// word at offset 0x0c.
    pub singleton_query: PackageSingletonQueryFn,
    /// Own entry, called with the object after the query step.
    pub own_hook: ObjectTeardownFn,
    /// Package-data teardown entry, run on the sub-objects at
    /// offsets 0x6c, 0x5c and 0x4c, in that order.
    pub package_data_teardown: ObjectTeardownFn,
    /// Shared entry, run on the sub-object at offset 0x40.
    pub shared_hook: ObjectTeardownFn,
    /// Shared vector teardown entry, run on the sub-object at
    /// offset 0x38.
    pub vector_teardown: VectorTeardownFn,
    /// TES form base teardown, tail-called last with the
    /// object.
    pub form_base_destroy: ObjectTeardownFn,
}

/// State of a package object.
#[repr(C)]
pub struct TesPackageState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Bytes the destructor never touches (offsets 0x04..0x0c).
    pub reserved_0x04: [u8; 8],
    /// Query argument word (offset 0x0c); read once, never
    /// written.
    pub query_arg_0x0c: u32,
    /// Bytes the destructor never touches (offsets 0x10..0x1c).
    pub reserved_0x10: [u8; 12],
    /// Flags word (offset 0x1c); bit 0x800 is cleared when the
    /// singleton query returns non-zero.
    pub flags_0x1c: u32,
    /// Package type byte (offset 0x20); read by the
    /// registration gate, never written.
    pub type_byte_0x20: u8,
    /// Bytes the destructor never touches (offsets 0x21..0x7c);
    /// the sub-objects at 0x38, 0x40, 0x4c, 0x5c and 0x6c live
    /// here, addressed by offset.
    pub reserved_0x21: [u8; 0x5b],
    /// Counter word (offset 0x7c); incremented before the
    /// registration gate and decremented after it, inside the
    /// singleton-flag branch only.
    pub counter_0x7c: u32,
}

impl TesPackageState {
    /// An empty object: no table word and zeroed fields.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 8],
            query_arg_0x0c: 0,
            reserved_0x10: [0; 12],
            flags_0x1c: 0,
            type_byte_0x20: 0,
            reserved_0x21: [0; 0x5b],
            counter_0x7c: 0,
        }
    }
}

/// Teardown for the package. The steps run in exactly this
/// order:
///
/// 1. The own table word is stored at offset 0.
/// 2. When the singleton flag byte is zero: the counter at
///    offset 0x7c is incremented by one; the registration
///    entry runs on the manager object with this object when
///    bit 1 of the halved watched-flags word is set, or the
///    type byte at offset 0x20 is 0x15, or it is 0x17; then
///    the counter is decremented by one.
/// 3. The singleton query runs on the singleton with the word
///    at offset 0x0c; when it returns non-zero, bit 0x800 of
///    the flags word at offset 0x1c is cleared.
/// 4. The own entry runs with the object.
/// 5. The package-data teardown runs on the sub-objects at
///    offsets 0x6c, 0x5c and 0x4c, in that order.
/// 6. The shared entry runs on the sub-object at offset 0x40,
///    then the vector teardown on the sub-object at
///    offset 0x38.
/// 7. The TES form base teardown is tail-called with the
///    object.
pub fn destroy_tes_package(
    state: &mut TesPackageState,
    globals: &TesPackageGlobalInputs,
    hooks: &TesPackageTeardownHooks,
) {
    let this = state as *mut TesPackageState as *mut u8;
    state.vtable = TES_PACKAGE_TABLE_WORD;
    if globals.singleton_flag_byte == 0 {
        state.counter_0x7c = state.counter_0x7c.wrapping_add(1);
        let flag_gate = ((globals.watched_flags >> 1) & 1) != 0;
        if flag_gate
            || state.type_byte_0x20 == TES_PACKAGE_TYPE_ALWAYS_FIRST
            || state.type_byte_0x20 == TES_PACKAGE_TYPE_ALWAYS_SECOND
        {
            (hooks.register)(TES_PACKAGE_MANAGER_ADDRESS as *mut u8, this);
        }
        state.counter_0x7c = state.counter_0x7c.wrapping_sub(1);
    }
    let result = (hooks.singleton_query)(globals.singleton, state.query_arg_0x0c);
    if result != 0 {
        state.flags_0x1c &= !TES_PACKAGE_FLAG_BIT_TO_CLEAR;
    }
    (hooks.own_hook)(this);
    (hooks.package_data_teardown)(unsafe { this.add(0x6c) });
    (hooks.package_data_teardown)(unsafe { this.add(0x5c) });
    (hooks.package_data_teardown)(unsafe { this.add(0x4c) });
    (hooks.shared_hook)(unsafe { this.add(0x40) });
    (hooks.vector_teardown)(unsafe { this.add(0x38) });
    (hooks.form_base_destroy)(this);
}

// ----------------------------------------------------------------
// TES model tree
// ----------------------------------------------------------------

/// Own class table word of the model tree class, stored last
/// among the four table words.
pub const TES_MODEL_TREE_TABLE_WORD: usize = 0xdcaaec;

/// Intermediate table word stored at offset 0x30 right after
/// its member entry runs.
pub const TES_MODEL_TREE_INTERMEDIATE_TABLE_WORD_0X30: usize = 0xdca86c;

/// Final table word stored at offset 0x30.
pub const TES_MODEL_TREE_TABLE_WORD_0X30: usize = 0xdcaac8;

/// Intermediate table word stored at offset 0x48 right after
/// its member entry runs.
pub const TES_MODEL_TREE_INTERMEDIATE_TABLE_WORD_0X48: usize = 0xdcaa70;

/// Final table word stored at offset 0x48.
pub const TES_MODEL_TREE_TABLE_WORD_0X48: usize = 0xdcaaa8;

/// Final table word stored at offset 0x54.
pub const TES_MODEL_TREE_TABLE_WORD_0X54: usize = 0xdcaa94;

/// Word stored at offset 0x5c.
pub const TES_MODEL_TREE_WORD_0X5C: u32 = 0xdbace0;

/// Byte stored at offset 4.
pub const TES_MODEL_TREE_BYTE_0X04: u8 = 0x25;

/// Word stored at offset 0x80.
pub const TES_MODEL_TREE_WORD_0X80: u32 = 0x80;

/// Float stored at offset 0x6c.
pub const TES_MODEL_TREE_FLOAT_0X6C: f32 = 2.5;

/// Float stored at offset 0x70.
pub const TES_MODEL_TREE_FLOAT_0X70: f32 = 5.0;

/// Float stored at offset 0x74.
pub const TES_MODEL_TREE_FLOAT_0X74: f32 = 85.0;

/// Float stored at offset 0x78.
pub const TES_MODEL_TREE_FLOAT_0X78: f32 = 0.5;

/// Float stored at offset 0x7c: the single-precision value
/// whose bits are 0x3f333333.
pub const TES_MODEL_TREE_FLOAT_0X7C: f32 = f32::from_bits(0x3f333333);

/// The model tree global counters. Both are reads only; the
/// body copies them into the object and never writes a
/// global.
pub struct TesModelTreeCounters {
    /// First counter word, copied to offset 0x8c.
    pub first: u32,
    /// Second counter word, copied to offset 0x90.
    pub second: u32,
}

/// The hooks the model tree teardown uses.
pub struct TesModelTreeTeardownHooks {
    /// TES object family entry, called first with the object.
    pub object_family_hook: ObjectTeardownFn,
    /// Member entry run on the sub-object at offset 0x30.
    pub member_hook_0x30: ObjectTeardownFn,
    /// Member entry run on the sub-object at offset 0x48.
    pub member_hook_0x48: ObjectTeardownFn,
    /// Member entry run on the sub-object at offset 0x54.
    pub member_hook_0x54: ObjectTeardownFn,
}

/// State of a model tree object.
#[repr(C)]
pub struct TesModelTreeState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Byte at offset 4; stored as 0x25.
    pub byte_0x04: u8,
    /// Bytes the body never touches (offsets 0x05..0x30).
    pub reserved_0x05: [u8; 0x2b],
    /// Sub-object table word (offset 0x30).
    pub vtable_0x30: usize,
    /// Bytes the body never touches (offsets 0x34..0x48).
    pub reserved_0x34: [u8; 20],
    /// Sub-object table word (offset 0x48).
    pub vtable_0x48: usize,
    /// Bytes the body never touches (offsets 0x4c..0x54).
    pub reserved_0x4c: [u8; 8],
    /// Sub-object table word (offset 0x54).
    pub vtable_0x54: usize,
    /// Word at offset 0x5c; stored as 0xdbace0.
    pub word_0x5c: u32,
    /// Word at offset 0x60; zeroed.
    pub word_0x60: u32,
    /// Word at offset 0x64; zeroed.
    pub word_0x64: u16,
    /// Word at offset 0x66; zeroed.
    pub word_0x66: u16,
    /// Word at offset 0x68; zeroed.
    pub word_0x68: u16,
    /// Word at offset 0x6a; stored as one.
    pub word_0x6a: u16,
    /// Float at offset 0x6c; stored as 2.5.
    pub float_0x6c: f32,
    /// Float at offset 0x70; stored as 5.0.
    pub float_0x70: f32,
    /// Float at offset 0x74; stored as 85.0.
    pub float_0x74: f32,
    /// Float at offset 0x78; stored as 0.5.
    pub float_0x78: f32,
    /// Float at offset 0x7c; stored as the bits 0x3f333333.
    pub float_0x7c: f32,
    /// Word at offset 0x80; stored as 0x80.
    pub word_0x80: u32,
    /// Float at offset 0x84; stored as 1.0.
    pub float_0x84: f32,
    /// Float at offset 0x88; stored as 1.0.
    pub float_0x88: f32,
    /// Word at offset 0x8c; copied from the first global
    /// counter.
    pub counter_copy_0x8c: u32,
    /// Word at offset 0x90; copied from the second global
    /// counter.
    pub counter_copy_0x90: u32,
}

impl TesModelTreeState {
    /// An empty object: no table words and zeroed fields.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            byte_0x04: 0,
            reserved_0x05: [0; 0x2b],
            vtable_0x30: 0,
            reserved_0x34: [0; 20],
            vtable_0x48: 0,
            reserved_0x4c: [0; 8],
            vtable_0x54: 0,
            word_0x5c: 0,
            word_0x60: 0,
            word_0x64: 0,
            word_0x66: 0,
            word_0x68: 0,
            word_0x6a: 0,
            float_0x6c: 0.0,
            float_0x70: 0.0,
            float_0x74: 0.0,
            float_0x78: 0.0,
            float_0x7c: 0.0,
            word_0x80: 0,
            float_0x84: 0.0,
            float_0x88: 0.0,
            counter_copy_0x8c: 0,
            counter_copy_0x90: 0,
        }
    }
}

/// Teardown for the model tree. This body has no base tail:
/// after its three member entries it is a field-reset
/// sequence. The steps run in exactly this order:
///
/// 1. The object family entry runs with the object.
/// 2. The member entry runs on the sub-object at offset
///    0x30; the intermediate table word 0xdca86c is stored
///    there.
/// 3. The member entry runs on the sub-object at offset
///    0x48; the intermediate table word 0xdcaa70 is stored
///    there.
/// 4. The member entry runs on the sub-object at offset
///    0x54.
/// 5. The final table words are stored at offsets 0, 0x30,
///    0x48 and 0x54, in that order.
/// 6. The word at 0x6a is stored as one, the word at 0x5c as
///    0xdbace0, the words at 0x64, 0x66 and 0x68 are zeroed
///    and the word at 0x60 is zeroed, in that order.
/// 7. The float 2.5 is stored at 0x6c, the byte 0x25 at
///    offset 4, the float 5.0 at 0x70, the word 0x80 at
///    0x80, the float 85.0 at 0x74, the float 0.5 at 0x78 and
///    the float with bits 0x3f333333 at 0x7c, in that order.
/// 8. The float 1.0 is stored at both 0x84 and 0x88.
/// 9. The two global counters are copied to offsets 0x8c and
///    0x90.
pub fn destroy_tes_model_tree(
    state: &mut TesModelTreeState,
    counters: &TesModelTreeCounters,
    hooks: &TesModelTreeTeardownHooks,
) {
    let this = state as *mut TesModelTreeState as *mut u8;
    (hooks.object_family_hook)(this);
    (hooks.member_hook_0x30)(unsafe { this.add(0x30) });
    state.vtable_0x30 = TES_MODEL_TREE_INTERMEDIATE_TABLE_WORD_0X30;
    (hooks.member_hook_0x48)(unsafe { this.add(0x48) });
    state.vtable_0x48 = TES_MODEL_TREE_INTERMEDIATE_TABLE_WORD_0X48;
    (hooks.member_hook_0x54)(unsafe { this.add(0x54) });
    state.vtable = TES_MODEL_TREE_TABLE_WORD;
    state.vtable_0x30 = TES_MODEL_TREE_TABLE_WORD_0X30;
    state.vtable_0x48 = TES_MODEL_TREE_TABLE_WORD_0X48;
    state.vtable_0x54 = TES_MODEL_TREE_TABLE_WORD_0X54;
    state.word_0x6a = 1;
    state.word_0x5c = TES_MODEL_TREE_WORD_0X5C;
    state.word_0x64 = 0;
    state.word_0x66 = 0;
    state.word_0x68 = 0;
    state.word_0x60 = 0;
    state.float_0x6c = TES_MODEL_TREE_FLOAT_0X6C;
    state.byte_0x04 = TES_MODEL_TREE_BYTE_0X04;
    state.float_0x70 = TES_MODEL_TREE_FLOAT_0X70;
    state.word_0x80 = TES_MODEL_TREE_WORD_0X80;
    state.float_0x74 = TES_MODEL_TREE_FLOAT_0X74;
    state.float_0x78 = TES_MODEL_TREE_FLOAT_0X78;
    state.float_0x7c = TES_MODEL_TREE_FLOAT_0X7C;
    state.float_0x84 = 1.0;
    state.float_0x88 = 1.0;
    state.counter_copy_0x8c = counters.first;
    state.counter_copy_0x90 = counters.second;
}

#[cfg(test)]
mod fam4_n6b_dtor_tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Mutex;

    static EVENTS: Mutex<Vec<String>> = Mutex::new(Vec::new());
    static TEST_LOCK: Mutex<()> = Mutex::new(());
    static QUERY_RESULT: AtomicUsize = AtomicUsize::new(0);

    fn reset_events() {
        EVENTS.lock().unwrap().clear();
    }

    fn events() -> Vec<String> {
        EVENTS.lock().unwrap().clone()
    }

    fn word_at(object: *mut u8) -> usize {
        unsafe { *(object as *const usize) }
    }

    fn logp(label: &str, arg: *mut u8) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("{}:{}", label, arg as usize));
    }

    fn logw(label: &str, arg: *mut u8) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("{}:{}:{:#x}", label, arg as usize, word_at(arg)));
    }

    fn fake_block() -> *mut u8 {
        Box::leak(Box::new([0u8; 32])) as *mut u8
    }

    fn rec_member_destroy(arg: *mut u8) {
        logp("member_destroy", arg);
    }
    fn rec_list_head(arg: *mut u8) {
        logp("list_head", arg);
    }
    fn rec_value_destroy(arg: *mut u8) {
        logp("value_destroy", arg);
    }
    fn rec_free(arg: *mut u8) {
        logp("free", arg);
    }
    fn rec_form_base(arg: *mut u8) {
        logw("form_base", arg);
    }
    fn rec_element_hook(arg: *mut u8) {
        logw("element_hook", arg);
    }
    fn rec_pair_deleting(arg: *mut u8, flag: u32) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("pair_deleting:{}:{}", arg as usize, flag));
    }
    fn rec_vector_teardown(arg: *mut u8) {
        logw("vector", arg);
    }
    fn rec_vec_iter(arg: *mut u8, size: u32, count: u32, dtor: usize) {
        EVENTS.lock().unwrap().push(format!(
            "vec_iter:{}:{}:{}:{:#x}",
            arg as usize, size, count, dtor
        ));
    }
    fn rec_member_0x30(arg: *mut u8) {
        logp("member_0x30", arg);
    }
    fn rec_shared_member(arg: *mut u8) {
        logp("shared_member", arg);
    }
    fn rec_head_hook(arg: *mut u8) {
        logw("head_hook", arg);
    }
    fn rec_entry_first(arg: *mut u8) {
        logp("entry_first", arg);
    }
    fn rec_entry_second(arg: *mut u8) {
        logp("entry_second", arg);
    }
    fn rec_land_grid(arg: *mut u8) {
        logw("land_grid", arg);
    }
    fn rec_interlocked_decrement(counter: *mut u32) -> u32 {
        let new_value = unsafe {
            *counter = (*counter).wrapping_sub(1);
            *counter
        };
        EVENTS
            .lock()
            .unwrap()
            .push(format!("decrement:{}", counter as usize));
        new_value
    }
    fn rec_refcounted_release(arg: *mut u8) {
        logp("refcounted_release", arg);
    }
    fn rec_global_deleting(arg: *mut u8, flag: u32) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("global_deleting:{}:{}", arg as usize, flag));
    }
    fn rec_member_deleting(arg: *mut u8, flag: u32) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("member_deleting:{}:{}", arg as usize, flag));
    }
    fn rec_sub_first(arg: *mut u8) {
        logp("sub_first", arg);
    }
    fn rec_sub_second(arg: *mut u8) {
        logp("sub_second", arg);
    }
    fn rec_own_first(arg: *mut u8) {
        logp("own_first", arg);
    }
    fn rec_own_second(arg: *mut u8) {
        logp("own_second", arg);
    }
    fn rec_member_0x5c(arg: *mut u8) {
        logp("member_0x5c", arg);
    }
    fn rec_family(arg: *mut u8, a: u32, b: u32, c: u32) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("family:{}:{}:{}:{}", arg as usize, a, b, c));
    }
    fn rec_listener_base(arg: *mut u8) {
        logp("listener_base", arg);
    }
    fn rec_sub_object_destroy(arg: *mut u8) {
        logp("sub_object_destroy", arg);
    }
    fn rec_tail(arg: *mut u8) {
        logp("tail", arg);
    }
    fn rec_register(manager: *mut u8, object: *mut u8) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("register:{}:{}", manager as usize, object as usize));
    }
    fn rec_query(singleton: *mut u8, arg: u32) -> u8 {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("query:{}:{}", singleton as usize, arg));
        QUERY_RESULT.load(Ordering::SeqCst) as u8
    }
    fn rec_own_hook(arg: *mut u8) {
        logp("own_hook", arg);
    }
    fn rec_data_teardown(arg: *mut u8) {
        logp("data_teardown", arg);
    }
    fn rec_shared_hook(arg: *mut u8) {
        logp("shared_hook", arg);
    }
    fn rec_object_family(arg: *mut u8) {
        logp("object_family", arg);
    }
    fn rec_hook_0x30(arg: *mut u8) {
        logp("hook_0x30", arg);
    }
    fn rec_hook_0x48(arg: *mut u8) {
        logp("hook_0x48", arg);
    }
    fn rec_hook_0x54(arg: *mut u8) {
        let base = unsafe { arg.sub(0x54) };
        let state = unsafe { &*(base as *const TesModelTreeState) };
        let word_0x30 = state.vtable_0x30;
        let word_0x48 = state.vtable_0x48;
        EVENTS.lock().unwrap().push(format!(
            "hook_0x54:{}:{:#x}:{:#x}",
            arg as usize, word_0x30, word_0x48
        ));
    }

    // ------------------------------------------------------------
    // TES region
    // ------------------------------------------------------------

    fn region_hooks() -> TesRegionTeardownHooks {
        TesRegionTeardownHooks {
            member_destroy: rec_member_destroy,
            list_head_teardown: rec_list_head,
            value_destroy: rec_value_destroy,
            memory_free: rec_free,
            form_base_destroy: rec_form_base,
        }
    }

    #[test]
    fn region_member_present_destroyed_then_freed_then_base() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = TesRegionState::new();
        let member = fake_block();
        state.member_0x18 = member;
        let this = &mut state as *mut TesRegionState as usize;
        destroy_tes_region(&mut state, &region_hooks());
        assert_eq!(
            events(),
            vec![
                format!("member_destroy:{}", member as usize),
                format!("free:{}", member as usize),
                format!("form_base:{}:{:#x}", this, TES_REGION_TABLE_WORD),
            ]
        );
        assert_eq!(state.member_0x18, member);
    }

    #[test]
    fn region_all_null_runs_only_base() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = TesRegionState::new();
        let this = &mut state as *mut TesRegionState as usize;
        destroy_tes_region(&mut state, &region_hooks());
        assert_eq!(
            events(),
            vec![format!("form_base:{}:{:#x}", this, TES_REGION_TABLE_WORD)]
        );
    }

    #[test]
    fn region_list_walk_splices_node_and_destroys_values_in_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let value_first = fake_block();
        let value_second = fake_block();
        let node = Box::leak(Box::new(TesRegionListNode {
            value: value_second,
            next: ptr::null_mut(),
        }));
        let head = Box::leak(Box::new(TesRegionListNode {
            value: value_first,
            next: node,
        }));
        let mut state = TesRegionState::new();
        state.list_head_0x1c = head;
        let this = &mut state as *mut TesRegionState as usize;
        destroy_tes_region(&mut state, &region_hooks());
        assert_eq!(
            events(),
            vec![
                format!("list_head:{}", node as *mut TesRegionListNode as usize),
                format!("free:{}", node as *mut TesRegionListNode as usize),
                format!("value_destroy:{}", value_first as usize),
                format!("free:{}", value_first as usize),
                format!("value_destroy:{}", value_second as usize),
                format!("free:{}", value_second as usize),
                format!("list_head:{}", head as *mut TesRegionListNode as usize),
                format!("free:{}", head as *mut TesRegionListNode as usize),
                format!("form_base:{}:{:#x}", this, TES_REGION_TABLE_WORD),
            ]
        );
        assert!(head.value.is_null());
        assert!(node.next.is_null());
    }

    #[test]
    fn region_list_empty_value_exits_walk_immediately() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let node = Box::leak(Box::new(TesRegionListNode {
            value: fake_block(),
            next: ptr::null_mut(),
        }));
        let head = Box::leak(Box::new(TesRegionListNode {
            value: ptr::null_mut(),
            next: node,
        }));
        let mut state = TesRegionState::new();
        state.list_head_0x1c = head;
        destroy_tes_region(&mut state, &region_hooks());
        assert_eq!(
            events()
                .iter()
                .filter(|e| e.starts_with("value_destroy:"))
                .count(),
            0
        );
        assert_eq!(events()[0], format!("list_head:{}", head as *mut TesRegionListNode as usize));
    }

    // ------------------------------------------------------------
    // TES region list
    // ------------------------------------------------------------

    fn region_list_hooks() -> TesRegionListTeardownHooks {
        TesRegionListTeardownHooks {
            element_hook: rec_element_hook,
            pair_deleting_call: rec_pair_deleting,
            list_head_teardown: rec_list_head,
        }
    }

    #[test]
    fn region_list_flag_clear_leaves_counter_and_pairs() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = TesRegionListState::new();
        let mut globals = TesRegionListGlobals::new();
        globals.counter = 7;
        globals.pairs[0][0] = fake_block();
        let this = &mut state as *mut TesRegionListState as usize;
        destroy_tes_region_list(&mut state, &mut globals, &region_list_hooks());
        assert_eq!(globals.counter, 7);
        assert!(!globals.pairs[0][0].is_null());
        assert_eq!(
            events(),
            vec![
                format!("element_hook:{}:{:#x}", this, TES_REGION_LIST_TABLE_WORD),
                format!("list_head:{}", this + 0x04),
            ]
        );
    }

    #[test]
    fn region_list_counter_above_zero_skips_pair_teardown() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = TesRegionListState::new();
        state.flag_0x0c = 1;
        let mut globals = TesRegionListGlobals::new();
        globals.counter = 2;
        globals.pairs[3][1] = fake_block();
        destroy_tes_region_list(&mut state, &mut globals, &region_list_hooks());
        assert_eq!(globals.counter, 1);
        assert!(!globals.pairs[3][1].is_null());
        assert_eq!(
            events()
                .iter()
                .filter(|e| e.starts_with("pair_deleting:"))
                .count(),
            0
        );
    }

    #[test]
    fn region_list_counter_zero_tears_pairs_in_address_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = TesRegionListState::new();
        state.flag_0x0c = 0xa5;
        let mut globals = TesRegionListGlobals::new();
        globals.counter = 1;
        let first = fake_block();
        let second = fake_block();
        let third = fake_block();
        globals.pairs[0][1] = first;
        globals.pairs[2][0] = second;
        globals.pairs[7][1] = third;
        destroy_tes_region_list(&mut state, &mut globals, &region_list_hooks());
        assert_eq!(globals.counter, 0);
        assert_eq!(
            events()
                .iter()
                .filter(|e| e.starts_with("pair_deleting:"))
                .cloned()
                .collect::<Vec<_>>(),
            vec![
                format!("pair_deleting:{}:1", first as usize),
                format!("pair_deleting:{}:1", second as usize),
                format!("pair_deleting:{}:1", third as usize),
            ]
        );
        assert!(globals.pairs.iter().flatten().all(|p| p.is_null()));
    }

    // ------------------------------------------------------------
    // TES climate
    // ------------------------------------------------------------

    fn climate_hooks() -> TesClimateTeardownHooks {
        TesClimateTeardownHooks {
            vector_teardown: rec_vector_teardown,
            vector_deleting_iterator: rec_vec_iter,
            member_destroy_0x30: rec_member_0x30,
            shared_member_destroy: rec_shared_member,
            form_base_destroy: rec_form_base,
        }
    }

    #[test]
    fn climate_full_order_and_iterator_arguments() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = TesClimateState::new();
        let this = &mut state as *mut TesClimateState as usize;
        destroy_tes_climate(&mut state, &climate_hooks());
        assert_eq!(
            events(),
            vec![
                format!("vector:{}:{:#x}", this, TES_CLIMATE_TABLE_WORD),
                format!(
                    "vec_iter:{}:{}:{}:{:#x}",
                    this + 0x38,
                    CLIMATE_ARRAY_ELEMENT_SIZE,
                    CLIMATE_ARRAY_ELEMENT_COUNT,
                    CLIMATE_ARRAY_ELEMENT_TEARDOWN
                ),
                format!("member_0x30:{}", this + 0x30),
                format!("shared_member:{}", this + 0x18),
                format!("form_base:{}:{:#x}", this, TES_CLIMATE_TABLE_WORD),
            ]
        );
    }

    #[test]
    fn climate_iterator_uses_shared_member_entry_as_element_teardown() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = TesClimateState::new();
        destroy_tes_climate(&mut state, &climate_hooks());
        let iter_event = &events()[1];
        assert!(iter_event.ends_with(&format!(":{:#x}", CLIMATE_ARRAY_ELEMENT_TEARDOWN)));
        assert_eq!(CLIMATE_ARRAY_ELEMENT_TEARDOWN, 0x45bd00);
    }

    #[test]
    fn climate_table_word_stored_before_vector_teardown() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = TesClimateState::new();
        state.vtable = 0xdead;
        destroy_tes_climate(&mut state, &climate_hooks());
        assert!(events()[0].ends_with(&format!(":{:#x}", TES_CLIMATE_TABLE_WORD)));
        assert_eq!(state.vtable, TES_CLIMATE_TABLE_WORD);
    }

    // ------------------------------------------------------------
    // TES image-space modifier
    // ------------------------------------------------------------

    fn image_space_hooks() -> TesImageSpaceModifierTeardownHooks {
        TesImageSpaceModifierTeardownHooks {
            head_hook: rec_head_hook,
            entry_teardown_first: rec_entry_first,
            entry_teardown_second: rec_entry_second,
            vector_deleting_iterator: rec_vec_iter,
            form_base_destroy: rec_form_base,
        }
    }

    #[test]
    fn image_space_modifier_member_sequence_in_body_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = TesImageSpaceModifierState::new();
        let this = &mut state as *mut TesImageSpaceModifierState as usize;
        destroy_tes_image_space_modifier(&mut state, &image_space_hooks());
        let mut expected = vec![format!(
            "head_hook:{}:{:#x}",
            this, TES_IMAGE_SPACE_MODIFIER_TABLE_WORD
        )];
        for offset in IMAGE_SPACE_MODIFIER_FIRST_GROUP_OFFSETS {
            expected.push(format!("entry_first:{}", this + offset));
        }
        for offset in IMAGE_SPACE_MODIFIER_SECOND_GROUP_OFFSETS {
            expected.push(format!("entry_second:{}", this + offset));
        }
        for offset in IMAGE_SPACE_MODIFIER_THIRD_GROUP_OFFSETS {
            expected.push(format!("entry_first:{}", this + offset));
        }
        expected.push(format!(
            "vec_iter:{}:{}:{}:{:#x}",
            this + 0x10c,
            IMAGE_SPACE_MODIFIER_ARRAY_ELEMENT_SIZE,
            IMAGE_SPACE_MODIFIER_ARRAY_ELEMENT_COUNT,
            IMAGE_SPACE_MODIFIER_ENTRY_TEARDOWN
        ));
        expected.push(format!(
            "form_base:{}:{:#x}",
            this, TES_IMAGE_SPACE_MODIFIER_TABLE_WORD
        ));
        assert_eq!(events(), expected);
    }

    #[test]
    fn image_space_modifier_entry_counts_per_hook() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = TesImageSpaceModifierState::new();
        destroy_tes_image_space_modifier(&mut state, &image_space_hooks());
        assert_eq!(
            events()
                .iter()
                .filter(|e| e.starts_with("entry_first:"))
                .count(),
            11
        );
        assert_eq!(
            events()
                .iter()
                .filter(|e| e.starts_with("entry_second:"))
                .count(),
            2
        );
    }

    #[test]
    fn image_space_modifier_iterator_arguments() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = TesImageSpaceModifierState::new();
        let this = &mut state as *mut TesImageSpaceModifierState as usize;
        destroy_tes_image_space_modifier(&mut state, &image_space_hooks());
        let iter_events: Vec<_> = events()
            .into_iter()
            .filter(|e| e.starts_with("vec_iter:"))
            .collect();
        assert_eq!(
            iter_events,
            vec![format!(
                "vec_iter:{}:24:42:{:#x}",
                this + 0x10c,
                IMAGE_SPACE_MODIFIER_ENTRY_TEARDOWN
            )]
        );
    }

    #[test]
    fn image_space_modifier_second_group_offsets_are_550_and_52c() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = TesImageSpaceModifierState::new();
        let this = &mut state as *mut TesImageSpaceModifierState as usize;
        destroy_tes_image_space_modifier(&mut state, &image_space_hooks());
        let second: Vec<_> = events()
            .into_iter()
            .filter(|e| e.starts_with("entry_second:"))
            .collect();
        assert_eq!(
            second,
            vec![
                format!("entry_second:{}", this + 0x550),
                format!("entry_second:{}", this + 0x52c),
            ]
        );
    }

    // ------------------------------------------------------------
    // TES landscape object
    // ------------------------------------------------------------

    fn land_hooks() -> TesObjectLandTeardownHooks {
        TesObjectLandTeardownHooks {
            land_grid_hook: rec_land_grid,
            memory_free: rec_free,
            interlocked_decrement: rec_interlocked_decrement,
            refcounted_release: rec_refcounted_release,
            global_deleting_call: rec_global_deleting,
            vector_teardown: rec_vector_teardown,
            member_deleting_call: rec_member_deleting,
            form_base_destroy: rec_form_base,
        }
    }

    #[test]
    fn land_counter_above_zero_skips_gated_global_teardown() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = TesObjectLandState::new();
        let mut globals = LandscapeGlobals::new();
        globals.counter = 3;
        globals.flag_byte = 0xa5;
        globals.single_slots[0] = fake_block();
        let this = &mut state as *mut TesObjectLandState as usize;
        destroy_tes_object_land(&mut state, &mut globals, &land_hooks());
        assert_eq!(globals.counter, 2);
        assert_eq!(globals.flag_byte, 0xa5);
        assert!(!globals.single_slots[0].is_null());
        assert_eq!(
            events(),
            vec![
                format!("land_grid:{}:{:#x}", this, TES_OBJECT_LAND_TABLE_WORD),
                format!("vector:{}:{:#x}", this, TES_OBJECT_LAND_TABLE_WORD),
                format!("form_base:{}:{:#x}", this, TES_OBJECT_LAND_TABLE_WORD),
            ]
        );
        assert_eq!(state.vtable_0x18, TES_OBJECT_LAND_BASE_TABLE_WORD);
    }

    #[test]
    fn land_counter_zero_frees_singles_then_array_slots_in_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = TesObjectLandState::new();
        let mut globals = LandscapeGlobals::new();
        globals.counter = 1;
        globals.flag_byte = 0xa5;
        let singles: Vec<*mut u8> = (0..5).map(|_| fake_block()).collect();
        let arrays: Vec<*mut u8> = (0..4).map(|_| fake_block()).collect();
        globals.single_slots.copy_from_slice(&singles);
        globals.array_slots.copy_from_slice(&arrays);
        destroy_tes_object_land(&mut state, &mut globals, &land_hooks());
        let frees: Vec<_> = events()
            .into_iter()
            .filter(|e| e.starts_with("free:"))
            .collect();
        let mut expected: Vec<String> = singles
            .iter()
            .map(|p| format!("free:{}", *p as usize))
            .collect();
        expected.extend(arrays.iter().map(|p| format!("free:{}", *p as usize)));
        assert_eq!(frees, expected);
        assert_eq!(globals.flag_byte, 0);
    }

    #[test]
    fn land_refcounted_global_decrement_above_zero_skips_release_but_clears() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = TesObjectLandState::new();
        let mut globals = LandscapeGlobals::new();
        globals.counter = 1;
        let counted = Box::leak(Box::new([0u32; 4]));
        counted[1] = 2;
        globals.refcounted_ptr = counted as *mut u32 as *mut u8;
        destroy_tes_object_land(&mut state, &mut globals, &land_hooks());
        assert_eq!(counted[1], 1);
        assert!(globals.refcounted_ptr.is_null());
        assert_eq!(
            events()
                .iter()
                .filter(|e| e.starts_with("decrement:"))
                .cloned()
                .collect::<Vec<_>>(),
            vec![format!(
                "decrement:{}",
                (counted as *mut u32 as usize) + 4
            )]
        );
        assert_eq!(
            events()
                .iter()
                .filter(|e| e.starts_with("refcounted_release:"))
                .count(),
            0
        );
    }

    #[test]
    fn land_refcounted_global_decrement_to_zero_releases() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = TesObjectLandState::new();
        let mut globals = LandscapeGlobals::new();
        globals.counter = 1;
        let counted = Box::leak(Box::new([0u32; 4]));
        counted[1] = 1;
        globals.refcounted_ptr = counted as *mut u32 as *mut u8;
        destroy_tes_object_land(&mut state, &mut globals, &land_hooks());
        assert_eq!(counted[1], 0);
        assert!(events().contains(&format!(
            "refcounted_release:{}",
            counted as *mut u32 as usize
        )));
        assert!(globals.refcounted_ptr.is_null());
    }

    #[test]
    fn land_destroy_pointers_called_in_order_and_cleared() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = TesObjectLandState::new();
        let mut globals = LandscapeGlobals::new();
        globals.counter = 1;
        let first = fake_block();
        let second = fake_block();
        globals.destroy_ptr_first = first;
        globals.destroy_ptr_second = second;
        destroy_tes_object_land(&mut state, &mut globals, &land_hooks());
        assert_eq!(
            events()
                .iter()
                .filter(|e| e.starts_with("global_deleting:"))
                .cloned()
                .collect::<Vec<_>>(),
            vec![
                format!("global_deleting:{}:1", first as usize),
                format!("global_deleting:{}:1", second as usize),
            ]
        );
        assert!(globals.destroy_ptr_first.is_null());
        assert!(globals.destroy_ptr_second.is_null());
        // Second run: first null, second present — only the
        // second is called and both slots end cleared.
        reset_events();
        let mut state = TesObjectLandState::new();
        let mut globals = LandscapeGlobals::new();
        globals.counter = 1;
        globals.destroy_ptr_second = second;
        destroy_tes_object_land(&mut state, &mut globals, &land_hooks());
        assert_eq!(
            events()
                .iter()
                .filter(|e| e.starts_with("global_deleting:"))
                .cloned()
                .collect::<Vec<_>>(),
            vec![format!("global_deleting:{}:1", second as usize)]
        );
        assert!(globals.destroy_ptr_first.is_null());
        assert!(globals.destroy_ptr_second.is_null());
    }

    #[test]
    fn land_member_decrement_branches() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        // Count reaches zero: the deleting entry runs.
        reset_events();
        let mut state = TesObjectLandState::new();
        let counted = Box::leak(Box::new([0u32; 4]));
        counted[2] = 1;
        state.member_0x24 = counted as *mut u32 as *mut u8;
        let mut globals = LandscapeGlobals::new();
        globals.counter = 9;
        destroy_tes_object_land(&mut state, &mut globals, &land_hooks());
        assert_eq!(counted[2], 0);
        assert!(events().contains(&format!(
            "decrement:{}",
            (counted as *mut u32 as usize) + 8
        )));
        assert!(events().contains(&format!(
            "member_deleting:{}:1",
            counted as *mut u32 as usize
        )));
        // Count stays above zero: no deleting entry.
        reset_events();
        let mut state = TesObjectLandState::new();
        let counted = Box::leak(Box::new([0u32; 4]));
        counted[2] = 3;
        state.member_0x24 = counted as *mut u32 as *mut u8;
        let mut globals = LandscapeGlobals::new();
        globals.counter = 9;
        destroy_tes_object_land(&mut state, &mut globals, &land_hooks());
        assert_eq!(counted[2], 2);
        assert_eq!(
            events()
                .iter()
                .filter(|e| e.starts_with("member_deleting:"))
                .count(),
            0
        );
        // Null member: no decrement at all.
        reset_events();
        let mut state = TesObjectLandState::new();
        let mut globals = LandscapeGlobals::new();
        globals.counter = 9;
        destroy_tes_object_land(&mut state, &mut globals, &land_hooks());
        assert_eq!(
            events()
                .iter()
                .filter(|e| e.starts_with("decrement:"))
                .count(),
            0
        );
    }

    // ------------------------------------------------------------
    // TES quest
    // ------------------------------------------------------------

    fn quest_hooks() -> TesQuestTeardownHooks {
        TesQuestTeardownHooks {
            sub_object_first: rec_sub_first,
            own_first: rec_own_first,
            own_second: rec_own_second,
            member_destroy_0x5c: rec_member_0x5c,
            memory_free: rec_free,
            sub_object_second: rec_sub_second,
            list_head_teardown: rec_list_head,
            shared_member_destroy: rec_shared_member,
            form_base_destroy: rec_form_base,
        }
    }

    #[test]
    fn quest_full_order_with_all_members() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = TesQuestState::new();
        let member_5c = fake_block();
        let member_64 = fake_block();
        let member_34 = fake_block();
        state.member_0x5c = member_5c;
        state.member_0x64 = member_64;
        state.member_0x34 = member_34;
        let this = &mut state as *mut TesQuestState as usize;
        destroy_tes_quest(&mut state, &quest_hooks());
        assert_eq!(
            events(),
            vec![
                format!("sub_first:{}", this + 0x54),
                format!("own_first:{}", this),
                format!("own_second:{}", this),
                format!("member_0x5c:{}", member_5c as usize),
                format!("free:{}", member_5c as usize),
                format!("free:{}", member_64 as usize),
                format!("sub_second:{}", this + 0x54),
                format!("list_head:{}", this + 0x4c),
                format!("list_head:{}", this + 0x44),
                format!("free:{}", member_34 as usize),
                format!("shared_member:{}", this + 0x24),
                format!("form_base:{}:{:#x}", this, TES_QUEST_TABLE_WORD),
            ]
        );
        assert!(state.member_0x5c.is_null());
        assert!(state.member_0x64.is_null());
        assert!(state.member_0x34.is_null());
        assert_eq!(state.vtable_0x18, TES_QUEST_TABLE_WORD_0X18);
        assert_eq!(state.vtable_0x24, TES_QUEST_TABLE_WORD_0X24);
        assert_eq!(state.vtable_0x30, TES_QUEST_TABLE_WORD_0X30);
    }

    #[test]
    fn quest_null_members_skip_frees_but_stores_still_run() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = TesQuestState::new();
        state.word_0x38 = 0xaaaa;
        state.word_0x3a = 0xbbbb;
        state.word_0x68 = 0xcccc;
        state.word_0x6a = 0xdddd;
        destroy_tes_quest(&mut state, &quest_hooks());
        assert_eq!(
            events().iter().filter(|e| e.starts_with("free:")).count(),
            0
        );
        assert_eq!(
            events()
                .iter()
                .filter(|e| e.starts_with("member_0x5c:"))
                .count(),
            0
        );
        assert_eq!(state.word_0x38, 0);
        assert_eq!(state.word_0x3a, 0);
        assert_eq!(state.word_0x68, 0);
        assert_eq!(state.word_0x6a, 0);
    }

    #[test]
    fn quest_member_5c_destroy_precedes_its_free() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = TesQuestState::new();
        let member = fake_block();
        state.member_0x5c = member;
        destroy_tes_quest(&mut state, &quest_hooks());
        let ev = events();
        let destroy_at = ev
            .iter()
            .position(|e| e == &format!("member_0x5c:{}", member as usize))
            .unwrap();
        let free_at = ev
            .iter()
            .position(|e| e == &format!("free:{}", member as usize))
            .unwrap();
        assert!(destroy_at < free_at);
    }

    #[test]
    fn quest_lists_run_4c_before_44_and_base_is_last() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = TesQuestState::new();
        let this = &mut state as *mut TesQuestState as usize;
        destroy_tes_quest(&mut state, &quest_hooks());
        let ev = events();
        assert_eq!(ev[ev.len() - 4], format!("list_head:{}", this + 0x4c));
        assert_eq!(ev[ev.len() - 3], format!("list_head:{}", this + 0x44));
        assert!(ev[ev.len() - 1].starts_with("form_base:"));
    }

    // ------------------------------------------------------------
    // TES water listener
    // ------------------------------------------------------------

    fn water_hooks() -> TesWaterListenerTeardownHooks {
        TesWaterListenerTeardownHooks {
            family_hook: rec_family,
            memory_free: rec_free,
            listener_base_destroy: rec_listener_base,
            sub_object_destroy: rec_sub_object_destroy,
            tail_destroy: rec_tail,
        }
    }

    #[test]
    fn water_listener_full_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = TesWaterListenerState::new();
        let member = fake_block();
        state.member_0x20 = member;
        let this = &mut state as *mut TesWaterListenerState as usize;
        destroy_tes_water_listener(&mut state, &water_hooks());
        assert_eq!(
            events(),
            vec![
                format!("family:{}:0:0:0", this),
                format!("free:{}", member as usize),
                format!("listener_base:{}", this + 0x34),
                format!("sub_object_destroy:{}", this + 0x14),
                format!("tail:{}", this),
            ]
        );
        assert_eq!(state.vtable, TES_WATER_LISTENER_TABLE_WORD);
        assert_eq!(state.vtable_0x14, TES_WATER_LISTENER_TABLE_WORD_0X14);
    }

    #[test]
    fn water_listener_free_is_unconditional_for_null_member() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = TesWaterListenerState::new();
        destroy_tes_water_listener(&mut state, &water_hooks());
        assert!(events().contains(&"free:0".to_string()));
    }

    #[test]
    fn water_listener_has_no_form_base_tail() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = TesWaterListenerState::new();
        destroy_tes_water_listener(&mut state, &water_hooks());
        assert_eq!(
            events()
                .iter()
                .filter(|e| e.starts_with("form_base:"))
                .count(),
            0
        );
        assert!(events().last().unwrap().starts_with("tail:"));
    }

    // ------------------------------------------------------------
    // TES package
    // ------------------------------------------------------------

    fn package_hooks() -> TesPackageTeardownHooks {
        TesPackageTeardownHooks {
            register: rec_register,
            singleton_query: rec_query,
            own_hook: rec_own_hook,
            package_data_teardown: rec_data_teardown,
            shared_hook: rec_shared_hook,
            vector_teardown: rec_vector_teardown,
            form_base_destroy: rec_form_base,
        }
    }

    fn package_globals(flag: u8, watched: u32) -> (TesPackageGlobalInputs, *mut u8) {
        let singleton = fake_block();
        (
            TesPackageGlobalInputs {
                singleton,
                singleton_flag_byte: flag,
                watched_flags: watched,
            },
            singleton,
        )
    }

    #[test]
    fn package_singleton_flag_set_skips_registration_step() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        QUERY_RESULT.store(0, Ordering::SeqCst);
        let mut state = TesPackageState::new();
        state.counter_0x7c = 9;
        state.type_byte_0x20 = TES_PACKAGE_TYPE_ALWAYS_FIRST;
        let (globals, singleton) = package_globals(1, 0xffff_ffff);
        let this = &mut state as *mut TesPackageState as usize;
        destroy_tes_package(&mut state, &globals, &package_hooks());
        assert_eq!(state.counter_0x7c, 9);
        assert_eq!(
            events()
                .iter()
                .filter(|e| e.starts_with("register:"))
                .count(),
            0
        );
        assert!(events().contains(&format!("query:{}:0", singleton as usize)));
        assert!(events()
            .last()
            .unwrap()
            .starts_with(&format!("form_base:{}", this)));
    }

    #[test]
    fn package_registration_gate_by_watched_flags_bit() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        QUERY_RESULT.store(0, Ordering::SeqCst);
        let mut state = TesPackageState::new();
        state.counter_0x7c = 4;
        state.type_byte_0x20 = 0x00;
        let (globals, _) = package_globals(0, 0b10);
        let this = &mut state as *mut TesPackageState as usize;
        destroy_tes_package(&mut state, &globals, &package_hooks());
        assert!(events().contains(&format!(
            "register:{}:{}",
            TES_PACKAGE_MANAGER_ADDRESS, this
        )));
        // The counter was incremented and decremented inside
        // the branch: it ends where it started.
        assert_eq!(state.counter_0x7c, 4);
    }

    #[test]
    fn package_registration_gate_by_type_bytes_and_no_gate() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        QUERY_RESULT.store(0, Ordering::SeqCst);
        for type_byte in [TES_PACKAGE_TYPE_ALWAYS_FIRST, TES_PACKAGE_TYPE_ALWAYS_SECOND] {
            reset_events();
            let mut state = TesPackageState::new();
            state.type_byte_0x20 = type_byte;
            let (globals, _) = package_globals(0, 0);
            destroy_tes_package(&mut state, &globals, &package_hooks());
            assert_eq!(
                events()
                    .iter()
                    .filter(|e| e.starts_with("register:"))
                    .count(),
                1,
                "type byte {:#x} must register",
                type_byte
            );
        }
        reset_events();
        let mut state = TesPackageState::new();
        state.type_byte_0x20 = 0x16;
        let (globals, _) = package_globals(0, 0b01);
        destroy_tes_package(&mut state, &globals, &package_hooks());
        assert_eq!(
            events()
                .iter()
                .filter(|e| e.starts_with("register:"))
                .count(),
            0
        );
    }

    #[test]
    fn package_query_result_clears_only_bit_800() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        QUERY_RESULT.store(1, Ordering::SeqCst);
        let mut state = TesPackageState::new();
        state.flags_0x1c = 0xffff_ffff;
        state.query_arg_0x0c = 0x1234;
        let (globals, singleton) = package_globals(1, 0);
        destroy_tes_package(&mut state, &globals, &package_hooks());
        assert_eq!(state.flags_0x1c, 0xffff_f7ff);
        assert!(events().contains(&format!(
            "query:{}:{}",
            singleton as usize, 0x1234
        )));
        // Query returning zero leaves the flags untouched, and
        // the member teardown order after the query is pinned.
        reset_events();
        QUERY_RESULT.store(0, Ordering::SeqCst);
        let mut state = TesPackageState::new();
        state.flags_0x1c = 0xffff_ffff;
        let (globals, _) = package_globals(1, 0);
        let this = &mut state as *mut TesPackageState as usize;
        destroy_tes_package(&mut state, &globals, &package_hooks());
        assert_eq!(state.flags_0x1c, 0xffff_ffff);
        let ev = events();
        let tail = &ev[ev.len() - 7..];
        assert_eq!(tail[0], format!("own_hook:{}", this));
        assert_eq!(tail[1], format!("data_teardown:{}", this + 0x6c));
        assert_eq!(tail[2], format!("data_teardown:{}", this + 0x5c));
        assert_eq!(tail[3], format!("data_teardown:{}", this + 0x4c));
        assert_eq!(tail[4], format!("shared_hook:{}", this + 0x40));
        assert!(tail[5].starts_with("vector:"));
        assert!(tail[6].starts_with("form_base:"));
    }

    // ------------------------------------------------------------
    // TES model tree
    // ------------------------------------------------------------

    fn model_tree_hooks() -> TesModelTreeTeardownHooks {
        TesModelTreeTeardownHooks {
            object_family_hook: rec_object_family,
            member_hook_0x30: rec_hook_0x30,
            member_hook_0x48: rec_hook_0x48,
            member_hook_0x54: rec_hook_0x54,
        }
    }

    #[test]
    fn model_tree_hook_order_and_intermediate_table_words() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = TesModelTreeState::new();
        let counters = TesModelTreeCounters {
            first: 0,
            second: 0,
        };
        let this = &mut state as *mut TesModelTreeState as usize;
        destroy_tes_model_tree(&mut state, &counters, &model_tree_hooks());
        assert_eq!(
            events(),
            vec![
                format!("object_family:{}", this),
                format!("hook_0x30:{}", this + 0x30),
                format!("hook_0x48:{}", this + 0x48),
                format!(
                    "hook_0x54:{}:{:#x}:{:#x}",
                    this + 0x54,
                    TES_MODEL_TREE_INTERMEDIATE_TABLE_WORD_0X30,
                    TES_MODEL_TREE_INTERMEDIATE_TABLE_WORD_0X48
                ),
            ]
        );
    }

    #[test]
    fn model_tree_final_table_words() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = TesModelTreeState::new();
        let counters = TesModelTreeCounters {
            first: 0,
            second: 0,
        };
        destroy_tes_model_tree(&mut state, &counters, &model_tree_hooks());
        assert_eq!(state.vtable, TES_MODEL_TREE_TABLE_WORD);
        assert_eq!(state.vtable_0x30, TES_MODEL_TREE_TABLE_WORD_0X30);
        assert_eq!(state.vtable_0x48, TES_MODEL_TREE_TABLE_WORD_0X48);
        assert_eq!(state.vtable_0x54, TES_MODEL_TREE_TABLE_WORD_0X54);
    }

    #[test]
    fn model_tree_reset_field_values() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = TesModelTreeState::new();
        state.word_0x60 = 0x9999_9999;
        state.word_0x64 = 0x1111;
        state.word_0x66 = 0x2222;
        state.word_0x68 = 0x3333;
        let counters = TesModelTreeCounters {
            first: 0,
            second: 0,
        };
        destroy_tes_model_tree(&mut state, &counters, &model_tree_hooks());
        assert_eq!(state.word_0x6a, 1);
        assert_eq!(state.word_0x5c, TES_MODEL_TREE_WORD_0X5C);
        assert_eq!(state.word_0x60, 0);
        assert_eq!(state.word_0x64, 0);
        assert_eq!(state.word_0x66, 0);
        assert_eq!(state.word_0x68, 0);
        assert_eq!(state.byte_0x04, TES_MODEL_TREE_BYTE_0X04);
        assert_eq!(state.float_0x6c, 2.5);
        assert_eq!(state.float_0x70, 5.0);
        assert_eq!(state.float_0x74, 85.0);
        assert_eq!(state.float_0x78, 0.5);
        assert_eq!(state.float_0x7c.to_bits(), 0x3f333333);
        assert_eq!(state.word_0x80, 0x80);
        assert_eq!(state.float_0x84, 1.0);
        assert_eq!(state.float_0x88, 1.0);
    }

    #[test]
    fn model_tree_counters_copied_from_globals() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = TesModelTreeState::new();
        let counters = TesModelTreeCounters {
            first: 0x1111_2222,
            second: 0x3333_4444,
        };
        destroy_tes_model_tree(&mut state, &counters, &model_tree_hooks());
        assert_eq!(state.counter_copy_0x8c, 0x1111_2222);
        assert_eq!(state.counter_copy_0x90, 0x3333_4444);
    }
}
