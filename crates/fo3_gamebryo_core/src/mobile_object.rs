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
        assert_eq!(std::mem::size_of::<ProjectileState>(), 0x11c);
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
