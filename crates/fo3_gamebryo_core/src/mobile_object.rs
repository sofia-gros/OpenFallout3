//! Mobile object state (RTTI class MobileObject): the moving
//! object base carries a float field at 0x28 whose getter takes
//! one float argument it ignores (the original's stack cleanup
//! covers that one argument).


/// Mobile object state. Its proven field is the float at 0x28.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct MobileObjectState {
    _pad_0x0: [u8; 40],
    /// Field at byte offset 0x28.
    pub field_0x28: f32,
    _pad_0x2c: [u8; 83],
    /// Field at byte offset 0x7f.
    pub field_0x7f: u8,
}

impl Default for MobileObjectState {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}

impl MobileObjectState {
    /// Float field at byte offset 0x28; takes one float argument the original ignores.
    pub fn field_0x28(&self, _arg: f32) -> f32 {
        self.field_0x28
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mobile_object_field() {
        let mut s = MobileObjectState::default();
        s.field_0x28 = 2.75;
        assert_eq!(s.field_0x28(123.5), 2.75);
        assert_eq!(std::mem::size_of::<MobileObjectState>(), 0x80);
    }
}

/// Projectile state (RTTI class Projectile, the base of the beam, flame, grenade, missile and magic projectile family). Its proven field is the unsigned dword at 0x118.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ProjectileState {
    _pad_0x0: [u8; 280],
    /// Field at byte offset 0x118.
    pub field_0x118: u32,
    _pad_0x11c: [u8; 36],
}

impl Default for ProjectileState {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}

impl ProjectileState {
    /// Unsigned dword field at byte offset 0x118.
    pub fn field_0x118(&self) -> u32 {
        self.field_0x118
    }
}

#[cfg(test)]
mod acc4_tests {
    use super::*;

    #[test]
    fn projectile_unsigned_dword_field() {
        let mut s = ProjectileState::default();
        s.field_0x118 = 0xdead_beef;
        assert_eq!(s.field_0x118(), 0xdead_beef);
        assert_eq!(std::mem::offset_of!(ProjectileState, field_0x118), 0x118);
        assert_eq!(std::mem::size_of::<ProjectileState>(), 0x140);
    }
}

impl MobileObjectState {
    /// Stores the byte argument into the field at byte offset 0x7f.
    pub fn set_field_0x7f(&mut self, value: u8) {
        self.field_0x7f = value;
    }
}

#[cfg(test)]
mod gen_setters_tests {
    use super::*;
    #[test]
    fn mobileobjectstate_setters() {
        let mut s = MobileObjectState::default();
        s.set_field_0x7f(0xa5);
        assert_eq!(s.field_0x7f, 0xa5);
        assert_eq!(std::mem::offset_of!(MobileObjectState, field_0x7f), 0x7f);
    }
}

/// External effects of the mobile object's teardown, supplied by the
/// caller because they act on objects outside this state: the global
/// manager that tracks live mobile objects, the extra object the
/// state points to, and the base reference-object teardown. Each
/// entry is invoked at exactly the point the original invokes the
/// corresponding effect, in the order documented on
/// `MobileObjectState::destroy`.
pub struct MobileObjectTeardownHooks {
    /// Removes this object from the global manager's tracking.
    pub unregister_from_manager: fn(*mut MobileObjectState),
    /// Releases the object referenced by the field at offset 0x3c.
    pub release_field_0x3c_object: fn(*mut MobileObjectState),
    /// Removes this object from the manager's per-extra tracking,
    /// passing the extra object's dword at offset 0x28.
    pub unregister_extra_value: fn(*mut MobileObjectState, u32),
    /// Runs the extra object's deleting destructor.
    pub delete_extra: fn(*mut u8),
    /// Runs the base reference-object teardown on this object.
    pub destroy_base: fn(*mut MobileObjectState),
}

impl MobileObjectState {
    /// The mobile object's destructor body, in trace order:
    ///
    /// 1. Restore the primary table word at offset 0 and the
    ///    secondary table word at offset 0x18, unconditionally.
    /// 2. Only when bit 14 of the flags dword at offset 0x08 is
    ///    clear: unregister from the manager; then, only when
    ///    `global_object_flag_clear` holds, release the object at
    ///    offset 0x3c; then, when the extra pointer at offset 0x60
    ///    is non-null, unregister the extra's value (the dword at
    ///    the extra's offset 0x28) from the manager.
    /// 3. When the extra pointer is non-null, run the extra's
    ///    deleting destructor (whether or not step 2 ran).
    /// 4. When the byte at offset 0x79 is non-zero, store zero into
    ///    the dword at offset 0x3c.
    /// 5. Run the base teardown.
    ///
    /// The table words and the extra pointer are pointer-width
    /// values in this port's layout (the original's 32-bit words
    /// widened, as elsewhere in the port). The caller guarantees the
    /// extra pointer, when non-null, points at a live extra object
    /// with a readable dword at offset 0x28.
    pub fn destroy(
        &mut self,
        own_vtable: usize,
        secondary_vtable: usize,
        global_object_flag_clear: bool,
        hooks: &MobileObjectTeardownHooks,
    ) {
        let state = self as *mut MobileObjectState;
        unsafe {
            let base = state as *mut u8;
            (base as *mut usize).write(own_vtable);
            (base.add(0x18) as *mut usize).write(secondary_vtable);
            let flags = (base.add(8) as *const u32).read();
            if (flags >> 14) & 1 == 0 {
                (hooks.unregister_from_manager)(state);
                if global_object_flag_clear {
                    (hooks.release_field_0x3c_object)(state);
                }
                let extra = (base.add(0x60) as *const *mut u8).read();
                if !extra.is_null() {
                    let value = (extra.add(0x28) as *const u32).read();
                    (hooks.unregister_extra_value)(state, value);
                }
            }
            let extra = (base.add(0x60) as *const *mut u8).read();
            if !extra.is_null() {
                (hooks.delete_extra)(extra);
            }
            if (base.add(0x79) as *const u8).read() != 0 {
                (base.add(0x3c) as *mut u32).write(0);
            }
            (hooks.destroy_base)(state);
        }
    }
}

#[cfg(test)]
mod fam4_1b_dtor_tests {
    use super::*;
    use std::sync::Mutex;

    static EVENTS: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());
    static EXTRA_VALUES: Mutex<Vec<u32>> = Mutex::new(Vec::new());
    static DELETED_EXTRAS: Mutex<Vec<usize>> = Mutex::new(Vec::new());
    static TEST_LOCK: Mutex<()> = Mutex::new(());

    fn record(event: &'static str) {
        EVENTS.lock().unwrap().push(event);
    }

    fn hook_unregister(_state: *mut MobileObjectState) {
        record("unregister");
    }
    fn hook_release_field_0x3c(_state: *mut MobileObjectState) {
        record("release_0x3c");
    }
    fn hook_unregister_extra(_state: *mut MobileObjectState, value: u32) {
        record("unregister_extra");
        EXTRA_VALUES.lock().unwrap().push(value);
    }
    fn hook_delete_extra(extra: *mut u8) {
        record("delete_extra");
        DELETED_EXTRAS.lock().unwrap().push(extra as usize);
    }
    fn hook_destroy_base(_state: *mut MobileObjectState) {
        record("base");
    }

    fn hooks() -> MobileObjectTeardownHooks {
        MobileObjectTeardownHooks {
            unregister_from_manager: hook_unregister,
            release_field_0x3c_object: hook_release_field_0x3c,
            unregister_extra_value: hook_unregister_extra,
            delete_extra: hook_delete_extra,
            destroy_base: hook_destroy_base,
        }
    }

    fn reset_events() {
        EVENTS.lock().unwrap().clear();
        EXTRA_VALUES.lock().unwrap().clear();
        DELETED_EXTRAS.lock().unwrap().clear();
    }

    fn events() -> Vec<&'static str> {
        EVENTS.lock().unwrap().clone()
    }

    /// Writes a dword into the state at a byte offset, the way the
    /// original layout carries it.
    unsafe fn write_dword(state: &mut MobileObjectState, offset: usize, value: u32) {
        let base = state as *mut MobileObjectState as *mut u8;
        (base.add(offset) as *mut u32).write(value);
    }

    /// Writes a pointer into the state at a byte offset, at pointer
    /// width.
    unsafe fn write_pointer(state: &mut MobileObjectState, offset: usize, value: *mut u8) {
        let base = state as *mut MobileObjectState as *mut u8;
        (base.add(offset) as *mut *mut u8).write(value);
    }

    unsafe fn read_word(state: &MobileObjectState, offset: usize) -> usize {
        let base = state as *const MobileObjectState as *const u8;
        (base.add(offset) as *const usize).read()
    }

    unsafe fn read_dword(state: &MobileObjectState, offset: usize) -> u32 {
        let base = state as *const MobileObjectState as *const u8;
        (base.add(offset) as *const u32).read()
    }

    #[test]
    fn destroy_full_trace_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut extra_block = [0_u8; 0x2c];
        unsafe {
            (extra_block.as_mut_ptr().add(0x28) as *mut u32).write(0x1234_5678);
        }
        let extra_ptr = extra_block.as_mut_ptr();
        let mut s = MobileObjectState::default();
        unsafe {
            write_dword(&mut s, 0x3c, 0x77);
            write_pointer(&mut s, 0x60, extra_ptr);
            let base = &mut s as *mut MobileObjectState as *mut u8;
            (base.add(0x79) as *mut u8).write(1);
        }
        s.destroy(0xAAAA_0001, 0xAAAA_0002, true, &hooks());
        assert_eq!(
            events(),
            vec!["unregister", "release_0x3c", "unregister_extra", "delete_extra", "base"]
        );
        assert_eq!(*EXTRA_VALUES.lock().unwrap(), vec![0x1234_5678]);
        assert_eq!(*DELETED_EXTRAS.lock().unwrap(), vec![extra_ptr as usize]);
        unsafe {
            // Both table words restored, and the 0x79 byte caused
            // the dword at 0x3c to be zeroed.
            assert_eq!(read_word(&s, 0), 0xAAAA_0001);
            assert_eq!(read_word(&s, 0x18), 0xAAAA_0002);
            assert_eq!(read_dword(&s, 0x3c), 0);
        }
    }

    #[test]
    fn destroy_with_flag_bit_14_set_skips_manager_block() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut extra_block = [0_u8; 0x2c];
        let extra_ptr = extra_block.as_mut_ptr();
        let mut s = MobileObjectState::default();
        unsafe {
            write_dword(&mut s, 8, 1 << 14);
            write_dword(&mut s, 0x3c, 0x77);
            write_pointer(&mut s, 0x60, extra_ptr);
        }
        s.destroy(0xBBBB_0001, 0xBBBB_0002, true, &hooks());
        // The manager block is skipped, but the extra is still
        // deleted and the base teardown still runs. The byte at
        // 0x79 is zero, so the dword at 0x3c keeps its value.
        assert_eq!(events(), vec!["delete_extra", "base"]);
        unsafe {
            assert_eq!(read_dword(&s, 0x3c), 0x77);
            assert_eq!(read_word(&s, 0), 0xBBBB_0001);
            assert_eq!(read_word(&s, 0x18), 0xBBBB_0002);
        }
    }

    #[test]
    fn destroy_with_global_flag_set_skips_field_release() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut s = MobileObjectState::default();
        s.destroy(0xCCCC_0001, 0xCCCC_0002, false, &hooks());
        // No extra pointer: no extra unregistration and no extra
        // deletion; the global flag suppresses only the 0x3c release.
        assert_eq!(events(), vec!["unregister", "base"]);
    }

    #[test]
    fn destroy_with_extra_but_global_flag_set() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut extra_block = [0_u8; 0x2c];
        unsafe {
            (extra_block.as_mut_ptr().add(0x28) as *mut u32).write(9);
        }
        let extra_ptr = extra_block.as_mut_ptr();
        let mut s = MobileObjectState::default();
        unsafe {
            write_pointer(&mut s, 0x60, extra_ptr);
            let base = &mut s as *mut MobileObjectState as *mut u8;
            (base.add(0x79) as *mut u8).write(1);
            write_dword(&mut s, 0x3c, 0x55);
        }
        s.destroy(0xDDDD_0001, 0xDDDD_0002, false, &hooks());
        assert_eq!(events(), vec!["unregister", "unregister_extra", "delete_extra", "base"]);
        assert_eq!(*EXTRA_VALUES.lock().unwrap(), vec![9]);
        unsafe {
            assert_eq!(read_dword(&s, 0x3c), 0);
        }
    }
}

// ---------------------------------------------------------------------------
// F4-M6b additions: the projectile destructor body. The body works
// on the raw object words at their proven offsets (the proven
// scalar field keeps its storage type; the teardown reads and
// writes the same words as 32-bit values), and every effect
// outside this state is a caller-supplied hook, one per distinct
// external call in the original trace, at its exact position.
// Several zero stores sit inside their non-null branch in the
// original body; those placements are reproduced exactly.
// ---------------------------------------------------------------------------

/// Reads one 32-bit word of an object at a byte offset.
unsafe fn teardown_read_word(base: *const u8, offset: usize) -> u32 {
    (base.add(offset) as *const u32).read_unaligned()
}

/// Writes one 32-bit word of an object at a byte offset.
unsafe fn teardown_write_word(base: *mut u8, offset: usize, value: u32) {
    (base.add(offset) as *mut u32).write_unaligned(value);
}

/// External effects of the projectile teardown.
pub struct ProjectileTeardownHooks {
    /// Frees one block through the memory manager.
    pub free_memory: fn(u32),
    /// Releases one list-owner object (the owner first drains the
    /// list it points at and the list inside that target, then the
    /// caller frees the owner itself).
    pub release_list_owner: fn(u32),
    /// Destroys the intrusive list whose head is the argument: the
    /// head is either an embedded head address or a stored node
    /// value, exactly as the original passes it.
    pub destroy_list_head: fn(*mut u8),
    /// Reads the {data, next} words of one external list node.
    pub read_list_node: fn(u32) -> (u32, u32),
    /// Stores the next word of one external list node.
    pub write_list_node_next: fn(u32, u32),
    /// Reads one 32-bit word of an external object at a byte
    /// offset.
    pub read_object_word: fn(u32, u32) -> u32,
    /// Stores one 32-bit word of an external object at a byte
    /// offset.
    pub write_object_word: fn(u32, u32, u32),
    /// Checked reference release: decrements the count at offset 4
    /// of the object and, when it reaches zero, calls the table
    /// entry at offset 4.
    pub checked_decref: fn(u32),
    /// Derives the data object of the process this projectile
    /// belongs to: when this object is the current process's
    /// projectile, the current process's data at its offset 0x248;
    /// otherwise the data at offset 0x14 of the object stored at
    /// this object's offset 0x5c, or zero when that member is
    /// zero. The original derives it afresh at each of the three
    /// uses in the chain, and this hook is called at each use.
    pub resolve_process_data: fn(*mut ProjectileState) -> u32,
    /// Calls the process data object's table entry at offset 0x0c
    /// and returns its result.
    pub process_data_virtual: fn(u32) -> u32,
    /// Reports whether a process data result is the recognised
    /// process kind.
    pub is_recognised_process_result: fn(u32) -> bool,
    /// Returns the global current-process object for this
    /// projectile.
    pub current_process_object: fn(*mut ProjectileState) -> u32,
    /// Calls the process object's table entry at offset 0x0c and
    /// returns its result.
    pub process_object_virtual: fn(u32) -> u32,
    /// Submits one process result value.
    pub submit_process_result: fn(u32),
    /// The global notification call (arguments 0, 1).
    pub notify_global_state: fn(*mut ProjectileState, u32, u32),
    /// Reports whether one sound handle (addressed by its first
    /// word) is valid.
    pub sound_handle_is_valid: fn(*mut u8) -> bool,
    /// Stops one sound handle.
    pub sound_handle_stop: fn(*mut u8),
    /// Releases one sound handle.
    pub sound_handle_release: fn(*mut u8),
    /// Reports whether the first tracked global slot holds this
    /// projectile.
    pub first_tracked_is_self: fn(*mut ProjectileState) -> bool,
    /// Clears the first tracked global slot (called with 0).
    pub clear_first_tracked: fn(),
    /// Reports whether the second tracked global slot holds this
    /// projectile.
    pub second_tracked_is_self: fn(*mut ProjectileState) -> bool,
    /// Clears the second tracked global slot (called with 0).
    pub clear_second_tracked: fn(),
    /// Removes this projectile from the global list (the call
    /// receives a cell holding this object).
    pub remove_from_global_list: fn(*mut ProjectileState),
    /// Reports whether the actor object is active (its table entry
    /// at offset 0x100 returns true).
    pub actor_is_active: fn(u32) -> bool,
    /// Disables one object (its table entry at offset 0x380,
    /// called with 0).
    pub disable_object: fn(u32),
    /// Issues the command on the actor object: the actor's table
    /// entry at offset 0x17c is called with the base word stored
    /// at this object's offset 0x1c followed by the constant
    /// arguments 0, 1, 0, 0, 0, 0, 0, 1, 0.
    pub actor_issue_command: fn(u32, u32),
    /// Unregisters one handle value from the global handle
    /// registry.
    pub unregister_handle: fn(u32),
    /// Releases the resource stored at offset 0x1c of one list
    /// entry.
    pub release_entry_resource: fn(u32),
    /// Reports whether the game is exiting (the shutdown byte is
    /// set).
    pub game_is_exiting: fn() -> bool,
    /// Runs the shutdown-gated state update with the argument 0.
    pub update_projectile_state: fn(*mut ProjectileState, u32),
    /// Unregisters this projectile from the global manager.
    pub unregister_from_global_manager: fn(*mut ProjectileState),
    /// Resets the object whose value is stored at offset 0x118
    /// (the call runs on that stored value itself).
    pub reset_handle_object: fn(u32),
    /// Runs the base mobile-object teardown on this object.
    pub destroy_base: fn(*mut ProjectileState),
}

impl ProjectileState {
    /// The projectile destructor body, in trace order. The
    /// forward body is followed by the compiler member-destructor
    /// tail (descending teardown states) and finally the base
    /// mobile-object teardown.
    ///
    /// The embedded list head lives at offset 0x80 (data word at
    /// 0x80, next word at 0x84): the forward body drains it
    /// inline, and the tail phase destroys the same head again —
    /// there is no second head.
    pub fn destroy(&mut self, vtable_words: [u32; 2], hooks: &ProjectileTeardownHooks) {
        let state = self as *mut ProjectileState;
        let base = state as *mut u8;
        unsafe {
            // Two table resets.
            teardown_write_word(base, 0x00, vtable_words[0]);
            teardown_write_word(base, 0x18, vtable_words[1]);
            // List-owner pointer at 0x13c: released and freed;
            // the zero store is unconditional.
            let owner = teardown_read_word(base, 0x13c);
            if owner != 0 {
                (hooks.release_list_owner)(owner);
                (hooks.free_memory)(owner);
            }
            teardown_write_word(base, 0x13c, 0);
            // Current-process chain: when the derived process
            // data is non-zero, call its table entry at 0x0c
            // twice (re-deriving the data each time); when the
            // second result is the recognised kind, submit the
            // result of the same table entry on the global
            // current-process object.
            let process_data = (hooks.resolve_process_data)(state);
            if process_data != 0 {
                let first = (hooks.process_data_virtual)((hooks.resolve_process_data)(state));
                if first != 0 {
                    let second =
                        (hooks.process_data_virtual)((hooks.resolve_process_data)(state));
                    if (hooks.is_recognised_process_result)(second) {
                        let object = (hooks.current_process_object)(state);
                        let result = (hooks.process_object_virtual)(object);
                        (hooks.submit_process_result)(result);
                    }
                }
            }
            // Global notification.
            (hooks.notify_global_state)(state, 0, 1);
            // Sound handle at 0x12c: when valid, stop it, then
            // release it only when it is still valid.
            let handle = base.add(0x12c);
            if (hooks.sound_handle_is_valid)(handle) {
                (hooks.sound_handle_stop)(handle);
                if (hooks.sound_handle_is_valid)(handle) {
                    (hooks.sound_handle_release)(handle);
                }
            }
            // Sound handle at 0x120: gated on the base object at
            // 0x1c being non-null with bit 7 of its flags word at
            // offset 0x60 clear; stopped and released with no
            // validity pre-check.
            let base_object = teardown_read_word(base, 0x1c);
            if base_object != 0 {
                let base_flags = (hooks.read_object_word)(base_object, 0x60);
                if (base_flags >> 7) & 1 == 0 {
                    let handle = base.add(0x120);
                    (hooks.sound_handle_stop)(handle);
                    (hooks.sound_handle_release)(handle);
                }
            }
            // Tracked global slots holding this projectile are
            // cleared.
            if (hooks.first_tracked_is_self)(state) {
                (hooks.clear_first_tracked)();
            }
            if (hooks.second_tracked_is_self)(state) {
                (hooks.clear_second_tracked)();
            }
            // Bit 7 of the flags word at 0xc0: remove this
            // projectile from the global list.
            let flags = teardown_read_word(base, 0xc0);
            if (flags >> 7) & 1 == 1 {
                (hooks.remove_from_global_list)(state);
            }
            // Bit 10 of the same flags word, with the actor
            // pointer at 0xf8 non-null: when the actor is active
            // and its object at offset 0x60 is non-null, disable
            // that object; then, unconditionally within this
            // gate, issue the command on the actor with the base
            // word at 0x1c.
            let flags = teardown_read_word(base, 0xc0);
            if (flags >> 10) & 1 == 1 {
                let actor = teardown_read_word(base, 0xf8);
                if actor != 0 {
                    if (hooks.actor_is_active)(actor) {
                        let target = (hooks.read_object_word)(actor, 0x60);
                        if target != 0 {
                            (hooks.disable_object)(target);
                        }
                    }
                    let base_word = teardown_read_word(base, 0x1c);
                    (hooks.actor_issue_command)(actor, base_word);
                }
            }
            // Handle pointer at 0x10c: unregister it, reload it,
            // and on the reload-non-null path run the checked
            // release and zero the member.
            let handle = teardown_read_word(base, 0x10c);
            if handle != 0 {
                (hooks.unregister_handle)(handle);
                let reloaded = teardown_read_word(base, 0x10c);
                if reloaded != 0 {
                    (hooks.checked_decref)(reloaded);
                    teardown_write_word(base, 0x10c, 0);
                }
            }
            // Embedded list head at 0x80: inline splice drain.
            // While the head has an item or a next node: release
            // the item's resource at its offset 0x1c, zero that
            // word and free the item; then splice the next node
            // into the head (the node's own next word is zeroed,
            // the node is list-destroyed and freed), or, with no
            // next node, zero the head's item word.
            loop {
                let data = teardown_read_word(base, 0x80);
                let next = teardown_read_word(base, 0x84);
                if data == 0 && next == 0 {
                    break;
                }
                if data != 0 {
                    let resource = (hooks.read_object_word)(data, 0x1c);
                    if resource != 0 {
                        (hooks.release_entry_resource)(resource);
                    }
                    (hooks.write_object_word)(data, 0x1c, 0);
                    (hooks.free_memory)(data);
                }
                if next != 0 {
                    let (next_data, next_next) = (hooks.read_list_node)(next);
                    teardown_write_word(base, 0x80, next_data);
                    teardown_write_word(base, 0x84, next_next);
                    (hooks.write_list_node_next)(next, 0);
                    (hooks.destroy_list_head)(next as *mut u8);
                    (hooks.free_memory)(next);
                } else {
                    teardown_write_word(base, 0x80, 0);
                }
            }
            // Shutdown-gated pair: only when the game is not
            // exiting.
            if !(hooks.game_is_exiting)() {
                (hooks.update_projectile_state)(state, 0);
                (hooks.unregister_from_global_manager)(state);
            }
            // Wrapper pointer at 0x138: the checked release of
            // its inner object at offset 4, then the wrapper is
            // freed; the zero store is inside the non-null
            // branch.
            let wrapper = teardown_read_word(base, 0x138);
            if wrapper != 0 {
                let inner = (hooks.read_object_word)(wrapper, 0x04);
                if inner != 0 {
                    (hooks.checked_decref)(inner);
                }
                (hooks.free_memory)(wrapper);
                teardown_write_word(base, 0x138, 0);
            }
            // Smart pointer at 0x114: checked release; the zero
            // store is on the non-null path only.
            let smart = teardown_read_word(base, 0x114);
            if smart != 0 {
                (hooks.checked_decref)(smart);
                teardown_write_word(base, 0x114, 0);
            }
            // Handle object at 0x118: reset on its stored value;
            // the zero store is on the non-null path only.
            let handle_object = teardown_read_word(base, 0x118);
            if handle_object != 0 {
                (hooks.reset_handle_object)(handle_object);
                teardown_write_word(base, 0x118, 0);
            }
            // Tail phase, descending teardown states: the 0x118
            // reset and the 0x114 / 0x10c checked releases re-run
            // (no-ops, because the forward steps zeroed those
            // members), then the list head at 0x80 is destroyed a
            // second time — the same head the forward drain used.
            let handle_object = teardown_read_word(base, 0x118);
            if handle_object != 0 {
                (hooks.reset_handle_object)(handle_object);
            }
            let smart = teardown_read_word(base, 0x114);
            if smart != 0 {
                (hooks.checked_decref)(smart);
            }
            let handle = teardown_read_word(base, 0x10c);
            if handle != 0 {
                (hooks.checked_decref)(handle);
            }
            (hooks.destroy_list_head)(base.add(0x80));
            // Base mobile-object teardown.
            (hooks.destroy_base)(state);
        }
    }
}

#[cfg(test)]
mod fam4_m6b_projectile_tests {
    use super::*;
    use std::sync::Mutex;

    static EVENTS: Mutex<Vec<String>> = Mutex::new(Vec::new());
    static TEST_LOCK: Mutex<()> = Mutex::new(());
    static NODES: Mutex<Vec<(u32, (u32, u32))>> = Mutex::new(Vec::new());
    static WORDS: Mutex<Vec<(u32, u32, u32)>> = Mutex::new(Vec::new());
    static PROCESS_DATA: Mutex<u32> = Mutex::new(0);
    static PD_RESULTS: Mutex<Vec<u32>> = Mutex::new(Vec::new());
    static RECOGNISED: Mutex<bool> = Mutex::new(false);
    static PROCESS_OBJECT: Mutex<u32> = Mutex::new(0);
    static PO_RESULT: Mutex<u32> = Mutex::new(0);
    static TRACKED_FIRST: Mutex<bool> = Mutex::new(false);
    static TRACKED_SECOND: Mutex<bool> = Mutex::new(false);
    static EXITING: Mutex<bool> = Mutex::new(false);
    static ACTOR_ACTIVE: Mutex<bool> = Mutex::new(false);
    static SOUND_ANSWERS: Mutex<Vec<bool>> = Mutex::new(Vec::new());
    static ENQUEUE_ON_UNREGISTER: Mutex<u32> = Mutex::new(0);

    fn log(event: String) {
        EVENTS.lock().unwrap().push(event);
    }

    fn events() -> Vec<String> {
        EVENTS.lock().unwrap().clone()
    }

    fn reset() {
        EVENTS.lock().unwrap().clear();
        NODES.lock().unwrap().clear();
        WORDS.lock().unwrap().clear();
        *PROCESS_DATA.lock().unwrap() = 0;
        PD_RESULTS.lock().unwrap().clear();
        *RECOGNISED.lock().unwrap() = false;
        *PROCESS_OBJECT.lock().unwrap() = 0;
        *PO_RESULT.lock().unwrap() = 0;
        *TRACKED_FIRST.lock().unwrap() = false;
        *TRACKED_SECOND.lock().unwrap() = false;
        *EXITING.lock().unwrap() = false;
        *ACTOR_ACTIVE.lock().unwrap() = false;
        SOUND_ANSWERS.lock().unwrap().clear();
        *ENQUEUE_ON_UNREGISTER.lock().unwrap() = 0;
    }

    fn set_node(node: u32, data: u32, next: u32) {
        NODES.lock().unwrap().push((node, (data, next)));
    }

    fn set_ext_word(object: u32, offset: u32, value: u32) {
        WORDS.lock().unwrap().push((object, offset, value));
    }

    fn set_word(state: *mut u8, offset: usize, value: u32) {
        unsafe { teardown_write_word(state, offset, value) }
    }

    fn get_word(state: *const u8, offset: usize) -> u32 {
        unsafe { teardown_read_word(state, offset) }
    }

    // -- hooks ---------------------------------------------------------------

    fn p_free(value: u32) {
        log(format!("free:{value:#x}"));
    }
    fn p_release_owner(value: u32) {
        log(format!("release_owner:{value:#x}"));
    }
    fn p_list_head(head: *mut u8) {
        log(format!("list_head:{}", head as usize));
    }
    fn p_list_head_probe(head: *mut u8) {
        unsafe {
            let data = teardown_read_word(head, 0);
            let next = teardown_read_word(head, 4);
            log(format!("list_head:{}:{data:#x}:{next:#x}", head as usize));
        }
    }
    fn p_read_node(node: u32) -> (u32, u32) {
        NODES
            .lock()
            .unwrap()
            .iter()
            .find(|(n, _)| *n == node)
            .map(|(_, words)| *words)
            .unwrap_or((0, 0))
    }
    fn p_write_next(node: u32, next: u32) {
        log(format!("node_next:{node:#x}={next:#x}"));
        let mut nodes = NODES.lock().unwrap();
        if let Some(entry) = nodes.iter_mut().find(|(n, _)| *n == node) {
            entry.1 .1 = next;
        }
    }
    fn p_read_word(object: u32, offset: u32) -> u32 {
        WORDS
            .lock()
            .unwrap()
            .iter()
            .find(|(o, f, _)| *o == object && *f == offset)
            .map(|(_, _, v)| *v)
            .unwrap_or(0)
    }
    fn p_write_word(object: u32, offset: u32, value: u32) {
        log(format!("wwrite:{object:#x}:{offset:#x}:{value:#x}"));
        let mut words = WORDS.lock().unwrap();
        if let Some(entry) = words.iter_mut().find(|(o, f, _)| *o == object && *f == offset) {
            entry.2 = value;
        } else {
            words.push((object, offset, value));
        }
    }
    fn p_checked(value: u32) {
        log(format!("checked:{value:#x}"));
    }
    fn p_resolve(_state: *mut ProjectileState) -> u32 {
        log("resolve".to_string());
        *PROCESS_DATA.lock().unwrap()
    }
    fn p_pd_virtual(data: u32) -> u32 {
        log(format!("pd_virtual:{data:#x}"));
        let mut queue = PD_RESULTS.lock().unwrap();
        if queue.is_empty() {
            0
        } else {
            queue.remove(0)
        }
    }
    fn p_recognised(value: u32) -> bool {
        log(format!("recognised:{value:#x}"));
        *RECOGNISED.lock().unwrap()
    }
    fn p_cur_object(_state: *mut ProjectileState) -> u32 {
        log("cur_object".to_string());
        *PROCESS_OBJECT.lock().unwrap()
    }
    fn p_po_virtual(object: u32) -> u32 {
        log(format!("po_virtual:{object:#x}"));
        *PO_RESULT.lock().unwrap()
    }
    fn p_submit(value: u32) {
        log(format!("submit:{value:#x}"));
    }
    fn p_notify(_state: *mut ProjectileState, first: u32, second: u32) {
        log(format!("notify:{first}:{second}"));
    }
    fn p_sound_valid(_handle: *mut u8) -> bool {
        let mut queue = SOUND_ANSWERS.lock().unwrap();
        if queue.is_empty() {
            false
        } else {
            queue.remove(0)
        }
    }
    fn p_sound_stop(handle: *mut u8) {
        log(format!("sound_stop:{}", handle as usize));
    }
    fn p_sound_release(handle: *mut u8) {
        log(format!("sound_release:{}", handle as usize));
    }
    fn p_first_is_self(_state: *mut ProjectileState) -> bool {
        *TRACKED_FIRST.lock().unwrap()
    }
    fn p_clear_first() {
        log("clear_first".to_string());
    }
    fn p_second_is_self(_state: *mut ProjectileState) -> bool {
        *TRACKED_SECOND.lock().unwrap()
    }
    fn p_clear_second() {
        log("clear_second".to_string());
    }
    fn p_remove_list(_state: *mut ProjectileState) {
        log("remove_list".to_string());
    }
    fn p_actor_active(_actor: u32) -> bool {
        *ACTOR_ACTIVE.lock().unwrap()
    }
    fn p_disable(target: u32) {
        log(format!("disable:{target:#x}"));
    }
    fn p_command(actor: u32, base_word: u32) {
        log(format!("command:{actor:#x}:{base_word:#x}"));
    }
    fn p_unreg_handle(value: u32) {
        log(format!("unreg_handle:{value:#x}"));
    }
    fn p_resource(value: u32) {
        log(format!("resource:{value:#x}"));
    }
    fn p_exiting() -> bool {
        *EXITING.lock().unwrap()
    }
    fn p_update(_state: *mut ProjectileState, arg: u32) {
        log(format!("update:{arg}"));
    }
    fn p_unreg_mgr(state: *mut ProjectileState) {
        log("unreg_mgr".to_string());
        let enqueue = *ENQUEUE_ON_UNREGISTER.lock().unwrap();
        if enqueue != 0 {
            unsafe {
                teardown_write_word(state as *mut u8, 0x80, enqueue);
            }
        }
    }
    fn p_reset_obj(value: u32) {
        log(format!("reset_obj:{value:#x}"));
    }
    fn p_base(_state: *mut ProjectileState) {
        log("base".to_string());
    }

    fn projectile_hooks() -> ProjectileTeardownHooks {
        ProjectileTeardownHooks {
            free_memory: p_free,
            release_list_owner: p_release_owner,
            destroy_list_head: p_list_head,
            read_list_node: p_read_node,
            write_list_node_next: p_write_next,
            read_object_word: p_read_word,
            write_object_word: p_write_word,
            checked_decref: p_checked,
            resolve_process_data: p_resolve,
            process_data_virtual: p_pd_virtual,
            is_recognised_process_result: p_recognised,
            current_process_object: p_cur_object,
            process_object_virtual: p_po_virtual,
            submit_process_result: p_submit,
            notify_global_state: p_notify,
            sound_handle_is_valid: p_sound_valid,
            sound_handle_stop: p_sound_stop,
            sound_handle_release: p_sound_release,
            first_tracked_is_self: p_first_is_self,
            clear_first_tracked: p_clear_first,
            second_tracked_is_self: p_second_is_self,
            clear_second_tracked: p_clear_second,
            remove_from_global_list: p_remove_list,
            actor_is_active: p_actor_active,
            disable_object: p_disable,
            actor_issue_command: p_command,
            unregister_handle: p_unreg_handle,
            release_entry_resource: p_resource,
            game_is_exiting: p_exiting,
            update_projectile_state: p_update,
            unregister_from_global_manager: p_unreg_mgr,
            reset_handle_object: p_reset_obj,
            destroy_base: p_base,
        }
    }

    const TABLES: [u32; 2] = [0x7ab2_0001, 0x7ab2_0002];

    #[test]
    fn projectile_full_trace_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset();
        *PROCESS_DATA.lock().unwrap() = 0x9d01;
        *PD_RESULTS.lock().unwrap() = vec![0xa1, 0xb2];
        *RECOGNISED.lock().unwrap() = true;
        *PROCESS_OBJECT.lock().unwrap() = 0xb2c;
        *PO_RESULT.lock().unwrap() = 0xca11;
        *TRACKED_FIRST.lock().unwrap() = true;
        *ACTOR_ACTIVE.lock().unwrap() = true;
        *SOUND_ANSWERS.lock().unwrap() = vec![true, true];
        set_ext_word(0xba5e, 0x60, 0);
        set_ext_word(0xac70, 0x60, 0x7a60);
        set_ext_word(0xe001, 0x1c, 0x9e50);
        set_ext_word(0xe002, 0x1c, 0);
        set_ext_word(0xd001, 0x04, 0x1001);
        set_node(0x6001, 0xe002, 0);
        let mut s = ProjectileState::default();
        let base = &mut s as *mut ProjectileState as *mut u8;
                set_word(base, 0x13c, 0xb01);
        set_word(base, 0x1c, 0xba5e);
        set_word(base, 0xc0, (1 << 7) | (1 << 10));
        set_word(base, 0xf8, 0xac70);
        set_word(base, 0x10c, 0x4a01);
        set_word(base, 0x80, 0xe001);
        set_word(base, 0x84, 0x6001);
        set_word(base, 0x138, 0xd001);
        set_word(base, 0x114, 0x1141);
    
        s.field_0x118 = 0x1181;
        s.destroy(TABLES, &projectile_hooks());
        let b = base as usize;
        let expected = vec![
            "release_owner:0xb01".to_string(),
            "free:0xb01".to_string(),
            "resolve".to_string(),
            "resolve".to_string(),
            "pd_virtual:0x9d01".to_string(),
            "resolve".to_string(),
            "pd_virtual:0x9d01".to_string(),
            "recognised:0xb2".to_string(),
            "cur_object".to_string(),
            "po_virtual:0xb2c".to_string(),
            "submit:0xca11".to_string(),
            "notify:0:1".to_string(),
            format!("sound_stop:{}", b + 0x12c),
            format!("sound_release:{}", b + 0x12c),
            format!("sound_stop:{}", b + 0x120),
            format!("sound_release:{}", b + 0x120),
            "clear_first".to_string(),
            "remove_list".to_string(),
            "disable:0x7a60".to_string(),
            "command:0xac70:0xba5e".to_string(),
            "unreg_handle:0x4a01".to_string(),
            "checked:0x4a01".to_string(),
            "resource:0x9e50".to_string(),
            "wwrite:0xe001:0x1c:0x0".to_string(),
            "free:0xe001".to_string(),
            "node_next:0x6001=0x0".to_string(),
            format!("list_head:{}", 0x6001_usize),
            "free:0x6001".to_string(),
            "wwrite:0xe002:0x1c:0x0".to_string(),
            "free:0xe002".to_string(),
            "update:0".to_string(),
            "unreg_mgr".to_string(),
            "checked:0x1001".to_string(),
            "free:0xd001".to_string(),
            "checked:0x1141".to_string(),
            "reset_obj:0x1181".to_string(),
            format!("list_head:{}", b + 0x80),
            "base".to_string(),
        ];
        assert_eq!(events(), expected);
                assert_eq!(get_word(base, 0x00), TABLES[0]);
        assert_eq!(get_word(base, 0x18), TABLES[1]);
        // Zero-store map: every zeroed member is zero, and
        // the head is fully drained.
        for offset in [0x13c_usize, 0x10c, 0x138, 0x114, 0x118, 0x80, 0x84] {
            assert_eq!(get_word(base, offset), 0, "offset {offset:#x}");
        }
    
        assert_eq!(s.field_0x118(), 0);
    }

    #[test]
    fn projectile_second_drain_uses_the_same_head() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset();
        // One entry with no next node: the forward drain frees it
        // and empties the head at 0x80.
        set_ext_word(0xe001, 0x1c, 0x9e50);
        // Between the two drains (at the manager unregister step),
        // a new entry appears in the head. If the tail phase
        // drained a different head, it would observe zeros; the
        // probe hook reads the words of the head it is handed.
        *ENQUEUE_ON_UNREGISTER.lock().unwrap() = 0xe777;
        let mut hooks = projectile_hooks();
        hooks.destroy_list_head = p_list_head_probe;
        let mut s = ProjectileState::default();
        let base = &mut s as *mut ProjectileState as *mut u8;
                set_word(base, 0x80, 0xe001);
    
        s.destroy(TABLES, &hooks);
        let b = base as usize;
        let got = events();
        // The only list-head destroy call is the tail one, on the
        // embedded head itself, and it observes the entry that
        // was enqueued after the forward drain emptied that same
        // head.
        let head_events: Vec<&String> = got.iter().filter(|e| e.starts_with("list_head:")).collect();
        assert_eq!(head_events.len(), 1);
        assert_eq!(
            head_events[0],
            &format!("list_head:{}:0xe777:0x0", b + 0x80)
        );
        // The forward drain ran first (resource released, entry
        // freed) and the base teardown is last.
        assert!(got.iter().any(|e| e == "resource:0x9e50"));
        assert!(got.iter().any(|e| e == "free:0xe001"));
        assert_eq!(got.last().map(|e| e.as_str()), Some("base"));
    }

    #[test]
    fn projectile_drain_entry_variants() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        // Empty head: no drain activity at all.
        reset();
        let mut s = ProjectileState::default();
        s.destroy(TABLES, &projectile_hooks());
        let got = events();
        assert!(!got.iter().any(|e| e.starts_with("free:")));
        assert!(!got.iter().any(|e| e.starts_with("resource:")));
        // Entry whose resource word is zero: the entry word is
        // still zeroed through the write hook and the entry is
        // freed, with no resource release.
        reset();
        set_ext_word(0xe002, 0x1c, 0);
        let mut s = ProjectileState::default();
        let base = &mut s as *mut ProjectileState as *mut u8;
                set_word(base, 0x80, 0xe002);
    
        s.destroy(TABLES, &projectile_hooks());
        let got = events();
        assert!(!got.iter().any(|e| e.starts_with("resource:")));
        assert!(got.iter().any(|e| e == "wwrite:0xe002:0x1c:0x0"));
        assert!(got.iter().any(|e| e == "free:0xe002"));
                assert_eq!(get_word(base, 0x80), 0);
    
    }

    #[test]
    fn projectile_sound_handle_sequences() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        // First handle: valid, stopped, then no longer valid, so
        // no release. Base-object handle: the base flags word has
        // bit 7 set, so neither stop nor release runs.
        reset();
        *SOUND_ANSWERS.lock().unwrap() = vec![true, false];
        set_ext_word(0xba5e, 0x60, 1 << 7);
        let mut s = ProjectileState::default();
        let base = &mut s as *mut ProjectileState as *mut u8;
                set_word(base, 0x1c, 0xba5e);
    
        s.destroy(TABLES, &projectile_hooks());
        let b = base as usize;
        let got = events();
        assert!(got.iter().any(|e| e == &format!("sound_stop:{}", b + 0x12c)));
        assert!(!got.iter().any(|e| e.starts_with("sound_release:")));
        assert!(!got.iter().any(|e| e == &format!("sound_stop:{}", b + 0x120)));
        // No base object at all: the second handle is untouched,
        // and an invalid first handle produces nothing.
        reset();
        let mut s = ProjectileState::default();
        s.destroy(TABLES, &projectile_hooks());
        let got = events();
        assert!(!got.iter().any(|e| e.starts_with("sound_stop:")));
        assert!(!got.iter().any(|e| e.starts_with("sound_release:")));
    }

    #[test]
    fn projectile_flag_gate_matrix() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        // Bit 10 set, actor not active: the command still runs,
        // the disable does not.
        reset();
        *ACTOR_ACTIVE.lock().unwrap() = false;
        set_ext_word(0xac70, 0x60, 0x7a60);
        let mut s = ProjectileState::default();
        let base = &mut s as *mut ProjectileState as *mut u8;
                set_word(base, 0xc0, 1 << 10);
        set_word(base, 0xf8, 0xac70);
        set_word(base, 0x1c, 0xba5e);
    
        s.destroy(TABLES, &projectile_hooks());
        let got = events();
        assert!(!got.iter().any(|e| e == "remove_list"));
        assert!(!got.iter().any(|e| e.starts_with("disable:")));
        assert!(got.iter().any(|e| e == "command:0xac70:0xba5e"));
        // Bit 10 set, actor active, but its object word is zero:
        // no disable; the command still runs.
        reset();
        *ACTOR_ACTIVE.lock().unwrap() = true;
        set_ext_word(0xac70, 0x60, 0);
        let mut s = ProjectileState::default();
        let base = &mut s as *mut ProjectileState as *mut u8;
                set_word(base, 0xc0, 1 << 10);
        set_word(base, 0xf8, 0xac70);
    
        s.destroy(TABLES, &projectile_hooks());
        let got = events();
        assert!(!got.iter().any(|e| e.starts_with("disable:")));
        assert!(got.iter().any(|e| e.starts_with("command:")));
        // Bit 7 only: removal runs; with bit 10 clear and no
        // actor, no command runs.
        reset();
        let mut s = ProjectileState::default();
        let base = &mut s as *mut ProjectileState as *mut u8;
                set_word(base, 0xc0, 1 << 7);
    
        s.destroy(TABLES, &projectile_hooks());
        let got = events();
        assert!(got.iter().any(|e| e == "remove_list"));
        assert!(!got.iter().any(|e| e.starts_with("command:")));
    }

    #[test]
    fn projectile_process_chain_gates() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        // No process data: the chain stops before any virtual
        // call.
        reset();
        let mut s = ProjectileState::default();
        s.destroy(TABLES, &projectile_hooks());
        let got = events();
        assert_eq!(got.iter().filter(|e| *e == "resolve").count(), 1);
        assert!(!got.iter().any(|e| e.starts_with("pd_virtual:")));
        // First result zero: the second call never happens.
        reset();
        *PROCESS_DATA.lock().unwrap() = 0x9d01;
        *PD_RESULTS.lock().unwrap() = vec![0];
        let mut s = ProjectileState::default();
        s.destroy(TABLES, &projectile_hooks());
        let got = events();
        assert_eq!(got.iter().filter(|e| *e == "resolve").count(), 2);
        assert_eq!(got.iter().filter(|e| e.starts_with("pd_virtual:")).count(), 1);
        assert!(!got.iter().any(|e| e.starts_with("submit:")));
        // Second result not recognised: no submission.
        reset();
        *PROCESS_DATA.lock().unwrap() = 0x9d01;
        *PD_RESULTS.lock().unwrap() = vec![0xa1, 0xb2];
        *RECOGNISED.lock().unwrap() = false;
        let mut s = ProjectileState::default();
        s.destroy(TABLES, &projectile_hooks());
        let got = events();
        assert!(got.iter().any(|e| e == "recognised:0xb2"));
        assert!(!got.iter().any(|e| e.starts_with("submit:")));
    }

    #[test]
    fn projectile_size_pin_and_handle_object_reset() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset();
        assert_eq!(std::mem::size_of::<ProjectileState>(), 0x140);
        assert_eq!(std::mem::offset_of!(ProjectileState, field_0x118), 0x118);
        let mut s = ProjectileState::default();
        s.field_0x118 = 0x1181;
        s.destroy(TABLES, &projectile_hooks());
        // The reset ran exactly once on the stored value (the
        // tail re-run is a no-op because the forward step zeroed
        // the member).
        assert_eq!(
            events().iter().filter(|e| e.starts_with("reset_obj:")).count(),
            1
        );
        assert_eq!(s.field_0x118(), 0);
    }
}
