//! Small single-class destructor cores: two TES form classes,
//! two region-data classes, the loaded-reference map, the IO
//! manager, the collision listener and the runtime error type.
//!
//! Every body in this module is small and follows the same
//! broad shape — restore the own class table word, run the
//! member steps the body carries, and finish with a base
//! teardown — but each body's exact steps were read from its
//! own bytes and no step is shared between bodies unless the
//! bytes agree. In particular the runtime error body releases
//! its string buffer through a plain memory-manager free gated
//! on the small-string capacity word; it is neither the
//! fixed-string release (which decrements a header count at
//! value minus eight) nor a letter-gated free.

use std::ptr;

/// Signature of a teardown entry called with the object itself.
pub type ObjectTeardownFn = fn(*mut u8);

/// Signature of a teardown entry called with a member pointer.
pub type MemberTeardownFn = fn(*mut u8);

/// Signature of a deleting entry run on a member object: it
/// receives the member and the deleting flag, fixed at one by
/// every body in this module.
pub type MemberDeletingFn = fn(*mut u8, u32);

/// Signature of the memory manager's block release entry. It
/// receives the block to release.
pub type MemoryManagerFreeFn = fn(*mut u8);

/// Signature of the shared list-head teardown entry. It
/// receives the address of the list sub-object.
pub type ListHeadTeardownFn = fn(*mut u8);

// ----------------------------------------------------------------
// TES object
// ----------------------------------------------------------------

/// Own class table word of the TES object class.
pub const TES_OBJECT_TABLE_WORD: usize = 0xdc879c;

/// The hooks the TES object teardown uses.
pub struct TesObjectTeardownHooks {
    /// Entry run with the object itself when the owner member
    /// at offset 0x18 is non-null.
    pub owner_present_call: ObjectTeardownFn,
    /// TES form base teardown, tail-called last with the
    /// object.
    pub form_base_destroy: ObjectTeardownFn,
}

/// State of a TES object. The destructor reads only the owner
/// member at offset 0x18 and writes only the table word.
#[repr(C)]
pub struct TesObjectState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Bytes the destructor never touches (offsets 0x04..0x18).
    pub reserved_0x04: [u8; 20],
    /// Owner member (offset 0x18); only its nullness is read,
    /// the slot itself is never written.
    pub owner_0x18: *mut u8,
}

impl TesObjectState {
    /// An empty object: no table word and a null owner member.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 20],
            owner_0x18: ptr::null_mut(),
        }
    }
}

/// Teardown for the TES object. The steps run in exactly this
/// order:
///
/// 1. The owner member at offset 0x18 is loaded.
/// 2. The own table word is stored at offset 0.
/// 3. When the loaded owner is non-null, the owner-present
///    entry runs — with the object itself, not the owner.
/// 4. The TES form base teardown is tail-called with the
///    object.
pub fn destroy_tes_object(state: &mut TesObjectState, hooks: &TesObjectTeardownHooks) {
    let this = state as *mut TesObjectState as *mut u8;
    let owner = state.owner_0x18;
    state.vtable = TES_OBJECT_TABLE_WORD;
    if !owner.is_null() {
        (hooks.owner_present_call)(this);
    }
    (hooks.form_base_destroy)(this);
}

// ----------------------------------------------------------------
// Runtime error (standard exception string holder)
// ----------------------------------------------------------------

/// Own class table word of the runtime error class.
pub const RUNTIME_ERROR_TABLE_WORD: usize = 0xea7084;

/// Capacity word value at or above which the string buffer is
/// heap-held and must be released.
pub const RUNTIME_ERROR_HEAP_CAPACITY: u32 = 0x10;

/// Capacity word stored after teardown: the small-string
/// capacity the empty state reports.
pub const RUNTIME_ERROR_EMPTY_CAPACITY: u32 = 0x0f;

/// The hooks the runtime error teardown uses.
pub struct RuntimeErrorTeardownHooks {
    /// Memory manager block release, run on the string buffer
    /// pointer when the capacity gate passes.
    pub memory_free: MemoryManagerFreeFn,
    /// Exception base teardown, tail-called last with the
    /// object.
    pub exception_base_destroy: ObjectTeardownFn,
}

/// State of a runtime error object. The destructor extent is
/// 0x28 bytes: a string member (data pointer at offset 0x10,
/// length at offset 0x20, capacity at offset 0x24) behind the
/// exception base bytes.
#[repr(C)]
pub struct RuntimeErrorState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Bytes the destructor never touches (offsets 0x04..0x10).
    pub reserved_0x04: [u8; 12],
    /// String data pointer (offset 0x10); released through the
    /// memory manager when the capacity gate passes, and its
    /// lowest byte is zeroed at the end of the body.
    pub string_data_0x10: *mut u8,
    /// Bytes the destructor never touches (offsets 0x14..0x20).
    pub reserved_0x14: [u8; 12],
    /// String length word (offset 0x20); zeroed after the
    /// release step.
    pub string_length_0x20: u32,
    /// String capacity word (offset 0x24); the release gate
    /// reads it, then the body stores the empty capacity.
    pub string_capacity_0x24: u32,
}

impl RuntimeErrorState {
    /// An empty object: no table word, a null string buffer,
    /// zero length and zero capacity.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 12],
            string_data_0x10: ptr::null_mut(),
            reserved_0x14: [0; 12],
            string_length_0x20: 0,
            string_capacity_0x24: 0,
        }
    }
}

/// Teardown for the runtime error object. The steps run in
/// exactly this order:
///
/// 1. The own table word is stored at offset 0.
/// 2. When the capacity word at offset 0x24 is at least 0x10,
///    the string buffer pointer at offset 0x10 is released
///    through the memory manager — a plain block free, with no
///    header decrement and no letter gate.
/// 3. The capacity word is stored as 0x0f, the length word at
///    offset 0x20 is zeroed, and the lowest byte of the data
///    pointer slot at offset 0x10 is zeroed, in that order.
/// 4. The exception base teardown is tail-called with the
///    object.
pub fn destroy_runtime_error(state: &mut RuntimeErrorState, hooks: &RuntimeErrorTeardownHooks) {
    let this = state as *mut RuntimeErrorState as *mut u8;
    state.vtable = RUNTIME_ERROR_TABLE_WORD;
    if state.string_capacity_0x24 >= RUNTIME_ERROR_HEAP_CAPACITY {
        (hooks.memory_free)(state.string_data_0x10);
    }
    state.string_capacity_0x24 = RUNTIME_ERROR_EMPTY_CAPACITY;
    state.string_length_0x20 = 0;
    // The body zeroes the single lowest byte of the data
    // pointer slot, not the whole slot.
    let slot_low_byte = ptr::addr_of_mut!(state.string_data_0x10) as *mut u8;
    unsafe {
        ptr::write(slot_low_byte, 0);
    }
    (hooks.exception_base_destroy)(this);
}

// ----------------------------------------------------------------
// Loaded reference map
// ----------------------------------------------------------------

/// Own class table word of the loaded reference map class.
pub const LOADED_REFERENCE_MAP_TABLE_WORD: usize = 0xdcb994;

/// The hooks the loaded reference map teardown uses.
pub struct LoadedReferenceMapTeardownHooks {
    /// Shared map base teardown, called first with the object.
    pub map_base_destroy: ObjectTeardownFn,
    /// Release entry, called after the map base teardown with
    /// the object.
    pub release: ObjectTeardownFn,
}

/// State of a loaded reference map. The destructor writes
/// only the table word; the remaining bytes belong to the map
/// base sub-object the first hook tears down.
#[repr(C)]
pub struct LoadedReferenceMapState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Bytes the destructor itself never touches
    /// (offsets 0x04..0x18).
    pub reserved_0x04: [u8; 20],
}

impl LoadedReferenceMapState {
    /// An empty object: no table word.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 20],
        }
    }
}

/// Teardown for the loaded reference map. The steps run in
/// exactly this order:
///
/// 1. The own table word is stored at offset 0.
/// 2. The shared map base teardown runs with the object.
/// 3. The release entry runs with the object.
pub fn destroy_loaded_reference_map(
    state: &mut LoadedReferenceMapState,
    hooks: &LoadedReferenceMapTeardownHooks,
) {
    let this = state as *mut LoadedReferenceMapState as *mut u8;
    state.vtable = LOADED_REFERENCE_MAP_TABLE_WORD;
    (hooks.map_base_destroy)(this);
    (hooks.release)(this);
}

// ----------------------------------------------------------------
// IO manager
// ----------------------------------------------------------------

/// Own class table word of the IO manager class.
pub const IO_MANAGER_TABLE_WORD: usize = 0xe896ec;

/// The hooks the IO manager teardown uses.
pub struct IoManagerTeardownHooks {
    /// Deleting entry run on the helper member at offset 0x3c
    /// when it is non-null, with the deleting flag one.
    pub helper_deleting_call: MemberDeletingFn,
    /// Task manager base teardown, called last with the
    /// object.
    pub task_manager_base_destroy: ObjectTeardownFn,
}

/// State of an IO manager. The destructor reads only the
/// helper member at offset 0x3c and writes only the table
/// word.
#[repr(C)]
pub struct IoManagerState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Bytes the destructor never touches (offsets 0x04..0x3c).
    pub reserved_0x04: [u8; 56],
    /// Helper member (offset 0x3c); run through its deleting
    /// entry when non-null. The slot itself is never written.
    pub helper_0x3c: *mut u8,
}

impl IoManagerState {
    /// An empty object: no table word and a null helper.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 56],
            helper_0x3c: ptr::null_mut(),
        }
    }
}

/// Teardown for the IO manager. The steps run in exactly this
/// order:
///
/// 1. The own table word is stored at offset 0.
/// 2. When the helper member at offset 0x3c is non-null, its
///    deleting entry runs on it with the deleting flag one.
/// 3. The task manager base teardown runs with the object.
pub fn destroy_io_manager(state: &mut IoManagerState, hooks: &IoManagerTeardownHooks) {
    let this = state as *mut IoManagerState as *mut u8;
    state.vtable = IO_MANAGER_TABLE_WORD;
    let helper = state.helper_0x3c;
    if !helper.is_null() {
        (hooks.helper_deleting_call)(helper, 1);
    }
    (hooks.task_manager_base_destroy)(this);
}

// ----------------------------------------------------------------
// TES region data (grass)
// ----------------------------------------------------------------

/// Own class table word of the grass region data class.
pub const TES_REGION_DATA_GRASS_TABLE_WORD: usize = 0xdc371c;

/// The hooks the grass region data teardown uses.
pub struct TesRegionDataGrassTeardownHooks {
    /// Deleting entry run on the helper member at offset 0x08
    /// when it is non-null, with the deleting flag one.
    pub helper_deleting_call: MemberDeletingFn,
    /// Region data base teardown, called last with the object.
    pub region_data_base_destroy: ObjectTeardownFn,
}

/// State of a grass region data object. The destructor reads
/// only the helper member at offset 0x08 and writes only the
/// table word.
#[repr(C)]
pub struct TesRegionDataGrassState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Bytes the destructor never touches (offsets 0x04..0x08).
    pub reserved_0x04: [u8; 4],
    /// Helper member (offset 0x08); run through its deleting
    /// entry when non-null. The slot itself is never written.
    pub helper_0x08: *mut u8,
    /// Bytes the destructor never touches (offsets 0x0c..0x14).
    pub reserved_0x0c: [u8; 8],
}

impl TesRegionDataGrassState {
    /// An empty object: no table word and a null helper.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 4],
            helper_0x08: ptr::null_mut(),
            reserved_0x0c: [0; 8],
        }
    }
}

/// Teardown for the grass region data object. The steps run
/// in exactly this order:
///
/// 1. The own table word is stored at offset 0.
/// 2. When the helper member at offset 0x08 is non-null, its
///    deleting entry runs on it with the deleting flag one.
/// 3. The region data base teardown runs with the object.
pub fn destroy_tes_region_data_grass(
    state: &mut TesRegionDataGrassState,
    hooks: &TesRegionDataGrassTeardownHooks,
) {
    let this = state as *mut TesRegionDataGrassState as *mut u8;
    state.vtable = TES_REGION_DATA_GRASS_TABLE_WORD;
    let helper = state.helper_0x08;
    if !helper.is_null() {
        (hooks.helper_deleting_call)(helper, 1);
    }
    (hooks.region_data_base_destroy)(this);
}

// ----------------------------------------------------------------
// TES region data (landscape)
// ----------------------------------------------------------------

/// Own class table word of the landscape region data class.
pub const TES_REGION_DATA_LANDSCAPE_TABLE_WORD: usize = 0xdc3798;

/// The hooks the landscape region data teardown uses.
pub struct TesRegionDataLandscapeTeardownHooks {
    /// Teardown entry run on the user data member at offset
    /// 0x08 when it is non-null.
    pub user_data_destroy: MemberTeardownFn,
    /// Memory manager block release, run on the user data
    /// member after its teardown entry.
    pub memory_free: MemoryManagerFreeFn,
    /// Region data base teardown, called last with the object.
    pub region_data_base_destroy: ObjectTeardownFn,
}

/// State of a landscape region data object. The destructor
/// reads only the user data member at offset 0x08 and writes
/// only the table word.
#[repr(C)]
pub struct TesRegionDataLandscapeState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Bytes the destructor never touches (offsets 0x04..0x08).
    pub reserved_0x04: [u8; 4],
    /// User data member (offset 0x08); torn down and released
    /// when non-null. The slot itself is never written.
    pub user_data_0x08: *mut u8,
    /// Bytes the destructor never touches (offsets 0x0c..0x18).
    pub reserved_0x0c: [u8; 12],
}

impl TesRegionDataLandscapeState {
    /// An empty object: no table word and null user data.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 4],
            user_data_0x08: ptr::null_mut(),
            reserved_0x0c: [0; 12],
        }
    }
}

/// Teardown for the landscape region data object. The steps
/// run in exactly this order:
///
/// 1. The own table word is stored at offset 0.
/// 2. When the user data member at offset 0x08 is non-null,
///    its teardown entry runs on it, then the member is
///    released through the memory manager — a plain block
///    free of the member pointer itself.
/// 3. The region data base teardown runs with the object.
pub fn destroy_tes_region_data_landscape(
    state: &mut TesRegionDataLandscapeState,
    hooks: &TesRegionDataLandscapeTeardownHooks,
) {
    let this = state as *mut TesRegionDataLandscapeState as *mut u8;
    state.vtable = TES_REGION_DATA_LANDSCAPE_TABLE_WORD;
    let user_data = state.user_data_0x08;
    if !user_data.is_null() {
        (hooks.user_data_destroy)(user_data);
        (hooks.memory_free)(user_data);
    }
    (hooks.region_data_base_destroy)(this);
}

// ----------------------------------------------------------------
// Collision listener (first-person overdraw)
// ----------------------------------------------------------------

/// Own class table word of the collision listener class,
/// stored on entry.
pub const FO_COLLISION_LISTENER_TABLE_WORD: usize = 0xde7100;

/// Base class table word stored at offset 0 after the member
/// list teardown, the body's last store.
pub const FO_COLLISION_LISTENER_BASE_TABLE_WORD: usize = 0xde70e8;

/// Address of the global listener word the body clears before
/// its unregister call.
pub const FO_COLLISION_LISTENER_GLOBAL_ADDRESS: usize = 0x10727b8;

/// The hooks the collision listener teardown uses.
pub struct FoCollisionListenerTeardownHooks {
    /// Unregister entry, called with the object after the
    /// global listener word has been cleared.
    pub unregister: ObjectTeardownFn,
    /// List-head teardown entry, called with the object plus
    /// 0x04 after the unregister entry.
    pub list_head_teardown: ListHeadTeardownFn,
}

/// State of a collision listener. The destructor writes the
/// table word twice and hands the sub-object at offset 0x04
/// to the list-head teardown; it reads nothing.
#[repr(C)]
pub struct FoCollisionListenerState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// List sub-object bytes (offsets 0x04..0x14); only the
    /// sub-object address is handed to the list-head teardown.
    pub reserved_0x04: [u8; 16],
}

impl FoCollisionListenerState {
    /// An empty object: no table word.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 16],
        }
    }
}

/// Teardown for the collision listener. The steps run in
/// exactly this order:
///
/// 1. The own table word is stored at offset 0.
/// 2. The global listener word is cleared.
/// 3. The unregister entry runs with the object.
/// 4. The list-head teardown runs with the object plus 0x04.
/// 5. The base table word is stored at offset 0.
pub fn destroy_fo_collision_listener(
    state: &mut FoCollisionListenerState,
    global_listener_word: &mut u32,
    hooks: &FoCollisionListenerTeardownHooks,
) {
    let this = state as *mut FoCollisionListenerState as *mut u8;
    state.vtable = FO_COLLISION_LISTENER_TABLE_WORD;
    *global_listener_word = 0;
    (hooks.unregister)(this);
    (hooks.list_head_teardown)(unsafe { this.add(0x04) });
    state.vtable = FO_COLLISION_LISTENER_BASE_TABLE_WORD;
}

// ----------------------------------------------------------------
// TES land texture
// ----------------------------------------------------------------

/// Own class table word of the land texture class.
pub const TES_LAND_TEXTURE_TABLE_WORD: usize = 0xdccde4;

/// The hooks the land texture teardown uses.
pub struct TesLandTextureTeardownHooks {
    /// List-head teardown entry, called twice with the object
    /// plus 0x20.
    pub list_head_teardown: ListHeadTeardownFn,
    /// TES form base teardown, tail-called last with the
    /// object.
    pub form_base_destroy: ObjectTeardownFn,
}

/// State of a land texture. The destructor writes only the
/// table word and hands the sub-object at offset 0x20 to the
/// list-head teardown twice.
#[repr(C)]
pub struct TesLandTextureState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Bytes the destructor never touches (offsets 0x04..0x20).
    pub reserved_0x04: [u8; 28],
    /// List sub-object bytes (offsets 0x20..0x2c); only the
    /// sub-object address is handed to the list-head teardown.
    pub reserved_0x20: [u8; 12],
}

impl TesLandTextureState {
    /// An empty object: no table word.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 28],
            reserved_0x20: [0; 12],
        }
    }
}

/// Teardown for the land texture. The steps run in exactly
/// this order:
///
/// 1. The own table word is stored at offset 0.
/// 2. The list-head teardown runs with the object plus 0x20.
/// 3. The list-head teardown runs a second time with the same
///    address.
/// 4. The TES form base teardown is tail-called with the
///    object.
pub fn destroy_tes_land_texture(
    state: &mut TesLandTextureState,
    hooks: &TesLandTextureTeardownHooks,
) {
    let this = state as *mut TesLandTextureState as *mut u8;
    state.vtable = TES_LAND_TEXTURE_TABLE_WORD;
    let list = unsafe { this.add(0x20) };
    (hooks.list_head_teardown)(list);
    (hooks.list_head_teardown)(list);
    (hooks.form_base_destroy)(this);
}

#[cfg(test)]
mod fam4_n5c_dtor_tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Mutex;

    static EVENTS: Mutex<Vec<String>> = Mutex::new(Vec::new());
    static TEST_LOCK: Mutex<()> = Mutex::new(());
    /// Address of the global listener word of the test that is
    /// currently running, so the recording unregister entry can
    /// observe it at call time.
    static OBSERVED_GLOBAL: AtomicUsize = AtomicUsize::new(0);

    fn reset_events() {
        EVENTS.lock().unwrap().clear();
    }

    fn events() -> Vec<String> {
        EVENTS.lock().unwrap().clone()
    }

    fn word_at(object: *mut u8) -> usize {
        unsafe { *(object as *const usize) }
    }

    fn log(label: &str, arg: *mut u8) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("{}:{}:{:#x}", label, arg as usize, word_at(arg)));
    }

    fn rec_owner_call(object: *mut u8) {
        log("owner_call", object);
    }

    fn rec_form_base(object: *mut u8) {
        log("form_base", object);
    }

    fn rec_map_base(object: *mut u8) {
        log("map_base", object);
    }

    fn rec_release(object: *mut u8) {
        log("release", object);
    }

    fn rec_task_base(object: *mut u8) {
        log("task_base", object);
    }

    fn rec_region_base(object: *mut u8) {
        log("region_base", object);
    }

    fn rec_exception_base(object: *mut u8) {
        log("exception_base", object);
    }

    fn rec_exception_base_fields(object: *mut u8) {
        let state = unsafe { &*(object as *const RuntimeErrorState) };
        EVENTS.lock().unwrap().push(format!(
            "exception_base:{}:cap={}:len={}",
            object as usize, state.string_capacity_0x24, state.string_length_0x20
        ));
    }

    fn rec_list_head(list: *mut u8) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("list_head:{}", list as usize));
    }

    fn rec_unregister(object: *mut u8) {
        let global_addr = OBSERVED_GLOBAL.load(Ordering::SeqCst);
        let global_value = unsafe { *(global_addr as *const u32) };
        EVENTS.lock().unwrap().push(format!(
            "unregister:{}:{:#x}:global={}",
            object as usize,
            word_at(object),
            global_value
        ));
    }

    fn rec_free(block: *mut u8) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("free:{}", block as usize));
    }

    fn rec_deleting(member: *mut u8, flag: u32) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("deleting:{}:{}", member as usize, flag));
    }

    fn rec_user_data_destroy(member: *mut u8) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("user_data_destroy:{}", member as usize));
    }

    // ------------------------------------------------------------
    // TES object
    // ------------------------------------------------------------

    fn tes_object_hooks() -> TesObjectTeardownHooks {
        TesObjectTeardownHooks {
            owner_present_call: rec_owner_call,
            form_base_destroy: rec_form_base,
        }
    }

    #[test]
    fn tes_object_null_owner_skips_member_call() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = TesObjectState::new();
        state.vtable = 0xdead;
        let this = &mut state as *mut TesObjectState as usize;
        destroy_tes_object(&mut state, &tes_object_hooks());
        assert_eq!(state.vtable, TES_OBJECT_TABLE_WORD);
        assert_eq!(
            events(),
            vec![format!(
                "form_base:{}:{:#x}",
                this, TES_OBJECT_TABLE_WORD
            )]
        );
    }

    #[test]
    fn tes_object_present_owner_calls_with_this_before_base() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut owner_block = 0_usize;
        let mut state = TesObjectState::new();
        state.owner_0x18 = &mut owner_block as *mut usize as *mut u8;
        let owner = state.owner_0x18;
        let this = &mut state as *mut TesObjectState as usize;
        destroy_tes_object(&mut state, &tes_object_hooks());
        // The member call receives the object itself, not the
        // owner, and observes the table word already stored.
        assert_eq!(
            events(),
            vec![
                format!("owner_call:{}:{:#x}", this, TES_OBJECT_TABLE_WORD),
                format!("form_base:{}:{:#x}", this, TES_OBJECT_TABLE_WORD),
            ]
        );
        assert_eq!(state.owner_0x18, owner);
    }

    #[test]
    fn tes_object_owner_equal_to_this_still_calls() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = TesObjectState::new();
        let this_ptr = &mut state as *mut TesObjectState as *mut u8;
        state.owner_0x18 = this_ptr;
        destroy_tes_object(&mut state, &tes_object_hooks());
        assert_eq!(
            events(),
            vec![
                format!(
                    "owner_call:{}:{:#x}",
                    this_ptr as usize, TES_OBJECT_TABLE_WORD
                ),
                format!(
                    "form_base:{}:{:#x}",
                    this_ptr as usize, TES_OBJECT_TABLE_WORD
                ),
            ]
        );
    }

    // ------------------------------------------------------------
    // Runtime error
    // ------------------------------------------------------------

    fn runtime_error_hooks() -> RuntimeErrorTeardownHooks {
        RuntimeErrorTeardownHooks {
            memory_free: rec_free,
            exception_base_destroy: rec_exception_base,
        }
    }

    #[test]
    fn runtime_error_at_capacity_boundary_frees_plain() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = RuntimeErrorState::new();
        state.string_data_0x10 = 0x1234_5678_usize as *mut u8;
        state.string_length_0x20 = 0x10;
        state.string_capacity_0x24 = 0x10;
        let data = state.string_data_0x10;
        let this = &mut state as *mut RuntimeErrorState as usize;
        destroy_runtime_error(&mut state, &runtime_error_hooks());
        assert_eq!(
            events(),
            vec![
                format!("free:{}", data as usize),
                format!(
                    "exception_base:{}:{:#x}",
                    this, RUNTIME_ERROR_TABLE_WORD
                ),
            ]
        );
        assert_eq!(state.vtable, RUNTIME_ERROR_TABLE_WORD);
        assert_eq!(state.string_capacity_0x24, RUNTIME_ERROR_EMPTY_CAPACITY);
        assert_eq!(state.string_length_0x20, 0);
        // Only the lowest byte of the data slot is zeroed.
        assert_eq!(state.string_data_0x10 as usize, 0x1234_5600);
    }

    #[test]
    fn runtime_error_below_capacity_skips_free_but_resets() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = RuntimeErrorState::new();
        state.string_data_0x10 = 0x2345_6741_usize as *mut u8;
        state.string_length_0x20 = 9;
        state.string_capacity_0x24 = 0x0f;
        let this = &mut state as *mut RuntimeErrorState as usize;
        destroy_runtime_error(&mut state, &runtime_error_hooks());
        assert_eq!(
            events(),
            vec![format!(
                "exception_base:{}:{:#x}",
                this, RUNTIME_ERROR_TABLE_WORD
            )]
        );
        assert_eq!(state.string_capacity_0x24, RUNTIME_ERROR_EMPTY_CAPACITY);
        assert_eq!(state.string_length_0x20, 0);
        assert_eq!(state.string_data_0x10 as usize, 0x2345_6700);
    }

    #[test]
    fn runtime_error_large_capacity_frees_once() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = RuntimeErrorState::new();
        state.string_data_0x10 = 0x3456_7000_usize as *mut u8;
        state.string_length_0x20 = 0x40;
        state.string_capacity_0x24 = 0x41;
        let data = state.string_data_0x10;
        destroy_runtime_error(&mut state, &runtime_error_hooks());
        assert_eq!(
            events().first().cloned(),
            Some(format!("free:{}", data as usize))
        );
        assert_eq!(
            events().iter().filter(|e| e.starts_with("free:")).count(),
            1
        );
    }

    #[test]
    fn runtime_error_stores_land_before_base_tail() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = RuntimeErrorState::new();
        state.string_data_0x10 = 0x4567_8000_usize as *mut u8;
        state.string_length_0x20 = 0x20;
        state.string_capacity_0x24 = 0x20;
        let hooks = RuntimeErrorTeardownHooks {
            memory_free: rec_free,
            exception_base_destroy: rec_exception_base_fields,
        };
        let this = &mut state as *mut RuntimeErrorState as usize;
        destroy_runtime_error(&mut state, &hooks);
        // The base entry observes the capacity and length
        // already reset.
        assert_eq!(
            events().last().cloned(),
            Some(format!(
                "exception_base:{}:cap={}:len=0",
                this, RUNTIME_ERROR_EMPTY_CAPACITY
            ))
        );
    }

    // ------------------------------------------------------------
    // Loaded reference map
    // ------------------------------------------------------------

    fn loaded_reference_map_hooks() -> LoadedReferenceMapTeardownHooks {
        LoadedReferenceMapTeardownHooks {
            map_base_destroy: rec_map_base,
            release: rec_release,
        }
    }

    #[test]
    fn loaded_reference_map_runs_map_base_then_release() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = LoadedReferenceMapState::new();
        state.vtable = 0xdead;
        let this = &mut state as *mut LoadedReferenceMapState as usize;
        destroy_loaded_reference_map(&mut state, &loaded_reference_map_hooks());
        assert_eq!(
            events(),
            vec![
                format!(
                    "map_base:{}:{:#x}",
                    this, LOADED_REFERENCE_MAP_TABLE_WORD
                ),
                format!(
                    "release:{}:{:#x}",
                    this, LOADED_REFERENCE_MAP_TABLE_WORD
                ),
            ]
        );
        assert_eq!(state.vtable, LOADED_REFERENCE_MAP_TABLE_WORD);
    }

    #[test]
    fn loaded_reference_map_both_entries_receive_this() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = LoadedReferenceMapState::new();
        let mut other = LoadedReferenceMapState::new();
        other.vtable = 0xbeef;
        let this = &mut state as *mut LoadedReferenceMapState as usize;
        destroy_loaded_reference_map(&mut state, &loaded_reference_map_hooks());
        assert!(events().iter().all(|e| e.contains(&format!(":{}", this))));
        assert_eq!(other.vtable, 0xbeef);
    }

    #[test]
    fn loaded_reference_map_leaves_reserved_bytes_untouched() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = LoadedReferenceMapState::new();
        state.reserved_0x04 = [0x5a; 20];
        destroy_loaded_reference_map(&mut state, &loaded_reference_map_hooks());
        assert_eq!(state.reserved_0x04, [0x5a; 20]);
        assert_eq!(events().len(), 2);
    }

    // ------------------------------------------------------------
    // IO manager
    // ------------------------------------------------------------

    fn io_manager_hooks() -> IoManagerTeardownHooks {
        IoManagerTeardownHooks {
            helper_deleting_call: rec_deleting,
            task_manager_base_destroy: rec_task_base,
        }
    }

    #[test]
    fn io_manager_null_helper_skips_deleting_call() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = IoManagerState::new();
        let this = &mut state as *mut IoManagerState as usize;
        destroy_io_manager(&mut state, &io_manager_hooks());
        assert_eq!(
            events(),
            vec![format!(
                "task_base:{}:{:#x}",
                this, IO_MANAGER_TABLE_WORD
            )]
        );
        assert_eq!(state.vtable, IO_MANAGER_TABLE_WORD);
    }

    #[test]
    fn io_manager_present_helper_deleted_before_base() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut helper_block = 0_usize;
        let mut state = IoManagerState::new();
        state.helper_0x3c = &mut helper_block as *mut usize as *mut u8;
        let helper = state.helper_0x3c;
        let this = &mut state as *mut IoManagerState as usize;
        destroy_io_manager(&mut state, &io_manager_hooks());
        assert_eq!(
            events(),
            vec![
                format!("deleting:{}:1", helper as usize),
                format!("task_base:{}:{:#x}", this, IO_MANAGER_TABLE_WORD),
            ]
        );
        assert_eq!(state.helper_0x3c, helper);
    }

    #[test]
    fn io_manager_deleting_receives_helper_not_this() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut helper_block = 0_usize;
        let mut state = IoManagerState::new();
        state.helper_0x3c = &mut helper_block as *mut usize as *mut u8;
        let helper = state.helper_0x3c as usize;
        let this = &mut state as *mut IoManagerState as usize;
        assert_ne!(helper, this);
        destroy_io_manager(&mut state, &io_manager_hooks());
        assert!(events()[0].contains(&format!("deleting:{}:1", helper)));
    }

    // ------------------------------------------------------------
    // Grass region data
    // ------------------------------------------------------------

    fn grass_hooks() -> TesRegionDataGrassTeardownHooks {
        TesRegionDataGrassTeardownHooks {
            helper_deleting_call: rec_deleting,
            region_data_base_destroy: rec_region_base,
        }
    }

    #[test]
    fn grass_null_helper_skips_deleting_call() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = TesRegionDataGrassState::new();
        let this = &mut state as *mut TesRegionDataGrassState as usize;
        destroy_tes_region_data_grass(&mut state, &grass_hooks());
        assert_eq!(
            events(),
            vec![format!(
                "region_base:{}:{:#x}",
                this, TES_REGION_DATA_GRASS_TABLE_WORD
            )]
        );
        assert_eq!(state.vtable, TES_REGION_DATA_GRASS_TABLE_WORD);
    }

    #[test]
    fn grass_present_helper_deleted_before_base() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut helper_block = 0_usize;
        let mut state = TesRegionDataGrassState::new();
        state.helper_0x08 = &mut helper_block as *mut usize as *mut u8;
        let helper = state.helper_0x08;
        let this = &mut state as *mut TesRegionDataGrassState as usize;
        destroy_tes_region_data_grass(&mut state, &grass_hooks());
        assert_eq!(
            events(),
            vec![
                format!("deleting:{}:1", helper as usize),
                format!(
                    "region_base:{}:{:#x}",
                    this, TES_REGION_DATA_GRASS_TABLE_WORD
                ),
            ]
        );
        assert_eq!(state.helper_0x08, helper);
    }

    #[test]
    fn grass_deleting_receives_helper_not_this() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut helper_block = 0_usize;
        let mut state = TesRegionDataGrassState::new();
        state.helper_0x08 = &mut helper_block as *mut usize as *mut u8;
        let helper = state.helper_0x08 as usize;
        let this = &mut state as *mut TesRegionDataGrassState as usize;
        assert_ne!(helper, this);
        destroy_tes_region_data_grass(&mut state, &grass_hooks());
        assert!(events()[0].contains(&format!("deleting:{}:1", helper)));
    }

    // ------------------------------------------------------------
    // Landscape region data
    // ------------------------------------------------------------

    fn landscape_hooks() -> TesRegionDataLandscapeTeardownHooks {
        TesRegionDataLandscapeTeardownHooks {
            user_data_destroy: rec_user_data_destroy,
            memory_free: rec_free,
            region_data_base_destroy: rec_region_base,
        }
    }

    #[test]
    fn landscape_null_user_data_skips_member_steps() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = TesRegionDataLandscapeState::new();
        let this = &mut state as *mut TesRegionDataLandscapeState as usize;
        destroy_tes_region_data_landscape(&mut state, &landscape_hooks());
        assert_eq!(
            events(),
            vec![format!(
                "region_base:{}:{:#x}",
                this, TES_REGION_DATA_LANDSCAPE_TABLE_WORD
            )]
        );
        assert_eq!(state.vtable, TES_REGION_DATA_LANDSCAPE_TABLE_WORD);
    }

    #[test]
    fn landscape_user_data_destroyed_then_freed_then_base() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut user_block = 0_usize;
        let mut state = TesRegionDataLandscapeState::new();
        state.user_data_0x08 = &mut user_block as *mut usize as *mut u8;
        let member = state.user_data_0x08;
        let this = &mut state as *mut TesRegionDataLandscapeState as usize;
        destroy_tes_region_data_landscape(&mut state, &landscape_hooks());
        assert_eq!(
            events(),
            vec![
                format!("user_data_destroy:{}", member as usize),
                format!("free:{}", member as usize),
                format!(
                    "region_base:{}:{:#x}",
                    this, TES_REGION_DATA_LANDSCAPE_TABLE_WORD
                ),
            ]
        );
        assert_eq!(state.user_data_0x08, member);
    }

    #[test]
    fn landscape_free_receives_member_pointer_itself() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut user_block = [0_u8; 32];
        let mut state = TesRegionDataLandscapeState::new();
        state.user_data_0x08 = user_block.as_mut_ptr();
        let member = state.user_data_0x08 as usize;
        destroy_tes_region_data_landscape(&mut state, &landscape_hooks());
        // A plain free of the member pointer: not the member
        // minus a header offset, not the owner object.
        assert!(events().contains(&format!("free:{}", member)));
        assert!(!events().contains(&format!("free:{}", member - 8)));
    }

    // ------------------------------------------------------------
    // Collision listener
    // ------------------------------------------------------------

    fn collision_listener_hooks() -> FoCollisionListenerTeardownHooks {
        FoCollisionListenerTeardownHooks {
            unregister: rec_unregister,
            list_head_teardown: rec_list_head,
        }
    }

    #[test]
    fn collision_listener_clears_global_before_unregister() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut global_word: u32 = 0x77;
        OBSERVED_GLOBAL.store(
            &global_word as *const u32 as usize,
            Ordering::SeqCst,
        );
        let mut state = FoCollisionListenerState::new();
        let this = &mut state as *mut FoCollisionListenerState as usize;
        destroy_fo_collision_listener(
            &mut state,
            &mut global_word,
            &collision_listener_hooks(),
        );
        assert_eq!(global_word, 0);
        assert_eq!(
            events()[0],
            format!(
                "unregister:{}:{:#x}:global=0",
                this, FO_COLLISION_LISTENER_TABLE_WORD
            )
        );
    }

    #[test]
    fn collision_listener_list_teardown_gets_plus_four_after_unregister() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut global_word: u32 = 1;
        OBSERVED_GLOBAL.store(
            &global_word as *const u32 as usize,
            Ordering::SeqCst,
        );
        let mut state = FoCollisionListenerState::new();
        let this = &mut state as *mut FoCollisionListenerState as usize;
        destroy_fo_collision_listener(
            &mut state,
            &mut global_word,
            &collision_listener_hooks(),
        );
        assert_eq!(events().len(), 2);
        assert_eq!(events()[1], format!("list_head:{}", this + 4));
    }

    #[test]
    fn collision_listener_stores_base_table_word_last() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut global_word: u32 = 0;
        OBSERVED_GLOBAL.store(
            &global_word as *const u32 as usize,
            Ordering::SeqCst,
        );
        let mut state = FoCollisionListenerState::new();
        state.vtable = 0xdead;
        destroy_fo_collision_listener(
            &mut state,
            &mut global_word,
            &collision_listener_hooks(),
        );
        // The unregister entry observed the own table word; the
        // final stored word is the base table word.
        assert!(events()[0].contains(&format!(
            "{:#x}",
            FO_COLLISION_LISTENER_TABLE_WORD
        )));
        assert_eq!(state.vtable, FO_COLLISION_LISTENER_BASE_TABLE_WORD);
    }

    // ------------------------------------------------------------
    // TES land texture
    // ------------------------------------------------------------

    fn land_texture_hooks() -> TesLandTextureTeardownHooks {
        TesLandTextureTeardownHooks {
            list_head_teardown: rec_list_head,
            form_base_destroy: rec_form_base,
        }
    }

    #[test]
    fn land_texture_tears_list_twice_then_base() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = TesLandTextureState::new();
        let this = &mut state as *mut TesLandTextureState as usize;
        destroy_tes_land_texture(&mut state, &land_texture_hooks());
        assert_eq!(
            events(),
            vec![
                format!("list_head:{}", this + 0x20),
                format!("list_head:{}", this + 0x20),
                format!(
                    "form_base:{}:{:#x}",
                    this, TES_LAND_TEXTURE_TABLE_WORD
                ),
            ]
        );
        assert_eq!(state.vtable, TES_LAND_TEXTURE_TABLE_WORD);
    }

    #[test]
    fn land_texture_list_address_is_member_offset_not_this() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = TesLandTextureState::new();
        let this = &mut state as *mut TesLandTextureState as usize;
        destroy_tes_land_texture(&mut state, &land_texture_hooks());
        assert_eq!(events()[0], format!("list_head:{}", this + 0x20));
    }

    #[test]
    fn land_texture_leaves_member_bytes_untouched() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = TesLandTextureState::new();
        state.reserved_0x20 = [0xa5; 12];
        destroy_tes_land_texture(&mut state, &land_texture_hooks());
        assert_eq!(state.reserved_0x20, [0xa5; 12]);
        assert_eq!(
            events()
                .iter()
                .filter(|e| e.starts_with("list_head:"))
                .count(),
            2
        );
    }
}
