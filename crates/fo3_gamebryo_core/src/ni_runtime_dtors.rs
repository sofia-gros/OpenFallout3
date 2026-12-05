//! Ni geometry runtime destructor core.
//!
//! Two destructor bodies of the Ni geometry family are modelled
//! here, each as a state struct at the original field widths plus a
//! destroy function whose every external effect is a caller-supplied
//! hook or entry placed at its exact position in the original
//! trace. Neither body writes a member slot after reading it: apart
//! from the vtable word restored at the start, every field keeps
//! the value it had on entry.
//!
//! The triangle shape data body is unusual in the family: the
//! object's own table names the body itself as its deleting
//! destructor, so the member teardown, the base call and the
//! flag-gated release of the object block all live in the one
//! function. Its trace is: restore the own table word; release the
//! triangle points array through the plain free entry when it is
//! non-null; when the linked structure head at offset 0x54 is
//! non-null, free the word stored at the head's start, run the
//! deleting call on the node stored at the head's offset 0x10 when
//! that node is non-null, and release the head itself through the
//! memory manager; release the second owned array at offset 0x4c
//! through the memory manager unconditionally; run the base
//! teardown; and finally, only when bit zero of the deleting flag
//! is set, release the object itself through the scalar free entry
//! with the object's extent. The body returns the object pointer.
//!
//! The triangle shape and triangle strips geometry classes share
//! one destructor body outright (their tables name the same
//! deleting wrapper, which calls the one body): the body only
//! restores the shared base table word and tail-calls the geometry
//! base teardown. The two classes differ only in the own table
//! word their objects carry on entry, so one state and one destroy
//! serve both.

use std::ptr;

/// Signature of the plain heap free entry used for arrays owned
/// outright by the object. The entry receives the block pointer;
/// its own handling governs what a null value does.
pub type NiFreeFn = fn(*mut u8);

/// Signature of the memory manager's block release entry. The
/// manager singleton is implicit on the callee side; the entry
/// receives only the block pointer.
pub type MemoryManagerFreeFn = fn(*mut u8);

/// Signature of the scalar free entry that returns a deleted
/// object to its allocator. The entry receives the object pointer
/// and the object's extent in bytes.
pub type ScalarFreeFn = fn(*mut u8, u32);

/// Signature of the deleting call made on the node stored at
/// offset 0x10 of the linked structure head. The call's own
/// deleting flag is fixed at one by the trace, so the entry
/// receives only the node pointer.
pub type LinkedNodeDeleteFn = fn(*mut u8);

/// Signature of the base teardown run at the end of the triangle
/// shape data body. The entry receives the owner object.
pub type TriShapeDataBaseDestroyFn = fn(*mut NiTriShapeDataState);

/// Signature of the base teardown the shared geometry body
/// tail-calls. The entry receives the owner object.
pub type TriBasedGeomBaseDestroyFn = fn(*mut NiTriBasedGeomState);

/// The caller-supplied hooks for the triangle shape data
/// teardown, one per distinct external effect in the trace that
/// is not a plain free entry.
pub struct NiTriShapeDataTeardownHooks {
    /// The deleting call run on the node at the linked head's
    /// offset 0x10, when that node is non-null.
    pub delete_linked_node: LinkedNodeDeleteFn,
    /// The base teardown, run after every member release.
    pub base_destroy: TriShapeDataBaseDestroyFn,
}

/// The table words restored by the triangle shape data teardown.
pub struct NiTriShapeDataTableWords {
    /// The object's own table word, restored at offset 0 before
    /// any other effect.
    pub own_vtable: usize,
}

/// Header of the linked structure whose head pointer is stored at
/// offset 0x54 of the triangle shape data object. Only the two
/// pointer words are read by the teardown: the word at the start
/// is freed through the plain free entry, and the node at offset
/// 0x10 receives the deleting call.
#[repr(C)]
pub struct NiTriShapeDataLinkedNode {
    /// Owned word at offset 0; freed unconditionally once the
    /// head itself is known to be non-null.
    pub first_word_0x00: *mut u8,
    /// Bytes between the two pointer words (offsets 8..0x10); the
    /// teardown never touches them.
    pub reserved_0x08: [u8; 8],
    /// Node at offset 0x10; receives the deleting call when
    /// non-null.
    pub next_node_0x10: *mut u8,
}

/// State of the triangle shape data object. The object's extent
/// is 0x58 bytes: a base region (offsets 0x04..0x40) whose
/// teardown lives entirely inside the base hook, then the
/// object's own members. The destructor reads only the three
/// pointer members and writes only the vtable word.
#[repr(C)]
pub struct NiTriShapeDataState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Base region (offsets 0x04..0x40); the destructor never
    /// touches it.
    pub base_region_0x04: [u8; 0x3c],
    /// Triangle count word (offset 0x40); untouched.
    pub triangle_count_0x40: u16,
    /// Padding (offsets 0x42..0x44).
    pub reserved_0x42: [u8; 2],
    /// Index count word (offset 0x44), three times the triangle
    /// count; untouched.
    pub triangle_index_count_0x44: u32,
    /// Triangle points array (offset 0x48); released through the
    /// plain free entry when non-null. The slot is never written.
    pub triangle_points_0x48: *mut u8,
    /// Second owned array (offset 0x4c); released through the
    /// memory manager unconditionally, whatever value it holds.
    /// The slot is never written.
    pub second_array_0x4c: *mut u8,
    /// Count word for the linked structure (offset 0x50);
    /// untouched.
    pub structure_count_0x50: u16,
    /// Padding (offsets 0x52..0x54).
    pub reserved_0x52: [u8; 2],
    /// Head of the linked structure (offset 0x54); its teardown
    /// runs when non-null. The slot is never written.
    pub linked_head_0x54: *mut u8,
}

impl NiTriShapeDataState {
    /// An empty object: no table word, zeroed base region and
    /// counts, and all three pointers null.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            base_region_0x04: [0; 0x3c],
            triangle_count_0x40: 0,
            reserved_0x42: [0; 2],
            triangle_index_count_0x44: 0,
            triangle_points_0x48: ptr::null_mut(),
            second_array_0x4c: ptr::null_mut(),
            structure_count_0x50: 0,
            reserved_0x52: [0; 2],
            linked_head_0x54: ptr::null_mut(),
        }
    }
}

/// Teardown for the triangle shape data object, which is also
/// its deleting destructor. The steps run in exactly this order:
///
/// 1. The own table word is restored at offset 0.
/// 2. If the triangle points array at offset 0x48 is non-null, it
///    is released through the plain free entry.
/// 3. If the linked head at offset 0x54 is non-null: the word at
///    the head's start is released through the plain free entry
///    (unconditionally inside this branch); if the node at the
///    head's offset 0x10 is non-null, the deleting-call hook runs
///    on it; the head itself is released through the memory
///    manager.
/// 4. The array at offset 0x4c is released through the memory
///    manager, unconditionally.
/// 5. The base teardown hook runs.
/// 6. If bit zero of `delete_flags` is set, the object itself is
///    released through the scalar free entry with extent 0x58.
///
/// No member slot is ever written. Returns the object pointer,
/// whether or not step 6 ran.
pub fn destroy_tri_shape_data(
    state: &mut NiTriShapeDataState,
    tables: &NiTriShapeDataTableWords,
    hooks: &NiTriShapeDataTeardownHooks,
    ni_free: NiFreeFn,
    manager_free: MemoryManagerFreeFn,
    scalar_free: ScalarFreeFn,
    delete_flags: u32,
) -> *mut NiTriShapeDataState {
    state.vtable = tables.own_vtable;
    if !state.triangle_points_0x48.is_null() {
        ni_free(state.triangle_points_0x48);
    }
    if !state.linked_head_0x54.is_null() {
        // The caller guarantees the head points at a live linked
        // structure header with the modelled layout.
        let head = state.linked_head_0x54 as *const NiTriShapeDataLinkedNode;
        let first_word = unsafe { (*head).first_word_0x00 };
        ni_free(first_word);
        let next_node = unsafe { (*head).next_node_0x10 };
        if !next_node.is_null() {
            (hooks.delete_linked_node)(next_node);
        }
        manager_free(state.linked_head_0x54);
    }
    manager_free(state.second_array_0x4c);
    (hooks.base_destroy)(state);
    if delete_flags & 1 != 0 {
        scalar_free(state as *mut NiTriShapeDataState as *mut u8, 0x58);
    }
    state
}

/// The table words restored by the shared geometry teardown.
pub struct NiTriBasedGeomTableWords {
    /// The shared base table word, restored at offset 0. Both
    /// classes that share the body reset to this same word; they
    /// differ only in the own word the object carried on entry.
    pub base_vtable: usize,
}

/// The caller-supplied hooks for the shared geometry teardown.
pub struct NiTriBasedGeomTeardownHooks {
    /// The geometry base teardown, tail-called as the body's
    /// last step.
    pub base_destroy: TriBasedGeomBaseDestroyFn,
}

/// State of a triangle-based geometry object (the triangle shape
/// and triangle strips classes share this exact shape in the
/// destructor's view). The object's extent is 0xc4 bytes; the
/// body touches only the vtable word, and the whole remaining
/// region belongs to the base subobjects, whose teardown lives
/// entirely inside the base hook.
#[repr(C)]
pub struct NiTriBasedGeomState {
    /// Vtable word (offset 0). On entry it holds the object's
    /// own class table word, which differs per class; the body
    /// restores the shared base table word over it.
    pub vtable: usize,
    /// Base region (offsets 0x04..0xc4); the destructor never
    /// touches it.
    pub base_region_0x04: [u8; 0xc0],
}

impl NiTriBasedGeomState {
    /// An empty object: no table word and a zeroed base region.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            base_region_0x04: [0; 0xc0],
        }
    }
}

/// The shared teardown of the triangle shape and triangle strips
/// geometry objects. The steps run in exactly this order:
///
/// 1. The shared base table word is restored at offset 0.
/// 2. The base teardown hook runs.
///
/// Nothing else is read or written.
pub fn destroy_tri_based_geom(
    state: &mut NiTriBasedGeomState,
    tables: &NiTriBasedGeomTableWords,
    hooks: &NiTriBasedGeomTeardownHooks,
) {
    state.vtable = tables.base_vtable;
    (hooks.base_destroy)(state);
}

#[cfg(test)]
mod fam4_m5_dtor_tests {
    use super::*;
    use std::sync::Mutex;

    /// Ordered event log shared by the recording entries below.
    /// Each entry names the effect and the value it carried.
    static EVENTS: Mutex<Vec<String>> = Mutex::new(Vec::new());
    /// Serialises these tests, which share the recording entries.
    static TEST_LOCK: Mutex<()> = Mutex::new(());

    fn reset_events() {
        EVENTS.lock().unwrap().clear();
    }

    fn events() -> Vec<String> {
        EVENTS.lock().unwrap().clone()
    }

    fn recording_ni_free(block: *mut u8) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("ni_free:{}", block as usize));
    }

    fn recording_manager_free(block: *mut u8) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("manager_free:{}", block as usize));
    }

    fn recording_scalar_free(block: *mut u8, size: u32) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("scalar_free:{}:{}", block as usize, size));
    }

    fn recording_delete_linked_node(node: *mut u8) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("delete_node:{}", node as usize));
    }

    fn recording_base_data(owner: *mut NiTriShapeDataState) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("base_data:{}", owner as usize));
    }

    fn recording_base_geom(owner: *mut NiTriBasedGeomState) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("base_geom:{}", owner as usize));
    }

    fn tri_shape_data_hooks() -> NiTriShapeDataTeardownHooks {
        NiTriShapeDataTeardownHooks {
            delete_linked_node: recording_delete_linked_node,
            base_destroy: recording_base_data,
        }
    }

    fn tri_shape_data_tables() -> NiTriShapeDataTableWords {
        NiTriShapeDataTableWords {
            own_vtable: 0xe233d4,
        }
    }

    fn tri_based_geom_hooks() -> NiTriBasedGeomTeardownHooks {
        NiTriBasedGeomTeardownHooks {
            base_destroy: recording_base_geom,
        }
    }

    fn tri_based_geom_tables() -> NiTriBasedGeomTableWords {
        NiTriBasedGeomTableWords {
            base_vtable: 0xe24a5c,
        }
    }

    #[test]
    fn tri_shape_data_runs_full_teardown_in_trace_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut points_block = 0_u32;
        let mut second_block = 0_u32;
        let mut head_first_block = 0_u32;
        let mut next_block = 0_u32;
        let mut head_node = NiTriShapeDataLinkedNode {
            first_word_0x00: &mut head_first_block as *mut u32 as *mut u8,
            reserved_0x08: [0; 8],
            next_node_0x10: &mut next_block as *mut u32 as *mut u8,
        };
        let mut state = NiTriShapeDataState::new();
        state.vtable = 0xdead;
        state.triangle_count_0x40 = 7;
        state.triangle_index_count_0x44 = 21;
        state.triangle_points_0x48 = &mut points_block as *mut u32 as *mut u8;
        state.second_array_0x4c = &mut second_block as *mut u32 as *mut u8;
        state.structure_count_0x50 = 3;
        state.linked_head_0x54 = &mut head_node as *mut NiTriShapeDataLinkedNode as *mut u8;
        let points = state.triangle_points_0x48;
        let second = state.second_array_0x4c;
        let head = state.linked_head_0x54;
        let head_first = head_node.first_word_0x00;
        let head_next = head_node.next_node_0x10;
        let state_ptr = &mut state as *mut NiTriShapeDataState;
        let returned = destroy_tri_shape_data(
            &mut state,
            &tri_shape_data_tables(),
            &tri_shape_data_hooks(),
            recording_ni_free,
            recording_manager_free,
            recording_scalar_free,
            1,
        );
        assert_eq!(returned, state_ptr);
        assert_eq!(
            events(),
            vec![
                format!("ni_free:{}", points as usize),
                format!("ni_free:{}", head_first as usize),
                format!("delete_node:{}", head_next as usize),
                format!("manager_free:{}", head as usize),
                format!("manager_free:{}", second as usize),
                format!("base_data:{}", state_ptr as usize),
                format!("scalar_free:{}:88", state_ptr as usize),
            ]
        );
        // Only the vtable word changed; every member keeps its
        // pre-destroy value (no zero stores anywhere).
        assert_eq!(state.vtable, 0xe233d4);
        assert_eq!(state.triangle_count_0x40, 7);
        assert_eq!(state.triangle_index_count_0x44, 21);
        assert_eq!(state.triangle_points_0x48, points);
        assert_eq!(state.second_array_0x4c, second);
        assert_eq!(state.structure_count_0x50, 3);
        assert_eq!(state.linked_head_0x54, head);
    }

    #[test]
    fn tri_shape_data_with_null_points_skips_only_the_first_free() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut second_block = 0_u32;
        let mut head_first_block = 0_u32;
        let mut next_block = 0_u32;
        let mut head_node = NiTriShapeDataLinkedNode {
            first_word_0x00: &mut head_first_block as *mut u32 as *mut u8,
            reserved_0x08: [0; 8],
            next_node_0x10: &mut next_block as *mut u32 as *mut u8,
        };
        let mut state = NiTriShapeDataState::new();
        state.second_array_0x4c = &mut second_block as *mut u32 as *mut u8;
        state.linked_head_0x54 = &mut head_node as *mut NiTriShapeDataLinkedNode as *mut u8;
        let second = state.second_array_0x4c;
        let head = state.linked_head_0x54;
        let head_first = head_node.first_word_0x00;
        let head_next = head_node.next_node_0x10;
        let state_ptr = &mut state as *mut NiTriShapeDataState;
        destroy_tri_shape_data(
            &mut state,
            &tri_shape_data_tables(),
            &tri_shape_data_hooks(),
            recording_ni_free,
            recording_manager_free,
            recording_scalar_free,
            1,
        );
        assert_eq!(
            events(),
            vec![
                format!("ni_free:{}", head_first as usize),
                format!("delete_node:{}", head_next as usize),
                format!("manager_free:{}", head as usize),
                format!("manager_free:{}", second as usize),
                format!("base_data:{}", state_ptr as usize),
                format!("scalar_free:{}:88", state_ptr as usize),
            ]
        );
        assert_eq!(state.vtable, 0xe233d4);
    }

    #[test]
    fn tri_shape_data_with_null_head_skips_the_structure_teardown() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut points_block = 0_u32;
        let mut second_block = 0_u32;
        let mut state = NiTriShapeDataState::new();
        state.triangle_points_0x48 = &mut points_block as *mut u32 as *mut u8;
        state.second_array_0x4c = &mut second_block as *mut u32 as *mut u8;
        let points = state.triangle_points_0x48;
        let second = state.second_array_0x4c;
        let state_ptr = &mut state as *mut NiTriShapeDataState;
        destroy_tri_shape_data(
            &mut state,
            &tri_shape_data_tables(),
            &tri_shape_data_hooks(),
            recording_ni_free,
            recording_manager_free,
            recording_scalar_free,
            1,
        );
        assert_eq!(
            events(),
            vec![
                format!("ni_free:{}", points as usize),
                format!("manager_free:{}", second as usize),
                format!("base_data:{}", state_ptr as usize),
                format!("scalar_free:{}:88", state_ptr as usize),
            ]
        );
    }

    #[test]
    fn tri_shape_data_head_without_next_node_skips_the_deleting_call() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut second_block = 0_u32;
        let mut head_first_block = 0_u32;
        let mut head_node = NiTriShapeDataLinkedNode {
            first_word_0x00: &mut head_first_block as *mut u32 as *mut u8,
            reserved_0x08: [0; 8],
            next_node_0x10: ptr::null_mut(),
        };
        let mut state = NiTriShapeDataState::new();
        state.second_array_0x4c = &mut second_block as *mut u32 as *mut u8;
        state.linked_head_0x54 = &mut head_node as *mut NiTriShapeDataLinkedNode as *mut u8;
        let second = state.second_array_0x4c;
        let head = state.linked_head_0x54;
        let head_first = head_node.first_word_0x00;
        let state_ptr = &mut state as *mut NiTriShapeDataState;
        destroy_tri_shape_data(
            &mut state,
            &tri_shape_data_tables(),
            &tri_shape_data_hooks(),
            recording_ni_free,
            recording_manager_free,
            recording_scalar_free,
            1,
        );
        assert_eq!(
            events(),
            vec![
                format!("ni_free:{}", head_first as usize),
                format!("manager_free:{}", head as usize),
                format!("manager_free:{}", second as usize),
                format!("base_data:{}", state_ptr as usize),
                format!("scalar_free:{}:88", state_ptr as usize),
            ]
        );
    }

    #[test]
    fn tri_shape_data_without_delete_flag_still_frees_the_null_second_array() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = NiTriShapeDataState::new();
        let state_ptr = &mut state as *mut NiTriShapeDataState;
        let returned = destroy_tri_shape_data(
            &mut state,
            &tri_shape_data_tables(),
            &tri_shape_data_hooks(),
            recording_ni_free,
            recording_manager_free,
            recording_scalar_free,
            0,
        );
        assert_eq!(returned, state_ptr);
        // The second-array manager release fires unconditionally,
        // here with the null value; no scalar free runs under
        // flag zero, and the null points / null head steps stay
        // silent.
        assert_eq!(
            events(),
            vec![
                "manager_free:0".to_string(),
                format!("base_data:{}", state_ptr as usize),
            ]
        );
        assert_eq!(state.vtable, 0xe233d4);
    }

    #[test]
    fn tri_shape_destroy_resets_to_the_shared_base_table_then_runs_base() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = NiTriBasedGeomState::new();
        state.vtable = 0xe22d8c;
        let state_ptr = &mut state as *mut NiTriBasedGeomState;
        destroy_tri_based_geom(
            &mut state,
            &tri_based_geom_tables(),
            &tri_based_geom_hooks(),
        );
        assert_eq!(state.vtable, 0xe24a5c);
        assert_eq!(
            events(),
            vec![format!("base_geom:{}", state_ptr as usize)]
        );
    }

    #[test]
    fn tri_strips_destroy_resets_to_the_shared_base_table_then_runs_base() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = NiTriBasedGeomState::new();
        state.vtable = 0xe2260c;
        let state_ptr = &mut state as *mut NiTriBasedGeomState;
        destroy_tri_based_geom(
            &mut state,
            &tri_based_geom_tables(),
            &tri_based_geom_hooks(),
        );
        assert_eq!(state.vtable, 0xe24a5c);
        assert_eq!(
            events(),
            vec![format!("base_geom:{}", state_ptr as usize)]
        );
    }

    #[test]
    fn tri_based_geom_destroy_leaves_the_base_region_untouched() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = NiTriBasedGeomState::new();
        state.vtable = 0xe22d8c;
        for (index, byte) in state.base_region_0x04.iter_mut().enumerate() {
            *byte = (index as u8) ^ 0x5a;
        }
        let before = state.base_region_0x04;
        destroy_tri_based_geom(
            &mut state,
            &tri_based_geom_tables(),
            &tri_based_geom_hooks(),
        );
        assert_eq!(state.base_region_0x04, before);
        assert_eq!(state.vtable, 0xe24a5c);
        assert_eq!(events().len(), 1);
    }
}

// ----------------------------------------------------------------
// The particle strip data, time controller and skin instance
// destructors.
//
// The strip data body is the family's array teardown: it copies
// the strip count word out of the object BEFORE restoring the
// table word, then walks the strip points array that many times.
// Each strip occupies a 0x20-byte block; the block's first word
// is released through the plain free entry with no null test at
// all (the entry receives whatever the slot holds), and the slot
// is zeroed only after the free returns. The array pointer is
// re-read from the object on every pass, and once the walk ends
// the array itself is released through the same entry,
// unconditionally; its slot is never zeroed. The base teardown
// tail-runs last.
//
// The time controller body is the family's smallest: restore the
// table word, release the one reference-counted pointer it owns,
// and tail-run the shared reference-object base teardown. The
// released slot keeps its value.
//
// The skin instance body loads its owned block pointer BEFORE
// restoring the table word, frees that block through the plain
// free entry, then — only when a renderer is present — runs the
// renderer purge entry on the object, and only then releases its
// two reference-counted pointers, the one at offset 0x0c before
// the one at offset 0x08. The word at offset 0x10 is never read
// or written, and no released slot is zeroed. The same shared
// reference-object base teardown tail-runs last.

/// Signature of the reference-count release entry. It is invoked
/// with a live reference-counted object: the object's count (the
/// word at byte offset 4 of the object) is decremented as an
/// interlocked operation, and when the decrement reaches zero
/// the object's own deleting teardown runs. Releasing a slot
/// never writes back to the slot itself.
pub type RefCountReleaseFn = fn(*mut u8);

/// Signature of the base teardown run at the end of the strip
/// data body. The entry receives the owner object.
pub type StripPSysDataBaseDestroyFn = fn(*mut BsStripPSysDataState);

/// Signature of the base teardown the time controller body
/// tail-calls. The entry receives the owner object.
pub type TimeControllerBaseDestroyFn = fn(*mut NiTimeControllerState);

/// Signature of the base teardown the skin instance body
/// tail-calls. The entry receives the owner object.
pub type SkinInstanceBaseDestroyFn = fn(*mut NiSkinInstanceState);

/// Signature of the renderer purge entry run by the skin
/// instance body. The entry receives the owner object; it runs
/// only when a renderer is present, after the owned block free
/// and before both reference releases.
pub type SkinInstanceRendererPurgeFn = fn(*mut NiSkinInstanceState);

/// Releases one reference-counted slot: a null slot is skipped
/// entirely, and a live slot is handed to the release entry. The
/// slot itself is never written.
fn release_refcounted_slot(slot: *mut u8, release: RefCountReleaseFn) {
    if !slot.is_null() {
        release(slot);
    }
}

/// The table words restored by the strip data teardown.
pub struct BsStripPSysDataTableWords {
    /// The object's own table word, restored at offset 0 after
    /// the strip count has been copied out.
    pub own_vtable: usize,
}

/// The caller-supplied hooks for the strip data teardown.
pub struct BsStripPSysDataTeardownHooks {
    /// The base teardown, tail-run after the array release.
    pub base_destroy: StripPSysDataBaseDestroyFn,
}

/// State of the strip particle data object. The object's extent
/// is 0x90 bytes. The destructor reads only the strip count word
/// at offset 0x08 and the strip points array pointer at offset
/// 0x7c, and writes only the vtable word and the walked array
/// slots (each zeroed after its free).
#[repr(C)]
pub struct BsStripPSysDataState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Bytes before the strip count (offsets 0x04..0x08); the
    /// destructor never touches them.
    pub reserved_0x04: [u8; 4],
    /// Strip count word (offset 0x08). The destructor copies it
    /// before restoring the table word and counts the copy down;
    /// the field itself is never written.
    pub strip_count_0x08: u16,
    /// Bytes between the count and the array pointer (offsets
    /// 0x0a..0x7c); the destructor never touches them.
    pub reserved_0x0a: [u8; 0x72],
    /// Strip points array (offset 0x7c): an array of strip
    /// blocks, each 0x20 bytes, whose first word is an owned
    /// block pointer. Released through the plain free entry
    /// after the walk, unconditionally; the slot is never
    /// written.
    pub strip_points_0x7c: *mut u8,
    /// Bytes after the array pointer (offsets 0x80..0x90); the
    /// destructor never touches them.
    pub reserved_0x80: [u8; 0x10],
}

impl BsStripPSysDataState {
    /// An empty object: no table word, a zero strip count and a
    /// null array pointer.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 4],
            strip_count_0x08: 0,
            reserved_0x0a: [0; 0x72],
            strip_points_0x7c: ptr::null_mut(),
            reserved_0x80: [0; 0x10],
        }
    }
}

/// Own class table word of the strip particle data class.
pub const BS_STRIP_PSYS_DATA_TABLE_WORD: usize = 0xe8d0e4;

/// Extent of the strip particle data class: the size its scalar
/// deleting wrapper releases under the deleting flag.
pub const BS_STRIP_PSYS_DATA_EXTENT: u32 = 0x90;

/// Teardown for the strip particle data object. The steps run
/// in exactly this order:
///
/// 1. The strip count word at offset 0x08 is copied out of the
///    object.
/// 2. The own table word is restored at offset 0.
/// 3. The walk runs once per counted strip: the array pointer
///    is re-read from offset 0x7c, the first word of the strip
///    block at the running byte offset (advancing by 0x20 per
///    strip) is released through the plain free entry with no
///    null test, the array pointer is re-read again, and that
///    block's first word is stored back as zero.
/// 4. The array at offset 0x7c is released through the plain
///    free entry, unconditionally. Its slot is never written.
/// 5. The base teardown hook runs.
///
/// The count field itself is never written; the walk counts
/// down the copy taken in step 1.
pub fn destroy_strip_psys_data(
    state: &mut BsStripPSysDataState,
    tables: &BsStripPSysDataTableWords,
    hooks: &BsStripPSysDataTeardownHooks,
    ni_free: NiFreeFn,
) {
    let strip_count = state.strip_count_0x08;
    state.vtable = tables.own_vtable;
    let mut byte_offset: usize = 0;
    let mut remaining = strip_count;
    while remaining != 0 {
        // The caller guarantees the array holds at least
        // `strip_count` strip blocks of 0x20 bytes each. The
        // array pointer is re-read for the load and again for
        // the zero store, exactly as the original re-reads it.
        let array = state.strip_points_0x7c;
        let entry = unsafe { *(array.add(byte_offset) as *const *mut u8) };
        ni_free(entry);
        let array_after = state.strip_points_0x7c;
        unsafe {
            *(array_after.add(byte_offset) as *mut *mut u8) = ptr::null_mut();
        }
        byte_offset += 0x20;
        remaining -= 1;
    }
    ni_free(state.strip_points_0x7c);
    (hooks.base_destroy)(state);
}

/// The table words restored by the time controller teardown.
pub struct NiTimeControllerTableWords {
    /// The object's own table word, restored at offset 0 before
    /// any other effect.
    pub own_vtable: usize,
}

/// The caller-supplied hooks for the time controller teardown.
pub struct NiTimeControllerTeardownHooks {
    /// Releases one reference-counted object (see
    /// `RefCountReleaseFn`).
    pub release_refcount: RefCountReleaseFn,
    /// The shared reference-object base teardown, tail-run as
    /// the body's last step.
    pub base_destroy: TimeControllerBaseDestroyFn,
}

/// State of the time controller object. The object's extent is
/// 0x34 bytes. The destructor reads only the reference-counted
/// pointer at offset 0x30 and writes only the vtable word.
#[repr(C)]
pub struct NiTimeControllerState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Base and member region (offsets 0x04..0x30); the
    /// destructor never touches it.
    pub reserved_0x04: [u8; 0x2c],
    /// Reference-counted object pointer at offset 0x30,
    /// released after the table word is restored. The slot is
    /// never written.
    pub refcount_ptr_0x30: *mut u8,
}

impl NiTimeControllerState {
    /// An empty object: no table word and a null
    /// reference-counted pointer.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 0x2c],
            refcount_ptr_0x30: ptr::null_mut(),
        }
    }
}

/// Own class table word of the time controller class.
pub const NI_TIME_CONTROLLER_TABLE_WORD: usize = 0xe22014;

/// Extent of the time controller class: the size its scalar
/// deleting wrapper releases under the deleting flag.
pub const NI_TIME_CONTROLLER_EXTENT: u32 = 0x34;

/// Teardown for the time controller object. The steps run in
/// exactly this order:
///
/// 1. The own table word is restored at offset 0.
/// 2. The reference-counted pointer at offset 0x30 is released,
///    when it is non-null. Its slot is never written.
/// 3. The base teardown hook runs.
///
/// Nothing else is read or written. The body carries no
/// synchronisation step of any kind.
pub fn destroy_time_controller(
    state: &mut NiTimeControllerState,
    tables: &NiTimeControllerTableWords,
    hooks: &NiTimeControllerTeardownHooks,
) {
    state.vtable = tables.own_vtable;
    release_refcounted_slot(state.refcount_ptr_0x30, hooks.release_refcount);
    (hooks.base_destroy)(state);
}

/// The table words restored by the skin instance teardown.
pub struct NiSkinInstanceTableWords {
    /// The object's own table word, restored at offset 0 after
    /// the owned block pointer has been loaded.
    pub own_vtable: usize,
}

/// The caller-supplied hooks for the skin instance teardown.
pub struct NiSkinInstanceTeardownHooks {
    /// The renderer purge entry, or `None` when no renderer is
    /// present. When present it runs after the owned block
    /// free and before both reference releases.
    pub purge_from_renderer: Option<SkinInstanceRendererPurgeFn>,
    /// Releases one reference-counted object (see
    /// `RefCountReleaseFn`).
    pub release_refcount: RefCountReleaseFn,
    /// The shared reference-object base teardown, tail-run as
    /// the body's last step.
    pub base_destroy: SkinInstanceBaseDestroyFn,
}

/// State of the skin instance object. The object's extent is
/// 0x34 bytes. The destructor reads the pointers at offsets
/// 0x08, 0x0c and 0x14 and writes only the vtable word; the
/// word at offset 0x10 is never read or written.
#[repr(C)]
pub struct NiSkinInstanceState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Bytes before the first released pointer (offsets
    /// 0x04..0x08); the destructor never touches them.
    pub reserved_0x04: [u8; 4],
    /// Reference-counted object pointer at offset 0x08,
    /// released second of the two. The slot is never written.
    pub refcount_ptr_0x08: *mut u8,
    /// Reference-counted object pointer at offset 0x0c,
    /// released first of the two. The slot is never written.
    pub refcount_ptr_0x0c: *mut u8,
    /// Word at offset 0x10; the destructor neither reads nor
    /// writes it.
    pub field_0x10: u32,
    /// Owned block pointer at offset 0x14. Its value is loaded
    /// before the table word is restored and released through
    /// the plain free entry, unconditionally. The slot is
    /// never written.
    pub owned_block_0x14: *mut u8,
    /// Bytes after the owned block pointer (offsets
    /// 0x18..0x34); the destructor never touches them.
    pub reserved_0x18: [u8; 0x1c],
}

impl NiSkinInstanceState {
    /// An empty object: no table word, all pointers null and
    /// the untouched word zero.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 4],
            refcount_ptr_0x08: ptr::null_mut(),
            refcount_ptr_0x0c: ptr::null_mut(),
            field_0x10: 0,
            owned_block_0x14: ptr::null_mut(),
            reserved_0x18: [0; 0x1c],
        }
    }
}

/// Own class table word of the skin instance class.
pub const NI_SKIN_INSTANCE_TABLE_WORD: usize = 0xdff91c;

/// Extent of the skin instance class: the size its scalar
/// deleting wrapper releases under the deleting flag.
pub const NI_SKIN_INSTANCE_EXTENT: u32 = 0x34;

/// Teardown for the skin instance object. The steps run in
/// exactly this order:
///
/// 1. The owned block pointer at offset 0x14 is loaded.
/// 2. The own table word is restored at offset 0.
/// 3. The loaded block is released through the plain free
///    entry, unconditionally (no null test). Its slot is
///    never written.
/// 4. When a renderer is present, the renderer purge entry
///    runs on the object.
/// 5. The reference-counted pointer at offset 0x0c is
///    released, when it is non-null.
/// 6. The reference-counted pointer at offset 0x08 is
///    released, when it is non-null.
/// 7. The base teardown hook runs.
///
/// No released slot is ever written, and the word at offset
/// 0x10 is untouched.
pub fn destroy_skin_instance(
    state: &mut NiSkinInstanceState,
    tables: &NiSkinInstanceTableWords,
    hooks: &NiSkinInstanceTeardownHooks,
    ni_free: NiFreeFn,
) {
    let owned_block = state.owned_block_0x14;
    state.vtable = tables.own_vtable;
    ni_free(owned_block);
    if let Some(purge) = hooks.purge_from_renderer {
        purge(state);
    }
    release_refcounted_slot(state.refcount_ptr_0x0c, hooks.release_refcount);
    release_refcounted_slot(state.refcount_ptr_0x08, hooks.release_refcount);
    (hooks.base_destroy)(state);
}

#[cfg(test)]
mod fam4_m7_dtor_tests {
    use super::*;
    use std::sync::Mutex;

    /// Ordered event log shared by the recording entries below.
    /// Each entry names the effect and the value it carried.
    static EVENTS: Mutex<Vec<String>> = Mutex::new(Vec::new());
    /// Serialises these tests, which share the recording entries.
    static TEST_LOCK: Mutex<()> = Mutex::new(());
    /// Address of the strip data state under destroy, for the
    /// mutating free entry below.
    static STRIP_OWNER: Mutex<usize> = Mutex::new(0);
    /// Address of the skin instance state under destroy, for
    /// the mutating free entry below.
    static SKIN_OWNER: Mutex<usize> = Mutex::new(0);

    fn reset_events() {
        EVENTS.lock().unwrap().clear();
    }

    fn events() -> Vec<String> {
        EVENTS.lock().unwrap().clone()
    }

    fn recording_ni_free(block: *mut u8) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("ni_free:{}", block as usize));
    }

    /// A free entry that records the table word the strip data
    /// object holds at call time and rewrites the object's strip
    /// count, proving the destroy counted out its own copy of
    /// the count before the table word was restored.
    fn strip_mutating_ni_free(block: *mut u8) {
        let owner = *STRIP_OWNER.lock().unwrap() as *mut BsStripPSysDataState;
        // The mutating entry is only ever used with the live
        // state the test registered.
        let table = unsafe { (*owner).vtable };
        EVENTS.lock().unwrap().push(format!(
            "ni_free:{}:table={:x}",
            block as usize, table
        ));
        unsafe {
            (*owner).strip_count_0x08 = 99;
        }
    }

    /// A free entry that records the table word the skin
    /// instance object holds at call time and rewrites the
    /// object's owned block slot, proving the destroy loaded
    /// the freed value before the table word was restored.
    fn skin_mutating_ni_free(block: *mut u8) {
        let owner = *SKIN_OWNER.lock().unwrap() as *mut NiSkinInstanceState;
        // The mutating entry is only ever used with the live
        // state the test registered.
        let table = unsafe { (*owner).vtable };
        EVENTS.lock().unwrap().push(format!(
            "ni_free:{}:table={:x}",
            block as usize, table
        ));
        unsafe {
            (*owner).owned_block_0x14 = 0x7777_usize as *mut u8;
        }
    }

    /// A fake reference-counted object: a table word followed
    /// by the count word at byte offset 4, the layout the
    /// release entry works on.
    #[repr(C)]
    struct FakeCountedObject {
        table_word: u32,
        ref_count: u32,
    }

    /// The checked release entry, simulated on the fake object:
    /// the count word at offset 4 is decremented, and reaching
    /// zero runs the object's deleting teardown.
    fn recording_release_counted(object: *mut u8) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("release:{}", object as usize));
        // The recording entry is only ever handed fake counted
        // objects the tests built.
        let new_count = unsafe {
            let count = object.add(4) as *mut u32;
            *count -= 1;
            *count
        };
        if new_count == 0 {
            EVENTS
                .lock()
                .unwrap()
                .push(format!("delete:{}", object as usize));
        }
    }

    fn recording_purge_skin(owner: *mut NiSkinInstanceState) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("purge:{}", owner as usize));
    }

    fn recording_base_strip(owner: *mut BsStripPSysDataState) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("base_strip:{}", owner as usize));
    }

    fn recording_base_time(owner: *mut NiTimeControllerState) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("base_time:{}", owner as usize));
    }

    fn recording_base_skin(owner: *mut NiSkinInstanceState) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("base_skin:{}", owner as usize));
    }

    fn strip_hooks() -> BsStripPSysDataTeardownHooks {
        BsStripPSysDataTeardownHooks {
            base_destroy: recording_base_strip,
        }
    }

    fn strip_tables() -> BsStripPSysDataTableWords {
        BsStripPSysDataTableWords {
            own_vtable: BS_STRIP_PSYS_DATA_TABLE_WORD,
        }
    }

    fn time_hooks() -> NiTimeControllerTeardownHooks {
        NiTimeControllerTeardownHooks {
            release_refcount: recording_release_counted,
            base_destroy: recording_base_time,
        }
    }

    fn time_tables() -> NiTimeControllerTableWords {
        NiTimeControllerTableWords {
            own_vtable: NI_TIME_CONTROLLER_TABLE_WORD,
        }
    }

    fn skin_hooks(purge: bool) -> NiSkinInstanceTeardownHooks {
        NiSkinInstanceTeardownHooks {
            purge_from_renderer: if purge {
                Some(recording_purge_skin)
            } else {
                None
            },
            release_refcount: recording_release_counted,
            base_destroy: recording_base_skin,
        }
    }

    fn skin_tables() -> NiSkinInstanceTableWords {
        NiSkinInstanceTableWords {
            own_vtable: NI_SKIN_INSTANCE_TABLE_WORD,
        }
    }

    #[test]
    fn strip_psys_data_frees_each_strip_block_then_the_array() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut entry_blocks = [0_u32; 3];
        // Three strip blocks of 0x20 bytes; each block's first
        // word holds an owned pointer and its second word is a
        // decoy the walk must never touch.
        let mut buffer = vec![0_u64; 12];
        for index in 0..3 {
            buffer[index * 4] =
                &mut entry_blocks[index] as *mut u32 as usize as u64;
            buffer[index * 4 + 1] = 0xd00d + index as u64;
        }
        let mut state = BsStripPSysDataState::new();
        state.vtable = 0xdead;
        state.strip_count_0x08 = 3;
        state.strip_points_0x7c = buffer.as_mut_ptr() as *mut u8;
        let array = state.strip_points_0x7c;
        let entries: Vec<usize> = (0..3)
            .map(|index| buffer[index * 4] as usize)
            .collect();
        let state_ptr = &mut state as *mut BsStripPSysDataState;
        destroy_strip_psys_data(
            &mut state,
            &strip_tables(),
            &strip_hooks(),
            recording_ni_free,
        );
        // The freed values are the blocks' first words, taken
        // 0x20 bytes apart, in forward order; the array free
        // follows the last strip and the base runs last.
        assert_eq!(
            events(),
            vec![
                format!("ni_free:{}", entries[0]),
                format!("ni_free:{}", entries[1]),
                format!("ni_free:{}", entries[2]),
                format!("ni_free:{}", array as usize),
                format!("base_strip:{}", state_ptr as usize),
            ]
        );
        // Each walked slot was zeroed after its free; the decoy
        // words and every other field are untouched, and the
        // array slot itself was never zeroed.
        for index in 0..3 {
            assert_eq!(buffer[index * 4], 0);
            assert_eq!(buffer[index * 4 + 1], 0xd00d + index as u64);
        }
        assert_eq!(state.strip_points_0x7c, array);
        assert_eq!(state.strip_count_0x08, 3);
        assert_eq!(state.vtable, BS_STRIP_PSYS_DATA_TABLE_WORD);
    }

    #[test]
    fn strip_psys_data_with_zero_count_frees_only_the_array() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut buffer = vec![0xbeef_u64; 8];
        let mut state = BsStripPSysDataState::new();
        state.strip_count_0x08 = 0;
        state.strip_points_0x7c = buffer.as_mut_ptr() as *mut u8;
        let array = state.strip_points_0x7c;
        let state_ptr = &mut state as *mut BsStripPSysDataState;
        destroy_strip_psys_data(
            &mut state,
            &strip_tables(),
            &strip_hooks(),
            recording_ni_free,
        );
        assert_eq!(
            events(),
            vec![
                format!("ni_free:{}", array as usize),
                format!("base_strip:{}", state_ptr as usize),
            ]
        );
        // The walk never ran: the buffer is untouched.
        assert!(buffer.iter().all(|word| *word == 0xbeef));
        // The array free is unconditional: a null array with a
        // zero count is still handed to the free entry.
        reset_events();
        let mut empty = BsStripPSysDataState::new();
        let empty_ptr = &mut empty as *mut BsStripPSysDataState;
        destroy_strip_psys_data(
            &mut empty,
            &strip_tables(),
            &strip_hooks(),
            recording_ni_free,
        );
        assert_eq!(
            events(),
            vec![
                "ni_free:0".to_string(),
                format!("base_strip:{}", empty_ptr as usize),
            ]
        );
    }

    #[test]
    fn strip_psys_data_frees_null_entry_slots_without_a_gate() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut entry_block = 0_u32;
        let mut buffer = vec![0_u64; 8];
        buffer[0] = 0;
        buffer[4] = &mut entry_block as *mut u32 as usize as u64;
        let mut state = BsStripPSysDataState::new();
        state.strip_count_0x08 = 2;
        state.strip_points_0x7c = buffer.as_mut_ptr() as *mut u8;
        let array = state.strip_points_0x7c;
        let entry = buffer[4] as usize;
        let state_ptr = &mut state as *mut BsStripPSysDataState;
        destroy_strip_psys_data(
            &mut state,
            &strip_tables(),
            &strip_hooks(),
            recording_ni_free,
        );
        // The null first slot reaches the free entry exactly
        // like the live second slot: there is no null test.
        assert_eq!(
            events(),
            vec![
                "ni_free:0".to_string(),
                format!("ni_free:{}", entry),
                format!("ni_free:{}", array as usize),
                format!("base_strip:{}", state_ptr as usize),
            ]
        );
        assert_eq!(buffer[0], 0);
        assert_eq!(buffer[4], 0);
    }

    #[test]
    fn strip_psys_data_counts_out_its_copy_before_the_reset() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut buffer = vec![0_u64; 12];
        let mut state = BsStripPSysDataState::new();
        state.vtable = 0xdead;
        state.strip_count_0x08 = 3;
        state.strip_points_0x7c = buffer.as_mut_ptr() as *mut u8;
        let array = state.strip_points_0x7c;
        *STRIP_OWNER.lock().unwrap() =
            &state as *const BsStripPSysDataState as usize;
        let state_ptr = &mut state as *mut BsStripPSysDataState;
        destroy_strip_psys_data(
            &mut state,
            &strip_tables(),
            &strip_hooks(),
            strip_mutating_ni_free,
        );
        // The mutating free entry rewrote the count field to 99
        // on its first call and recorded the already-restored
        // table word; the walk still ran exactly three times,
        // on the copy taken before the reset.
        assert_eq!(
            events(),
            vec![
                "ni_free:0:table=e8d0e4".to_string(),
                "ni_free:0:table=e8d0e4".to_string(),
                "ni_free:0:table=e8d0e4".to_string(),
                format!("ni_free:{}:table=e8d0e4", array as usize),
                format!("base_strip:{}", state_ptr as usize),
            ]
        );
        assert_eq!(state.strip_count_0x08, 99);
    }

    #[test]
    fn strip_psys_data_extent_and_table_word_match_the_wrapper() {
        assert_eq!(BS_STRIP_PSYS_DATA_EXTENT, 0x90);
        assert_eq!(BS_STRIP_PSYS_DATA_TABLE_WORD, 0xe8d0e4);
    }

    #[test]
    fn time_controller_with_null_pointer_only_resets_and_runs_base() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = NiTimeControllerState::new();
        state.vtable = 0xdead;
        let state_ptr = &mut state as *mut NiTimeControllerState;
        destroy_time_controller(&mut state, &time_tables(), &time_hooks());
        assert_eq!(
            events(),
            vec![format!("base_time:{}", state_ptr as usize)]
        );
        assert_eq!(state.vtable, NI_TIME_CONTROLLER_TABLE_WORD);
        assert!(state.refcount_ptr_0x30.is_null());
    }

    #[test]
    fn time_controller_release_to_zero_runs_the_deleting_teardown() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut counted = FakeCountedObject {
            table_word: 0,
            ref_count: 1,
        };
        let counted_ptr = &mut counted as *mut FakeCountedObject as *mut u8;
        let mut state = NiTimeControllerState::new();
        state.refcount_ptr_0x30 = counted_ptr;
        let state_ptr = &mut state as *mut NiTimeControllerState;
        destroy_time_controller(&mut state, &time_tables(), &time_hooks());
        assert_eq!(
            events(),
            vec![
                format!("release:{}", counted_ptr as usize),
                format!("delete:{}", counted_ptr as usize),
                format!("base_time:{}", state_ptr as usize),
            ]
        );
        assert_eq!(counted.ref_count, 0);
        // The released slot keeps its value: no zero store.
        assert_eq!(state.refcount_ptr_0x30, counted_ptr);
        assert_eq!(state.vtable, NI_TIME_CONTROLLER_TABLE_WORD);
    }

    #[test]
    fn time_controller_release_above_zero_runs_no_deleting_teardown() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut counted = FakeCountedObject {
            table_word: 0,
            ref_count: 2,
        };
        let counted_ptr = &mut counted as *mut FakeCountedObject as *mut u8;
        let mut state = NiTimeControllerState::new();
        state.refcount_ptr_0x30 = counted_ptr;
        let state_ptr = &mut state as *mut NiTimeControllerState;
        destroy_time_controller(&mut state, &time_tables(), &time_hooks());
        assert_eq!(
            events(),
            vec![
                format!("release:{}", counted_ptr as usize),
                format!("base_time:{}", state_ptr as usize),
            ]
        );
        assert_eq!(counted.ref_count, 1);
        assert_eq!(state.refcount_ptr_0x30, counted_ptr);
    }

    #[test]
    fn time_controller_extent_and_table_word_match_the_wrapper() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        assert_eq!(NI_TIME_CONTROLLER_EXTENT, 0x34);
        assert_eq!(NI_TIME_CONTROLLER_TABLE_WORD, 0xe22014);
        // A destroy leaves the whole middle region untouched.
        let mut state = NiTimeControllerState::new();
        for (index, byte) in state.reserved_0x04.iter_mut().enumerate() {
            *byte = (index as u8) ^ 0x3c;
        }
        let before = state.reserved_0x04;
        destroy_time_controller(&mut state, &time_tables(), &time_hooks());
        assert_eq!(state.reserved_0x04, before);
    }

    #[test]
    fn skin_instance_runs_free_purge_and_releases_in_trace_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut owned = 0_u32;
        let mut counted_0x0c = FakeCountedObject {
            table_word: 0,
            ref_count: 1,
        };
        let mut counted_0x08 = FakeCountedObject {
            table_word: 0,
            ref_count: 1,
        };
        let mut state = NiSkinInstanceState::new();
        state.vtable = 0xdead;
        state.owned_block_0x14 = &mut owned as *mut u32 as *mut u8;
        state.refcount_ptr_0x0c =
            &mut counted_0x0c as *mut FakeCountedObject as *mut u8;
        state.refcount_ptr_0x08 =
            &mut counted_0x08 as *mut FakeCountedObject as *mut u8;
        state.field_0x10 = 0x1234_5678;
        let owned_ptr = state.owned_block_0x14;
        let ptr_0x0c = state.refcount_ptr_0x0c;
        let ptr_0x08 = state.refcount_ptr_0x08;
        let state_ptr = &mut state as *mut NiSkinInstanceState;
        destroy_skin_instance(
            &mut state,
            &skin_tables(),
            &skin_hooks(true),
            recording_ni_free,
        );
        // The purge sits after the owned block free and before
        // both releases, and the offset 0x0c pointer is released
        // before the offset 0x08 pointer.
        assert_eq!(
            events(),
            vec![
                format!("ni_free:{}", owned_ptr as usize),
                format!("purge:{}", state_ptr as usize),
                format!("release:{}", ptr_0x0c as usize),
                format!("delete:{}", ptr_0x0c as usize),
                format!("release:{}", ptr_0x08 as usize),
                format!("delete:{}", ptr_0x08 as usize),
                format!("base_skin:{}", state_ptr as usize),
            ]
        );
        // No released slot is written, and the word at offset
        // 0x10 is untouched.
        assert_eq!(state.owned_block_0x14, owned_ptr);
        assert_eq!(state.refcount_ptr_0x0c, ptr_0x0c);
        assert_eq!(state.refcount_ptr_0x08, ptr_0x08);
        assert_eq!(state.field_0x10, 0x1234_5678);
        assert_eq!(state.vtable, NI_SKIN_INSTANCE_TABLE_WORD);
    }

    #[test]
    fn skin_instance_frees_a_null_owned_block_and_still_purges() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = NiSkinInstanceState::new();
        let state_ptr = &mut state as *mut NiSkinInstanceState;
        destroy_skin_instance(
            &mut state,
            &skin_tables(),
            &skin_hooks(true),
            recording_ni_free,
        );
        // The owned block free is unconditional: the null value
        // reaches the free entry, and the purge still runs.
        assert_eq!(
            events(),
            vec![
                "ni_free:0".to_string(),
                format!("purge:{}", state_ptr as usize),
                format!("base_skin:{}", state_ptr as usize),
            ]
        );
        assert_eq!(state.vtable, NI_SKIN_INSTANCE_TABLE_WORD);
    }

    #[test]
    fn skin_instance_without_a_renderer_skips_only_the_purge() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut owned = 0_u32;
        let mut counted_0x0c = FakeCountedObject {
            table_word: 0,
            ref_count: 1,
        };
        let mut counted_0x08 = FakeCountedObject {
            table_word: 0,
            ref_count: 1,
        };
        let mut state = NiSkinInstanceState::new();
        state.owned_block_0x14 = &mut owned as *mut u32 as *mut u8;
        state.refcount_ptr_0x0c =
            &mut counted_0x0c as *mut FakeCountedObject as *mut u8;
        state.refcount_ptr_0x08 =
            &mut counted_0x08 as *mut FakeCountedObject as *mut u8;
        let owned_ptr = state.owned_block_0x14;
        let ptr_0x0c = state.refcount_ptr_0x0c;
        let ptr_0x08 = state.refcount_ptr_0x08;
        let state_ptr = &mut state as *mut NiSkinInstanceState;
        destroy_skin_instance(
            &mut state,
            &skin_tables(),
            &skin_hooks(false),
            recording_ni_free,
        );
        assert_eq!(
            events(),
            vec![
                format!("ni_free:{}", owned_ptr as usize),
                format!("release:{}", ptr_0x0c as usize),
                format!("delete:{}", ptr_0x0c as usize),
                format!("release:{}", ptr_0x08 as usize),
                format!("delete:{}", ptr_0x08 as usize),
                format!("base_skin:{}", state_ptr as usize),
            ]
        );
    }

    #[test]
    fn skin_instance_loads_the_owned_block_before_the_reset() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut owned = 0_u32;
        let mut state = NiSkinInstanceState::new();
        state.vtable = 0xdead;
        state.owned_block_0x14 = &mut owned as *mut u32 as *mut u8;
        let owned_ptr = state.owned_block_0x14;
        *SKIN_OWNER.lock().unwrap() =
            &state as *const NiSkinInstanceState as usize;
        let state_ptr = &mut state as *mut NiSkinInstanceState;
        destroy_skin_instance(
            &mut state,
            &skin_tables(),
            &skin_hooks(false),
            skin_mutating_ni_free,
        );
        // The mutating free entry rewrote the owned block slot
        // during the call and recorded the already-restored
        // table word; the value freed is the one loaded before
        // the reset, and the destroy itself never writes the
        // slot (the value seen now is the entry's rewrite).
        assert_eq!(
            events(),
            vec![
                format!(
                    "ni_free:{}:table=dff91c",
                    owned_ptr as usize
                ),
                format!("base_skin:{}", state_ptr as usize),
            ]
        );
        assert_eq!(state.owned_block_0x14, 0x7777_usize as *mut u8);
        assert_eq!(state.vtable, NI_SKIN_INSTANCE_TABLE_WORD);
    }

    #[test]
    fn skin_instance_releases_above_zero_run_no_deleting_teardown() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut owned = 0_u32;
        let mut counted_0x0c = FakeCountedObject {
            table_word: 0,
            ref_count: 2,
        };
        let mut counted_0x08 = FakeCountedObject {
            table_word: 0,
            ref_count: 3,
        };
        let mut state = NiSkinInstanceState::new();
        state.owned_block_0x14 = &mut owned as *mut u32 as *mut u8;
        state.refcount_ptr_0x0c =
            &mut counted_0x0c as *mut FakeCountedObject as *mut u8;
        state.refcount_ptr_0x08 =
            &mut counted_0x08 as *mut FakeCountedObject as *mut u8;
        let owned_ptr = state.owned_block_0x14;
        let ptr_0x0c = state.refcount_ptr_0x0c;
        let ptr_0x08 = state.refcount_ptr_0x08;
        let state_ptr = &mut state as *mut NiSkinInstanceState;
        destroy_skin_instance(
            &mut state,
            &skin_tables(),
            &skin_hooks(false),
            recording_ni_free,
        );
        // Both releases run, offset 0x0c first, and neither
        // reaches zero, so no deleting teardown follows either.
        assert_eq!(
            events(),
            vec![
                format!("ni_free:{}", owned_ptr as usize),
                format!("release:{}", ptr_0x0c as usize),
                format!("release:{}", ptr_0x08 as usize),
                format!("base_skin:{}", state_ptr as usize),
            ]
        );
        assert_eq!(counted_0x0c.ref_count, 1);
        assert_eq!(counted_0x08.ref_count, 2);
    }

    #[test]
    fn skin_instance_extent_and_table_word_match_the_wrapper() {
        assert_eq!(NI_SKIN_INSTANCE_EXTENT, 0x34);
        assert_eq!(NI_SKIN_INSTANCE_TABLE_WORD, 0xdff91c);
    }
}

// ----------------------------------------------------------------
// The two bodies below belong to the same family slice as the
// bodies above: the node body and the triangle strips data body.
//
// The node body restores the node's own table word, then walks
// its embedded child array: for each index below the array's
// size word it calls the object's own child accessor (a slot on
// the object's current table) and releases the returned child
// through the reference-count release pattern. The size word is
// re-read from the object on every pass, so the walk follows the
// size as it stands at each step. After the walk the embedded
// array's own table word is restored and the array's buffer is
// handed to the vector delete entry unconditionally; the base
// teardown runs last. No member slot is written besides the two
// table words.
//
// The triangle strips data body restores its own table word,
// then asks the shared-holder getter for the shared holder
// object. When a holder is present, the body runs two
// reference-release passes over it and never touches the
// object's own strip arrays; when no holder is present, it
// releases both strip arrays through the plain free entry, in
// order, unconditionally. The base teardown runs last on both
// paths. One entry state is outside this trace: a holder whose
// count is one on entry would be released by the first pass and
// touched again by the second, which the original leaves
// undefined; the port models the defined trace only.

/// Signature of the child accessor call the node body makes
/// through the object's own table. The entry receives the owner
/// object and the child index, and returns the child pointer
/// (null when the slot holds no child). Any reference the
/// accessor takes on the returned child is the accessor's own
/// business; the body only releases what it was handed.
pub type NodeChildAccessorFn = fn(*mut NiNodeState, u32) -> *mut u8;

/// Signature of the reference-count release run on each child
/// the accessor returns. The entry receives the child pointer;
/// inside it, the child's count is decremented through the
/// interlocked entry and, when the decrement reaches zero, the
/// deleting call on the child's own table runs.
pub type NodeChildReleaseFn = fn(*mut u8);

/// Signature of the vector delete entry that disposes of the
/// child array's buffer. The entry receives the buffer pointer
/// and is internally null-safe; the body calls it whatever value
/// the buffer slot holds.
pub type NodeArrayDeleteFn = fn(*mut u8);

/// Signature of the base teardown run at the end of the node
/// body. The entry receives the owner object.
pub type NodeBaseDestroyFn = fn(*mut NiNodeState);

/// The caller-supplied hooks for the node teardown, one per
/// distinct external effect in the trace that is not a plain
/// entry call.
pub struct NiNodeTeardownHooks {
    /// The child accessor, called through the object's own
    /// table once per index below the current size word.
    pub get_child_at: NodeChildAccessorFn,
    /// The reference-count release, run once per non-null child
    /// the accessor returns.
    pub release_child: NodeChildReleaseFn,
    /// The base teardown, run after the array buffer release.
    pub base_destroy: NodeBaseDestroyFn,
}

/// The table words restored by the node teardown.
pub struct NiNodeTableWords {
    /// The object's own table word, restored at offset 0 before
    /// the child walk.
    pub own_vtable: usize,
    /// The embedded child array's table word, restored at offset
    /// 0x9c after the child walk.
    pub child_array_vtable: usize,
}

/// State of the node object. The object's extent is 0xac bytes:
/// a base region (offsets 0x04..0x9c) whose teardown lives
/// entirely inside the base hook, then the embedded child array
/// header. The destructor writes only the two table words.
#[repr(C)]
pub struct NiNodeState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Base region (offsets 0x04..0x9c); the destructor never
    /// touches it.
    pub base_region_0x04: [u8; 0x98],
    /// Embedded child array's table word (offset 0x9c); restored
    /// after the child walk.
    pub child_array_vtable_0x9c: usize,
    /// Child array buffer (offset 0xa0); handed to the vector
    /// delete entry unconditionally. The slot is never written.
    pub child_array_buffer_0xa0: *mut u8,
    /// Child array capacity word (offset 0xa4); untouched.
    pub child_array_capacity_0xa4: u16,
    /// Child array size word (offset 0xa6); the walk's bound,
    /// re-read on every pass. The slot is never written by the
    /// body itself.
    pub child_array_size_0xa6: u16,
    /// Child array grow step word (offset 0xa8); untouched.
    pub child_array_grow_0xa8: u16,
    /// Padding (offsets 0xaa..0xac).
    pub reserved_0xaa: [u8; 2],
}

impl NiNodeState {
    /// An empty object: no table words, a zeroed base region,
    /// and an empty child array header.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            base_region_0x04: [0; 0x98],
            child_array_vtable_0x9c: 0,
            child_array_buffer_0xa0: ptr::null_mut(),
            child_array_capacity_0xa4: 0,
            child_array_size_0xa6: 0,
            child_array_grow_0xa8: 0,
            reserved_0xaa: [0; 2],
        }
    }
}

/// Teardown for the node object. The steps run in exactly this
/// order:
///
/// 1. The own table word is restored at offset 0.
/// 2. Child walk: while the running index is below the size
///    word at offset 0xa6 (re-read from the object on every
///    pass), the child accessor hook runs for that index; when
///    it returns a non-null child, the release hook runs on the
///    child. The index advances by one per pass, in order.
/// 3. The embedded array's table word is restored at offset
///    0x9c, and the buffer at offset 0xa0 is handed to the
///    vector delete entry, unconditionally.
/// 4. The base teardown hook runs.
///
/// No member slot is ever written besides the two table words.
pub fn destroy_node(
    state: &mut NiNodeState,
    tables: &NiNodeTableWords,
    hooks: &NiNodeTeardownHooks,
    array_delete: NodeArrayDeleteFn,
) {
    state.vtable = tables.own_vtable;
    let mut index: u32 = 0;
    while index < u32::from(state.child_array_size_0xa6) {
        let child = (hooks.get_child_at)(state, index);
        if !child.is_null() {
            (hooks.release_child)(child);
        }
        index += 1;
    }
    let buffer = state.child_array_buffer_0xa0;
    state.child_array_vtable_0x9c = tables.child_array_vtable;
    array_delete(buffer);
    (hooks.base_destroy)(state);
}

/// Header of the shared holder object the triangle strips data
/// body consults. The holder is a small global object of 0x10
/// bytes: an owned array word and a plain reference count. Its
/// final release frees the array word through the plain free
/// entry and then returns the holder block itself to the scalar
/// allocator with extent 0x10; both steps live inside the
/// release-pass hook's shape.
#[repr(C)]
pub struct NiTriStripsDataSharedHolder {
    /// Reserved word (offset 0); the teardown never touches it.
    pub reserved_0x00: [u8; 4],
    /// Owned array word (offset 0x04); freed through the plain
    /// free entry when the count reaches zero.
    pub array_0x04: *mut u8,
    /// Reserved word (offset 0x08); the teardown never touches
    /// it.
    pub reserved_0x08: [u8; 4],
    /// Reference count (offset 0x0c); decremented plainly (not
    /// through any interlocked entry), once per release pass.
    pub refcount_0x0c: i32,
}

/// Signature of the shared-holder getter. The getter ignores
/// the object it is reached from and returns the one shared
/// holder pointer, or null when no holder exists.
pub type TriStripsDataSharedHolderFn = fn() -> *mut NiTriStripsDataSharedHolder;

/// Signature of one shared-holder release pass. The pass
/// receives the getter, re-fetches the holder through it,
/// decrements the holder's count plainly, and, when the
/// decrement reaches zero, frees the holder's array word
/// through the plain free entry and returns the holder block
/// to the scalar allocator with extent 0x10. The pass performs
/// no null test on the re-fetched holder.
pub type TriStripsDataSharedHolderDecrefFn = fn(TriStripsDataSharedHolderFn);

/// Signature of the base teardown run at the end of the
/// triangle strips data body. The entry receives the owner
/// object.
pub type TriStripsDataBaseDestroyFn = fn(*mut NiTriStripsDataState);

/// The caller-supplied hooks for the triangle strips data
/// teardown.
pub struct NiTriStripsDataTeardownHooks {
    /// The shared-holder getter, called once to test for a
    /// holder and again inside each release pass.
    pub shared_holder: TriStripsDataSharedHolderFn,
    /// One shared-holder release pass; the body runs it twice,
    /// in order, when the getter first returned a holder.
    pub shared_holder_decref: TriStripsDataSharedHolderDecrefFn,
    /// The base teardown, run last on both paths.
    pub base_destroy: TriStripsDataBaseDestroyFn,
}

/// The table words restored by the triangle strips data
/// teardown.
pub struct NiTriStripsDataTableWords {
    /// The object's own table word, restored at offset 0 before
    /// any other effect.
    pub own_vtable: usize,
}

/// State of the triangle strips data object. The object's
/// extent is 0x50 bytes: a base region (offsets 0x04..0x40)
/// whose teardown lives entirely inside the base hook, then the
/// object's own members. The destructor reads only the two
/// array pointers and writes only the vtable word.
#[repr(C)]
pub struct NiTriStripsDataState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Base region (offsets 0x04..0x40); the destructor never
    /// touches it.
    pub base_region_0x04: [u8; 0x3c],
    /// Total points word (offset 0x40); untouched.
    pub total_points_0x40: u16,
    /// Padding (offsets 0x42..0x44).
    pub reserved_0x42: [u8; 2],
    /// Strip count word (offset 0x44); untouched.
    pub strip_count_0x44: u16,
    /// Padding (offsets 0x46..0x48).
    pub reserved_0x46: [u8; 2],
    /// Strip lengths array (offset 0x48); released through the
    /// plain free entry on the no-holder path only. The slot is
    /// never written.
    pub strip_lengths_0x48: *mut u8,
    /// Strip points array (offset 0x4c); released through the
    /// plain free entry on the no-holder path only, after the
    /// lengths array. The slot is never written.
    pub strip_points_0x4c: *mut u8,
}

impl NiTriStripsDataState {
    /// An empty object: no table word, zeroed base region and
    /// counts, and both array pointers null.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            base_region_0x04: [0; 0x3c],
            total_points_0x40: 0,
            reserved_0x42: [0; 2],
            strip_count_0x44: 0,
            reserved_0x46: [0; 2],
            strip_lengths_0x48: ptr::null_mut(),
            strip_points_0x4c: ptr::null_mut(),
        }
    }
}

/// Teardown for the triangle strips data object. The steps run
/// in exactly this order:
///
/// 1. The own table word is restored at offset 0.
/// 2. The shared-holder getter hook runs. When it returns a
///    holder, the release-pass hook runs twice, in order, and
///    the object's own strip arrays are left alone. When it
///    returns null, the strip lengths array at offset 0x48 and
///    then the strip points array at offset 0x4c are released
///    through the plain free entry, both unconditionally.
/// 3. The base teardown hook runs, on both paths.
///
/// No member slot is ever written besides the vtable word. A
/// holder whose count is one on entry is outside the defined
/// trace: the first pass would release it and the second pass
/// would touch it again, which the original leaves undefined,
/// so no guard is modelled here either.
pub fn destroy_tri_strips_data(
    state: &mut NiTriStripsDataState,
    tables: &NiTriStripsDataTableWords,
    hooks: &NiTriStripsDataTeardownHooks,
    ni_free: NiFreeFn,
) {
    state.vtable = tables.own_vtable;
    let holder = (hooks.shared_holder)();
    if !holder.is_null() {
        (hooks.shared_holder_decref)(hooks.shared_holder);
        (hooks.shared_holder_decref)(hooks.shared_holder);
    } else {
        ni_free(state.strip_lengths_0x48);
        ni_free(state.strip_points_0x4c);
    }
    (hooks.base_destroy)(state);
}

#[cfg(test)]
mod fam4_m5b_dtor_tests {
    use super::*;
    use std::sync::Mutex;

    /// Ordered event log shared by the recording entries below.
    static EVENTS: Mutex<Vec<String>> = Mutex::new(Vec::new());
    /// Serialises these tests, which share the recording
    /// entries and the test-double storage below.
    static TEST_LOCK: Mutex<()> = Mutex::new(());
    /// Child objects handed out by the accessor double. Each is
    /// a table word followed by a reference count word, matching
    /// the layout the release pattern works on.
    static CHILD_STORAGE: Mutex<Vec<Box<[u32; 2]>>> = Mutex::new(Vec::new());
    /// The child pointer the accessor double returns per index.
    static CHILD_SLOTS: Mutex<Vec<usize>> = Mutex::new(Vec::new());
    /// Addresses of the shared holders handed out by the getter
    /// double, leaked so they stay alive for the whole run.
    static HOLDER_STORAGE: Mutex<Vec<usize>> = Mutex::new(Vec::new());
    /// The holder pointer the getter double currently returns
    /// (zero for no holder).
    static CURRENT_HOLDER: Mutex<usize> = Mutex::new(0);

    fn reset_events() {
        EVENTS.lock().unwrap().clear();
    }

    fn events() -> Vec<String> {
        EVENTS.lock().unwrap().clone()
    }

    fn make_child(refcount: u32) -> *mut u8 {
        let mut storage = CHILD_STORAGE.lock().unwrap();
        storage.push(Box::new([0, refcount]));
        let child = storage.last_mut().unwrap().as_mut_ptr() as *mut u8;
        child
    }

    fn set_child_slots(slots: Vec<*mut u8>) {
        *CHILD_SLOTS.lock().unwrap() =
            slots.iter().map(|slot| *slot as usize).collect();
    }

    fn recording_get_child_at(_owner: *mut NiNodeState, index: u32) -> *mut u8 {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("get_child:{}", index));
        CHILD_SLOTS.lock().unwrap()[index as usize] as *mut u8
    }

    fn recording_release_child(child: *mut u8) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("release_child:{}", child as usize));
        // The release pattern's own shape: decrement the count
        // word at offset 4 and run the deleting call only when
        // the decrement reaches zero.
        let count_word = unsafe { &mut *(child.add(4) as *mut i32) };
        *count_word -= 1;
        if *count_word == 0 {
            EVENTS
                .lock()
                .unwrap()
                .push(format!("deleting_call:{}", child as usize));
        }
    }

    fn recording_array_delete(buffer: *mut u8) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("array_delete:{}", buffer as usize));
    }

    fn recording_node_base(owner: *mut NiNodeState) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("base_node:{}", owner as usize));
    }

    fn node_hooks() -> NiNodeTeardownHooks {
        NiNodeTeardownHooks {
            get_child_at: recording_get_child_at,
            release_child: recording_release_child,
            base_destroy: recording_node_base,
        }
    }

    fn node_tables() -> NiNodeTableWords {
        NiNodeTableWords {
            own_vtable: 0xe213cc,
            child_array_vtable: 0xdbfcac,
        }
    }

    fn make_holder(refcount: i32, array: *mut u8) -> *mut NiTriStripsDataSharedHolder {
        let holder = Box::leak(Box::new(NiTriStripsDataSharedHolder {
            reserved_0x00: [0; 4],
            array_0x04: array,
            reserved_0x08: [0; 4],
            refcount_0x0c: refcount,
        })) as *mut NiTriStripsDataSharedHolder;
        HOLDER_STORAGE.lock().unwrap().push(holder as usize);
        *CURRENT_HOLDER.lock().unwrap() = holder as usize;
        holder
    }

    fn set_no_holder() {
        *CURRENT_HOLDER.lock().unwrap() = 0;
    }

    fn recording_shared_holder() -> *mut NiTriStripsDataSharedHolder {
        EVENTS.lock().unwrap().push("holder_fetch".to_string());
        *CURRENT_HOLDER.lock().unwrap() as *mut NiTriStripsDataSharedHolder
    }

    fn recording_holder_decref(getter: TriStripsDataSharedHolderFn) {
        // One release pass with the pass's own shape: re-fetch
        // the holder, decrement its count plainly, and on zero
        // free its array word and then the holder block itself
        // with extent 0x10.
        let holder = getter();
        let remaining = unsafe {
            (*holder).refcount_0x0c -= 1;
            (*holder).refcount_0x0c
        };
        EVENTS
            .lock()
            .unwrap()
            .push(format!("holder_decref:{}", remaining));
        if remaining == 0 {
            let array = unsafe { (*holder).array_0x04 };
            EVENTS
                .lock()
                .unwrap()
                .push(format!("holder_array_free:{}", array as usize));
            EVENTS
                .lock()
                .unwrap()
                .push(format!("holder_free16:{}", holder as usize));
        }
    }

    fn recording_strips_ni_free(block: *mut u8) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("ni_free:{}", block as usize));
    }

    fn recording_strips_base(owner: *mut NiTriStripsDataState) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("base_strips_data:{}", owner as usize));
    }

    fn strips_hooks() -> NiTriStripsDataTeardownHooks {
        NiTriStripsDataTeardownHooks {
            shared_holder: recording_shared_holder,
            shared_holder_decref: recording_holder_decref,
            base_destroy: recording_strips_base,
        }
    }

    fn strips_tables() -> NiTriStripsDataTableWords {
        NiTriStripsDataTableWords {
            own_vtable: 0xe231b4,
        }
    }

    #[test]
    fn node_releases_each_child_in_order_then_the_array_and_base() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        CHILD_STORAGE.lock().unwrap().clear();
        let first = make_child(2);
        let second = make_child(2);
        let third = make_child(2);
        set_child_slots(vec![first, second, third]);
        let mut buffer_block = 0_u32;
        let mut state = NiNodeState::new();
        state.vtable = 0xdead;
        state.child_array_vtable_0x9c = 0xbeef;
        state.child_array_buffer_0xa0 = &mut buffer_block as *mut u32 as *mut u8;
        state.child_array_size_0xa6 = 3;
        let buffer = state.child_array_buffer_0xa0;
        let state_ptr = &mut state as *mut NiNodeState;
        destroy_node(&mut state, &node_tables(), &node_hooks(), recording_array_delete);
        assert_eq!(
            events(),
            vec![
                "get_child:0".to_string(),
                format!("release_child:{}", first as usize),
                "get_child:1".to_string(),
                format!("release_child:{}", second as usize),
                "get_child:2".to_string(),
                format!("release_child:{}", third as usize),
                format!("array_delete:{}", buffer as usize),
                format!("base_node:{}", state_ptr as usize),
            ]
        );
        assert_eq!(state.vtable, 0xe213cc);
        assert_eq!(state.child_array_vtable_0x9c, 0xdbfcac);
        assert_eq!(state.child_array_buffer_0xa0, buffer);
        assert_eq!(state.child_array_size_0xa6, 3);
    }

    #[test]
    fn node_with_no_children_still_deletes_the_null_array_buffer() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        set_child_slots(vec![]);
        let mut state = NiNodeState::new();
        let state_ptr = &mut state as *mut NiNodeState;
        destroy_node(&mut state, &node_tables(), &node_hooks(), recording_array_delete);
        assert_eq!(
            events(),
            vec![
                "array_delete:0".to_string(),
                format!("base_node:{}", state_ptr as usize),
            ]
        );
        assert_eq!(state.vtable, 0xe213cc);
        assert_eq!(state.child_array_vtable_0x9c, 0xdbfcac);
    }

    #[test]
    fn node_skips_the_null_child_and_continues_the_walk() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        CHILD_STORAGE.lock().unwrap().clear();
        let first = make_child(5);
        let third = make_child(5);
        set_child_slots(vec![first, ptr::null_mut(), third]);
        let mut state = NiNodeState::new();
        state.child_array_size_0xa6 = 3;
        let state_ptr = &mut state as *mut NiNodeState;
        destroy_node(&mut state, &node_tables(), &node_hooks(), recording_array_delete);
        assert_eq!(
            events(),
            vec![
                "get_child:0".to_string(),
                format!("release_child:{}", first as usize),
                "get_child:1".to_string(),
                "get_child:2".to_string(),
                format!("release_child:{}", third as usize),
                "array_delete:0".to_string(),
                format!("base_node:{}", state_ptr as usize),
            ]
        );
    }

    #[test]
    fn node_child_release_deletes_only_when_the_count_reaches_zero() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        CHILD_STORAGE.lock().unwrap().clear();
        let dying = make_child(1);
        let surviving = make_child(2);
        set_child_slots(vec![dying, surviving]);
        let mut state = NiNodeState::new();
        state.child_array_size_0xa6 = 2;
        let state_ptr = &mut state as *mut NiNodeState;
        destroy_node(&mut state, &node_tables(), &node_hooks(), recording_array_delete);
        assert_eq!(
            events(),
            vec![
                "get_child:0".to_string(),
                format!("release_child:{}", dying as usize),
                format!("deleting_call:{}", dying as usize),
                "get_child:1".to_string(),
                format!("release_child:{}", surviving as usize),
                "array_delete:0".to_string(),
                format!("base_node:{}", state_ptr as usize),
            ]
        );
        // Each count dropped by exactly one.
        let dying_count = unsafe { *(dying.add(4) as *const i32) };
        let surviving_count = unsafe { *(surviving.add(4) as *const i32) };
        assert_eq!(dying_count, 0);
        assert_eq!(surviving_count, 1);
    }

    #[test]
    fn node_destroy_writes_only_the_two_table_words() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        CHILD_STORAGE.lock().unwrap().clear();
        let only = make_child(4);
        set_child_slots(vec![only]);
        let mut buffer_block = 0_u32;
        let mut state = NiNodeState::new();
        state.vtable = 0xdead;
        state.child_array_vtable_0x9c = 0xbeef;
        for (index, byte) in state.base_region_0x04.iter_mut().enumerate() {
            *byte = (index as u8) ^ 0x3c;
        }
        state.child_array_buffer_0xa0 = &mut buffer_block as *mut u32 as *mut u8;
        state.child_array_capacity_0xa4 = 9;
        state.child_array_size_0xa6 = 1;
        state.child_array_grow_0xa8 = 4;
        let base_before = state.base_region_0x04;
        let buffer = state.child_array_buffer_0xa0;
        destroy_node(&mut state, &node_tables(), &node_hooks(), recording_array_delete);
        assert_eq!(state.vtable, 0xe213cc);
        assert_eq!(state.child_array_vtable_0x9c, 0xdbfcac);
        assert_eq!(state.base_region_0x04, base_before);
        assert_eq!(state.child_array_buffer_0xa0, buffer);
        assert_eq!(state.child_array_capacity_0xa4, 9);
        assert_eq!(state.child_array_size_0xa6, 1);
        assert_eq!(state.child_array_grow_0xa8, 4);
    }

    #[test]
    fn strips_data_with_holder_count_three_runs_two_decrement_passes() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        HOLDER_STORAGE.lock().unwrap().clear();
        let mut array_block = 0_u32;
        let holder = make_holder(3, &mut array_block as *mut u32 as *mut u8);
        let mut lengths_block = 0_u32;
        let mut points_block = 0_u32;
        let mut state = NiTriStripsDataState::new();
        state.strip_lengths_0x48 = &mut lengths_block as *mut u32 as *mut u8;
        state.strip_points_0x4c = &mut points_block as *mut u32 as *mut u8;
        let state_ptr = &mut state as *mut NiTriStripsDataState;
        destroy_tri_strips_data(
            &mut state,
            &strips_tables(),
            &strips_hooks(),
            recording_strips_ni_free,
        );
        // The getter runs once for the test and once inside each
        // pass; the count walks 3 -> 2 -> 1 with no release, and
        // the object's own arrays are never freed on this path.
        assert_eq!(
            events(),
            vec![
                "holder_fetch".to_string(),
                "holder_fetch".to_string(),
                "holder_decref:2".to_string(),
                "holder_fetch".to_string(),
                "holder_decref:1".to_string(),
                format!("base_strips_data:{}", state_ptr as usize),
            ]
        );
        let remaining = unsafe { (*holder).refcount_0x0c };
        assert_eq!(remaining, 1);
        assert_eq!(state.vtable, 0xe231b4);
    }

    #[test]
    fn strips_data_with_holder_count_two_releases_on_the_second_pass() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        HOLDER_STORAGE.lock().unwrap().clear();
        let mut array_block = 0_u32;
        let array = &mut array_block as *mut u32 as *mut u8;
        let holder = make_holder(2, array);
        let mut state = NiTriStripsDataState::new();
        let state_ptr = &mut state as *mut NiTriStripsDataState;
        destroy_tri_strips_data(
            &mut state,
            &strips_tables(),
            &strips_hooks(),
            recording_strips_ni_free,
        );
        assert_eq!(
            events(),
            vec![
                "holder_fetch".to_string(),
                "holder_fetch".to_string(),
                "holder_decref:1".to_string(),
                "holder_fetch".to_string(),
                "holder_decref:0".to_string(),
                format!("holder_array_free:{}", array as usize),
                format!("holder_free16:{}", holder as usize),
                format!("base_strips_data:{}", state_ptr as usize),
            ]
        );
    }

    #[test]
    fn strips_data_without_holder_frees_both_arrays_in_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        set_no_holder();
        let mut lengths_block = 0_u32;
        let mut points_block = 0_u32;
        let mut state = NiTriStripsDataState::new();
        state.strip_lengths_0x48 = &mut lengths_block as *mut u32 as *mut u8;
        state.strip_points_0x4c = &mut points_block as *mut u32 as *mut u8;
        let lengths = state.strip_lengths_0x48;
        let points = state.strip_points_0x4c;
        let state_ptr = &mut state as *mut NiTriStripsDataState;
        destroy_tri_strips_data(
            &mut state,
            &strips_tables(),
            &strips_hooks(),
            recording_strips_ni_free,
        );
        assert_eq!(
            events(),
            vec![
                "holder_fetch".to_string(),
                format!("ni_free:{}", lengths as usize),
                format!("ni_free:{}", points as usize),
                format!("base_strips_data:{}", state_ptr as usize),
            ]
        );
        assert_eq!(state.vtable, 0xe231b4);
        assert_eq!(state.strip_lengths_0x48, lengths);
        assert_eq!(state.strip_points_0x4c, points);
    }

    #[test]
    fn strips_data_without_holder_still_frees_both_null_arrays() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        set_no_holder();
        let mut state = NiTriStripsDataState::new();
        let state_ptr = &mut state as *mut NiTriStripsDataState;
        destroy_tri_strips_data(
            &mut state,
            &strips_tables(),
            &strips_hooks(),
            recording_strips_ni_free,
        );
        assert_eq!(
            events(),
            vec![
                "holder_fetch".to_string(),
                "ni_free:0".to_string(),
                "ni_free:0".to_string(),
                format!("base_strips_data:{}", state_ptr as usize),
            ]
        );
    }

    #[test]
    fn strips_data_destroy_writes_only_the_vtable_word() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        HOLDER_STORAGE.lock().unwrap().clear();
        let mut array_block = 0_u32;
        make_holder(4, &mut array_block as *mut u32 as *mut u8);
        let mut lengths_block = 0_u32;
        let mut points_block = 0_u32;
        let mut state = NiTriStripsDataState::new();
        state.vtable = 0xdead;
        for (index, byte) in state.base_region_0x04.iter_mut().enumerate() {
            *byte = (index as u8) ^ 0x5a;
        }
        state.total_points_0x40 = 11;
        state.strip_count_0x44 = 3;
        state.strip_lengths_0x48 = &mut lengths_block as *mut u32 as *mut u8;
        state.strip_points_0x4c = &mut points_block as *mut u32 as *mut u8;
        let base_before = state.base_region_0x04;
        let lengths = state.strip_lengths_0x48;
        let points = state.strip_points_0x4c;
        destroy_tri_strips_data(
            &mut state,
            &strips_tables(),
            &strips_hooks(),
            recording_strips_ni_free,
        );
        assert_eq!(state.vtable, 0xe231b4);
        assert_eq!(state.base_region_0x04, base_before);
        assert_eq!(state.total_points_0x40, 11);
        assert_eq!(state.strip_count_0x44, 3);
        assert_eq!(state.strip_lengths_0x48, lengths);
        assert_eq!(state.strip_points_0x4c, points);
    }
}
