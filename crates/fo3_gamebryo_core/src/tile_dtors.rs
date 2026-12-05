//! Tile family destructor cores.
//!
//! The user-interface tile classes share a flag word at offset 0x30
//! whose bits steer their teardown: bit 13 suppresses the unlink
//! step, bit 10 requests an extra set erase, bit 11 arms a global
//! counter decrement, and bit 17 (tile 3D only) requests a buffer
//! release. The plain tile body runs under a global critical
//! section, releases its parent through a checked reference
//! release, frees its byte buffer, tears down its string-array
//! member and finishes with a member-list teardown; it never calls
//! a base destructor. The text and 3D tiles run their own first
//! steps and then tail-call the plain tile body. The menu tile is
//! not built on the plain tile body: it retires its menu member
//! and tail-calls a different base teardown. The tile extra body
//! resolves a value through its owner's chain head, stores the
//! result on the owner, releases the owner's previous extra
//! through a checked reference release, and tail-calls its own
//! base teardown.

use std::ptr;

/// Own class table word of the plain tile, stored by its body
/// before any other effect.
pub const TILE_TABLE_WORD: usize = 0xdd94ec;

/// Table word stored into the string-array member at offset 0x10
/// by the plain tile body before that member is torn down.
pub const TILE_STRING_ARRAY_TABLE_WORD: usize = 0xdd8ff8;

/// Own class table word of the tile text class.
pub const TILE_TEXT_TABLE_WORD: usize = 0xeaa254;

/// Own class table word of the tile 3D class.
pub const TILE_3D_TABLE_WORD: usize = 0xeaa284;

/// Own class table word of the tile menu class.
pub const TILE_MENU_TABLE_WORD: usize = 0xdd951c;

/// Own class table word of the tile extra class.
pub const TILE_EXTRA_TABLE_WORD: usize = 0xea9614;

/// Address of the global critical section the plain tile body
/// enters on entry and leaves before its checked release step.
pub const TILE_GLOBAL_LOCK_ADDRESS: usize = 0x1179690;

/// Address of the first set object the plain tile body erases
/// from when flag bit 10 is set.
pub const TILE_FIRST_SET_ADDRESS: usize = 0x1179678;

/// Address of the second set object the plain tile body always
/// erases from; a non-zero result can arm the counter decrement.
pub const TILE_SECOND_SET_ADDRESS: usize = 0x1179684;

/// Argument handed to the log entry when flag bit 13 is clear.
pub const TILE_FLAG_LOG_ARGUMENT: usize = 0xeaa128;

/// Base address of the per-menu flag byte array the menu tile
/// body indexes with the menu identifier itself.
pub const TILE_MENU_FLAG_ARRAY_BASE: usize = 0x11793db;

/// Signature of the critical-section entries. Each receives the
/// address of the global lock object.
pub type CriticalSectionFn = fn(usize);

/// Signature of the registry unlink entry the plain tile body
/// calls first inside the critical section. It receives the tile.
pub type TileRegistryUnlinkFn = fn(*mut u8);

/// Signature of the log entry called when flag bit 13 is clear.
/// It receives one pointer-sized argument.
pub type TileFlagLogFn = fn(usize);

/// Signature of the unlink entry shared by the whole tile
/// family, called when flag bit 13 is clear. It receives the
/// tile.
pub type TileUnlinkFn = fn(*mut u8);

/// Signature of the set-erase entry. It receives the address of
/// the set object and a caller local whose contents it may set,
/// and returns a status word.
pub type TileSetEraseFn = fn(usize, &mut *mut u8) -> u32;

/// Signature of the parent-detach entry. It receives the parent
/// pointer loaded from offset 0x2c, with no null gate.
pub type TileParentDetachFn = fn(*mut u8);

/// Signature of the interlocked decrement entry. It receives
/// the counter word and returns its value after the decrement.
pub type InterlockedDecrementFn = fn(&mut u32) -> u32;

/// Signature of the deleting entry run on a reference-counted
/// object whose count has reached zero (the second word of the
/// object's table). It receives the object pointer.
pub type RefObjectDeletingCallFn = fn(*mut u8);

/// Signature of the memory manager's block release entry.
pub type MemoryManagerFreeFn = fn(*mut u8);

/// Signature of the string-array member's release entry, read
/// from the member's table. It receives the member sub-object
/// (tile plus 0x10) and the member's data pointer.
pub type TileStringArrayFreeFn = fn(*mut u8, *mut u8);

/// Signature of the member-list teardown entry. It receives the
/// tile plus 0x04.
pub type TileMemberListTeardownFn = fn(*mut u8);

/// Signature of the buffer release entry the tile 3D body calls
/// when flag bit 17 is set. It receives the buffer member.
pub type TileBufferReleaseFn = fn(*mut u8);

/// Signature of a base teardown tail-called with the object.
pub type TileBaseDestroyFn = fn(*mut u8);

/// Signature of the menu identifier entry, read from the menu's
/// table at offset 0x34. It receives the menu and returns its
/// identifier.
pub type MenuGetIdFn = fn(*mut u8) -> u32;

/// Signature of the menu unregister entry. It receives the
/// second identifier value and a zero word.
pub type MenuUnregisterFn = fn(u32, u32);

/// Signature of the menu reset entry. It receives the menu and
/// two zero words.
pub type MenuResetFn = fn(*mut u8, u32, u32);

/// Signature of the menu's scalar deleting entry (the first
/// word of its table). It receives the menu and the deleting
/// flag, fixed at one.
pub type MenuScalarDeleteFn = fn(*mut u8, u32);

/// Signature of the resolve entry the tile extra body calls. It
/// receives one pointer loaded through the extra's chain head
/// and returns the value stored onto the owner.
pub type TileExtraResolveFn = fn(*mut u8) -> u32;

/// Runs the checked reference release on one loaded slot value:
/// a null value is skipped entirely; otherwise the count word
/// at byte offset 4 of the object is decremented, and when the
/// decrement reaches zero the object's deleting entry runs.
/// The slot itself is the caller's concern — this helper never
/// writes it.
fn checked_ref_release(
    object: *mut u8,
    decrement: InterlockedDecrementFn,
    deleting_call: RefObjectDeletingCallFn,
) {
    if object.is_null() {
        return;
    }
    // The caller guarantees the object carries its count word
    // at byte offset 4, as every reference-counted object in
    // this family does.
    let count_word = unsafe { &mut *(object.add(4) as *mut u32) };
    if decrement(count_word) == 0 {
        deleting_call(object);
    }
}

/// The teardown entries the plain tile body uses. The text and
/// 3D bodies reuse the same set for their chained call.
pub struct TileTeardownHooks {
    /// Enters the global critical section.
    pub enter_critical_section: CriticalSectionFn,
    /// Leaves the global critical section.
    pub leave_critical_section: CriticalSectionFn,
    /// Unlinks the tile from its registry.
    pub registry_unlink: TileRegistryUnlinkFn,
    /// Logs the missing-flag condition.
    pub flag_log: TileFlagLogFn,
    /// Unlinks the tile when flag bit 13 is clear.
    pub unlink: TileUnlinkFn,
    /// Erases the caller local from a set object.
    pub set_erase: TileSetEraseFn,
    /// Detaches the parent pointer.
    pub parent_detach: TileParentDetachFn,
    /// Interlocked decrement used by the checked release.
    pub decrement: InterlockedDecrementFn,
    /// Deleting entry used by the checked release.
    pub deleting_call: RefObjectDeletingCallFn,
    /// Memory manager block release.
    pub memory_free: MemoryManagerFreeFn,
    /// String-array member release entry.
    pub string_array_free: TileStringArrayFreeFn,
    /// Member-list teardown entry.
    pub member_list_teardown: TileMemberListTeardownFn,
}

/// State of a plain tile. The destructor extent reaches at
/// least to the flag word at offset 0x30.
#[repr(C)]
pub struct TileState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Member-list sub-object bytes (offsets 0x04..0x10); only
    /// the sub-object address is handed to the member-list
    /// teardown.
    pub reserved_0x04: [u8; 12],
    /// String-array member table word (offset 0x10).
    pub string_table_0x10: usize,
    /// String-array member data pointer (offset 0x14); the
    /// member release entry runs only when it is non-null.
    pub string_data_0x14: *mut u8,
    /// String-array member field (offset 0x18); cleared only on
    /// the non-null data path, after the data field.
    pub string_field_0x18: u32,
    /// String-array member field (offset 0x1c); cleared only on
    /// the non-null data path, before the 0x18 field.
    pub string_field_0x1c: u32,
    /// Byte buffer pointer (offset 0x20); released through the
    /// memory manager when non-null.
    pub buffer_0x20: *mut u8,
    /// Buffer bookkeeping word (offset 0x24); always cleared
    /// after the buffer step, last of the three stores.
    pub buffer_word_0x24: u16,
    /// Buffer bookkeeping word (offset 0x26); always cleared
    /// after the buffer step, before the 0x24 word.
    pub buffer_word_0x26: u16,
    /// Bytes the destructor never touches (offsets 0x28..0x2c).
    pub reserved_0x28: u32,
    /// Parent pointer (offset 0x2c); detached unconditionally
    /// and released through the checked release. The slot is
    /// never written.
    pub parent_0x2c: *mut u8,
    /// Flag word (offset 0x30). Bit 13 suppresses the log and
    /// unlink step, bit 10 requests the first set erase, bit 11
    /// arms the counter decrement.
    pub flags_0x30: u32,
}

impl TileState {
    /// An empty tile: no table word, no members, no flags.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 12],
            string_table_0x10: 0,
            string_data_0x14: ptr::null_mut(),
            string_field_0x18: 0,
            string_field_0x1c: 0,
            buffer_0x20: ptr::null_mut(),
            buffer_word_0x24: 0,
            buffer_word_0x26: 0,
            reserved_0x28: 0,
            parent_0x2c: ptr::null_mut(),
            flags_0x30: 0,
        }
    }
}

/// Teardown for a plain tile. The steps run in exactly this
/// order:
///
/// 1. The own table word is stored at offset 0.
/// 2. The global critical section is entered.
/// 3. The registry unlink entry runs on the tile.
/// 4. When flag bit 13 is clear, the log entry runs with its
///    fixed argument, then the unlink entry runs on the tile.
/// 5. When flag bit 10 is set, the set-erase entry runs on the
///    first set object with the caller local; its result is
///    discarded.
/// 6. Flag bit 10 is cleared.
/// 7. The set-erase entry runs on the second set object,
///    unconditionally. When it returns non-zero and flag bit 11
///    is set, the global tile counter is decremented by one.
/// 8. The parent pointer is loaded, flag bits 11 and 12 are
///    cleared, and the parent-detach entry runs on the loaded
///    pointer with no null gate.
/// 9. The global critical section is left.
/// 10. The parent pointer is reloaded and run through the
///     checked reference release; the slot is never written.
/// 11. The byte buffer is released through the memory manager
///     when non-null; the buffer slot and its two bookkeeping
///     words are then always cleared in the order slot, 0x26
///     word, 0x24 word.
/// 12. The string-array member's data pointer is loaded and the
///     member table word is stored. Only when the data pointer
///     is non-null does the member release entry run, followed
///     by clearing the member fields in the order data, 0x1c,
///     0x18.
/// 13. The member-list teardown entry runs on the tile plus
///     0x04. There is no base call.
pub fn destroy_tile(
    state: &mut TileState,
    hooks: &TileTeardownHooks,
    tile_counter: &mut u32,
) {
    let owner = state as *mut TileState as *mut u8;
    state.vtable = TILE_TABLE_WORD;
    (hooks.enter_critical_section)(TILE_GLOBAL_LOCK_ADDRESS);
    (hooks.registry_unlink)(owner);
    if (state.flags_0x30 >> 13) & 1 == 0 {
        (hooks.flag_log)(TILE_FLAG_LOG_ARGUMENT);
        (hooks.unlink)(owner);
    }
    let mut local: *mut u8 = ptr::null_mut();
    if (state.flags_0x30 >> 10) & 1 != 0 {
        let _ = (hooks.set_erase)(TILE_FIRST_SET_ADDRESS, &mut local);
    }
    state.flags_0x30 &= !0x400;
    let erase_result = (hooks.set_erase)(TILE_SECOND_SET_ADDRESS, &mut local);
    if erase_result != 0 && (state.flags_0x30 >> 11) & 1 != 0 {
        *tile_counter = tile_counter.wrapping_sub(1);
    }
    let parent = state.parent_0x2c;
    state.flags_0x30 &= !0x1800;
    (hooks.parent_detach)(parent);
    (hooks.leave_critical_section)(TILE_GLOBAL_LOCK_ADDRESS);
    let parent = state.parent_0x2c;
    checked_ref_release(parent, hooks.decrement, hooks.deleting_call);
    let buffer = state.buffer_0x20;
    if !buffer.is_null() {
        (hooks.memory_free)(buffer);
    }
    state.buffer_0x20 = ptr::null_mut();
    state.buffer_word_0x26 = 0;
    state.buffer_word_0x24 = 0;
    let string_data = state.string_data_0x14;
    state.string_table_0x10 = TILE_STRING_ARRAY_TABLE_WORD;
    if !string_data.is_null() {
        // The member sub-object sits at offset 0x10 of the tile.
        let member = unsafe { owner.add(0x10) };
        (hooks.string_array_free)(member, string_data);
        state.string_data_0x14 = ptr::null_mut();
        state.string_field_0x1c = 0;
        state.string_field_0x18 = 0;
    }
    // The member-list sub-object sits at offset 0x04 of the tile.
    let member_list = unsafe { owner.add(0x04) };
    (hooks.member_list_teardown)(member_list);
}

/// State of a tile text object: a plain tile base with no extra
/// members in the destructor's reach.
#[repr(C)]
pub struct TileTextState {
    /// The plain tile base sub-object (offset 0).
    pub tile: TileState,
}

impl TileTextState {
    /// An empty tile text object.
    pub const fn new() -> Self {
        Self {
            tile: TileState::new(),
        }
    }
}

/// Teardown for a tile text object:
///
/// 1. The own table word is stored at offset 0.
/// 2. When flag bit 13 is clear, the unlink entry runs on the
///    object.
/// 3. The plain tile body runs on the object as a tail call.
pub fn destroy_tile_text(
    state: &mut TileTextState,
    hooks: &TileTeardownHooks,
    tile_counter: &mut u32,
) {
    state.tile.vtable = TILE_TEXT_TABLE_WORD;
    if (state.tile.flags_0x30 >> 13) & 1 == 0 {
        let owner = state as *mut TileTextState as *mut u8;
        (hooks.unlink)(owner);
    }
    destroy_tile(&mut state.tile, hooks, tile_counter);
}

/// State of a tile 3D object: a plain tile base plus two byte
/// buffers above it.
#[repr(C)]
pub struct Tile3DState {
    /// The plain tile base sub-object (offset 0).
    pub tile: TileState,
    /// Bytes the destructor never touches (offsets 0x34..0x40).
    pub reserved_0x34: [u8; 12],
    /// Lower byte buffer pointer (offset 0x40); released
    /// through the memory manager when non-null.
    pub buffer_0x40: *mut u8,
    /// Lower buffer bookkeeping word (offset 0x44); always
    /// cleared after its buffer step, last of the three stores.
    pub buffer_word_0x44: u16,
    /// Lower buffer bookkeeping word (offset 0x46); always
    /// cleared after its buffer step, before the 0x44 word.
    pub buffer_word_0x46: u16,
    /// Upper byte buffer pointer (offset 0x48); released
    /// through the memory manager when non-null and handed to
    /// the buffer release entry when flag bit 17 is set.
    pub buffer_0x48: *mut u8,
    /// Upper buffer bookkeeping word (offset 0x4c); always
    /// cleared after its buffer step, last of the three stores.
    pub buffer_word_0x4c: u16,
    /// Upper buffer bookkeeping word (offset 0x4e); always
    /// cleared after its buffer step, before the 0x4c word.
    pub buffer_word_0x4e: u16,
}

impl Tile3DState {
    /// An empty tile 3D object.
    pub const fn new() -> Self {
        Self {
            tile: TileState::new(),
            reserved_0x34: [0; 12],
            buffer_0x40: ptr::null_mut(),
            buffer_word_0x44: 0,
            buffer_word_0x46: 0,
            buffer_0x48: ptr::null_mut(),
            buffer_word_0x4c: 0,
            buffer_word_0x4e: 0,
        }
    }
}

/// The teardown entries the tile 3D body uses beyond the plain
/// tile set.
pub struct Tile3DTeardownHooks {
    /// The plain tile entries, used for the unlink step and the
    /// chained plain tile body.
    pub tile: TileTeardownHooks,
    /// Buffer release entry gated on flag bit 17.
    pub buffer_release: TileBufferReleaseFn,
    /// Memory manager block release.
    pub memory_free: MemoryManagerFreeFn,
}

/// Teardown for a tile 3D object:
///
/// 1. The own table word is stored at offset 0.
/// 2. When flag bit 17 is set, the buffer release entry runs on
///    the upper buffer member loaded from offset 0x48.
/// 3. When flag bit 13 is clear, the unlink entry runs on the
///    object.
/// 4. The upper buffer is released through the memory manager
///    when non-null; its slot and bookkeeping words are then
///    always cleared in the order slot, 0x4e word, 0x4c word.
/// 5. The lower buffer follows the same shape: gated release,
///    then the slot, 0x46 word and 0x44 word are cleared.
/// 6. The plain tile body runs on the object as a tail call.
pub fn destroy_tile_3d(
    state: &mut Tile3DState,
    hooks: &Tile3DTeardownHooks,
    tile_counter: &mut u32,
) {
    state.tile.vtable = TILE_3D_TABLE_WORD;
    if (state.tile.flags_0x30 >> 17) & 1 != 0 {
        let buffer = state.buffer_0x48;
        (hooks.buffer_release)(buffer);
    }
    if (state.tile.flags_0x30 >> 13) & 1 == 0 {
        let owner = state as *mut Tile3DState as *mut u8;
        (hooks.tile.unlink)(owner);
    }
    let buffer = state.buffer_0x48;
    if !buffer.is_null() {
        (hooks.memory_free)(buffer);
    }
    state.buffer_0x48 = ptr::null_mut();
    state.buffer_word_0x4e = 0;
    state.buffer_word_0x4c = 0;
    let buffer = state.buffer_0x40;
    if !buffer.is_null() {
        (hooks.memory_free)(buffer);
    }
    state.buffer_0x40 = ptr::null_mut();
    state.buffer_word_0x46 = 0;
    state.buffer_word_0x44 = 0;
    destroy_tile(&mut state.tile, &hooks.tile, tile_counter);
}

/// State of a tile menu object. Its flag word sits at offset
/// 0x30 like the rest of the family, but its teardown does not
/// chain to the plain tile body.
#[repr(C)]
pub struct TileMenuState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Bytes the destructor never touches (offsets 0x04..0x30).
    pub reserved_0x04: [u8; 44],
    /// Flag word (offset 0x30). Bit 13 suppresses the unlink
    /// step.
    pub flags_0x30: u32,
    /// Bytes the destructor never touches (offsets 0x34..0x3c).
    pub reserved_0x34: [u8; 8],
    /// Menu pointer (offset 0x3c); retired when non-null. The
    /// slot is never written.
    pub menu_0x3c: *mut u8,
}

impl TileMenuState {
    /// An empty tile menu object.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 44],
            flags_0x30: 0,
            reserved_0x34: [0; 8],
            menu_0x3c: ptr::null_mut(),
        }
    }
}

/// The teardown entries the tile menu body uses.
pub struct TileMenuTeardownHooks {
    /// Reads the menu identifier through its table.
    pub get_id: MenuGetIdFn,
    /// Unregisters the menu by its second identifier value.
    pub unregister: MenuUnregisterFn,
    /// Resets the menu with two zero words.
    pub reset: MenuResetFn,
    /// The menu's scalar deleting entry.
    pub scalar_delete: MenuScalarDeleteFn,
    /// Unlinks the object when flag bit 13 is clear.
    pub unlink: TileUnlinkFn,
    /// The base teardown tail-called at the end. This is not
    /// the plain tile body.
    pub base_destroy: TileBaseDestroyFn,
}

/// Teardown for a tile menu object. `menu_flag_bytes` models
/// the per-menu flag byte array: the byte at the index equal to
/// the menu identifier is cleared when the identifier lies in
/// the range 1001..=1060.
///
/// 1. The own table word is stored at offset 0.
/// 2. When the menu pointer is non-null: its identifier is
///    read; when the identifier minus 1001 is at most 59
///    (unsigned), the flag byte at the identifier index is
///    cleared; the menu pointer is reloaded and its identifier
///    read again, and the unregister entry runs on that second
///    value with a zero word; the menu pointer is reloaded
///    again and the reset entry runs on it with two zero words;
///    the menu pointer is reloaded once more and, when still
///    non-null, its scalar deleting entry runs with flag one.
/// 3. When flag bit 13 is clear, the unlink entry runs on the
///    object.
/// 4. The base teardown runs on the object as a tail call.
pub fn destroy_tile_menu(
    state: &mut TileMenuState,
    hooks: &TileMenuTeardownHooks,
    menu_flag_bytes: &mut [u8],
) {
    state.vtable = TILE_MENU_TABLE_WORD;
    let menu = state.menu_0x3c;
    if !menu.is_null() {
        let id = (hooks.get_id)(menu);
        if id.wrapping_sub(1001) <= 0x3b {
            menu_flag_bytes[id as usize] = 0;
        }
        let menu = state.menu_0x3c;
        let second_id = (hooks.get_id)(menu);
        (hooks.unregister)(second_id, 0);
        let menu = state.menu_0x3c;
        (hooks.reset)(menu, 0, 0);
        let menu = state.menu_0x3c;
        if !menu.is_null() {
            (hooks.scalar_delete)(menu, 1);
        }
    }
    if (state.flags_0x30 >> 13) & 1 == 0 {
        let owner = state as *mut TileMenuState as *mut u8;
        (hooks.unlink)(owner);
    }
    let owner = state as *mut TileMenuState as *mut u8;
    (hooks.base_destroy)(owner);
}

/// State of a tile extra object. The destructor extent is
/// 0x14 bytes, proven by its scalar deleting wrapper.
#[repr(C)]
pub struct TileExtraState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Bytes the destructor never touches (offsets 0x04..0x0c).
    pub reserved_0x04: [u8; 8],
    /// Owner pointer (offset 0x0c); always cleared at the end
    /// of the owner step, whether or not it was null.
    pub owner_0x0c: *mut u8,
    /// Chain head pointer (offset 0x10); the resolve argument is
    /// loaded from offset 0x18 of the object it points at. The
    /// slot is never written.
    pub chain_head_0x10: *mut u8,
}

impl TileExtraState {
    /// An empty tile extra object.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 8],
            owner_0x0c: ptr::null_mut(),
            chain_head_0x10: ptr::null_mut(),
        }
    }
}

/// The teardown entries the tile extra body uses.
pub struct TileExtraTeardownHooks {
    /// Resolves the value stored onto the owner.
    pub resolve: TileExtraResolveFn,
    /// Interlocked decrement used by the checked release.
    pub decrement: InterlockedDecrementFn,
    /// Deleting entry used by the checked release.
    pub deleting_call: RefObjectDeletingCallFn,
    /// The base teardown tail-called at the end.
    pub base_destroy: TileBaseDestroyFn,
}

/// Teardown for a tile extra object:
///
/// 1. The own table word is stored at offset 0.
/// 2. When the owner pointer is non-null: the resolve entry
///    runs on the pointer loaded from offset 0x18 of the chain
///    head at offset 0x10 of this object, and its result is
///    stored at offset 0x28 of the owner; the owner's previous
///    extra pointer is loaded from offset 0x2c of the owner
///    and, when non-null, run through the checked reference
///    release, after which the owner's 0x2c slot is cleared.
/// 3. The owner slot at offset 0x0c is cleared, unconditionally.
/// 4. The base teardown runs on the object as a tail call.
///
/// The caller guarantees the owner carries its result word at
/// offset 0x28 and its extra pointer at offset 0x2c, and the
/// chain head carries a pointer at offset 0x18.
pub fn destroy_tile_extra(state: &mut TileExtraState, hooks: &TileExtraTeardownHooks) {
    state.vtable = TILE_EXTRA_TABLE_WORD;
    let owner = state.owner_0x0c;
    if !owner.is_null() {
        // The resolve argument is loaded through this object's
        // chain head, not through the owner.
        let head = state.chain_head_0x10;
        let argument = unsafe { *(head.add(0x18) as *const *mut u8) };
        let result = (hooks.resolve)(argument);
        let owner = state.owner_0x0c;
        unsafe {
            *(owner.add(0x28) as *mut u32) = result;
        }
        let owner = state.owner_0x0c;
        // The owner's extra pointer sits at offset 0x2c, which
        // is not pointer-aligned on a 64-bit host, so it is
        // moved with unaligned accesses.
        let extra = unsafe { ptr::read_unaligned(owner.add(0x2c) as *const *mut u8) };
        if !extra.is_null() {
            checked_ref_release(extra, hooks.decrement, hooks.deleting_call);
            unsafe {
                ptr::write_unaligned(
                    owner.add(0x2c) as *mut *mut u8,
                    ptr::null_mut(),
                );
            }
        }
    }
    state.owner_0x0c = ptr::null_mut();
    let object = state as *mut TileExtraState as *mut u8;
    (hooks.base_destroy)(object);
}

#[cfg(test)]
mod tile_dtor_tests {
    use super::*;
    use std::sync::Mutex;

    /// Ordered event log shared by the recording entries below.
    static EVENTS: Mutex<Vec<String>> = Mutex::new(Vec::new());
    /// Serialises these tests, which share the recording entries.
    static TEST_LOCK: Mutex<()> = Mutex::new(());
    /// Scripted results for the set-erase entry, consumed in
    /// call order.
    static ERASE_SCRIPT: Mutex<Vec<u32>> = Mutex::new(Vec::new());
    /// Scripted results for the menu identifier entry, consumed
    /// in call order.
    static GET_ID_SCRIPT: Mutex<Vec<u32>> = Mutex::new(Vec::new());
    /// Scripted result for the tile extra resolve entry.
    static RESOLVE_RESULT: Mutex<u32> = Mutex::new(0);

    fn reset_events() {
        EVENTS.lock().unwrap().clear();
        ERASE_SCRIPT.lock().unwrap().clear();
        GET_ID_SCRIPT.lock().unwrap().clear();
    }

    fn events() -> Vec<String> {
        EVENTS.lock().unwrap().clone()
    }

    fn log(event: String) {
        EVENTS.lock().unwrap().push(event);
    }

    fn recording_enter(lock: usize) {
        log(format!("enter:{lock:x}"));
    }

    fn recording_leave(lock: usize) {
        log(format!("leave:{lock:x}"));
    }

    fn recording_registry_unlink(object: *mut u8) {
        log(format!("registry:{}", object as usize));
    }

    fn recording_flag_log(argument: usize) {
        log(format!("flag_log:{argument:x}"));
    }

    fn recording_unlink(object: *mut u8) {
        log(format!("unlink:{}", object as usize));
    }

    fn recording_set_erase(set: usize, _local: &mut *mut u8) -> u32 {
        log(format!("erase:{set:x}"));
        let mut script = ERASE_SCRIPT.lock().unwrap();
        if script.is_empty() {
            0
        } else {
            script.remove(0)
        }
    }

    fn recording_parent_detach(parent: *mut u8) {
        log(format!("detach:{}", parent as usize));
    }

    fn recording_decrement(counter: &mut u32) -> u32 {
        log(format!("dec:{}", counter as *mut u32 as usize));
        *counter = counter.wrapping_sub(1);
        *counter
    }

    fn recording_deleting_call(object: *mut u8) {
        log(format!("deleting:{}", object as usize));
    }

    fn recording_memory_free(block: *mut u8) {
        log(format!("free:{}", block as usize));
    }

    fn recording_string_array_free(member: *mut u8, data: *mut u8) {
        log(format!(
            "string_free:{}:{}",
            member as usize, data as usize
        ));
    }

    fn recording_member_list_teardown(member: *mut u8) {
        log(format!("member_list:{}", member as usize));
    }

    fn recording_buffer_release(buffer: *mut u8) {
        log(format!("buffer_release:{}", buffer as usize));
    }

    fn recording_base(owner: *mut u8) {
        log(format!("base:{}", owner as usize));
    }

    fn recording_get_id(menu: *mut u8) -> u32 {
        log(format!("get_id:{}", menu as usize));
        let mut script = GET_ID_SCRIPT.lock().unwrap();
        if script.is_empty() {
            0
        } else {
            script.remove(0)
        }
    }

    fn recording_unregister(id: u32, zero: u32) {
        log(format!("unregister:{id}:{zero}"));
    }

    fn recording_reset(menu: *mut u8, first: u32, second: u32) {
        log(format!(
            "reset:{}:{first}:{second}",
            menu as usize
        ));
    }

    fn recording_scalar_delete(menu: *mut u8, flag: u32) {
        log(format!("scalar_delete:{}:{flag}", menu as usize));
    }

    fn recording_resolve(argument: *mut u8) -> u32 {
        log(format!("resolve:{}", argument as usize));
        *RESOLVE_RESULT.lock().unwrap()
    }

    fn tile_hooks() -> TileTeardownHooks {
        TileTeardownHooks {
            enter_critical_section: recording_enter,
            leave_critical_section: recording_leave,
            registry_unlink: recording_registry_unlink,
            flag_log: recording_flag_log,
            unlink: recording_unlink,
            set_erase: recording_set_erase,
            parent_detach: recording_parent_detach,
            decrement: recording_decrement,
            deleting_call: recording_deleting_call,
            memory_free: recording_memory_free,
            string_array_free: recording_string_array_free,
            member_list_teardown: recording_member_list_teardown,
        }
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

    fn fake(address: usize) -> *mut u8 {
        address as *mut u8
    }

    #[test]
    fn tile_full_path_order_and_counter() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        ERASE_SCRIPT.lock().unwrap().extend([7, 3]);
        let mut parent = counted(1);
        let parent_ptr = &mut *parent as *mut FakeCounted as *mut u8;
        let mut state = TileState::new();
        state.flags_0x30 = 0x400 | 0x800 | 0x1000;
        state.parent_0x2c = parent_ptr;
        state.buffer_0x20 = fake(0xb000);
        state.buffer_word_0x24 = 5;
        state.buffer_word_0x26 = 6;
        state.string_data_0x14 = fake(0xc000);
        state.string_field_0x18 = 7;
        state.string_field_0x1c = 8;
        let owner = &state as *const TileState as usize;
        let mut counter: u32 = 41;
        destroy_tile(&mut state, &tile_hooks(), &mut counter);
        assert_eq!(state.vtable, TILE_TABLE_WORD);
        assert_eq!(counter, 40);
        // Bits 10, 11 and 12 are all cleared by the body.
        assert_eq!(state.flags_0x30, 0);
        assert!(state.buffer_0x20.is_null());
        assert_eq!(state.buffer_word_0x24, 0);
        assert_eq!(state.buffer_word_0x26, 0);
        assert_eq!(state.string_table_0x10, TILE_STRING_ARRAY_TABLE_WORD);
        assert!(state.string_data_0x14.is_null());
        assert_eq!(state.string_field_0x18, 0);
        assert_eq!(state.string_field_0x1c, 0);
        // The parent slot is never written.
        assert_eq!(state.parent_0x2c, parent_ptr);
        assert_eq!(parent.ref_count, 0);
        assert_eq!(
            events(),
            vec![
                format!("enter:{:x}", TILE_GLOBAL_LOCK_ADDRESS),
                format!("registry:{owner}"),
                format!("flag_log:{:x}", TILE_FLAG_LOG_ARGUMENT),
                format!("unlink:{owner}"),
                format!("erase:{:x}", TILE_FIRST_SET_ADDRESS),
                format!("erase:{:x}", TILE_SECOND_SET_ADDRESS),
                format!("detach:{}", parent_ptr as usize),
                format!("leave:{:x}", TILE_GLOBAL_LOCK_ADDRESS),
                format!("dec:{}", parent_ptr as usize + 4),
                format!("deleting:{}", parent_ptr as usize),
                "free:45056".to_string(),
                format!("string_free:{}:{}", owner + 0x10, 0xc000usize),
                format!("member_list:{}", owner + 0x04),
            ]
        );
    }

    #[test]
    fn tile_bit13_set_skips_log_and_unlink() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = TileState::new();
        state.flags_0x30 = 0x2000;
        let mut counter: u32 = 0;
        destroy_tile(&mut state, &tile_hooks(), &mut counter);
        let ev = events();
        assert!(!ev.iter().any(|e| e.starts_with("flag_log")));
        assert!(!ev.iter().any(|e| e.starts_with("unlink")));
        assert!(ev.iter().any(|e| e.starts_with("registry")));
        // The second set erase still runs unconditionally.
        assert_eq!(
            ev.iter()
                .filter(|e| e.starts_with("erase"))
                .count(),
            1
        );
    }

    #[test]
    fn tile_bit10_clear_skips_first_erase_and_zero_result_keeps_counter() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        ERASE_SCRIPT.lock().unwrap().extend([0]);
        let mut state = TileState::new();
        state.flags_0x30 = 0x2000 | 0x800;
        let mut counter: u32 = 9;
        destroy_tile(&mut state, &tile_hooks(), &mut counter);
        let ev = events();
        assert_eq!(
            ev.iter()
                .filter(|e| e.starts_with("erase"))
                .count(),
            1
        );
        let erase_events: Vec<&String> = ev
            .iter()
            .filter(|e| e.starts_with("erase"))
            .collect();
        assert_eq!(
            erase_events[0],
            &format!("erase:{:x}", TILE_SECOND_SET_ADDRESS)
        );
        // Non-zero is required for the decrement; zero result
        // leaves the counter alone even with bit 11 set. The
        // bit itself was cleared by the detach step.
        assert_eq!(counter, 9);
        assert_eq!(state.flags_0x30 & 0x800, 0);
    }

    #[test]
    fn tile_bit11_clear_keeps_counter_on_nonzero_erase() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        ERASE_SCRIPT.lock().unwrap().extend([5]);
        let mut state = TileState::new();
        state.flags_0x30 = 0x2000;
        let mut counter: u32 = 9;
        destroy_tile(&mut state, &tile_hooks(), &mut counter);
        assert_eq!(counter, 9);
    }

    #[test]
    fn tile_null_parent_detaches_zero_and_null_buffer_still_clears_words() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = TileState::new();
        state.flags_0x30 = 0x2000;
        state.buffer_word_0x24 = 3;
        state.buffer_word_0x26 = 4;
        let mut counter: u32 = 0;
        destroy_tile(&mut state, &tile_hooks(), &mut counter);
        let ev = events();
        // The detach entry is ungated: it receives null.
        assert!(ev.iter().any(|e| e == "detach:0"));
        // No checked release runs for a null parent.
        assert!(!ev.iter().any(|e| e.starts_with("dec:")));
        // No free runs for a null buffer, but the words clear.
        assert!(!ev.iter().any(|e| e.starts_with("free:")));
        assert_eq!(state.buffer_word_0x24, 0);
        assert_eq!(state.buffer_word_0x26, 0);
    }

    #[test]
    fn tile_null_string_data_keeps_member_fields() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = TileState::new();
        state.flags_0x30 = 0x2000;
        state.string_field_0x18 = 7;
        state.string_field_0x1c = 8;
        let mut counter: u32 = 0;
        destroy_tile(&mut state, &tile_hooks(), &mut counter);
        let ev = events();
        assert!(!ev.iter().any(|e| e.starts_with("string_free")));
        // The table word is still stored, but the gated zero
        // stores do not run on the null path.
        assert_eq!(state.string_table_0x10, TILE_STRING_ARRAY_TABLE_WORD);
        assert_eq!(state.string_field_0x18, 7);
        assert_eq!(state.string_field_0x1c, 8);
    }

    #[test]
    fn tile_parent_surviving_count_skips_deleting_call() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut parent = counted(2);
        let parent_ptr = &mut *parent as *mut FakeCounted as *mut u8;
        let mut state = TileState::new();
        state.flags_0x30 = 0x2000;
        state.parent_0x2c = parent_ptr;
        let mut counter: u32 = 0;
        destroy_tile(&mut state, &tile_hooks(), &mut counter);
        let ev = events();
        assert!(ev
            .iter()
            .any(|e| e == &format!("dec:{}", parent_ptr as usize + 4)));
        assert!(!ev.iter().any(|e| e.starts_with("deleting")));
        assert_eq!(parent.ref_count, 1);
    }

    #[test]
    fn tile_text_unlinks_then_chains_to_tile_body() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = TileTextState::new();
        state.tile.flags_0x30 = 0;
        let owner = &state as *const TileTextState as usize;
        let mut counter: u32 = 0;
        destroy_tile_text(&mut state, &tile_hooks(), &mut counter);
        let ev = events();
        // The text step unlinks once, then the chained tile
        // body logs and unlinks again, in that order.
        assert_eq!(ev[0], format!("unlink:{owner}"));
        assert_eq!(
            ev.iter()
                .filter(|e| e.starts_with("unlink"))
                .count(),
            2
        );
        assert_eq!(
            ev.iter()
                .filter(|e| e.starts_with("flag_log"))
                .count(),
            1
        );
        assert!(ev.iter().any(|e| e.starts_with("enter")));
        // The chained body restores the plain tile table word.
        assert_eq!(state.tile.vtable, TILE_TABLE_WORD);
    }

    #[test]
    fn tile_text_bit13_set_skips_both_unlinks() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = TileTextState::new();
        state.tile.flags_0x30 = 0x2000;
        let mut counter: u32 = 0;
        destroy_tile_text(&mut state, &tile_hooks(), &mut counter);
        let ev = events();
        assert!(!ev.iter().any(|e| e.starts_with("unlink")));
        assert!(!ev.iter().any(|e| e.starts_with("flag_log")));
        assert!(ev.iter().any(|e| e.starts_with("enter")));
    }

    /// An unlink entry that also records the object's table
    /// word at call time, proving which word was stored before
    /// the call.
    fn vtable_recording_unlink(object: *mut u8) {
        let word = unsafe { *(object as *const usize) };
        log(format!("unlink:{}:vtable={word:x}", object as usize));
    }

    #[test]
    fn tile_text_own_table_word_stored_before_chain() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut hooks = tile_hooks();
        hooks.unlink = vtable_recording_unlink;
        let mut state = TileTextState::new();
        state.tile.flags_0x30 = 0;
        let owner = &state as *const TileTextState as usize;
        let mut counter: u32 = 0;
        destroy_tile_text(&mut state, &hooks, &mut counter);
        let ev = events();
        // The text step's unlink observes the text table word;
        // the chained tile body's unlink observes the plain
        // tile table word stored by the chain.
        assert_eq!(
            ev[0],
            format!("unlink:{owner}:vtable={:x}", TILE_TEXT_TABLE_WORD)
        );
        assert!(ev.iter().any(|e| e
            == &format!("unlink:{owner}:vtable={:x}", TILE_TABLE_WORD)));
        assert_eq!(state.tile.vtable, TILE_TABLE_WORD);
    }

    #[test]
    fn tile_3d_full_path() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = Tile3DState::new();
        state.tile.flags_0x30 = 0x20000 | 0x2000;
        state.buffer_0x48 = fake(0xd000);
        state.buffer_word_0x4c = 3;
        state.buffer_word_0x4e = 4;
        state.buffer_0x40 = fake(0xe000);
        state.buffer_word_0x44 = 5;
        state.buffer_word_0x46 = 6;
        let hooks = Tile3DTeardownHooks {
            tile: tile_hooks(),
            buffer_release: recording_buffer_release,
            memory_free: recording_memory_free,
        };
        let mut counter: u32 = 0;
        destroy_tile_3d(&mut state, &hooks, &mut counter);
        let ev = events();
        assert_eq!(ev[0], "buffer_release:53248");
        assert!(!ev.iter().any(|e| e.starts_with("unlink")));
        assert!(ev.iter().any(|e| e == "free:53248"));
        assert!(ev.iter().any(|e| e == "free:57344"));
        assert!(state.buffer_0x48.is_null());
        assert!(state.buffer_0x40.is_null());
        assert_eq!(state.buffer_word_0x4c, 0);
        assert_eq!(state.buffer_word_0x4e, 0);
        assert_eq!(state.buffer_word_0x44, 0);
        assert_eq!(state.buffer_word_0x46, 0);
        // The chained tile body runs last.
        assert!(ev
            .iter()
            .position(|e| e.starts_with("enter"))
            .unwrap()
            > ev.iter().position(|e| e == "free:57344").unwrap());
        assert_eq!(state.tile.vtable, TILE_TABLE_WORD);
    }

    #[test]
    fn tile_3d_bit17_clear_skips_release_and_bit13_clear_unlinks_twice() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = Tile3DState::new();
        state.tile.flags_0x30 = 0;
        state.buffer_0x48 = fake(0xd000);
        let hooks = Tile3DTeardownHooks {
            tile: tile_hooks(),
            buffer_release: recording_buffer_release,
            memory_free: recording_memory_free,
        };
        let mut counter: u32 = 0;
        destroy_tile_3d(&mut state, &hooks, &mut counter);
        let ev = events();
        assert!(!ev.iter().any(|e| e.starts_with("buffer_release")));
        // One unlink from the 3D step, one from the chained
        // tile body.
        assert_eq!(
            ev.iter()
                .filter(|e| e.starts_with("unlink"))
                .count(),
            2
        );
        // The buffer is still freed by the buffer step.
        assert!(ev.iter().any(|e| e == "free:53248"));
    }

    #[test]
    fn tile_3d_null_upper_buffer_still_clears_and_frees_lower() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = Tile3DState::new();
        state.tile.flags_0x30 = 0x2000;
        state.buffer_word_0x4c = 3;
        state.buffer_word_0x4e = 4;
        state.buffer_0x40 = fake(0xe000);
        let hooks = Tile3DTeardownHooks {
            tile: tile_hooks(),
            buffer_release: recording_buffer_release,
            memory_free: recording_memory_free,
        };
        let mut counter: u32 = 0;
        destroy_tile_3d(&mut state, &hooks, &mut counter);
        let ev = events();
        assert_eq!(
            ev.iter()
                .filter(|e| e.starts_with("free:"))
                .count(),
            1
        );
        assert!(ev.iter().any(|e| e == "free:57344"));
        assert_eq!(state.buffer_word_0x4c, 0);
        assert_eq!(state.buffer_word_0x4e, 0);
    }

    #[test]
    fn tile_3d_both_buffers_null_free_nothing() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = Tile3DState::new();
        state.tile.flags_0x30 = 0x2000;
        state.buffer_word_0x44 = 1;
        state.buffer_word_0x46 = 2;
        state.buffer_word_0x4c = 3;
        state.buffer_word_0x4e = 4;
        let hooks = Tile3DTeardownHooks {
            tile: tile_hooks(),
            buffer_release: recording_buffer_release,
            memory_free: recording_memory_free,
        };
        let mut counter: u32 = 0;
        destroy_tile_3d(&mut state, &hooks, &mut counter);
        let ev = events();
        assert!(!ev.iter().any(|e| e.starts_with("free:")));
        assert_eq!(state.buffer_word_0x44, 0);
        assert_eq!(state.buffer_word_0x46, 0);
        assert_eq!(state.buffer_word_0x4c, 0);
        assert_eq!(state.buffer_word_0x4e, 0);
        assert!(ev.iter().any(|e| e.starts_with("enter")));
    }

    #[test]
    fn tile_3d_release_precedes_unlink_and_frees() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = Tile3DState::new();
        state.tile.flags_0x30 = 0x20000;
        state.buffer_0x48 = fake(0xd000);
        let hooks = Tile3DTeardownHooks {
            tile: tile_hooks(),
            buffer_release: recording_buffer_release,
            memory_free: recording_memory_free,
        };
        let mut counter: u32 = 0;
        destroy_tile_3d(&mut state, &hooks, &mut counter);
        let ev = events();
        let release_at = ev
            .iter()
            .position(|e| e.starts_with("buffer_release"))
            .unwrap();
        let unlink_at = ev
            .iter()
            .position(|e| e.starts_with("unlink"))
            .unwrap();
        let free_at = ev.iter().position(|e| e == "free:53248").unwrap();
        assert!(release_at < unlink_at);
        assert!(unlink_at < free_at);
    }

    fn menu_hooks() -> TileMenuTeardownHooks {
        TileMenuTeardownHooks {
            get_id: recording_get_id,
            unregister: recording_unregister,
            reset: recording_reset,
            scalar_delete: recording_scalar_delete,
            unlink: recording_unlink,
            base_destroy: recording_base,
        }
    }

    #[test]
    fn tile_menu_null_menu_skips_retirement() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = TileMenuState::new();
        state.flags_0x30 = 0;
        let mut flags = vec![0xAAu8; 2048];
        let owner = &state as *const TileMenuState as usize;
        destroy_tile_menu(&mut state, &menu_hooks(), &mut flags);
        assert_eq!(state.vtable, TILE_MENU_TABLE_WORD);
        assert_eq!(
            events(),
            vec![format!("unlink:{owner}"), format!("base:{owner}")]
        );
        assert!(flags.iter().all(|b| *b == 0xAA));
    }

    #[test]
    fn tile_menu_in_range_id_clears_flag_and_retires_in_order() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        GET_ID_SCRIPT.lock().unwrap().extend([1001, 1042]);
        let mut state = TileMenuState::new();
        state.flags_0x30 = 0x2000;
        state.menu_0x3c = fake(0xf000);
        let mut flags = vec![0xAAu8; 2048];
        destroy_tile_menu(&mut state, &menu_hooks(), &mut flags);
        // The byte at the first identifier index is cleared;
        // the unregister entry receives the second identifier.
        assert_eq!(flags[1001], 0);
        assert_eq!(flags[1042], 0xAA);
        assert_eq!(
            events(),
            vec![
                "get_id:61440".to_string(),
                "get_id:61440".to_string(),
                "unregister:1042:0".to_string(),
                "reset:61440:0:0".to_string(),
                "scalar_delete:61440:1".to_string(),
                format!("base:{}", &state as *const TileMenuState as usize),
            ]
        );
        // The menu slot is never written.
        assert_eq!(state.menu_0x3c, fake(0xf000));
    }

    #[test]
    fn tile_menu_boundary_id_1060_clears_and_1061_does_not() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        GET_ID_SCRIPT.lock().unwrap().extend([1060, 1060]);
        let mut state = TileMenuState::new();
        state.flags_0x30 = 0x2000;
        state.menu_0x3c = fake(0xf000);
        let mut flags = vec![0xAAu8; 2048];
        destroy_tile_menu(&mut state, &menu_hooks(), &mut flags);
        assert_eq!(flags[1060], 0);
        reset_events();
        GET_ID_SCRIPT.lock().unwrap().extend([1061, 1061]);
        let mut state = TileMenuState::new();
        state.flags_0x30 = 0x2000;
        state.menu_0x3c = fake(0xf000);
        let mut flags = vec![0xAAu8; 2048];
        destroy_tile_menu(&mut state, &menu_hooks(), &mut flags);
        assert_eq!(flags[1061], 0xAA);
        // Retirement still runs for an out-of-range identifier.
        assert!(events()
            .iter()
            .any(|e| e == "unregister:1061:0"));
    }

    #[test]
    fn tile_menu_id_below_range_does_not_clear() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        GET_ID_SCRIPT.lock().unwrap().extend([1000, 1000]);
        let mut state = TileMenuState::new();
        state.flags_0x30 = 0x2000;
        state.menu_0x3c = fake(0xf000);
        let mut flags = vec![0xAAu8; 2048];
        destroy_tile_menu(&mut state, &menu_hooks(), &mut flags);
        assert_eq!(flags[1000], 0xAA);
        assert!(events()
            .iter()
            .any(|e| e.starts_with("scalar_delete")));
    }

    #[test]
    fn tile_menu_bit13_set_skips_unlink_but_base_still_runs() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = TileMenuState::new();
        state.flags_0x30 = 0x2000;
        let mut flags = vec![0xAAu8; 2048];
        destroy_tile_menu(&mut state, &menu_hooks(), &mut flags);
        let ev = events();
        assert!(!ev.iter().any(|e| e.starts_with("unlink")));
        assert_eq!(ev.len(), 1);
        assert!(ev[0].starts_with("base:"));
    }

    fn extra_hooks() -> TileExtraTeardownHooks {
        TileExtraTeardownHooks {
            resolve: recording_resolve,
            decrement: recording_decrement,
            deleting_call: recording_deleting_call,
            base_destroy: recording_base,
        }
    }

    /// Builds a fake owner block of 0x40 zeroed bytes with the
    /// given extra pointer written at offset 0x2c.
    fn fake_owner(extra: *mut u8) -> Box<[u8; 0x40]> {
        let mut owner = Box::new([0u8; 0x40]);
        unsafe {
            ptr::write_unaligned(owner.as_mut_ptr().add(0x2c) as *mut *mut u8, extra);
        }
        owner
    }

    fn owner_result(owner: &[u8; 0x40]) -> u32 {
        unsafe { *(owner.as_ptr().add(0x28) as *const u32) }
    }

    fn owner_extra(owner: &[u8; 0x40]) -> *mut u8 {
        unsafe { ptr::read_unaligned(owner.as_ptr().add(0x2c) as *const *mut u8) }
    }

    /// Builds a fake chain head whose pointer at offset 0x18 is
    /// the given argument.
    fn fake_chain_head(argument: *mut u8) -> Box<[u8; 0x20]> {
        let mut head = Box::new([0u8; 0x20]);
        unsafe {
            *(head.as_mut_ptr().add(0x18) as *mut *mut u8) = argument;
        }
        head
    }

    #[test]
    fn tile_extra_null_owner_only_clears_and_calls_base() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = TileExtraState::new();
        let object = &state as *const TileExtraState as usize;
        destroy_tile_extra(&mut state, &extra_hooks());
        assert_eq!(state.vtable, TILE_EXTRA_TABLE_WORD);
        assert!(state.owner_0x0c.is_null());
        assert_eq!(events(), vec![format!("base:{object}")]);
    }

    #[test]
    fn tile_extra_resolves_through_own_chain_head_and_stores_result() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        *RESOLVE_RESULT.lock().unwrap() = 0x1234;
        let mut owner = fake_owner(ptr::null_mut());
        let owner_ptr = owner.as_mut_ptr();
        let mut head = fake_chain_head(fake(0x1_1000));
        let mut state = TileExtraState::new();
        state.owner_0x0c = owner_ptr;
        state.chain_head_0x10 = head.as_mut_ptr();
        destroy_tile_extra(&mut state, &extra_hooks());
        // The argument came from this object's chain head.
        assert_eq!(events()[0], "resolve:69632");
        assert_eq!(owner_result(&owner), 0x1234);
        // No previous extra: no release, and the owner slot of
        // this object is cleared.
        assert!(!events().iter().any(|e| e.starts_with("dec:")));
        assert!(state.owner_0x0c.is_null());
        assert!(events().last().unwrap().starts_with("base:"));
        let _ = &head;
    }

    #[test]
    fn tile_extra_releases_previous_extra_to_zero_and_clears_owner_slot() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        *RESOLVE_RESULT.lock().unwrap() = 7;
        let mut extra = counted(1);
        let extra_ptr = &mut *extra as *mut FakeCounted as *mut u8;
        let mut owner = fake_owner(extra_ptr);
        let owner_ptr = owner.as_mut_ptr();
        let mut head = fake_chain_head(fake(0x1_1000));
        let mut state = TileExtraState::new();
        state.owner_0x0c = owner_ptr;
        state.chain_head_0x10 = head.as_mut_ptr();
        destroy_tile_extra(&mut state, &extra_hooks());
        let ev = events();
        assert!(ev
            .iter()
            .any(|e| e == &format!("dec:{}", extra_ptr as usize + 4)));
        assert!(ev
            .iter()
            .any(|e| e == &format!("deleting:{}", extra_ptr as usize)));
        assert_eq!(extra.ref_count, 0);
        assert!(owner_extra(&owner).is_null());
        assert_eq!(owner_result(&owner), 7);
    }

    #[test]
    fn tile_extra_surviving_previous_extra_still_clears_owner_slot() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        *RESOLVE_RESULT.lock().unwrap() = 7;
        let mut extra = counted(3);
        let extra_ptr = &mut *extra as *mut FakeCounted as *mut u8;
        let mut owner = fake_owner(extra_ptr);
        let owner_ptr = owner.as_mut_ptr();
        let mut head = fake_chain_head(fake(0x1_1000));
        let mut state = TileExtraState::new();
        state.owner_0x0c = owner_ptr;
        state.chain_head_0x10 = head.as_mut_ptr();
        destroy_tile_extra(&mut state, &extra_hooks());
        let ev = events();
        assert!(!ev.iter().any(|e| e.starts_with("deleting")));
        assert_eq!(extra.ref_count, 2);
        // The owner's extra slot is cleared regardless of the
        // release outcome.
        assert!(owner_extra(&owner).is_null());
    }
}
