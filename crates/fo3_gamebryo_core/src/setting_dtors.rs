//! Setting collection member teardown.
//!
//! Three setting collections share one destructor shape for their
//! templated setting member. The body first restores the object's own
//! vtable word. It then makes sure the collection's manager exists:
//! the manager lives in a per-collection global slot, and when that
//! slot is empty the body asks the memory manager for a 0x114-byte
//! manager block, initialises it (the word at offset 0x108 cleared,
//! the byte at offset 0x04 cleared, the words at offsets 0x10c and
//! 0x110 cleared, and finally the manager's own vtable word stored),
//! and publishes whatever the allocation returned — including null —
//! back into the global slot. When the allocation fails the manager
//! stays null and the following step still dereferences it, exactly
//! as the original does; this port models the call, not the fault.
//! The body then calls the manager's remove entry (the third word of
//! the manager's table) with the manager and this setting, restores
//! the shared setting base vtable word, and finally releases the
//! string member at offset 0x08 through the memory manager — but
//! only when the member is non-null and its first byte is 0x53
//! ('S'). That release is a plain memory-manager free gated on the
//! 'S' byte; it is not the fixed-string release used elsewhere (no
//! sentinel comparison, no header count word, no decrement).

use std::ptr;

/// Function signature of the memory manager's block allocation
/// entry. It receives the requested size in bytes and returns the
/// block, or null when the allocation fails.
pub type MemoryManagerAllocFn = fn(u32) -> *mut u8;

/// Function signature of the memory manager's block release entry.
/// The block is handed to the manager, which owns the underlying
/// allocation.
pub type MemoryManagerFreeFn = fn(*mut u8);

/// Function signature of the manager's remove entry (the third
/// word of the manager's table). It receives the manager and the
/// setting being destroyed.
pub type SettingManagerRemoveFn = fn(*mut u8, *mut u8);

/// Size in bytes of the manager block the lazy creation requests.
pub const SETTING_MANAGER_BLOCK_SIZE: u32 = 0x114;

/// The first byte a string member must carry for its block to be
/// released through the memory manager: 0x53 ('S').
pub const SETTING_STRING_RELEASE_TAG: u8 = 0x53;

/// The hooks the setting teardown calls out through.
pub struct SettingTeardownHooks {
    /// The memory manager's allocation entry, used only by the
    /// lazy manager creation.
    pub alloc: MemoryManagerAllocFn,
    /// The memory manager's release entry, used for the gated
    /// string member release.
    pub free: MemoryManagerFreeFn,
    /// The manager's remove entry.
    pub remove: SettingManagerRemoveFn,
}

/// The table words the setting teardown restores, plus the table
/// word stored into a freshly created manager.
pub struct SettingTableWords {
    /// The object's own table word, restored at offset 0 before
    /// any other effect.
    pub own_vtable: usize,
    /// The manager's table word, stored at offset 0 of a freshly
    /// allocated manager block.
    pub manager_vtable: usize,
    /// The shared setting base table word, restored at offset 0
    /// after the remove call.
    pub base_vtable: usize,
}

/// State of a templated setting. The destructor reads only the
/// string member at offset 0x08 and writes only the vtable word;
/// the proven extent is at least 0x0c bytes.
#[repr(C)]
pub struct SettingState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Bytes between the vtable word and the string member
    /// (offsets 0x04..0x08); the destructor never touches them.
    pub reserved_0x04: [u8; 4],
    /// String member (offset 0x08): a heap block pointer released
    /// through the memory manager when its first byte is the
    /// release tag. The slot itself is never written.
    pub string_value_0x08: *mut u8,
}

impl SettingState {
    /// An empty setting: no table word and a null string member.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 4],
            string_value_0x08: ptr::null_mut(),
        }
    }
}

/// Initialises a freshly allocated manager block, in the original
/// order: the word at offset 0x108 is cleared, the byte at offset
/// 0x04 is cleared, the words at offsets 0x10c and 0x110 are
/// cleared, and the manager's table word is stored at offset 0.
fn initialise_setting_manager(block: *mut u8, manager_vtable: usize) {
    // The caller guarantees `block` is a live manager block of
    // SETTING_MANAGER_BLOCK_SIZE bytes.
    unsafe {
        *(block.add(0x108) as *mut u32) = 0;
        *block.add(0x04) = 0;
        *(block.add(0x10c) as *mut u32) = 0;
        *(block.add(0x110) as *mut u32) = 0;
        *(block as *mut usize) = manager_vtable;
    }
}

/// The shared setting teardown. The steps run in exactly this
/// order:
///
/// 1. The own table word is restored at offset 0.
/// 2. The manager global is loaded. When it is null, a manager
///    block of [`SETTING_MANAGER_BLOCK_SIZE`] bytes is requested;
///    a non-null result is initialised, and the result — null or
///    not — is stored back into the global slot. A pre-existing
///    manager is used as-is and the slot is not rewritten.
/// 3. The manager's remove entry runs with the manager and this
///    setting. When step 2 left the manager null the original
///    faults here; the port still issues the call with the null
///    manager so the trace stays observable.
/// 4. The base table word is restored at offset 0.
/// 5. The string member at offset 0x08 is released through the
///    memory manager when it is non-null and its first byte is
///    [`SETTING_STRING_RELEASE_TAG`]. The slot is never written.
pub fn destroy_setting(
    state: &mut SettingState,
    tables: &SettingTableWords,
    manager_global: &mut *mut u8,
    hooks: &SettingTeardownHooks,
) {
    state.vtable = tables.own_vtable;
    let mut manager = *manager_global;
    if manager.is_null() {
        manager = (hooks.alloc)(SETTING_MANAGER_BLOCK_SIZE);
        if !manager.is_null() {
            initialise_setting_manager(manager, tables.manager_vtable);
        }
        *manager_global = manager;
    }
    (hooks.remove)(manager, state as *mut SettingState as *mut u8);
    state.vtable = tables.base_vtable;
    let string_value = state.string_value_0x08;
    if !string_value.is_null() {
        // The caller guarantees the member points at a live block
        // whose first byte can be read.
        let first_byte = unsafe { *string_value };
        if first_byte == SETTING_STRING_RELEASE_TAG {
            (hooks.free)(string_value);
        }
    }
}

/// Table words of the INI setting collection's setting member:
/// own table, manager table, and the shared setting base table.
pub const SETTING_INI_TABLES: SettingTableWords = SettingTableWords {
    own_vtable: 0xdb8684,
    manager_vtable: 0xdb84ec,
    base_vtable: 0xdb389c,
};

/// Table words of the blend setting collection's setting member:
/// own table, manager table, and the shared setting base table.
pub const SETTING_BLEND_TABLES: SettingTableWords = SettingTableWords {
    own_vtable: 0xde7728,
    manager_vtable: 0xde76f4,
    base_vtable: 0xdb389c,
};

/// Table words of the registry setting collection's setting
/// member: own table, manager table, and the shared setting base
/// table.
pub const SETTING_REG_TABLES: SettingTableWords = SettingTableWords {
    own_vtable: 0xe113bc,
    manager_vtable: 0xe11338,
    base_vtable: 0xdb389c,
};

/// Teardown of the INI setting collection's setting member; see
/// [`destroy_setting`] for the shared trace.
pub fn destroy_setting_t_ini(
    state: &mut SettingState,
    manager_global: &mut *mut u8,
    hooks: &SettingTeardownHooks,
) {
    destroy_setting(state, &SETTING_INI_TABLES, manager_global, hooks);
}

/// Teardown of the blend setting collection's setting member; see
/// [`destroy_setting`] for the shared trace. The blend trace in
/// the audit ledger omits the lazy manager creation and the gated
/// string release; the original body contains both, identically
/// to the other two collections.
pub fn destroy_setting_t_blend(
    state: &mut SettingState,
    manager_global: &mut *mut u8,
    hooks: &SettingTeardownHooks,
) {
    destroy_setting(state, &SETTING_BLEND_TABLES, manager_global, hooks);
}

/// Teardown of the registry setting collection's setting member;
/// see [`destroy_setting`] for the shared trace.
pub fn destroy_setting_t_reg(
    state: &mut SettingState,
    manager_global: &mut *mut u8,
    hooks: &SettingTeardownHooks,
) {
    destroy_setting(state, &SETTING_REG_TABLES, manager_global, hooks);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    /// One recorded hook event, in call order.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Event {
        Alloc(u32),
        Remove(usize, usize),
        Free(usize),
    }

    static EVENTS: Mutex<Vec<Event>> = Mutex::new(Vec::new());
    static ALLOC_RESULT: Mutex<usize> = Mutex::new(0);
    /// Address of the state under destruction, so hooks can observe
    /// the vtable word at the moment they run.
    static OBSERVED_STATE: Mutex<usize> = Mutex::new(0);
    static VTABLE_AT_REMOVE: Mutex<usize> = Mutex::new(0);
    static VTABLE_AT_FREE: Mutex<usize> = Mutex::new(0);
    static TEST_LOCK: Mutex<()> = Mutex::new(());

    fn recording_alloc(size: u32) -> *mut u8 {
        EVENTS.lock().unwrap().push(Event::Alloc(size));
        *ALLOC_RESULT.lock().unwrap() as *mut u8
    }

    fn recording_remove(manager: *mut u8, setting: *mut u8) {
        let observed = *OBSERVED_STATE.lock().unwrap();
        if observed != 0 {
            let state = unsafe { &*(observed as *const SettingState) };
            *VTABLE_AT_REMOVE.lock().unwrap() = state.vtable;
        }
        EVENTS
            .lock()
            .unwrap()
            .push(Event::Remove(manager as usize, setting as usize));
    }

    fn recording_free(block: *mut u8) {
        let observed = *OBSERVED_STATE.lock().unwrap();
        if observed != 0 {
            let state = unsafe { &*(observed as *const SettingState) };
            *VTABLE_AT_FREE.lock().unwrap() = state.vtable;
        }
        EVENTS.lock().unwrap().push(Event::Free(block as usize));
    }

    fn hooks() -> SettingTeardownHooks {
        SettingTeardownHooks {
            alloc: recording_alloc,
            free: recording_free,
            remove: recording_remove,
        }
    }

    fn reset(state: &SettingState, alloc_result: *mut u8) {
        EVENTS.lock().unwrap().clear();
        *ALLOC_RESULT.lock().unwrap() = alloc_result as usize;
        *OBSERVED_STATE.lock().unwrap() = state as *const SettingState as usize;
        *VTABLE_AT_REMOVE.lock().unwrap() = 0;
        *VTABLE_AT_FREE.lock().unwrap() = 0;
    }

    fn events() -> Vec<Event> {
        EVENTS.lock().unwrap().clone()
    }

    #[test]
    fn lazy_creation_initialises_and_publishes_manager() {
        let _guard = TEST_LOCK.lock().unwrap();
        let mut block = vec![0xaau8; SETTING_MANAGER_BLOCK_SIZE as usize + 16];
        // Pre-fill the fields the initialisation must clear, offset
        // by a guard word so the block base is not the Vec start.
        let base = unsafe { block.as_mut_ptr().add(8) };
        unsafe {
            *(base.add(0x108) as *mut u32) = 0xdead_beef;
            *base.add(0x04) = 0xcc;
            *(base.add(0x10c) as *mut u32) = 0xdead_beef;
            *(base.add(0x110) as *mut u32) = 0xdead_beef;
            *(base as *mut usize) = 0;
        }
        let mut state = SettingState::new();
        let mut global: *mut u8 = ptr::null_mut();
        reset(&state, base);
        destroy_setting_t_ini(&mut state, &mut global, &hooks());
        assert_eq!(global, base);
        unsafe {
            assert_eq!(*(base.add(0x108) as *const u32), 0);
            assert_eq!(*base.add(0x04), 0);
            assert_eq!(*(base.add(0x10c) as *const u32), 0);
            assert_eq!(*(base.add(0x110) as *const u32), 0);
            assert_eq!(*(base as *const usize), SETTING_INI_TABLES.manager_vtable);
        }
        assert_eq!(
            events(),
            vec![
                Event::Alloc(SETTING_MANAGER_BLOCK_SIZE),
                Event::Remove(base as usize, &state as *const SettingState as usize),
            ]
        );
        // The remove call ran while the own table word was stored.
        assert_eq!(*VTABLE_AT_REMOVE.lock().unwrap(), SETTING_INI_TABLES.own_vtable);
        assert_eq!(state.vtable, SETTING_INI_TABLES.base_vtable);
    }

    #[test]
    fn alloc_failure_publishes_null_and_still_calls_remove() {
        let _guard = TEST_LOCK.lock().unwrap();
        let mut state = SettingState::new();
        let mut global: *mut u8 = ptr::null_mut();
        reset(&state, ptr::null_mut());
        destroy_setting_t_ini(&mut state, &mut global, &hooks());
        assert!(global.is_null());
        assert_eq!(
            events(),
            vec![
                Event::Alloc(SETTING_MANAGER_BLOCK_SIZE),
                Event::Remove(0, &state as *const SettingState as usize),
            ]
        );
        assert_eq!(state.vtable, SETTING_INI_TABLES.base_vtable);
    }

    #[test]
    fn existing_manager_skips_creation() {
        let _guard = TEST_LOCK.lock().unwrap();
        let mut state = SettingState::new();
        let existing = 0x1000_4000usize as *mut u8;
        let mut global: *mut u8 = existing;
        reset(&state, ptr::null_mut());
        destroy_setting_t_reg(&mut state, &mut global, &hooks());
        assert_eq!(global, existing);
        assert_eq!(
            events(),
            vec![Event::Remove(
                existing as usize,
                &state as *const SettingState as usize
            )]
        );
        assert_eq!(*VTABLE_AT_REMOVE.lock().unwrap(), SETTING_REG_TABLES.own_vtable);
        assert_eq!(state.vtable, SETTING_REG_TABLES.base_vtable);
    }

    #[test]
    fn tagged_string_member_is_released_after_base_restore() {
        let _guard = TEST_LOCK.lock().unwrap();
        let mut text = vec![0x53u8, b'x', 0, 0];
        let member = text.as_mut_ptr();
        let mut state = SettingState::new();
        state.string_value_0x08 = member;
        let existing = 0x1000_4000usize as *mut u8;
        let mut global: *mut u8 = existing;
        reset(&state, ptr::null_mut());
        destroy_setting_t_blend(&mut state, &mut global, &hooks());
        assert_eq!(
            events(),
            vec![
                Event::Remove(existing as usize, &state as *const SettingState as usize),
                Event::Free(member as usize),
            ]
        );
        // The release ran after the base table word was restored,
        // and the slot itself was never written.
        assert_eq!(*VTABLE_AT_FREE.lock().unwrap(), SETTING_BLEND_TABLES.base_vtable);
        assert_eq!(state.string_value_0x08, member);
    }

    #[test]
    fn untagged_or_null_string_member_is_not_released() {
        let _guard = TEST_LOCK.lock().unwrap();
        let existing = 0x1000_4000usize as *mut u8;
        // First byte other than the release tag: no release.
        let mut text = vec![0x41u8, 0, 0, 0];
        let mut state = SettingState::new();
        state.string_value_0x08 = text.as_mut_ptr();
        let mut global: *mut u8 = existing;
        reset(&state, ptr::null_mut());
        destroy_setting_t_ini(&mut state, &mut global, &hooks());
        assert_eq!(
            events(),
            vec![Event::Remove(
                existing as usize,
                &state as *const SettingState as usize
            )]
        );
        // Null member: no release either.
        let mut state = SettingState::new();
        let mut global: *mut u8 = existing;
        reset(&state, ptr::null_mut());
        destroy_setting_t_ini(&mut state, &mut global, &hooks());
        assert_eq!(
            events(),
            vec![Event::Remove(
                existing as usize,
                &state as *const SettingState as usize
            )]
        );
    }

    #[test]
    fn lazy_creation_and_tagged_release_combine() {
        let _guard = TEST_LOCK.lock().unwrap();
        let mut block = vec![0u8; SETTING_MANAGER_BLOCK_SIZE as usize + 16];
        let base = unsafe { block.as_mut_ptr().add(8) };
        let mut text = vec![0x53u8, 0, 0, 0];
        let member = text.as_mut_ptr();
        let mut state = SettingState::new();
        state.string_value_0x08 = member;
        let mut global: *mut u8 = ptr::null_mut();
        reset(&state, base);
        destroy_setting_t_reg(&mut state, &mut global, &hooks());
        assert_eq!(
            events(),
            vec![
                Event::Alloc(SETTING_MANAGER_BLOCK_SIZE),
                Event::Remove(base as usize, &state as *const SettingState as usize),
                Event::Free(member as usize),
            ]
        );
    }

    #[test]
    fn per_collection_table_words() {
        assert_eq!(SETTING_INI_TABLES.own_vtable, 0xdb8684);
        assert_eq!(SETTING_INI_TABLES.manager_vtable, 0xdb84ec);
        assert_eq!(SETTING_BLEND_TABLES.own_vtable, 0xde7728);
        assert_eq!(SETTING_BLEND_TABLES.manager_vtable, 0xde76f4);
        assert_eq!(SETTING_REG_TABLES.own_vtable, 0xe113bc);
        assert_eq!(SETTING_REG_TABLES.manager_vtable, 0xe11338);
        // All three share the setting base table.
        assert_eq!(SETTING_INI_TABLES.base_vtable, 0xdb389c);
        assert_eq!(SETTING_BLEND_TABLES.base_vtable, 0xdb389c);
        assert_eq!(SETTING_REG_TABLES.base_vtable, 0xdb389c);
    }

    #[test]
    fn blend_and_reg_lazy_creation_use_their_own_manager_table() {
        let _guard = TEST_LOCK.lock().unwrap();
        for (tables, run) in [
            (SETTING_BLEND_TABLES, destroy_setting_t_blend as fn(&mut SettingState, &mut *mut u8, &SettingTeardownHooks)),
            (SETTING_REG_TABLES, destroy_setting_t_reg as fn(&mut SettingState, &mut *mut u8, &SettingTeardownHooks)),
        ] {
            let mut block = vec![0u8; SETTING_MANAGER_BLOCK_SIZE as usize + 16];
            let base = unsafe { block.as_mut_ptr().add(8) };
            let mut state = SettingState::new();
            let mut global: *mut u8 = ptr::null_mut();
            reset(&state, base);
            run(&mut state, &mut global, &hooks());
            assert_eq!(global, base);
            assert_eq!(unsafe { *(base as *const usize) }, tables.manager_vtable);
            assert_eq!(*VTABLE_AT_REMOVE.lock().unwrap(), tables.own_vtable);
            assert_eq!(state.vtable, tables.base_vtable);
        }
    }
}
