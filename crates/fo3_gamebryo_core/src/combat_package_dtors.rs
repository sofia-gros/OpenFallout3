//! Combat and package family destructors: the combat
//! planner, the combat goal, the combat action, the combat
//! cover map, the combat target map and the spectator
//! package.
//!
//! Every body was read from its own bytes. The planner is a
//! fixed hook sequence between two critical-section member
//! teardowns. The goal and the action are built from one
//! shared embedded-list walk, applied to two list heads in
//! the goal and four in the action, followed by list-head
//! teardown calls on the heads themselves. The two maps
//! share one bucket-scan and iterator drain over their hash
//! buckets, then run the shared map base teardown; the cover
//! map additionally runs a checked release of its
//! reference-counted member. The spectator package releases
//! its reference-counted member in two passes, tears down a
//! member sub-object and finishes with the package base
//! teardown, called with the object itself unchanged.

use std::ptr;

use crate::tes_small_form_dtors::{
    destroy_tes_package, TesPackageGlobalInputs, TesPackageState, TesPackageTeardownHooks,
};

/// Signature of a teardown entry called with the object
/// itself or with a member pointer.
pub type ObjectTeardownFn = fn(*mut u8);

/// Signature of the memory manager's block release entry. It
/// receives the block to release.
pub type MemoryFreeFn = fn(*mut u8);

/// Signature of the interlocked decrement import: it receives
/// the address of the counter word and returns the new value.
pub type InterlockedDecrementFn = fn(*mut u32) -> u32;

/// Signature of the call run through a reference-counted
/// member's inner object: it receives the inner object first
/// and the member itself as its argument.
pub type RefInnerCallFn = fn(*mut u8, *mut u8);

/// Signature of the map iterator entry: it receives the map
/// object, a pointer to the iterator state word (in/out), a
/// pointer to a key scratch word (out) and a pointer to the
/// value word (out, zeroed by the caller before each call).
/// The entry advances the state word; the drain ends when
/// the state word reads null after a call.
pub type MapIteratorNextFn = fn(*mut u8, *mut *mut u8, *mut *mut u8, *mut *mut u8);

// ----------------------------------------------------------------
// Shared embedded-list walk (combat goal and combat action)
// ----------------------------------------------------------------

/// One node of an embedded combat list. The list head itself
/// is stored in this same shape: the value word first, then
/// the next-node pointer.
#[repr(C)]
pub struct CombatListNode {
    /// Node value (offset 0); the walk runs while it is
    /// non-null. The value is released through the memory
    /// manager at the start of each step.
    pub value: *mut u8,
    /// Next node (offset 4 in the original layout).
    pub next: *mut CombatListNode,
}

/// The embedded-list walk shared by the goal and action
/// bodies, identical at every call site: while the head's
/// value word is non-null, one step runs — the head's value
/// is released through the memory manager; then, when the
/// head's next node exists, that node's value and next
/// pointer are spliced into the head, the node's own next
/// word is zeroed, the list-head teardown runs on the node
/// and the node is released; when there is no next node, the
/// head's value word is zeroed instead.
fn destroy_embedded_list(
    head: *mut CombatListNode,
    list_head_teardown: ObjectTeardownFn,
    memory_free: MemoryFreeFn,
) {
    // The heads sit at unaligned offsets inside their
    // objects, so every field access is unaligned.
    loop {
        let value = unsafe { ptr::read_unaligned(ptr::addr_of!((*head).value)) };
        if value.is_null() {
            break;
        }
        memory_free(value);
        let node = unsafe { ptr::read_unaligned(ptr::addr_of!((*head).next)) };
        if !node.is_null() {
            let node_value =
                unsafe { ptr::read_unaligned(ptr::addr_of!((*node).value)) };
            let node_next =
                unsafe { ptr::read_unaligned(ptr::addr_of!((*node).next)) };
            unsafe {
                ptr::write_unaligned(ptr::addr_of_mut!((*head).next), node_next);
                ptr::write_unaligned(ptr::addr_of_mut!((*head).value), node_value);
                ptr::write_unaligned(
                    ptr::addr_of_mut!((*node).next),
                    ptr::null_mut(),
                );
            }
            list_head_teardown(node as *mut u8);
            memory_free(node as *mut u8);
        } else {
            unsafe {
                ptr::write_unaligned(
                    ptr::addr_of_mut!((*head).value),
                    ptr::null_mut(),
                );
            }
        }
    }
}

// ----------------------------------------------------------------
// Combat planner
// ----------------------------------------------------------------

/// Own class table word of the combat planner class.
pub const COMBAT_PLANNER_TABLE_WORD: usize = 0xe1a008;

/// Base class table word of the combat planner class, stored
/// after the second member teardown and before the last
/// critical-section teardown.
pub const COMBAT_PLANNER_BASE_TABLE_WORD: usize = 0xe19ff8;

/// The hooks the combat planner teardown uses.
pub struct CombatPlannerTeardownHooks {
    /// First planner entry, called with the object itself.
    pub planner_first: ObjectTeardownFn,
    /// Member teardown entry, run on the sub-object at offset
    /// 0x20c8.
    pub member_destroy_0x20c8: ObjectTeardownFn,
    /// Critical-section teardown entry, run on the
    /// sub-objects at offsets 0x20b8 and 0x04, in that order.
    pub critical_section_teardown: ObjectTeardownFn,
}

/// State of a combat planner object. The destructor writes
/// only the table word and hands member sub-objects to its
/// hooks by offset.
#[repr(C)]
pub struct CombatPlannerState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Bytes the destructor never writes directly (offsets
    /// 0x04..0x20cc); the member sub-objects live here,
    /// addressed by offset from the object.
    pub reserved_0x04: [u8; 0x20c8],
}

impl CombatPlannerState {
    /// An empty object: no table word.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 0x20c8],
        }
    }
}

/// Teardown for the combat planner. The steps run in exactly
/// this order; there are no conditionals in the body:
///
/// 1. The own table word is stored at offset 0.
/// 2. The first planner entry runs with the object.
/// 3. The member teardown runs on the sub-object at offset
///    0x20c8.
/// 4. The critical-section teardown runs on the sub-object
///    at offset 0x20b8.
/// 5. The base table word is stored at offset 0.
/// 6. The critical-section teardown runs on the sub-object
///    at offset 0x04.
pub fn destroy_combat_planner(
    state: &mut CombatPlannerState,
    hooks: &CombatPlannerTeardownHooks,
) {
    let this = state as *mut CombatPlannerState as *mut u8;
    unsafe { ptr::write_unaligned(this as *mut u32, COMBAT_PLANNER_TABLE_WORD as u32) };
    (hooks.planner_first)(this);
    (hooks.member_destroy_0x20c8)(unsafe { this.add(0x20c8) });
    (hooks.critical_section_teardown)(unsafe { this.add(0x20b8) });
    unsafe { ptr::write_unaligned(this as *mut u32, COMBAT_PLANNER_BASE_TABLE_WORD as u32) };
    (hooks.critical_section_teardown)(unsafe { this.add(0x04) });
}

// ----------------------------------------------------------------
// Combat goal
// ----------------------------------------------------------------

/// Own class table word of the combat goal class.
pub const COMBAT_GOAL_TABLE_WORD: usize = 0xe1a538;

/// The hooks the combat goal teardown uses.
pub struct CombatGoalTeardownHooks {
    /// Shared list-head teardown entry, run on each spliced
    /// node and finally on the two embedded list heads.
    pub list_head_teardown: ObjectTeardownFn,
    /// Memory manager block release.
    pub memory_free: MemoryFreeFn,
}

/// State of a combat goal object. The two embedded list
/// heads sit at offsets 0x04 and 0x0c in the original
/// layout; here they are held as fields, in that order.
#[repr(C)]
pub struct CombatGoalState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Embedded list head (offset 0x04).
    pub head_0x04: CombatListNode,
    /// Embedded list head (offset 0x0c).
    pub head_0x0c: CombatListNode,
}

impl CombatGoalState {
    /// An empty object: no table word and empty lists.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            head_0x04: CombatListNode {
                value: ptr::null_mut(),
                next: ptr::null_mut(),
            },
            head_0x0c: CombatListNode {
                value: ptr::null_mut(),
                next: ptr::null_mut(),
            },
        }
    }
}

/// Teardown for the combat goal. The steps run in exactly
/// this order:
///
/// 1. The own table word is stored at offset 0.
/// 2. The embedded-list walk runs on the list head at
///    offset 0x04.
/// 3. The embedded-list walk runs on the list head at
///    offset 0x0c.
/// 4. The list-head teardown runs on the head at offset
///    0x0c, then on the head at offset 0x04.
pub fn destroy_combat_goal(state: &mut CombatGoalState, hooks: &CombatGoalTeardownHooks) {
    state.vtable = COMBAT_GOAL_TABLE_WORD;
    destroy_embedded_list(
        ptr::addr_of_mut!(state.head_0x04),
        hooks.list_head_teardown,
        hooks.memory_free,
    );
    destroy_embedded_list(
        ptr::addr_of_mut!(state.head_0x0c),
        hooks.list_head_teardown,
        hooks.memory_free,
    );
    (hooks.list_head_teardown)(ptr::addr_of_mut!(state.head_0x0c) as *mut u8);
    (hooks.list_head_teardown)(ptr::addr_of_mut!(state.head_0x04) as *mut u8);
}

// ----------------------------------------------------------------
// Combat action
// ----------------------------------------------------------------

/// Own class table word of the combat action class.
pub const COMBAT_ACTION_TABLE_WORD: usize = 0xe19ccc;

/// The hooks the combat action teardown uses.
pub struct CombatActionTeardownHooks {
    /// Shared list-head teardown entry, run on each spliced
    /// node and finally on the four embedded list heads.
    pub list_head_teardown: ObjectTeardownFn,
    /// Memory manager block release.
    pub memory_free: MemoryFreeFn,
}

/// State of a combat action object. The four embedded
/// list heads sit at offsets 0x04, 0x0c, 0x14 and 0x1c in
/// the original layout; here they are held as fields.
#[repr(C)]
pub struct CombatActionState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Embedded list head (offset 0x04).
    pub head_0x04: CombatListNode,
    /// Embedded list head (offset 0x0c).
    pub head_0x0c: CombatListNode,
    /// Embedded list head (offset 0x14).
    pub head_0x14: CombatListNode,
    /// Embedded list head (offset 0x1c).
    pub head_0x1c: CombatListNode,
}

impl CombatActionState {
    /// An empty object: no table word and empty lists.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            head_0x04: CombatListNode {
                value: ptr::null_mut(),
                next: ptr::null_mut(),
            },
            head_0x0c: CombatListNode {
                value: ptr::null_mut(),
                next: ptr::null_mut(),
            },
            head_0x14: CombatListNode {
                value: ptr::null_mut(),
                next: ptr::null_mut(),
            },
            head_0x1c: CombatListNode {
                value: ptr::null_mut(),
                next: ptr::null_mut(),
            },
        }
    }
}

/// Teardown for the combat action. The steps run in exactly
/// this order:
///
/// 1. The own table word is stored at offset 0.
/// 2. The embedded-list walk runs on the list heads at
///    offsets 0x14, 0x04, 0x0c and 0x1c, in that order.
/// 3. The list-head teardown runs on the heads at offsets
///    0x1c, 0x14, 0x0c and 0x04, in that order.
pub fn destroy_combat_action(
    state: &mut CombatActionState,
    hooks: &CombatActionTeardownHooks,
) {
    state.vtable = COMBAT_ACTION_TABLE_WORD;
    let walk_order = [
        ptr::addr_of_mut!(state.head_0x14),
        ptr::addr_of_mut!(state.head_0x04),
        ptr::addr_of_mut!(state.head_0x0c),
        ptr::addr_of_mut!(state.head_0x1c),
    ];
    for head in walk_order {
        destroy_embedded_list(head, hooks.list_head_teardown, hooks.memory_free);
    }
    let final_order = [
        ptr::addr_of_mut!(state.head_0x1c),
        ptr::addr_of_mut!(state.head_0x14),
        ptr::addr_of_mut!(state.head_0x0c),
        ptr::addr_of_mut!(state.head_0x04),
    ];
    for head in final_order {
        (hooks.list_head_teardown)(head as *mut u8);
    }
}

// ----------------------------------------------------------------
// Shared map bucket scan and iterator drain (cover/target maps)
// ----------------------------------------------------------------

/// The bucket scan and iterator drain shared by the cover
/// map and target map bodies, identical at both call sites:
///
/// 1. The buckets are scanned from index 0 while the index
///    is below the hash size word; the first non-null bucket
///    entry becomes the iterator state word. When no bucket
///    entry is non-null (or the hash size is zero) the state
///    word stays null and nothing further happens here.
/// 2. While the state word is non-null, the iterator entry
///    runs once per step with the value word zeroed first;
///    when it leaves a non-null value, that value's element
///    teardown runs on it and it is released through the
///    memory manager. The loop repeats while the state word
///    the iterator left behind is non-null.
fn drain_combat_map(
    this: *mut u8,
    hash_size: u32,
    buckets: *mut *mut u8,
    iterator_next: MapIteratorNextFn,
    element_destroy: ObjectTeardownFn,
    memory_free: MemoryFreeFn,
) {
    let mut state_word: *mut u8 = ptr::null_mut();
    let mut index: u32 = 0;
    while index < hash_size {
        // The caller guarantees the bucket array holds at
        // least the counted number of entries.
        let entry = unsafe { *buckets.add(index as usize) };
        if !entry.is_null() {
            state_word = entry;
            break;
        }
        index += 1;
    }
    if !state_word.is_null() {
        loop {
            let mut key_scratch: *mut u8 = ptr::null_mut();
            let mut value_out: *mut u8 = ptr::null_mut();
            iterator_next(
                this,
                &mut state_word,
                &mut key_scratch,
                &mut value_out,
            );
            if !value_out.is_null() {
                element_destroy(value_out);
                memory_free(value_out);
            }
            if state_word.is_null() {
                break;
            }
        }
    }
}

// ----------------------------------------------------------------
// Combat cover map
// ----------------------------------------------------------------

/// Own class table word of the combat cover map class.
pub const COMBAT_COVER_MAP_TABLE_WORD: usize = 0xe1a280;

/// The hooks the combat cover map teardown uses.
pub struct CombatCoverMapTeardownHooks {
    /// Map iterator entry, run by the shared drain.
    pub iterator_next: MapIteratorNextFn,
    /// Element teardown entry, run on each non-null value
    /// the iterator yields.
    pub element_destroy: ObjectTeardownFn,
    /// Memory manager block release.
    pub memory_free: MemoryFreeFn,
    /// Shared map base teardown entry, run on the object
    /// after the drain.
    pub map_base_teardown: ObjectTeardownFn,
    /// Call run through the reference-counted member's inner
    /// object when that inner pointer is non-null.
    pub ref_inner_call: RefInnerCallFn,
    /// Interlocked decrement import, run on the member's
    /// counter word at offset 4.
    pub interlocked_decrement: InterlockedDecrementFn,
    /// Release entry of the reference-counted member, run on
    /// it when its counter reaches zero.
    pub ref_release: ObjectTeardownFn,
    /// Final entry, tail-called last with the object.
    pub tail_destroy: ObjectTeardownFn,
}

/// State of a combat cover map object.
#[repr(C)]
pub struct CombatCoverMapState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Hash size word (offset 0x04): the bucket count the
    /// scan iterates over.
    pub hash_size_0x04: u32,
    /// Bucket array pointer (offset 0x08): an array of entry
    /// pointers, one per bucket. Never written by the body.
    pub buckets_0x08: *mut *mut u8,
    /// Bytes the destructor never touches (offsets
    /// 0x0c..0x10).
    pub reserved_0x0c: [u8; 4],
    /// Reference-counted member (offset 0x10); its counter
    /// word sits at offset 4 and its inner object pointer at
    /// offset 0x18. The slot itself is never written.
    pub member_0x10: *mut u8,
}

impl CombatCoverMapState {
    /// An empty object: no table word, zero hash size, a
    /// null bucket array and a null member.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            hash_size_0x04: 0,
            buckets_0x08: ptr::null_mut(),
            reserved_0x0c: [0; 4],
            member_0x10: ptr::null_mut(),
        }
    }
}

/// Teardown for the combat cover map. The steps run in
/// exactly this order:
///
/// 1. The own table word is stored at offset 0.
/// 2. The shared bucket scan and iterator drain runs (see
///    `drain_combat_map`).
/// 3. The shared map base teardown runs on the object.
/// 4. When the member at offset 0x10 is non-null and the
///    inner object pointer at its offset 0x18 is non-null,
///    the inner call runs with the inner object and the
///    member as its argument.
/// 5. The member is reloaded; when it is non-null, the
///    interlocked decrement runs on its counter word at
///    offset 4, and when that reaches zero its release
///    entry runs on it. The slot is never cleared.
/// 6. The final entry is tail-called with the object.
pub fn destroy_combat_cover_map(
    state: &mut CombatCoverMapState,
    hooks: &CombatCoverMapTeardownHooks,
) {
    let this = state as *mut CombatCoverMapState as *mut u8;
    unsafe { ptr::write_unaligned(this as *mut u32, COMBAT_COVER_MAP_TABLE_WORD as u32) };
    drain_combat_map(
        this,
        state.hash_size_0x04,
        state.buckets_0x08,
        hooks.iterator_next,
        hooks.element_destroy,
        hooks.memory_free,
    );
    (hooks.map_base_teardown)(this);
    let member = state.member_0x10;
    if !member.is_null() {
        let inner = unsafe { *(member.add(0x18) as *const *mut u8) };
        if !inner.is_null() {
            (hooks.ref_inner_call)(inner, member);
        }
    }
    let member = state.member_0x10;
    if !member.is_null() {
        let count_word = unsafe { (member as *mut u32).add(1) };
        if (hooks.interlocked_decrement)(count_word) == 0 {
            (hooks.ref_release)(member);
        }
    }
    (hooks.tail_destroy)(this);
}

// ----------------------------------------------------------------
// Combat target map
// ----------------------------------------------------------------

/// Own class table word of the combat target map class.
pub const COMBAT_TARGET_MAP_TABLE_WORD: usize = 0xe1b018;

/// The hooks the combat target map teardown uses.
pub struct CombatTargetMapTeardownHooks {
    /// Map iterator entry, run by the shared drain.
    pub iterator_next: MapIteratorNextFn,
    /// Element teardown entry, run on each non-null value
    /// the iterator yields.
    pub element_destroy: ObjectTeardownFn,
    /// Memory manager block release.
    pub memory_free: MemoryFreeFn,
    /// Shared map base teardown entry, run on the object
    /// after the drain.
    pub map_base_teardown: ObjectTeardownFn,
    /// Final entry, tail-called last with the object.
    pub tail_destroy: ObjectTeardownFn,
}

/// State of a combat target map object.
#[repr(C)]
pub struct CombatTargetMapState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Hash size word (offset 0x04): the bucket count the
    /// scan iterates over.
    pub hash_size_0x04: u32,
    /// Bucket array pointer (offset 0x08): an array of entry
    /// pointers, one per bucket. Never written by the body.
    pub buckets_0x08: *mut *mut u8,
}

impl CombatTargetMapState {
    /// An empty object: no table word, zero hash size and a
    /// null bucket array.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            hash_size_0x04: 0,
            buckets_0x08: ptr::null_mut(),
        }
    }
}

/// Teardown for the combat target map. The steps run in
/// exactly this order:
///
/// 1. The own table word is stored at offset 0.
/// 2. The shared bucket scan and iterator drain runs (see
///    `drain_combat_map`).
/// 3. The shared map base teardown runs on the object.
/// 4. The final entry is tail-called with the object.
pub fn destroy_combat_target_map(
    state: &mut CombatTargetMapState,
    hooks: &CombatTargetMapTeardownHooks,
) {
    let this = state as *mut CombatTargetMapState as *mut u8;
    unsafe { ptr::write_unaligned(this as *mut u32, COMBAT_TARGET_MAP_TABLE_WORD as u32) };
    drain_combat_map(
        this,
        state.hash_size_0x04,
        state.buckets_0x08,
        hooks.iterator_next,
        hooks.element_destroy,
        hooks.memory_free,
    );
    (hooks.map_base_teardown)(this);
    (hooks.tail_destroy)(this);
}

// ----------------------------------------------------------------
// Spectator package
// ----------------------------------------------------------------

/// Own class table word of the spectator package class.
pub const SPECTATOR_PACKAGE_TABLE_WORD: usize = 0xe1f924;

/// The hooks the spectator package teardown uses, apart from
/// the package base teardown, which is called directly.
pub struct SpectatorPackageTeardownHooks {
    /// Call run through the reference-counted member's inner
    /// object when that inner pointer is non-null.
    pub ref_inner_call: RefInnerCallFn,
    /// Interlocked decrement import, run on the member's
    /// counter word at offset 4.
    pub interlocked_decrement: InterlockedDecrementFn,
    /// Release entry of the reference-counted member, run on
    /// it when its counter reaches zero.
    pub ref_release: ObjectTeardownFn,
    /// Member teardown entry, run on the sub-object at
    /// offset 0xa0.
    pub member_destroy_0xa0: ObjectTeardownFn,
}

/// State of a spectator package object. The package base
/// sub-object occupies offset 0; the member sub-object sits
/// at offset 0xa0 and the reference-counted member pointer
/// at offset 0xb0.
#[repr(C)]
pub struct SpectatorPackageState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Bytes of the package base sub-object and the member
    /// sub-object (offsets 0x04..0xb0), addressed by offset;
    /// the base teardown reads its own fields from the start
    /// of this range.
    pub reserved_0x04: [u8; 0xac],
    /// Reference-counted member (offset 0xb0); its counter
    /// word sits at offset 4 and its inner object pointer at
    /// offset 0x18.
    pub member_0xb0: *mut u8,
}

impl SpectatorPackageState {
    /// An empty object: no table word and a null member.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 0xac],
            member_0xb0: ptr::null_mut(),
        }
    }
}

/// Teardown for the spectator package. The steps run in
/// exactly this order:
///
/// 1. The own table word is stored at offset 0.
/// 2. First release pass, only when the member at offset
///    0xb0 is non-null: when the inner object pointer at
///    its offset 0x18 is non-null, the inner call runs with
///    the inner object and the member as its argument; then
///    the member is reloaded, and when it is still
///    non-null, the interlocked decrement runs on its
///    counter word at offset 4, its release entry runs on
///    it when the counter reaches zero, and the slot at
///    offset 0xb0 is zeroed.
/// 3. Second release pass: the member is reloaded once
///    more, and when it is non-null the interlocked
///    decrement runs on its counter word at offset 4 and
///    its release entry runs on it when the counter reaches
///    zero. This pass never zeroes the slot. (After a first
///    pass that ran, the slot already reads null, so this
///    pass observes the member only when the first pass did
///    not run or a hook stored a new pointer.)
/// 4. The member teardown runs on the sub-object at offset
///    0xa0.
/// 5. The package base teardown is called with the object
///    itself, unchanged — the base sub-object sits at
///    offset 0.
pub fn destroy_spectator_package(
    state: &mut SpectatorPackageState,
    globals: &TesPackageGlobalInputs,
    package_hooks: &TesPackageTeardownHooks,
    hooks: &SpectatorPackageTeardownHooks,
) {
    let this = state as *mut SpectatorPackageState as *mut u8;
    unsafe { ptr::write_unaligned(this as *mut u32, SPECTATOR_PACKAGE_TABLE_WORD as u32) };
    let member = state.member_0xb0;
    if !member.is_null() {
        let inner = unsafe { *(member.add(0x18) as *const *mut u8) };
        if !inner.is_null() {
            (hooks.ref_inner_call)(inner, member);
        }
        let member = state.member_0xb0;
        if !member.is_null() {
            let count_word = unsafe { (member as *mut u32).add(1) };
            if (hooks.interlocked_decrement)(count_word) == 0 {
                (hooks.ref_release)(member);
            }
            state.member_0xb0 = ptr::null_mut();
        }
    }
    let member = state.member_0xb0;
    if !member.is_null() {
        let count_word = unsafe { (member as *mut u32).add(1) };
        if (hooks.interlocked_decrement)(count_word) == 0 {
            (hooks.ref_release)(member);
        }
    }
    (hooks.member_destroy_0xa0)(unsafe { this.add(0xa0) });
    // The base sub-object sits at offset 0, so the base
    // teardown receives the object pointer unchanged.
    let package_state =
        unsafe { &mut *(this as *mut TesPackageState) };
    destroy_tes_package(package_state, globals, package_hooks);
}

#[cfg(test)]
mod combat_package_dtor_tests {
    use super::*;
    use crate::tes_small_form_dtors::TES_PACKAGE_TABLE_WORD;
    use std::sync::Mutex;

    /// Ordered event log shared by the recording entries.
    static EVENTS: Mutex<Vec<String>> = Mutex::new(Vec::new());
    /// Serialises these tests, which share the recording
    /// entries and the fake iterator script.
    static TEST_LOCK: Mutex<()> = Mutex::new(());

    fn reset_events() {
        EVENTS.lock().unwrap().clear();
        ITER_SCRIPT.lock().unwrap().clear();
    }

    fn events() -> Vec<String> {
        EVENTS.lock().unwrap().clone()
    }

    fn log(event: String) {
        EVENTS.lock().unwrap().push(event);
    }

    /// Recording entry for hooks called with the object or a
    /// member pointer; the label says which hook it stands
    /// for, and the table word at offset 0 is included so a
    /// test can pin which table word a call observed.
    macro_rules! recording_hook {
        ($name:ident, $label:expr) => {
            fn $name(target: *mut u8) {
                let table = unsafe { ptr::read_unaligned(target as *const u32) };
                log(format!(
                    "{}:{}:table={:x}",
                    $label, target as usize, table
                ));
            }
        };
    }

    recording_hook!(rec_planner_first, "planner-first");
    recording_hook!(rec_member_0x20c8, "member-20c8");
    recording_hook!(rec_critsec, "critsec");
    recording_hook!(rec_list_teardown, "list-teardown");
    /// The recording element teardown: logs the value pointer
    /// only — the values are stand-in addresses, never real
    /// objects, so no table word is read from them.
    fn rec_element_destroy(value: *mut u8) {
        log(format!("element-destroy:{}", value as usize));
    }
    recording_hook!(rec_map_base, "map-base");
    recording_hook!(rec_cover_tail, "cover-tail");
    recording_hook!(rec_target_tail, "target-tail");
    recording_hook!(rec_ref_release, "ref-release");
    recording_hook!(rec_member_0xa0, "member-a0");
    recording_hook!(rec_package_own, "package-own");
    recording_hook!(rec_package_data, "package-data");
    recording_hook!(rec_package_shared, "package-shared");
    recording_hook!(rec_package_vector, "package-vector");
    recording_hook!(rec_package_base, "package-form-base");

    /// The recording memory manager release: logs the block.
    fn rec_memory_free(block: *mut u8) {
        log(format!("free:{}", block as usize));
    }

    /// The recording inner call: logs inner and member.
    fn rec_ref_inner_call(inner: *mut u8, member: *mut u8) {
        log(format!(
            "inner-call:{}:{}",
            inner as usize, member as usize
        ));
    }

    /// Decrement stub whose result stays above zero.
    fn rec_decrement_nonzero(counter: *mut u32) -> u32 {
        log(format!("decrement:{}", counter as usize));
        1
    }

    /// Decrement stub whose result reaches zero.
    fn rec_decrement_zero(counter: *mut u32) -> u32 {
        log(format!("decrement:{}", counter as usize));
        0
    }

    /// One scripted iterator step: the value to yield and the
    /// state word to leave behind.
    struct IterStep {
        value: usize,
        next_state: usize,
    }

    /// The fake iterator's remaining script, consumed in
    /// order.
    static ITER_SCRIPT: Mutex<Vec<IterStep>> = Mutex::new(Vec::new());

    /// The recording fake iterator: logs the owner, the state
    /// word it was entered with and the value slot it was
    /// handed (which the drain must have zeroed), then plays
    /// the next scripted step.
    fn rec_iterator_next(
        owner: *mut u8,
        state_word: *mut *mut u8,
        _key_scratch: *mut *mut u8,
        value_out: *mut *mut u8,
    ) {
        let entered_state = unsafe { *state_word } as usize;
        let entered_value = unsafe { *value_out } as usize;
        log(format!(
            "iter:{}:state={}:value-slot={}",
            owner as usize, entered_state, entered_value
        ));
        let step = ITER_SCRIPT.lock().unwrap().remove(0);
        unsafe {
            *value_out = step.value as *mut u8;
            *state_word = step.next_state as *mut u8;
        }
    }

    fn script(steps: &[(usize, usize)]) {
        *ITER_SCRIPT.lock().unwrap() = steps
            .iter()
            .map(|&(value, next_state)| IterStep { value, next_state })
            .collect();
    }

    /// Builds one list node holding the given value and next
    /// pointer. The node is leaked; the tests observe the
    /// recorded releases instead of freeing.
    fn make_node(value: usize, next: *mut CombatListNode) -> *mut CombatListNode {
        Box::leak(Box::new(CombatListNode {
            value: value as *mut u8,
            next,
        }))
    }

    /// Builds a bucket array from the given entries. The
    /// array is leaked.
    fn make_buckets(entries: &[usize]) -> *mut *mut u8 {
        let mut buckets: Vec<*mut u8> =
            entries.iter().map(|&entry| entry as *mut u8).collect();
        let buckets_ptr = buckets.as_mut_ptr();
        std::mem::forget(buckets);
        buckets_ptr
    }

    /// Builds a fake reference-counted member: a leaked word
    /// array whose word at offset 0x18 holds the given inner
    /// pointer. Its counter word sits at offset 4.
    fn make_ref_member(inner: usize) -> *mut u8 {
        let words: Vec<usize> = vec![0; 8];
        let base = Box::leak(words.into_boxed_slice()).as_mut_ptr() as *mut u8;
        unsafe {
            *(base.add(0x18) as *mut usize) = inner;
        }
        base
    }

    // --------------------------------------------------------
    // Combat planner
    // --------------------------------------------------------

    fn planner_hooks() -> CombatPlannerTeardownHooks {
        CombatPlannerTeardownHooks {
            planner_first: rec_planner_first,
            member_destroy_0x20c8: rec_member_0x20c8,
            critical_section_teardown: rec_critsec,
        }
    }

    #[test]
    fn planner_full_sequence_with_table_words() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = CombatPlannerState::new();
        let base = &mut state as *mut CombatPlannerState as usize;
        destroy_combat_planner(&mut state, &planner_hooks());
        assert_eq!(
            events(),
            vec![
                format!(
                    "planner-first:{}:table={:x}",
                    base, COMBAT_PLANNER_TABLE_WORD
                ),
                format!("member-20c8:{}:table=0", base + 0x20c8),
                format!("critsec:{}:table=0", base + 0x20b8),
                format!("critsec:{}:table=0", base + 0x04),
            ]
        );
        assert_eq!(unsafe { ptr::read_unaligned((&state as *const CombatPlannerState) as *const u32) }, COMBAT_PLANNER_BASE_TABLE_WORD as u32);
    }

    #[test]
    fn planner_critsec_offsets_run_in_body_order() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = CombatPlannerState::new();
        let base = &mut state as *mut CombatPlannerState as usize;
        destroy_combat_planner(&mut state, &planner_hooks());
        let critsec_targets: Vec<String> = events()
            .into_iter()
            .filter(|event| event.starts_with("critsec:"))
            .collect();
        assert_eq!(
            critsec_targets,
            vec![
                format!("critsec:{}:table=0", base + 0x20b8),
                format!("critsec:{}:table=0", base + 0x04),
            ]
        );
    }

    #[test]
    fn planner_member_hook_receives_member_sub_object() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = CombatPlannerState::new();
        let base = &mut state as *mut CombatPlannerState as usize;
        destroy_combat_planner(&mut state, &planner_hooks());
        // Exactly four hook calls, none of them a free: the
        // body has no conditionals and no releases.
        assert_eq!(events().len(), 4);
        assert!(events()[1].starts_with(&format!("member-20c8:{}", base + 0x20c8)));
    }

    // --------------------------------------------------------
    // Combat goal
    // --------------------------------------------------------

    fn goal_hooks() -> CombatGoalTeardownHooks {
        CombatGoalTeardownHooks {
            list_head_teardown: rec_list_teardown,
            memory_free: rec_memory_free,
        }
    }

    #[test]
    fn goal_empty_lists_run_only_final_head_teardowns() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = CombatGoalState::new();
        let head_c = ptr::addr_of_mut!(state.head_0x0c) as usize;
        let head_4 = ptr::addr_of_mut!(state.head_0x04) as usize;
        destroy_combat_goal(&mut state, &goal_hooks());
        assert_eq!(
            events(),
            vec![
                format!("list-teardown:{}:table=0", head_c),
                format!("list-teardown:{}:table=0", head_4),
            ]
        );
        assert_eq!(state.vtable, COMBAT_GOAL_TABLE_WORD);
    }

    #[test]
    fn goal_single_node_lists_free_values_and_zero_heads() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = CombatGoalState::new();
        state.head_0x04.value = 0x9100 as *mut u8;
        state.head_0x0c.value = 0x9200 as *mut u8;
        let head_c = ptr::addr_of_mut!(state.head_0x0c) as usize;
        let head_4 = ptr::addr_of_mut!(state.head_0x04) as usize;
        destroy_combat_goal(&mut state, &goal_hooks());
        assert_eq!(
            events(),
            vec![
                format!("free:{}", 0x9100_usize),
                format!("free:{}", 0x9200_usize),
                format!("list-teardown:{}:table=0", head_c),
                format!("list-teardown:{}:table=0", head_4),
            ]
        );
        // Each head's value word was zeroed by its walk.
        assert!(state.head_0x04.value.is_null());
        assert!(state.head_0x0c.value.is_null());
    }

    #[test]
    fn goal_multi_node_chain_splices_in_order() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let node_c = make_node(0x9330, ptr::null_mut());
        let node_b = make_node(0x9320, node_c);
        let mut state = CombatGoalState::new();
        state.head_0x04.value = 0x9310 as *mut u8;
        state.head_0x04.next = node_b;
        let head_c = ptr::addr_of_mut!(state.head_0x0c) as usize;
        let head_4 = ptr::addr_of_mut!(state.head_0x04) as usize;
        destroy_combat_goal(&mut state, &goal_hooks());
        assert_eq!(
            events(),
            vec![
                format!("free:{}", 0x9310_usize),
                format!(
                    "list-teardown:{}:table={:x}",
                    node_b as usize, 0x9320_u32
                ),
                format!("free:{}", node_b as usize),
                format!("free:{}", 0x9320_usize),
                format!(
                    "list-teardown:{}:table={:x}",
                    node_c as usize, 0x9330_u32
                ),
                format!("free:{}", node_c as usize),
                format!("free:{}", 0x9330_usize),
                format!("list-teardown:{}:table=0", head_c),
                format!("list-teardown:{}:table=0", head_4),
            ]
        );
        // The spliced nodes had their next words zeroed and
        // the head ends empty.
        assert!(unsafe { (*node_b).next }.is_null());
        assert!(unsafe { (*node_c).next }.is_null());
        assert!(state.head_0x04.value.is_null());
    }

    #[test]
    fn goal_null_value_with_next_node_walks_nothing() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let node = make_node(0x9400, ptr::null_mut());
        let mut state = CombatGoalState::new();
        // The walk condition reads only the value word: a
        // null value ends the walk even with a next node set.
        state.head_0x04.next = node;
        destroy_combat_goal(&mut state, &goal_hooks());
        assert_eq!(
            events()
                .iter()
                .filter(|event| event.starts_with("free:"))
                .count(),
            0
        );
        assert_eq!(events().len(), 2);
        // The next node is left completely untouched.
        assert_eq!(unsafe { (*node).value } as usize, 0x9400);
    }

    // --------------------------------------------------------
    // Combat action
    // --------------------------------------------------------

    fn action_hooks() -> CombatActionTeardownHooks {
        CombatActionTeardownHooks {
            list_head_teardown: rec_list_teardown,
            memory_free: rec_memory_free,
        }
    }

    /// The four head addresses of an action state, in the
    /// order the final teardowns visit them.
    fn action_final_addresses(state: &mut CombatActionState) -> Vec<usize> {
        vec![
            ptr::addr_of_mut!(state.head_0x1c) as usize,
            ptr::addr_of_mut!(state.head_0x14) as usize,
            ptr::addr_of_mut!(state.head_0x0c) as usize,
            ptr::addr_of_mut!(state.head_0x04) as usize,
        ]
    }

    fn action_final_events(state: &mut CombatActionState) -> Vec<String> {
        action_final_addresses(state)
            .iter()
            .map(|address| format!("list-teardown:{}:table=0", address))
            .collect()
    }

    #[test]
    fn action_empty_lists_run_final_teardowns_in_order() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = CombatActionState::new();
        let expected = action_final_events(&mut state);
        destroy_combat_action(&mut state, &action_hooks());
        assert_eq!(events(), expected);
        assert_eq!(state.vtable, COMBAT_ACTION_TABLE_WORD);
    }

    #[test]
    fn action_walks_heads_in_walk_order_then_finals() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = CombatActionState::new();
        state.head_0x14.value = 0xa140 as *mut u8;
        state.head_0x04.value = 0xa040 as *mut u8;
        state.head_0x0c.value = 0xa0c0 as *mut u8;
        state.head_0x1c.value = 0xa1c0 as *mut u8;
        let mut expected = vec![
            format!("free:{}", 0xa140_usize),
            format!("free:{}", 0xa040_usize),
            format!("free:{}", 0xa0c0_usize),
            format!("free:{}", 0xa1c0_usize),
        ];
        expected.extend(action_final_events(&mut state));
        destroy_combat_action(&mut state, &action_hooks());
        assert_eq!(events(), expected);
        assert!(state.head_0x14.value.is_null());
        assert!(state.head_0x04.value.is_null());
        assert!(state.head_0x0c.value.is_null());
        assert!(state.head_0x1c.value.is_null());
    }

    #[test]
    fn action_multi_node_chain_in_one_head() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let node_b = make_node(0xa420, ptr::null_mut());
        let mut state = CombatActionState::new();
        state.head_0x04.value = 0xa410 as *mut u8;
        state.head_0x04.next = node_b;
        let mut expected = vec![
            format!("free:{}", 0xa410_usize),
            format!(
                "list-teardown:{}:table={:x}",
                node_b as usize, 0xa420_u32
            ),
            format!("free:{}", node_b as usize),
            format!("free:{}", 0xa420_usize),
        ];
        expected.extend(action_final_events(&mut state));
        destroy_combat_action(&mut state, &action_hooks());
        assert_eq!(events(), expected);
        assert!(unsafe { (*node_b).next }.is_null());
        assert!(state.head_0x04.value.is_null());
    }

    #[test]
    fn action_null_value_head_with_next_walks_nothing() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let node = make_node(0xa500, ptr::null_mut());
        let mut state = CombatActionState::new();
        state.head_0x1c.next = node;
        destroy_combat_action(&mut state, &action_hooks());
        assert_eq!(
            events()
                .iter()
                .filter(|event| event.starts_with("free:"))
                .count(),
            0
        );
        assert_eq!(events().len(), 4);
        assert_eq!(unsafe { (*node).value } as usize, 0xa500);
    }

    #[test]
    fn action_other_heads_unaffected_by_one_heads_walk() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = CombatActionState::new();
        state.head_0x0c.value = 0xa600 as *mut u8;
        destroy_combat_action(&mut state, &action_hooks());
        // Only the populated head produced a free, before all
        // four final teardowns.
        assert_eq!(events()[0], format!("free:{}", 0xa600_usize));
        assert_eq!(events().len(), 5);
        assert!(state.head_0x0c.value.is_null());
    }

    // --------------------------------------------------------
    // Combat cover map
    // --------------------------------------------------------

    fn cover_hooks(decrement: InterlockedDecrementFn) -> CombatCoverMapTeardownHooks {
        CombatCoverMapTeardownHooks {
            iterator_next: rec_iterator_next,
            element_destroy: rec_element_destroy,
            memory_free: rec_memory_free,
            map_base_teardown: rec_map_base,
            ref_inner_call: rec_ref_inner_call,
            interlocked_decrement: decrement,
            ref_release: rec_ref_release,
            tail_destroy: rec_cover_tail,
        }
    }

    #[test]
    fn cover_empty_map_runs_base_and_tail_only() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = CombatCoverMapState::new();
        let base = &mut state as *mut CombatCoverMapState as usize;
        destroy_combat_cover_map(&mut state, &cover_hooks(rec_decrement_nonzero));
        assert_eq!(
            events(),
            vec![
                format!("map-base:{}:table={:x}", base, COMBAT_COVER_MAP_TABLE_WORD),
                format!("cover-tail:{}:table={:x}", base, COMBAT_COVER_MAP_TABLE_WORD),
            ]
        );
        assert_eq!(unsafe { ptr::read_unaligned((&state as *const CombatCoverMapState) as *const u32) }, COMBAT_COVER_MAP_TABLE_WORD as u32);
    }

    #[test]
    fn cover_scan_finds_first_non_null_bucket_and_drains() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let buckets = make_buckets(&[0, 0xb100, 0xb200]);
        let mut state = CombatCoverMapState::new();
        state.hash_size_0x04 = 3;
        state.buckets_0x08 = buckets;
        let base = &mut state as *mut CombatCoverMapState as usize;
        script(&[(0xb910, 0xb200), (0xb920, 0)]);
        destroy_combat_cover_map(&mut state, &cover_hooks(rec_decrement_nonzero));
        assert_eq!(
            events(),
            vec![
                // The scan skipped the null first bucket; the
                // iterator was entered with the second
                // bucket's entry and a zeroed value slot.
                format!("iter:{}:state={}:value-slot=0", base, 0xb100_usize),
                format!("element-destroy:{}", 0xb910_usize),
                format!("free:{}", 0xb910_usize),
                format!("iter:{}:state={}:value-slot=0", base, 0xb200_usize),
                format!("element-destroy:{}", 0xb920_usize),
                format!("free:{}", 0xb920_usize),
                format!("map-base:{}:table={:x}", base, COMBAT_COVER_MAP_TABLE_WORD),
                format!("cover-tail:{}:table={:x}", base, COMBAT_COVER_MAP_TABLE_WORD),
            ]
        );
    }

    #[test]
    fn cover_null_yielded_value_skips_destroy_and_free() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let buckets = make_buckets(&[0xb300]);
        let mut state = CombatCoverMapState::new();
        state.hash_size_0x04 = 1;
        state.buckets_0x08 = buckets;
        let base = &mut state as *mut CombatCoverMapState as usize;
        script(&[(0, 0xb300), (0xb930, 0)]);
        destroy_combat_cover_map(&mut state, &cover_hooks(rec_decrement_nonzero));
        assert_eq!(
            events(),
            vec![
                format!("iter:{}:state={}:value-slot=0", base, 0xb300_usize),
                format!("iter:{}:state={}:value-slot=0", base, 0xb300_usize),
                format!("element-destroy:{}", 0xb930_usize),
                format!("free:{}", 0xb930_usize),
                format!("map-base:{}:table={:x}", base, COMBAT_COVER_MAP_TABLE_WORD),
                format!("cover-tail:{}:table={:x}", base, COMBAT_COVER_MAP_TABLE_WORD),
            ]
        );
    }

    #[test]
    fn cover_member_inner_call_and_decrement_above_zero() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let member = make_ref_member(0xb400);
        let mut state = CombatCoverMapState::new();
        state.member_0x10 = member;
        let base = &mut state as *mut CombatCoverMapState as usize;
        destroy_combat_cover_map(&mut state, &cover_hooks(rec_decrement_nonzero));
        assert_eq!(
            events(),
            vec![
                format!("map-base:{}:table={:x}", base, COMBAT_COVER_MAP_TABLE_WORD),
                format!("inner-call:{}:{}", 0xb400_usize, member as usize),
                format!(
                    "decrement:{}",
                    (member as usize) + 4
                ),
                format!("cover-tail:{}:table={:x}", base, COMBAT_COVER_MAP_TABLE_WORD),
            ]
        );
        // No release above zero, and the slot is never
        // cleared by this body.
        assert_eq!(state.member_0x10, member);
    }

    #[test]
    fn cover_member_decrement_to_zero_releases_without_inner() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let member = make_ref_member(0);
        let mut state = CombatCoverMapState::new();
        state.member_0x10 = member;
        let base = &mut state as *mut CombatCoverMapState as usize;
        destroy_combat_cover_map(&mut state, &cover_hooks(rec_decrement_zero));
        assert_eq!(
            events(),
            vec![
                format!("map-base:{}:table={:x}", base, COMBAT_COVER_MAP_TABLE_WORD),
                format!("decrement:{}", (member as usize) + 4),
                format!("ref-release:{}:table=0", member as usize),
                format!("cover-tail:{}:table={:x}", base, COMBAT_COVER_MAP_TABLE_WORD),
            ]
        );
        assert_eq!(state.member_0x10, member);
    }

    // --------------------------------------------------------
    // Combat target map
    // --------------------------------------------------------

    fn target_hooks() -> CombatTargetMapTeardownHooks {
        CombatTargetMapTeardownHooks {
            iterator_next: rec_iterator_next,
            element_destroy: rec_element_destroy,
            memory_free: rec_memory_free,
            map_base_teardown: rec_map_base,
            tail_destroy: rec_target_tail,
        }
    }

    #[test]
    fn target_empty_map_runs_base_and_tail_only() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = CombatTargetMapState::new();
        let base = &mut state as *mut CombatTargetMapState as usize;
        destroy_combat_target_map(&mut state, &target_hooks());
        assert_eq!(
            events(),
            vec![
                format!("map-base:{}:table={:x}", base, COMBAT_TARGET_MAP_TABLE_WORD),
                format!(
                    "target-tail:{}:table={:x}",
                    base, COMBAT_TARGET_MAP_TABLE_WORD
                ),
            ]
        );
        assert_eq!(unsafe { ptr::read_unaligned((&state as *const CombatTargetMapState) as *const u32) }, COMBAT_TARGET_MAP_TABLE_WORD as u32);
    }

    #[test]
    fn target_scan_finds_first_non_null_bucket_and_drains() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let buckets = make_buckets(&[0, 0, 0xc100]);
        let mut state = CombatTargetMapState::new();
        state.hash_size_0x04 = 3;
        state.buckets_0x08 = buckets;
        let base = &mut state as *mut CombatTargetMapState as usize;
        script(&[(0xc910, 0xc100), (0xc920, 0)]);
        destroy_combat_target_map(&mut state, &target_hooks());
        assert_eq!(
            events(),
            vec![
                format!("iter:{}:state={}:value-slot=0", base, 0xc100_usize),
                format!("element-destroy:{}", 0xc910_usize),
                format!("free:{}", 0xc910_usize),
                format!("iter:{}:state={}:value-slot=0", base, 0xc100_usize),
                format!("element-destroy:{}", 0xc920_usize),
                format!("free:{}", 0xc920_usize),
                format!("map-base:{}:table={:x}", base, COMBAT_TARGET_MAP_TABLE_WORD),
                format!(
                    "target-tail:{}:table={:x}",
                    base, COMBAT_TARGET_MAP_TABLE_WORD
                ),
            ]
        );
    }

    #[test]
    fn target_null_yielded_value_skips_destroy_and_free() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let buckets = make_buckets(&[0xc300]);
        let mut state = CombatTargetMapState::new();
        state.hash_size_0x04 = 1;
        state.buckets_0x08 = buckets;
        script(&[(0, 0)]);
        destroy_combat_target_map(&mut state, &target_hooks());
        assert_eq!(
            events()
                .iter()
                .filter(|event| event.starts_with("element-destroy:"))
                .count(),
            0
        );
        assert_eq!(
            events()
                .iter()
                .filter(|event| event.starts_with("free:"))
                .count(),
            0
        );
        assert_eq!(events().len(), 3);
    }

    #[test]
    fn target_zero_hash_size_never_scans_buckets() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let buckets = make_buckets(&[0xc400]);
        let mut state = CombatTargetMapState::new();
        state.hash_size_0x04 = 0;
        state.buckets_0x08 = buckets;
        let base = &mut state as *mut CombatTargetMapState as usize;
        destroy_combat_target_map(&mut state, &target_hooks());
        assert_eq!(
            events(),
            vec![
                format!("map-base:{}:table={:x}", base, COMBAT_TARGET_MAP_TABLE_WORD),
                format!(
                    "target-tail:{}:table={:x}",
                    base, COMBAT_TARGET_MAP_TABLE_WORD
                ),
            ]
        );
    }

    // --------------------------------------------------------
    // Spectator package
    // --------------------------------------------------------

    /// Recording package registration entry.
    fn rec_package_register(manager: *mut u8, package: *mut u8) {
        log(format!(
            "package-register:{}:{}",
            manager as usize, package as usize
        ));
    }

    /// Recording singleton query: returns a non-zero byte so
    /// the flag-bit clear is observable.
    fn rec_package_query_nonzero(singleton: *mut u8, arg: u32) -> u8 {
        log(format!(
            "package-query:{}:{}",
            singleton as usize, arg
        ));
        1
    }

    fn spectator_package_hooks() -> TesPackageTeardownHooks {
        TesPackageTeardownHooks {
            register: rec_package_register,
            singleton_query: rec_package_query_nonzero,
            own_hook: rec_package_own,
            package_data_teardown: rec_package_data,
            shared_hook: rec_package_shared,
            vector_teardown: rec_package_vector,
            form_base_destroy: rec_package_base,
        }
    }

    fn spectator_hooks(decrement: InterlockedDecrementFn) -> SpectatorPackageTeardownHooks {
        SpectatorPackageTeardownHooks {
            ref_inner_call: rec_ref_inner_call,
            interlocked_decrement: decrement,
            ref_release: rec_ref_release,
            member_destroy_0xa0: rec_member_0xa0,
        }
    }

    fn spectator_globals() -> TesPackageGlobalInputs {
        TesPackageGlobalInputs {
            singleton: 0xd100 as *mut u8,
            singleton_flag_byte: 1,
            watched_flags: 0,
        }
    }

    /// The expected package-base event sequence for a
    /// spectator object at `base` whose singleton flag byte
    /// is set (so no registration runs) and whose query
    /// returns non-zero.
    fn expected_package_base_events(base: usize) -> Vec<String> {
        vec![
            format!("package-query:{}:{}", 0xd100_usize, 0),
            format!(
                "package-own:{}:table={:x}",
                base, TES_PACKAGE_TABLE_WORD
            ),
            format!("package-data:{}:table=0", base + 0x6c),
            format!("package-data:{}:table=0", base + 0x5c),
            format!("package-data:{}:table=0", base + 0x4c),
            format!("package-shared:{}:table=0", base + 0x40),
            format!("package-vector:{}:table=0", base + 0x38),
            format!(
                "package-form-base:{}:table={:x}",
                base, TES_PACKAGE_TABLE_WORD
            ),
        ]
    }

    #[test]
    fn spectator_null_member_runs_member_hook_then_package_base() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = SpectatorPackageState::new();
        let base = &mut state as *mut SpectatorPackageState as usize;
        destroy_spectator_package(
            &mut state,
            &spectator_globals(),
            &spectator_package_hooks(),
            &spectator_hooks(rec_decrement_nonzero),
        );
        let mut expected = vec![format!("member-a0:{}:table=0", base + 0xa0)];
        expected.extend(expected_package_base_events(base));
        assert_eq!(events(), expected);
        // The base teardown stored its own table word last.
        assert_eq!(state.vtable, TES_PACKAGE_TABLE_WORD);
    }

    #[test]
    fn spectator_member_inner_call_and_decrement_above_zero() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let member = make_ref_member(0xd200);
        let mut state = SpectatorPackageState::new();
        state.member_0xb0 = member;
        let base = &mut state as *mut SpectatorPackageState as usize;
        destroy_spectator_package(
            &mut state,
            &spectator_globals(),
            &spectator_package_hooks(),
            &spectator_hooks(rec_decrement_nonzero),
        );
        let mut expected = vec![
            format!("inner-call:{}:{}", 0xd200_usize, member as usize),
            // The decrement ran on the counter word at
            // member+4, exactly once: the first pass cleared
            // the slot, so the second pass observed null.
            format!("decrement:{}", (member as usize) + 4),
            format!("member-a0:{}:table=0", base + 0xa0),
        ];
        expected.extend(expected_package_base_events(base));
        assert_eq!(events(), expected);
        assert!(state.member_0xb0.is_null());
    }

    #[test]
    fn spectator_member_decrement_to_zero_releases_and_clears() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let member = make_ref_member(0);
        let mut state = SpectatorPackageState::new();
        state.member_0xb0 = member;
        let base = &mut state as *mut SpectatorPackageState as usize;
        destroy_spectator_package(
            &mut state,
            &spectator_globals(),
            &spectator_package_hooks(),
            &spectator_hooks(rec_decrement_zero),
        );
        let mut expected = vec![
            format!("decrement:{}", (member as usize) + 4),
            format!("ref-release:{}:table=0", member as usize),
            format!("member-a0:{}:table=0", base + 0xa0),
        ];
        expected.extend(expected_package_base_events(base));
        assert_eq!(events(), expected);
        // No inner call (the inner pointer was null), the
        // slot was cleared by the first pass, and the second
        // pass therefore ran no second decrement.
        assert!(state.member_0xb0.is_null());
        assert_eq!(
            events()
                .iter()
                .filter(|event| event.starts_with("decrement:"))
                .count(),
            1
        );
    }
}

