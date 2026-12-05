//! Menu family destructor cores.
//!
//! Every menu in this family ends its teardown by running the
//! shared menu base body. The base body stores its own table
//! word, retires the menu from the per-menu flag byte array and
//! from the menu registry when the menu identifier is in range,
//! releases the tile object member, deletes the referenced
//! object member after clearing a field inside it, walks the
//! embedded member list destroying and freeing each value when
//! the list-active byte is set, tears the member list down, and
//! — only when the menu manager reports no active menu — looks
//! a manager object up twice, setting a flag word on it when
//! the first lookup's query succeeds. The member list teardown
//! then runs a second time at the very end.
//!
//! The small menus each store their own table word, clear the
//! global slot that pointed at them, tear down one embedded
//! list-box member, and chain into the base body. The repair
//! menu additionally releases its fade control, the credits
//! menu releases a globally held tile object and runs a checked
//! reference release on its member, and the dialog menu frees
//! its resource member under a gate read through the global
//! dialog menu pointer before destroying the global dialog
//! controller.

use std::ptr;

/// Own class table word of the menu base class, stored by the
/// base body before any other effect.
pub const MENU_TABLE_WORD: usize = 0xeaa924;

/// Base address of the per-menu flag byte array the base body
/// indexes with the menu identifier itself.
pub const MENU_FLAG_ARRAY_BASE: usize = 0x11793db;

/// Address of the menu registry object handed to the registry
/// store entry.
pub const MENU_REGISTRY_ADDRESS: usize = 0x106a7bc;

/// Lookup key handed to the manager object lookup entry.
pub const MENU_MANAGER_LOOKUP_KEY: u32 = 0xe;

/// Own class table word of the character generation menu.
pub const CHAR_GEN_MENU_TABLE_WORD: usize = 0xe04c0c;

/// Own class table word of the message menu.
pub const MESSAGE_MENU_TABLE_WORD: usize = 0xe0706c;

/// Own class table word of the repair menu.
pub const REPAIR_MENU_TABLE_WORD: usize = 0xe0754c;

/// Own class table word of the repair services menu.
pub const REPAIR_SERVICES_MENU_TABLE_WORD: usize = 0xe0765c;

/// Own class table word of the credits menu.
pub const CREDITS_MENU_TABLE_WORD: usize = 0xe04eec;

/// Own class table word of the dialog menu.
pub const DIALOG_MENU_TABLE_WORD: usize = 0xe05004;

/// Identifier handed to the fade release entry by the repair
/// menu body.
pub const REPAIR_FADE_RELEASE_ID: u32 = 0xfa9;

/// Address of the global slot holding the current character
/// generation menu, cleared by its body.
pub const CHAR_GEN_CURRENT_MENU_ADDRESS: usize = 0x1075f5c;

/// Address of the global byte set to one by the message menu
/// body.
pub const MESSAGE_BOX_SHOWN_FLAG_ADDRESS: usize = 0xf6a35c;

/// Address of the global slot holding the current message
/// menu, cleared by its body.
pub const MESSAGE_CURRENT_MENU_ADDRESS: usize = 0x1076cec;

/// Address of the global byte the message menu body reads to
/// decide the pending flag store.
pub const MESSAGE_PENDING_SOURCE_FLAG_ADDRESS: usize = 0x1076ce9;

/// Address of the global byte the message menu body sets to
/// one when the source byte is non-zero.
pub const MESSAGE_PENDING_FLAG_ADDRESS: usize = 0x1076cea;

/// Address of the global slot holding the current repair menu,
/// cleared by its body.
pub const REPAIR_CURRENT_MENU_ADDRESS: usize = 0x1076ee8;

/// Address of the global slot holding the current repair
/// services menu, cleared by its body.
pub const REPAIR_SERVICES_CURRENT_MENU_ADDRESS: usize = 0x1076f68;

/// Address of the global slot holding the credits tile
/// object, released by the credits menu body when non-null.
pub const CREDITS_TILE_OBJECT_ADDRESS: usize = 0x10770ac;

/// Address of the global slot holding the current dialog
/// menu, read for the resource gate and cleared by the dialog
/// menu body.
pub const DIALOG_CURRENT_MENU_ADDRESS: usize = 0x1076138;

/// Address of the global byte cleared by the dialog menu
/// body.
pub const DIALOG_OPEN_FLAG_ADDRESS: usize = 0x107613c;

/// Signature of the tile object release entry. It receives the
/// tile object pointer and a fixed flag word of one.
pub type TileObjectReleaseFn = fn(*mut u8, u32);

/// Signature of the menu registry store entry. It receives the
/// registry address, the zero-based menu index and a caller
/// local whose contents it may read.
pub type MenuRegistryStoreFn = fn(usize, u32, &mut *mut u8);

/// Signature of the deleting entry run on the referenced
/// object member. It receives the object and the deleting
/// flag, fixed at one.
pub type ReferencedObjectDeleteFn = fn(*mut u8, u32);

/// Signature of the destroy entry run on each member-list
/// value during the base body's list walk.
pub type ListNodeDestroyFn = fn(*mut u8);

/// Signature of the memory manager's block release entry.
pub type MemoryManagerFreeFn = fn(*mut u8);

/// Signature of the member-list teardown entry. It receives
/// the menu plus 0x08.
pub type MemberListTeardownFn = fn(*mut u8);

/// Signature of the menu manager activity entry. It takes no
/// argument and returns zero when no menu is active.
pub type MenuManagerActiveFn = fn() -> u32;

/// Signature of the manager object lookup entry. It receives
/// the manager object, the lookup key and a zero word, and
/// returns the found object.
pub type ManagerObjectLookupFn = fn(*mut u8, u32, u32) -> *mut u8;

/// Signature of the manager object query entry. It receives
/// the looked-up object and returns a status word.
pub type ManagerObjectQueryFn = fn(*mut u8) -> u32;

/// Signature of the embedded list-box member teardown entry.
/// It receives the member sub-object address.
pub type ListBoxDestroyFn = fn(*mut u8);

/// Signature of the fade release entry. It receives the fade
/// control pointer and the release identifier.
pub type FadeReleaseFn = fn(*mut u8, u32);

/// Signature of the credits tile release entry. It receives
/// the globally held tile object.
pub type CreditsTileReleaseFn = fn(*mut u8);

/// Signature of the interlocked decrement entry. It receives
/// the counter word and returns its value after the decrement.
pub type InterlockedDecrementFn = fn(&mut u32) -> u32;

/// Signature of the deleting entry run on a reference-counted
/// object whose count has reached zero. It receives the
/// object pointer.
pub type RefObjectDeletingCallFn = fn(*mut u8);

/// Signature of the resource destroy entry the dialog menu
/// body calls with its resource member value.
pub type ResourceDestroyFn = fn(*mut u8);

/// Signature of the global dialog controller destroy entry.
/// It takes no argument; the controller is a global.
pub type DialogControllerDestroyFn = fn();

/// One node of the intrusive member list the menu base body
/// walks: a value pointer followed by the next node pointer.
#[repr(C)]
pub struct MenuListNode {
    /// Node value (offset 0 of the node); destroyed and freed
    /// by the walk when non-null.
    pub value_0x00: *mut u8,
    /// Next node (offset 4 of the node); the walk ends when it
    /// is null.
    pub next_0x04: *mut MenuListNode,
}

impl MenuListNode {
    /// An empty node: no value, no successor.
    pub const fn new() -> Self {
        Self {
            value_0x00: ptr::null_mut(),
            next_0x04: ptr::null_mut(),
        }
    }
}

/// State of a menu base object.
#[repr(C)]
pub struct MenuState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Referenced object pointer (offset 0x04); its field at
    /// offset 0x3c is cleared and its deleting entry runs when
    /// non-null. The slot itself is always cleared, after the
    /// list-active byte is read.
    pub referenced_object_0x04: *mut u8,
    /// Embedded head of the member list (offset 0x08).
    pub list_head_0x08: MenuListNode,
    /// Bytes the destructor never touches (offsets 0x10..0x14).
    pub reserved_0x10: u32,
    /// Tile object pointer (offset 0x14); released with flag
    /// one when non-null. The slot is never written.
    pub tile_object_0x14: *mut u8,
    /// Bytes the destructor never touches (offsets 0x18..0x1d).
    pub reserved_0x18: [u8; 5],
    /// List-active byte (offset 0x1d); the member-list walk
    /// runs only when it is non-zero.
    pub list_active_flag_0x1d: u8,
    /// Bytes the destructor never touches (offsets 0x1e..0x20).
    pub reserved_0x1e: [u8; 2],
    /// Menu identifier (offset 0x20); indexes the flag byte
    /// array and, minus 1001, the menu registry.
    pub menu_id_0x20: u32,
}

impl MenuState {
    /// An empty menu: no table word, no members, no list, no
    /// identifier.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            referenced_object_0x04: ptr::null_mut(),
            list_head_0x08: MenuListNode::new(),
            reserved_0x10: 0,
            tile_object_0x14: ptr::null_mut(),
            reserved_0x18: [0; 5],
            list_active_flag_0x1d: 0,
            reserved_0x1e: [0; 2],
            menu_id_0x20: 0,
        }
    }
}

/// The global state the menu base body reads beyond the menu
/// itself.
pub struct MenuBaseContext<'a> {
    /// The per-menu flag byte array, indexed by the menu
    /// identifier itself.
    pub menu_flag_bytes: &'a mut [u8],
    /// The menu registry size word; the registry store runs
    /// only when the zero-based menu index is below it.
    pub registry_size: u16,
    /// The manager object handed to the lookup entry.
    pub manager_object: *mut u8,
}

/// The teardown entries the menu base body uses. The small
/// menu bodies reuse the same set for their chained call.
pub struct MenuTeardownHooks {
    /// Releases the tile object member.
    pub tile_object_release: TileObjectReleaseFn,
    /// Stores into the menu registry.
    pub registry_store: MenuRegistryStoreFn,
    /// Deletes the referenced object member.
    pub referenced_object_delete: ReferencedObjectDeleteFn,
    /// Destroys one member-list value.
    pub list_node_destroy: ListNodeDestroyFn,
    /// Memory manager block release.
    pub memory_free: MemoryManagerFreeFn,
    /// Member-list teardown entry.
    pub member_list_teardown: MemberListTeardownFn,
    /// Menu manager activity entry.
    pub menu_manager_active: MenuManagerActiveFn,
    /// Manager object lookup entry.
    pub manager_object_lookup: ManagerObjectLookupFn,
    /// Manager object query entry.
    pub manager_object_query: ManagerObjectQueryFn,
}

/// Teardown for a menu base object. The steps run in exactly
/// this order:
///
/// 1. The own table word is stored at offset 0.
/// 2. When the menu identifier minus 1001 is at most 59
///    (unsigned), the flag byte at the identifier index is
///    cleared.
/// 3. When the tile object member is non-null, the release
///    entry runs on it with flag one.
/// 4. The identifier minus 1001 is taken as a signed value;
///    when it is non-negative and below the registry size,
///    the registry store entry runs on it with a zeroed
///    caller local.
/// 5. When the referenced object member is non-null, the
///    word at offset 0x3c of that object is cleared, the
///    member is reloaded, and when still non-null its
///    deleting entry runs with flag one.
/// 6. The list-active byte is read, then the referenced
///    object slot is cleared, unconditionally.
/// 7. When the list-active byte is non-zero, the embedded
///    member list is walked from its head: each non-null
///    value is destroyed, then freed through the memory
///    manager, and the walk follows the next pointer until
///    it is null.
/// 8. The member-list teardown entry runs on the menu plus
///    0x08.
/// 9. When the menu manager activity entry returns zero, the
///    lookup entry runs on the manager object with the lookup
///    key and a zero word; when the query entry on the result
///    returns non-zero, the lookup entry runs again and the
///    word at offset 0x1b92 of the second result is OR-ed
///    with eight.
/// 10. The member-list teardown entry runs on the menu plus
///     0x08 a second time.
pub fn destroy_menu(
    state: &mut MenuState,
    hooks: &MenuTeardownHooks,
    context: &mut MenuBaseContext<'_>,
) {
    let owner = state as *mut MenuState as *mut u8;
    state.vtable = MENU_TABLE_WORD;
    let menu_id = state.menu_id_0x20;
    if menu_id.wrapping_sub(1001) <= 0x3b {
        context.menu_flag_bytes[menu_id as usize] = 0;
    }
    let tile_object = state.tile_object_0x14;
    if !tile_object.is_null() {
        (hooks.tile_object_release)(tile_object, 1);
    }
    let registry_index = (menu_id as i32).wrapping_sub(1001);
    if registry_index >= 0 && registry_index < context.registry_size as i32 {
        let mut local: *mut u8 = ptr::null_mut();
        (hooks.registry_store)(
            MENU_REGISTRY_ADDRESS,
            registry_index as u32,
            &mut local,
        );
    }
    let referenced = state.referenced_object_0x04;
    if !referenced.is_null() {
        // The cleared field sits at offset 0x3c of the
        // referenced object, which the caller guarantees.
        unsafe {
            ptr::write_unaligned(referenced.add(0x3c) as *mut u32, 0);
        }
        let referenced = state.referenced_object_0x04;
        if !referenced.is_null() {
            (hooks.referenced_object_delete)(referenced, 1);
        }
    }
    let list_active = state.list_active_flag_0x1d;
    state.referenced_object_0x04 = ptr::null_mut();
    if list_active != 0 {
        let mut node = &mut state.list_head_0x08 as *mut MenuListNode;
        loop {
            let value = unsafe { (*node).value_0x00 };
            if !value.is_null() {
                (hooks.list_node_destroy)(value);
                (hooks.memory_free)(value);
            }
            node = unsafe { (*node).next_0x04 };
            if node.is_null() {
                break;
            }
        }
    }
    // The member-list sub-object sits at offset 0x08.
    let member_list = unsafe { owner.add(0x08) };
    (hooks.member_list_teardown)(member_list);
    if (hooks.menu_manager_active)() == 0 {
        let found = (hooks.manager_object_lookup)(
            context.manager_object,
            MENU_MANAGER_LOOKUP_KEY,
            0,
        );
        if (hooks.manager_object_query)(found) != 0 {
            let found = (hooks.manager_object_lookup)(
                context.manager_object,
                MENU_MANAGER_LOOKUP_KEY,
                0,
            );
            // The caller guarantees the found object carries
            // its flag word at offset 0x1b92.
            unsafe {
                let word =
                    ptr::read_unaligned(found.add(0x1b92) as *const u16);
                ptr::write_unaligned(
                    found.add(0x1b92) as *mut u16,
                    word | 0x8,
                );
            }
        }
    }
    (hooks.member_list_teardown)(member_list);
}

/// The global slots and bytes the small menu bodies read or
/// write. Each field models one global of the original
/// program; the address constants above name them.
pub struct MenuGlobalState {
    /// Current character generation menu slot; cleared by
    /// the character generation menu body.
    pub char_gen_current_menu: *mut u8,
    /// Message box shown byte; set to one by the message
    /// menu body.
    pub message_box_shown_flag: u8,
    /// Current message menu slot; cleared by the message
    /// menu body.
    pub message_current_menu: *mut u8,
    /// Pending source byte; read by the message menu body.
    pub message_pending_source_flag: u8,
    /// Pending byte; set to one by the message menu body
    /// when the source byte is non-zero.
    pub message_pending_flag: u8,
    /// Current repair menu slot; cleared by the repair menu
    /// body.
    pub repair_current_menu: *mut u8,
    /// Current repair services menu slot; cleared by the
    /// repair services menu body.
    pub repair_services_current_menu: *mut u8,
    /// Credits tile object slot; released by the credits
    /// menu body when non-null. The slot is never written.
    pub credits_tile_object: *mut u8,
    /// Current dialog menu slot; read for the resource gate
    /// and cleared by the dialog menu body.
    pub dialog_current_menu: *mut u8,
    /// Dialog open byte; cleared by the dialog menu body.
    pub dialog_open_flag: u8,
}

impl MenuGlobalState {
    /// All slots null and all bytes zero.
    pub const fn new() -> Self {
        Self {
            char_gen_current_menu: ptr::null_mut(),
            message_box_shown_flag: 0,
            message_current_menu: ptr::null_mut(),
            message_pending_source_flag: 0,
            message_pending_flag: 0,
            repair_current_menu: ptr::null_mut(),
            repair_services_current_menu: ptr::null_mut(),
            credits_tile_object: ptr::null_mut(),
            dialog_current_menu: ptr::null_mut(),
            dialog_open_flag: 0,
        }
    }
}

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

/// State of a character generation menu: a menu base with an
/// embedded list-box member at offset 0x58.
#[repr(C)]
pub struct CharGenMenuState {
    /// The menu base sub-object (offset 0).
    pub menu: MenuState,
    /// Bytes the destructor never touches (offsets
    /// 0x24..0x58); the list-box member sits at offset 0x58
    /// and only its address is handed to its teardown.
    pub reserved_0x24: [u8; 0x34],
}

impl CharGenMenuState {
    /// An empty character generation menu.
    pub const fn new() -> Self {
        Self {
            menu: MenuState::new(),
            reserved_0x24: [0; 0x34],
        }
    }
}

/// The teardown entries the character generation menu body
/// uses.
pub struct CharGenMenuTeardownHooks {
    /// The menu base entries, used for the chained base body.
    pub base: MenuTeardownHooks,
    /// Embedded list-box member teardown entry.
    pub list_box_destroy: ListBoxDestroyFn,
}

/// Teardown for a character generation menu:
///
/// 1. The own table word is stored at offset 0.
/// 2. The global current-menu slot is cleared.
/// 3. The list-box member teardown runs on the menu plus
///    0x58.
/// 4. The menu base body runs on the object as a tail call.
pub fn destroy_char_gen_menu(
    state: &mut CharGenMenuState,
    hooks: &CharGenMenuTeardownHooks,
    globals: &mut MenuGlobalState,
    context: &mut MenuBaseContext<'_>,
) {
    let owner = state as *mut CharGenMenuState as *mut u8;
    state.menu.vtable = CHAR_GEN_MENU_TABLE_WORD;
    globals.char_gen_current_menu = ptr::null_mut();
    // The list-box member sits at offset 0x58 of the menu.
    let member = unsafe { owner.add(0x58) };
    (hooks.list_box_destroy)(member);
    destroy_menu(&mut state.menu, &hooks.base, context);
}

/// State of a message menu: a menu base with an embedded
/// list-box member at offset 0x3c.
#[repr(C)]
pub struct MessageMenuState {
    /// The menu base sub-object (offset 0).
    pub menu: MenuState,
    /// Bytes the destructor never touches (offsets
    /// 0x24..0x3c); the list-box member sits at offset 0x3c
    /// and only its address is handed to its teardown.
    pub reserved_0x24: [u8; 0x18],
}

impl MessageMenuState {
    /// An empty message menu.
    pub const fn new() -> Self {
        Self {
            menu: MenuState::new(),
            reserved_0x24: [0; 0x18],
        }
    }
}

/// The teardown entries the message menu body uses.
pub struct MessageMenuTeardownHooks {
    /// The menu base entries, used for the chained base body.
    pub base: MenuTeardownHooks,
    /// Embedded list-box member teardown entry.
    pub list_box_destroy: ListBoxDestroyFn,
}

/// Teardown for a message menu:
///
/// 1. The own table word is stored at offset 0.
/// 2. The pending source byte is read; the shown byte is set
///    to one and the global current-menu slot is cleared.
/// 3. When the source byte was non-zero, the pending byte
///    is set to one.
/// 4. The list-box member teardown runs on the menu plus
///    0x3c.
/// 5. The menu base body runs on the object as a tail call.
pub fn destroy_message_menu(
    state: &mut MessageMenuState,
    hooks: &MessageMenuTeardownHooks,
    globals: &mut MenuGlobalState,
    context: &mut MenuBaseContext<'_>,
) {
    let owner = state as *mut MessageMenuState as *mut u8;
    state.menu.vtable = MESSAGE_MENU_TABLE_WORD;
    let pending = globals.message_pending_source_flag != 0;
    globals.message_box_shown_flag = 1;
    globals.message_current_menu = ptr::null_mut();
    if pending {
        globals.message_pending_flag = 1;
    }
    // The list-box member sits at offset 0x3c of the menu.
    let member = unsafe { owner.add(0x3c) };
    (hooks.list_box_destroy)(member);
    destroy_menu(&mut state.menu, &hooks.base, context);
}

/// State of a repair menu: a menu base, a fade control
/// pointer at offset 0x48, and an embedded list-box member
/// at offset 0x5c.
#[repr(C)]
pub struct RepairMenuState {
    /// The menu base sub-object (offset 0).
    pub menu: MenuState,
    /// Bytes the destructor never touches (offsets
    /// 0x24..0x48).
    pub reserved_0x24: [u8; 0x24],
    /// Fade control pointer (offset 0x48); handed to the
    /// fade release entry with no null gate. The slot is
    /// never written.
    pub fade_control_0x48: *mut u8,
    /// Bytes the destructor never touches (offsets
    /// 0x4c..0x5c); the list-box member sits at offset 0x5c
    /// and only its address is handed to its teardown.
    pub reserved_0x4c: [u8; 0x10],
}

impl RepairMenuState {
    /// An empty repair menu.
    pub const fn new() -> Self {
        Self {
            menu: MenuState::new(),
            reserved_0x24: [0; 0x24],
            fade_control_0x48: ptr::null_mut(),
            reserved_0x4c: [0; 0x10],
        }
    }
}

/// The teardown entries the repair menu body uses.
pub struct RepairMenuTeardownHooks {
    /// The menu base entries, used for the chained base body.
    pub base: MenuTeardownHooks,
    /// Fade release entry.
    pub fade_release: FadeReleaseFn,
    /// Embedded list-box member teardown entry.
    pub list_box_destroy: ListBoxDestroyFn,
}

/// Teardown for a repair menu:
///
/// 1. The own table word is stored at offset 0.
/// 2. The fade release entry runs on the fade control
///    pointer with the fixed release identifier, with no
///    null gate.
/// 3. The global current-menu slot is cleared.
/// 4. The list-box member teardown runs on the menu plus
///    0x5c.
/// 5. The menu base body runs on the object as a tail call.
pub fn destroy_repair_menu(
    state: &mut RepairMenuState,
    hooks: &RepairMenuTeardownHooks,
    globals: &mut MenuGlobalState,
    context: &mut MenuBaseContext<'_>,
) {
    let owner = state as *mut RepairMenuState as *mut u8;
    state.menu.vtable = REPAIR_MENU_TABLE_WORD;
    let fade_control = state.fade_control_0x48;
    (hooks.fade_release)(fade_control, REPAIR_FADE_RELEASE_ID);
    globals.repair_current_menu = ptr::null_mut();
    // The list-box member sits at offset 0x5c of the menu.
    let member = unsafe { owner.add(0x5c) };
    (hooks.list_box_destroy)(member);
    destroy_menu(&mut state.menu, &hooks.base, context);
}

/// State of a repair services menu: a menu base with an
/// embedded list-box member at offset 0x68.
#[repr(C)]
pub struct RepairServicesMenuState {
    /// The menu base sub-object (offset 0).
    pub menu: MenuState,
    /// Bytes the destructor never touches (offsets
    /// 0x24..0x68); the list-box member sits at offset 0x68
    /// and only its address is handed to its teardown.
    pub reserved_0x24: [u8; 0x44],
}

impl RepairServicesMenuState {
    /// An empty repair services menu.
    pub const fn new() -> Self {
        Self {
            menu: MenuState::new(),
            reserved_0x24: [0; 0x44],
        }
    }
}

/// The teardown entries the repair services menu body uses.
pub struct RepairServicesMenuTeardownHooks {
    /// The menu base entries, used for the chained base body.
    pub base: MenuTeardownHooks,
    /// Embedded list-box member teardown entry.
    pub list_box_destroy: ListBoxDestroyFn,
}

/// Teardown for a repair services menu:
///
/// 1. The own table word is stored at offset 0.
/// 2. The global current-menu slot is cleared.
/// 3. The list-box member teardown runs on the menu plus
///    0x68.
/// 4. The menu base body runs on the object as a tail call.
pub fn destroy_repair_services_menu(
    state: &mut RepairServicesMenuState,
    hooks: &RepairServicesMenuTeardownHooks,
    globals: &mut MenuGlobalState,
    context: &mut MenuBaseContext<'_>,
) {
    let owner = state as *mut RepairServicesMenuState as *mut u8;
    state.menu.vtable = REPAIR_SERVICES_MENU_TABLE_WORD;
    globals.repair_services_current_menu = ptr::null_mut();
    // The list-box member sits at offset 0x68 of the menu.
    let member = unsafe { owner.add(0x68) };
    (hooks.list_box_destroy)(member);
    destroy_menu(&mut state.menu, &hooks.base, context);
}

/// State of a credits menu: a menu base with a
/// reference-counted member at offset 0x2c.
#[repr(C)]
pub struct CreditsMenuState {
    /// The menu base sub-object (offset 0).
    pub menu: MenuState,
    /// Bytes the destructor never touches (offsets
    /// 0x24..0x2c).
    pub reserved_0x24: [u8; 8],
    /// Reference-counted member pointer (offset 0x2c); run
    /// through the checked reference release. The slot is
    /// never written.
    pub referenced_object_0x2c: *mut u8,
}

impl CreditsMenuState {
    /// An empty credits menu.
    pub const fn new() -> Self {
        Self {
            menu: MenuState::new(),
            reserved_0x24: [0; 8],
            referenced_object_0x2c: ptr::null_mut(),
        }
    }
}

/// The teardown entries the credits menu body uses.
pub struct CreditsMenuTeardownHooks {
    /// The menu base entries, used for the chained base body.
    pub base: MenuTeardownHooks,
    /// Credits tile release entry.
    pub tile_release: CreditsTileReleaseFn,
    /// Interlocked decrement used by the checked release.
    pub decrement: InterlockedDecrementFn,
    /// Deleting entry used by the checked release.
    pub deleting_call: RefObjectDeletingCallFn,
}

/// Teardown for a credits menu:
///
/// 1. The own table word is stored at offset 0.
/// 2. When the globally held tile object is non-null, the
///    tile release entry runs on it.
/// 3. The reference-counted member is run through the
///    checked reference release; its slot is never written.
/// 4. The menu base body runs on the object as a tail call.
pub fn destroy_credits_menu(
    state: &mut CreditsMenuState,
    hooks: &CreditsMenuTeardownHooks,
    globals: &mut MenuGlobalState,
    context: &mut MenuBaseContext<'_>,
) {
    state.menu.vtable = CREDITS_MENU_TABLE_WORD;
    let tile_object = globals.credits_tile_object;
    if !tile_object.is_null() {
        (hooks.tile_release)(tile_object);
    }
    let referenced = state.referenced_object_0x2c;
    checked_ref_release(referenced, hooks.decrement, hooks.deleting_call);
    destroy_menu(&mut state.menu, &hooks.base, context);
}

/// State of a dialog menu: a menu base, an embedded
/// list-box member at offset 0x40, and a resource pointer
/// at offset 0x12c.
#[repr(C)]
pub struct DialogMenuState {
    /// The menu base sub-object (offset 0).
    pub menu: MenuState,
    /// Bytes the destructor never touches (offsets
    /// 0x24..0x12c); the list-box member sits at offset 0x40
    /// and only its address is handed to its teardown.
    pub reserved_0x24: [u8; 0x108],
    /// Resource pointer (offset 0x12c); destroyed and the
    /// slot cleared only when the gate word read through
    /// the global dialog menu pointer is non-zero.
    pub resource_0x12c: *mut u8,
}

impl DialogMenuState {
    /// An empty dialog menu.
    pub const fn new() -> Self {
        Self {
            menu: MenuState::new(),
            reserved_0x24: [0; 0x108],
            resource_0x12c: ptr::null_mut(),
        }
    }
}

/// The teardown entries the dialog menu body uses.
pub struct DialogMenuTeardownHooks {
    /// The menu base entries, used for the chained base body.
    pub base: MenuTeardownHooks,
    /// Resource destroy entry.
    pub resource_destroy: ResourceDestroyFn,
    /// Global dialog controller destroy entry.
    pub controller_destroy: DialogControllerDestroyFn,
    /// Embedded list-box member teardown entry.
    pub list_box_destroy: ListBoxDestroyFn,
}

/// Teardown for a dialog menu. The caller guarantees the
/// global dialog menu pointer is valid to read at offset
/// 0x12c, exactly as the original body assumes:
///
/// 1. The own table word is stored at offset 0.
/// 2. The global dialog menu pointer is loaded and the
///    global open byte is cleared.
/// 3. When the word at offset 0x12c of the globally pointed
///    object is non-zero, the resource destroy entry runs
///    on this menu's resource member and the member slot is
///    cleared.
/// 4. The global dialog controller destroy entry runs.
/// 5. The global current-menu slot is cleared.
/// 6. The list-box member teardown runs on the menu plus
///    0x40.
/// 7. The menu base body runs on the object as a tail call.
pub fn destroy_dialog_menu(
    state: &mut DialogMenuState,
    hooks: &DialogMenuTeardownHooks,
    globals: &mut MenuGlobalState,
    context: &mut MenuBaseContext<'_>,
) {
    let owner = state as *mut DialogMenuState as *mut u8;
    state.menu.vtable = DIALOG_MENU_TABLE_WORD;
    let current = globals.dialog_current_menu;
    globals.dialog_open_flag = 0;
    // The gate word sits at offset 0x12c of the object the
    // global slot points at — not of this menu.
    let gate_word =
        unsafe { ptr::read_unaligned(current.add(0x12c) as *const u32) };
    if gate_word != 0 {
        let resource = state.resource_0x12c;
        (hooks.resource_destroy)(resource);
        state.resource_0x12c = ptr::null_mut();
    }
    (hooks.controller_destroy)();
    globals.dialog_current_menu = ptr::null_mut();
    // The list-box member sits at offset 0x40 of the menu.
    let member = unsafe { owner.add(0x40) };
    (hooks.list_box_destroy)(member);
    destroy_menu(&mut state.menu, &hooks.base, context);
}

#[cfg(test)]
mod menu_dtor_tests {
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
    /// Scripted results for the manager object lookup entry,
    /// consumed in call order, stored as addresses.
    static LOOKUP_SCRIPT: Mutex<Vec<usize>> = Mutex::new(Vec::new());
    /// Scripted results for the manager object query entry,
    /// consumed in call order.
    static QUERY_SCRIPT: Mutex<Vec<u32>> = Mutex::new(Vec::new());

    fn reset_events() {
        EVENTS.lock().unwrap().clear();
        LOOKUP_SCRIPT.lock().unwrap().clear();
        QUERY_SCRIPT.lock().unwrap().clear();
        *ACTIVE_RESULT.lock().unwrap() = 1;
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

    fn recording_tile_object_release(object: *mut u8, flag: u32) {
        log(format!("tile_release:{}:{flag}", object as usize));
    }

    fn recording_registry_store(
        registry: usize,
        index: u32,
        local: &mut *mut u8,
    ) {
        log(format!(
            "registry:{registry:x}:{index}:{}",
            *local as usize
        ));
    }

    fn recording_referenced_object_delete(object: *mut u8, flag: u32) {
        log(format!("ref_delete:{}:{flag}", object as usize));
    }

    fn recording_list_node_destroy(value: *mut u8) {
        log(format!("node_destroy:{}", value as usize));
    }

    fn recording_memory_free(block: *mut u8) {
        log(format!("free:{}", block as usize));
    }

    fn recording_member_list_teardown(member: *mut u8) {
        log(format!("list_teardown:{}", member as usize));
    }

    fn recording_menu_manager_active() -> u32 {
        log("active".to_string());
        *ACTIVE_RESULT.lock().unwrap()
    }

    fn recording_manager_object_lookup(
        manager: *mut u8,
        key: u32,
        zero: u32,
    ) -> *mut u8 {
        log(format!(
            "lookup:{}:{key}:{zero}",
            manager as usize
        ));
        let mut script = LOOKUP_SCRIPT.lock().unwrap();
        if script.is_empty() {
            ptr::null_mut()
        } else {
            script.remove(0) as *mut u8
        }
    }

    fn recording_manager_object_query(object: *mut u8) -> u32 {
        log(format!("query:{}", object as usize));
        let mut script = QUERY_SCRIPT.lock().unwrap();
        if script.is_empty() {
            0
        } else {
            script.remove(0)
        }
    }

    fn base_hooks() -> MenuTeardownHooks {
        MenuTeardownHooks {
            tile_object_release: recording_tile_object_release,
            registry_store: recording_registry_store,
            referenced_object_delete: recording_referenced_object_delete,
            list_node_destroy: recording_list_node_destroy,
            memory_free: recording_memory_free,
            member_list_teardown: recording_member_list_teardown,
            menu_manager_active: recording_menu_manager_active,
            manager_object_lookup: recording_manager_object_lookup,
            manager_object_query: recording_manager_object_query,
        }
    }

    /// A list-box recording entry that also reads the owner
    /// table word through the member offset, proving which
    /// word was stored before the call.
    macro_rules! list_box_recorder {
        ($name:ident, $offset:expr) => {
            fn $name(member: *mut u8) {
                let owner = unsafe { member.sub($offset) };
                let word = unsafe { *(owner as *const usize) };
                log(format!(
                    "list_box:{}:vtable={word:x}",
                    member as usize
                ));
            }
        };
    }

    list_box_recorder!(recording_list_box_58, 0x58);
    list_box_recorder!(recording_list_box_3c, 0x3c);
    list_box_recorder!(recording_list_box_5c, 0x5c);
    list_box_recorder!(recording_list_box_68, 0x68);
    list_box_recorder!(recording_list_box_40, 0x40);

    fn recording_fade_release(object: *mut u8, id: u32) {
        log(format!("fade:{}:{id}", object as usize));
    }

    fn recording_credits_tile_release(object: *mut u8) {
        log(format!("credits_tile:{}", object as usize));
    }

    fn recording_decrement(counter: &mut u32) -> u32 {
        log(format!("dec:{}", counter as *mut u32 as usize));
        *counter = counter.wrapping_sub(1);
        *counter
    }

    fn recording_deleting_call(object: *mut u8) {
        log(format!("deleting:{}", object as usize));
    }

    fn recording_resource_destroy(resource: *mut u8) {
        log(format!("resource:{}", resource as usize));
    }

    fn recording_controller_destroy() {
        log("controller".to_string());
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

    fn base_context<'a>(
        flag_bytes: &'a mut [u8],
        registry_size: u16,
        manager_object: *mut u8,
    ) -> MenuBaseContext<'a> {
        MenuBaseContext {
            menu_flag_bytes: flag_bytes,
            registry_size,
            manager_object,
        }
    }

    #[test]
    fn menu_base_full_path_order_and_flag_word() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        *ACTIVE_RESULT.lock().unwrap() = 0;
        // A fake manager lookup target with room for the flag
        // word at offset 0x1b92.
        let mut target = vec![0u8; 0x2000];
        let target_ptr = target.as_mut_ptr();
        LOOKUP_SCRIPT
            .lock()
            .unwrap()
            .extend([target_ptr as usize, target_ptr as usize]);
        QUERY_SCRIPT.lock().unwrap().extend([1]);
        // A fake referenced object whose field at offset 0x3c
        // starts non-zero.
        let mut referenced = vec![0u32; 32];
        referenced[0x3c / 4] = 0xdead;
        let referenced_ptr = referenced.as_mut_ptr() as *mut u8;
        // A second list node chained behind the embedded
        // head.
        let mut node2 = Box::new(MenuListNode {
            value_0x00: fake(0xb000),
            next_0x04: ptr::null_mut(),
        });
        let node2_ptr = &mut *node2 as *mut MenuListNode;
        let mut state = MenuState::new();
        state.menu_id_0x20 = 1030;
        state.tile_object_0x14 = fake(0xa000);
        state.referenced_object_0x04 = referenced_ptr;
        state.list_active_flag_0x1d = 1;
        state.list_head_0x08.value_0x00 = fake(0xc000);
        state.list_head_0x08.next_0x04 = node2_ptr;
        let owner = &state as *const MenuState as usize;
        let mut flags = vec![0xAAu8; 2048];
        let mut context =
            base_context(&mut flags, 60, fake(0xd000));
        destroy_menu(&mut state, &base_hooks(), &mut context);
        assert_eq!(state.vtable, MENU_TABLE_WORD);
        // Only the byte at the identifier index is cleared.
        assert_eq!(flags[1030], 0);
        assert_eq!(flags[1029], 0xAA);
        assert_eq!(flags[1031], 0xAA);
        // The referenced object's field was cleared and its
        // slot was cleared.
        assert_eq!(referenced[0x3c / 4], 0);
        assert!(state.referenced_object_0x04.is_null());
        // The flag word on the second lookup result was
        // OR-ed with eight.
        let word = unsafe {
            ptr::read_unaligned(target_ptr.add(0x1b92) as *const u16)
        };
        assert_eq!(word, 0x8);
        assert_eq!(
            events(),
            vec![
                "tile_release:40960:1".to_string(),
                format!(
                    "registry:{:x}:29:0",
                    MENU_REGISTRY_ADDRESS
                ),
                format!("ref_delete:{}:1", referenced_ptr as usize),
                "node_destroy:49152".to_string(),
                "free:49152".to_string(),
                "node_destroy:45056".to_string(),
                "free:45056".to_string(),
                format!("list_teardown:{}", owner + 0x08),
                "active".to_string(),
                "lookup:53248:14:0".to_string(),
                format!("query:{}", target_ptr as usize),
                "lookup:53248:14:0".to_string(),
                format!("list_teardown:{}", owner + 0x08),
            ]
        );
    }

    #[test]
    fn menu_base_out_of_range_id_and_active_manager() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = MenuState::new();
        state.menu_id_0x20 = 1061;
        let owner = &state as *const MenuState as usize;
        let mut flags = vec![0xAAu8; 2048];
        let mut context =
            base_context(&mut flags, 60, fake(0xd000));
        destroy_menu(&mut state, &base_hooks(), &mut context);
        // 1061 minus 1001 is 60: above the flag range and not
        // below the registry size of 60, so neither store
        // runs. The manager is active, so no lookup runs.
        assert_eq!(flags[1061], 0xAA);
        assert_eq!(
            events(),
            vec![
                format!("list_teardown:{}", owner + 0x08),
                "active".to_string(),
                format!("list_teardown:{}", owner + 0x08),
            ]
        );
    }

    #[test]
    fn menu_base_id_below_range_and_failed_query() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        *ACTIVE_RESULT.lock().unwrap() = 0;
        let mut target = vec![0u8; 0x2000];
        let target_ptr = target.as_mut_ptr();
        LOOKUP_SCRIPT
            .lock()
            .unwrap()
            .extend([target_ptr as usize]);
        QUERY_SCRIPT.lock().unwrap().extend([0]);
        let mut state = MenuState::new();
        state.menu_id_0x20 = 1000;
        state.list_active_flag_0x1d = 1;
        let owner = &state as *const MenuState as usize;
        let mut flags = vec![0xAAu8; 2048];
        let mut context =
            base_context(&mut flags, 60, fake(0xd000));
        destroy_menu(&mut state, &base_hooks(), &mut context);
        // 1000 minus 1001 wraps above the flag range and is
        // negative for the registry, so neither store runs.
        assert_eq!(flags[1000], 0xAA);
        // The list walk runs but the head value is null, so
        // nothing is destroyed or freed.
        // The query failed, so the lookup ran once only and
        // the flag word was not written.
        let word = unsafe {
            ptr::read_unaligned(target_ptr.add(0x1b92) as *const u16)
        };
        assert_eq!(word, 0);
        assert_eq!(
            events(),
            vec![
                format!("list_teardown:{}", owner + 0x08),
                "active".to_string(),
                "lookup:53248:14:0".to_string(),
                format!("query:{}", target_ptr as usize),
                format!("list_teardown:{}", owner + 0x08),
            ]
        );
    }

    #[test]
    fn menu_base_registry_boundary_id_1060() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = MenuState::new();
        state.menu_id_0x20 = 1060;
        let mut flags = vec![0xAAu8; 2048];
        let mut context =
            base_context(&mut flags, 61, fake(0xd000));
        destroy_menu(&mut state, &base_hooks(), &mut context);
        // 1060 is the last in-range identifier: its flag byte
        // clears and index 59 is stored when the size is 61.
        assert_eq!(flags[1060], 0);
        assert!(events().iter().any(|e| e
            == &format!("registry:{:x}:59:0", MENU_REGISTRY_ADDRESS)));
    }

    #[test]
    fn char_gen_menu_clears_global_then_list_box_then_base() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = CharGenMenuState::new();
        let owner = &state as *const CharGenMenuState as usize;
        let mut globals = MenuGlobalState::new();
        globals.char_gen_current_menu = fake(0x1111);
        let mut flags = vec![0xAAu8; 2048];
        let mut context = base_context(&mut flags, 0, fake(0xd000));
        let hooks = CharGenMenuTeardownHooks {
            base: base_hooks(),
            list_box_destroy: recording_list_box_58,
        };
        destroy_char_gen_menu(
            &mut state, &hooks, &mut globals, &mut context,
        );
        assert!(globals.char_gen_current_menu.is_null());
        let ev = events();
        assert_eq!(
            ev[0],
            format!(
                "list_box:{}:vtable={:x}",
                owner + 0x58,
                CHAR_GEN_MENU_TABLE_WORD
            )
        );
        // The chained base body restores the base table word
        // and tears the member list down twice.
        assert_eq!(state.menu.vtable, MENU_TABLE_WORD);
        assert_eq!(
            ev.iter()
                .filter(|e| e.starts_with("list_teardown"))
                .count(),
            2
        );
    }

    #[test]
    fn char_gen_menu_global_already_null_stays_null() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = CharGenMenuState::new();
        let mut globals = MenuGlobalState::new();
        let mut flags = vec![0xAAu8; 2048];
        let mut context = base_context(&mut flags, 0, fake(0xd000));
        let hooks = CharGenMenuTeardownHooks {
            base: base_hooks(),
            list_box_destroy: recording_list_box_58,
        };
        destroy_char_gen_menu(
            &mut state, &hooks, &mut globals, &mut context,
        );
        assert!(globals.char_gen_current_menu.is_null());
        assert!(events()
            .iter()
            .any(|e| e.starts_with("list_box")));
    }

    #[test]
    fn char_gen_menu_list_box_precedes_base_teardown() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = CharGenMenuState::new();
        let mut globals = MenuGlobalState::new();
        let mut flags = vec![0xAAu8; 2048];
        let mut context = base_context(&mut flags, 0, fake(0xd000));
        let hooks = CharGenMenuTeardownHooks {
            base: base_hooks(),
            list_box_destroy: recording_list_box_58,
        };
        destroy_char_gen_menu(
            &mut state, &hooks, &mut globals, &mut context,
        );
        let ev = events();
        let list_box_at = ev
            .iter()
            .position(|e| e.starts_with("list_box"))
            .unwrap();
        let teardown_at = ev
            .iter()
            .position(|e| e.starts_with("list_teardown"))
            .unwrap();
        assert!(list_box_at < teardown_at);
    }

    #[test]
    fn message_menu_pending_source_sets_all_globals() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = MessageMenuState::new();
        let owner = &state as *const MessageMenuState as usize;
        let mut globals = MenuGlobalState::new();
        globals.message_current_menu = fake(0x2222);
        globals.message_pending_source_flag = 1;
        let mut flags = vec![0xAAu8; 2048];
        let mut context = base_context(&mut flags, 0, fake(0xd000));
        let hooks = MessageMenuTeardownHooks {
            base: base_hooks(),
            list_box_destroy: recording_list_box_3c,
        };
        destroy_message_menu(
            &mut state, &hooks, &mut globals, &mut context,
        );
        assert_eq!(globals.message_box_shown_flag, 1);
        assert!(globals.message_current_menu.is_null());
        assert_eq!(globals.message_pending_flag, 1);
        let ev = events();
        assert_eq!(
            ev[0],
            format!(
                "list_box:{}:vtable={:x}",
                owner + 0x3c,
                MESSAGE_MENU_TABLE_WORD
            )
        );
        assert_eq!(state.menu.vtable, MENU_TABLE_WORD);
    }

    #[test]
    fn message_menu_clear_source_leaves_pending_byte() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = MessageMenuState::new();
        let mut globals = MenuGlobalState::new();
        globals.message_current_menu = fake(0x2222);
        globals.message_pending_source_flag = 0;
        globals.message_pending_flag = 0xee;
        let mut flags = vec![0xAAu8; 2048];
        let mut context = base_context(&mut flags, 0, fake(0xd000));
        let hooks = MessageMenuTeardownHooks {
            base: base_hooks(),
            list_box_destroy: recording_list_box_3c,
        };
        destroy_message_menu(
            &mut state, &hooks, &mut globals, &mut context,
        );
        // The shown byte and the slot still change; only the
        // pending byte is gated.
        assert_eq!(globals.message_box_shown_flag, 1);
        assert!(globals.message_current_menu.is_null());
        assert_eq!(globals.message_pending_flag, 0xee);
    }

    #[test]
    fn message_menu_list_box_precedes_base_teardown() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = MessageMenuState::new();
        let mut globals = MenuGlobalState::new();
        let mut flags = vec![0xAAu8; 2048];
        let mut context = base_context(&mut flags, 0, fake(0xd000));
        let hooks = MessageMenuTeardownHooks {
            base: base_hooks(),
            list_box_destroy: recording_list_box_3c,
        };
        destroy_message_menu(
            &mut state, &hooks, &mut globals, &mut context,
        );
        let ev = events();
        let list_box_at = ev
            .iter()
            .position(|e| e.starts_with("list_box"))
            .unwrap();
        let teardown_at = ev
            .iter()
            .position(|e| e.starts_with("list_teardown"))
            .unwrap();
        assert!(list_box_at < teardown_at);
        assert_eq!(
            ev.iter()
                .filter(|e| e.starts_with("list_teardown"))
                .count(),
            2
        );
    }

    #[test]
    fn repair_menu_fade_then_global_then_list_box_then_base() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = RepairMenuState::new();
        state.fade_control_0x48 = fake(0x3333);
        let owner = &state as *const RepairMenuState as usize;
        let mut globals = MenuGlobalState::new();
        globals.repair_current_menu = fake(0x4444);
        let mut flags = vec![0xAAu8; 2048];
        let mut context = base_context(&mut flags, 0, fake(0xd000));
        let hooks = RepairMenuTeardownHooks {
            base: base_hooks(),
            fade_release: recording_fade_release,
            list_box_destroy: recording_list_box_5c,
        };
        destroy_repair_menu(
            &mut state, &hooks, &mut globals, &mut context,
        );
        assert!(globals.repair_current_menu.is_null());
        // The fade control slot is never written.
        assert_eq!(state.fade_control_0x48, fake(0x3333));
        let ev = events();
        assert_eq!(
            ev[0],
            format!("fade:13107:{}", REPAIR_FADE_RELEASE_ID)
        );
        assert_eq!(
            ev[1],
            format!(
                "list_box:{}:vtable={:x}",
                owner + 0x5c,
                REPAIR_MENU_TABLE_WORD
            )
        );
        assert_eq!(state.menu.vtable, MENU_TABLE_WORD);
    }

    #[test]
    fn repair_menu_null_fade_control_still_releases() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = RepairMenuState::new();
        let mut globals = MenuGlobalState::new();
        let mut flags = vec![0xAAu8; 2048];
        let mut context = base_context(&mut flags, 0, fake(0xd000));
        let hooks = RepairMenuTeardownHooks {
            base: base_hooks(),
            fade_release: recording_fade_release,
            list_box_destroy: recording_list_box_5c,
        };
        destroy_repair_menu(
            &mut state, &hooks, &mut globals, &mut context,
        );
        // The fade release is ungated: it receives null.
        assert_eq!(
            events()[0],
            format!("fade:0:{}", REPAIR_FADE_RELEASE_ID)
        );
    }

    #[test]
    fn repair_menu_list_box_precedes_base_teardown() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = RepairMenuState::new();
        let mut globals = MenuGlobalState::new();
        let mut flags = vec![0xAAu8; 2048];
        let mut context = base_context(&mut flags, 0, fake(0xd000));
        let hooks = RepairMenuTeardownHooks {
            base: base_hooks(),
            fade_release: recording_fade_release,
            list_box_destroy: recording_list_box_5c,
        };
        destroy_repair_menu(
            &mut state, &hooks, &mut globals, &mut context,
        );
        let ev = events();
        let fade_at = ev
            .iter()
            .position(|e| e.starts_with("fade"))
            .unwrap();
        let list_box_at = ev
            .iter()
            .position(|e| e.starts_with("list_box"))
            .unwrap();
        let teardown_at = ev
            .iter()
            .position(|e| e.starts_with("list_teardown"))
            .unwrap();
        assert!(fade_at < list_box_at);
        assert!(list_box_at < teardown_at);
    }

    #[test]
    fn repair_services_menu_clears_global_then_list_box_then_base() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = RepairServicesMenuState::new();
        let owner = &state as *const RepairServicesMenuState as usize;
        let mut globals = MenuGlobalState::new();
        globals.repair_services_current_menu = fake(0x5555);
        let mut flags = vec![0xAAu8; 2048];
        let mut context = base_context(&mut flags, 0, fake(0xd000));
        let hooks = RepairServicesMenuTeardownHooks {
            base: base_hooks(),
            list_box_destroy: recording_list_box_68,
        };
        destroy_repair_services_menu(
            &mut state, &hooks, &mut globals, &mut context,
        );
        assert!(globals.repair_services_current_menu.is_null());
        let ev = events();
        assert_eq!(
            ev[0],
            format!(
                "list_box:{}:vtable={:x}",
                owner + 0x68,
                REPAIR_SERVICES_MENU_TABLE_WORD
            )
        );
        assert_eq!(state.menu.vtable, MENU_TABLE_WORD);
    }

    #[test]
    fn repair_services_menu_global_already_null_stays_null() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = RepairServicesMenuState::new();
        let mut globals = MenuGlobalState::new();
        let mut flags = vec![0xAAu8; 2048];
        let mut context = base_context(&mut flags, 0, fake(0xd000));
        let hooks = RepairServicesMenuTeardownHooks {
            base: base_hooks(),
            list_box_destroy: recording_list_box_68,
        };
        destroy_repair_services_menu(
            &mut state, &hooks, &mut globals, &mut context,
        );
        assert!(globals.repair_services_current_menu.is_null());
        assert!(events()
            .iter()
            .any(|e| e.starts_with("list_box")));
    }

    #[test]
    fn repair_services_menu_list_box_precedes_base_teardown() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = RepairServicesMenuState::new();
        let mut globals = MenuGlobalState::new();
        let mut flags = vec![0xAAu8; 2048];
        let mut context = base_context(&mut flags, 0, fake(0xd000));
        let hooks = RepairServicesMenuTeardownHooks {
            base: base_hooks(),
            list_box_destroy: recording_list_box_68,
        };
        destroy_repair_services_menu(
            &mut state, &hooks, &mut globals, &mut context,
        );
        let ev = events();
        let list_box_at = ev
            .iter()
            .position(|e| e.starts_with("list_box"))
            .unwrap();
        let teardown_at = ev
            .iter()
            .position(|e| e.starts_with("list_teardown"))
            .unwrap();
        assert!(list_box_at < teardown_at);
        assert_eq!(
            ev.iter()
                .filter(|e| e.starts_with("list_teardown"))
                .count(),
            2
        );
    }

    #[test]
    fn credits_menu_releases_tile_and_counted_member() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut member = counted(1);
        let member_ptr = &mut *member as *mut FakeCounted as *mut u8;
        let mut state = CreditsMenuState::new();
        state.referenced_object_0x2c = member_ptr;
        let mut globals = MenuGlobalState::new();
        globals.credits_tile_object = fake(0x6666);
        let mut flags = vec![0xAAu8; 2048];
        let mut context = base_context(&mut flags, 0, fake(0xd000));
        let hooks = CreditsMenuTeardownHooks {
            base: base_hooks(),
            tile_release: recording_credits_tile_release,
            decrement: recording_decrement,
            deleting_call: recording_deleting_call,
        };
        destroy_credits_menu(
            &mut state, &hooks, &mut globals, &mut context,
        );
        assert_eq!(member.ref_count, 0);
        // The member slot is never written.
        assert_eq!(state.referenced_object_0x2c, member_ptr);
        let ev = events();
        assert_eq!(ev[0], "credits_tile:26214");
        assert_eq!(
            ev[1],
            format!("dec:{}", member_ptr as usize + 4)
        );
        assert_eq!(
            ev[2],
            format!("deleting:{}", member_ptr as usize)
        );
        assert_eq!(state.menu.vtable, MENU_TABLE_WORD);
    }

    #[test]
    fn credits_menu_null_tile_and_null_member_skip_both() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = CreditsMenuState::new();
        let mut globals = MenuGlobalState::new();
        let mut flags = vec![0xAAu8; 2048];
        let mut context = base_context(&mut flags, 0, fake(0xd000));
        let hooks = CreditsMenuTeardownHooks {
            base: base_hooks(),
            tile_release: recording_credits_tile_release,
            decrement: recording_decrement,
            deleting_call: recording_deleting_call,
        };
        destroy_credits_menu(
            &mut state, &hooks, &mut globals, &mut context,
        );
        let ev = events();
        assert!(!ev.iter().any(|e| e.starts_with("credits_tile")));
        assert!(!ev.iter().any(|e| e.starts_with("dec:")));
        // The base chain still runs.
        assert_eq!(
            ev.iter()
                .filter(|e| e.starts_with("list_teardown"))
                .count(),
            2
        );
    }

    #[test]
    fn credits_menu_surviving_count_skips_deleting_call() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut member = counted(2);
        let member_ptr = &mut *member as *mut FakeCounted as *mut u8;
        let mut state = CreditsMenuState::new();
        state.referenced_object_0x2c = member_ptr;
        let mut globals = MenuGlobalState::new();
        globals.credits_tile_object = fake(0x6666);
        let mut flags = vec![0xAAu8; 2048];
        let mut context = base_context(&mut flags, 0, fake(0xd000));
        let hooks = CreditsMenuTeardownHooks {
            base: base_hooks(),
            tile_release: recording_credits_tile_release,
            decrement: recording_decrement,
            deleting_call: recording_deleting_call,
        };
        destroy_credits_menu(
            &mut state, &hooks, &mut globals, &mut context,
        );
        assert_eq!(member.ref_count, 1);
        let ev = events();
        assert!(ev.iter().any(|e| e.starts_with("dec:")));
        assert!(!ev.iter().any(|e| e.starts_with("deleting")));
    }

    /// Builds a fake global dialog target object whose gate
    /// word at offset 0x12c holds `gate`.
    fn dialog_target(gate: u32) -> (Vec<u8>, *mut u8) {
        let mut buffer = vec![0u8; 0x130];
        let pointer = buffer.as_mut_ptr();
        unsafe {
            ptr::write_unaligned(pointer.add(0x12c) as *mut u32, gate);
        }
        (buffer, pointer)
    }

    #[test]
    fn dialog_menu_gate_open_destroys_resource_in_order() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let (_target_buffer, target_ptr) = dialog_target(7);
        let mut state = DialogMenuState::new();
        state.resource_0x12c = fake(0x7777);
        let owner = &state as *const DialogMenuState as usize;
        let mut globals = MenuGlobalState::new();
        globals.dialog_current_menu = target_ptr;
        globals.dialog_open_flag = 1;
        let mut flags = vec![0xAAu8; 2048];
        let mut context = base_context(&mut flags, 0, fake(0xd000));
        let hooks = DialogMenuTeardownHooks {
            base: base_hooks(),
            resource_destroy: recording_resource_destroy,
            controller_destroy: recording_controller_destroy,
            list_box_destroy: recording_list_box_40,
        };
        destroy_dialog_menu(
            &mut state, &hooks, &mut globals, &mut context,
        );
        assert_eq!(globals.dialog_open_flag, 0);
        assert!(globals.dialog_current_menu.is_null());
        assert!(state.resource_0x12c.is_null());
        let ev = events();
        assert_eq!(ev[0], "resource:30583");
        assert_eq!(ev[1], "controller");
        assert_eq!(
            ev[2],
            format!(
                "list_box:{}:vtable={:x}",
                owner + 0x40,
                DIALOG_MENU_TABLE_WORD
            )
        );
        assert_eq!(state.menu.vtable, MENU_TABLE_WORD);
    }

    #[test]
    fn dialog_menu_gate_closed_keeps_resource() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let (_target_buffer, target_ptr) = dialog_target(0);
        let mut state = DialogMenuState::new();
        state.resource_0x12c = fake(0x7777);
        let mut globals = MenuGlobalState::new();
        globals.dialog_current_menu = target_ptr;
        globals.dialog_open_flag = 1;
        let mut flags = vec![0xAAu8; 2048];
        let mut context = base_context(&mut flags, 0, fake(0xd000));
        let hooks = DialogMenuTeardownHooks {
            base: base_hooks(),
            resource_destroy: recording_resource_destroy,
            controller_destroy: recording_controller_destroy,
            list_box_destroy: recording_list_box_40,
        };
        destroy_dialog_menu(
            &mut state, &hooks, &mut globals, &mut context,
        );
        // No resource destroy and the slot keeps its value,
        // but the flag byte, the controller, the global slot
        // and the chain all still run.
        assert_eq!(state.resource_0x12c, fake(0x7777));
        assert_eq!(globals.dialog_open_flag, 0);
        assert!(globals.dialog_current_menu.is_null());
        let ev = events();
        assert!(!ev.iter().any(|e| e.starts_with("resource")));
        assert_eq!(ev[0], "controller");
        assert!(ev.iter().any(|e| e.starts_with("list_box")));
    }

    #[test]
    fn dialog_menu_gate_reads_global_object_not_this_menu() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        // The global target's gate word is zero while this
        // menu's own resource slot is non-null and a non-zero
        // word sits at the same offset of an unrelated
        // buffer: the gate follows the global pointer only.
        let (_target_buffer, target_ptr) = dialog_target(0);
        let mut state = DialogMenuState::new();
        state.resource_0x12c = fake(0x7777);
        let mut globals = MenuGlobalState::new();
        globals.dialog_current_menu = target_ptr;
        let mut flags = vec![0xAAu8; 2048];
        let mut context = base_context(&mut flags, 0, fake(0xd000));
        let hooks = DialogMenuTeardownHooks {
            base: base_hooks(),
            resource_destroy: recording_resource_destroy,
            controller_destroy: recording_controller_destroy,
            list_box_destroy: recording_list_box_40,
        };
        destroy_dialog_menu(
            &mut state, &hooks, &mut globals, &mut context,
        );
        assert!(!events()
            .iter()
            .any(|e| e.starts_with("resource")));
        // And with the global gate open, the resource is
        // destroyed even though it is this menu's member.
        reset_events();
        let (_target2_buffer, target2_ptr) = dialog_target(1);
        let mut state = DialogMenuState::new();
        state.resource_0x12c = fake(0x7777);
        let mut globals = MenuGlobalState::new();
        globals.dialog_current_menu = target2_ptr;
        let mut flags = vec![0xAAu8; 2048];
        let mut context = base_context(&mut flags, 0, fake(0xd000));
        let hooks = DialogMenuTeardownHooks {
            base: base_hooks(),
            resource_destroy: recording_resource_destroy,
            controller_destroy: recording_controller_destroy,
            list_box_destroy: recording_list_box_40,
        };
        destroy_dialog_menu(
            &mut state, &hooks, &mut globals, &mut context,
        );
        assert!(events()
            .iter()
            .any(|e| e == "resource:30583"));
    }
}
