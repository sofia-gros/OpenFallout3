//! Lock-free container destructor core.
//!
//! Three destructor bodies of the lock-free container family are
//! modelled here, each as a state struct at the original field
//! widths plus a destroy function whose every external effect is a
//! caller-supplied hook or entry placed at its exact position in
//! the original trace. Apart from the vtable word, no body writes
//! any member slot: every pointer member is read, handed to its
//! release entry, and left holding its entry value.
//!
//! The pathing lock-free map body runs its clear-with-flag hook
//! first (the flag argument is fixed at one), then releases the
//! member at offset 0x0c through the memory manager, then releases
//! the member at offset 0x04 through the memory manager, and
//! finally restores the shared base table word. The second release
//! really is the offset 0x04 member: the body loads it through a
//! stack slot, which obscures the offset in a casual read, but the
//! field freed second is the one at offset 0x04, not offset 0x08.
//!
//! The IO task lock-free queue body has the same outer shape with
//! its own clear-with-flag hook: own table word, clear hook with
//! the flag fixed at one, the member at offset 0x10 released
//! through the memory manager, and the same shared base table word
//! the map body restores (both classes share that base).
//!
//! The IO task lock-free priority queue body is the plainest of
//! the three: it restores its own table word, walks its element
//! array from index zero up to the count at offset 0x08, and runs
//! the scalar deleting call (table slot zero, deleting flag one)
//! on every non-null element; the array block itself is then
//! released through the memory manager unconditionally. There is
//! no base table word and no base call.

use std::ptr;

/// Signature of the memory manager's block release entry. The
/// manager singleton is implicit on the callee side; the entry
/// receives only the block pointer, and the call is made whatever
/// value the pointer holds.
pub type MemoryManagerFreeFn = fn(*mut u8);

/// Signature of the pathing map's clear hook. The hook receives
/// the owner object and a flag word the body fixes at one.
pub type LockFreeMapClearFn = fn(*mut LockFreeMapPathingState, u32);

/// Signature of the IO task queue's clear hook. The hook receives
/// the owner object and a flag word the body fixes at one.
pub type LockFreeQueueClearFn = fn(*mut LockFreeQueueIoTaskState, u32);

/// Signature of the scalar deleting call stored at slot zero of
/// an IO task element's table. The call receives the element and
/// a deleting flag the body fixes at one.
pub type IoTaskScalarDeleteFn = fn(*mut LockFreeIoTaskElement, u32);

/// The caller-supplied hooks for the pathing map teardown.
pub struct LockFreeMapPathingHooks {
    /// The clear-with-flag hook, run before any member release.
    pub clear: LockFreeMapClearFn,
}

/// The table words restored by the pathing map teardown.
pub struct LockFreeMapPathingTableWords {
    /// The object's own table word, restored at offset 0 before
    /// any other effect.
    pub own_vtable: usize,
    /// The shared base table word, restored at offset 0 as the
    /// body's last step.
    pub base_vtable: usize,
}

/// State of the pathing lock-free map object. The destructor is
/// known to touch members up to offset 0x0c, so the modelled
/// extent is sixteen bytes: the table word, the member at offset
/// 0x04, one untouched word at offset 0x08, and the member at
/// offset 0x0c. The body reads the two pointer members and writes
/// only the table word.
#[repr(C)]
pub struct LockFreeMapPathingState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Member at offset 0x04; released through the memory manager
    /// second, after the offset 0x0c member. The slot is never
    /// written.
    pub second_release_0x04: *mut u8,
    /// Word at offset 0x08; the destructor never touches it.
    pub reserved_0x08: u32,
    /// Member at offset 0x0c; released through the memory manager
    /// first. The slot is never written.
    pub first_release_0x0c: *mut u8,
}

impl LockFreeMapPathingState {
    /// An empty object: no table word, a zeroed reserved word and
    /// both members null.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            second_release_0x04: ptr::null_mut(),
            reserved_0x08: 0,
            first_release_0x0c: ptr::null_mut(),
        }
    }
}

/// Teardown for the pathing lock-free map. The steps run in
/// exactly this order:
///
/// 1. The own table word is restored at offset 0.
/// 2. The clear hook runs on the object with its flag fixed
///    at one.
/// 3. The member at offset 0x0c is released through the memory
///    manager, unconditionally.
/// 4. The member at offset 0x04 is released through the memory
///    manager, unconditionally.
/// 5. The shared base table word is restored at offset 0.
///
/// No member slot is ever written, and there is no base call.
pub fn destroy_lock_free_map_pathing(
    state: &mut LockFreeMapPathingState,
    tables: &LockFreeMapPathingTableWords,
    hooks: &LockFreeMapPathingHooks,
    manager_free: MemoryManagerFreeFn,
) {
    state.vtable = tables.own_vtable;
    (hooks.clear)(state, 1);
    manager_free(state.first_release_0x0c);
    manager_free(state.second_release_0x04);
    state.vtable = tables.base_vtable;
}

/// The caller-supplied hooks for the IO task queue teardown.
pub struct LockFreeQueueIoTaskHooks {
    /// The clear-with-flag hook, run before the member release.
    pub clear: LockFreeQueueClearFn,
}

/// The table words restored by the IO task queue teardown.
pub struct LockFreeQueueIoTaskTableWords {
    /// The object's own table word, restored at offset 0 before
    /// any other effect.
    pub own_vtable: usize,
    /// The shared base table word, restored at offset 0 as the
    /// body's last step. It is the same word the pathing map
    /// body restores; the two classes share that base.
    pub base_vtable: usize,
}

/// State of the IO task lock-free queue object. The destructor is
/// known to touch the member at offset 0x10, so the modelled
/// extent is twenty bytes: the table word, a twelve-byte region
/// at offsets 0x04..0x10 the body never touches, and the member
/// at offset 0x10. The body reads that member and writes only
/// the table word.
#[repr(C)]
pub struct LockFreeQueueIoTaskState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Region at offsets 0x04..0x10; the destructor never
    /// touches it.
    pub reserved_0x04: [u8; 0x0c],
    /// Member at offset 0x10; released through the memory
    /// manager unconditionally. The slot is never written.
    pub buffer_0x10: *mut u8,
}

impl LockFreeQueueIoTaskState {
    /// An empty object: no table word, a zeroed reserved region
    /// and the member null.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 0x0c],
            buffer_0x10: ptr::null_mut(),
        }
    }
}

/// Teardown for the IO task lock-free queue. The steps run in
/// exactly this order:
///
/// 1. The own table word is restored at offset 0.
/// 2. The clear hook runs on the object with its flag fixed
///    at one.
/// 3. The member at offset 0x10 is released through the memory
///    manager, unconditionally.
/// 4. The shared base table word is restored at offset 0.
///
/// No member slot is ever written, and there is no base call.
pub fn destroy_lock_free_queue_io_task(
    state: &mut LockFreeQueueIoTaskState,
    tables: &LockFreeQueueIoTaskTableWords,
    hooks: &LockFreeQueueIoTaskHooks,
    manager_free: MemoryManagerFreeFn,
) {
    state.vtable = tables.own_vtable;
    (hooks.clear)(state, 1);
    manager_free(state.buffer_0x10);
    state.vtable = tables.base_vtable;
}

/// The table of an IO task element, reduced to the one slot the
/// priority queue teardown reads: slot zero, the scalar deleting
/// call.
#[repr(C)]
pub struct LockFreeIoTaskVtable {
    /// Slot zero: the scalar deleting call, invoked with the
    /// element and a deleting flag of one.
    pub scalar_delete: IoTaskScalarDeleteFn,
}

/// An IO task element as the priority queue teardown sees it:
/// its first word is the element's table pointer, and slot zero
/// of that table is the call run on the element.
#[repr(C)]
pub struct LockFreeIoTaskElement {
    /// Table pointer (offset 0 of the element).
    pub vtable: *const LockFreeIoTaskVtable,
}

/// The table words restored by the IO task priority queue
/// teardown.
pub struct LockFreePriorityQueueIoTaskTableWords {
    /// The object's own table word, restored at offset 0 before
    /// any other effect.
    pub own_vtable: usize,
}

/// State of the IO task lock-free priority queue object. The
/// modelled extent is twelve bytes: the table word, the element
/// array pointer at offset 0x04 and the element count at offset
/// 0x08. The body reads both members and writes only the table
/// word.
#[repr(C)]
pub struct LockFreePriorityQueueIoTaskState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Element array at offset 0x04; walked from index zero up
    /// to the count, then the array block itself is released
    /// through the memory manager. The slot is never written.
    pub elements_0x04: *mut *mut LockFreeIoTaskElement,
    /// Element count at offset 0x08; the walk runs while the
    /// index is below this count, compared unsigned.
    pub count_0x08: u32,
}

impl LockFreePriorityQueueIoTaskState {
    /// An empty object: no table word, a null element array and
    /// a zero count.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            elements_0x04: ptr::null_mut(),
            count_0x08: 0,
        }
    }
}

/// Teardown for the IO task lock-free priority queue. The steps
/// run in exactly this order:
///
/// 1. The own table word is restored at offset 0.
/// 2. For each index from zero up to the count at offset 0x08:
///    the element is loaded from the array at offset 0x04, and
///    if it is non-null the scalar deleting call at slot zero
///    of the element's own table runs on it with the deleting
///    flag fixed at one.
/// 3. The element array block is released through the memory
///    manager, unconditionally.
///
/// No member slot is ever written, and there is no base table
/// word and no base call.
pub fn destroy_lock_free_priority_queue_io_task(
    state: &mut LockFreePriorityQueueIoTaskState,
    tables: &LockFreePriorityQueueIoTaskTableWords,
    manager_free: MemoryManagerFreeFn,
) {
    state.vtable = tables.own_vtable;
    let mut index: u32 = 0;
    while index < state.count_0x08 {
        // The caller guarantees the array holds at least count
        // element slots with the modelled layout.
        let element = unsafe { *state.elements_0x04.add(index as usize) };
        if !element.is_null() {
            // The caller guarantees a non-null element points at
            // a live element whose table has the modelled slot
            // zero.
            let scalar_delete = unsafe { (*(*element).vtable).scalar_delete };
            scalar_delete(element, 1);
        }
        index += 1;
    }
    manager_free(state.elements_0x04 as *mut u8);
}

#[cfg(test)]
mod lock_free_dtor_tests {
    use super::*;
    use std::sync::Mutex;

    /// Ordered event log shared by the recording entries below.
    /// Each entry names the effect and the values it carried.
    static EVENTS: Mutex<Vec<String>> = Mutex::new(Vec::new());
    /// Serialises these tests, which share the recording entries.
    static TEST_LOCK: Mutex<()> = Mutex::new(());

    fn reset_events() {
        EVENTS.lock().unwrap().clear();
    }

    fn events() -> Vec<String> {
        EVENTS.lock().unwrap().clone()
    }

    fn recording_manager_free(block: *mut u8) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("manager_free:{}", block as usize));
    }

    /// Records the clear call together with the table word the
    /// object carries at that moment, pinning that the own table
    /// word was restored before the hook ran.
    fn recording_map_clear(owner: *mut LockFreeMapPathingState, flag: u32) {
        let table_word = unsafe { (*owner).vtable };
        EVENTS.lock().unwrap().push(format!(
            "map_clear:{}:{}:{}",
            owner as usize, flag, table_word
        ));
    }

    /// Records the clear call together with the table word the
    /// object carries at that moment, pinning that the own table
    /// word was restored before the hook ran.
    fn recording_queue_clear(owner: *mut LockFreeQueueIoTaskState, flag: u32) {
        let table_word = unsafe { (*owner).vtable };
        EVENTS.lock().unwrap().push(format!(
            "queue_clear:{}:{}:{}",
            owner as usize, flag, table_word
        ));
    }

    fn recording_element_delete(element: *mut LockFreeIoTaskElement, flag: u32) {
        EVENTS.lock().unwrap().push(format!(
            "element_delete:{}:{}",
            element as usize, flag
        ));
    }

    fn map_hooks() -> LockFreeMapPathingHooks {
        LockFreeMapPathingHooks {
            clear: recording_map_clear,
        }
    }

    fn map_tables() -> LockFreeMapPathingTableWords {
        LockFreeMapPathingTableWords {
            own_vtable: 0xe0282c,
            base_vtable: 0xdb7758,
        }
    }

    fn queue_hooks() -> LockFreeQueueIoTaskHooks {
        LockFreeQueueIoTaskHooks {
            clear: recording_queue_clear,
        }
    }

    fn queue_tables() -> LockFreeQueueIoTaskTableWords {
        LockFreeQueueIoTaskTableWords {
            own_vtable: 0xe89618,
            base_vtable: 0xdb7758,
        }
    }

    fn priority_queue_tables() -> LockFreePriorityQueueIoTaskTableWords {
        LockFreePriorityQueueIoTaskTableWords {
            own_vtable: 0xe89630,
        }
    }

    #[test]
    fn map_releases_second_member_then_first_member_in_trace_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut first_block = 0_u32;
        let mut second_block = 0_u32;
        let mut state = LockFreeMapPathingState::new();
        state.vtable = 0xdead;
        state.reserved_0x08 = 0x1234;
        state.first_release_0x0c = &mut first_block as *mut u32 as *mut u8;
        state.second_release_0x04 = &mut second_block as *mut u32 as *mut u8;
        let first = state.first_release_0x0c;
        let second = state.second_release_0x04;
        let state_ptr = &mut state as *mut LockFreeMapPathingState;
        destroy_lock_free_map_pathing(
            &mut state,
            &map_tables(),
            &map_hooks(),
            recording_manager_free,
        );
        assert_eq!(
            events(),
            vec![
                format!("map_clear:{}:1:{}", state_ptr as usize, 0xe0282c_usize),
                format!("manager_free:{}", first as usize),
                format!("manager_free:{}", second as usize),
            ]
        );
        // The base table word is the final state of offset 0, and
        // no member slot was written.
        assert_eq!(state.vtable, 0xdb7758);
        assert_eq!(state.reserved_0x08, 0x1234);
        assert_eq!(state.first_release_0x0c, first);
        assert_eq!(state.second_release_0x04, second);
    }

    #[test]
    fn map_with_both_members_null_still_releases_both() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = LockFreeMapPathingState::new();
        let state_ptr = &mut state as *mut LockFreeMapPathingState;
        destroy_lock_free_map_pathing(
            &mut state,
            &map_tables(),
            &map_hooks(),
            recording_manager_free,
        );
        assert_eq!(
            events(),
            vec![
                format!("map_clear:{}:1:{}", state_ptr as usize, 0xe0282c_usize),
                "manager_free:0".to_string(),
                "manager_free:0".to_string(),
            ]
        );
        assert_eq!(state.vtable, 0xdb7758);
    }

    #[test]
    fn map_with_only_offset_0x0c_member_set_releases_it_first() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut first_block = 0_u32;
        let mut state = LockFreeMapPathingState::new();
        state.first_release_0x0c = &mut first_block as *mut u32 as *mut u8;
        let first = state.first_release_0x0c;
        let state_ptr = &mut state as *mut LockFreeMapPathingState;
        destroy_lock_free_map_pathing(
            &mut state,
            &map_tables(),
            &map_hooks(),
            recording_manager_free,
        );
        assert_eq!(
            events(),
            vec![
                format!("map_clear:{}:1:{}", state_ptr as usize, 0xe0282c_usize),
                format!("manager_free:{}", first as usize),
                "manager_free:0".to_string(),
            ]
        );
        assert_eq!(state.first_release_0x0c, first);
        assert!(state.second_release_0x04.is_null());
    }

    #[test]
    fn map_with_only_offset_0x04_member_set_releases_it_second() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut second_block = 0_u32;
        let mut state = LockFreeMapPathingState::new();
        state.second_release_0x04 = &mut second_block as *mut u32 as *mut u8;
        let second = state.second_release_0x04;
        let state_ptr = &mut state as *mut LockFreeMapPathingState;
        destroy_lock_free_map_pathing(
            &mut state,
            &map_tables(),
            &map_hooks(),
            recording_manager_free,
        );
        assert_eq!(
            events(),
            vec![
                format!("map_clear:{}:1:{}", state_ptr as usize, 0xe0282c_usize),
                "manager_free:0".to_string(),
                format!("manager_free:{}", second as usize),
            ]
        );
        assert_eq!(state.second_release_0x04, second);
        assert!(state.first_release_0x0c.is_null());
    }

    #[test]
    fn queue_releases_its_member_between_clear_and_base_restore() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut buffer_block = 0_u32;
        let mut state = LockFreeQueueIoTaskState::new();
        state.vtable = 0xdead;
        state.reserved_0x04 = [0x5a; 0x0c];
        state.buffer_0x10 = &mut buffer_block as *mut u32 as *mut u8;
        let buffer = state.buffer_0x10;
        let state_ptr = &mut state as *mut LockFreeQueueIoTaskState;
        destroy_lock_free_queue_io_task(
            &mut state,
            &queue_tables(),
            &queue_hooks(),
            recording_manager_free,
        );
        assert_eq!(
            events(),
            vec![
                format!("queue_clear:{}:1:{}", state_ptr as usize, 0xe89618_usize),
                format!("manager_free:{}", buffer as usize),
            ]
        );
        assert_eq!(state.vtable, 0xdb7758);
        assert_eq!(state.reserved_0x04, [0x5a; 0x0c]);
        assert_eq!(state.buffer_0x10, buffer);
    }

    #[test]
    fn queue_with_null_member_still_releases_it() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = LockFreeQueueIoTaskState::new();
        let state_ptr = &mut state as *mut LockFreeQueueIoTaskState;
        destroy_lock_free_queue_io_task(
            &mut state,
            &queue_tables(),
            &queue_hooks(),
            recording_manager_free,
        );
        assert_eq!(
            events(),
            vec![
                format!("queue_clear:{}:1:{}", state_ptr as usize, 0xe89618_usize),
                "manager_free:0".to_string(),
            ]
        );
        assert_eq!(state.vtable, 0xdb7758);
        assert!(state.buffer_0x10.is_null());
    }

    #[test]
    fn queue_clear_hook_receives_the_object_and_flag_one() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = LockFreeQueueIoTaskState::new();
        state.vtable = 0xbeef;
        let state_ptr = &mut state as *mut LockFreeQueueIoTaskState;
        destroy_lock_free_queue_io_task(
            &mut state,
            &queue_tables(),
            &queue_hooks(),
            recording_manager_free,
        );
        // The single clear event names this object, flag one, and
        // the own table word that was restored before the call.
        assert_eq!(
            events().first().cloned(),
            Some(format!(
                "queue_clear:{}:1:{}",
                state_ptr as usize, 0xe89618_usize
            ))
        );
    }

    #[test]
    fn queue_restores_base_word_even_when_entry_word_is_the_base_word() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = LockFreeQueueIoTaskState::new();
        state.vtable = 0xdb7758;
        destroy_lock_free_queue_io_task(
            &mut state,
            &queue_tables(),
            &queue_hooks(),
            recording_manager_free,
        );
        // The own word was still stored first: the clear hook saw
        // it, and the base word is what remains afterwards.
        let state_ptr = &state as *const LockFreeQueueIoTaskState;
        assert_eq!(
            events().first().cloned(),
            Some(format!(
                "queue_clear:{}:1:{}",
                state_ptr as usize, 0xe89618_usize
            ))
        );
        assert_eq!(state.vtable, 0xdb7758);
    }

    #[test]
    fn priority_queue_deletes_each_non_null_element_in_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let vtable = LockFreeIoTaskVtable {
            scalar_delete: recording_element_delete,
        };
        let mut first_element = LockFreeIoTaskElement {
            vtable: &vtable as *const LockFreeIoTaskVtable,
        };
        let mut third_element = LockFreeIoTaskElement {
            vtable: &vtable as *const LockFreeIoTaskVtable,
        };
        let mut slots: [*mut LockFreeIoTaskElement; 3] = [
            &mut first_element as *mut LockFreeIoTaskElement,
            ptr::null_mut(),
            &mut third_element as *mut LockFreeIoTaskElement,
        ];
        let mut state = LockFreePriorityQueueIoTaskState::new();
        state.vtable = 0xdead;
        state.elements_0x04 = slots.as_mut_ptr();
        state.count_0x08 = 3;
        let array = state.elements_0x04;
        let first = slots[0];
        let third = slots[2];
        destroy_lock_free_priority_queue_io_task(
            &mut state,
            &priority_queue_tables(),
            recording_manager_free,
        );
        assert_eq!(
            events(),
            vec![
                format!("element_delete:{}:1", first as usize),
                format!("element_delete:{}:1", third as usize),
                format!("manager_free:{}", array as usize),
            ]
        );
        // Only the table word changed; the array slot and count
        // keep their entry values.
        assert_eq!(state.vtable, 0xe89630);
        assert_eq!(state.elements_0x04, array);
        assert_eq!(state.count_0x08, 3);
    }

    #[test]
    fn priority_queue_with_zero_count_releases_only_the_array() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut slot_block = 0_u32;
        let mut state = LockFreePriorityQueueIoTaskState::new();
        state.elements_0x04 =
            &mut slot_block as *mut u32 as *mut *mut LockFreeIoTaskElement;
        state.count_0x08 = 0;
        let array = state.elements_0x04;
        destroy_lock_free_priority_queue_io_task(
            &mut state,
            &priority_queue_tables(),
            recording_manager_free,
        );
        assert_eq!(
            events(),
            vec![format!("manager_free:{}", array as usize)]
        );
        assert_eq!(state.vtable, 0xe89630);
    }

    #[test]
    fn priority_queue_with_all_elements_null_deletes_none() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut slots: [*mut LockFreeIoTaskElement; 2] =
            [ptr::null_mut(), ptr::null_mut()];
        let mut state = LockFreePriorityQueueIoTaskState::new();
        state.elements_0x04 = slots.as_mut_ptr();
        state.count_0x08 = 2;
        let array = state.elements_0x04;
        destroy_lock_free_priority_queue_io_task(
            &mut state,
            &priority_queue_tables(),
            recording_manager_free,
        );
        assert_eq!(
            events(),
            vec![format!("manager_free:{}", array as usize)]
        );
        assert_eq!(state.count_0x08, 2);
    }

    #[test]
    fn priority_queue_with_null_array_and_zero_count_releases_null() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = LockFreePriorityQueueIoTaskState::new();
        destroy_lock_free_priority_queue_io_task(
            &mut state,
            &priority_queue_tables(),
            recording_manager_free,
        );
        assert_eq!(events(), vec!["manager_free:0".to_string()]);
        assert_eq!(state.vtable, 0xe89630);
        assert!(state.elements_0x04.is_null());
        assert_eq!(state.count_0x08, 0);
    }
}
