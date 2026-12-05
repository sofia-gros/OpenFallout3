//! Archive file accessors: the archive file's dword field, the
//! compressed archive file's dword field, and the audio load
//! task's constant byte. Each struct carries only what its
//! accessor body proves.


/// Archive file state (RTTI class ArchiveFile). Its proven field is the dword at 0x154.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ArchiveFileState {
    _pad_0x0: [u8; 0x20],
    /// Buffer pointer at byte offset 0x20, freed by the destructor
    /// through the memory manager. Pointer-width in this port's
    /// layout (the original's 32-bit pointer widened, as elsewhere
    /// in the port).
    pub buffer: usize,
    _pad_0x28: [u8; 4],
    /// Loaded byte at byte offset 0x2c, cleared by the destructor.
    pub loaded: u8,
    _pad_0x2d: [u8; 0x127],
    /// Field at byte offset 0x154.
    pub field_0x154: i32,
    /// Pointer at byte offset 0x158 to the object that embeds the
    /// refcounted sub-object (at the pointed-to object's own offset
    /// 0x158) released by the destructor. Pointer-width, as above.
    pub sub_object: usize,
}

impl Default for ArchiveFileState {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}

impl ArchiveFileState {
    /// Dword field at byte offset 0x154.
    pub fn field_0x154(&self) -> i32 {
        self.field_0x154
    }
}


/// Compressed archive file state (RTTI class CompressedArchiveFile). Its proven field is the dword at 0x168.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct CompressedArchiveFileState {
    _pad_0x0: [u8; 360],
    /// Field at byte offset 0x168.
    pub field_0x168: i32,
}

impl Default for CompressedArchiveFileState {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}

impl CompressedArchiveFileState {
    /// Dword field at byte offset 0x168.
    pub fn field_0x168(&self) -> i32 {
        self.field_0x168
    }
}

/// Audio load task state (RTTI class AudioLoadTask). Its
/// proven member is a constant return, so no field is proven
/// yet.
#[derive(Debug, Clone, Copy, Default)]
pub struct AudioLoadTaskState;

impl AudioLoadTaskState {
    /// Constant byte member: returns 2.
    pub fn constant_byte_2(&self) -> i8 {
        2
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn archive_file_field() {
        let mut s = ArchiveFileState::default();
        s.field_0x154 = 0x1234_5678;
        assert_eq!(s.field_0x154(), 0x1234_5678);
        assert_eq!(std::mem::size_of::<ArchiveFileState>(), 0x160);
    }

    #[test]
    fn compressed_archive_file_field() {
        let mut s = CompressedArchiveFileState::default();
        s.field_0x168 = -2_147_483_647;
        assert_eq!(s.field_0x168(), -2_147_483_647);
        assert_eq!(std::mem::size_of::<CompressedArchiveFileState>(), 0x16c);
    }

    #[test]
    fn audio_load_task_constant() {
        assert_eq!(AudioLoadTaskState.constant_byte_2(), 2i8);
    }
}
/// External effects of the archive file's teardown, supplied by the
/// caller because they act on objects outside this state: the memory
/// manager that owns the buffer allocation, the refcounted
/// sub-object embedded in another object, and the base teardown.
/// Each entry is invoked at exactly the point the original invokes
/// the corresponding effect, in the order documented on
/// `ArchiveFileState::destroy`.
pub struct ArchiveFileTeardownHooks {
    /// Frees a buffer allocation through the memory manager.
    pub free_buffer: fn(*mut u8),
    /// Releases one reference on a refcounted object: decrements the
    /// count stored just past the object's table word and, when the
    /// count reaches zero, runs the object's deleting teardown
    /// through its table.
    pub release_refcounted: fn(*mut u8),
    /// Runs the base teardown on this object.
    pub destroy_base: fn(*mut ArchiveFileState),
}

impl ArchiveFileState {
    /// The archive file's destructor body, in trace order:
    ///
    /// 1. Restore the table word at offset 0, unconditionally.
    /// 2. When the buffer pointer at offset 0x20 is non-null, free
    ///    it through the memory manager; store zero at offset 0x20
    ///    either way.
    /// 3. Store zero into the loaded byte at offset 0x2c.
    /// 4. When the pointer at offset 0x158 is non-null, release one
    ///    reference on the sub-object embedded at offset 0x158
    ///    inside the pointed-to object. No store to offset 0x158
    ///    follows: the pointer member keeps its value.
    /// 5. Run the base teardown.
    ///
    /// The table word and the two pointer members are pointer-width
    /// values in this port's layout (the original's 32-bit words
    /// widened, as elsewhere in the port).
    pub fn destroy(&mut self, own_vtable: usize, hooks: &ArchiveFileTeardownHooks) {
        let state = self as *mut ArchiveFileState;
        unsafe {
            (state as *mut usize).write(own_vtable);
        }
        if self.buffer != 0 {
            (hooks.free_buffer)(self.buffer as *mut u8);
        }
        self.buffer = 0;
        self.loaded = 0;
        if self.sub_object != 0 {
            unsafe {
                (hooks.release_refcounted)((self.sub_object as *mut u8).add(0x158));
            }
        }
        (hooks.destroy_base)(state);
    }
}

#[cfg(test)]
mod fam4_m2_dtor_tests {
    use super::*;
    use std::sync::Mutex;

    static EVENTS: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());
    static FREED: Mutex<Vec<usize>> = Mutex::new(Vec::new());
    static TEST_LOCK: Mutex<()> = Mutex::new(());

    fn record(event: &'static str) {
        EVENTS.lock().unwrap().push(event);
    }

    fn hook_free_buffer(ptr: *mut u8) {
        record("free_buffer");
        FREED.lock().unwrap().push(ptr as usize);
    }

    // The reference-release pattern the original applies to the
    // sub-object: decrement the count just past the table word and,
    // when it reaches zero, run the deleting teardown taken from
    // the object's table.
    fn hook_release_refcounted(object: *mut u8) {
        record("release_refcounted");
        unsafe {
            let count = object.add(8) as *mut i32;
            *count -= 1;
            if *count == 0 {
                let table = *(object as *const usize);
                let deleting: fn(*mut u8) =
                    std::mem::transmute(*((table as *const usize).add(1)));
                deleting(object);
            }
        }
    }

    fn hook_delete_sub_object(_object: *mut u8) {
        record("delete_sub_object");
    }

    fn hook_destroy_base(_state: *mut ArchiveFileState) {
        record("base");
    }

    fn hooks() -> ArchiveFileTeardownHooks {
        ArchiveFileTeardownHooks {
            free_buffer: hook_free_buffer,
            release_refcounted: hook_release_refcounted,
            destroy_base: hook_destroy_base,
        }
    }

    fn reset_events() {
        EVENTS.lock().unwrap().clear();
        FREED.lock().unwrap().clear();
    }

    fn events() -> Vec<&'static str> {
        EVENTS.lock().unwrap().clone()
    }

    // Builds a fake owner object whose embedded sub-object sits at
    // offset 0x158, carrying the given reference count and a table
    // whose deleting entry records its invocation. The table itself
    // lives at the start of the same allocation, so its address
    // stays valid for the owner's whole lifetime.
    fn fake_owner(refcount: i32) -> Vec<u8> {
        let mut owner = vec![0u8; 0x200];
        unsafe {
            let base = owner.as_mut_ptr();
            (base as *mut usize).write(0);
            (base.add(8) as *mut usize)
                .write(hook_delete_sub_object as *const () as usize);
            (base.add(0x158) as *mut usize).write(base as usize);
            (base.add(0x160) as *mut i32).write(refcount);
        }
        owner
    }

    fn sub_refcount(owner: &[u8]) -> i32 {
        unsafe { (owner.as_ptr().add(0x160) as *const i32).read() }
    }

    #[test]
    fn archive_file_destroy_full_order() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut owner = fake_owner(1);
        let owner_addr = owner.as_mut_ptr() as usize;
        let mut s = ArchiveFileState::default();
        s.buffer = 0x1000;
        s.loaded = 1;
        s.field_0x154 = 0x1234_5678;
        s.sub_object = owner_addr;
        s.destroy(0xaaaa, &hooks());
        assert_eq!(
            events(),
            ["free_buffer", "release_refcounted", "delete_sub_object", "base"]
        );
        assert_eq!(*FREED.lock().unwrap(), [0x1000usize]);
        assert_eq!(s.buffer, 0);
        assert_eq!(s.loaded, 0);
        // No zero store to the sub-object pointer member.
        assert_eq!(s.sub_object, owner_addr);
        assert_eq!(s.field_0x154, 0x1234_5678);
        assert_eq!(sub_refcount(&owner), 0);
        let table_word = unsafe { *(&s as *const ArchiveFileState as *const usize) };
        assert_eq!(table_word, 0xaaaa);
    }

    #[test]
    fn archive_file_destroy_refcount_survives() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut owner = fake_owner(2);
        let owner_addr = owner.as_mut_ptr() as usize;
        let mut s = ArchiveFileState::default();
        s.buffer = 0x2000;
        s.sub_object = owner_addr;
        s.destroy(0xbbbb, &hooks());
        assert_eq!(events(), ["free_buffer", "release_refcounted", "base"]);
        assert_eq!(sub_refcount(&owner), 1);
        assert_eq!(s.sub_object, owner_addr);
    }

    #[test]
    fn archive_file_destroy_null_members() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut s = ArchiveFileState::default();
        s.loaded = 9;
        s.destroy(0xcccc, &hooks());
        assert_eq!(events(), ["base"]);
        assert_eq!(s.buffer, 0);
        assert_eq!(s.loaded, 0);
        assert_eq!(s.sub_object, 0);
    }

    #[test]
    fn archive_file_destroy_layout() {
        assert_eq!(std::mem::size_of::<ArchiveFileState>(), 0x160);
        assert_eq!(std::mem::offset_of!(ArchiveFileState, buffer), 0x20);
        assert_eq!(std::mem::offset_of!(ArchiveFileState, loaded), 0x2c);
        assert_eq!(std::mem::offset_of!(ArchiveFileState, field_0x154), 0x154);
        assert_eq!(std::mem::offset_of!(ArchiveFileState, sub_object), 0x158);
    }
}
