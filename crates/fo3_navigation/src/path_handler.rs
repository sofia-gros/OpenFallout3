//! Detailed actor path handler state (RTTI class
//! DetailedActorPathHandler). Its proven field is the byte at
//! 0xde.


/// Detailed actor path handler state. Its proven field is the signed byte at 0xde.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct DetailedActorPathHandlerState {
    _pad_0x0: [u8; 0x0c],
    /// Refcounted pointer at byte offset 0x0c, released and then
    /// cleared by the destructor. It keeps the original's 32-bit
    /// width: the two refcounted pointers are adjacent dwords, so
    /// widening either would overlap the other.
    pub refcount_ptr_0x0c: u32,
    /// Refcounted pointer at byte offset 0x10, released and then
    /// cleared by the destructor. Same width note as above.
    pub refcount_ptr_0x10: u32,
    _pad_0x14: [u8; 0x44],
    /// Intrusive list head at byte offset 0x58: its two words at
    /// offsets 0x58 and 0x5c, drained twice by the destructor.
    pub list_head_0x58: [u32; 2],
    /// Field at byte offset 0x60.
    pub field_0x60: i32,
    _pad_0x64: [u8; 122],
    /// Field at byte offset 0xde.
    pub field_0xde: i8,
}

impl Default for DetailedActorPathHandlerState {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}

impl DetailedActorPathHandlerState {
    /// Signed byte field at byte offset 0xde.
    pub fn field_0xde(&self) -> i8 {
        self.field_0xde
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_handler_field() {
        let mut s = DetailedActorPathHandlerState::default();
        s.field_0xde = -128;
        assert_eq!(s.field_0xde(), -128);
        s.field_0xde = 127;
        assert_eq!(s.field_0xde(), 127);
        assert_eq!(std::mem::size_of::<DetailedActorPathHandlerState>(), 0xe0);
    }
}

impl DetailedActorPathHandlerState {
    /// Stores the dword argument into the field at byte offset 0x60.
    pub fn set_field_0x60(&mut self, value: i32) {
        self.field_0x60 = value;
    }
}

#[cfg(test)]
mod gen_setters_tests {
    use super::*;
    #[test]
    fn detailedactorpathhandlerstate_setters() {
        let mut s = DetailedActorPathHandlerState::default();
        s.set_field_0x60(-987_654_321);
        assert_eq!(s.field_0x60, -987_654_321);
        assert_eq!(std::mem::offset_of!(DetailedActorPathHandlerState, field_0x60), 0x60);
    }
}
/// External effects of the detailed path handler's teardown,
/// supplied by the caller because they act on objects outside this
/// state: the two refcounted pointers, the intrusive list headed at
/// offset 0x58, and the base path-handler teardown (which has no
/// port destroy of its own yet, so it stays a caller hook). Each
/// entry is invoked at exactly the point the original invokes the
/// corresponding effect, in the order documented on
/// `DetailedActorPathHandlerState::destroy`.
pub struct DetailedActorPathHandlerTeardownHooks {
    /// Releases one reference on a refcounted object: decrements the
    /// count stored just past the object's table word and, when the
    /// count reaches zero, runs the object's deleting teardown
    /// through its table.
    pub release_refcounted: fn(*mut u8),
    /// Drains the intrusive list whose head is passed in, freeing
    /// its nodes and clearing the head's data word.
    pub destroy_list_head: fn(*mut u8),
    /// Runs the base path-handler teardown on this object.
    pub destroy_base: fn(*mut DetailedActorPathHandlerState),
}

impl DetailedActorPathHandlerState {
    /// The detailed path handler's destructor body, in trace order:
    ///
    /// 1. Restore the table word at offset 0, unconditionally.
    /// 2. When the refcounted pointer at offset 0x0c is non-null,
    ///    release one reference on it, then store zero at offset
    ///    0x0c (the store is inside the non-null branch).
    /// 3. Same for the refcounted pointer at offset 0x10.
    /// 4. Drain the intrusive list headed at offset 0x58, then
    ///    drain the same head a second time (the second drain is
    ///    the original's own second invocation on the same head).
    /// 5. Run the base teardown.
    ///
    /// The table word is a pointer-width value in this port's
    /// layout (the original's 32-bit word widened, as elsewhere in
    /// the port); the refcounted pointer members keep their
    /// original 32-bit width, as documented on the fields.
    pub fn destroy(
        &mut self,
        own_vtable: usize,
        hooks: &DetailedActorPathHandlerTeardownHooks,
    ) {
        let state = self as *mut DetailedActorPathHandlerState;
        unsafe {
            (state as *mut usize).write(own_vtable);
        }
        if self.refcount_ptr_0x0c != 0 {
            (hooks.release_refcounted)(self.refcount_ptr_0x0c as *mut u8);
            self.refcount_ptr_0x0c = 0;
        }
        if self.refcount_ptr_0x10 != 0 {
            (hooks.release_refcounted)(self.refcount_ptr_0x10 as *mut u8);
            self.refcount_ptr_0x10 = 0;
        }
        unsafe {
            let head = (state as *mut u8).add(0x58);
            (hooks.destroy_list_head)(head);
            (hooks.destroy_list_head)(head);
        }
        (hooks.destroy_base)(state);
    }
}

#[cfg(test)]
mod fam4_m2_dtor_tests {
    use super::*;
    use std::sync::Mutex;

    static EVENTS: Mutex<Vec<String>> = Mutex::new(Vec::new());
    static DRAIN_HEADS: Mutex<Vec<usize>> = Mutex::new(Vec::new());
    static REF_COUNTS: Mutex<Vec<(usize, i32)>> = Mutex::new(Vec::new());
    static TEST_LOCK: Mutex<()> = Mutex::new(());

    fn record(event: String) {
        EVENTS.lock().unwrap().push(event);
    }

    fn set_refcount(address: usize, count: i32) {
        REF_COUNTS.lock().unwrap().push((address, count));
    }

    fn refcount(address: usize) -> i32 {
        REF_COUNTS
            .lock()
            .unwrap()
            .iter()
            .find(|(a, _)| *a == address)
            .map(|(_, c)| *c)
            .unwrap_or(0)
    }

    // The reference-release pattern the original applies to each
    // refcounted pointer, modelled against the test registry: the
    // stored pointer members keep the original's 32-bit width, so
    // the fakes are identified by their stored values rather than
    // by live addresses.
    fn hook_release_refcounted(object: *mut u8) {
        let address = object as usize;
        record(format!("release:{address:#x}"));
        let mut counts = REF_COUNTS.lock().unwrap();
        let entry = counts.iter_mut().find(|(a, _)| *a == address).unwrap();
        entry.1 -= 1;
        if entry.1 == 0 {
            record(format!("delete:{address:#x}"));
        }
    }

    fn hook_destroy_list_head(head: *mut u8) {
        record("list_drain".to_string());
        DRAIN_HEADS.lock().unwrap().push(head as usize);
    }

    fn hook_destroy_base(_state: *mut DetailedActorPathHandlerState) {
        record("base".to_string());
    }

    fn hooks() -> DetailedActorPathHandlerTeardownHooks {
        DetailedActorPathHandlerTeardownHooks {
            release_refcounted: hook_release_refcounted,
            destroy_list_head: hook_destroy_list_head,
            destroy_base: hook_destroy_base,
        }
    }

    fn reset_events() {
        EVENTS.lock().unwrap().clear();
        DRAIN_HEADS.lock().unwrap().clear();
        REF_COUNTS.lock().unwrap().clear();
    }

    fn events() -> Vec<String> {
        EVENTS.lock().unwrap().clone()
    }

    #[test]
    fn detailed_destroy_full_order() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        set_refcount(0x5000, 1);
        set_refcount(0x6000, 1);
        let mut s = DetailedActorPathHandlerState::default();
        s.refcount_ptr_0x0c = 0x5000;
        s.refcount_ptr_0x10 = 0x6000;
        s.field_0x60 = -77;
        s.field_0xde = 42;
        let head_addr = &s as *const DetailedActorPathHandlerState as usize + 0x58;
        s.destroy(0xdddd, &hooks());
        assert_eq!(
            events(),
            [
                "release:0x5000",
                "delete:0x5000",
                "release:0x6000",
                "delete:0x6000",
                "list_drain",
                "list_drain",
                "base",
            ]
        );
        // The same head address is drained twice.
        assert_eq!(*DRAIN_HEADS.lock().unwrap(), [head_addr, head_addr]);
        assert_eq!(s.refcount_ptr_0x0c, 0);
        assert_eq!(s.refcount_ptr_0x10, 0);
        assert_eq!(s.field_0x60, -77);
        assert_eq!(s.field_0xde, 42);
        let table_word =
            unsafe { *(&s as *const DetailedActorPathHandlerState as *const usize) };
        assert_eq!(table_word, 0xdddd);
    }

    #[test]
    fn detailed_destroy_refcount_survives_and_null_skipped() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        set_refcount(0x5000, 2);
        let mut s = DetailedActorPathHandlerState::default();
        s.refcount_ptr_0x0c = 0x5000;
        // The offset 0x10 pointer stays null and is skipped.
        s.destroy(0xeeee, &hooks());
        assert_eq!(events(), ["release:0x5000", "list_drain", "list_drain", "base"]);
        assert_eq!(refcount(0x5000), 1);
        // The zero store ran inside the non-null branch.
        assert_eq!(s.refcount_ptr_0x0c, 0);
        assert_eq!(s.refcount_ptr_0x10, 0);
    }

    #[test]
    fn detailed_destroy_null_pointers() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut s = DetailedActorPathHandlerState::default();
        s.destroy(0xffff, &hooks());
        assert_eq!(events(), ["list_drain", "list_drain", "base"]);
        assert_eq!(s.refcount_ptr_0x0c, 0);
        assert_eq!(s.refcount_ptr_0x10, 0);
    }

    #[test]
    fn detailed_destroy_layout() {
        assert_eq!(std::mem::size_of::<DetailedActorPathHandlerState>(), 0xe0);
        assert_eq!(
            std::mem::offset_of!(DetailedActorPathHandlerState, refcount_ptr_0x0c),
            0x0c
        );
        assert_eq!(
            std::mem::offset_of!(DetailedActorPathHandlerState, refcount_ptr_0x10),
            0x10
        );
        assert_eq!(
            std::mem::offset_of!(DetailedActorPathHandlerState, list_head_0x58),
            0x58
        );
        assert_eq!(
            std::mem::offset_of!(DetailedActorPathHandlerState, field_0x60),
            0x60
        );
        assert_eq!(
            std::mem::offset_of!(DetailedActorPathHandlerState, field_0xde),
            0xde
        );
    }
}
