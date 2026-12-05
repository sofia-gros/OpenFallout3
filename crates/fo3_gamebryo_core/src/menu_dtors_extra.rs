//! Additional menu destructor cores.
//!
//! Ten menus whose teardown chains into the shared menu base
//! body. Each body stores its own class table word, performs
//! its menu-specific member and global teardown in a fixed
//! order, and runs the menu base body last. The global slots
//! are modelled as a caller-supplied state struct, following
//! the small-menu pattern: every global read or write of a
//! body is a field access on that struct, in body order.
//!
//! Several bodies run a checked reference release on a global
//! slot: a non-null object has the count word at its byte
//! offset 4 decremented, and when the decrement reaches zero
//! the object's deleting entry (the table entry at offset 4)
//! runs; whether the slot itself is cleared, and where, is a
//! per-body property stated at each site.

use std::ptr;

use crate::menu_dtors::{
    destroy_menu, InterlockedDecrementFn, ListBoxDestroyFn, MemoryManagerFreeFn,
    MenuBaseContext, MenuState, MenuTeardownHooks, RefObjectDeletingCallFn,
};

/// Own class table word of the hacking menu.
pub const HACKING_MENU_TABLE_WORD: usize = 0xe05354;

/// Own class table word of the heads-up-display main menu.
pub const HUD_MAIN_MENU_TABLE_WORD: usize = 0xe056ac;

/// Own class table word of the lock picking menu.
pub const LOCK_PICK_MENU_TABLE_WORD: usize = 0xe0658c;

/// Own class table word of the map menu.
pub const MAP_MENU_TABLE_WORD: usize = 0xe06f44;

/// Own class table word of the race/sex menu.
pub const RACE_SEX_MENU_TABLE_WORD: usize = 0xe072e4;

/// Own class table word of the start menu.
pub const START_MENU_TABLE_WORD: usize = 0xe081c4;

/// Own class table word of the surgery menu.
pub const SURGERY_MENU_TABLE_WORD: usize = 0xe046cc;

/// Own class table word of the stats menu.
pub const STATS_MENU_TABLE_WORD: usize = 0xe04884;

/// Own class table word of the barter menu.
pub const BARTER_MENU_TABLE_WORD: usize = 0xe04a04;

/// Own class table word of the computers menu.
pub const COMPUTERS_MENU_TABLE_WORD: usize = 0xe04d74;

/// Address of the global list object the hacking menu drains
/// its two member lists onto: the remove entry runs on this
/// address, the flush entry receives it, and its first word
/// is the flush entry's third argument.
pub const HACKING_LIST_OBJECT_ADDRESS: usize = 0x106e5a0;

/// Address of the global slot holding the current hacking
/// menu, cleared by its body.
pub const HACKING_CURRENT_MENU_ADDRESS: usize = 0x10761cc;

/// Address of the string argument handed to the terminal
/// list lookup entry by the hacking menu body.
pub const HACKING_TERMINAL_STRING_ADDRESS: usize = 0x10761d4;

/// Address of the string argument handed to the terminal
/// list lookup entry by the computers menu body.
pub const COMPUTERS_TERMINAL_STRING_ADDRESS: usize = 0x1075ffc;

/// Address of the global tile object the start menu body
/// hands to its tile teardown entry after clearing the
/// shared tile slot.
pub const START_MENU_TILE_OBJECT_ADDRESS: usize = 0x1077160;

/// Address of the shared global tile object slot. The start
/// menu body reads it, runs a gated fade sequence on it, and
/// clears it; the credits menu body releases through the
/// same slot.
pub const SHARED_TILE_OBJECT_ADDRESS: usize = 0x10770ac;

/// Signature of an entry receiving an object pointer and a
/// fixed flag word (the deleting entry at table offset 0 and
/// the value deleting entry of the hacking list walk).
pub type ObjectDeleteFn = fn(*mut u8, u32);

/// Signature of the menu manager entry at table offset
/// 0xe8. It receives the manager object and one argument
/// word (a global slot value).
pub type ManagerSlotCallFn = fn(*mut u8, *mut u8);

/// Signature of an entry receiving only an object pointer:
/// member hooks, the singleton hook of the lock picking
/// menu, and the shared list head destroy entry.
pub type MemberHookFn = fn(*mut u8);

/// Signature of the vector deleting iterator entry. It
/// receives the array address, the element size, the
/// element count and the address of the element destructor
/// entry.
pub type VectorIteratorFn = fn(*mut u8, u32, u32, usize);

/// Signature of the two tile sub-object entries run on each
/// element of a tile array member.
pub type TileHookFn = fn(*mut u8);

/// Signature of the terminal list lookup entry. It receives
/// a fixed count word and the address of a global string
/// slot, and returns the list object the destroy entry then
/// runs on.
pub type TerminalLookupFn = fn(u32, usize) -> *mut u8;

/// Signature of the terminal list destroy entry. It
/// receives the lookup result.
pub type TerminalDestroyFn = fn(*mut u8);

/// Signature of the hacking list remove entry. It receives
/// the global list object address and a zero word.
pub type ListRemoveFn = fn(usize, u32);

/// Signature of the hacking list flush entry, run when the
/// global list count reaches zero. It receives the global
/// list object address, a zero word and the first word of
/// the global list object.
pub type ListFlushFn = fn(usize, u32, usize);

/// Signature of an entry receiving an object pointer and a
/// second pointer argument (embedded sub-object entries that
/// run through a table slot).
pub type SubObjectCallFn = fn(*mut u8, *mut u8);

/// Signature of an entry receiving an object pointer and two
/// pointer arguments (the map menu's second sub-object
/// entry).
pub type SubObjectCall2Fn = fn(*mut u8, *mut u8, *mut u8);

/// Runs the checked reference release on one loaded slot
/// value: a null value is skipped entirely; otherwise the
/// count word at byte offset 4 of the object is decremented,
/// and when the decrement reaches zero the object's deleting
/// entry runs. The slot itself is the caller's concern.
fn checked_ref_release(
    object: *mut u8,
    decrement: InterlockedDecrementFn,
    deleting_call: RefObjectDeletingCallFn,
) {
    if object.is_null() {
        return;
    }
    let count_word = unsafe { &mut *(object.add(4) as *mut u32) };
    if decrement(count_word) == 0 {
        deleting_call(object);
    }
}

/// The global slots and objects the ten menu bodies read or
/// write. Each field models one global of the original
/// program; the address constants in this module and in the
/// menu destructor module name them.
pub struct ExtraMenuGlobalState {
    /// Global list head slot of the hacking menu's drain
    /// target list; each drained node is stored here.
    pub hacking_list_head: *mut u8,
    /// Global list count word of the hacking drain target;
    /// decremented once per drained node.
    pub hacking_list_count: u32,
    /// The global list object the hacking drain runs on; its
    /// first word is read when the count reaches zero.
    pub hacking_list_object: *mut u8,
    /// Current hacking menu slot; cleared by its body.
    pub hacking_current_menu: *mut u8,
    /// The menu manager singleton object, handed to the
    /// manager entry by the heads-up-display and lock
    /// picking menu bodies.
    pub menu_manager: *mut u8,
    /// Target object of the heads-up-display body: the
    /// pointer at its byte offset 4 receives a deleting call
    /// at the start of the body, and the slot is cleared
    /// after the member list drain.
    pub hud_target_object: *mut u8,
    /// First reference-counted global of the heads-up-display
    /// body; also the argument of its manager call.
    pub hud_first_ref: *mut u8,
    /// Second reference-counted global of the
    /// heads-up-display body.
    pub hud_second_ref: *mut u8,
    /// First reference-counted global of the lock picking
    /// body; also the argument of its manager call.
    pub lock_pick_first_ref: *mut u8,
    /// Second reference-counted global of the lock picking
    /// body.
    pub lock_pick_second_ref: *mut u8,
    /// Global slot cleared unconditionally by the lock
    /// picking body after the two checked releases.
    pub lock_pick_clear_slot: *mut u8,
    /// Current map menu slot; cleared by its body.
    pub map_current_menu: *mut u8,
    /// Registry object handed to the first call of the
    /// race/sex body, with a zero argument.
    pub race_registry_object: *mut u8,
    /// Global object whose table entry at offset 0x378 the
    /// race/sex body calls; the result is handed to the
    /// following call.
    pub race_global_object: *mut u8,
    /// Floating point global read by the start menu body
    /// when its member flag bit is set.
    pub start_float_value: f32,
    /// Global object handed to the start menu body's first
    /// subsystem call.
    pub start_object: *mut u8,
    /// Shared tile object slot; read, gate-tested and
    /// cleared by the start menu body.
    pub shared_tile_object: *mut u8,
    /// Global byte cleared by the start menu body inside
    /// its fade gate.
    pub start_flag_byte: u8,
    /// Global object handed to the start menu body's
    /// controller call.
    pub start_controller: *mut u8,
    /// Global list slot of the start menu body: freed when
    /// non-null; when null, a fresh zeroed block is
    /// allocated, stored, freed and the slot cleared.
    pub start_list_slot: *mut u8,
    /// First reference-counted global of the surgery body.
    pub surgery_first_ref: *mut u8,
    /// Second reference-counted global of the surgery body.
    pub surgery_second_ref: *mut u8,
    /// Third reference-counted global of the surgery body.
    pub surgery_third_ref: *mut u8,
    /// First global slot of the stats body; cleared
    /// unconditionally at the start of the body.
    pub stats_first_slot: *mut u8,
    /// Second global slot of the stats body; its value is
    /// destroyed and freed, then the slot is cleared before
    /// the list box members run.
    pub stats_second_ref: *mut u8,
    /// Global object of the barter body holding the two
    /// list heads the body walks; the slot is cleared after
    /// the shared singleton call.
    pub barter_object: *mut BarterGlobalObject,
    /// The shared singleton object handed to the barter
    /// body's singleton call.
    pub tes_singleton: *mut u8,
    /// First global slot of the computers body; cleared
    /// unconditionally before the second slot's object is
    /// torn down.
    pub computers_first_slot: *mut u8,
    /// Second global slot of the computers body; its object
    /// is torn down and freed, then the slot is cleared.
    pub computers_second_ref: *mut u8,
}

impl ExtraMenuGlobalState {
    /// All slots null, all words and bytes zero.
    pub const fn new() -> Self {
        Self {
            hacking_list_head: ptr::null_mut(),
            hacking_list_count: 0,
            hacking_list_object: ptr::null_mut(),
            hacking_current_menu: ptr::null_mut(),
            menu_manager: ptr::null_mut(),
            hud_target_object: ptr::null_mut(),
            hud_first_ref: ptr::null_mut(),
            hud_second_ref: ptr::null_mut(),
            lock_pick_first_ref: ptr::null_mut(),
            lock_pick_second_ref: ptr::null_mut(),
            lock_pick_clear_slot: ptr::null_mut(),
            map_current_menu: ptr::null_mut(),
            race_registry_object: ptr::null_mut(),
            race_global_object: ptr::null_mut(),
            start_float_value: 0.0,
            start_object: ptr::null_mut(),
            shared_tile_object: ptr::null_mut(),
            start_flag_byte: 0,
            start_controller: ptr::null_mut(),
            start_list_slot: ptr::null_mut(),
            surgery_first_ref: ptr::null_mut(),
            surgery_second_ref: ptr::null_mut(),
            surgery_third_ref: ptr::null_mut(),
            stats_first_slot: ptr::null_mut(),
            stats_second_ref: ptr::null_mut(),
            barter_object: ptr::null_mut(),
            tes_singleton: ptr::null_mut(),
            computers_first_slot: ptr::null_mut(),
            computers_second_ref: ptr::null_mut(),
        }
    }
}

// ----------------------------------------------------------------
// Hacking menu
// ----------------------------------------------------------------

/// One node of the counted intrusive lists the hacking menu
/// body drains: a link word, a back-link word and the value
/// object pointer.
#[repr(C)]
pub struct HackingListNode {
    /// Link word (offset 0): the next node of the member
    /// list while draining, and the previous global list
    /// head once the node has been moved.
    pub link_0x00: *mut HackingListNode,
    /// Back-link word (offset 4): cleared on the successor
    /// node and on the drained node itself.
    pub back_link_0x04: *mut HackingListNode,
    /// Value object pointer (offset 8): cleared before the
    /// remove entry runs; the saved value receives a
    /// deleting call after the member count is decremented.
    pub value_0x08: *mut u8,
}

impl HackingListNode {
    /// An empty node.
    pub const fn new() -> Self {
        Self {
            link_0x00: ptr::null_mut(),
            back_link_0x04: ptr::null_mut(),
            value_0x08: ptr::null_mut(),
        }
    }
}

/// One counted intrusive list member of the hacking menu:
/// a head pointer, a tail pointer and a count word.
#[repr(C)]
pub struct HackingListSlot {
    /// Head node pointer.
    pub head: *mut HackingListNode,
    /// Tail node pointer; cleared when the drained node's
    /// successor is null.
    pub tail: *mut HackingListNode,
    /// Remaining node count; the drain runs while it is
    /// non-zero and decrements it once per node.
    pub count: u32,
}

impl HackingListSlot {
    /// An empty list.
    pub const fn new() -> Self {
        Self {
            head: ptr::null_mut(),
            tail: ptr::null_mut(),
            count: 0,
        }
    }
}

/// State of a hacking menu.
#[repr(C)]
pub struct HackingMenuState {
    /// The menu base sub-object (offset 0).
    pub menu: MenuState,
    /// Pointer array member (offset 0x28 in the original
    /// layout): forty-six pointers, each torn down through
    /// its hook and freed when non-null.
    pub pointer_array_0x28: [*mut u8; 46],
    /// First counted list member (original offsets 0x168,
    /// 0x16c, 0x170).
    pub first_list: HackingListSlot,
    /// Second counted list member (original offsets 0x174,
    /// 0x178, 0x17c).
    pub second_list: HackingListSlot,
    /// Block pointer member (original offset 0x1b0); freed
    /// through the memory manager with no null gate.
    pub block_0x1b0: *mut u8,
}

impl HackingMenuState {
    /// An empty hacking menu.
    pub const fn new() -> Self {
        Self {
            menu: MenuState::new(),
            pointer_array_0x28: [ptr::null_mut(); 46],
            first_list: HackingListSlot::new(),
            second_list: HackingListSlot::new(),
            block_0x1b0: ptr::null_mut(),
        }
    }
}

/// The teardown entries the hacking menu body uses.
pub struct HackingMenuTeardownHooks {
    /// The menu base entries, used for the chained base body.
    pub base: MenuTeardownHooks,
    /// Removes one drained node from the global list object.
    pub list_remove: ListRemoveFn,
    /// Flush entry run when the global list count reaches
    /// zero during a drain.
    pub list_flush: ListFlushFn,
    /// Deleting entry run on each drained node's saved
    /// value, with flag one.
    pub value_delete: ObjectDeleteFn,
    /// Tile sub-object entry run on the member at original
    /// offset 0x188, on each list head member, twice in all
    /// for the 0x188 member.
    pub tile_member: MemberHookFn,
    /// Member entry run on the member at original offset
    /// 0x180, before and after the terminal list teardown.
    pub member_0x180: MemberHookFn,
    /// Memory manager block release.
    pub memory_free: MemoryManagerFreeFn,
    /// First tile entry run on each of the five tile array
    /// elements at original offset 0x12c.
    pub tile_first: TileHookFn,
    /// Second tile entry run on each tile array element.
    pub tile_second: TileHookFn,
    /// Teardown entry run on each non-null pointer array
    /// element before it is freed.
    pub pointer_teardown: MemberHookFn,
    /// Terminal list lookup entry.
    pub terminal_lookup: TerminalLookupFn,
    /// Terminal list destroy entry.
    pub terminal_destroy: TerminalDestroyFn,
    /// Shared list head destroy entry, run on the member at
    /// original offset 0x180 after its second member entry.
    pub list_head_destroy: MemberHookFn,
    /// Vector deleting iterator entry, run on the tile
    /// array.
    pub vector_iterator: VectorIteratorFn,
    /// Member entry run on the member at original offset
    /// 0xe0, last before the base body.
    pub member_0xe0: MemberHookFn,
}

/// Drains one counted list member of the hacking menu onto
/// the global list. Per node, in order: the head node is
/// unlinked (its successor's back-link is cleared, or the
/// tail slot when the successor is null), its value is saved
/// and cleared, the remove entry runs on the global list
/// object, the node's back-link is cleared, the node is
/// stored onto the global list head after linking it to the
/// previous head while the global count is decremented, the
/// flush entry runs when that count reaches zero, the member
/// count is decremented, and the saved value receives its
/// deleting call when non-null. The drain repeats while the
/// member count is non-zero.
fn drain_hacking_list(
    slot: &mut HackingListSlot,
    hooks: &HackingMenuTeardownHooks,
    globals: &mut ExtraMenuGlobalState,
) {
    while slot.count != 0 {
        let node = slot.head;
        let next = unsafe { (*node).link_0x00 };
        slot.head = next;
        if !next.is_null() {
            unsafe { (*next).back_link_0x04 = ptr::null_mut() };
        } else {
            slot.tail = ptr::null_mut();
        }
        let value = unsafe { (*node).value_0x08 };
        unsafe { (*node).value_0x08 = ptr::null_mut() };
        (hooks.list_remove)(HACKING_LIST_OBJECT_ADDRESS, 0);
        unsafe { (*node).back_link_0x04 = ptr::null_mut() };
        unsafe {
            (*node).link_0x00 = globals.hacking_list_head as *mut HackingListNode;
        }
        globals.hacking_list_count = globals.hacking_list_count.wrapping_sub(1);
        globals.hacking_list_head = node as *mut u8;
        if globals.hacking_list_count == 0 {
            let first_word = unsafe {
                ptr::read_unaligned(globals.hacking_list_object as *const usize)
            };
            (hooks.list_flush)(HACKING_LIST_OBJECT_ADDRESS, 0, first_word);
        }
        slot.count = slot.count.wrapping_sub(1);
        if !value.is_null() {
            (hooks.value_delete)(value, 1);
        }
    }
}

/// Teardown for a hacking menu:
///
/// 1. The own table word is stored at offset 0.
/// 2. The first counted list member is drained onto the
///    global list, then the second counted list member.
/// 3. The tile member entry runs on the member at original
///    offset 0x188, the member entry runs on the member at
///    original offset 0x180, and the block member is freed
///    with no null gate.
/// 4. The global current-menu slot is cleared.
/// 5. Each of the five tile array elements runs the two
///    tile entries in order.
/// 6. Each of the forty-six pointer array elements, when
///    non-null, runs its teardown entry and is freed.
/// 7. The terminal list lookup runs with count three and
///    the hacking string address; its result runs the
///    terminal destroy entry.
/// 8. The tile member entry runs on the 0x188 member again,
///    the member entry runs on the 0x180 member again, and
///    the list head destroy entry runs on the 0x180 member.
/// 9. The tile member entry runs on the second list head
///    member, then on the first list head member.
/// 10. The vector deleting iterator runs on the tile array
///     (element size twelve, count five).
/// 11. The member entry runs on the member at original
///     offset 0xe0.
/// 12. The menu base body runs on the object as a tail call.
pub fn destroy_hacking_menu(
    state: &mut HackingMenuState,
    hooks: &HackingMenuTeardownHooks,
    globals: &mut ExtraMenuGlobalState,
    context: &mut MenuBaseContext<'_>,
) {
    let owner = state as *mut HackingMenuState as *mut u8;
    state.menu.vtable = HACKING_MENU_TABLE_WORD;
    drain_hacking_list(&mut state.first_list, hooks, globals);
    drain_hacking_list(&mut state.second_list, hooks, globals);
    // The tile member sits at original offset 0x188 and the
    // list member at original offset 0x180.
    let tile_member = unsafe { owner.add(0x188) };
    let list_member = unsafe { owner.add(0x180) };
    (hooks.tile_member)(tile_member);
    (hooks.member_0x180)(list_member);
    (hooks.memory_free)(state.block_0x1b0);
    globals.hacking_current_menu = ptr::null_mut();
    // The tile array sits at original offset 0x12c: five
    // elements of twelve bytes.
    let tile_array = unsafe { owner.add(0x12c) };
    for index in 0..5 {
        let element = unsafe { tile_array.add(index * 0xc) };
        (hooks.tile_first)(element);
        (hooks.tile_second)(element);
    }
    for index in 0..46 {
        let pointer = state.pointer_array_0x28[index];
        if !pointer.is_null() {
            (hooks.pointer_teardown)(pointer);
            (hooks.memory_free)(pointer);
        }
    }
    let terminal = (hooks.terminal_lookup)(3, HACKING_TERMINAL_STRING_ADDRESS);
    (hooks.terminal_destroy)(terminal);
    (hooks.tile_member)(tile_member);
    (hooks.member_0x180)(list_member);
    (hooks.list_head_destroy)(list_member);
    // The list head members sit at the two list slots.
    let second_list_head =
        &mut state.second_list as *mut HackingListSlot as *mut u8;
    let first_list_head =
        &mut state.first_list as *mut HackingListSlot as *mut u8;
    (hooks.tile_member)(second_list_head);
    (hooks.tile_member)(first_list_head);
    (hooks.vector_iterator)(tile_array, 0xc, 5, 0xc24b70);
    // The last member sits at original offset 0xe0.
    let last_member = unsafe { owner.add(0xe0) };
    (hooks.member_0xe0)(last_member);
    destroy_menu(&mut state.menu, &hooks.base, context);
}

// ----------------------------------------------------------------
// Heads-up-display main menu
// ----------------------------------------------------------------

/// Own class table word of the embedded sub-object at
/// original offset 0x168 of the heads-up-display main menu.
pub const HUD_SUB_OBJECT_TABLE_WORD: usize = 0xe05658;

/// One node of the intrusive list the heads-up-display body
/// drains at its embedded head: a value pointer followed by
/// the next node pointer. A node is itself a list head for
/// the shared list head destroy entry.
#[repr(C)]
pub struct HudListNode {
    /// Node value (offset 0); freed by the drain when the
    /// node is the embedded head.
    pub value_0x00: *mut u8,
    /// Next node (offset 4); the drain ends when it is null
    /// or when the current node's value is null.
    pub next_0x04: *mut HudListNode,
}

impl HudListNode {
    /// An empty node.
    pub const fn new() -> Self {
        Self {
            value_0x00: ptr::null_mut(),
            next_0x04: ptr::null_mut(),
        }
    }
}

/// An embedded sub-object with a table word and three
/// pointer fields, torn down inline by several bodies in
/// this module.
#[repr(C)]
pub struct InlineSubObject {
    /// Table word (offset 0).
    pub vtable: usize,
    /// First pointer field (offset 4 in the original
    /// layout).
    pub field_0x04: *mut u8,
    /// Second pointer field (offset 8 in the original
    /// layout).
    pub field_0x08: *mut u8,
    /// Third pointer field (offset 12 in the original
    /// layout).
    pub field_0x0c: *mut u8,
}

impl InlineSubObject {
    /// An empty sub-object.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            field_0x04: ptr::null_mut(),
            field_0x08: ptr::null_mut(),
            field_0x0c: ptr::null_mut(),
        }
    }
}

/// Tears an inline sub-object down in the shape shared by
/// the map and heads-up-display bodies: when its first
/// pointer field is non-null, the call entry runs on the
/// sub-object with that field as argument, and the three
/// pointer fields are then cleared in the order 4, 12, 8.
/// The caller stores the table word first when the body
/// does so.
fn inline_sub_object_teardown(
    sub_object: &mut InlineSubObject,
    call: SubObjectCallFn,
) {
    let argument = sub_object.field_0x04;
    if argument.is_null() {
        return;
    }
    let address = sub_object as *mut InlineSubObject as *mut u8;
    call(address, argument);
    sub_object.field_0x04 = ptr::null_mut();
    sub_object.field_0x0c = ptr::null_mut();
    sub_object.field_0x08 = ptr::null_mut();
}

/// State of a heads-up-display main menu.
#[repr(C)]
pub struct HudMainMenuState {
    /// The menu base sub-object (offset 0).
    pub menu: MenuState,
    /// Embedded head of the drained list (original offset
    /// 0x15c).
    pub list_head_0x15c: HudListNode,
    /// Embedded sub-object (original offset 0x168).
    pub sub_object_0x168: InlineSubObject,
}

impl HudMainMenuState {
    /// An empty heads-up-display main menu.
    pub const fn new() -> Self {
        Self {
            menu: MenuState::new(),
            list_head_0x15c: HudListNode::new(),
            sub_object_0x168: InlineSubObject::new(),
        }
    }
}

/// The teardown entries the heads-up-display main menu body
/// uses.
pub struct HudMainMenuTeardownHooks {
    /// The menu base entries, used for the chained base body.
    pub base: MenuTeardownHooks,
    /// Deleting entry run on the target object's offset-4
    /// pointer, with flag one.
    pub target_delete: ObjectDeleteFn,
    /// Menu manager entry at table offset 0xe8.
    pub manager_call: ManagerSlotCallFn,
    /// Interlocked decrement used by the checked releases.
    pub decrement: InterlockedDecrementFn,
    /// Deleting entry used by the checked releases.
    pub deleting_call: RefObjectDeletingCallFn,
    /// Memory manager block release.
    pub memory_free: MemoryManagerFreeFn,
    /// Shared list head destroy entry.
    pub list_head_destroy: MemberHookFn,
    /// Member entry run on the member at original offset
    /// 0x198.
    pub member_0x198: MemberHookFn,
    /// Table entry run on the embedded sub-object with its
    /// first pointer field.
    pub sub_object_call: SubObjectCallFn,
}

/// Teardown for a heads-up-display main menu:
///
/// 1. The own table word is stored at offset 0.
/// 2. When the pointer at offset 4 of the global target
///    object is non-null, its deleting entry runs with
///    flag one.
/// 3. The menu manager entry runs on the manager singleton
///    with the first global reference as its argument.
/// 4. The first global reference runs through the checked
///    reference release and its slot is cleared (the store
///    is inside the non-null branch); the second global
///    reference follows in the same shape.
/// 5. The embedded list is drained: while the head value
///    is non-null it is freed, the next node is unlinked
///    into the head (its value and next are moved up, its
///    own next is cleared, the list head destroy entry
///    runs on it and it is freed); when there is no next
///    node the head value is cleared, ending the drain.
/// 6. The global target slot is cleared.
/// 7. The list head destroy entry runs on the members at
///    original offsets 0x238, 0x230, 0x224 and 0x21c, in
///    that order.
/// 8. The member entry runs on the member at original
///    offset 0x198.
/// 9. The embedded sub-object's own table word is stored;
///    when its first pointer field is non-null its entry
///    runs with that field, and its three pointer fields
///    are cleared in the order 4, 12, 8.
/// 10. The list head destroy entry runs on the drained
///     list head member.
/// 11. The menu base body runs on the object as a tail
///     call.
pub fn destroy_hud_main_menu(
    state: &mut HudMainMenuState,
    hooks: &HudMainMenuTeardownHooks,
    globals: &mut ExtraMenuGlobalState,
    context: &mut MenuBaseContext<'_>,
) {
    let owner = state as *mut HudMainMenuState as *mut u8;
    state.menu.vtable = HUD_MAIN_MENU_TABLE_WORD;
    let target = globals.hud_target_object;
    let inner = unsafe { ptr::read_unaligned(target.add(4) as *const *mut u8) };
    if !inner.is_null() {
        (hooks.target_delete)(inner, 1);
    }
    (hooks.manager_call)(globals.menu_manager, globals.hud_first_ref);
    let first = globals.hud_first_ref;
    if !first.is_null() {
        checked_ref_release(first, hooks.decrement, hooks.deleting_call);
        globals.hud_first_ref = ptr::null_mut();
    }
    let second = globals.hud_second_ref;
    if !second.is_null() {
        checked_ref_release(second, hooks.decrement, hooks.deleting_call);
        globals.hud_second_ref = ptr::null_mut();
    }
    let head = &mut state.list_head_0x15c as *mut HudListNode;
    while unsafe { !(*head).value_0x00.is_null() } {
        let value = unsafe { (*head).value_0x00 };
        (hooks.memory_free)(value);
        let node = unsafe { (*head).next_0x04 };
        if node.is_null() {
            unsafe { (*head).value_0x00 = ptr::null_mut() };
        } else {
            unsafe {
                (*head).next_0x04 = (*node).next_0x04;
                (*head).value_0x00 = (*node).value_0x00;
                (*node).next_0x04 = ptr::null_mut();
            }
            (hooks.list_head_destroy)(node as *mut u8);
            (hooks.memory_free)(node as *mut u8);
        }
    }
    globals.hud_target_object = ptr::null_mut();
    for offset in [0x238usize, 0x230, 0x224, 0x21c] {
        let member = unsafe { owner.add(offset) };
        (hooks.list_head_destroy)(member);
    }
    let member = unsafe { owner.add(0x198) };
    (hooks.member_0x198)(member);
    state.sub_object_0x168.vtable = HUD_SUB_OBJECT_TABLE_WORD;
    inline_sub_object_teardown(&mut state.sub_object_0x168, hooks.sub_object_call);
    let head_address = &mut state.list_head_0x15c as *mut HudListNode as *mut u8;
    (hooks.list_head_destroy)(head_address);
    destroy_menu(&mut state.menu, &hooks.base, context);
}

// ----------------------------------------------------------------
// Lock picking menu
// ----------------------------------------------------------------

/// State of a lock picking menu: only the menu base is
/// touched; the rest of the body works on globals.
#[repr(C)]
pub struct LockPickMenuState {
    /// The menu base sub-object (offset 0).
    pub menu: MenuState,
}

impl LockPickMenuState {
    /// An empty lock picking menu.
    pub const fn new() -> Self {
        Self {
            menu: MenuState::new(),
        }
    }
}

/// The teardown entries the lock picking menu body uses.
pub struct LockPickMenuTeardownHooks {
    /// The menu base entries, used for the chained base body.
    pub base: MenuTeardownHooks,
    /// Menu manager entry at table offset 0xe8.
    pub manager_call: ManagerSlotCallFn,
    /// Interlocked decrement used by the checked releases.
    pub decrement: InterlockedDecrementFn,
    /// Deleting entry used by the checked releases.
    pub deleting_call: RefObjectDeletingCallFn,
    /// Singleton hook run on the menu manager after the
    /// unconditional clear.
    pub singleton_hook: MemberHookFn,
}

/// Teardown for a lock picking menu:
///
/// 1. The own table word is stored at offset 0.
/// 2. The menu manager entry runs on the manager singleton
///    with the first global reference as its argument.
/// 3. The first global reference runs through the checked
///    reference release and its slot is cleared (the store
///    is inside the non-null branch); the second global
///    reference follows in the same shape.
/// 4. The third global slot is cleared unconditionally.
/// 5. The singleton hook runs on the menu manager.
/// 6. The menu base body runs on the object as a tail call.
pub fn destroy_lock_pick_menu(
    state: &mut LockPickMenuState,
    hooks: &LockPickMenuTeardownHooks,
    globals: &mut ExtraMenuGlobalState,
    context: &mut MenuBaseContext<'_>,
) {
    state.menu.vtable = LOCK_PICK_MENU_TABLE_WORD;
    (hooks.manager_call)(globals.menu_manager, globals.lock_pick_first_ref);
    let first = globals.lock_pick_first_ref;
    if !first.is_null() {
        checked_ref_release(first, hooks.decrement, hooks.deleting_call);
        globals.lock_pick_first_ref = ptr::null_mut();
    }
    let second = globals.lock_pick_second_ref;
    if !second.is_null() {
        checked_ref_release(second, hooks.decrement, hooks.deleting_call);
        globals.lock_pick_second_ref = ptr::null_mut();
    }
    globals.lock_pick_clear_slot = ptr::null_mut();
    (hooks.singleton_hook)(globals.menu_manager);
    destroy_menu(&mut state.menu, &hooks.base, context);
}

// ----------------------------------------------------------------
// Map menu
// ----------------------------------------------------------------

/// Own class table word of the embedded sub-object at
/// original offset 0x1e0 of the map menu.
pub const MAP_FIRST_SUB_OBJECT_TABLE_WORD: usize = 0xe038ac;

/// Own class table word of the embedded sub-object at
/// original offset 0x98 of the map menu.
pub const MAP_SECOND_SUB_OBJECT_TABLE_WORD: usize = 0xe06ab8;

/// State of a map menu.
#[repr(C)]
pub struct MapMenuState {
    /// The menu base sub-object (offset 0).
    pub menu: MenuState,
    /// Embedded sub-object (original offset 0x98), torn
    /// down inline after the list head members.
    pub sub_object_0x98: InlineSubObject,
    /// Embedded sub-object (original offset 0x1e0), torn
    /// down inline first.
    pub sub_object_0x1e0: InlineSubObject,
}

impl MapMenuState {
    /// An empty map menu.
    pub const fn new() -> Self {
        Self {
            menu: MenuState::new(),
            sub_object_0x98: InlineSubObject::new(),
            sub_object_0x1e0: InlineSubObject::new(),
        }
    }
}

/// The teardown entries the map menu body uses. Each list
/// box field is the teardown entry of one embedded list box
/// member, called with that member's address.
pub struct MapMenuTeardownHooks {
    /// The menu base entries, used for the chained base body.
    pub base: MenuTeardownHooks,
    /// Table entry run on the first embedded sub-object.
    pub first_sub_object_call: SubObjectCallFn,
    /// List box entry for the member at original offset
    /// 0x1b0.
    pub list_box_0x1b0: ListBoxDestroyFn,
    /// List box entry for the member at original offset
    /// 0x180.
    pub list_box_0x180: ListBoxDestroyFn,
    /// List box entry for the member at original offset
    /// 0x150.
    pub list_box_0x150: ListBoxDestroyFn,
    /// List box entry for the member at original offset
    /// 0x120.
    pub list_box_0x120: ListBoxDestroyFn,
    /// Shared list head destroy entry.
    pub list_head_destroy: MemberHookFn,
    /// First entry run on the second embedded sub-object,
    /// with its offset-4 then offset-8 fields.
    pub second_sub_object_first_call: SubObjectCall2Fn,
    /// Second entry run on the second embedded sub-object,
    /// with its offset-4 field.
    pub second_sub_object_second_call: SubObjectCallFn,
    /// List box entry for the member at original offset
    /// 0x88.
    pub list_box_0x88: ListBoxDestroyFn,
}

/// Teardown for a map menu:
///
/// 1. The own table word is stored at offset 0.
/// 2. The global current-menu slot is cleared.
/// 3. The first embedded sub-object's table word is
///    stored; when its first pointer field is non-null its
///    entry runs with that field, and its three pointer
///    fields are cleared in the order 4, 12, 8.
/// 4. The list box entries run on the members at original
///    offsets 0x1b0, 0x180, 0x150 and 0x120, in that order.
/// 5. The list head destroy entry runs on the members at
///    original offsets 0xd0 and 0xc8.
/// 6. The second embedded sub-object's table word is
///    stored; when its first pointer field is non-null,
///    its first entry runs with its offset-8 and offset-4
///    fields, its second entry runs with its offset-4
///    field, and its three pointer fields are cleared in
///    the order 4, 12, 8.
/// 7. The list box entry runs on the member at original
///    offset 0x88.
/// 8. The menu base body runs on the object as a tail call.
pub fn destroy_map_menu(
    state: &mut MapMenuState,
    hooks: &MapMenuTeardownHooks,
    globals: &mut ExtraMenuGlobalState,
    context: &mut MenuBaseContext<'_>,
) {
    let owner = state as *mut MapMenuState as *mut u8;
    state.menu.vtable = MAP_MENU_TABLE_WORD;
    globals.map_current_menu = ptr::null_mut();
    state.sub_object_0x1e0.vtable = MAP_FIRST_SUB_OBJECT_TABLE_WORD;
    inline_sub_object_teardown(
        &mut state.sub_object_0x1e0,
        hooks.first_sub_object_call,
    );
    for (offset, entry) in [
        (0x1b0usize, hooks.list_box_0x1b0),
        (0x180, hooks.list_box_0x180),
        (0x150, hooks.list_box_0x150),
        (0x120, hooks.list_box_0x120),
    ] {
        let member = unsafe { owner.add(offset) };
        entry(member);
    }
    for offset in [0xd0usize, 0xc8] {
        let member = unsafe { owner.add(offset) };
        (hooks.list_head_destroy)(member);
    }
    state.sub_object_0x98.vtable = MAP_SECOND_SUB_OBJECT_TABLE_WORD;
    let sub_object = &mut state.sub_object_0x98;
    let first_field = sub_object.field_0x04;
    if !first_field.is_null() {
        let address = sub_object as *mut InlineSubObject as *mut u8;
        let second_field = sub_object.field_0x08;
        (hooks.second_sub_object_first_call)(address, first_field, second_field);
        (hooks.second_sub_object_second_call)(address, first_field);
        sub_object.field_0x04 = ptr::null_mut();
        sub_object.field_0x0c = ptr::null_mut();
        sub_object.field_0x08 = ptr::null_mut();
    }
    let member = unsafe { owner.add(0x88) };
    (hooks.list_box_0x88)(member);
    destroy_menu(&mut state.menu, &hooks.base, context);
}

// ----------------------------------------------------------------
// Stats menu
// ----------------------------------------------------------------

/// State of a stats menu.
#[repr(C)]
pub struct StatsMenuState {
    /// The menu base sub-object (offset 0).
    pub menu: MenuState,
    /// Member pointer (original offset 0x64); destroyed
    /// through its entry and freed when non-null. The slot
    /// is never written.
    pub member_0x64: *mut u8,
}

impl StatsMenuState {
    /// An empty stats menu.
    pub const fn new() -> Self {
        Self {
            menu: MenuState::new(),
            member_0x64: ptr::null_mut(),
        }
    }
}

/// The teardown entries the stats menu body uses.
pub struct StatsMenuTeardownHooks {
    /// The menu base entries, used for the chained base body.
    pub base: MenuTeardownHooks,
    /// Entry run on the member pointer at original offset
    /// 0x64.
    pub member_pointer_teardown: MemberHookFn,
    /// Entry run on the second global slot's value.
    pub global_value_teardown: MemberHookFn,
    /// Memory manager block release.
    pub memory_free: MemoryManagerFreeFn,
    /// List box entry for the member at original offset
    /// 0x1ec.
    pub list_box_0x1ec: ListBoxDestroyFn,
    /// List box entry for the member at original offset
    /// 0x1bc.
    pub list_box_0x1bc: ListBoxDestroyFn,
    /// List box entry for the member at original offset
    /// 0x18c.
    pub list_box_0x18c: ListBoxDestroyFn,
    /// List box entry for the members at original offsets
    /// 0x15c and 0x12c (the same entry serves both).
    pub list_box_shared: ListBoxDestroyFn,
    /// Member entry run on the member at original offset
    /// 0x68.
    pub member_0x68: MemberHookFn,
    /// Member entry run on the member at original offset
    /// 0x58.
    pub member_0x58: MemberHookFn,
    /// Vector deleting iterator entry, run on the array at
    /// original offset 0x28.
    pub vector_iterator: VectorIteratorFn,
}

/// Teardown for a stats menu:
///
/// 1. The own table word is stored at offset 0.
/// 2. The first global slot is cleared unconditionally.
/// 3. When the member pointer at original offset 0x64 is
///    non-null, its entry runs on it and it is freed.
/// 4. When the second global slot's value is non-null, its
///    entry runs on it and it is freed; the slot is then
///    cleared unconditionally.
/// 5. The list box entries run on the members at original
///    offsets 0x1ec, 0x1bc, 0x18c, 0x15c and 0x12c, in that
///    order.
/// 6. The member entries run on the members at original
///    offsets 0x68 and 0x58.
/// 7. The vector deleting iterator runs on the array at
///    original offset 0x28 (element size sixteen, count
///    three).
/// 8. The menu base body runs on the object as a tail call.
pub fn destroy_stats_menu(
    state: &mut StatsMenuState,
    hooks: &StatsMenuTeardownHooks,
    globals: &mut ExtraMenuGlobalState,
    context: &mut MenuBaseContext<'_>,
) {
    let owner = state as *mut StatsMenuState as *mut u8;
    state.menu.vtable = STATS_MENU_TABLE_WORD;
    globals.stats_first_slot = ptr::null_mut();
    let member = state.member_0x64;
    if !member.is_null() {
        (hooks.member_pointer_teardown)(member);
        (hooks.memory_free)(member);
    }
    let global_value = globals.stats_second_ref;
    if !global_value.is_null() {
        (hooks.global_value_teardown)(global_value);
        (hooks.memory_free)(global_value);
    }
    globals.stats_second_ref = ptr::null_mut();
    for (offset, entry) in [
        (0x1ecusize, hooks.list_box_0x1ec),
        (0x1bc, hooks.list_box_0x1bc),
        (0x18c, hooks.list_box_0x18c),
        (0x15c, hooks.list_box_shared),
        (0x12c, hooks.list_box_shared),
    ] {
        let member = unsafe { owner.add(offset) };
        entry(member);
    }
    let member = unsafe { owner.add(0x68) };
    (hooks.member_0x68)(member);
    let member = unsafe { owner.add(0x58) };
    (hooks.member_0x58)(member);
    let array = unsafe { owner.add(0x28) };
    (hooks.vector_iterator)(array, 0x10, 3, 0x62d6a0);
    destroy_menu(&mut state.menu, &hooks.base, context);
}

// ----------------------------------------------------------------
// Surgery menu
// ----------------------------------------------------------------

/// State of a surgery menu.
#[repr(C)]
pub struct SurgeryMenuState {
    /// The menu base sub-object (offset 0).
    pub menu: MenuState,
    /// First reference-counted member pointer (original
    /// offset 0xf0); released through the checked reference
    /// release twice: the first release clears the slot,
    /// the second re-reads it.
    pub member_0xf0: *mut u8,
    /// Second reference-counted member pointer (original
    /// offset 0xf4); released through the checked reference
    /// release, with no slot store.
    pub member_0xf4: *mut u8,
}

impl SurgeryMenuState {
    /// An empty surgery menu.
    pub const fn new() -> Self {
        Self {
            menu: MenuState::new(),
            member_0xf0: ptr::null_mut(),
            member_0xf4: ptr::null_mut(),
        }
    }
}

/// The teardown entries the surgery menu body uses.
pub struct SurgeryMenuTeardownHooks {
    /// The menu base entries, used for the chained base body.
    pub base: MenuTeardownHooks,
    /// Interlocked decrement used by the checked releases.
    pub decrement: InterlockedDecrementFn,
    /// Deleting entry used by the checked releases.
    pub deleting_call: RefObjectDeletingCallFn,
    /// Vector deleting iterator entry, run on the array at
    /// original offset 0xc8.
    pub vector_iterator: VectorIteratorFn,
}

/// Teardown for a surgery menu:
///
/// 1. The own table word is stored at offset 0.
/// 2. The three global references run through the checked
///    reference release in order, each with its slot
///    cleared inside the non-null branch.
/// 3. The member at original offset 0xf0 runs through the
///    checked reference release and its slot is cleared
///    (the store is inside the non-null branch).
/// 4. The member at original offset 0xf4 runs through the
///    checked reference release, with no slot store.
/// 5. The member at original offset 0xf0 is re-read and
///    runs through the checked reference release again,
///    with no slot store.
/// 6. The vector deleting iterator runs on the array at
///    original offset 0xc8 (element size four, count six).
/// 7. The menu base body runs on the object as a tail call.
pub fn destroy_surgery_menu(
    state: &mut SurgeryMenuState,
    hooks: &SurgeryMenuTeardownHooks,
    globals: &mut ExtraMenuGlobalState,
    context: &mut MenuBaseContext<'_>,
) {
    let owner = state as *mut SurgeryMenuState as *mut u8;
    state.menu.vtable = SURGERY_MENU_TABLE_WORD;
    let first = globals.surgery_first_ref;
    if !first.is_null() {
        checked_ref_release(first, hooks.decrement, hooks.deleting_call);
        globals.surgery_first_ref = ptr::null_mut();
    }
    let second = globals.surgery_second_ref;
    if !second.is_null() {
        checked_ref_release(second, hooks.decrement, hooks.deleting_call);
        globals.surgery_second_ref = ptr::null_mut();
    }
    let third = globals.surgery_third_ref;
    if !third.is_null() {
        checked_ref_release(third, hooks.decrement, hooks.deleting_call);
        globals.surgery_third_ref = ptr::null_mut();
    }
    let member = state.member_0xf0;
    if !member.is_null() {
        checked_ref_release(member, hooks.decrement, hooks.deleting_call);
        state.member_0xf0 = ptr::null_mut();
    }
    let member = state.member_0xf4;
    checked_ref_release(member, hooks.decrement, hooks.deleting_call);
    let member = state.member_0xf0;
    checked_ref_release(member, hooks.decrement, hooks.deleting_call);
    let array = unsafe { owner.add(0xc8) };
    (hooks.vector_iterator)(array, 4, 6, 0x424aa0);
    destroy_menu(&mut state.menu, &hooks.base, context);
}

// ----------------------------------------------------------------
// Barter menu
// ----------------------------------------------------------------

/// The global object the barter body walks: two list
/// heads, at original offsets 0xf8 and 0x100 of the
/// object.
#[repr(C)]
pub struct BarterGlobalObject {
    /// First list head (original offset 0xf8).
    pub first_list_head: HudListNode,
    /// Second list head (original offset 0x100).
    pub second_list_head: HudListNode,
}

impl BarterGlobalObject {
    /// An empty global object: both heads empty.
    pub const fn new() -> Self {
        Self {
            first_list_head: HudListNode::new(),
            second_list_head: HudListNode::new(),
        }
    }
}

/// State of a barter menu.
#[repr(C)]
pub struct BarterMenuState {
    /// The menu base sub-object (offset 0).
    pub menu: MenuState,
}

impl BarterMenuState {
    /// An empty barter menu.
    pub const fn new() -> Self {
        Self {
            menu: MenuState::new(),
        }
    }
}

/// The teardown entries the barter menu body uses.
pub struct BarterMenuTeardownHooks {
    /// The menu base entries, used for the chained base body.
    pub base: MenuTeardownHooks,
    /// Entry run on each value of the two global list walks.
    pub walk_value_teardown: MemberHookFn,
    /// Memory manager block release.
    pub memory_free: MemoryManagerFreeFn,
    /// Shared list head destroy entry.
    pub list_head_destroy: MemberHookFn,
    /// Singleton call run on the shared singleton object.
    pub singleton_call: MemberHookFn,
    /// List box entry for the members at original offsets
    /// 0xc4 and 0x94 (the same entry serves both).
    pub list_box_shared: ListBoxDestroyFn,
}

/// Walks one list head inside the barter global object:
/// while the current node is non-null and its value is
/// non-null, the value runs its teardown entry and is
/// freed, and the walk follows the node's next pointer.
fn walk_barter_list(
    head: *mut HudListNode,
    hooks: &BarterMenuTeardownHooks,
) {
    let mut node = head;
    loop {
        let value = unsafe { (*node).value_0x00 };
        if value.is_null() {
            break;
        }
        (hooks.walk_value_teardown)(value);
        (hooks.memory_free)(value);
        node = unsafe { (*node).next_0x04 };
        if node.is_null() {
            break;
        }
    }
}

/// Teardown for a barter menu:
///
/// 1. The own table word is stored at offset 0.
/// 2. When the global object slot is non-null, the list
///    head at its offset 0xf8 is walked, then the list
///    head at its offset 0x100, and the list head destroy
///    entry runs on both heads in the same order.
/// 3. The singleton call runs on the shared singleton
///    object, unconditionally.
/// 4. The global object slot is cleared.
/// 5. The list head destroy entry runs on the menu's own
///    members at original offsets 0x100 and 0xf8.
/// 6. The list box entry runs on the members at original
///    offsets 0xc4 and 0x94.
/// 7. The menu base body runs on the object as a tail call.
pub fn destroy_barter_menu(
    state: &mut BarterMenuState,
    hooks: &BarterMenuTeardownHooks,
    globals: &mut ExtraMenuGlobalState,
    context: &mut MenuBaseContext<'_>,
) {
    let owner = state as *mut BarterMenuState as *mut u8;
    state.menu.vtable = BARTER_MENU_TABLE_WORD;
    let object = globals.barter_object;
    if !object.is_null() {
        let first_head =
            unsafe { &mut (*object).first_list_head } as *mut HudListNode;
        let second_head =
            unsafe { &mut (*object).second_list_head } as *mut HudListNode;
        walk_barter_list(first_head, hooks);
        walk_barter_list(second_head, hooks);
        (hooks.list_head_destroy)(first_head as *mut u8);
        // The body reloads the global slot for the second
        // head; the value is unchanged since the load above.
        let object = globals.barter_object;
        let second_head =
            unsafe { &mut (*object).second_list_head } as *mut HudListNode;
        (hooks.list_head_destroy)(second_head as *mut u8);
    }
    (hooks.singleton_call)(globals.tes_singleton);
    globals.barter_object = ptr::null_mut();
    let member = unsafe { owner.add(0x100) };
    (hooks.list_head_destroy)(member);
    let member = unsafe { owner.add(0xf8) };
    (hooks.list_head_destroy)(member);
    let member = unsafe { owner.add(0xc4) };
    (hooks.list_box_shared)(member);
    let member = unsafe { owner.add(0x94) };
    (hooks.list_box_shared)(member);
    destroy_menu(&mut state.menu, &hooks.base, context);
}

// ----------------------------------------------------------------
// Race/sex menu
// ----------------------------------------------------------------

/// Base class table word stored on the race/sex menu's
/// embedded sub-object during its second teardown phase.
pub const RACE_SEX_SUB_OBJECT_BASE_TABLE_WORD: usize = 0xdd900c;

/// A string-shaped member: a data pointer and two size
/// words, freed and reset by the race/sex body in two
/// instances.
#[repr(C)]
pub struct SizedBufferMember {
    /// Data pointer; freed when non-null, then cleared.
    pub data: *mut u8,
    /// First size word; cleared after the second.
    pub word_0x04: u16,
    /// Second size word; cleared before the first.
    pub word_0x06: u16,
}

impl SizedBufferMember {
    /// An empty member.
    pub const fn new() -> Self {
        Self {
            data: ptr::null_mut(),
            word_0x04: 0,
            word_0x06: 0,
        }
    }
}

/// Frees and resets one sized buffer member in the race/sex
/// body's shape: the data pointer is freed when non-null,
/// the pointer is cleared, and the two size words are
/// cleared in the order second, first. The caller supplies
/// the two words in storage order; the reset order is
/// stated per body site.
fn reset_sized_buffer(
    data: &mut *mut u8,
    later_word: &mut u16,
    earlier_word: &mut u16,
    memory_free: MemoryManagerFreeFn,
) {
    let pointer = *data;
    if !pointer.is_null() {
        memory_free(pointer);
    }
    *data = ptr::null_mut();
    *later_word = 0;
    *earlier_word = 0;
}

/// State of a race/sex menu.
#[repr(C)]
pub struct RaceSexMenuState {
    /// The menu base sub-object (offset 0).
    pub menu: MenuState,
    /// Pointer array member (original offset 0x28): twenty
    /// pointers, each torn down through its hook and freed
    /// when non-null.
    pub pointer_array_0x28: [*mut u8; 20],
    /// First sized buffer member (original offset 0x90,
    /// data pointer), reset late in the body.
    pub first_buffer: SizedBufferMember,
    /// Second sized buffer member (original offset 0x98,
    /// data pointer), reset before the first.
    pub second_buffer: SizedBufferMember,
    /// Reference-counted member pointer (original offset
    /// 0xd4); released through the checked reference
    /// release, with no slot store.
    pub member_0xd4: *mut u8,
    /// Embedded sub-object (original offset 0xdc), torn
    /// down inline in two phases.
    pub sub_object_0xdc: InlineSubObject,
}

impl RaceSexMenuState {
    /// An empty race/sex menu.
    pub const fn new() -> Self {
        Self {
            menu: MenuState::new(),
            pointer_array_0x28: [ptr::null_mut(); 20],
            first_buffer: SizedBufferMember::new(),
            second_buffer: SizedBufferMember::new(),
            member_0xd4: ptr::null_mut(),
            sub_object_0xdc: InlineSubObject::new(),
        }
    }
}

/// The teardown entries the race/sex menu body uses.
pub struct RaceSexMenuTeardownHooks {
    /// The menu base entries, used for the chained base body.
    pub base: MenuTeardownHooks,
    /// First call of the body: receives the registry object
    /// and a zero word.
    pub registry_call: fn(*mut u8, u32),
    /// Table entry at offset 0x378 of the global object;
    /// returns the object the next call runs on.
    pub global_table_call: fn(*mut u8) -> *mut u8,
    /// Call run on the result of the global table call.
    pub result_call: MemberHookFn,
    /// Teardown entry run on each non-null pointer array
    /// element before it is freed.
    pub pointer_teardown: MemberHookFn,
    /// Memory manager block release.
    pub memory_free: MemoryManagerFreeFn,
    /// Table entry run on the embedded sub-object in its
    /// first phase, with its first pointer field.
    pub sub_object_first_call: SubObjectCallFn,
    /// First tile entry run on each of the four tile array
    /// elements at original offset 0xf0.
    pub tile_first: TileHookFn,
    /// Second tile entry run on each tile array element.
    pub tile_second: TileHookFn,
    /// Vector deleting iterator entry.
    pub vector_iterator: VectorIteratorFn,
    /// Base table entry run on the embedded sub-object in
    /// its second phase, with its first pointer field.
    pub sub_object_second_call: SubObjectCallFn,
    /// Interlocked decrement used by the checked release.
    pub decrement: InterlockedDecrementFn,
    /// Deleting entry used by the checked release.
    pub deleting_call: RefObjectDeletingCallFn,
}

/// Teardown for a race/sex menu:
///
/// 1. The own table word is stored at offset 0.
/// 2. The registry call runs on the global registry object
///    with a zero argument.
/// 3. The global object's table entry at offset 0x378 runs
///    on it, and the following call runs on its result.
/// 4. Each of the twenty pointer array elements, when
///    non-null, runs its teardown entry and is freed.
/// 5. First sub-object phase: when the embedded
///    sub-object's first pointer field is non-null, its
///    entry runs with that field, and its three pointer
///    fields are cleared in the order 4, 12, 8.
/// 6. Each of the four tile array elements runs the two
///    tile entries in order.
/// 7. The vector deleting iterator runs on the array at
///    original offset 0x124 (element size twenty-four,
///    count four), then on the tile array (element size
///    twelve, count four).
/// 8. Second sub-object phase: the base class table word
///    is stored on the sub-object; when its first pointer
///    field (re-read) is non-null, the base table entry
///    runs with it, and its three pointer fields are
///    cleared in the order 4, 12, 8.
/// 9. The member at original offset 0xd4 runs through the
///    checked reference release, with no slot store.
/// 10. The second sized buffer member is reset, then the
///     first: data freed when non-null, pointer cleared,
///     size words cleared in the order second, first.
/// 11. The menu base body runs on the object as a tail
///     call.
pub fn destroy_race_sex_menu(
    state: &mut RaceSexMenuState,
    hooks: &RaceSexMenuTeardownHooks,
    globals: &mut ExtraMenuGlobalState,
    context: &mut MenuBaseContext<'_>,
) {
    let owner = state as *mut RaceSexMenuState as *mut u8;
    state.menu.vtable = RACE_SEX_MENU_TABLE_WORD;
    (hooks.registry_call)(globals.race_registry_object, 0);
    let result = (hooks.global_table_call)(globals.race_global_object);
    (hooks.result_call)(result);
    for index in 0..20 {
        let pointer = state.pointer_array_0x28[index];
        if !pointer.is_null() {
            (hooks.pointer_teardown)(pointer);
            (hooks.memory_free)(pointer);
        }
    }
    inline_sub_object_teardown(
        &mut state.sub_object_0xdc,
        hooks.sub_object_first_call,
    );
    // The tile array sits at original offset 0xf0: four
    // elements of twelve bytes.
    let tile_array = unsafe { owner.add(0xf0) };
    for index in 0..4 {
        let element = unsafe { tile_array.add(index * 0xc) };
        (hooks.tile_first)(element);
        (hooks.tile_second)(element);
    }
    let array = unsafe { owner.add(0x124) };
    (hooks.vector_iterator)(array, 0x18, 4, 0x42f0d0);
    (hooks.vector_iterator)(tile_array, 0xc, 4, 0xc24b70);
    state.sub_object_0xdc.vtable = RACE_SEX_SUB_OBJECT_BASE_TABLE_WORD;
    inline_sub_object_teardown(
        &mut state.sub_object_0xdc,
        hooks.sub_object_second_call,
    );
    let member = state.member_0xd4;
    checked_ref_release(member, hooks.decrement, hooks.deleting_call);
    // The second buffer's words sit at original offsets
    // 0x9e and 0x9c; the first buffer's at 0x96 and 0x94.
    // Each pair is cleared in the order second, first.
    let second = &mut state.second_buffer;
    reset_sized_buffer(
        &mut second.data,
        &mut second.word_0x06,
        &mut second.word_0x04,
        hooks.memory_free,
    );
    let first = &mut state.first_buffer;
    reset_sized_buffer(
        &mut first.data,
        &mut first.word_0x06,
        &mut first.word_0x04,
        hooks.memory_free,
    );
    destroy_menu(&mut state.menu, &hooks.base, context);
}

// ----------------------------------------------------------------
// Start menu
// ----------------------------------------------------------------

/// Signature of the start menu body's float argument call.
/// It receives the global floating point value.
pub type FloatArgCallFn = fn(f32);

/// Signature of the start menu body's object call with two
/// fixed words (6 and 1).
pub type ObjectFixedCallFn = fn(*mut u8, u32, u32);

/// Signature of the start menu body's fade query call. It
/// receives three fixed words and returns a byte-sized
/// result, modelled as a word.
pub type FadeQueryFn = fn(u32, u32, u32) -> u32;

/// Signature of the memory manager's block allocation entry.
/// It receives the block size and returns the block.
pub type MemoryAllocFn = fn(u32) -> *mut u8;

/// State of a start menu.
#[repr(C)]
pub struct StartMenuState {
    /// The menu base sub-object (offset 0).
    pub menu: MenuState,
    /// Flags word (original offset 0x1a0); bit six gates the
    /// float argument call.
    pub flags_0x1a0: u32,
    /// Reference-counted member pointer (original offset
    /// 0x1b4); released through the checked reference
    /// release, with no slot store.
    pub member_0x1b4: *mut u8,
}

impl StartMenuState {
    /// An empty start menu.
    pub const fn new() -> Self {
        Self {
            menu: MenuState::new(),
            flags_0x1a0: 0,
            member_0x1b4: ptr::null_mut(),
        }
    }
}

/// The teardown entries the start menu body uses.
pub struct StartMenuTeardownHooks {
    /// The menu base entries, used for the chained base body.
    pub base: MenuTeardownHooks,
    /// Float argument call, gated on bit six of the flags
    /// word.
    pub float_call: FloatArgCallFn,
    /// Object call run on the global start object with the
    /// fixed words 6 and 1.
    pub object_call: ObjectFixedCallFn,
    /// Fade query call, run inside the tile gate with the
    /// fixed words 0xffff, 0 and 0.
    pub fade_query: FadeQueryFn,
    /// No-argument call run when the fade query returns
    /// non-zero.
    pub fade_apply: fn(),
    /// Controller call run on the global controller object.
    pub controller_call: MemberHookFn,
    /// Tile entry run on the global tile object address
    /// after the shared tile slot is cleared.
    pub tile_member: MemberHookFn,
    /// Memory manager block allocation entry.
    pub memory_alloc: MemoryAllocFn,
    /// Memory manager block release.
    pub memory_free: MemoryManagerFreeFn,
    /// Interlocked decrement used by the checked release.
    pub decrement: InterlockedDecrementFn,
    /// Deleting entry used by the checked release.
    pub deleting_call: RefObjectDeletingCallFn,
    /// List box entry for the member at original offset
    /// 0x16c.
    pub list_box_0x16c: ListBoxDestroyFn,
    /// List box entry for the member at original offset
    /// 0x13c.
    pub list_box_0x13c: ListBoxDestroyFn,
    /// List box entry for the members at original offsets
    /// 0x10c, 0xdc, 0xac and 0x7c (the same entry serves
    /// all four).
    pub list_box_shared: ListBoxDestroyFn,
}

/// Teardown for a start menu:
///
/// 1. The own table word is stored at offset 0.
/// 2. When bit six of the flags word at original offset
///    0x1a0 is set, the float call runs on the global
///    floating point value.
/// 3. The object call runs on the global start object with
///    the fixed words 6 and 1.
/// 4. When the shared tile object is non-null and the byte
///    at its offset 0x1a0 has bit zero clear: the global
///    flag byte is cleared, the fade query runs with the
///    fixed words 0xffff, 0 and 0, and when it returns
///    non-zero the fade apply call runs.
/// 5. The controller call runs on the global controller
///    object.
/// 6. The shared tile slot is cleared, and the tile entry
///    runs on the global tile object address.
/// 7. The global list slot: when its value is non-null it
///    is freed; when null, a block of eight bytes is
///    allocated, zeroed (both words) and stored when the
///    allocation succeeds, and then freed when non-null.
///    The slot is cleared at the end in both shapes.
/// 8. The member at original offset 0x1b4 runs through the
///    checked reference release, with no slot store.
/// 9. The list box entries run on the members at original
///    offsets 0x16c, 0x13c, 0x10c, 0xdc, 0xac and 0x7c, in
///    that order.
/// 10. The menu base body runs on the object as a tail
///     call.
pub fn destroy_start_menu(
    state: &mut StartMenuState,
    hooks: &StartMenuTeardownHooks,
    globals: &mut ExtraMenuGlobalState,
    context: &mut MenuBaseContext<'_>,
) {
    let owner = state as *mut StartMenuState as *mut u8;
    state.menu.vtable = START_MENU_TABLE_WORD;
    if (state.flags_0x1a0 >> 6) & 1 != 0 {
        (hooks.float_call)(globals.start_float_value);
    }
    (hooks.object_call)(globals.start_object, 6, 1);
    let tile = globals.shared_tile_object;
    if !tile.is_null() {
        let flag_byte = unsafe { ptr::read_unaligned(tile.add(0x1a0)) };
        if flag_byte & 1 == 0 {
            globals.start_flag_byte = 0;
            if (hooks.fade_query)(0xffff, 0, 0) != 0 {
                (hooks.fade_apply)();
            }
        }
    }
    (hooks.controller_call)(globals.start_controller);
    globals.shared_tile_object = ptr::null_mut();
    (hooks.tile_member)(START_MENU_TILE_OBJECT_ADDRESS as *mut u8);
    let mut slot = globals.start_list_slot;
    if slot.is_null() {
        slot = (hooks.memory_alloc)(8);
        if !slot.is_null() {
            unsafe {
                ptr::write_unaligned(slot.add(4) as *mut u32, 0);
                ptr::write_unaligned(slot as *mut u32, 0);
            }
        }
        globals.start_list_slot = slot;
    }
    if !slot.is_null() {
        (hooks.memory_free)(slot);
    }
    globals.start_list_slot = ptr::null_mut();
    let member = state.member_0x1b4;
    checked_ref_release(member, hooks.decrement, hooks.deleting_call);
    for (offset, entry) in [
        (0x16cusize, hooks.list_box_0x16c),
        (0x13c, hooks.list_box_0x13c),
        (0x10c, hooks.list_box_shared),
        (0xdc, hooks.list_box_shared),
        (0xac, hooks.list_box_shared),
        (0x7c, hooks.list_box_shared),
    ] {
        let member = unsafe { owner.add(offset) };
        entry(member);
    }
    destroy_menu(&mut state.menu, &hooks.base, context);
}

// ----------------------------------------------------------------
// Computers menu
// ----------------------------------------------------------------

/// State of a computers menu.
#[repr(C)]
pub struct ComputersMenuState {
    /// The menu base sub-object (offset 0).
    pub menu: MenuState,
    /// Sized buffer member (original offset 0xb4, data
    /// pointer; size words at 0xb8 and 0xba), reset after
    /// the tile array's vector iterator.
    pub buffer: SizedBufferMember,
}

impl ComputersMenuState {
    /// An empty computers menu.
    pub const fn new() -> Self {
        Self {
            menu: MenuState::new(),
            buffer: SizedBufferMember::new(),
        }
    }
}

/// The teardown entries the computers menu body uses.
pub struct ComputersMenuTeardownHooks {
    /// The menu base entries, used for the chained base body.
    pub base: MenuTeardownHooks,
    /// Entry run on the second global slot's object before
    /// it is freed.
    pub global_object_teardown: MemberHookFn,
    /// Memory manager block release.
    pub memory_free: MemoryManagerFreeFn,
    /// Shared list head destroy entry, run on the member at
    /// original offset 0x98 twice.
    pub list_head_destroy: MemberHookFn,
    /// First tile entry run on each of the three tile array
    /// elements at original offset 0xc4.
    pub tile_first: TileHookFn,
    /// Second tile entry run on each tile array element.
    pub tile_second: TileHookFn,
    /// Terminal list lookup entry.
    pub terminal_lookup: TerminalLookupFn,
    /// Terminal list destroy entry.
    pub terminal_destroy: TerminalDestroyFn,
    /// Vector deleting iterator entry, run on the tile
    /// array.
    pub vector_iterator: VectorIteratorFn,
    /// List box entry for the member at original offset
    /// 0x68.
    pub list_box_0x68: ListBoxDestroyFn,
}

/// Teardown for a computers menu:
///
/// 1. The own table word is stored at offset 0.
/// 2. The first global slot is cleared unconditionally.
/// 3. When the second global slot's object is non-null,
///    its teardown entry runs on it and it is freed; the
///    second slot is then cleared and the list head destroy
///    entry runs on the member at original offset 0x98.
/// 4. Each of the three tile array elements runs the two
///    tile entries in order.
/// 5. The terminal list lookup runs with count three and
///    the computers string address; its result runs the
///    terminal destroy entry.
/// 6. The vector deleting iterator runs on the tile array
///    (element size twelve, count three).
/// 7. The sized buffer member's data is freed when
///    non-null, its pointer is cleared, its size words are
///    cleared in the order second, first, and the list
///    head destroy entry runs on the 0x98 member again.
/// 8. The list box entry runs on the member at original
///    offset 0x68.
/// 9. The menu base body runs on the object as a tail call.
pub fn destroy_computers_menu(
    state: &mut ComputersMenuState,
    hooks: &ComputersMenuTeardownHooks,
    globals: &mut ExtraMenuGlobalState,
    context: &mut MenuBaseContext<'_>,
) {
    let owner = state as *mut ComputersMenuState as *mut u8;
    state.menu.vtable = COMPUTERS_MENU_TABLE_WORD;
    globals.computers_first_slot = ptr::null_mut();
    let object = globals.computers_second_ref;
    if !object.is_null() {
        (hooks.global_object_teardown)(object);
        (hooks.memory_free)(object);
    }
    globals.computers_second_ref = ptr::null_mut();
    let list_member = unsafe { owner.add(0x98) };
    (hooks.list_head_destroy)(list_member);
    // The tile array sits at original offset 0xc4: three
    // elements of twelve bytes.
    let tile_array = unsafe { owner.add(0xc4) };
    for index in 0..3 {
        let element = unsafe { tile_array.add(index * 0xc) };
        (hooks.tile_first)(element);
        (hooks.tile_second)(element);
    }
    let terminal =
        (hooks.terminal_lookup)(3, COMPUTERS_TERMINAL_STRING_ADDRESS);
    (hooks.terminal_destroy)(terminal);
    (hooks.vector_iterator)(tile_array, 0xc, 3, 0xc24b70);
    let buffer = &mut state.buffer;
    reset_sized_buffer(
        &mut buffer.data,
        &mut buffer.word_0x06,
        &mut buffer.word_0x04,
        hooks.memory_free,
    );
    (hooks.list_head_destroy)(list_member);
    let member = unsafe { owner.add(0x68) };
    (hooks.list_box_0x68)(member);
    destroy_menu(&mut state.menu, &hooks.base, context);
}

#[cfg(test)]
mod extra_menu_dtor_tests {
    use super::*;
    use std::sync::Mutex;

    /// Ordered event log shared by the recording entries
    /// below.
    static EVENTS: Mutex<Vec<String>> = Mutex::new(Vec::new());
    /// Serialises these tests, which share the recording
    /// entries.
    static TEST_LOCK: Mutex<()> = Mutex::new(());
    /// Scripted result for the menu manager activity entry.
    static ACTIVE_RESULT: Mutex<u32> = Mutex::new(1);
    /// Scripted result for the terminal lookup entries,
    /// stored as an address.
    static TERMINAL_RESULT: Mutex<usize> = Mutex::new(0);
    /// Scripted result for the race/sex global table call,
    /// stored as an address.
    static TABLE_RESULT: Mutex<usize> = Mutex::new(0);
    /// Scripted result for the start menu fade query.
    static FADE_RESULT: Mutex<u32> = Mutex::new(0);
    /// Scripted result for the start menu allocation entry,
    /// stored as an address.
    static ALLOC_RESULT: Mutex<usize> = Mutex::new(0);

    fn reset_events() {
        EVENTS.lock().unwrap().clear();
        *ACTIVE_RESULT.lock().unwrap() = 1;
        *TERMINAL_RESULT.lock().unwrap() = 0;
        *TABLE_RESULT.lock().unwrap() = 0;
        *FADE_RESULT.lock().unwrap() = 0;
        *ALLOC_RESULT.lock().unwrap() = 0;
        *REPOP_TARGET.lock().unwrap() = 0;
    }

    fn events() -> Vec<String> {
        EVENTS.lock().unwrap().clone()
    }

    fn log(event: String) {
        EVENTS.lock().unwrap().push(event);
    }

    fn fake(address: usize) -> *mut u8 {
        address as *mut u8
    }

    fn base_tile_release(object: *mut u8, flag: u32) {
        log(format!("base_tile:{}:{flag}", object as usize));
    }

    fn base_registry_store(registry: usize, index: u32, local: &mut *mut u8) {
        log(format!("base_registry:{registry:x}:{index}:{}", *local as usize));
    }

    fn base_ref_delete(object: *mut u8, flag: u32) {
        log(format!("base_ref_delete:{}:{flag}", object as usize));
    }

    fn base_node_destroy(value: *mut u8) {
        log(format!("base_node_destroy:{}", value as usize));
    }

    fn base_free(block: *mut u8) {
        log(format!("base_free:{}", block as usize));
    }

    fn base_list_teardown(member: *mut u8) {
        log(format!("base_list_teardown:{}", member as usize));
    }

    fn base_active() -> u32 {
        log("base_active".to_string());
        *ACTIVE_RESULT.lock().unwrap()
    }

    fn base_lookup(manager: *mut u8, key: u32, zero: u32) -> *mut u8 {
        log(format!("base_lookup:{}:{key}:{zero}", manager as usize));
        ptr::null_mut()
    }

    fn base_query(object: *mut u8) -> u32 {
        log(format!("base_query:{}", object as usize));
        0
    }

    fn base_hooks() -> MenuTeardownHooks {
        MenuTeardownHooks {
            tile_object_release: base_tile_release,
            registry_store: base_registry_store,
            referenced_object_delete: base_ref_delete,
            list_node_destroy: base_node_destroy,
            memory_free: base_free,
            member_list_teardown: base_list_teardown,
            menu_manager_active: base_active,
            manager_object_lookup: base_lookup,
            manager_object_query: base_query,
        }
    }

    macro_rules! member_recorder {
        ($name:ident, $label:literal) => {
            fn $name(object: *mut u8) {
                log(format!("{}:{}", $label, object as usize));
            }
        };
    }

    member_recorder!(rec_free, "free");
    member_recorder!(rec_tile_member, "tile_member");
    member_recorder!(rec_member_180, "member_180");
    member_recorder!(rec_member_e0, "member_e0");
    member_recorder!(rec_tile_first, "tile_first");
    member_recorder!(rec_tile_second, "tile_second");
    member_recorder!(rec_pointer_teardown, "pointer_teardown");
    member_recorder!(rec_list_head_destroy, "list_head_destroy");
    member_recorder!(rec_target_member, "target_member");
    member_recorder!(rec_singleton_hook, "singleton_hook");
    member_recorder!(rec_global_teardown, "global_teardown");
    member_recorder!(rec_walk_value, "walk_value");
    member_recorder!(rec_result_call, "result_call");
    member_recorder!(rec_controller_call, "controller_call");
    member_recorder!(rec_list_box, "list_box");

    fn rec_object_delete(object: *mut u8, flag: u32) {
        log(format!("object_delete:{}:{flag}", object as usize));
    }

    fn rec_value_delete(object: *mut u8, flag: u32) {
        log(format!("value_delete:{}:{flag}", object as usize));
    }

    fn rec_manager_call(manager: *mut u8, argument: *mut u8) {
        log(format!(
            "manager_call:{}:{}",
            manager as usize, argument as usize
        ));
    }

    fn rec_sub_call(address: *mut u8, argument: *mut u8) {
        log(format!(
            "sub_call:{}:{}",
            address as usize, argument as usize
        ));
    }

    fn rec_sub_call2(address: *mut u8, first: *mut u8, second: *mut u8) {
        log(format!(
            "sub_call2:{}:{}:{}",
            address as usize, first as usize, second as usize
        ));
    }

    fn rec_vector(array: *mut u8, size: u32, count: u32, dtor: usize) {
        log(format!(
            "vector:{}:{size}:{count}:{dtor:x}",
            array as usize
        ));
    }

    fn rec_terminal_lookup(count: u32, address: usize) -> *mut u8 {
        log(format!("terminal_lookup:{count}:{address:x}"));
        *TERMINAL_RESULT.lock().unwrap() as *mut u8
    }

    fn rec_terminal_destroy(object: *mut u8) {
        log(format!("terminal_destroy:{}", object as usize));
    }

    fn rec_list_remove(address: usize, zero: u32) {
        log(format!("list_remove:{address:x}:{zero}"));
    }

    fn rec_list_flush(address: usize, zero: u32, first: usize) {
        log(format!("list_flush:{address:x}:{zero}:{first:x}"));
    }

    fn rec_decrement(counter: &mut u32) -> u32 {
        log(format!("dec:{}", counter as *mut u32 as usize));
        *counter = counter.wrapping_sub(1);
        *counter
    }

    fn rec_deleting_call(object: *mut u8) {
        log(format!("deleting:{}", object as usize));
    }

    fn rec_registry_call(object: *mut u8, zero: u32) {
        log(format!("registry_call:{}:{zero}", object as usize));
    }

    fn rec_table_call(object: *mut u8) -> *mut u8 {
        log(format!("table_call:{}", object as usize));
        *TABLE_RESULT.lock().unwrap() as *mut u8
    }

    fn rec_float_call(value: f32) {
        log(format!("float_call:{}", value.to_bits()));
    }

    fn rec_object_call(object: *mut u8, first: u32, second: u32) {
        log(format!(
            "object_call:{}:{first}:{second}",
            object as usize
        ));
    }

    fn rec_fade_query(first: u32, second: u32, third: u32) -> u32 {
        log(format!("fade_query:{first:x}:{second}:{third}"));
        *FADE_RESULT.lock().unwrap()
    }

    fn rec_fade_apply() {
        log("fade_apply".to_string());
    }

    fn rec_alloc(size: u32) -> *mut u8 {
        log(format!("alloc:{size}"));
        *ALLOC_RESULT.lock().unwrap() as *mut u8
    }

    /// A fake reference-counted object: a table word followed
    /// by the count word at byte offset 4.
    #[repr(C)]
    struct FakeCounted {
        table_word: u32,
        ref_count: u32,
    }

    fn counted(count: u32) -> Box<FakeCounted> {
        Box::new(FakeCounted {
            table_word: 0,
            ref_count: count,
        })
    }

    fn counted_ptr(object: &Box<FakeCounted>) -> *mut u8 {
        object.as_ref() as *const FakeCounted as *mut u8
    }

    macro_rules! context {
        ($flags:ident) => {
            MenuBaseContext {
                menu_flag_bytes: &mut $flags,
                registry_size: 0,
                manager_object: fake(0xd000),
            }
        };
    }

    fn hacking_hooks() -> HackingMenuTeardownHooks {
        HackingMenuTeardownHooks {
            base: base_hooks(),
            list_remove: rec_list_remove,
            list_flush: rec_list_flush,
            value_delete: rec_value_delete,
            tile_member: rec_tile_member,
            member_0x180: rec_member_180,
            memory_free: rec_free,
            tile_first: rec_tile_first,
            tile_second: rec_tile_second,
            pointer_teardown: rec_pointer_teardown,
            terminal_lookup: rec_terminal_lookup,
            terminal_destroy: rec_terminal_destroy,
            list_head_destroy: rec_list_head_destroy,
            vector_iterator: rec_vector,
            member_0xe0: rec_member_e0,
        }
    }

    #[test]
    fn hacking_drains_both_lists_onto_the_global_list() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        // Global list object whose first word is observable
        // through the flush entry.
        let mut list_object = vec![0usize; 4];
        list_object[0] = 0x5eed;
        let mut globals = ExtraMenuGlobalState::new();
        globals.hacking_list_object = list_object.as_mut_ptr() as *mut u8;
        globals.hacking_list_head = fake(0x9000);
        globals.hacking_list_count = 3;
        // First list: two nodes; the second node's value is
        // null, pinning the skipped deleting call.
        let mut node2 = Box::new(HackingListNode {
            link_0x00: ptr::null_mut(),
            back_link_0x04: fake(0x1111) as *mut HackingListNode,
            value_0x08: ptr::null_mut(),
        });
        let node2_ptr = &mut *node2 as *mut HackingListNode;
        let mut node1 = Box::new(HackingListNode {
            link_0x00: node2_ptr,
            back_link_0x04: ptr::null_mut(),
            value_0x08: fake(0xa000),
        });
        let node1_ptr = &mut *node1 as *mut HackingListNode;
        // Second list: one node, whose drain brings the
        // global count to zero and flushes.
        let mut node3 = Box::new(HackingListNode {
            link_0x00: ptr::null_mut(),
            back_link_0x04: ptr::null_mut(),
            value_0x08: fake(0xa001),
        });
        let node3_ptr = &mut *node3 as *mut HackingListNode;
        let mut state = HackingMenuState::new();
        state.first_list.head = node1_ptr;
        state.first_list.tail = node2_ptr;
        state.first_list.count = 2;
        state.second_list.head = node3_ptr;
        state.second_list.tail = node3_ptr;
        state.second_list.count = 1;
        let mut flags = vec![0xAAu8; 2048];
        let mut context = context!(flags);
        destroy_hacking_menu(
            &mut state,
            &hacking_hooks(),
            &mut globals,
            &mut context,
        );
        assert_eq!(state.first_list.count, 0);
        assert_eq!(state.second_list.count, 0);
        assert!(state.first_list.head.is_null());
        assert!(state.first_list.tail.is_null());
        assert!(state.second_list.tail.is_null());
        // The global list now heads at the last drained node,
        // chained through the earlier nodes to the old head.
        assert_eq!(globals.hacking_list_head, node3_ptr as *mut u8);
        assert_eq!(globals.hacking_list_count, 0);
        assert_eq!(node3.link_0x00, node2_ptr);
        assert_eq!(node2.link_0x00, node1_ptr);
        assert_eq!(node1.link_0x00, fake(0x9000) as *mut HackingListNode);
        // Successor back-links and node values were cleared.
        assert!(node2.back_link_0x04.is_null());
        assert!(node1.value_0x08.is_null());
        let ev = events();
        assert_eq!(
            ev.iter().filter(|e| e.starts_with("list_remove")).count(),
            3
        );
        assert_eq!(
            ev.iter().filter(|e| e.starts_with("list_flush")).count(),
            1
        );
        assert!(ev.contains(&format!(
            "list_flush:{:x}:0:5eed",
            HACKING_LIST_OBJECT_ADDRESS
        )));
        // Only the two non-null values received deleting
        // calls, each after its node's remove.
        let deletes: Vec<&String> = ev
            .iter()
            .filter(|e| e.starts_with("value_delete"))
            .collect();
        assert_eq!(deletes.len(), 2);
        assert_eq!(deletes[0], "value_delete:40960:1");
        assert_eq!(deletes[1], "value_delete:40961:1");
    }

    #[test]
    fn hacking_empty_lists_and_unconditional_block_free() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut globals = ExtraMenuGlobalState::new();
        globals.hacking_current_menu = fake(0x2222);
        let mut state = HackingMenuState::new();
        let mut flags = vec![0xAAu8; 2048];
        let mut context = context!(flags);
        destroy_hacking_menu(
            &mut state,
            &hacking_hooks(),
            &mut globals,
            &mut context,
        );
        assert!(globals.hacking_current_menu.is_null());
        let ev = events();
        assert!(!ev.iter().any(|e| e.starts_with("list_remove")));
        assert!(!ev.iter().any(|e| e.starts_with("list_flush")));
        // The block free runs even with a null block.
        assert!(ev.contains(&"free:0".to_string()));
        // The base body still runs last.
        assert!(ev.last().unwrap().starts_with("base_list_teardown"));
    }

    #[test]
    fn hacking_tail_sequence_order() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        *TERMINAL_RESULT.lock().unwrap() = 0x7777;
        let mut globals = ExtraMenuGlobalState::new();
        let mut state = HackingMenuState::new();
        state.block_0x1b0 = fake(0xb000);
        state.pointer_array_0x28[0] = fake(0xc000);
        state.pointer_array_0x28[45] = fake(0xc001);
        let owner = &state as *const HackingMenuState as usize;
        let mut flags = vec![0xAAu8; 2048];
        let mut context = context!(flags);
        destroy_hacking_menu(
            &mut state,
            &hacking_hooks(),
            &mut globals,
            &mut context,
        );
        let ev = events();
        let pos = |needle: &str| {
            ev.iter().position(|e| e == needle).unwrap()
        };
        let tile_member_188 = format!("tile_member:{}", owner + 0x188);
        let member_180 = format!("member_180:{}", owner + 0x180);
        assert!(pos(&tile_member_188) < pos(&member_180));
        assert!(pos(&member_180) < pos("free:45056"));
        // Five tile pairs follow the block free.
        let first_tile = ev
            .iter()
            .position(|e| e.starts_with("tile_first"))
            .unwrap();
        assert!(pos("free:45056") < first_tile);
        assert_eq!(
            ev.iter().filter(|e| e.starts_with("tile_first")).count(),
            5
        );
        assert_eq!(
            ev.iter().filter(|e| e.starts_with("tile_second")).count(),
            5
        );
        // Only the two non-null array pointers are torn down
        // and freed.
        assert_eq!(
            ev.iter()
                .filter(|e| e.starts_with("pointer_teardown"))
                .count(),
            2
        );
        assert!(pos("pointer_teardown:49152") < pos("free:49152"));
        // Terminal lookup and destroy follow the array.
        let lookup = format!(
            "terminal_lookup:3:{:x}",
            HACKING_TERMINAL_STRING_ADDRESS
        );
        assert!(pos("free:49153") < pos(&lookup));
        assert!(pos(&lookup) < pos("terminal_destroy:30583"));
        // The 0x188 tile member and the 0x180 member run
        // again, then the list head destroy on 0x180.
        let destroy_at = pos("terminal_destroy:30583");
        let second_tile = ev
            .iter()
            .rposition(|e| e == &tile_member_188)
            .unwrap();
        assert!(destroy_at < second_tile);
        let head_destroy = format!("list_head_destroy:{}", owner + 0x180);
        assert!(second_tile < pos(&head_destroy));
        // Then the two list heads, the vector iterator, the
        // 0xe0 member and the base body.
        let vector = ev
            .iter()
            .position(|e| e.starts_with("vector"))
            .unwrap();
        assert!(pos(&head_destroy) < vector);
        assert_eq!(
            ev[vector],
            format!("vector:{}:12:5:c24b70", owner + 0x12c)
        );
        let member_e0 = format!("member_e0:{}", owner + 0xe0);
        assert!(vector < pos(&member_e0));
        assert!(ev.last().unwrap().starts_with("base_list_teardown"));
        assert_eq!(state.menu.vtable, crate::menu_dtors::MENU_TABLE_WORD);
    }

    #[test]
    fn hacking_flush_only_when_global_count_reaches_zero() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut list_object = vec![0usize; 4];
        list_object[0] = 0x5eed;
        let mut globals = ExtraMenuGlobalState::new();
        globals.hacking_list_object = list_object.as_mut_ptr() as *mut u8;
        globals.hacking_list_count = 1;
        let mut node2 = Box::new(HackingListNode::new());
        let node2_ptr = &mut *node2 as *mut HackingListNode;
        let mut node1 = Box::new(HackingListNode {
            link_0x00: node2_ptr,
            back_link_0x04: ptr::null_mut(),
            value_0x08: ptr::null_mut(),
        });
        let node1_ptr = &mut *node1 as *mut HackingListNode;
        let mut state = HackingMenuState::new();
        state.first_list.head = node1_ptr;
        state.first_list.tail = node2_ptr;
        state.first_list.count = 2;
        let mut flags = vec![0xAAu8; 2048];
        let mut context = context!(flags);
        destroy_hacking_menu(
            &mut state,
            &hacking_hooks(),
            &mut globals,
            &mut context,
        );
        // The first node takes the count to zero (one flush);
        // the second wraps it below zero (no second flush).
        assert_eq!(
            events()
                .iter()
                .filter(|e| e.starts_with("list_flush"))
                .count(),
            1
        );
        assert_eq!(globals.hacking_list_count, u32::MAX);
    }

    #[test]
    fn hacking_value_delete_follows_member_count_decrement() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut globals = ExtraMenuGlobalState::new();
        globals.hacking_list_count = 7;
        let mut node1 = Box::new(HackingListNode {
            link_0x00: ptr::null_mut(),
            back_link_0x04: fake(0x3333) as *mut HackingListNode,
            value_0x08: fake(0xa000),
        });
        let node1_ptr = &mut *node1 as *mut HackingListNode;
        let mut state = HackingMenuState::new();
        state.first_list.head = node1_ptr;
        state.first_list.tail = node1_ptr;
        state.first_list.count = 1;
        let mut flags = vec![0xAAu8; 2048];
        let mut context = context!(flags);
        destroy_hacking_menu(
            &mut state,
            &hacking_hooks(),
            &mut globals,
            &mut context,
        );
        let ev = events();
        let remove_at = ev
            .iter()
            .position(|e| e.starts_with("list_remove"))
            .unwrap();
        let delete_at = ev
            .iter()
            .position(|e| e.starts_with("value_delete"))
            .unwrap();
        assert!(remove_at < delete_at);
        assert_eq!(globals.hacking_list_count, 6);
        assert!(node1.back_link_0x04.is_null());
        assert!(node1.value_0x08.is_null());
        assert_eq!(node1.link_0x00, ptr::null_mut());
    }

    fn hud_hooks() -> HudMainMenuTeardownHooks {
        HudMainMenuTeardownHooks {
            base: base_hooks(),
            target_delete: rec_object_delete,
            manager_call: rec_manager_call,
            decrement: rec_decrement,
            deleting_call: rec_deleting_call,
            memory_free: rec_free,
            list_head_destroy: rec_list_head_destroy,
            member_0x198: rec_target_member,
            sub_object_call: rec_sub_call,
        }
    }

    /// Builds a fake target object whose offset-4 pointer is
    /// the given value; returns its storage and address.
    fn target_object(inner: *mut u8) -> (Vec<usize>, *mut u8) {
        let mut storage = vec![0usize; 4];
        storage[0] = inner as usize;
        let address = storage.as_mut_ptr() as *mut u8;
        // The body reads the pointer at byte offset 4, which
        // on this host is the second half of the first word;
        // store it there directly instead.
        unsafe {
            ptr::write_unaligned(address.add(4) as *mut *mut u8, inner);
        }
        (storage, address)
    }

    #[test]
    fn hud_full_path_order_and_globals() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let (_storage, target) = target_object(fake(0xa000));
        let first = counted(2);
        let second = counted(1);
        let mut globals = ExtraMenuGlobalState::new();
        globals.menu_manager = fake(0xd100);
        globals.hud_target_object = target;
        globals.hud_first_ref = counted_ptr(&first);
        globals.hud_second_ref = counted_ptr(&second);
        // Member list: head value plus one linked node.
        let mut node = Box::new(HudListNode {
            value_0x00: fake(0xb001),
            next_0x04: ptr::null_mut(),
        });
        let node_ptr = &mut *node as *mut HudListNode;
        let mut state = HudMainMenuState::new();
        state.list_head_0x15c.value_0x00 = fake(0xb000);
        state.list_head_0x15c.next_0x04 = node_ptr;
        state.sub_object_0x168.field_0x04 = fake(0xc000);
        state.sub_object_0x168.field_0x08 = fake(0xc001);
        state.sub_object_0x168.field_0x0c = fake(0xc002);
        let owner = &state as *const HudMainMenuState as usize;
        let sub_address =
            &state.sub_object_0x168 as *const InlineSubObject as usize;
        let mut flags = vec![0xAAu8; 2048];
        let mut context = context!(flags);
        destroy_hud_main_menu(
            &mut state,
            &hud_hooks(),
            &mut globals,
            &mut context,
        );
        let ev = events();
        // Target delete, then manager call, then the two
        // checked releases.
        assert_eq!(ev[0], "object_delete:40960:1");
        assert_eq!(
            ev[1],
            format!(
                "manager_call:{}:{}",
                0xd100,
                counted_ptr(&first) as usize
            )
        );
        // First ref: count 2 -> 1, no deleting call, but the
        // slot is cleared. Second ref: count 1 -> 0, deleting
        // call, slot cleared.
        assert_eq!(first.ref_count, 1);
        assert_eq!(second.ref_count, 0);
        assert!(globals.hud_first_ref.is_null());
        assert!(globals.hud_second_ref.is_null());
        assert_eq!(
            ev.iter().filter(|e| e.starts_with("deleting")).count(),
            1
        );
        assert!(ev.contains(&format!(
            "deleting:{}",
            counted_ptr(&second) as usize
        )));
        // The drain freed both values, destroyed and freed
        // the linked node, and cleared the head.
        assert!(state.list_head_0x15c.value_0x00.is_null());
        assert!(ev.contains(&"free:45056".to_string()));
        assert!(ev.contains(&"free:45057".to_string()));
        assert!(ev.contains(&format!(
            "list_head_destroy:{}",
            node_ptr as usize
        )));
        assert!(ev.contains(&format!("free:{}", node_ptr as usize)));
        assert!(globals.hud_target_object.is_null());
        // The four list head members run in order, then the
        // 0x198 member, then the sub-object.
        let destroys: Vec<usize> = [0x238usize, 0x230, 0x224, 0x21c]
            .iter()
            .map(|offset| {
                ev.iter()
                    .position(|e| {
                        e == &format!("list_head_destroy:{}", owner + offset)
                    })
                    .unwrap()
            })
            .collect();
        assert!(destroys.windows(2).all(|w| w[0] < w[1]));
        let member_at = ev
            .iter()
            .position(|e| e == &format!("target_member:{}", owner + 0x198))
            .unwrap();
        assert!(destroys[3] < member_at);
        let sub_at = ev
            .iter()
            .position(|e| e.starts_with("sub_call"))
            .unwrap();
        assert!(member_at < sub_at);
        assert_eq!(
            ev[sub_at],
            format!("sub_call:{}:{}", sub_address, 0xc000)
        );
        assert_eq!(
            state.sub_object_0x168.vtable,
            HUD_SUB_OBJECT_TABLE_WORD
        );
        assert!(state.sub_object_0x168.field_0x04.is_null());
        assert!(state.sub_object_0x168.field_0x08.is_null());
        assert!(state.sub_object_0x168.field_0x0c.is_null());
        // The drained head is destroyed after the sub-object,
        // and the base body runs last.
        let head_destroy = ev
            .iter()
            .rposition(|e| e.starts_with("list_head_destroy"))
            .unwrap();
        assert!(sub_at < head_destroy);
        assert!(ev.last().unwrap().starts_with("base_list_teardown"));
    }

    #[test]
    fn hud_null_refs_and_null_target_inner() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let (_storage, target) = target_object(ptr::null_mut());
        let mut globals = ExtraMenuGlobalState::new();
        globals.menu_manager = fake(0xd100);
        globals.hud_target_object = target;
        let mut state = HudMainMenuState::new();
        let mut flags = vec![0xAAu8; 2048];
        let mut context = context!(flags);
        destroy_hud_main_menu(
            &mut state,
            &hud_hooks(),
            &mut globals,
            &mut context,
        );
        let ev = events();
        assert!(!ev.iter().any(|e| e.starts_with("object_delete")));
        assert!(!ev.iter().any(|e| e.starts_with("dec")));
        assert!(!ev.iter().any(|e| e.starts_with("deleting")));
        // The manager call still runs, with a null argument.
        assert!(ev.contains(&format!("manager_call:{}:0", 0xd100)));
        // The target slot is still cleared after the (empty)
        // drain.
        assert!(globals.hud_target_object.is_null());
    }

    #[test]
    fn hud_both_refs_decrement_without_deleting() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let (_storage, target) = target_object(ptr::null_mut());
        let first = counted(3);
        let second = counted(2);
        let mut globals = ExtraMenuGlobalState::new();
        globals.hud_target_object = target;
        globals.hud_first_ref = counted_ptr(&first);
        globals.hud_second_ref = counted_ptr(&second);
        let mut state = HudMainMenuState::new();
        let mut flags = vec![0xAAu8; 2048];
        let mut context = context!(flags);
        destroy_hud_main_menu(
            &mut state,
            &hud_hooks(),
            &mut globals,
            &mut context,
        );
        assert_eq!(first.ref_count, 2);
        assert_eq!(second.ref_count, 1);
        assert!(globals.hud_first_ref.is_null());
        assert!(globals.hud_second_ref.is_null());
        assert!(!events().iter().any(|e| e.starts_with("deleting")));
    }

    #[test]
    fn hud_drain_single_value_without_next_node() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let (_storage, target) = target_object(ptr::null_mut());
        let mut globals = ExtraMenuGlobalState::new();
        globals.hud_target_object = target;
        let mut state = HudMainMenuState::new();
        state.list_head_0x15c.value_0x00 = fake(0xb000);
        let mut flags = vec![0xAAu8; 2048];
        let mut context = context!(flags);
        destroy_hud_main_menu(
            &mut state,
            &hud_hooks(),
            &mut globals,
            &mut context,
        );
        let ev = events();
        // The head value is freed and cleared; no node is
        // destroyed (the only list head destroy events are
        // the four members and the head itself).
        assert!(ev.contains(&"free:45056".to_string()));
        assert!(state.list_head_0x15c.value_0x00.is_null());
        assert_eq!(
            ev.iter()
                .filter(|e| e.starts_with("list_head_destroy"))
                .count(),
            5
        );
    }

    fn lock_pick_hooks() -> LockPickMenuTeardownHooks {
        LockPickMenuTeardownHooks {
            base: base_hooks(),
            manager_call: rec_manager_call,
            decrement: rec_decrement,
            deleting_call: rec_deleting_call,
            singleton_hook: rec_singleton_hook,
        }
    }

    #[test]
    fn lock_pick_first_null_second_reaches_zero() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let second = counted(1);
        let mut globals = ExtraMenuGlobalState::new();
        globals.menu_manager = fake(0xd100);
        globals.lock_pick_second_ref = counted_ptr(&second);
        globals.lock_pick_clear_slot = fake(0x9999);
        let mut state = LockPickMenuState::new();
        let mut flags = vec![0xAAu8; 2048];
        let mut context = context!(flags);
        destroy_lock_pick_menu(
            &mut state,
            &lock_pick_hooks(),
            &mut globals,
            &mut context,
        );
        let ev = events();
        assert_eq!(ev[0], format!("manager_call:{}:0", 0xd100));
        assert_eq!(
            ev.iter().filter(|e| e.starts_with("dec")).count(),
            1
        );
        assert!(ev.contains(&format!(
            "deleting:{}",
            counted_ptr(&second) as usize
        )));
        assert!(globals.lock_pick_first_ref.is_null());
        assert!(globals.lock_pick_second_ref.is_null());
        assert!(globals.lock_pick_clear_slot.is_null());
        assert!(ev.contains(&format!("singleton_hook:{}", 0xd100)));
    }

    #[test]
    fn lock_pick_first_reaches_zero_second_decrements() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let first = counted(1);
        let second = counted(2);
        let mut globals = ExtraMenuGlobalState::new();
        globals.menu_manager = fake(0xd100);
        globals.lock_pick_first_ref = counted_ptr(&first);
        globals.lock_pick_second_ref = counted_ptr(&second);
        let mut state = LockPickMenuState::new();
        let mut flags = vec![0xAAu8; 2048];
        let mut context = context!(flags);
        destroy_lock_pick_menu(
            &mut state,
            &lock_pick_hooks(),
            &mut globals,
            &mut context,
        );
        assert_eq!(first.ref_count, 0);
        assert_eq!(second.ref_count, 1);
        let ev = events();
        assert_eq!(
            ev.iter().filter(|e| e.starts_with("deleting")).count(),
            1
        );
        assert!(ev.contains(&format!(
            "deleting:{}",
            counted_ptr(&first) as usize
        )));
        assert!(globals.lock_pick_first_ref.is_null());
        assert!(globals.lock_pick_second_ref.is_null());
        // The manager call received the first ref as loaded
        // before the release.
        assert_eq!(
            ev[0],
            format!(
                "manager_call:{}:{}",
                0xd100,
                counted_ptr(&first) as usize
            )
        );
    }

    #[test]
    fn lock_pick_both_null_still_clears_and_calls() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut globals = ExtraMenuGlobalState::new();
        globals.menu_manager = fake(0xd100);
        globals.lock_pick_clear_slot = fake(0x9999);
        let mut state = LockPickMenuState::new();
        let mut flags = vec![0xAAu8; 2048];
        let mut context = context!(flags);
        destroy_lock_pick_menu(
            &mut state,
            &lock_pick_hooks(),
            &mut globals,
            &mut context,
        );
        let ev = events();
        assert!(!ev.iter().any(|e| e.starts_with("dec")));
        assert!(globals.lock_pick_clear_slot.is_null());
        assert!(ev.contains(&format!("manager_call:{}:0", 0xd100)));
        assert!(ev.contains(&format!("singleton_hook:{}", 0xd100)));
        assert_eq!(state.menu.vtable, crate::menu_dtors::MENU_TABLE_WORD);
    }

    #[test]
    fn lock_pick_order_manager_releases_clear_singleton_base() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let first = counted(1);
        let mut globals = ExtraMenuGlobalState::new();
        globals.menu_manager = fake(0xd100);
        globals.lock_pick_first_ref = counted_ptr(&first);
        let mut state = LockPickMenuState::new();
        let mut flags = vec![0xAAu8; 2048];
        let mut context = context!(flags);
        destroy_lock_pick_menu(
            &mut state,
            &lock_pick_hooks(),
            &mut globals,
            &mut context,
        );
        let ev = events();
        let pos = |prefix: &str| {
            ev.iter().position(|e| e.starts_with(prefix)).unwrap()
        };
        assert!(pos("manager_call") < pos("dec"));
        assert!(pos("dec") < pos("deleting"));
        assert!(pos("deleting") < pos("singleton_hook"));
        assert!(pos("singleton_hook") < pos("base_list_teardown"));
    }

    #[test]
    fn lock_pick_slot_cleared_when_count_stays_nonzero() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let first = counted(2);
        let mut globals = ExtraMenuGlobalState::new();
        globals.lock_pick_first_ref = counted_ptr(&first);
        let mut state = LockPickMenuState::new();
        let mut flags = vec![0xAAu8; 2048];
        let mut context = context!(flags);
        destroy_lock_pick_menu(
            &mut state,
            &lock_pick_hooks(),
            &mut globals,
            &mut context,
        );
        assert_eq!(first.ref_count, 1);
        assert!(globals.lock_pick_first_ref.is_null());
        assert!(!events().iter().any(|e| e.starts_with("deleting")));
    }

    fn map_hooks() -> MapMenuTeardownHooks {
        MapMenuTeardownHooks {
            base: base_hooks(),
            first_sub_object_call: rec_sub_call,
            list_box_0x1b0: rec_list_box,
            list_box_0x180: rec_list_box,
            list_box_0x150: rec_list_box,
            list_box_0x120: rec_list_box,
            list_head_destroy: rec_list_head_destroy,
            second_sub_object_first_call: rec_sub_call2,
            second_sub_object_second_call: rec_sub_call,
            list_box_0x88: rec_list_box,
        }
    }

    #[test]
    fn map_full_order_and_sub_objects() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut globals = ExtraMenuGlobalState::new();
        globals.map_current_menu = fake(0x2222);
        let mut state = MapMenuState::new();
        state.sub_object_0x1e0.field_0x04 = fake(0xc000);
        state.sub_object_0x1e0.field_0x08 = fake(0xc001);
        state.sub_object_0x1e0.field_0x0c = fake(0xc002);
        state.sub_object_0x98.field_0x04 = fake(0xc100);
        state.sub_object_0x98.field_0x08 = fake(0xc101);
        state.sub_object_0x98.field_0x0c = fake(0xc102);
        let owner = &state as *const MapMenuState as usize;
        let first_sub =
            &state.sub_object_0x1e0 as *const InlineSubObject as usize;
        let second_sub =
            &state.sub_object_0x98 as *const InlineSubObject as usize;
        let mut flags = vec![0xAAu8; 2048];
        let mut context = context!(flags);
        destroy_map_menu(
            &mut state,
            &map_hooks(),
            &mut globals,
            &mut context,
        );
        assert!(globals.map_current_menu.is_null());
        let ev = events();
        let list_box_positions: Vec<usize> =
            [0x1b0usize, 0x180, 0x150, 0x120, 0x88]
                .iter()
                .map(|offset| {
                    ev.iter()
                        .position(|e| {
                            e == &format!("list_box:{}", owner + offset)
                        })
                        .unwrap()
                })
                .collect();
        // The first sub-object call precedes the first four
        // list boxes; the second sub-object's calls sit
        // between the list head destroys and the last list
        // box.
        let first_sub_at = ev
            .iter()
            .position(|e| {
                e == &format!("sub_call:{}:{}", first_sub, 0xc000)
            })
            .unwrap();
        assert!(first_sub_at < list_box_positions[0]);
        assert!(list_box_positions[0] < list_box_positions[1]);
        assert!(list_box_positions[1] < list_box_positions[2]);
        assert!(list_box_positions[2] < list_box_positions[3]);
        let head_d0 = ev
            .iter()
            .position(|e| {
                e == &format!("list_head_destroy:{}", owner + 0xd0)
            })
            .unwrap();
        let head_c8 = ev
            .iter()
            .position(|e| {
                e == &format!("list_head_destroy:{}", owner + 0xc8)
            })
            .unwrap();
        assert!(list_box_positions[3] < head_d0);
        assert!(head_d0 < head_c8);
        let sub2_first = ev
            .iter()
            .position(|e| e.starts_with("sub_call2"))
            .unwrap();
        assert_eq!(
            ev[sub2_first],
            format!(
                "sub_call2:{}:{}:{}",
                second_sub, 0xc100, 0xc101
            )
        );
        let sub2_second = ev
            .iter()
            .position(|e| {
                e == &format!("sub_call:{}:{}", second_sub, 0xc100)
            })
            .unwrap();
        assert!(head_c8 < sub2_first);
        assert!(sub2_first < sub2_second);
        assert!(sub2_second < list_box_positions[4]);
        // Both sub-objects stored their table words and
        // cleared their fields.
        assert_eq!(
            state.sub_object_0x1e0.vtable,
            MAP_FIRST_SUB_OBJECT_TABLE_WORD
        );
        assert_eq!(
            state.sub_object_0x98.vtable,
            MAP_SECOND_SUB_OBJECT_TABLE_WORD
        );
        assert!(state.sub_object_0x1e0.field_0x04.is_null());
        assert!(state.sub_object_0x98.field_0x08.is_null());
        assert!(ev.last().unwrap().starts_with("base_list_teardown"));
    }

    #[test]
    fn map_empty_sub_objects_store_table_words_only() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut globals = ExtraMenuGlobalState::new();
        let mut state = MapMenuState::new();
        let mut flags = vec![0xAAu8; 2048];
        let mut context = context!(flags);
        destroy_map_menu(
            &mut state,
            &map_hooks(),
            &mut globals,
            &mut context,
        );
        let ev = events();
        assert!(!ev.iter().any(|e| e.starts_with("sub_call")));
        assert_eq!(
            state.sub_object_0x1e0.vtable,
            MAP_FIRST_SUB_OBJECT_TABLE_WORD
        );
        assert_eq!(
            state.sub_object_0x98.vtable,
            MAP_SECOND_SUB_OBJECT_TABLE_WORD
        );
        assert_eq!(
            ev.iter().filter(|e| e.starts_with("list_box")).count(),
            5
        );
    }

    #[test]
    fn map_first_sub_object_only() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut globals = ExtraMenuGlobalState::new();
        let mut state = MapMenuState::new();
        state.sub_object_0x1e0.field_0x04 = fake(0xc000);
        let mut flags = vec![0xAAu8; 2048];
        let mut context = context!(flags);
        destroy_map_menu(
            &mut state,
            &map_hooks(),
            &mut globals,
            &mut context,
        );
        let ev = events();
        assert_eq!(
            ev.iter().filter(|e| e.starts_with("sub_call")).count(),
            1
        );
        assert!(!ev.iter().any(|e| e.starts_with("sub_call2")));
    }

    #[test]
    fn map_second_sub_object_only_arg_order() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut globals = ExtraMenuGlobalState::new();
        let mut state = MapMenuState::new();
        state.sub_object_0x98.field_0x04 = fake(0xc100);
        state.sub_object_0x98.field_0x08 = fake(0xc101);
        let second_sub =
            &state.sub_object_0x98 as *const InlineSubObject as usize;
        let mut flags = vec![0xAAu8; 2048];
        let mut context = context!(flags);
        destroy_map_menu(
            &mut state,
            &map_hooks(),
            &mut globals,
            &mut context,
        );
        let ev = events();
        assert!(ev.contains(&format!(
            "sub_call2:{}:{}:{}",
            second_sub, 0xc100, 0xc101
        )));
        assert!(ev.contains(&format!(
            "sub_call:{}:{}",
            second_sub, 0xc100
        )));
        assert!(state.sub_object_0x98.field_0x04.is_null());
        assert!(state.sub_object_0x98.field_0x0c.is_null());
        assert!(state.sub_object_0x98.field_0x08.is_null());
    }

    /// Address of the sub-object a tile entry repopulates
    /// in the second-phase test, stored as an address.
    static REPOP_TARGET: Mutex<usize> = Mutex::new(0);

    /// A tile entry that repopulates the race/sex
    /// sub-object's first pointer field, as entries running
    /// between the two sub-object phases are free to do, so
    /// the second phase has a field to tear down.
    fn rec_tile_first_repopulating(object: *mut u8) {
        log(format!("tile_first:{}", object as usize));
        let target = *REPOP_TARGET.lock().unwrap();
        if target != 0 {
            // The first pointer field sits right after the
            // table word in the sub-object layout.
            let field =
                unsafe { (target as *mut u8).add(std::mem::size_of::<usize>()) };
            unsafe {
                ptr::write_unaligned(field as *mut *mut u8, fake(0xc900));
            }
            *REPOP_TARGET.lock().unwrap() = 0;
        }
    }

    fn race_hooks() -> RaceSexMenuTeardownHooks {
        RaceSexMenuTeardownHooks {
            base: base_hooks(),
            registry_call: rec_registry_call,
            global_table_call: rec_table_call,
            result_call: rec_result_call,
            pointer_teardown: rec_pointer_teardown,
            memory_free: rec_free,
            sub_object_first_call: rec_sub_call,
            tile_first: rec_tile_first,
            tile_second: rec_tile_second,
            vector_iterator: rec_vector,
            sub_object_second_call: rec_sub_call,
            decrement: rec_decrement,
            deleting_call: rec_deleting_call,
        }
    }

    #[test]
    fn race_sex_full_order() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        *TABLE_RESULT.lock().unwrap() = 0x8888;
        let mut globals = ExtraMenuGlobalState::new();
        globals.race_registry_object = fake(0xd200);
        globals.race_global_object = fake(0xd201);
        let mut state = RaceSexMenuState::new();
        state.pointer_array_0x28[0] = fake(0xc000);
        state.pointer_array_0x28[19] = fake(0xc001);
        state.sub_object_0xdc.field_0x04 = fake(0xc100);
        state.sub_object_0xdc.field_0x08 = fake(0xc101);
        state.sub_object_0xdc.field_0x0c = fake(0xc102);
        let owner = &state as *const RaceSexMenuState as usize;
        let sub_address =
            &state.sub_object_0xdc as *const InlineSubObject as usize;
        let mut flags = vec![0xAAu8; 2048];
        let mut context = context!(flags);
        destroy_race_sex_menu(
            &mut state,
            &race_hooks(),
            &mut globals,
            &mut context,
        );
        let ev = events();
        assert_eq!(ev[0], format!("registry_call:{}:0", 0xd200));
        assert_eq!(ev[1], format!("table_call:{}", 0xd201));
        assert_eq!(ev[2], "result_call:34952");
        // Only the two non-null array pointers are torn down.
        assert_eq!(
            ev.iter()
                .filter(|e| e.starts_with("pointer_teardown"))
                .count(),
            2
        );
        // First sub-object phase ran and cleared the fields,
        // so the second phase stores the base table word but
        // makes no call.
        assert_eq!(
            ev.iter()
                .filter(|e| **e == format!("sub_call:{}:{}", sub_address, 0xc100))
                .count(),
            1
        );
        assert_eq!(
            state.sub_object_0xdc.vtable,
            RACE_SEX_SUB_OBJECT_BASE_TABLE_WORD
        );
        assert!(state.sub_object_0xdc.field_0x04.is_null());
        // Four tile pairs between the phases.
        assert_eq!(
            ev.iter().filter(|e| e.starts_with("tile_first")).count(),
            4
        );
        // The two vector iterators run in order: the 0x124
        // array first, then the tile array.
        let vectors: Vec<&String> =
            ev.iter().filter(|e| e.starts_with("vector")).collect();
        assert_eq!(vectors.len(), 2);
        assert_eq!(
            vectors[0],
            &format!("vector:{}:24:4:42f0d0", owner + 0x124)
        );
        assert_eq!(
            vectors[1],
            &format!("vector:{}:12:4:c24b70", owner + 0xf0)
        );
        assert!(ev.last().unwrap().starts_with("base_list_teardown"));
    }

    #[test]
    fn race_sex_second_phase_runs_when_field_repopulated() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut hooks = race_hooks();
        hooks.tile_first = rec_tile_first_repopulating;
        let mut globals = ExtraMenuGlobalState::new();
        let mut state = RaceSexMenuState::new();
        state.sub_object_0xdc.field_0x04 = fake(0xc100);
        let sub_address =
            &state.sub_object_0xdc as *const InlineSubObject as usize;
        *REPOP_TARGET.lock().unwrap() = sub_address;
        let mut flags = vec![0xAAu8; 2048];
        let mut context = context!(flags);
        destroy_race_sex_menu(
            &mut state,
            &hooks,
            &mut globals,
            &mut context,
        );
        let ev = events();
        // Phase one called with the original field; its
        // repopulated field was then torn down by phase two
        // and cleared again.
        assert!(ev.contains(&format!(
            "sub_call:{}:{}",
            sub_address, 0xc100
        )));
        assert!(ev.contains(&format!(
            "sub_call:{}:{}",
            sub_address, 0xc900
        )));
        assert!(state.sub_object_0xdc.field_0x04.is_null());
        assert_eq!(
            state.sub_object_0xdc.vtable,
            RACE_SEX_SUB_OBJECT_BASE_TABLE_WORD
        );
    }

    #[test]
    fn race_sex_member_release_keeps_slot() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let member = counted(1);
        let mut globals = ExtraMenuGlobalState::new();
        let mut state = RaceSexMenuState::new();
        state.member_0xd4 = counted_ptr(&member);
        let mut flags = vec![0xAAu8; 2048];
        let mut context = context!(flags);
        destroy_race_sex_menu(
            &mut state,
            &race_hooks(),
            &mut globals,
            &mut context,
        );
        assert_eq!(member.ref_count, 0);
        assert!(events().contains(&format!(
            "deleting:{}",
            counted_ptr(&member) as usize
        )));
        // No slot store: the member still holds the pointer.
        assert_eq!(state.member_0xd4, counted_ptr(&member));
    }

    #[test]
    fn race_sex_buffers_reset_second_first() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut globals = ExtraMenuGlobalState::new();
        let mut state = RaceSexMenuState::new();
        state.first_buffer.data = fake(0xe000);
        state.first_buffer.word_0x04 = 0x1111;
        state.first_buffer.word_0x06 = 0x2222;
        state.second_buffer.data = fake(0xe001);
        state.second_buffer.word_0x04 = 0x3333;
        state.second_buffer.word_0x06 = 0x4444;
        let mut flags = vec![0xAAu8; 2048];
        let mut context = context!(flags);
        destroy_race_sex_menu(
            &mut state,
            &race_hooks(),
            &mut globals,
            &mut context,
        );
        let ev = events();
        let second_free = ev
            .iter()
            .position(|e| e == "free:57345")
            .unwrap();
        let first_free = ev
            .iter()
            .position(|e| e == "free:57344")
            .unwrap();
        assert!(second_free < first_free);
        assert!(state.first_buffer.data.is_null());
        assert!(state.second_buffer.data.is_null());
        assert_eq!(state.first_buffer.word_0x04, 0);
        assert_eq!(state.first_buffer.word_0x06, 0);
        assert_eq!(state.second_buffer.word_0x04, 0);
        assert_eq!(state.second_buffer.word_0x06, 0);
    }

    fn start_hooks() -> StartMenuTeardownHooks {
        StartMenuTeardownHooks {
            base: base_hooks(),
            float_call: rec_float_call,
            object_call: rec_object_call,
            fade_query: rec_fade_query,
            fade_apply: rec_fade_apply,
            controller_call: rec_controller_call,
            tile_member: rec_tile_member,
            memory_alloc: rec_alloc,
            memory_free: rec_free,
            decrement: rec_decrement,
            deleting_call: rec_deleting_call,
            list_box_0x16c: rec_list_box,
            list_box_0x13c: rec_list_box,
            list_box_shared: rec_list_box,
        }
    }

    /// Builds a fake tile object with the given byte at
    /// offset 0x1a0.
    fn tile_object(flag: u8) -> (Vec<u8>, *mut u8) {
        let mut storage = vec![0u8; 0x200];
        storage[0x1a0] = flag;
        let address = storage.as_mut_ptr();
        (storage, address)
    }

    #[test]
    fn start_float_call_gated_on_bit_six() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut globals = ExtraMenuGlobalState::new();
        globals.start_float_value = 2.5;
        let mut state = StartMenuState::new();
        state.flags_0x1a0 = 1 << 6;
        let mut flags = vec![0xAAu8; 2048];
        let mut context = context!(flags);
        destroy_start_menu(
            &mut state,
            &start_hooks(),
            &mut globals,
            &mut context,
        );
        assert!(events().contains(&format!(
            "float_call:{}",
            2.5f32.to_bits()
        )));
        // With the bit clear the call does not run, while
        // the unconditional object call still does.
        reset_events();
        let mut globals = ExtraMenuGlobalState::new();
        globals.start_float_value = 2.5;
        globals.start_object = fake(0xd300);
        let mut state = StartMenuState::new();
        state.flags_0x1a0 = 0xffff_ffbf;
        let mut flags = vec![0xAAu8; 2048];
        let mut context = context!(flags);
        destroy_start_menu(
            &mut state,
            &start_hooks(),
            &mut globals,
            &mut context,
        );
        let ev = events();
        assert!(!ev.iter().any(|e| e.starts_with("float_call")));
        assert!(ev.contains(&format!("object_call:{}:6:1", 0xd300)));
    }

    #[test]
    fn start_tile_gate_runs_fade_sequence() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        *FADE_RESULT.lock().unwrap() = 1;
        let (_storage, tile) = tile_object(0);
        let mut globals = ExtraMenuGlobalState::new();
        globals.shared_tile_object = tile;
        globals.start_flag_byte = 0xAA;
        globals.start_controller = fake(0xd301);
        let mut state = StartMenuState::new();
        let mut flags = vec![0xAAu8; 2048];
        let mut context = context!(flags);
        destroy_start_menu(
            &mut state,
            &start_hooks(),
            &mut globals,
            &mut context,
        );
        let ev = events();
        assert_eq!(globals.start_flag_byte, 0);
        assert!(ev.contains(&"fade_query:ffff:0:0".to_string()));
        assert!(ev.contains(&"fade_apply".to_string()));
        // The controller call follows, the shared slot is
        // cleared, and the tile entry runs on the global
        // tile object address.
        let fade_at = ev.iter().position(|e| e == "fade_apply").unwrap();
        let controller_at = ev
            .iter()
            .position(|e| e == &format!("controller_call:{}", 0xd301))
            .unwrap();
        assert!(fade_at < controller_at);
        assert!(globals.shared_tile_object.is_null());
        assert!(ev.contains(&format!(
            "tile_member:{}",
            START_MENU_TILE_OBJECT_ADDRESS
        )));
    }

    #[test]
    fn start_tile_gate_blocked_by_flag_bit() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        *FADE_RESULT.lock().unwrap() = 1;
        let (_storage, tile) = tile_object(1);
        let mut globals = ExtraMenuGlobalState::new();
        globals.shared_tile_object = tile;
        globals.start_flag_byte = 0xAA;
        let mut state = StartMenuState::new();
        let mut flags = vec![0xAAu8; 2048];
        let mut context = context!(flags);
        destroy_start_menu(
            &mut state,
            &start_hooks(),
            &mut globals,
            &mut context,
        );
        let ev = events();
        // The gate is closed: the flag byte keeps its value
        // and no fade call runs; the slot is still cleared.
        assert_eq!(globals.start_flag_byte, 0xAA);
        assert!(!ev.iter().any(|e| e.starts_with("fade_query")));
        assert!(!ev.iter().any(|e| e == "fade_apply"));
        assert!(globals.shared_tile_object.is_null());
        // A zero fade result also suppresses the apply call
        // when the gate is open.
        reset_events();
        let (_storage2, tile2) = tile_object(0);
        let mut globals = ExtraMenuGlobalState::new();
        globals.shared_tile_object = tile2;
        let mut state = StartMenuState::new();
        let mut flags = vec![0xAAu8; 2048];
        let mut context = context!(flags);
        destroy_start_menu(
            &mut state,
            &start_hooks(),
            &mut globals,
            &mut context,
        );
        let ev = events();
        assert!(ev.iter().any(|e| e.starts_with("fade_query")));
        assert!(!ev.iter().any(|e| e == "fade_apply"));
    }

    #[test]
    fn start_list_slot_free_and_allocate_paths() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        // Non-null slot: freed directly, no allocation.
        let mut globals = ExtraMenuGlobalState::new();
        globals.start_list_slot = fake(0xe100);
        let mut state = StartMenuState::new();
        let mut flags = vec![0xAAu8; 2048];
        let mut context = context!(flags);
        destroy_start_menu(
            &mut state,
            &start_hooks(),
            &mut globals,
            &mut context,
        );
        let ev = events();
        assert!(!ev.iter().any(|e| e.starts_with("alloc")));
        assert!(ev.contains(&"free:57600".to_string()));
        assert!(globals.start_list_slot.is_null());
        // Null slot: an eight-byte block is allocated,
        // zeroed, stored and freed; the slot ends null.
        reset_events();
        let mut block = vec![0xFFu32; 2];
        let block_ptr = block.as_mut_ptr() as *mut u8;
        *ALLOC_RESULT.lock().unwrap() = block_ptr as usize;
        let mut globals = ExtraMenuGlobalState::new();
        let mut state = StartMenuState::new();
        let mut flags = vec![0xAAu8; 2048];
        let mut context = context!(flags);
        destroy_start_menu(
            &mut state,
            &start_hooks(),
            &mut globals,
            &mut context,
        );
        let ev = events();
        assert!(ev.contains(&"alloc:8".to_string()));
        assert_eq!(block, vec![0, 0]);
        assert!(ev.contains(&format!("free:{}", block_ptr as usize)));
        assert!(globals.start_list_slot.is_null());
        // Failed allocation: nothing is freed for the slot.
        reset_events();
        *ALLOC_RESULT.lock().unwrap() = 0;
        let mut globals = ExtraMenuGlobalState::new();
        let mut state = StartMenuState::new();
        let mut flags = vec![0xAAu8; 2048];
        let mut context = context!(flags);
        destroy_start_menu(
            &mut state,
            &start_hooks(),
            &mut globals,
            &mut context,
        );
        let ev = events();
        assert!(ev.contains(&"alloc:8".to_string()));
        assert!(!ev.iter().any(|e| e == "free:0"));
        assert!(globals.start_list_slot.is_null());
    }

    #[test]
    fn start_tail_order_member_release_and_list_boxes() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let member = counted(1);
        let mut globals = ExtraMenuGlobalState::new();
        let mut state = StartMenuState::new();
        state.member_0x1b4 = counted_ptr(&member);
        let owner = &state as *const StartMenuState as usize;
        let mut flags = vec![0xAAu8; 2048];
        let mut context = context!(flags);
        destroy_start_menu(
            &mut state,
            &start_hooks(),
            &mut globals,
            &mut context,
        );
        // The member release deletes but keeps the slot.
        assert_eq!(member.ref_count, 0);
        assert_eq!(state.member_0x1b4, counted_ptr(&member));
        let ev = events();
        let boxes: Vec<usize> =
            [0x16cusize, 0x13c, 0x10c, 0xdc, 0xac, 0x7c]
                .iter()
                .map(|offset| {
                    ev.iter()
                        .position(|e| {
                            e == &format!("list_box:{}", owner + offset)
                        })
                        .unwrap()
                })
                .collect();
        assert!(boxes.windows(2).all(|w| w[0] < w[1]));
        let deleting_at = ev
            .iter()
            .position(|e| e.starts_with("deleting"))
            .unwrap();
        assert!(deleting_at < boxes[0]);
        assert!(ev.last().unwrap().starts_with("base_list_teardown"));
    }

    fn surgery_hooks() -> SurgeryMenuTeardownHooks {
        SurgeryMenuTeardownHooks {
            base: base_hooks(),
            decrement: rec_decrement,
            deleting_call: rec_deleting_call,
            vector_iterator: rec_vector,
        }
    }

    #[test]
    fn surgery_three_globals_reach_zero_in_order() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let first = counted(1);
        let second = counted(1);
        let third = counted(1);
        let mut globals = ExtraMenuGlobalState::new();
        globals.surgery_first_ref = counted_ptr(&first);
        globals.surgery_second_ref = counted_ptr(&second);
        globals.surgery_third_ref = counted_ptr(&third);
        let mut state = SurgeryMenuState::new();
        let mut flags = vec![0xAAu8; 2048];
        let mut context = context!(flags);
        destroy_surgery_menu(
            &mut state,
            &surgery_hooks(),
            &mut globals,
            &mut context,
        );
        let ev = events();
        let deletes: Vec<&String> = ev
            .iter()
            .filter(|e| e.starts_with("deleting"))
            .collect();
        assert_eq!(deletes.len(), 3);
        assert_eq!(
            deletes[0],
            &format!("deleting:{}", counted_ptr(&first) as usize)
        );
        assert_eq!(
            deletes[1],
            &format!("deleting:{}", counted_ptr(&second) as usize)
        );
        assert_eq!(
            deletes[2],
            &format!("deleting:{}", counted_ptr(&third) as usize)
        );
        assert!(globals.surgery_first_ref.is_null());
        assert!(globals.surgery_second_ref.is_null());
        assert!(globals.surgery_third_ref.is_null());
    }

    #[test]
    fn surgery_member_slots_clearing_shape() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let member_f0 = counted(1);
        let member_f4 = counted(1);
        let mut globals = ExtraMenuGlobalState::new();
        let mut state = SurgeryMenuState::new();
        state.member_0xf0 = counted_ptr(&member_f0);
        state.member_0xf4 = counted_ptr(&member_f4);
        let mut flags = vec![0xAAu8; 2048];
        let mut context = context!(flags);
        destroy_surgery_menu(
            &mut state,
            &surgery_hooks(),
            &mut globals,
            &mut context,
        );
        // The 0xf0 release clears its slot; the 0xf4 release
        // does not. The re-read of 0xf0 then sees null, so
        // each object is decremented exactly once.
        assert!(state.member_0xf0.is_null());
        assert_eq!(state.member_0xf4, counted_ptr(&member_f4));
        assert_eq!(member_f0.ref_count, 0);
        assert_eq!(member_f4.ref_count, 0);
        assert_eq!(
            events()
                .iter()
                .filter(|e| e.starts_with("dec"))
                .count(),
            2
        );
    }

    #[test]
    fn surgery_reread_of_cleared_member_is_a_no_op() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let member_f0 = counted(2);
        let mut globals = ExtraMenuGlobalState::new();
        let mut state = SurgeryMenuState::new();
        state.member_0xf0 = counted_ptr(&member_f0);
        let mut flags = vec![0xAAu8; 2048];
        let mut context = context!(flags);
        destroy_surgery_menu(
            &mut state,
            &surgery_hooks(),
            &mut globals,
            &mut context,
        );
        // One decrement only: the first release cleared the
        // slot (without reaching zero), so the second
        // release reads null.
        assert_eq!(member_f0.ref_count, 1);
        assert!(state.member_0xf0.is_null());
        assert!(!events().iter().any(|e| e.starts_with("deleting")));
    }

    #[test]
    fn surgery_null_globals_and_vector_tail() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut globals = ExtraMenuGlobalState::new();
        let mut state = SurgeryMenuState::new();
        let owner = &state as *const SurgeryMenuState as usize;
        let mut flags = vec![0xAAu8; 2048];
        let mut context = context!(flags);
        destroy_surgery_menu(
            &mut state,
            &surgery_hooks(),
            &mut globals,
            &mut context,
        );
        let ev = events();
        assert!(!ev.iter().any(|e| e.starts_with("dec")));
        assert!(ev.contains(&format!(
            "vector:{}:4:6:424aa0",
            owner + 0xc8
        )));
        assert!(ev.last().unwrap().starts_with("base_list_teardown"));
        assert_eq!(state.menu.vtable, crate::menu_dtors::MENU_TABLE_WORD);
    }

    fn stats_hooks() -> StatsMenuTeardownHooks {
        StatsMenuTeardownHooks {
            base: base_hooks(),
            member_pointer_teardown: rec_pointer_teardown,
            global_value_teardown: rec_global_teardown,
            memory_free: rec_free,
            list_box_0x1ec: rec_list_box,
            list_box_0x1bc: rec_list_box,
            list_box_0x18c: rec_list_box,
            list_box_shared: rec_list_box,
            member_0x68: rec_target_member,
            member_0x58: rec_singleton_hook,
            vector_iterator: rec_vector,
        }
    }

    #[test]
    fn stats_full_order() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut globals = ExtraMenuGlobalState::new();
        globals.stats_first_slot = fake(0x1111);
        globals.stats_second_ref = fake(0xa100);
        let mut state = StatsMenuState::new();
        state.member_0x64 = fake(0xa101);
        let owner = &state as *const StatsMenuState as usize;
        let mut flags = vec![0xAAu8; 2048];
        let mut context = context!(flags);
        destroy_stats_menu(
            &mut state,
            &stats_hooks(),
            &mut globals,
            &mut context,
        );
        assert!(globals.stats_first_slot.is_null());
        assert!(globals.stats_second_ref.is_null());
        // The member slot itself is never written.
        assert_eq!(state.member_0x64, fake(0xa101));
        let ev = events();
        let pos = |needle: String| {
            ev.iter().position(|e| e == &needle).unwrap()
        };
        assert!(
            pos("pointer_teardown:41217".to_string())
                < pos("free:41217".to_string())
        );
        assert!(
            pos("free:41217".to_string())
                < pos("global_teardown:41216".to_string())
        );
        assert!(
            pos("global_teardown:41216".to_string())
                < pos("free:41216".to_string())
        );
        // List boxes follow, in member order.
        let boxes: Vec<usize> =
            [0x1ecusize, 0x1bc, 0x18c, 0x15c, 0x12c]
                .iter()
                .map(|offset| pos(format!("list_box:{}", owner + offset)))
                .collect();
        assert!(pos("free:41216".to_string()) < boxes[0]);
        assert!(boxes.windows(2).all(|w| w[0] < w[1]));
        // Then the two member entries, the vector iterator
        // and the base body.
        let member_68 = pos(format!("target_member:{}", owner + 0x68));
        let member_58 = pos(format!("singleton_hook:{}", owner + 0x58));
        assert!(boxes[4] < member_68);
        assert!(member_68 < member_58);
        let vector = pos(format!("vector:{}:16:3:62d6a0", owner + 0x28));
        assert!(member_58 < vector);
        assert!(ev.last().unwrap().starts_with("base_list_teardown"));
    }

    #[test]
    fn stats_null_member_and_global() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut globals = ExtraMenuGlobalState::new();
        globals.stats_first_slot = fake(0x1111);
        let mut state = StatsMenuState::new();
        let mut flags = vec![0xAAu8; 2048];
        let mut context = context!(flags);
        destroy_stats_menu(
            &mut state,
            &stats_hooks(),
            &mut globals,
            &mut context,
        );
        let ev = events();
        assert!(!ev.iter().any(|e| e.starts_with("pointer_teardown")));
        assert!(!ev.iter().any(|e| e.starts_with("global_teardown")));
        assert!(!ev.iter().any(|e| e.starts_with("free")));
        assert!(globals.stats_first_slot.is_null());
        assert!(globals.stats_second_ref.is_null());
        assert_eq!(
            ev.iter().filter(|e| e.starts_with("list_box")).count(),
            5
        );
    }

    #[test]
    fn stats_member_only() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut globals = ExtraMenuGlobalState::new();
        let mut state = StatsMenuState::new();
        state.member_0x64 = fake(0xa101);
        let mut flags = vec![0xAAu8; 2048];
        let mut context = context!(flags);
        destroy_stats_menu(
            &mut state,
            &stats_hooks(),
            &mut globals,
            &mut context,
        );
        let ev = events();
        assert!(ev.contains(&"pointer_teardown:41217".to_string()));
        assert!(ev.contains(&"free:41217".to_string()));
        assert!(!ev.iter().any(|e| e.starts_with("global_teardown")));
    }

    #[test]
    fn stats_global_only_precedes_list_boxes() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut globals = ExtraMenuGlobalState::new();
        globals.stats_second_ref = fake(0xa100);
        let mut state = StatsMenuState::new();
        let owner = &state as *const StatsMenuState as usize;
        let mut flags = vec![0xAAu8; 2048];
        let mut context = context!(flags);
        destroy_stats_menu(
            &mut state,
            &stats_hooks(),
            &mut globals,
            &mut context,
        );
        let ev = events();
        let global_at = ev
            .iter()
            .position(|e| e == "global_teardown:41216")
            .unwrap();
        let first_box = ev
            .iter()
            .position(|e| e == &format!("list_box:{}", owner + 0x1ec))
            .unwrap();
        assert!(global_at < first_box);
        assert!(globals.stats_second_ref.is_null());
    }

    fn barter_hooks() -> BarterMenuTeardownHooks {
        BarterMenuTeardownHooks {
            base: base_hooks(),
            walk_value_teardown: rec_walk_value,
            memory_free: rec_free,
            list_head_destroy: rec_list_head_destroy,
            singleton_call: rec_singleton_hook,
            list_box_shared: rec_list_box,
        }
    }

    /// Builds a fake barter global object with both list
    /// heads empty.
    fn barter_object() -> Box<BarterGlobalObject> {
        Box::new(BarterGlobalObject::new())
    }

    fn barter_object_ptr(
        object: &Box<BarterGlobalObject>,
    ) -> *mut BarterGlobalObject {
        object.as_ref() as *const BarterGlobalObject as *mut BarterGlobalObject
    }

    #[test]
    fn barter_null_global_still_calls_singleton() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut globals = ExtraMenuGlobalState::new();
        globals.tes_singleton = fake(0xd400);
        let mut state = BarterMenuState::new();
        let owner = &state as *const BarterMenuState as usize;
        let mut flags = vec![0xAAu8; 2048];
        let mut context = context!(flags);
        destroy_barter_menu(
            &mut state,
            &barter_hooks(),
            &mut globals,
            &mut context,
        );
        let ev = events();
        assert!(!ev.iter().any(|e| e.starts_with("walk_value")));
        assert!(ev.contains(&format!("singleton_hook:{}", 0xd400)));
        // The menu's own members still run: list heads at
        // 0x100 then 0xf8, then the two list boxes.
        let own_heads: Vec<usize> = [0x100usize, 0xf8]
            .iter()
            .map(|offset| {
                ev.iter()
                    .position(|e| {
                        e == &format!("list_head_destroy:{}", owner + offset)
                    })
                    .unwrap()
            })
            .collect();
        assert!(own_heads[0] < own_heads[1]);
        assert_eq!(
            ev.iter().filter(|e| e.starts_with("list_box")).count(),
            2
        );
        assert!(ev.last().unwrap().starts_with("base_list_teardown"));
    }

    #[test]
    fn barter_walks_both_global_lists() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut object = barter_object();
        // First list: head value, then a node with a value,
        // then a node with a null value (walk stops there).
        let mut node_b = Box::new(HudListNode {
            value_0x00: ptr::null_mut(),
            next_0x04: ptr::null_mut(),
        });
        let node_b_ptr = &mut *node_b as *mut HudListNode;
        let mut node_a = Box::new(HudListNode {
            value_0x00: fake(0xb001),
            next_0x04: node_b_ptr,
        });
        let node_a_ptr = &mut *node_a as *mut HudListNode;
        object.first_list_head.value_0x00 = fake(0xb000);
        object.first_list_head.next_0x04 = node_a_ptr;
        // Second list: head value only, no next node.
        object.second_list_head.value_0x00 = fake(0xb100);
        let object_ptr = barter_object_ptr(&object);
        let first_head =
            &object.first_list_head as *const HudListNode as usize;
        let second_head =
            &object.second_list_head as *const HudListNode as usize;
        let mut globals = ExtraMenuGlobalState::new();
        globals.barter_object = object_ptr;
        globals.tes_singleton = fake(0xd400);
        let mut state = BarterMenuState::new();
        let mut flags = vec![0xAAu8; 2048];
        let mut context = context!(flags);
        destroy_barter_menu(
            &mut state,
            &barter_hooks(),
            &mut globals,
            &mut context,
        );
        let ev = events();
        let walked: Vec<&String> = ev
            .iter()
            .filter(|e| e.starts_with("walk_value"))
            .collect();
        assert_eq!(walked.len(), 3);
        assert_eq!(walked[0], "walk_value:45056");
        assert_eq!(walked[1], "walk_value:45057");
        assert_eq!(walked[2], "walk_value:45312");
        // Each walked value is freed right after its
        // teardown.
        assert!(ev.contains(&"free:45056".to_string()));
        assert!(ev.contains(&"free:45312".to_string()));
        // Both global heads are destroyed after the walks,
        // in head order, and the slot is cleared.
        let head1 = ev
            .iter()
            .position(|e| e == &format!("list_head_destroy:{}", first_head))
            .unwrap();
        let head2 = ev
            .iter()
            .position(|e| e == &format!("list_head_destroy:{}", second_head))
            .unwrap();
        assert!(head1 < head2);
        assert!(globals.barter_object.is_null());
    }

    #[test]
    fn barter_walk_stops_at_null_next_node() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut object = barter_object();
        object.first_list_head.value_0x00 = fake(0xb000);
        let object_ptr = barter_object_ptr(&object);
        let mut globals = ExtraMenuGlobalState::new();
        globals.barter_object = object_ptr;
        let mut state = BarterMenuState::new();
        let mut flags = vec![0xAAu8; 2048];
        let mut context = context!(flags);
        destroy_barter_menu(
            &mut state,
            &barter_hooks(),
            &mut globals,
            &mut context,
        );
        let ev = events();
        assert_eq!(
            ev.iter().filter(|e| e.starts_with("walk_value")).count(),
            1
        );
        assert_eq!(
            ev.iter().filter(|e| e.starts_with("free")).count(),
            1
        );
    }

    #[test]
    fn barter_singleton_between_global_and_own_teardown() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let object = barter_object();
        let object_ptr = barter_object_ptr(&object);
        let first_head =
            &object.first_list_head as *const HudListNode as usize;
        let mut globals = ExtraMenuGlobalState::new();
        globals.barter_object = object_ptr;
        globals.tes_singleton = fake(0xd400);
        let mut state = BarterMenuState::new();
        let owner = &state as *const BarterMenuState as usize;
        let mut flags = vec![0xAAu8; 2048];
        let mut context = context!(flags);
        destroy_barter_menu(
            &mut state,
            &barter_hooks(),
            &mut globals,
            &mut context,
        );
        let ev = events();
        let global_head = ev
            .iter()
            .position(|e| e == &format!("list_head_destroy:{}", first_head))
            .unwrap();
        let singleton_at = ev
            .iter()
            .position(|e| e == &format!("singleton_hook:{}", 0xd400))
            .unwrap();
        let own_head = ev
            .iter()
            .position(|e| {
                e == &format!("list_head_destroy:{}", owner + 0x100)
            })
            .unwrap();
        assert!(global_head < singleton_at);
        assert!(singleton_at < own_head);
    }

    #[test]
    fn barter_walk_counts_across_lists() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut object = barter_object();
        let mut tail = Box::new(HudListNode {
            value_0x00: fake(0xb201),
            next_0x04: ptr::null_mut(),
        });
        let tail_ptr = &mut *tail as *mut HudListNode;
        object.first_list_head.value_0x00 = fake(0xb200);
        object.first_list_head.next_0x04 = tail_ptr;
        let mut tail2 = Box::new(HudListNode {
            value_0x00: fake(0xb301),
            next_0x04: ptr::null_mut(),
        });
        let tail2_ptr = &mut *tail2 as *mut HudListNode;
        object.second_list_head.value_0x00 = fake(0xb300);
        object.second_list_head.next_0x04 = tail2_ptr;
        let object_ptr = barter_object_ptr(&object);
        let mut globals = ExtraMenuGlobalState::new();
        globals.barter_object = object_ptr;
        let mut state = BarterMenuState::new();
        let mut flags = vec![0xAAu8; 2048];
        let mut context = context!(flags);
        destroy_barter_menu(
            &mut state,
            &barter_hooks(),
            &mut globals,
            &mut context,
        );
        let ev = events();
        // Two values per list, four in total, list one
        // fully before list two.
        let walked: Vec<&String> = ev
            .iter()
            .filter(|e| e.starts_with("walk_value"))
            .collect();
        assert_eq!(walked.len(), 4);
        assert_eq!(walked[0], "walk_value:45568");
        assert_eq!(walked[1], "walk_value:45569");
        assert_eq!(walked[2], "walk_value:45824");
        assert_eq!(walked[3], "walk_value:45825");
    }

    fn computers_hooks() -> ComputersMenuTeardownHooks {
        ComputersMenuTeardownHooks {
            base: base_hooks(),
            global_object_teardown: rec_global_teardown,
            memory_free: rec_free,
            list_head_destroy: rec_list_head_destroy,
            tile_first: rec_tile_first,
            tile_second: rec_tile_second,
            terminal_lookup: rec_terminal_lookup,
            terminal_destroy: rec_terminal_destroy,
            vector_iterator: rec_vector,
            list_box_0x68: rec_list_box,
        }
    }

    #[test]
    fn computers_full_order() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        *TERMINAL_RESULT.lock().unwrap() = 0x7777;
        let mut globals = ExtraMenuGlobalState::new();
        globals.computers_first_slot = fake(0x1111);
        globals.computers_second_ref = fake(0xa200);
        let mut state = ComputersMenuState::new();
        state.buffer.data = fake(0xe200);
        state.buffer.word_0x04 = 0x1111;
        state.buffer.word_0x06 = 0x2222;
        let owner = &state as *const ComputersMenuState as usize;
        let mut flags = vec![0xAAu8; 2048];
        let mut context = context!(flags);
        destroy_computers_menu(
            &mut state,
            &computers_hooks(),
            &mut globals,
            &mut context,
        );
        assert!(globals.computers_first_slot.is_null());
        assert!(globals.computers_second_ref.is_null());
        let ev = events();
        let pos = |needle: String| {
            ev.iter().position(|e| e == &needle).unwrap()
        };
        assert!(
            pos("global_teardown:41472".to_string())
                < pos("free:41472".to_string())
        );
        let head_destroy = format!("list_head_destroy:{}", owner + 0x98);
        let first_head = pos(head_destroy.clone());
        assert!(pos("free:41472".to_string()) < first_head);
        // Three tile pairs, then the terminal pair, then
        // the vector iterator.
        assert_eq!(
            ev.iter().filter(|e| e.starts_with("tile_first")).count(),
            3
        );
        let lookup = pos(format!(
            "terminal_lookup:3:{:x}",
            COMPUTERS_TERMINAL_STRING_ADDRESS
        ));
        assert!(first_head < lookup);
        assert!(lookup < pos("terminal_destroy:30583".to_string()));
        let vector = pos(format!("vector:{}:12:3:c24b70", owner + 0xc4));
        assert!(pos("terminal_destroy:30583".to_string()) < vector);
        // The buffer is freed and reset, the head destroyed
        // a second time, then the list box and the base.
        assert!(vector < pos("free:57856".to_string()));
        assert!(state.buffer.data.is_null());
        assert_eq!(state.buffer.word_0x04, 0);
        assert_eq!(state.buffer.word_0x06, 0);
        let second_head = ev
            .iter()
            .rposition(|e| e == &head_destroy)
            .unwrap();
        assert!(pos("free:57856".to_string()) < second_head);
        let list_box = pos(format!("list_box:{}", owner + 0x68));
        assert!(second_head < list_box);
        assert!(ev.last().unwrap().starts_with("base_list_teardown"));
    }

    #[test]
    fn computers_second_global_null() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut globals = ExtraMenuGlobalState::new();
        globals.computers_first_slot = fake(0x1111);
        let mut state = ComputersMenuState::new();
        let mut flags = vec![0xAAu8; 2048];
        let mut context = context!(flags);
        destroy_computers_menu(
            &mut state,
            &computers_hooks(),
            &mut globals,
            &mut context,
        );
        let ev = events();
        assert!(!ev.iter().any(|e| e.starts_with("global_teardown")));
        assert!(globals.computers_first_slot.is_null());
        assert!(globals.computers_second_ref.is_null());
        // The rest of the body still runs.
        assert_eq!(
            ev.iter()
                .filter(|e| e.starts_with("list_head_destroy"))
                .count(),
            2
        );
        assert_eq!(
            ev.iter().filter(|e| e.starts_with("tile_first")).count(),
            3
        );
    }

    #[test]
    fn computers_buffer_null_data_still_resets_words() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut globals = ExtraMenuGlobalState::new();
        let mut state = ComputersMenuState::new();
        state.buffer.word_0x04 = 0x1111;
        state.buffer.word_0x06 = 0x2222;
        let mut flags = vec![0xAAu8; 2048];
        let mut context = context!(flags);
        destroy_computers_menu(
            &mut state,
            &computers_hooks(),
            &mut globals,
            &mut context,
        );
        assert!(state.buffer.data.is_null());
        assert_eq!(state.buffer.word_0x04, 0);
        assert_eq!(state.buffer.word_0x06, 0);
        assert!(!events().iter().any(|e| e.starts_with("free")));
    }

    #[test]
    fn computers_terminal_result_is_destroyed() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        *TERMINAL_RESULT.lock().unwrap() = 0x600d;
        let mut globals = ExtraMenuGlobalState::new();
        let mut state = ComputersMenuState::new();
        let mut flags = vec![0xAAu8; 2048];
        let mut context = context!(flags);
        destroy_computers_menu(
            &mut state,
            &computers_hooks(),
            &mut globals,
            &mut context,
        );
        let ev = events();
        assert!(ev.contains(&format!(
            "terminal_lookup:3:{:x}",
            COMPUTERS_TERMINAL_STRING_ADDRESS
        )));
        assert!(ev.contains(&"terminal_destroy:24589".to_string()));
        assert_eq!(state.menu.vtable, crate::menu_dtors::MENU_TABLE_WORD);
    }
}
