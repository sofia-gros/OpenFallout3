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
// The reference object keystone and the small Ni/BS destructors.
//
// Thirteen further destructor bodies share the helpers below.
// Three release shapes recur, each modelled once:
//
// * The checked reference release: when the slot value is
//   non-null, the count word at byte offset 4 of the pointed-to
//   object is decremented through the interlocked decrement
//   entry, and only when the decrement reaches zero does the
//   object's own deleting entry (the second word of its table)
//   run on it. Whether the slot itself is written afterwards is
//   a per-body fact, stated at each body.
// * The fixed-string release: the member holds a string data
//   pointer; when it differs from the shared empty-string
//   sentinel value, the header word eight bytes before the data
//   (the count word at offset 4 of that header) is decremented
//   through the same interlocked entry and the result is
//   discarded — no call follows, and the slot is never written.
// * The inlined reference-object base teardown: the base class
//   table word is stored at offset 0 and the class's global
//   live-object counter is decremented through the interlocked
//   entry, its result discarded. Bodies that tail-call a base
//   instead name that base in their hooks.

/// Signature of the interlocked decrement entry. It receives
/// the counter word and returns its value after the decrement.
/// Several bodies discard that return value; the checked
/// release compares it against zero.
pub type InterlockedDecrementFn = fn(&mut u32) -> u32;

/// Signature of the deleting entry run on a reference-counted
/// object whose count has reached zero (the second word of the
/// object's table). The entry receives the object pointer.
pub type RefObjectDeletingCallFn = fn(*mut u8);

/// Signature of the deleting entry run on a child node object
/// (the first word of the child's table). The body's deleting
/// flag argument is fixed at one, so the entry receives only
/// the child pointer.
pub type ChildDeletingCallFn = fn(*mut u8);

/// Own class table word of the reference object class, stored
/// by its own body and inlined into derived bodies as their
/// final step.
pub const NI_REF_OBJECT_TABLE_WORD: usize = 0xdb7764;

/// Extent of the reference object class: the size its scalar
/// deleting wrapper releases under the deleting flag.
pub const NI_REF_OBJECT_EXTENT: u32 = 0x08;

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

/// Runs the fixed-string release on one loaded member value:
/// when the value differs from the shared empty-string
/// sentinel, the count word of the header eight bytes before
/// the string data is decremented and the result discarded.
/// The slot is never written.
fn fixed_string_release(
    value: *mut u8,
    empty_string_sentinel: usize,
    decrement: InterlockedDecrementFn,
) {
    if value as usize == empty_string_sentinel {
        return;
    }
    // The caller guarantees the value points into a live
    // fixed-string block whose header count word sits eight
    // bytes before the data pointer.
    let count_word = unsafe { &mut *(value.sub(8) as *mut u32) };
    let _ = decrement(count_word);
}

/// The inlined reference-object base teardown shared by the
/// bodies that end with it: the base table word is stored at
/// offset 0 and the global live-object counter is decremented,
/// its result discarded.
fn ref_object_base_teardown(
    vtable_slot: &mut usize,
    global_counter: &mut u32,
    decrement: InterlockedDecrementFn,
) {
    *vtable_slot = NI_REF_OBJECT_TABLE_WORD;
    let _ = decrement(global_counter);
}

/// The table words restored by the reference object teardown.
pub struct NiRefObjectTableWords {
    /// The object's own table word, restored at offset 0 before
    /// any other effect.
    pub own_vtable: usize,
}

/// State of the reference object. The object's extent is 0x08
/// bytes: the table word and the object's own reference count
/// word, which its destructor never reads or writes (the count
/// is decremented by whoever releases the object, before this
/// body runs).
#[repr(C)]
pub struct NiRefObjectState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Reference count word (offset 0x04); untouched.
    pub ref_count_0x04: u32,
}

impl NiRefObjectState {
    /// An empty object: no table word and a zero count word.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            ref_count_0x04: 0,
        }
    }
}

/// Teardown for the reference object — the base body other
/// destructors in this family inline or tail-call. The steps
/// run in exactly this order:
///
/// 1. The own table word is restored at offset 0.
/// 2. The global live-object counter is decremented through
///    the interlocked entry; the result is discarded and no
///    zero check follows.
///
/// Nothing else is read or written.
pub fn destroy_ni_ref_object(
    state: &mut NiRefObjectState,
    tables: &NiRefObjectTableWords,
    global_counter: &mut u32,
    decrement: InterlockedDecrementFn,
) {
    state.vtable = tables.own_vtable;
    let _ = decrement(global_counter);
}

/// The table words restored by the shader teardown.
pub struct NiShaderTableWords {
    /// The object's own table word, restored at offset 0 before
    /// any other effect.
    pub own_vtable: usize,
}

/// State of the shader object. The destructor reads only the
/// fixed-string data pointer at offset 0x08 and writes only the
/// vtable word.
#[repr(C)]
pub struct NiShaderState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Bytes before the string member (offsets 0x04..0x08); the
    /// destructor never touches them.
    pub reserved_0x04: [u8; 4],
    /// Fixed-string data pointer (offset 0x08), released by the
    /// fixed-string release. The slot is never written.
    pub name_value_0x08: *mut u8,
}

impl NiShaderState {
    /// An empty object: no table word and a null string member.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 4],
            name_value_0x08: ptr::null_mut(),
        }
    }
}

/// Own class table word of the shader class.
pub const NI_SHADER_TABLE_WORD: usize = 0xe24eac;

/// Teardown for the shader object. The steps run in exactly
/// this order:
///
/// 1. The own table word is restored at offset 0.
/// 2. The fixed-string member at offset 0x08 is released: when
///    its value differs from the empty-string sentinel, the
///    header count word is decremented and the result
///    discarded.
/// 3. The reference-object base teardown is inlined: the base
///    table word is stored at offset 0 and the global
///    live-object counter is decremented, result discarded.
///
/// No member slot is ever written.
pub fn destroy_ni_shader(
    state: &mut NiShaderState,
    tables: &NiShaderTableWords,
    empty_string_sentinel: usize,
    global_counter: &mut u32,
    decrement: InterlockedDecrementFn,
) {
    state.vtable = tables.own_vtable;
    fixed_string_release(state.name_value_0x08, empty_string_sentinel, decrement);
    ref_object_base_teardown(&mut state.vtable, global_counter, decrement);
}

/// Signature of the base teardown the controller bodies
/// tail-call (the time controller teardown). The entry
/// receives the owner object.
pub type ControllerBaseDestroyFn = fn(*mut u8);

/// The table words restored by the float controller teardown.
pub struct NiFloatControllerTableWords {
    /// The object's own table word, restored at offset 0 before
    /// any other effect.
    pub own_vtable: usize,
}

/// The caller-supplied hooks for the float controller
/// teardown.
pub struct NiFloatControllerTeardownHooks {
    /// The interlocked decrement entry used by the checked
    /// reference release.
    pub decrement: InterlockedDecrementFn,
    /// The deleting entry run on the released object when its
    /// count reaches zero.
    pub deleting_call: RefObjectDeletingCallFn,
    /// The time controller base teardown, tail-run as the
    /// body's last step. It receives the owner object.
    pub base_destroy: ControllerBaseDestroyFn,
}

/// State of the float controller object. The destructor reads
/// and writes only the reference-counted pointer at offset
/// 0x38, besides the vtable word.
#[repr(C)]
pub struct NiFloatControllerState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Base and member region (offsets 0x04..0x38); the
    /// destructor never touches it.
    pub reserved_0x04: [u8; 0x34],
    /// Reference-counted object pointer at offset 0x38. It is
    /// released by the checked release, then — only when it was
    /// non-null — the slot is stored back as zero, and the
    /// reloaded slot is released a second time (always null at
    /// that point, so the second release never runs its body).
    pub refcount_ptr_0x38: *mut u8,
}

impl NiFloatControllerState {
    /// An empty object: no table word and a null
    /// reference-counted pointer.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 0x34],
            refcount_ptr_0x38: ptr::null_mut(),
        }
    }
}

/// Own class table word of the float controller class.
pub const NI_FLOAT_CONTROLLER_TABLE_WORD: usize = 0xe2efe4;

/// Teardown for the float controller object. The steps run in
/// exactly this order:
///
/// 1. The own table word is restored at offset 0.
/// 2. The pointer at offset 0x38 receives the checked
///    reference release.
/// 3. Only when that pointer was non-null, zero is stored back
///    to offset 0x38.
/// 4. The reloaded pointer at offset 0x38 receives the checked
///    reference release a second time (the member-destroy
///    position; after step 3 it is always null, and when step 3
///    did not run it is the original null).
/// 5. The time controller base teardown tail-runs.
pub fn destroy_ni_float_controller(
    state: &mut NiFloatControllerState,
    tables: &NiFloatControllerTableWords,
    hooks: &NiFloatControllerTeardownHooks,
) {
    state.vtable = tables.own_vtable;
    let first = state.refcount_ptr_0x38;
    checked_ref_release(first, hooks.decrement, hooks.deleting_call);
    if !first.is_null() {
        state.refcount_ptr_0x38 = ptr::null_mut();
    }
    let second = state.refcount_ptr_0x38;
    checked_ref_release(second, hooks.decrement, hooks.deleting_call);
    (hooks.base_destroy)(state as *mut NiFloatControllerState as *mut u8);
}

/// Signature of the file flush entry run by the file teardown
/// before the close. The entry receives the owner object.
pub type NiFileFlushFn = fn(*mut u8);

/// Signature of the file close entry. The entry receives the
/// open file handle stored in the object.
pub type NiFileCloseFn = fn(*mut u8);

/// Signature of the base teardown the file body tail-calls.
/// The entry receives the owner object.
pub type NiFileBaseDestroyFn = fn(*mut u8);

/// The table words restored by the file teardown.
pub struct NiFileTableWords {
    /// The object's own table word, restored at offset 0 after
    /// the good flag has been read.
    pub own_vtable: usize,
}

/// The caller-supplied hooks for the file teardown.
pub struct NiFileTeardownHooks {
    /// The flush entry, run only when the good flag is set and
    /// a file handle is present.
    pub flush: NiFileFlushFn,
    /// The close entry, run on the file handle right after the
    /// flush, under the same gate.
    pub close: NiFileCloseFn,
    /// The base teardown, tail-run as the body's last step.
    pub base_destroy: NiFileBaseDestroyFn,
}

/// State of the file object. The destructor reads the buffer
/// pointer at offset 0x20, the file handle at offset 0x24 and
/// the good flag byte at offset 0x2c, and writes only the
/// vtable word.
#[repr(C)]
pub struct NiFileState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Base and member region (offsets 0x04..0x20); the
    /// destructor never touches it.
    pub reserved_0x04: [u8; 0x1c],
    /// Owned buffer pointer (offset 0x20), released through
    /// the plain free entry unconditionally. The slot is never
    /// written.
    pub buffer_0x20: *mut u8,
    /// Open file handle (offset 0x24); flushed and closed only
    /// when the good flag is set and the handle is non-null.
    /// The slot is never written.
    pub file_handle_0x24: *mut u8,
    /// Bytes between the handle and the flag (offsets
    /// 0x28..0x2c); the destructor never touches them.
    pub reserved_0x28: [u8; 4],
    /// Good flag byte (offset 0x2c). It is read before the
    /// table word is restored; any non-zero value opens the
    /// flush/close gate.
    pub good_flag_0x2c: u8,
    /// Trailing bytes (offsets 0x2d..0x30); the destructor
    /// never touches them.
    pub reserved_0x2d: [u8; 3],
}

impl NiFileState {
    /// An empty object: no table word, null buffer and handle,
    /// and a clear good flag.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 0x1c],
            buffer_0x20: ptr::null_mut(),
            file_handle_0x24: ptr::null_mut(),
            reserved_0x28: [0; 4],
            good_flag_0x2c: 0,
            reserved_0x2d: [0; 3],
        }
    }
}

/// Own class table word of the file class.
pub const NI_FILE_TABLE_WORD: usize = 0xe2c4e0;

/// Teardown for the file object. The steps run in exactly this
/// order:
///
/// 1. The good flag byte at offset 0x2c is read.
/// 2. The own table word is restored at offset 0.
/// 3. When the good flag is set and the file handle at offset
///    0x24 is non-null: the flush entry runs on the object,
///    then the close entry runs on the handle.
/// 4. The buffer at offset 0x20 is released through the plain
///    free entry, unconditionally (no null test). Its slot is
///    never written.
/// 5. The base teardown tail-runs.
pub fn destroy_ni_file(
    state: &mut NiFileState,
    tables: &NiFileTableWords,
    hooks: &NiFileTeardownHooks,
    ni_free: NiFreeFn,
) {
    let good = state.good_flag_0x2c != 0;
    state.vtable = tables.own_vtable;
    if good && !state.file_handle_0x24.is_null() {
        (hooks.flush)(state as *mut NiFileState as *mut u8);
        (hooks.close)(state.file_handle_0x24);
    }
    ni_free(state.buffer_0x20);
    (hooks.base_destroy)(state as *mut NiFileState as *mut u8);
}

/// Signature of the base teardown the culling process body
/// calls (a plain call, not a tail call). The entry receives
/// the owner object.
pub type CullingProcessBaseDestroyFn = fn(*mut u8);

/// The table words restored by the culling process teardown.
pub struct BsCullingProcessTableWords {
    /// The object's own table word, restored at offset 0 before
    /// any other effect.
    pub own_vtable: usize,
}

/// The caller-supplied hooks for the culling process teardown.
pub struct BsCullingProcessTeardownHooks {
    /// The interlocked decrement entry used by the checked
    /// reference release.
    pub decrement: InterlockedDecrementFn,
    /// The deleting entry run on the released object when its
    /// count reaches zero.
    pub deleting_call: RefObjectDeletingCallFn,
    /// The base teardown, called after the member release.
    pub base_destroy: CullingProcessBaseDestroyFn,
}

/// State of the culling process object. The destructor reads
/// only the reference-counted pointer at offset 0xc4 and
/// writes only the vtable word.
#[repr(C)]
pub struct BsCullingProcessState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Base and member region (offsets 0x04..0xc4); the
    /// destructor never touches it.
    pub reserved_0x04: [u8; 0xc0],
    /// Reference-counted object pointer at offset 0xc4,
    /// released by the checked release. The slot is never
    /// written — unlike the float controller body, this body
    /// stores no zero after the release.
    pub refcount_ptr_0xc4: *mut u8,
}

impl BsCullingProcessState {
    /// An empty object: no table word and a null
    /// reference-counted pointer.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 0xc0],
            refcount_ptr_0xc4: ptr::null_mut(),
        }
    }
}

/// Own class table word of the culling process class.
pub const BS_CULLING_PROCESS_TABLE_WORD: usize = 0xdbe7e4;

/// Teardown for the culling process object. The steps run in
/// exactly this order:
///
/// 1. The own table word is restored at offset 0.
/// 2. The pointer at offset 0xc4 receives the checked
///    reference release. Its slot is never written.
/// 3. The base teardown is called (not tail-called; the body
///    returns after it).
pub fn destroy_bs_culling_process(
    state: &mut BsCullingProcessState,
    tables: &BsCullingProcessTableWords,
    hooks: &BsCullingProcessTeardownHooks,
) {
    state.vtable = tables.own_vtable;
    checked_ref_release(state.refcount_ptr_0xc4, hooks.decrement, hooks.deleting_call);
    (hooks.base_destroy)(state as *mut BsCullingProcessState as *mut u8);
}

/// The table words restored by the OBB node teardown.
pub struct NiObbNodeTableWords {
    /// The object's own table word, restored at offset 0 after
    /// the primary child pointer has been loaded.
    pub own_vtable: usize,
}

/// State of the OBB node object. The destructor reads the
/// child pointers at offsets 0x80 and 0x84 and writes only the
/// vtable word. There is no base call: the body returns after
/// the child deletes.
#[repr(C)]
pub struct NiObbNodeState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Base and member region (offsets 0x04..0x80); the
    /// destructor never touches it.
    pub reserved_0x04: [u8; 0x7c],
    /// Primary child pointer (offset 0x80). It is loaded before
    /// the table word is restored; when non-null it receives
    /// the deleting call, and only inside that branch is the
    /// secondary child considered. The slot is never written.
    pub primary_child_0x80: *mut u8,
    /// Secondary child pointer (offset 0x84). It receives the
    /// deleting call only when the primary child was non-null
    /// and the secondary is itself non-null. The slot is never
    /// written.
    pub secondary_child_0x84: *mut u8,
}

impl NiObbNodeState {
    /// An empty object: no table word and both child pointers
    /// null.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 0x7c],
            primary_child_0x80: ptr::null_mut(),
            secondary_child_0x84: ptr::null_mut(),
        }
    }
}

/// Own class table word of the OBB node class.
pub const NI_OBB_NODE_TABLE_WORD: usize = 0xe20734;

/// Teardown for the OBB node object. The steps run in exactly
/// this order:
///
/// 1. The primary child pointer at offset 0x80 is loaded.
/// 2. The own table word is restored at offset 0.
/// 3. When the primary child is non-null: the deleting call
///    runs on it (deleting flag fixed at one); then the
///    secondary child pointer at offset 0x84 is loaded, and
///    when it is non-null the deleting call runs on it too.
///    When the primary child is null, the secondary is never
///    touched.
///
/// No base teardown runs; the body simply returns.
pub fn destroy_ni_obb_node(
    state: &mut NiObbNodeState,
    tables: &NiObbNodeTableWords,
    deleting_call: ChildDeletingCallFn,
) {
    let primary = state.primary_child_0x80;
    state.vtable = tables.own_vtable;
    if !primary.is_null() {
        deleting_call(primary);
        let secondary = state.secondary_child_0x84;
        if !secondary.is_null() {
            deleting_call(secondary);
        }
    }
}

/// Signature of the member reset entry run by the flip
/// controller body on its sub-object. The entry receives the
/// sub-object pointer stored at offset 0x3c.
pub type FlipControllerMemberResetFn = fn(*mut u8);

/// The table words restored by the flip controller teardown.
pub struct NiFlipControllerTableWords {
    /// The object's own table word, restored at offset 0 after
    /// the buffer pointer has been loaded.
    pub own_vtable: usize,
    /// The sub-object's base table word, stored at offset 0x38
    /// after the buffer release and before the member reset
    /// call.
    pub sub_object_base_vtable: usize,
}

/// The caller-supplied hooks for the flip controller teardown.
pub struct NiFlipControllerTeardownHooks {
    /// The member reset entry, run on the sub-object pointer
    /// at offset 0x3c after its table word (at offset 0x38) has
    /// been reset.
    pub member_reset: FlipControllerMemberResetFn,
    /// The interlocked decrement entry used by the checked
    /// reference release.
    pub decrement: InterlockedDecrementFn,
    /// The deleting entry run on the released object when its
    /// count reaches zero.
    pub deleting_call: RefObjectDeletingCallFn,
    /// The time controller base teardown, tail-run as the
    /// body's last step. It receives the owner object.
    pub base_destroy: ControllerBaseDestroyFn,
}

/// State of the flip controller object. The destructor reads
/// the pointers at offsets 0x34, 0x3c and 0x50, and writes the
/// vtable word, the zero stored to offset 0x50 and the
/// sub-object table word stored to offset 0x38.
#[repr(C)]
pub struct NiFlipControllerState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Base and member region (offsets 0x04..0x34); the
    /// destructor never touches it.
    pub reserved_0x04: [u8; 0x30],
    /// Reference-counted object pointer at offset 0x34,
    /// released by the checked release after the member reset.
    /// The slot is never written.
    pub refcount_ptr_0x34: *mut u8,
    /// Sub-object table word (offset 0x38): the sub-object
    /// embedded at offset 0x38 has its base table word stored
    /// here before the member reset call runs on the pointer
    /// at offset 0x3c.
    pub sub_object_vtable_0x38: usize,
    /// Sub-object pointer (offset 0x3c), handed to the member
    /// reset entry. The slot is never written.
    pub sub_object_ptr_0x3c: *mut u8,
    /// Member region (offsets 0x40..0x50); the destructor never
    /// touches it.
    pub reserved_0x40: [u8; 0x10],
    /// Owned buffer pointer (offset 0x50). It is loaded before
    /// the table word is restored and released through the
    /// plain free entry unconditionally; zero is then stored
    /// back to the slot.
    pub buffer_0x50: *mut u8,
}

impl NiFlipControllerState {
    /// An empty object: no table words and all pointers null.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 0x30],
            refcount_ptr_0x34: ptr::null_mut(),
            sub_object_vtable_0x38: 0,
            sub_object_ptr_0x3c: ptr::null_mut(),
            reserved_0x40: [0; 0x10],
            buffer_0x50: ptr::null_mut(),
        }
    }
}

/// Own class table word of the flip controller class.
pub const NI_FLIP_CONTROLLER_TABLE_WORD: usize = 0xe2fdcc;

/// Sub-object base table word stored at offset 0x38 by the
/// flip controller body.
pub const NI_FLIP_CONTROLLER_SUB_OBJECT_TABLE_WORD: usize = 0xdd8fb0;

/// Teardown for the flip controller object. The steps run in
/// exactly this order:
///
/// 1. The buffer pointer at offset 0x50 is loaded.
/// 2. The own table word is restored at offset 0.
/// 3. The loaded buffer is released through the plain free
///    entry, unconditionally (no null test).
/// 4. Zero is stored back to offset 0x50.
/// 5. The sub-object pointer at offset 0x3c is loaded, the
///    sub-object base table word is stored at offset 0x38,
///    and the member reset entry runs on the loaded pointer.
/// 6. The pointer at offset 0x34 receives the checked
///    reference release. Its slot is never written.
/// 7. The time controller base teardown tail-runs.
pub fn destroy_ni_flip_controller(
    state: &mut NiFlipControllerState,
    tables: &NiFlipControllerTableWords,
    hooks: &NiFlipControllerTeardownHooks,
    ni_free: NiFreeFn,
) {
    let buffer = state.buffer_0x50;
    state.vtable = tables.own_vtable;
    ni_free(buffer);
    state.buffer_0x50 = ptr::null_mut();
    let sub_object = state.sub_object_ptr_0x3c;
    state.sub_object_vtable_0x38 = tables.sub_object_base_vtable;
    (hooks.member_reset)(sub_object);
    checked_ref_release(state.refcount_ptr_0x34, hooks.decrement, hooks.deleting_call);
    (hooks.base_destroy)(state as *mut NiFlipControllerState as *mut u8);
}

/// The table words restored by the extra data controller
/// teardown.
pub struct NiExtraDataControllerTableWords {
    /// The object's own table word, restored at offset 0 before
    /// any other effect.
    pub own_vtable: usize,
}

/// The caller-supplied hooks for the extra data controller
/// teardown.
pub struct NiExtraDataControllerTeardownHooks {
    /// The interlocked decrement entry used by both release
    /// shapes.
    pub decrement: InterlockedDecrementFn,
    /// The deleting entry run on a released object when its
    /// count reaches zero.
    pub deleting_call: RefObjectDeletingCallFn,
    /// The time controller base teardown, tail-run as the
    /// body's last step. It receives the owner object.
    pub base_destroy: ControllerBaseDestroyFn,
}

/// State of the extra data controller object. The destructor
/// reads the pointers at offsets 0x34, 0x38 and 0x3c and
/// writes only the vtable word.
#[repr(C)]
pub struct NiExtraDataControllerState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Base and member region (offsets 0x04..0x34); the
    /// destructor never touches it.
    pub reserved_0x04: [u8; 0x30],
    /// Reference-counted object pointer at offset 0x34,
    /// released last of the three members. The slot is never
    /// written.
    pub refcount_ptr_0x34: *mut u8,
    /// Fixed-string data pointer (offset 0x38), released by
    /// the fixed-string release between the two checked
    /// releases. The slot is never written.
    pub name_value_0x38: *mut u8,
    /// Reference-counted object pointer at offset 0x3c,
    /// released first of the three members. The slot is never
    /// written.
    pub refcount_ptr_0x3c: *mut u8,
}

impl NiExtraDataControllerState {
    /// An empty object: no table word and all pointers null.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 0x30],
            refcount_ptr_0x34: ptr::null_mut(),
            name_value_0x38: ptr::null_mut(),
            refcount_ptr_0x3c: ptr::null_mut(),
        }
    }
}

/// Own class table word of the extra data controller class.
pub const NI_EXTRA_DATA_CONTROLLER_TABLE_WORD: usize = 0xe313e4;

/// Teardown for the extra data controller object. The steps
/// run in exactly this order:
///
/// 1. The own table word is restored at offset 0.
/// 2. The pointer at offset 0x3c receives the checked
///    reference release.
/// 3. The fixed-string member at offset 0x38 is released
///    (header decrement only when its value differs from the
///    empty-string sentinel; result discarded).
/// 4. The pointer at offset 0x34 receives the checked
///    reference release.
/// 5. The time controller base teardown tail-runs.
///
/// No member slot is ever written.
pub fn destroy_ni_extra_data_controller(
    state: &mut NiExtraDataControllerState,
    tables: &NiExtraDataControllerTableWords,
    hooks: &NiExtraDataControllerTeardownHooks,
    empty_string_sentinel: usize,
) {
    state.vtable = tables.own_vtable;
    checked_ref_release(state.refcount_ptr_0x3c, hooks.decrement, hooks.deleting_call);
    fixed_string_release(state.name_value_0x38, empty_string_sentinel, hooks.decrement);
    checked_ref_release(state.refcount_ptr_0x34, hooks.decrement, hooks.deleting_call);
    (hooks.base_destroy)(state as *mut NiExtraDataControllerState as *mut u8);
}

/// Signature of the scalar deleting call run on the blends
/// array object (the first word of its table). The body fixes
/// the call's argument at three, the array's element size
/// class, so the entry receives the array pointer and that
/// fixed argument.
pub type BlendsScalarDeletingCallFn = fn(*mut u8, u32);

/// The table words restored by the multi-target transform
/// controller teardown.
pub struct NiMultiTargetTransformControllerTableWords {
    /// The object's own table word, restored at offset 0 after
    /// the blends pointer has been loaded.
    pub own_vtable: usize,
}

/// The caller-supplied hooks for the multi-target transform
/// controller teardown.
pub struct NiMultiTargetTransformControllerTeardownHooks {
    /// The scalar deleting call run on the blends array when
    /// its header count is non-zero, with the fixed argument
    /// three.
    pub blends_scalar_deleting_call: BlendsScalarDeletingCallFn,
    /// The time controller base teardown, tail-run as the
    /// body's last step. It receives the owner object.
    pub base_destroy: ControllerBaseDestroyFn,
}

/// State of the multi-target transform controller object. The
/// destructor reads the pointers at offsets 0x34 and 0x38 and
/// writes only the vtable word.
#[repr(C)]
pub struct NiMultiTargetTransformControllerState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Base and member region (offsets 0x04..0x34); the
    /// destructor never touches it.
    pub reserved_0x04: [u8; 0x30],
    /// Blends array pointer (offset 0x34). It is loaded before
    /// the table word is restored. The array carries a header
    /// word four bytes before it: when the pointer is non-null
    /// and that count word is non-zero, the array receives the
    /// scalar deleting call; when the count word is zero, the
    /// header block itself is released through the memory
    /// manager. The slot is never written.
    pub blends_0x34: *mut u8,
    /// Targets array pointer (offset 0x38), released through
    /// the plain free entry on every path. The slot is never
    /// written.
    pub targets_0x38: *mut u8,
}

impl NiMultiTargetTransformControllerState {
    /// An empty object: no table word and both pointers null.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 0x30],
            blends_0x34: ptr::null_mut(),
            targets_0x38: ptr::null_mut(),
        }
    }
}

/// Own class table word of the multi-target transform
/// controller class.
pub const NI_MULTI_TARGET_TRANSFORM_CONTROLLER_TABLE_WORD: usize = 0xe2cebc;

/// Teardown for the multi-target transform controller object.
/// The steps run in exactly this order:
///
/// 1. The blends pointer at offset 0x34 is loaded.
/// 2. The own table word is restored at offset 0.
/// 3. When the blends pointer is non-null, its header count
///    word (four bytes before the pointer) decides: non-zero
///    runs the scalar deleting call on the array with the
///    fixed argument three; zero releases the header block
///    through the memory manager.
/// 4. The targets array at offset 0x38 is released through
///    the plain free entry — on every path, including the
///    null-blends path.
/// 5. The time controller base teardown tail-runs.
pub fn destroy_ni_multi_target_transform_controller(
    state: &mut NiMultiTargetTransformControllerState,
    tables: &NiMultiTargetTransformControllerTableWords,
    hooks: &NiMultiTargetTransformControllerTeardownHooks,
    ni_free: NiFreeFn,
    manager_free: MemoryManagerFreeFn,
) {
    let blends = state.blends_0x34;
    state.vtable = tables.own_vtable;
    if !blends.is_null() {
        // The caller guarantees the blends pointer carries its
        // header count word four bytes before it.
        let header_count = unsafe { *(blends.sub(4) as *const u32) };
        if header_count != 0 {
            (hooks.blends_scalar_deleting_call)(blends, 3);
            ni_free(state.targets_0x38);
            (hooks.base_destroy)(
                state as *mut NiMultiTargetTransformControllerState as *mut u8,
            );
            return;
        }
        manager_free(unsafe { blends.sub(4) });
    }
    ni_free(state.targets_0x38);
    (hooks.base_destroy)(state as *mut NiMultiTargetTransformControllerState as *mut u8);
}

/// Signature of the member teardown entry run at the head of
/// the material library body. The entry receives the owner
/// object.
pub type MaterialLibraryMemberTeardownFn = fn(*mut u8);

/// The table words restored by the material library teardown.
pub struct NiMaterialLibraryTableWords {
    /// The object's own table word, restored at offset 0 before
    /// any other effect.
    pub own_vtable: usize,
}

/// The caller-supplied hooks for the material library
/// teardown.
pub struct NiMaterialLibraryTeardownHooks {
    /// The member teardown entry, run on the object right
    /// after the table word is restored.
    pub member_teardown: MaterialLibraryMemberTeardownFn,
    /// The interlocked decrement entry used by the
    /// fixed-string release and the inlined base teardown.
    pub decrement: InterlockedDecrementFn,
}

/// State of the material library object. The destructor reads
/// only the fixed-string data pointer at offset 0x08 and
/// writes only the vtable word.
#[repr(C)]
pub struct NiMaterialLibraryState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Bytes before the string member (offsets 0x04..0x08); the
    /// destructor never touches them.
    pub reserved_0x04: [u8; 4],
    /// Fixed-string data pointer (offset 0x08), released by
    /// the fixed-string release after the member teardown.
    /// The slot is never written.
    pub name_value_0x08: *mut u8,
}

impl NiMaterialLibraryState {
    /// An empty object: no table word and a null string member.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 4],
            name_value_0x08: ptr::null_mut(),
        }
    }
}

/// Own class table word of the material library class.
pub const NI_MATERIAL_LIBRARY_TABLE_WORD: usize = 0xe251cc;

/// Teardown for the material library object. The steps run in
/// exactly this order:
///
/// 1. The own table word is restored at offset 0.
/// 2. The member teardown entry runs on the object.
/// 3. The fixed-string member at offset 0x08 is released
///    (header decrement only when its value differs from the
///    empty-string sentinel; result discarded).
/// 4. The reference-object base teardown is inlined: the base
///    table word is stored at offset 0 and the global
///    live-object counter is decremented, result discarded.
///
/// No member slot is ever written.
pub fn destroy_ni_material_library(
    state: &mut NiMaterialLibraryState,
    tables: &NiMaterialLibraryTableWords,
    hooks: &NiMaterialLibraryTeardownHooks,
    empty_string_sentinel: usize,
    global_counter: &mut u32,
) {
    state.vtable = tables.own_vtable;
    (hooks.member_teardown)(state as *mut NiMaterialLibraryState as *mut u8);
    fixed_string_release(state.name_value_0x08, empty_string_sentinel, hooks.decrement);
    ref_object_base_teardown(&mut state.vtable, global_counter, hooks.decrement);
}

/// Signature of the holder teardown entry run by the tasklet
/// data body on the holder sub-object at offset 0x10. The
/// entry receives the holder sub-object.
pub type TaskletHolderTeardownFn = fn(*mut BsWin32TaskletHolderState);

/// The table words restored by the tasklet data teardown.
pub struct BsWin32TaskletDataTableWords {
    /// The object's own table word, restored at offset 0 before
    /// the holder teardown runs.
    pub own_vtable: usize,
    /// The object's second table word (its secondary base
    /// table), stored at offset 0 after the holder's first
    /// word has been zeroed and before the task object slot is
    /// considered for zeroing.
    pub second_vtable: usize,
}

/// State of the holder sub-object embedded at offset 0x10 of
/// the tasklet data object. The destructor writes only the
/// word at the holder's offset 0: zero is stored there
/// unconditionally after the holder teardown runs.
#[repr(C)]
pub struct BsWin32TaskletHolderState {
    /// Holder table word (holder offset 0). Zero is stored
    /// here unconditionally after the holder teardown runs.
    pub vtable: usize,
    /// Holder member region (holder offsets 0x04..0x10); the
    /// destructor never touches it.
    pub reserved_0x04: [u8; 0x0c],
    /// Held object pointer (holder offset 0x10, object offset
    /// 0x20). The destructor never writes it.
    pub held_object_0x10: *mut u8,
}

impl BsWin32TaskletHolderState {
    /// An empty holder: no table word and a null held object.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 0x0c],
            held_object_0x10: ptr::null_mut(),
        }
    }
}

/// State of the Win32 tasklet data object. The destructor
/// reads the task object pointer at offset 0x08 and writes the
/// vtable word (twice), the word at the holder's offset 0 and
/// — only when a task object is present — the task object
/// slot.
#[repr(C)]
pub struct BsWin32TaskletDataState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Bytes before the task object pointer (offsets
    /// 0x04..0x08); the destructor never touches them.
    pub reserved_0x04: [u8; 4],
    /// Task object pointer (offset 0x08). Its non-null test is
    /// taken before the holder slot is zeroed; zero is stored
    /// here only when the pointer was non-null, after the
    /// second table word has been stored.
    pub task_object_0x08: *mut u8,
    /// Bytes before the holder (offsets 0x0c..0x10); the
    /// destructor never touches them.
    pub reserved_0x0c: [u8; 4],
    /// Holder sub-object at offset 0x10, torn down by the
    /// holder teardown entry; its first word is zeroed
    /// unconditionally afterwards.
    pub holder_0x10: BsWin32TaskletHolderState,
}

impl BsWin32TaskletDataState {
    /// An empty object: no table word, a null task object and
    /// an empty holder.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 4],
            task_object_0x08: ptr::null_mut(),
            reserved_0x0c: [0; 4],
            holder_0x10: BsWin32TaskletHolderState::new(),
        }
    }
}

/// Own class table word of the Win32 tasklet data class.
pub const BS_WIN32_TASKLET_DATA_TABLE_WORD: usize = 0xe01e3c;

/// Second table word stored by the Win32 tasklet data body.
pub const BS_WIN32_TASKLET_DATA_SECOND_TABLE_WORD: usize = 0xe01e28;

/// Teardown for the Win32 tasklet data object. The steps run
/// in exactly this order:
///
/// 1. The own table word is restored at offset 0.
/// 2. The holder teardown entry runs on the holder sub-object
///    at offset 0x10.
/// 3. The task object pointer at offset 0x08 is tested for
///    non-null (the result is kept for step 6).
/// 4. Zero is stored to the word at the holder's offset 0,
///    unconditionally.
/// 5. The second table word is stored at offset 0.
/// 6. Only when the step-3 test found a task object, zero is
///    stored to offset 0x08.
pub fn destroy_bs_win32_tasklet_data(
    state: &mut BsWin32TaskletDataState,
    tables: &BsWin32TaskletDataTableWords,
    holder_teardown: TaskletHolderTeardownFn,
) {
    state.vtable = tables.own_vtable;
    holder_teardown(&mut state.holder_0x10);
    let task_present = !state.task_object_0x08.is_null();
    state.holder_0x10.vtable = 0;
    state.vtable = tables.second_vtable;
    if task_present {
        state.task_object_0x08 = ptr::null_mut();
    }
}

#[cfg(test)]
mod fam4_n2_dtor_tests {
    use super::*;
    use std::sync::Mutex;

    /// Ordered event log shared by the recording entries below.
    static EVENTS: Mutex<Vec<String>> = Mutex::new(Vec::new());
    /// Serialises these tests, which share the recording entries.
    static TEST_LOCK: Mutex<()> = Mutex::new(());

    fn reset_events() {
        EVENTS.lock().unwrap().clear();
    }

    fn events() -> Vec<String> {
        EVENTS.lock().unwrap().clone()
    }

    /// The recording interlocked decrement: logs the counter
    /// word's address, then performs the decrement and returns
    /// the new value, exactly as the entry does.
    fn recording_decrement(counter: &mut u32) -> u32 {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("dec:{}", counter as *mut u32 as usize));
        *counter = counter.wrapping_sub(1);
        *counter
    }

    fn recording_deleting_call(object: *mut u8) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("deleting:{}", object as usize));
    }

    fn recording_child_deleting(object: *mut u8) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("child_delete:{}", object as usize));
    }

    fn recording_base(owner: *mut u8) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("base:{}", owner as usize));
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

    fn recording_flush(owner: *mut u8) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("flush:{}", owner as usize));
    }

    fn recording_close(handle: *mut u8) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("close:{}", handle as usize));
    }

    fn recording_member_reset(sub_object: *mut u8) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("member_reset:{}", sub_object as usize));
    }

    fn recording_member_teardown(owner: *mut u8) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("member_teardown:{}", owner as usize));
    }

    fn recording_blends_call(array: *mut u8, argument: u32) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("blends_call:{}:{}", array as usize, argument));
    }

    fn recording_holder_teardown(holder: *mut BsWin32TaskletHolderState) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("holder_teardown:{}", holder as usize));
    }

    /// Writes the reference count word at byte offset 4 of a
    /// fake reference-counted object living in `block`.
    fn set_ref_count(block: *mut u8, count: u32) {
        unsafe {
            *(block.add(4) as *mut u32) = count;
        }
    }

    fn ref_count(block: *mut u8) -> u32 {
        unsafe { *(block.add(4) as *const u32) }
    }

    fn ref_count_addr(block: *mut u8) -> usize {
        (block as usize) + 4
    }

    /// Writes the fixed-string header count word at the very
    /// start of a fake string block; the block's data pointer
    /// sits eight bytes in, so the count word lives eight
    /// bytes before the data pointer.
    fn set_string_count(block: *mut u8, count: u32) {
        unsafe {
            *(block as *mut u32) = count;
        }
    }

    fn string_count(block: *mut u8) -> u32 {
        unsafe { *(block as *const u32) }
    }

    fn string_count_addr(block: *mut u8) -> usize {
        block as usize
    }

    // --- NiRefObject ---

    #[test]
    fn ref_object_stores_table_and_decrements_global_counter_once() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut global_counter: u32 = 7;
        let global_addr = &mut global_counter as *mut u32 as usize;
        let mut state = NiRefObjectState::new();
        state.vtable = 0xdead;
        state.ref_count_0x04 = 3;
        destroy_ni_ref_object(
            &mut state,
            &NiRefObjectTableWords {
                own_vtable: 0xdb7764,
            },
            &mut global_counter,
            recording_decrement,
        );
        assert_eq!(state.vtable, 0xdb7764);
        // The object's own count word is not the body's concern.
        assert_eq!(state.ref_count_0x04, 3);
        assert_eq!(global_counter, 6);
        // Exactly one decrement, of the global counter, and no
        // deleting call follows it even though a further
        // decrement would reach zero: the result is discarded.
        assert_eq!(events(), vec![format!("dec:{}", global_addr)]);
    }

    #[test]
    fn ref_object_table_word_and_extent_match_the_binary() {
        assert_eq!(NI_REF_OBJECT_TABLE_WORD, 0xdb7764);
        assert_eq!(NI_REF_OBJECT_EXTENT, 0x08);
    }

    // --- NiShader ---

    #[test]
    fn shader_sentinel_name_skips_string_release_but_runs_base() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut global_counter: u32 = 5;
        let global_addr = &mut global_counter as *mut u32 as usize;
        let sentinel = 0x1000_usize;
        let mut state = NiShaderState::new();
        state.vtable = 0xdead;
        state.name_value_0x08 = sentinel as *mut u8;
        destroy_ni_shader(
            &mut state,
            &NiShaderTableWords {
                own_vtable: 0xe24eac,
            },
            sentinel,
            &mut global_counter,
            recording_decrement,
        );
        assert_eq!(NI_SHADER_TABLE_WORD, 0xe24eac);
        // Only the inlined base decrement ran; the final table
        // word is the base class word.
        assert_eq!(events(), vec![format!("dec:{}", global_addr)]);
        assert_eq!(global_counter, 4);
        assert_eq!(state.vtable, 0xdb7764);
        assert_eq!(state.name_value_0x08 as usize, sentinel);
    }

    #[test]
    fn shader_live_name_decrements_header_before_base() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        // Fake fixed-string block: the count word sits at the
        // very start of the block and the data pointer is
        // eight bytes in, so the count word is eight bytes
        // before the data. The word four bytes before the
        // data is a guard: the release must not touch it.
        let mut block = [0_u32; 4];
        let base = block.as_mut_ptr() as *mut u8;
        let data = unsafe { base.add(8) };
        set_string_count(base, 9);
        set_ref_count(base, 0x5555);
        let mut global_counter: u32 = 2;
        let global_addr = &mut global_counter as *mut u32 as usize;
        let mut state = NiShaderState::new();
        state.name_value_0x08 = data;
        destroy_ni_shader(
            &mut state,
            &NiShaderTableWords {
                own_vtable: 0xe24eac,
            },
            0x1000,
            &mut global_counter,
            recording_decrement,
        );
        assert_eq!(
            events(),
            vec![
                format!("dec:{}", string_count_addr(base)),
                format!("dec:{}", global_addr),
            ]
        );
        assert_eq!(string_count(base), 8);
        // The guard word four bytes before the data is not the
        // count word: it keeps its value.
        assert_eq!(ref_count(base), 0x5555);
        assert_eq!(global_counter, 1);
        assert_eq!(state.vtable, 0xdb7764);
        assert_eq!(state.name_value_0x08, data);
    }

    // --- NiFloatController ---

    fn float_hooks() -> NiFloatControllerTeardownHooks {
        NiFloatControllerTeardownHooks {
            decrement: recording_decrement,
            deleting_call: recording_deleting_call,
            base_destroy: recording_base,
        }
    }

    #[test]
    fn float_controller_releases_to_zero_zeroes_slot_and_tail_calls_base() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut block = [0_u32; 4];
        let object = block.as_mut_ptr() as *mut u8;
        set_ref_count(object, 1);
        let mut state = NiFloatControllerState::new();
        state.vtable = 0xdead;
        state.refcount_ptr_0x38 = object;
        let state_ptr = &mut state as *mut NiFloatControllerState as usize;
        destroy_ni_float_controller(
            &mut state,
            &NiFloatControllerTableWords {
                own_vtable: 0xe2efe4,
            },
            &float_hooks(),
        );
        assert_eq!(NI_FLOAT_CONTROLLER_TABLE_WORD, 0xe2efe4);
        assert_eq!(state.vtable, 0xe2efe4);
        // One decrement only: the second checked release reads
        // the zeroed slot and never runs.
        assert_eq!(
            events(),
            vec![
                format!("dec:{}", ref_count_addr(object)),
                format!("deleting:{}", object as usize),
                format!("base:{}", state_ptr),
            ]
        );
        assert!(state.refcount_ptr_0x38.is_null());
    }

    #[test]
    fn float_controller_nonzero_count_skips_deleting_but_still_zeroes_slot() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut block = [0_u32; 4];
        let object = block.as_mut_ptr() as *mut u8;
        set_ref_count(object, 2);
        let mut state = NiFloatControllerState::new();
        state.refcount_ptr_0x38 = object;
        let state_ptr = &mut state as *mut NiFloatControllerState as usize;
        destroy_ni_float_controller(
            &mut state,
            &NiFloatControllerTableWords {
                own_vtable: 0xe2efe4,
            },
            &float_hooks(),
        );
        assert_eq!(
            events(),
            vec![
                format!("dec:{}", ref_count_addr(object)),
                format!("base:{}", state_ptr),
            ]
        );
        assert_eq!(ref_count(object), 1);
        // The zero store sits inside the non-null branch, so it
        // runs even when the deleting call does not.
        assert!(state.refcount_ptr_0x38.is_null());
    }

    #[test]
    fn float_controller_null_member_only_runs_base() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = NiFloatControllerState::new();
        let state_ptr = &mut state as *mut NiFloatControllerState as usize;
        destroy_ni_float_controller(
            &mut state,
            &NiFloatControllerTableWords {
                own_vtable: 0xe2efe4,
            },
            &float_hooks(),
        );
        assert_eq!(events(), vec![format!("base:{}", state_ptr)]);
        assert!(state.refcount_ptr_0x38.is_null());
    }

    // --- NiFile ---

    fn file_hooks() -> NiFileTeardownHooks {
        NiFileTeardownHooks {
            flush: recording_flush,
            close: recording_close,
            base_destroy: recording_base,
        }
    }

    #[test]
    fn file_good_with_handle_flushes_closes_frees_and_tail_calls_base() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut buffer_block = 0_u32;
        let mut handle_block = 0_u32;
        let mut state = NiFileState::new();
        state.vtable = 0xdead;
        state.buffer_0x20 = &mut buffer_block as *mut u32 as *mut u8;
        state.file_handle_0x24 = &mut handle_block as *mut u32 as *mut u8;
        state.good_flag_0x2c = 1;
        let buffer = state.buffer_0x20;
        let handle = state.file_handle_0x24;
        let state_ptr = &mut state as *mut NiFileState as usize;
        destroy_ni_file(
            &mut state,
            &NiFileTableWords {
                own_vtable: 0xe2c4e0,
            },
            &file_hooks(),
            recording_ni_free,
        );
        assert_eq!(NI_FILE_TABLE_WORD, 0xe2c4e0);
        assert_eq!(state.vtable, 0xe2c4e0);
        assert_eq!(
            events(),
            vec![
                format!("flush:{}", state_ptr),
                format!("close:{}", handle as usize),
                format!("ni_free:{}", buffer as usize),
                format!("base:{}", state_ptr),
            ]
        );
        // Neither slot is written.
        assert_eq!(state.buffer_0x20, buffer);
        assert_eq!(state.file_handle_0x24, handle);
    }

    #[test]
    fn file_not_good_skips_flush_close_but_frees_buffer() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut buffer_block = 0_u32;
        let mut handle_block = 0_u32;
        let mut state = NiFileState::new();
        state.buffer_0x20 = &mut buffer_block as *mut u32 as *mut u8;
        state.file_handle_0x24 = &mut handle_block as *mut u32 as *mut u8;
        state.good_flag_0x2c = 0;
        let buffer = state.buffer_0x20;
        let state_ptr = &mut state as *mut NiFileState as usize;
        destroy_ni_file(
            &mut state,
            &NiFileTableWords {
                own_vtable: 0xe2c4e0,
            },
            &file_hooks(),
            recording_ni_free,
        );
        assert_eq!(
            events(),
            vec![
                format!("ni_free:{}", buffer as usize),
                format!("base:{}", state_ptr),
            ]
        );
    }

    #[test]
    fn file_good_without_handle_skips_flush_close_but_still_frees() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = NiFileState::new();
        state.good_flag_0x2c = 1;
        // Handle and buffer both null: the flush/close gate
        // stays shut, and the free entry is still called, with
        // the null buffer — the call is unconditional.
        let state_ptr = &mut state as *mut NiFileState as usize;
        destroy_ni_file(
            &mut state,
            &NiFileTableWords {
                own_vtable: 0xe2c4e0,
            },
            &file_hooks(),
            recording_ni_free,
        );
        assert_eq!(
            events(),
            vec!["ni_free:0".to_string(), format!("base:{}", state_ptr)]
        );
    }

    // --- BSCullingProcess ---

    fn culling_hooks() -> BsCullingProcessTeardownHooks {
        BsCullingProcessTeardownHooks {
            decrement: recording_decrement,
            deleting_call: recording_deleting_call,
            base_destroy: recording_base,
        }
    }

    #[test]
    fn culling_process_releases_to_zero_and_keeps_slot_value() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut block = [0_u32; 4];
        let object = block.as_mut_ptr() as *mut u8;
        set_ref_count(object, 1);
        let mut state = BsCullingProcessState::new();
        state.vtable = 0xdead;
        state.refcount_ptr_0xc4 = object;
        let state_ptr = &mut state as *mut BsCullingProcessState as usize;
        destroy_bs_culling_process(
            &mut state,
            &BsCullingProcessTableWords {
                own_vtable: 0xdbe7e4,
            },
            &culling_hooks(),
        );
        assert_eq!(BS_CULLING_PROCESS_TABLE_WORD, 0xdbe7e4);
        assert_eq!(
            events(),
            vec![
                format!("dec:{}", ref_count_addr(object)),
                format!("deleting:{}", object as usize),
                format!("base:{}", state_ptr),
            ]
        );
        // This body stores no zero after the release.
        assert_eq!(state.refcount_ptr_0xc4, object);
    }

    #[test]
    fn culling_process_nonzero_count_skips_deleting_call() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut block = [0_u32; 4];
        let object = block.as_mut_ptr() as *mut u8;
        set_ref_count(object, 3);
        let mut state = BsCullingProcessState::new();
        state.refcount_ptr_0xc4 = object;
        let state_ptr = &mut state as *mut BsCullingProcessState as usize;
        destroy_bs_culling_process(
            &mut state,
            &BsCullingProcessTableWords {
                own_vtable: 0xdbe7e4,
            },
            &culling_hooks(),
        );
        assert_eq!(
            events(),
            vec![
                format!("dec:{}", ref_count_addr(object)),
                format!("base:{}", state_ptr),
            ]
        );
        assert_eq!(ref_count(object), 2);
    }

    #[test]
    fn culling_process_null_member_only_calls_base() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = BsCullingProcessState::new();
        let state_ptr = &mut state as *mut BsCullingProcessState as usize;
        destroy_bs_culling_process(
            &mut state,
            &BsCullingProcessTableWords {
                own_vtable: 0xdbe7e4,
            },
            &culling_hooks(),
        );
        assert_eq!(events(), vec![format!("base:{}", state_ptr)]);
    }

    // --- NiOBBNode ---

    #[test]
    fn obb_node_deletes_primary_then_secondary() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut primary_block = 0_u32;
        let mut secondary_block = 0_u32;
        let mut state = NiObbNodeState::new();
        state.vtable = 0xdead;
        state.primary_child_0x80 = &mut primary_block as *mut u32 as *mut u8;
        state.secondary_child_0x84 = &mut secondary_block as *mut u32 as *mut u8;
        let primary = state.primary_child_0x80;
        let secondary = state.secondary_child_0x84;
        destroy_ni_obb_node(
            &mut state,
            &NiObbNodeTableWords {
                own_vtable: 0xe20734,
            },
            recording_child_deleting,
        );
        assert_eq!(NI_OBB_NODE_TABLE_WORD, 0xe20734);
        assert_eq!(state.vtable, 0xe20734);
        assert_eq!(
            events(),
            vec![
                format!("child_delete:{}", primary as usize),
                format!("child_delete:{}", secondary as usize),
            ]
        );
    }

    #[test]
    fn obb_node_null_primary_never_touches_secondary() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut secondary_block = 0_u32;
        let mut state = NiObbNodeState::new();
        state.secondary_child_0x84 = &mut secondary_block as *mut u32 as *mut u8;
        destroy_ni_obb_node(
            &mut state,
            &NiObbNodeTableWords {
                own_vtable: 0xe20734,
            },
            recording_child_deleting,
        );
        // The secondary delete lives inside the primary branch:
        // with a null primary nothing runs at all.
        assert_eq!(events(), Vec::<String>::new());
        assert_eq!(state.vtable, 0xe20734);
    }

    #[test]
    fn obb_node_primary_without_secondary_deletes_primary_only() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut primary_block = 0_u32;
        let mut state = NiObbNodeState::new();
        state.primary_child_0x80 = &mut primary_block as *mut u32 as *mut u8;
        let primary = state.primary_child_0x80;
        destroy_ni_obb_node(
            &mut state,
            &NiObbNodeTableWords {
                own_vtable: 0xe20734,
            },
            recording_child_deleting,
        );
        assert_eq!(
            events(),
            vec![format!("child_delete:{}", primary as usize)]
        );
    }

    // --- NiFlipController ---

    fn flip_hooks() -> NiFlipControllerTeardownHooks {
        NiFlipControllerTeardownHooks {
            member_reset: recording_member_reset,
            decrement: recording_decrement,
            deleting_call: recording_deleting_call,
            base_destroy: recording_base,
        }
    }

    fn flip_tables() -> NiFlipControllerTableWords {
        NiFlipControllerTableWords {
            own_vtable: 0xe2fdcc,
            sub_object_base_vtable: 0xdd8fb0,
        }
    }

    #[test]
    fn flip_controller_runs_full_trace_in_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut buffer_block = 0_u32;
        let mut sub_block = 0_u32;
        let mut block = [0_u32; 4];
        let object = block.as_mut_ptr() as *mut u8;
        set_ref_count(object, 1);
        let mut state = NiFlipControllerState::new();
        state.vtable = 0xdead;
        state.sub_object_vtable_0x38 = 0xbeef;
        state.buffer_0x50 = &mut buffer_block as *mut u32 as *mut u8;
        state.sub_object_ptr_0x3c = &mut sub_block as *mut u32 as *mut u8;
        state.refcount_ptr_0x34 = object;
        let buffer = state.buffer_0x50;
        let sub_object = state.sub_object_ptr_0x3c;
        let state_ptr = &mut state as *mut NiFlipControllerState as usize;
        destroy_ni_flip_controller(
            &mut state,
            &flip_tables(),
            &flip_hooks(),
            recording_ni_free,
        );
        assert_eq!(NI_FLIP_CONTROLLER_TABLE_WORD, 0xe2fdcc);
        assert_eq!(
            NI_FLIP_CONTROLLER_SUB_OBJECT_TABLE_WORD, 0xdd8fb0
        );
        assert_eq!(
            events(),
            vec![
                format!("ni_free:{}", buffer as usize),
                format!("member_reset:{}", sub_object as usize),
                format!("dec:{}", ref_count_addr(object)),
                format!("deleting:{}", object as usize),
                format!("base:{}", state_ptr),
            ]
        );
        assert!(state.buffer_0x50.is_null());
        assert_eq!(state.sub_object_vtable_0x38, 0xdd8fb0);
        assert_eq!(state.vtable, 0xe2fdcc);
    }

    #[test]
    fn flip_controller_null_buffer_still_frees_and_skips_null_ref() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut sub_block = 0_u32;
        let mut state = NiFlipControllerState::new();
        state.sub_object_ptr_0x3c = &mut sub_block as *mut u32 as *mut u8;
        let sub_object = state.sub_object_ptr_0x3c;
        let state_ptr = &mut state as *mut NiFlipControllerState as usize;
        destroy_ni_flip_controller(
            &mut state,
            &flip_tables(),
            &flip_hooks(),
            recording_ni_free,
        );
        // The free entry runs even with a null buffer; the
        // member reset still runs; the null reference member is
        // skipped by the checked release.
        assert_eq!(
            events(),
            vec![
                "ni_free:0".to_string(),
                format!("member_reset:{}", sub_object as usize),
                format!("base:{}", state_ptr),
            ]
        );
        assert!(state.buffer_0x50.is_null());
        assert_eq!(state.sub_object_vtable_0x38, 0xdd8fb0);
    }

    // --- NiExtraDataController ---

    fn extra_data_hooks() -> NiExtraDataControllerTeardownHooks {
        NiExtraDataControllerTeardownHooks {
            decrement: recording_decrement,
            deleting_call: recording_deleting_call,
            base_destroy: recording_base,
        }
    }

    #[test]
    fn extra_data_controller_releases_members_in_binary_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut block_3c = [0_u32; 4];
        let object_3c = block_3c.as_mut_ptr() as *mut u8;
        set_ref_count(object_3c, 2);
        let mut block_34 = [0_u32; 4];
        let object_34 = block_34.as_mut_ptr() as *mut u8;
        set_ref_count(object_34, 2);
        // Fake fixed-string block: count word at the block
        // start, data pointer eight bytes in; the word four
        // bytes before the data is a guard the release must
        // not touch.
        let mut string_block = [0_u32; 4];
        let string_base = string_block.as_mut_ptr() as *mut u8;
        let string_data = unsafe { string_base.add(8) };
        set_string_count(string_base, 5);
        set_ref_count(string_base, 0x3333);
        let mut state = NiExtraDataControllerState::new();
        state.vtable = 0xdead;
        state.refcount_ptr_0x3c = object_3c;
        state.name_value_0x38 = string_data;
        state.refcount_ptr_0x34 = object_34;
        let state_ptr = &mut state as *mut NiExtraDataControllerState as usize;
        destroy_ni_extra_data_controller(
            &mut state,
            &NiExtraDataControllerTableWords {
                own_vtable: 0xe313e4,
            },
            &extra_data_hooks(),
            0x1000,
        );
        assert_eq!(NI_EXTRA_DATA_CONTROLLER_TABLE_WORD, 0xe313e4);
        // Binary order: the 0x3c release, the string release,
        // then the 0x34 release.
        assert_eq!(
            events(),
            vec![
                format!("dec:{}", ref_count_addr(object_3c)),
                format!("dec:{}", string_count_addr(string_base)),
                format!("dec:{}", ref_count_addr(object_34)),
                format!("base:{}", state_ptr),
            ]
        );
        assert_eq!(string_count(string_base), 4);
        assert_eq!(ref_count(string_base), 0x3333);
        assert_eq!(state.vtable, 0xe313e4);
    }

    #[test]
    fn extra_data_controller_sentinel_name_skips_string_release() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut block_3c = [0_u32; 4];
        let object_3c = block_3c.as_mut_ptr() as *mut u8;
        set_ref_count(object_3c, 2);
        let mut block_34 = [0_u32; 4];
        let object_34 = block_34.as_mut_ptr() as *mut u8;
        set_ref_count(object_34, 2);
        let mut state = NiExtraDataControllerState::new();
        state.refcount_ptr_0x3c = object_3c;
        state.name_value_0x38 = 0x1000 as *mut u8;
        state.refcount_ptr_0x34 = object_34;
        let state_ptr = &mut state as *mut NiExtraDataControllerState as usize;
        destroy_ni_extra_data_controller(
            &mut state,
            &NiExtraDataControllerTableWords {
                own_vtable: 0xe313e4,
            },
            &extra_data_hooks(),
            0x1000,
        );
        assert_eq!(
            events(),
            vec![
                format!("dec:{}", ref_count_addr(object_3c)),
                format!("dec:{}", ref_count_addr(object_34)),
                format!("base:{}", state_ptr),
            ]
        );
    }

    #[test]
    fn extra_data_controller_empty_members_only_run_base() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = NiExtraDataControllerState::new();
        state.name_value_0x38 = 0x1000 as *mut u8;
        let state_ptr = &mut state as *mut NiExtraDataControllerState as usize;
        destroy_ni_extra_data_controller(
            &mut state,
            &NiExtraDataControllerTableWords {
                own_vtable: 0xe313e4,
            },
            &extra_data_hooks(),
            0x1000,
        );
        assert_eq!(events(), vec![format!("base:{}", state_ptr)]);
    }

    // --- NiMultiTargetTransformController ---

    fn multi_target_hooks() -> NiMultiTargetTransformControllerTeardownHooks {
        NiMultiTargetTransformControllerTeardownHooks {
            blends_scalar_deleting_call: recording_blends_call,
            base_destroy: recording_base,
        }
    }

    #[test]
    fn multi_target_nonzero_header_count_scalar_deletes_blends() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        // Fake blends block: header count word first, the
        // array pointer four bytes after it.
        let mut blends_block = [0_u32; 4];
        let header = blends_block.as_mut_ptr() as *mut u8;
        blends_block[0] = 3;
        assert_eq!(blends_block[0], 3);
        let blends = unsafe { header.add(4) };
        let mut targets_block = 0_u32;
        let mut state = NiMultiTargetTransformControllerState::new();
        state.vtable = 0xdead;
        state.blends_0x34 = blends;
        state.targets_0x38 = &mut targets_block as *mut u32 as *mut u8;
        let targets = state.targets_0x38;
        let state_ptr =
            &mut state as *mut NiMultiTargetTransformControllerState as usize;
        destroy_ni_multi_target_transform_controller(
            &mut state,
            &NiMultiTargetTransformControllerTableWords {
                own_vtable: 0xe2cebc,
            },
            &multi_target_hooks(),
            recording_ni_free,
            recording_manager_free,
        );
        assert_eq!(
            NI_MULTI_TARGET_TRANSFORM_CONTROLLER_TABLE_WORD, 0xe2cebc
        );
        assert_eq!(
            events(),
            vec![
                format!("blends_call:{}:3", blends as usize),
                format!("ni_free:{}", targets as usize),
                format!("base:{}", state_ptr),
            ]
        );
        assert_eq!(state.blends_0x34, blends);
    }

    #[test]
    fn multi_target_zero_header_count_manager_frees_header() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut blends_block = [0_u32; 4];
        let header = blends_block.as_mut_ptr() as *mut u8;
        blends_block[0] = 0;
        assert_eq!(blends_block[0], 0);
        let blends = unsafe { header.add(4) };
        let mut targets_block = 0_u32;
        let mut state = NiMultiTargetTransformControllerState::new();
        state.blends_0x34 = blends;
        state.targets_0x38 = &mut targets_block as *mut u32 as *mut u8;
        let targets = state.targets_0x38;
        let state_ptr =
            &mut state as *mut NiMultiTargetTransformControllerState as usize;
        destroy_ni_multi_target_transform_controller(
            &mut state,
            &NiMultiTargetTransformControllerTableWords {
                own_vtable: 0xe2cebc,
            },
            &multi_target_hooks(),
            recording_ni_free,
            recording_manager_free,
        );
        // The memory manager receives the header pointer (four
        // bytes before the array), not the array itself, and
        // the scalar deleting call never runs.
        assert_eq!(
            events(),
            vec![
                format!("manager_free:{}", header as usize),
                format!("ni_free:{}", targets as usize),
                format!("base:{}", state_ptr),
            ]
        );
    }

    #[test]
    fn multi_target_null_blends_only_frees_targets() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut targets_block = 0_u32;
        let mut state = NiMultiTargetTransformControllerState::new();
        state.targets_0x38 = &mut targets_block as *mut u32 as *mut u8;
        let targets = state.targets_0x38;
        let state_ptr =
            &mut state as *mut NiMultiTargetTransformControllerState as usize;
        destroy_ni_multi_target_transform_controller(
            &mut state,
            &NiMultiTargetTransformControllerTableWords {
                own_vtable: 0xe2cebc,
            },
            &multi_target_hooks(),
            recording_ni_free,
            recording_manager_free,
        );
        assert_eq!(
            events(),
            vec![
                format!("ni_free:{}", targets as usize),
                format!("base:{}", state_ptr),
            ]
        );
    }

    // --- NiMaterialLibrary ---

    fn material_hooks() -> NiMaterialLibraryTeardownHooks {
        NiMaterialLibraryTeardownHooks {
            member_teardown: recording_member_teardown,
            decrement: recording_decrement,
        }
    }

    #[test]
    fn material_library_teardown_then_string_release_then_base() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        // Fake fixed-string block: count word at the block
        // start, data pointer eight bytes in; the word four
        // bytes before the data is a guard the release must
        // not touch.
        let mut string_block = [0_u32; 4];
        let string_base = string_block.as_mut_ptr() as *mut u8;
        let string_data = unsafe { string_base.add(8) };
        set_string_count(string_base, 4);
        set_ref_count(string_base, 0x2222);
        let mut global_counter: u32 = 9;
        let global_addr = &mut global_counter as *mut u32 as usize;
        let mut state = NiMaterialLibraryState::new();
        state.vtable = 0xdead;
        state.name_value_0x08 = string_data;
        let state_ptr = &mut state as *mut NiMaterialLibraryState as usize;
        destroy_ni_material_library(
            &mut state,
            &NiMaterialLibraryTableWords {
                own_vtable: 0xe251cc,
            },
            &material_hooks(),
            0x1000,
            &mut global_counter,
        );
        assert_eq!(NI_MATERIAL_LIBRARY_TABLE_WORD, 0xe251cc);
        assert_eq!(
            events(),
            vec![
                format!("member_teardown:{}", state_ptr),
                format!("dec:{}", string_count_addr(string_base)),
                format!("dec:{}", global_addr),
            ]
        );
        assert_eq!(string_count(string_base), 3);
        assert_eq!(ref_count(string_base), 0x2222);
        assert_eq!(global_counter, 8);
        assert_eq!(state.vtable, 0xdb7764);
    }

    #[test]
    fn material_library_sentinel_name_skips_string_release() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut global_counter: u32 = 1;
        let global_addr = &mut global_counter as *mut u32 as usize;
        let mut state = NiMaterialLibraryState::new();
        state.name_value_0x08 = 0x1000 as *mut u8;
        let state_ptr = &mut state as *mut NiMaterialLibraryState as usize;
        destroy_ni_material_library(
            &mut state,
            &NiMaterialLibraryTableWords {
                own_vtable: 0xe251cc,
            },
            &material_hooks(),
            0x1000,
            &mut global_counter,
        );
        assert_eq!(
            events(),
            vec![
                format!("member_teardown:{}", state_ptr),
                format!("dec:{}", global_addr),
            ]
        );
        assert_eq!(state.vtable, 0xdb7764);
    }

    // --- BSWin32TaskletData ---

    fn tasklet_tables() -> BsWin32TaskletDataTableWords {
        BsWin32TaskletDataTableWords {
            own_vtable: 0xe01e3c,
            second_vtable: 0xe01e28,
        }
    }

    #[test]
    fn tasklet_data_with_task_object_zeroes_holder_first_word_and_task_slot() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut task_block = 0_u32;
        let mut held_block = 0_u32;
        let mut state = BsWin32TaskletDataState::new();
        state.vtable = 0xdead;
        state.task_object_0x08 = &mut task_block as *mut u32 as *mut u8;
        state.holder_0x10.vtable = 0xbeef;
        state.holder_0x10.held_object_0x10 = &mut held_block as *mut u32 as *mut u8;
        let held = state.holder_0x10.held_object_0x10;
        let holder_ptr = &mut state.holder_0x10 as *mut BsWin32TaskletHolderState as usize;
        destroy_bs_win32_tasklet_data(
            &mut state,
            &tasklet_tables(),
            recording_holder_teardown,
        );
        assert_eq!(BS_WIN32_TASKLET_DATA_TABLE_WORD, 0xe01e3c);
        assert_eq!(BS_WIN32_TASKLET_DATA_SECOND_TABLE_WORD, 0xe01e28);
        assert_eq!(
            events(),
            vec![format!("holder_teardown:{}", holder_ptr)]
        );
        // The unconditional zero lands on the word at holder
        // offset 0; the held-object slot at holder offset 0x10
        // is not written by this body.
        assert_eq!(state.holder_0x10.vtable, 0);
        assert_eq!(state.holder_0x10.held_object_0x10, held);
        assert!(state.task_object_0x08.is_null());
        assert_eq!(state.vtable, 0xe01e28);
    }

    #[test]
    fn tasklet_data_without_task_object_still_zeroes_holder_first_word() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut held_block = 0_u32;
        let mut state = BsWin32TaskletDataState::new();
        state.holder_0x10.vtable = 0xbeef;
        state.holder_0x10.held_object_0x10 = &mut held_block as *mut u32 as *mut u8;
        let held = state.holder_0x10.held_object_0x10;
        destroy_bs_win32_tasklet_data(
            &mut state,
            &tasklet_tables(),
            recording_holder_teardown,
        );
        // The zero at holder offset 0 is unconditional; the
        // held-object slot at holder offset 0x10 keeps its
        // value, the task slot simply stays null, and the
        // second table word is stored either way.
        assert_eq!(state.holder_0x10.vtable, 0);
        assert_eq!(state.holder_0x10.held_object_0x10, held);
        assert!(state.task_object_0x08.is_null());
        assert_eq!(state.vtable, 0xe01e28);
    }
}

/// Signature of the interlocked increment entry. It receives
/// the counter word and returns its value after the increment.
pub type InterlockedIncrementFn = fn(&mut u32) -> u32;

/// Runs the fixed-string retain on one loaded value: when the
/// value differs from the shared empty-string sentinel, the
/// count word of the header eight bytes before the string data
/// is incremented and the result discarded. The slot the value
/// came from is never written.
fn fixed_string_retain(
    value: *mut u8,
    empty_string_sentinel: usize,
    increment: InterlockedIncrementFn,
) {
    if value as usize == empty_string_sentinel {
        return;
    }
    // The caller guarantees the value points into a live
    // fixed-string block whose header count word sits eight
    // bytes before the data pointer.
    let count_word = unsafe { &mut *(value.sub(8) as *mut u32) };
    let _ = increment(count_word);
}

/// Signature of the base teardown the path interpolator body
/// tail-calls. The entry receives the owner object.
pub type PathInterpolatorBaseDestroyFn = fn(*mut u8);

/// The table words restored by the path interpolator teardown.
pub struct NiPathInterpolatorTableWords {
    /// The object's own table word, restored at offset 0 before
    /// any other effect.
    pub own_vtable: usize,
}

/// The caller-supplied hooks for the path interpolator
/// teardown.
pub struct NiPathInterpolatorTeardownHooks {
    /// The interlocked decrement entry used by the checked
    /// reference release.
    pub decrement: InterlockedDecrementFn,
    /// The deleting entry run on a released object when its
    /// count reaches zero.
    pub deleting_call: RefObjectDeletingCallFn,
    /// The base teardown, tail-run as the body's last step. It
    /// receives the owner object.
    pub base_destroy: PathInterpolatorBaseDestroyFn,
}

/// State of the path interpolator object. The object's extent
/// is 0x5c bytes. The destructor reads and writes only the two
/// reference-counted pointers at offsets 0x18 and 0x1c and reads
/// the owned buffer pointer at offset 0x20, besides the vtable
/// word.
#[repr(C)]
pub struct NiPathInterpolatorState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Base and member region (offsets 0x04..0x18); the
    /// destructor never touches it.
    pub reserved_0x04: [u8; 0x14],
    /// First reference-counted object pointer (offset 0x18). It
    /// is released by the checked release, then — only when it
    /// was non-null — the slot is stored back as zero.
    pub refcount_ptr_0x18: *mut u8,
    /// Second reference-counted object pointer (offset 0x1c),
    /// with the same release and conditional zero store.
    pub refcount_ptr_0x1c: *mut u8,
    /// Owned buffer pointer (offset 0x20), released through the
    /// plain free entry unconditionally. The slot is never
    /// written.
    pub buffer_0x20: *mut u8,
    /// Trailing region (offsets 0x24..0x5c); the destructor
    /// never touches it.
    pub reserved_0x24: [u8; 0x38],
}

impl NiPathInterpolatorState {
    /// An empty object: no table word and null member pointers.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 0x14],
            refcount_ptr_0x18: ptr::null_mut(),
            refcount_ptr_0x1c: ptr::null_mut(),
            buffer_0x20: ptr::null_mut(),
            reserved_0x24: [0; 0x38],
        }
    }
}

/// Own class table word of the path interpolator class.
pub const NI_PATH_INTERPOLATOR_TABLE_WORD: usize = 0xe2dc84;

/// Extent of the path interpolator class: the size its scalar
/// deleting wrapper releases under the deleting flag.
pub const NI_PATH_INTERPOLATOR_EXTENT: u32 = 0x5c;

/// Teardown for the path interpolator object. The steps run in
/// exactly this order:
///
/// 1. The own table word is restored at offset 0.
/// 2. The pointer at offset 0x18 receives the checked reference
///    release; only when it was non-null, zero is stored back
///    to offset 0x18.
/// 3. The pointer at offset 0x1c receives the checked reference
///    release; only when it was non-null, zero is stored back
///    to offset 0x1c.
/// 4. The buffer at offset 0x20 is released through the plain
///    free entry, unconditionally.
/// 5. The reloaded pointer at offset 0x1c receives the checked
///    reference release a second time (the member-destroy
///    position; after step 3 it is always null, so this release
///    never runs its body unless an earlier hook rewrote the
///    slot).
/// 6. The reloaded pointer at offset 0x18 receives the checked
///    reference release a second time, under the same rule.
/// 7. The base teardown tail-runs.
pub fn destroy_ni_path_interpolator(
    state: &mut NiPathInterpolatorState,
    tables: &NiPathInterpolatorTableWords,
    hooks: &NiPathInterpolatorTeardownHooks,
    ni_free: NiFreeFn,
) {
    state.vtable = tables.own_vtable;
    let first = state.refcount_ptr_0x18;
    checked_ref_release(first, hooks.decrement, hooks.deleting_call);
    if !first.is_null() {
        state.refcount_ptr_0x18 = ptr::null_mut();
    }
    let second = state.refcount_ptr_0x1c;
    checked_ref_release(second, hooks.decrement, hooks.deleting_call);
    if !second.is_null() {
        state.refcount_ptr_0x1c = ptr::null_mut();
    }
    ni_free(state.buffer_0x20);
    let second_again = state.refcount_ptr_0x1c;
    checked_ref_release(second_again, hooks.decrement, hooks.deleting_call);
    let first_again = state.refcount_ptr_0x18;
    checked_ref_release(first_again, hooks.decrement, hooks.deleting_call);
    (hooks.base_destroy)(state as *mut NiPathInterpolatorState as *mut u8);
}

/// The table words restored by the path controller teardown.
pub struct NiPathControllerTableWords {
    /// The object's own table word, restored at offset 0 before
    /// any other effect.
    pub own_vtable: usize,
}

/// The caller-supplied hooks for the path controller teardown.
pub struct NiPathControllerTeardownHooks {
    /// The interlocked decrement entry used by the checked
    /// reference release.
    pub decrement: InterlockedDecrementFn,
    /// The deleting entry run on a released object when its
    /// count reaches zero.
    pub deleting_call: RefObjectDeletingCallFn,
    /// The time controller base teardown, tail-run as the
    /// body's last step. It receives the owner object.
    pub base_destroy: ControllerBaseDestroyFn,
}

/// State of the path controller object. The object's extent is
/// 0x64 bytes. The destructor reads and writes only the two
/// reference-counted pointers at offsets 0x40 and 0x44 and
/// reads the owned buffer pointer at offset 0x48, besides the
/// vtable word.
#[repr(C)]
pub struct NiPathControllerState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Base and member region (offsets 0x04..0x40); the
    /// destructor never touches it.
    pub reserved_0x04: [u8; 0x3c],
    /// First reference-counted object pointer (offset 0x40). It
    /// is released by the checked release, then — only when it
    /// was non-null — the slot is stored back as zero.
    pub refcount_ptr_0x40: *mut u8,
    /// Second reference-counted object pointer (offset 0x44),
    /// with the same release and conditional zero store.
    pub refcount_ptr_0x44: *mut u8,
    /// Owned buffer pointer (offset 0x48), released through the
    /// plain free entry unconditionally. The slot is never
    /// written.
    pub buffer_0x48: *mut u8,
    /// Trailing region (offsets 0x4c..0x64); the destructor
    /// never touches it.
    pub reserved_0x4c: [u8; 0x18],
}

impl NiPathControllerState {
    /// An empty object: no table word and null member pointers.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 0x3c],
            refcount_ptr_0x40: ptr::null_mut(),
            refcount_ptr_0x44: ptr::null_mut(),
            buffer_0x48: ptr::null_mut(),
            reserved_0x4c: [0; 0x18],
        }
    }
}

/// Own class table word of the path controller class.
pub const NI_PATH_CONTROLLER_TABLE_WORD: usize = 0xe2f3a4;

/// Extent of the path controller class: the size its scalar
/// deleting wrapper releases under the deleting flag.
pub const NI_PATH_CONTROLLER_EXTENT: u32 = 0x64;

/// Teardown for the path controller object. The steps run in
/// exactly this order:
///
/// 1. The own table word is restored at offset 0.
/// 2. The pointer at offset 0x40 receives the checked reference
///    release; only when it was non-null, zero is stored back
///    to offset 0x40.
/// 3. The pointer at offset 0x44 receives the checked reference
///    release; only when it was non-null, zero is stored back
///    to offset 0x44.
/// 4. The buffer at offset 0x48 is released through the plain
///    free entry, unconditionally.
/// 5. The reloaded pointer at offset 0x44 receives the checked
///    reference release a second time (the member-destroy
///    position; after step 3 it is always null, so this release
///    never runs its body unless an earlier hook rewrote the
///    slot).
/// 6. The reloaded pointer at offset 0x40 receives the checked
///    reference release a second time, under the same rule.
/// 7. The time controller base teardown tail-runs.
pub fn destroy_ni_path_controller(
    state: &mut NiPathControllerState,
    tables: &NiPathControllerTableWords,
    hooks: &NiPathControllerTeardownHooks,
    ni_free: NiFreeFn,
) {
    state.vtable = tables.own_vtable;
    let first = state.refcount_ptr_0x40;
    checked_ref_release(first, hooks.decrement, hooks.deleting_call);
    if !first.is_null() {
        state.refcount_ptr_0x40 = ptr::null_mut();
    }
    let second = state.refcount_ptr_0x44;
    checked_ref_release(second, hooks.decrement, hooks.deleting_call);
    if !second.is_null() {
        state.refcount_ptr_0x44 = ptr::null_mut();
    }
    ni_free(state.buffer_0x48);
    let second_again = state.refcount_ptr_0x44;
    checked_ref_release(second_again, hooks.decrement, hooks.deleting_call);
    let first_again = state.refcount_ptr_0x40;
    checked_ref_release(first_again, hooks.decrement, hooks.deleting_call);
    (hooks.base_destroy)(state as *mut NiPathControllerState as *mut u8);
}

/// Signature of the base teardown the look-at interpolator
/// body tail-calls. The entry receives the owner object.
pub type LookAtInterpolatorBaseDestroyFn = fn(*mut u8);

/// The table words restored by the look-at interpolator
/// teardown.
pub struct NiLookAtInterpolatorTableWords {
    /// The object's own table word, restored at offset 0 before
    /// any other effect.
    pub own_vtable: usize,
}

/// The caller-supplied hooks for the look-at interpolator
/// teardown.
pub struct NiLookAtInterpolatorTeardownHooks {
    /// The interlocked decrement entry used by the checked
    /// reference release and the fixed-string release.
    pub decrement: InterlockedDecrementFn,
    /// The interlocked increment entry used by the fixed-string
    /// retain in the assignment step.
    pub increment: InterlockedIncrementFn,
    /// The deleting entry run on a released object when its
    /// count reaches zero.
    pub deleting_call: RefObjectDeletingCallFn,
    /// The base teardown, tail-run as the body's last step. It
    /// receives the owner object.
    pub base_destroy: LookAtInterpolatorBaseDestroyFn,
}

/// State of the look-at interpolator object. The object's
/// extent is 0x44 bytes. The destructor reads and writes only
/// the fixed-string member at offset 0x14 and reads the three
/// reference-counted pointers at offsets 0x38, 0x3c and 0x40,
/// besides the vtable word.
#[repr(C)]
pub struct NiLookAtInterpolatorState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Base and member region (offsets 0x04..0x14); the
    /// destructor never touches it.
    pub reserved_0x04: [u8; 0x10],
    /// Fixed-string data pointer (offset 0x14). The assignment
    /// step stores the shared global string value here when it
    /// differs; the final step releases the stored value.
    pub name_value_0x14: *mut u8,
    /// Member region (offsets 0x18..0x38); the destructor never
    /// touches it.
    pub reserved_0x18: [u8; 0x20],
    /// Reference-counted object pointer at offset 0x38,
    /// released last of the three. The slot is never written.
    pub refcount_ptr_0x38: *mut u8,
    /// Reference-counted object pointer at offset 0x3c,
    /// released second of the three. The slot is never written.
    pub refcount_ptr_0x3c: *mut u8,
    /// Reference-counted object pointer at offset 0x40,
    /// released first of the three. The slot is never written.
    pub refcount_ptr_0x40: *mut u8,
}

impl NiLookAtInterpolatorState {
    /// An empty object: no table word and null member pointers.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 0x10],
            name_value_0x14: ptr::null_mut(),
            reserved_0x18: [0; 0x20],
            refcount_ptr_0x38: ptr::null_mut(),
            refcount_ptr_0x3c: ptr::null_mut(),
            refcount_ptr_0x40: ptr::null_mut(),
        }
    }
}

/// Own class table word of the look-at interpolator class.
pub const NI_LOOK_AT_INTERPOLATOR_TABLE_WORD: usize = 0xe2f574;

/// Extent of the look-at interpolator class: the size its
/// scalar deleting wrapper releases under the deleting flag.
pub const NI_LOOK_AT_INTERPOLATOR_EXTENT: u32 = 0x44;

/// Teardown for the look-at interpolator object. The steps run
/// in exactly this order:
///
/// 1. The own table word is restored at offset 0.
/// 2. The fixed-string member at offset 0x14 is assigned the
///    shared global string value: when the current value
///    differs from the global value, the global value is
///    retained (unless it is the empty-string sentinel), the
///    current value is released (unless it is the sentinel),
///    and the global value is stored at offset 0x14. When the
///    two values are already equal, nothing in this step runs.
/// 3. The three reference-counted pointers receive the checked
///    reference release in descending offset order: 0x40, then
///    0x3c, then 0x38. No slot is written.
/// 4. The fixed-string member at offset 0x14 is released: when
///    its value differs from the empty-string sentinel, the
///    header count word is decremented and the result
///    discarded. The slot is never written.
/// 5. The base teardown tail-runs.
pub fn destroy_ni_look_at_interpolator(
    state: &mut NiLookAtInterpolatorState,
    tables: &NiLookAtInterpolatorTableWords,
    hooks: &NiLookAtInterpolatorTeardownHooks,
    global_string_value: *mut u8,
    empty_string_sentinel: usize,
) {
    state.vtable = tables.own_vtable;
    let current = state.name_value_0x14;
    if current != global_string_value {
        fixed_string_retain(global_string_value, empty_string_sentinel, hooks.increment);
        fixed_string_release(current, empty_string_sentinel, hooks.decrement);
        state.name_value_0x14 = global_string_value;
    }
    checked_ref_release(state.refcount_ptr_0x40, hooks.decrement, hooks.deleting_call);
    checked_ref_release(state.refcount_ptr_0x3c, hooks.decrement, hooks.deleting_call);
    checked_ref_release(state.refcount_ptr_0x38, hooks.decrement, hooks.deleting_call);
    fixed_string_release(state.name_value_0x14, empty_string_sentinel, hooks.decrement);
    (hooks.base_destroy)(state as *mut NiLookAtInterpolatorState as *mut u8);
}

/// Signature of the base teardown the mesh particle data body
/// tail-calls. The entry receives the owner object.
pub type MeshPSysDataBaseDestroyFn = fn(*mut u8);

/// The table words restored by the mesh particle data
/// teardown.
pub struct NiMeshPSysDataTableWords {
    /// The object's own table word, restored at offset 0 before
    /// any other effect.
    pub own_vtable: usize,
    /// The sub-object table word stored at offset 0x88 after
    /// the element walk, before the array free runs.
    pub sub_vtable_0x88: usize,
}

/// The caller-supplied hooks for the mesh particle data
/// teardown.
pub struct NiMeshPSysDataTeardownHooks {
    /// The interlocked decrement entry used by the checked
    /// reference release.
    pub decrement: InterlockedDecrementFn,
    /// The deleting entry run on a released object when its
    /// count reaches zero.
    pub deleting_call: RefObjectDeletingCallFn,
    /// The deleting entry run on each walked element; the
    /// body's deleting flag is fixed at one, so the entry
    /// receives only the element pointer.
    pub element_deleting_call: ChildDeletingCallFn,
    /// The base teardown, tail-run as the body's last step. It
    /// receives the owner object.
    pub base_destroy: MeshPSysDataBaseDestroyFn,
}

/// State of the mesh particle data object. The object's extent
/// is 0x98 bytes. The destructor reads and writes only the
/// element array pointer at offset 0x8c, the element count word
/// at offset 0x92, the live count word at offset 0x94, the
/// sub-object table word at offset 0x88 and the
/// reference-counted pointer at offset 0x7c, besides the vtable
/// word.
#[repr(C)]
pub struct NiMeshPSysDataState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Base and member region (offsets 0x04..0x7c); the
    /// destructor never touches it.
    pub reserved_0x04: [u8; 0x78],
    /// Reference-counted object pointer at offset 0x7c,
    /// released by the checked release after the array free.
    /// The slot is never written.
    pub refcount_ptr_0x7c: *mut u8,
    /// Member region (offsets 0x80..0x88); the destructor never
    /// touches it.
    pub reserved_0x80: [u8; 0x08],
    /// Sub-object table word (offset 0x88), restored after the
    /// element walk, before the array free runs.
    pub sub_table_0x88: usize,
    /// Element array pointer (offset 0x8c): an array of element
    /// pointers, walked from the last slot down. Released
    /// through the plain free entry after the walk,
    /// unconditionally; the slot is never written.
    pub elements_0x8c: *mut *mut u8,
    /// Bytes before the count word (offsets 0x90..0x92); the
    /// destructor never touches them.
    pub reserved_0x90: [u8; 2],
    /// Element count word (offset 0x92). The walk counts it
    /// down to zero, one per element taken.
    pub element_count_0x92: u16,
    /// Live element count word (offset 0x94). Decremented by
    /// one for each non-null element taken by the walk.
    pub live_count_0x94: u16,
    /// Trailing bytes (offsets 0x96..0x98); the destructor
    /// never touches them.
    pub reserved_0x96: [u8; 2],
}

impl NiMeshPSysDataState {
    /// An empty object: no table words, null member pointers
    /// and zero count words.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 0x78],
            refcount_ptr_0x7c: ptr::null_mut(),
            reserved_0x80: [0; 0x08],
            sub_table_0x88: 0,
            elements_0x8c: ptr::null_mut(),
            reserved_0x90: [0; 2],
            element_count_0x92: 0,
            live_count_0x94: 0,
            reserved_0x96: [0; 2],
        }
    }
}

/// Own class table word of the mesh particle data class.
pub const NI_MESH_PSYS_DATA_TABLE_WORD: usize = 0xe8f714;

/// Sub-object table word of the mesh particle data class,
/// stored at offset 0x88 during its teardown.
pub const NI_MESH_PSYS_DATA_SUB_TABLE_WORD: usize = 0xe8f700;

/// Extent of the mesh particle data class: the size its scalar
/// deleting wrapper releases under the deleting flag.
pub const NI_MESH_PSYS_DATA_EXTENT: u32 = 0x98;

/// Teardown for the mesh particle data object. The steps run
/// in exactly this order:
///
/// 1. The own table word is restored at offset 0.
/// 2. The remove-from-the-end walk runs while the element
///    count word at offset 0x92 is non-zero: the count is
///    decremented and stored back, the element at that index
///    is loaded from the array (whose pointer is re-read from
///    offset 0x8c on every pass) and its slot is stored back
///    as zero before anything else happens to the element;
///    then, only when the element was non-null, the live count
///    word at offset 0x94 is decremented by one and the
///    element's deleting entry runs.
/// 3. The sub-object table word is stored at offset 0x88.
/// 4. The array at offset 0x8c is released through the plain
///    free entry, unconditionally. Its slot is never written.
/// 5. The pointer at offset 0x7c receives the checked
///    reference release. Its slot is never written.
/// 6. The base teardown tail-runs.
pub fn destroy_ni_mesh_psys_data(
    state: &mut NiMeshPSysDataState,
    tables: &NiMeshPSysDataTableWords,
    hooks: &NiMeshPSysDataTeardownHooks,
    ni_free: NiFreeFn,
) {
    state.vtable = tables.own_vtable;
    while state.element_count_0x92 != 0 {
        let index = state.element_count_0x92 - 1;
        state.element_count_0x92 = index;
        // The caller guarantees the array holds at least the
        // counted number of element pointers. The array pointer
        // is re-read from its slot on every pass, exactly as
        // the original re-reads it.
        let array = state.elements_0x8c;
        let slot = unsafe { &mut *array.add(index as usize) };
        let element = *slot;
        *slot = ptr::null_mut();
        if !element.is_null() {
            state.live_count_0x94 = state.live_count_0x94.wrapping_sub(1);
            (hooks.element_deleting_call)(element);
        }
    }
    let array = state.elements_0x8c;
    state.sub_table_0x88 = tables.sub_vtable_0x88;
    ni_free(array as *mut u8);
    checked_ref_release(state.refcount_ptr_0x7c, hooks.decrement, hooks.deleting_call);
    (hooks.base_destroy)(state as *mut NiMeshPSysDataState as *mut u8);
}

/// Signature of the sequence map step entry. It receives the
/// map sub-object (at owner offset 0x1c) and a caller local it
/// fills with a second object pointer, and returns a pointer
/// to the map node's value slot.
pub type SequenceMapStepFn = fn(*mut u8, &mut *mut u8) -> *mut u8;

/// Signature of the sequence map teardown entry. It receives
/// the map sub-object (at owner offset 0x1c) and the value
/// stored at owner offset 0x20.
pub type SequenceMapTeardownFn = fn(*mut u8, *mut u8);

/// Signature of the base teardown the sequence body
/// tail-calls (the reference object teardown). The entry
/// receives the owner object.
pub type SequenceBaseDestroyFn = fn(*mut u8);

/// The table words restored by the sequence teardown.
pub struct NiSequenceTableWords {
    /// The object's own table word, restored at offset 0 before
    /// any other effect beyond the first buffer load.
    pub own_vtable: usize,
    /// The map sub-object table word stored at offset 0x1c
    /// before the map teardown runs.
    pub map_table_0x1c: usize,
    /// The base sub-object table word stored at offset 0x0c
    /// before the final array free runs.
    pub base_sub_table_0x0c: usize,
}

/// The caller-supplied hooks for the sequence teardown.
pub struct NiSequenceTeardownHooks {
    /// The interlocked decrement entry used by the checked
    /// reference release.
    pub decrement: InterlockedDecrementFn,
    /// The deleting entry run on a released object when its
    /// count reaches zero.
    pub deleting_call: RefObjectDeletingCallFn,
    /// The map step entry, run once per loop pass.
    pub map_step: SequenceMapStepFn,
    /// The map teardown entry, run after the loop and the final
    /// checked release.
    pub map_teardown: SequenceMapTeardownFn,
    /// The reference object base teardown, tail-run as the
    /// body's last step. It receives the owner object.
    pub base_destroy: SequenceBaseDestroyFn,
}

/// State of the sequence object. The object's extent is 0x34
/// bytes. The destructor touches only the fields named here,
/// besides the vtable word.
#[repr(C)]
pub struct NiSequenceState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Bytes before the raw buffer member (offsets 0x04..0x08);
    /// the destructor never touches them.
    pub reserved_0x04: [u8; 4],
    /// Raw buffer pointer (offset 0x08). It is loaded before
    /// the table word is restored and released through the
    /// plain free entry right after. The slot is never written.
    pub raw_buffer_0x08: *mut u8,
    /// Base sub-object table word (offset 0x0c), restored
    /// before the final array free runs.
    pub base_sub_table_0x0c: usize,
    /// Element array pointer (offset 0x10): an array of element
    /// pointers. Released through the plain free entry as the
    /// body's last member effect; the slot is never written.
    pub elements_0x10: *mut *mut u8,
    /// Bytes before the element count (offsets 0x14..0x16); the
    /// destructor never touches them.
    pub reserved_0x14: [u8; 2],
    /// Element count word (offset 0x16). Decremented by one on
    /// a loop pass whose index is the last counted index.
    pub element_count_0x16: u16,
    /// Live element count word (offset 0x18). Decremented by
    /// one for each non-null element the loop takes.
    pub live_count_0x18: u16,
    /// Bytes before the map sub-object (offsets 0x1a..0x1c);
    /// the destructor never touches them.
    pub reserved_0x1a: [u8; 2],
    /// Map sub-object table word (offset 0x1c). The map step
    /// and map teardown entries receive the address of this
    /// sub-object; the word is restored before the teardown
    /// runs.
    pub map_table_0x1c: usize,
    /// Map argument pointer (offset 0x20), passed to the map
    /// teardown entry. The slot is never written.
    pub map_arg_0x20: *mut u8,
    /// Bytes before the node count (offsets 0x24..0x26); the
    /// destructor never touches them.
    pub reserved_0x24: [u8; 2],
    /// Node count word (offset 0x26). The loop bound; re-read
    /// on every pass.
    pub node_count_0x26: u16,
    /// Bytes before the final member (offsets 0x28..0x2c); the
    /// destructor never touches them.
    pub reserved_0x28: [u8; 4],
    /// Reference-counted object pointer at offset 0x2c,
    /// released by the checked release after the loop. The slot
    /// is never written.
    pub refcount_ptr_0x2c: *mut u8,
}

impl NiSequenceState {
    /// An empty object: no table words, null member pointers
    /// and zero count words.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 4],
            raw_buffer_0x08: ptr::null_mut(),
            base_sub_table_0x0c: 0,
            elements_0x10: ptr::null_mut(),
            reserved_0x14: [0; 2],
            element_count_0x16: 0,
            live_count_0x18: 0,
            reserved_0x1a: [0; 2],
            map_table_0x1c: 0,
            map_arg_0x20: ptr::null_mut(),
            reserved_0x24: [0; 2],
            node_count_0x26: 0,
            reserved_0x28: [0; 4],
            refcount_ptr_0x2c: ptr::null_mut(),
        }
    }
}

/// Own class table word of the sequence class.
pub const NI_SEQUENCE_TABLE_WORD: usize = 0xe2eebc;

/// Map sub-object table word of the sequence class, stored at
/// offset 0x1c during its teardown.
pub const NI_SEQUENCE_MAP_TABLE_WORD: usize = 0xe2eeb4;

/// Base sub-object table word of the sequence class, stored at
/// offset 0x0c during its teardown.
pub const NI_SEQUENCE_BASE_SUB_TABLE_WORD: usize = 0xdc1014;

/// Extent of the sequence class: the size its scalar deleting
/// wrapper releases under the deleting flag.
pub const NI_SEQUENCE_EXTENT: u32 = 0x34;

/// Teardown for the sequence object. The steps run in exactly
/// this order:
///
/// 1. The raw buffer pointer at offset 0x08 is loaded, the own
///    table word is restored at offset 0, and the loaded buffer
///    is released through the plain free entry.
/// 2. The main loop runs with an index starting at zero, while
///    the index is below the node count word at offset 0x26,
///    which is re-read on every pass. Each pass:
///    a. The map step entry runs on the map sub-object at
///       offset 0x1c with a fresh null local; it returns the
///       node value slot.
///    b. When the value in that slot is non-null, it receives
///       the checked reference release and the slot is then
///       stored back as zero.
///    c. When the local the map step filled is non-null, it
///       receives the checked reference release. Nothing is
///       stored to the local.
///    d. The remove-at step: when the index is below the
///       element count word at offset 0x16, the element at that
///       index is loaded from the array at offset 0x10 and its
///       slot is stored back as zero before the null test;
///       when the element was non-null the live count word at
///       offset 0x18 is decremented by one; and when the index
///       equals the element count minus one (re-read at that
///       point), the element count is decremented by one. The
///       element — or zero, when the index was not below the
///       element count — is released through the plain free
///       entry. The free entry runs on every pass.
/// 3. The pointer at offset 0x2c receives the checked reference
///    release. Its slot is never written.
/// 4. The map sub-object table word is stored at offset 0x1c
///    and the map teardown entry runs on the sub-object with
///    the value stored at offset 0x20.
/// 5. The element array pointer at offset 0x10 is loaded, the
///    base sub-object table word is stored at offset 0x0c, and
///    the loaded array is released through the plain free
///    entry.
/// 6. The reference object base teardown tail-runs.
pub fn destroy_ni_sequence(
    state: &mut NiSequenceState,
    tables: &NiSequenceTableWords,
    hooks: &NiSequenceTeardownHooks,
    ni_free: NiFreeFn,
) {
    let raw_buffer = state.raw_buffer_0x08;
    state.vtable = tables.own_vtable;
    ni_free(raw_buffer);
    let owner = state as *mut NiSequenceState as *mut u8;
    let mut index: u32 = 0;
    while index < state.node_count_0x26 as u32 {
        let mut local: *mut u8 = ptr::null_mut();
        let node_slot = (hooks.map_step)(unsafe { owner.add(0x1c) }, &mut local);
        // The caller guarantees the map step returns a live
        // node value slot on every pass.
        let node_value = unsafe { *(node_slot as *const *mut u8) };
        if !node_value.is_null() {
            checked_ref_release(node_value, hooks.decrement, hooks.deleting_call);
            unsafe {
                *(node_slot as *mut *mut u8) = ptr::null_mut();
            }
        }
        if !local.is_null() {
            checked_ref_release(local, hooks.decrement, hooks.deleting_call);
        }
        let element = if index < state.element_count_0x16 as u32 {
            // The caller guarantees the array holds at least
            // the counted number of element pointers.
            let slot = unsafe { &mut *state.elements_0x10.add(index as usize) };
            let element = *slot;
            *slot = ptr::null_mut();
            if !element.is_null() {
                state.live_count_0x18 = state.live_count_0x18.wrapping_sub(1);
            }
            if index == state.element_count_0x16 as u32 - 1 {
                state.element_count_0x16 = state.element_count_0x16.wrapping_sub(1);
            }
            element
        } else {
            ptr::null_mut()
        };
        ni_free(element);
        index += 1;
    }
    checked_ref_release(state.refcount_ptr_0x2c, hooks.decrement, hooks.deleting_call);
    let map_arg = state.map_arg_0x20;
    state.map_table_0x1c = tables.map_table_0x1c;
    (hooks.map_teardown)(unsafe { owner.add(0x1c) }, map_arg);
    let array = state.elements_0x10;
    state.base_sub_table_0x0c = tables.base_sub_table_0x0c;
    ni_free(array as *mut u8);
    (hooks.base_destroy)(owner);
}

#[cfg(test)]
mod fam4_n3c_dtor_tests {
    use super::*;
    use std::sync::Mutex;

    /// Ordered event log shared by the recording entries below.
    /// Each entry names the effect and the value it carried.
    static EVENTS: Mutex<Vec<String>> = Mutex::new(Vec::new());
    /// Serialises these tests, which share the recording entries.
    static TEST_LOCK: Mutex<()> = Mutex::new(());
    /// Address of the path interpolator state under destroy,
    /// for the mutating free entry below.
    static PATH_INTERP_OWNER: Mutex<usize> = Mutex::new(0);
    /// Address of the path controller state under destroy, for
    /// the mutating free entry below.
    static PATH_CTRL_OWNER: Mutex<usize> = Mutex::new(0);
    /// Address of the mesh particle data state under destroy,
    /// for the recording and mutating entries below.
    static MESH_OWNER: Mutex<usize> = Mutex::new(0);
    /// Address of the sequence state under destroy, for the
    /// recording entries below.
    static SEQ_OWNER: Mutex<usize> = Mutex::new(0);
    /// Replacement pointers the mutating free entries install
    /// into the owner's two released slots.
    static REINSTALL_FIRST: Mutex<usize> = Mutex::new(0);
    static REINSTALL_SECOND: Mutex<usize> = Mutex::new(0);
    /// Replacement element array the mutating element entry
    /// installs into the mesh data owner's array slot.
    static SWAP_ARRAY: Mutex<usize> = Mutex::new(0);
    /// Script for the map step entry: one (node slot address,
    /// local value) pair per loop pass, consumed in order.
    static MAP_SCRIPT: Mutex<Vec<(usize, usize)>> = Mutex::new(Vec::new());

    fn reset_events() {
        EVENTS.lock().unwrap().clear();
    }

    fn events() -> Vec<String> {
        EVENTS.lock().unwrap().clone()
    }

    /// The recording interlocked decrement: logs the counter
    /// word's address, then performs the decrement and returns
    /// the new value, exactly as the entry does.
    fn recording_decrement(counter: &mut u32) -> u32 {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("dec:{}", counter as *mut u32 as usize));
        *counter = counter.wrapping_sub(1);
        *counter
    }

    /// The recording interlocked increment: logs the counter
    /// word's address, then performs the increment and returns
    /// the new value.
    fn recording_increment(counter: &mut u32) -> u32 {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("inc:{}", counter as *mut u32 as usize));
        *counter = counter.wrapping_add(1);
        *counter
    }

    fn recording_deleting_call(object: *mut u8) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("deleting:{}", object as usize));
    }

    fn recording_child_deleting(object: *mut u8) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("child_delete:{}", object as usize));
    }

    fn recording_base(owner: *mut u8) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("base:{}", owner as usize));
    }

    fn recording_ni_free(block: *mut u8) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("ni_free:{}", block as usize));
    }

    /// A free entry for the path interpolator dead-release pin:
    /// it records the call, then installs the registered
    /// replacement objects into the owner's two released slots,
    /// so the body's second, reloading releases have something
    /// to act on.
    fn interp_reinstalling_ni_free(block: *mut u8) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("ni_free:{}", block as usize));
        let owner = *PATH_INTERP_OWNER.lock().unwrap() as *mut NiPathInterpolatorState;
        let first = *REINSTALL_FIRST.lock().unwrap() as *mut u8;
        let second = *REINSTALL_SECOND.lock().unwrap() as *mut u8;
        unsafe {
            (*owner).refcount_ptr_0x18 = first;
            (*owner).refcount_ptr_0x1c = second;
        }
    }

    /// The same reinstalling free entry for the path
    /// controller.
    fn ctrl_reinstalling_ni_free(block: *mut u8) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("ni_free:{}", block as usize));
        let owner = *PATH_CTRL_OWNER.lock().unwrap() as *mut NiPathControllerState;
        let first = *REINSTALL_FIRST.lock().unwrap() as *mut u8;
        let second = *REINSTALL_SECOND.lock().unwrap() as *mut u8;
        unsafe {
            (*owner).refcount_ptr_0x40 = first;
            (*owner).refcount_ptr_0x44 = second;
        }
    }

    /// A free entry for the mesh particle data body: it
    /// records the sub-object table word the owner holds at
    /// call time, proving the word was stored before the array
    /// free ran.
    fn mesh_recording_ni_free(block: *mut u8) {
        let owner = *MESH_OWNER.lock().unwrap() as *mut NiMeshPSysDataState;
        let sub = unsafe { (*owner).sub_table_0x88 };
        EVENTS.lock().unwrap().push(format!(
            "ni_free:{}:sub={:x}",
            block as usize, sub
        ));
    }

    /// An element deleting entry for the mesh particle data
    /// body that also swaps the owner's array pointer to the
    /// registered replacement array, proving the walk re-reads
    /// the array slot on every pass.
    fn mesh_swapping_child_deleting(object: *mut u8) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("child_delete:{}", object as usize));
        let owner = *MESH_OWNER.lock().unwrap() as *mut NiMeshPSysDataState;
        let swap = *SWAP_ARRAY.lock().unwrap() as *mut *mut u8;
        if !swap.is_null() {
            unsafe {
                (*owner).elements_0x8c = swap;
            }
            *SWAP_ARRAY.lock().unwrap() = 0;
        }
    }

    /// A free entry for the sequence body: it records the base
    /// sub-object table word the owner holds at call time, so
    /// the final array free shows the word already stored while
    /// the earlier frees show the entry value.
    fn seq_recording_ni_free(block: *mut u8) {
        let owner = *SEQ_OWNER.lock().unwrap() as *mut NiSequenceState;
        let sub = unsafe { (*owner).base_sub_table_0x0c };
        EVENTS.lock().unwrap().push(format!(
            "ni_free:{}:sub0c={:x}",
            block as usize, sub
        ));
    }

    /// The scripted map step entry: consumes one script pair,
    /// stores its local value through the caller local and
    /// returns its node slot.
    fn recording_map_step(map: *mut u8, local: &mut *mut u8) -> *mut u8 {
        let (slot, value) = MAP_SCRIPT.lock().unwrap().remove(0);
        *local = value as *mut u8;
        EVENTS
            .lock()
            .unwrap()
            .push(format!("map_step:{}", map as usize));
        slot as *mut u8
    }

    /// A map step entry that additionally shrinks the owner's
    /// node count to one during the first pass, proving the
    /// loop re-reads the count word on every pass.
    fn shrinking_map_step(map: *mut u8, local: &mut *mut u8) -> *mut u8 {
        let node = recording_map_step(map, local);
        let owner = *SEQ_OWNER.lock().unwrap() as *mut NiSequenceState;
        unsafe {
            (*owner).node_count_0x26 = 1;
        }
        node
    }

    /// The recording map teardown entry: it also records the
    /// map sub-object table word at call time, proving the word
    /// was stored before the teardown ran.
    fn recording_map_teardown(map: *mut u8, arg: *mut u8) {
        let owner = *SEQ_OWNER.lock().unwrap() as *mut NiSequenceState;
        let table = unsafe { (*owner).map_table_0x1c };
        EVENTS.lock().unwrap().push(format!(
            "map_teardown:{}:{}:table={:x}",
            map as usize, arg as usize, table
        ));
    }

    /// A fake reference-counted object: a table word followed
    /// by the count word at byte offset 4, the layout the
    /// checked release works on.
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

    fn counted_ptr(object: &FakeCounted) -> *mut u8 {
        object as *const FakeCounted as *mut u8
    }

    fn count_addr(object: &FakeCounted) -> usize {
        counted_ptr(object) as usize + 4
    }

    /// A fake fixed-string block: the count word sits eight
    /// bytes before the data pointer the members carry.
    #[repr(C)]
    struct FakeStringBlock {
        ref_count: u32,
        reserved: u32,
    }

    fn string_block(count: u32) -> Box<FakeStringBlock> {
        Box::new(FakeStringBlock {
            ref_count: count,
            reserved: 0,
        })
    }

    fn string_value(block: &FakeStringBlock) -> *mut u8 {
        (block as *const FakeStringBlock as *mut u8).wrapping_add(8)
    }

    fn block_addr(block: &FakeStringBlock) -> usize {
        block as *const FakeStringBlock as usize
    }

    fn path_interp_tables() -> NiPathInterpolatorTableWords {
        NiPathInterpolatorTableWords {
            own_vtable: NI_PATH_INTERPOLATOR_TABLE_WORD,
        }
    }

    fn path_interp_hooks() -> NiPathInterpolatorTeardownHooks {
        NiPathInterpolatorTeardownHooks {
            decrement: recording_decrement,
            deleting_call: recording_deleting_call,
            base_destroy: recording_base,
        }
    }

    fn path_ctrl_tables() -> NiPathControllerTableWords {
        NiPathControllerTableWords {
            own_vtable: NI_PATH_CONTROLLER_TABLE_WORD,
        }
    }

    fn path_ctrl_hooks() -> NiPathControllerTeardownHooks {
        NiPathControllerTeardownHooks {
            decrement: recording_decrement,
            deleting_call: recording_deleting_call,
            base_destroy: recording_base,
        }
    }

    #[test]
    fn path_interp_releases_in_order_and_zeroes_live_slots() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let first = counted(2);
        let second = counted(2);
        let mut state = NiPathInterpolatorState::new();
        state.refcount_ptr_0x18 = counted_ptr(&first);
        state.refcount_ptr_0x1c = counted_ptr(&second);
        let buffer = 0x5000_usize as *mut u8;
        state.buffer_0x20 = buffer;
        let owner = &state as *const NiPathInterpolatorState as usize;
        destroy_ni_path_interpolator(
            &mut state,
            &path_interp_tables(),
            &path_interp_hooks(),
            recording_ni_free,
        );
        assert_eq!(
            events(),
            vec![
                format!("dec:{}", count_addr(&first)),
                format!("dec:{}", count_addr(&second)),
                format!("ni_free:{}", buffer as usize),
                format!("base:{}", owner),
            ]
        );
        assert!(state.refcount_ptr_0x18.is_null());
        assert!(state.refcount_ptr_0x1c.is_null());
        assert_eq!(state.buffer_0x20, buffer);
        assert_eq!(state.vtable, NI_PATH_INTERPOLATOR_TABLE_WORD);
        assert_eq!(first.ref_count, 1);
        assert_eq!(second.ref_count, 1);
    }

    #[test]
    fn path_interp_deleting_calls_run_when_counts_reach_zero() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let first = counted(1);
        let second = counted(1);
        let mut state = NiPathInterpolatorState::new();
        state.refcount_ptr_0x18 = counted_ptr(&first);
        state.refcount_ptr_0x1c = counted_ptr(&second);
        destroy_ni_path_interpolator(
            &mut state,
            &path_interp_tables(),
            &path_interp_hooks(),
            recording_ni_free,
        );
        assert_eq!(
            events(),
            vec![
                format!("dec:{}", count_addr(&first)),
                format!("deleting:{}", counted_ptr(&first) as usize),
                format!("dec:{}", count_addr(&second)),
                format!("deleting:{}", counted_ptr(&second) as usize),
                "ni_free:0".to_string(),
                format!(
                    "base:{}",
                    &state as *const NiPathInterpolatorState as usize
                ),
            ]
        );
    }

    #[test]
    fn path_interp_null_first_member_skips_its_release() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let second = counted(2);
        let mut state = NiPathInterpolatorState::new();
        state.refcount_ptr_0x1c = counted_ptr(&second);
        destroy_ni_path_interpolator(
            &mut state,
            &path_interp_tables(),
            &path_interp_hooks(),
            recording_ni_free,
        );
        // No decrement names the first member, the second is
        // released once and zeroed, and the dead releases add
        // nothing.
        assert_eq!(
            events(),
            vec![
                format!("dec:{}", count_addr(&second)),
                "ni_free:0".to_string(),
                format!(
                    "base:{}",
                    &state as *const NiPathInterpolatorState as usize
                ),
            ]
        );
        assert!(state.refcount_ptr_0x1c.is_null());
        assert_eq!(second.ref_count, 1);
    }

    #[test]
    fn path_interp_all_null_still_frees_buffer_and_runs_base() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = NiPathInterpolatorState::new();
        let buffer = 0x5100_usize as *mut u8;
        state.buffer_0x20 = buffer;
        destroy_ni_path_interpolator(
            &mut state,
            &path_interp_tables(),
            &path_interp_hooks(),
            recording_ni_free,
        );
        assert_eq!(
            events(),
            vec![
                format!("ni_free:{}", buffer as usize),
                format!(
                    "base:{}",
                    &state as *const NiPathInterpolatorState as usize
                ),
            ]
        );
        assert_eq!(state.vtable, NI_PATH_INTERPOLATOR_TABLE_WORD);
    }

    #[test]
    fn path_interp_dead_releases_act_on_slots_reinstalled_by_the_free() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let fresh_first = counted(1);
        let fresh_second = counted(1);
        *REINSTALL_FIRST.lock().unwrap() = counted_ptr(&fresh_first) as usize;
        *REINSTALL_SECOND.lock().unwrap() = counted_ptr(&fresh_second) as usize;
        let mut state = NiPathInterpolatorState::new();
        *PATH_INTERP_OWNER.lock().unwrap() =
            &mut state as *mut NiPathInterpolatorState as usize;
        destroy_ni_path_interpolator(
            &mut state,
            &path_interp_tables(),
            &path_interp_hooks(),
            interp_reinstalling_ni_free,
        );
        // The dead releases reload the slots: the second slot's
        // replacement is released first, then the first slot's,
        // each deleting at count zero. Neither slot is zeroed
        // by the dead releases.
        assert_eq!(
            events(),
            vec![
                "ni_free:0".to_string(),
                format!("dec:{}", count_addr(&fresh_second)),
                format!("deleting:{}", counted_ptr(&fresh_second) as usize),
                format!("dec:{}", count_addr(&fresh_first)),
                format!("deleting:{}", counted_ptr(&fresh_first) as usize),
                format!(
                    "base:{}",
                    &state as *const NiPathInterpolatorState as usize
                ),
            ]
        );
        assert_eq!(state.refcount_ptr_0x18, counted_ptr(&fresh_first));
        assert_eq!(state.refcount_ptr_0x1c, counted_ptr(&fresh_second));
    }

    #[test]
    fn path_ctrl_releases_in_order_and_zeroes_live_slots() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let first = counted(2);
        let second = counted(2);
        let mut state = NiPathControllerState::new();
        state.refcount_ptr_0x40 = counted_ptr(&first);
        state.refcount_ptr_0x44 = counted_ptr(&second);
        let buffer = 0x5200_usize as *mut u8;
        state.buffer_0x48 = buffer;
        let owner = &state as *const NiPathControllerState as usize;
        destroy_ni_path_controller(
            &mut state,
            &path_ctrl_tables(),
            &path_ctrl_hooks(),
            recording_ni_free,
        );
        assert_eq!(
            events(),
            vec![
                format!("dec:{}", count_addr(&first)),
                format!("dec:{}", count_addr(&second)),
                format!("ni_free:{}", buffer as usize),
                format!("base:{}", owner),
            ]
        );
        assert!(state.refcount_ptr_0x40.is_null());
        assert!(state.refcount_ptr_0x44.is_null());
        assert_eq!(state.vtable, NI_PATH_CONTROLLER_TABLE_WORD);
    }

    #[test]
    fn path_ctrl_deleting_calls_run_when_counts_reach_zero() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let first = counted(1);
        let second = counted(1);
        let mut state = NiPathControllerState::new();
        state.refcount_ptr_0x40 = counted_ptr(&first);
        state.refcount_ptr_0x44 = counted_ptr(&second);
        destroy_ni_path_controller(
            &mut state,
            &path_ctrl_tables(),
            &path_ctrl_hooks(),
            recording_ni_free,
        );
        assert_eq!(
            events(),
            vec![
                format!("dec:{}", count_addr(&first)),
                format!("deleting:{}", counted_ptr(&first) as usize),
                format!("dec:{}", count_addr(&second)),
                format!("deleting:{}", counted_ptr(&second) as usize),
                "ni_free:0".to_string(),
                format!("base:{}", &state as *const NiPathControllerState as usize),
            ]
        );
    }

    #[test]
    fn path_ctrl_null_second_member_skips_its_release() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let first = counted(2);
        let mut state = NiPathControllerState::new();
        state.refcount_ptr_0x40 = counted_ptr(&first);
        destroy_ni_path_controller(
            &mut state,
            &path_ctrl_tables(),
            &path_ctrl_hooks(),
            recording_ni_free,
        );
        assert_eq!(
            events(),
            vec![
                format!("dec:{}", count_addr(&first)),
                "ni_free:0".to_string(),
                format!("base:{}", &state as *const NiPathControllerState as usize),
            ]
        );
        assert!(state.refcount_ptr_0x40.is_null());
        assert_eq!(first.ref_count, 1);
    }

    #[test]
    fn path_ctrl_all_null_still_frees_buffer_and_runs_base() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = NiPathControllerState::new();
        let buffer = 0x5300_usize as *mut u8;
        state.buffer_0x48 = buffer;
        destroy_ni_path_controller(
            &mut state,
            &path_ctrl_tables(),
            &path_ctrl_hooks(),
            recording_ni_free,
        );
        assert_eq!(
            events(),
            vec![
                format!("ni_free:{}", buffer as usize),
                format!("base:{}", &state as *const NiPathControllerState as usize),
            ]
        );
        assert_eq!(state.vtable, NI_PATH_CONTROLLER_TABLE_WORD);
    }

    #[test]
    fn path_ctrl_dead_releases_act_on_slots_reinstalled_by_the_free() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let fresh_first = counted(1);
        let fresh_second = counted(1);
        *REINSTALL_FIRST.lock().unwrap() = counted_ptr(&fresh_first) as usize;
        *REINSTALL_SECOND.lock().unwrap() = counted_ptr(&fresh_second) as usize;
        let mut state = NiPathControllerState::new();
        *PATH_CTRL_OWNER.lock().unwrap() = &mut state as *mut NiPathControllerState as usize;
        destroy_ni_path_controller(
            &mut state,
            &path_ctrl_tables(),
            &path_ctrl_hooks(),
            ctrl_reinstalling_ni_free,
        );
        assert_eq!(
            events(),
            vec![
                "ni_free:0".to_string(),
                format!("dec:{}", count_addr(&fresh_second)),
                format!("deleting:{}", counted_ptr(&fresh_second) as usize),
                format!("dec:{}", count_addr(&fresh_first)),
                format!("deleting:{}", counted_ptr(&fresh_first) as usize),
                format!("base:{}", &state as *const NiPathControllerState as usize),
            ]
        );
        assert_eq!(state.refcount_ptr_0x40, counted_ptr(&fresh_first));
        assert_eq!(state.refcount_ptr_0x44, counted_ptr(&fresh_second));
    }

    fn look_at_tables() -> NiLookAtInterpolatorTableWords {
        NiLookAtInterpolatorTableWords {
            own_vtable: NI_LOOK_AT_INTERPOLATOR_TABLE_WORD,
        }
    }

    fn look_at_hooks() -> NiLookAtInterpolatorTeardownHooks {
        NiLookAtInterpolatorTeardownHooks {
            decrement: recording_decrement,
            increment: recording_increment,
            deleting_call: recording_deleting_call,
            base_destroy: recording_base,
        }
    }

    #[test]
    fn look_at_assign_retains_global_and_releases_current_first() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let current = string_block(5);
        let global = string_block(7);
        let sentinel = string_block(9);
        let high = counted(2);
        let mid = counted(2);
        let low = counted(2);
        let mut state = NiLookAtInterpolatorState::new();
        state.name_value_0x14 = string_value(&current);
        state.refcount_ptr_0x40 = counted_ptr(&high);
        state.refcount_ptr_0x3c = counted_ptr(&mid);
        state.refcount_ptr_0x38 = counted_ptr(&low);
        let owner = &state as *const NiLookAtInterpolatorState as usize;
        destroy_ni_look_at_interpolator(
            &mut state,
            &look_at_tables(),
            &look_at_hooks(),
            string_value(&global),
            block_addr(&sentinel),
        );
        // Assign first (retain global, release current), then
        // the three checked releases in descending offset order,
        // then the final release of the now-global value.
        assert_eq!(
            events(),
            vec![
                format!("inc:{}", block_addr(&global)),
                format!("dec:{}", block_addr(&current)),
                format!("dec:{}", count_addr(&high)),
                format!("dec:{}", count_addr(&mid)),
                format!("dec:{}", count_addr(&low)),
                format!("dec:{}", block_addr(&global)),
                format!("base:{}", owner),
            ]
        );
        assert_eq!(state.name_value_0x14, string_value(&global));
        assert_eq!(global.ref_count, 7);
        assert_eq!(current.ref_count, 4);
        assert_eq!(sentinel.ref_count, 9);
        assert_eq!(state.vtable, NI_LOOK_AT_INTERPOLATOR_TABLE_WORD);
    }

    #[test]
    fn look_at_assign_skipped_when_value_already_global() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let global = string_block(7);
        let sentinel = string_block(9);
        let mut state = NiLookAtInterpolatorState::new();
        state.name_value_0x14 = string_value(&global);
        destroy_ni_look_at_interpolator(
            &mut state,
            &look_at_tables(),
            &look_at_hooks(),
            string_value(&global),
            block_addr(&sentinel),
        );
        // No retain and no assign release; the only string
        // effect is the final release.
        assert_eq!(
            events(),
            vec![
                format!("dec:{}", block_addr(&global)),
                format!(
                    "base:{}",
                    &state as *const NiLookAtInterpolatorState as usize
                ),
            ]
        );
        assert_eq!(global.ref_count, 6);
    }

    #[test]
    fn look_at_assign_to_sentinel_skips_retain_and_final_release() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let current = string_block(5);
        let sentinel = string_block(9);
        let mut state = NiLookAtInterpolatorState::new();
        state.name_value_0x14 = string_value(&current);
        destroy_ni_look_at_interpolator(
            &mut state,
            &look_at_tables(),
            &look_at_hooks(),
            string_value(&sentinel),
            string_value(&sentinel) as usize,
        );
        // The global value is the sentinel value itself: the
        // retain is skipped, the current value is released and
        // replaced, and the final release is skipped because
        // the stored value is the sentinel.
        assert_eq!(
            events(),
            vec![
                format!("dec:{}", block_addr(&current)),
                format!(
                    "base:{}",
                    &state as *const NiLookAtInterpolatorState as usize
                ),
            ]
        );
        assert_eq!(state.name_value_0x14, string_value(&sentinel));
        assert_eq!(current.ref_count, 4);
        assert_eq!(sentinel.ref_count, 9);
    }

    #[test]
    fn look_at_assign_from_sentinel_skips_current_release() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let global = string_block(7);
        let sentinel = string_block(9);
        let mut state = NiLookAtInterpolatorState::new();
        // The current value is the sentinel data pointer; the
        // sentinel argument is that same pointer value.
        state.name_value_0x14 = string_value(&sentinel);
        destroy_ni_look_at_interpolator(
            &mut state,
            &look_at_tables(),
            &look_at_hooks(),
            string_value(&global),
            string_value(&sentinel) as usize,
        );
        assert_eq!(
            events(),
            vec![
                format!("inc:{}", block_addr(&global)),
                format!("dec:{}", block_addr(&global)),
                format!(
                    "base:{}",
                    &state as *const NiLookAtInterpolatorState as usize
                ),
            ]
        );
        assert_eq!(sentinel.ref_count, 9);
        assert_eq!(global.ref_count, 7);
        assert_eq!(state.name_value_0x14, string_value(&global));
    }

    #[test]
    fn look_at_checked_releases_delete_in_descending_offset_order() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let sentinel = string_block(9);
        let high = counted(1);
        let mid = counted(1);
        let low = counted(1);
        let mut state = NiLookAtInterpolatorState::new();
        state.name_value_0x14 = string_value(&sentinel);
        state.refcount_ptr_0x40 = counted_ptr(&high);
        state.refcount_ptr_0x3c = counted_ptr(&mid);
        state.refcount_ptr_0x38 = counted_ptr(&low);
        destroy_ni_look_at_interpolator(
            &mut state,
            &look_at_tables(),
            &look_at_hooks(),
            string_value(&sentinel),
            string_value(&sentinel) as usize,
        );
        assert_eq!(
            events(),
            vec![
                format!("dec:{}", count_addr(&high)),
                format!("deleting:{}", counted_ptr(&high) as usize),
                format!("dec:{}", count_addr(&mid)),
                format!("deleting:{}", counted_ptr(&mid) as usize),
                format!("dec:{}", count_addr(&low)),
                format!("deleting:{}", counted_ptr(&low) as usize),
                format!(
                    "base:{}",
                    &state as *const NiLookAtInterpolatorState as usize
                ),
            ]
        );
        // No member slot is ever written by this body.
        assert_eq!(state.refcount_ptr_0x40, counted_ptr(&high));
        assert_eq!(state.refcount_ptr_0x3c, counted_ptr(&mid));
        assert_eq!(state.refcount_ptr_0x38, counted_ptr(&low));
        assert_eq!(sentinel.ref_count, 9);
    }

    fn mesh_tables() -> NiMeshPSysDataTableWords {
        NiMeshPSysDataTableWords {
            own_vtable: NI_MESH_PSYS_DATA_TABLE_WORD,
            sub_vtable_0x88: NI_MESH_PSYS_DATA_SUB_TABLE_WORD,
        }
    }

    fn mesh_hooks() -> NiMeshPSysDataTeardownHooks {
        NiMeshPSysDataTeardownHooks {
            decrement: recording_decrement,
            deleting_call: recording_deleting_call,
            element_deleting_call: recording_child_deleting,
            base_destroy: recording_base,
        }
    }

    #[test]
    fn mesh_walk_deletes_from_the_end_and_counts_down() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let elems: Vec<*mut u8> = (0..3)
            .map(|i| (0x6000 + i * 0x10) as *mut u8)
            .collect();
        let mut array: Vec<*mut u8> = elems.clone();
        let array_ptr = array.as_mut_ptr();
        let tail = counted(2);
        let mut state = NiMeshPSysDataState::new();
        state.elements_0x8c = array_ptr;
        state.element_count_0x92 = 3;
        state.live_count_0x94 = 3;
        state.refcount_ptr_0x7c = counted_ptr(&tail);
        *MESH_OWNER.lock().unwrap() = &mut state as *mut NiMeshPSysDataState as usize;
        let owner = &state as *const NiMeshPSysDataState as usize;
        destroy_ni_mesh_psys_data(&mut state, &mesh_tables(), &mesh_hooks(), mesh_recording_ni_free);
        assert_eq!(
            events(),
            vec![
                format!("child_delete:{}", elems[2] as usize),
                format!("child_delete:{}", elems[1] as usize),
                format!("child_delete:{}", elems[0] as usize),
                format!("ni_free:{}:sub={:x}", array_ptr as usize, NI_MESH_PSYS_DATA_SUB_TABLE_WORD),
                format!("dec:{}", count_addr(&tail)),
                format!("base:{}", owner),
            ]
        );
        assert!(array.iter().all(|slot| slot.is_null()));
        assert_eq!(state.element_count_0x92, 0);
        assert_eq!(state.live_count_0x94, 0);
        assert_eq!(state.sub_table_0x88, NI_MESH_PSYS_DATA_SUB_TABLE_WORD);
        assert_eq!(state.vtable, NI_MESH_PSYS_DATA_TABLE_WORD);
        assert_eq!(tail.ref_count, 1);
    }

    #[test]
    fn mesh_zero_count_skips_walk_but_still_frees_array() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = NiMeshPSysDataState::new();
        let array_ptr = 0x6100_usize as *mut *mut u8;
        state.elements_0x8c = array_ptr;
        *MESH_OWNER.lock().unwrap() = &mut state as *mut NiMeshPSysDataState as usize;
        destroy_ni_mesh_psys_data(&mut state, &mesh_tables(), &mesh_hooks(), mesh_recording_ni_free);
        assert_eq!(
            events(),
            vec![
                format!("ni_free:{}:sub={:x}", array_ptr as usize, NI_MESH_PSYS_DATA_SUB_TABLE_WORD),
                format!("base:{}", &state as *const NiMeshPSysDataState as usize),
            ]
        );
        assert_eq!(state.sub_table_0x88, NI_MESH_PSYS_DATA_SUB_TABLE_WORD);
    }

    #[test]
    fn mesh_null_element_zeroes_slot_without_live_decrement() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let first = 0x6200_usize as *mut u8;
        let last = 0x6210_usize as *mut u8;
        let mut array: Vec<*mut u8> = vec![first, ptr::null_mut(), last];
        let array_ptr = array.as_mut_ptr();
        let mut state = NiMeshPSysDataState::new();
        state.elements_0x8c = array_ptr;
        state.element_count_0x92 = 3;
        state.live_count_0x94 = 2;
        *MESH_OWNER.lock().unwrap() = &mut state as *mut NiMeshPSysDataState as usize;
        destroy_ni_mesh_psys_data(&mut state, &mesh_tables(), &mesh_hooks(), mesh_recording_ni_free);
        assert_eq!(
            events(),
            vec![
                format!("child_delete:{}", last as usize),
                format!("child_delete:{}", first as usize),
                format!("ni_free:{}:sub={:x}", array_ptr as usize, NI_MESH_PSYS_DATA_SUB_TABLE_WORD),
                format!("base:{}", &state as *const NiMeshPSysDataState as usize),
            ]
        );
        assert!(array.iter().all(|slot| slot.is_null()));
        assert_eq!(state.live_count_0x94, 0);
        assert_eq!(state.element_count_0x92, 0);
    }

    #[test]
    fn mesh_checked_member_deletes_at_zero_after_array_free() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let tail = counted(1);
        let mut state = NiMeshPSysDataState::new();
        state.refcount_ptr_0x7c = counted_ptr(&tail);
        *MESH_OWNER.lock().unwrap() = &mut state as *mut NiMeshPSysDataState as usize;
        destroy_ni_mesh_psys_data(&mut state, &mesh_tables(), &mesh_hooks(), mesh_recording_ni_free);
        assert_eq!(
            events(),
            vec![
                format!("ni_free:0:sub={:x}", NI_MESH_PSYS_DATA_SUB_TABLE_WORD),
                format!("dec:{}", count_addr(&tail)),
                format!("deleting:{}", counted_ptr(&tail) as usize),
                format!("base:{}", &state as *const NiMeshPSysDataState as usize),
            ]
        );
        // The checked member's slot is never written.
        assert_eq!(state.refcount_ptr_0x7c, counted_ptr(&tail));
    }

    #[test]
    fn mesh_walk_rereads_array_pointer_on_every_pass() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let a_first = 0x6300_usize as *mut u8;
        let a_last = 0x6310_usize as *mut u8;
        let b_first = 0x6320_usize as *mut u8;
        let b_last = 0x6330_usize as *mut u8;
        let mut array_a: Vec<*mut u8> = vec![a_first, a_last];
        let mut array_b: Vec<*mut u8> = vec![b_first, b_last];
        let array_a_ptr = array_a.as_mut_ptr();
        let array_b_ptr = array_b.as_mut_ptr();
        *SWAP_ARRAY.lock().unwrap() = array_b_ptr as usize;
        let mut state = NiMeshPSysDataState::new();
        state.elements_0x8c = array_a_ptr;
        state.element_count_0x92 = 2;
        state.live_count_0x94 = 2;
        *MESH_OWNER.lock().unwrap() = &mut state as *mut NiMeshPSysDataState as usize;
        let mut hooks = mesh_hooks();
        hooks.element_deleting_call = mesh_swapping_child_deleting;
        destroy_ni_mesh_psys_data(&mut state, &mesh_tables(), &hooks, mesh_recording_ni_free);
        // The first pass takes A's last slot and the deleting
        // entry swaps the array pointer; the second pass takes
        // B's first slot, leaving A's first slot untouched.
        assert_eq!(
            events(),
            vec![
                format!("child_delete:{}", a_last as usize),
                format!("child_delete:{}", b_first as usize),
                format!("ni_free:{}:sub={:x}", array_b_ptr as usize, NI_MESH_PSYS_DATA_SUB_TABLE_WORD),
                format!("base:{}", &state as *const NiMeshPSysDataState as usize),
            ]
        );
        assert_eq!(array_a[0], a_first);
        assert!(array_a[1].is_null());
        assert!(array_b[0].is_null());
        assert_eq!(array_b[1], b_last);
        assert_eq!(state.live_count_0x94, 0);
    }

    fn seq_tables() -> NiSequenceTableWords {
        NiSequenceTableWords {
            own_vtable: NI_SEQUENCE_TABLE_WORD,
            map_table_0x1c: NI_SEQUENCE_MAP_TABLE_WORD,
            base_sub_table_0x0c: NI_SEQUENCE_BASE_SUB_TABLE_WORD,
        }
    }

    fn seq_hooks() -> NiSequenceTeardownHooks {
        NiSequenceTeardownHooks {
            decrement: recording_decrement,
            deleting_call: recording_deleting_call,
            map_step: recording_map_step,
            map_teardown: recording_map_teardown,
            base_destroy: recording_base,
        }
    }

    fn script_passes(passes: &[(usize, usize)]) {
        *MAP_SCRIPT.lock().unwrap() = passes.to_vec();
    }

    #[test]
    fn sequence_full_pass_orders_every_step() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let node_a = counted(2);
        let node_b = counted(1);
        let local_a = counted(2);
        let tail = counted(2);
        let mut cell_a: *mut u8 = counted_ptr(&node_a);
        let mut cell_b: *mut u8 = counted_ptr(&node_b);
        script_passes(&[
            (
                &mut cell_a as *mut *mut u8 as usize,
                counted_ptr(&local_a) as usize,
            ),
            (&mut cell_b as *mut *mut u8 as usize, 0),
        ]);
        let elem0 = 0x7000_usize as *mut u8;
        let elem1 = 0x7010_usize as *mut u8;
        let mut elements: Vec<*mut u8> = vec![elem0, elem1];
        let elements_ptr = elements.as_mut_ptr();
        let raw = 0x7020_usize as *mut u8;
        let map_arg = 0x7030_usize as *mut u8;
        let mut state = NiSequenceState::new();
        state.raw_buffer_0x08 = raw;
        state.base_sub_table_0x0c = 0x1111;
        state.elements_0x10 = elements_ptr;
        state.element_count_0x16 = 2;
        state.live_count_0x18 = 2;
        state.map_arg_0x20 = map_arg;
        state.node_count_0x26 = 2;
        state.refcount_ptr_0x2c = counted_ptr(&tail);
        *SEQ_OWNER.lock().unwrap() = &mut state as *mut NiSequenceState as usize;
        let owner = &state as *const NiSequenceState as usize;
        let map_addr = owner + 0x1c;
        destroy_ni_sequence(&mut state, &seq_tables(), &seq_hooks(), seq_recording_ni_free);
        assert_eq!(
            events(),
            vec![
                format!("ni_free:{}:sub0c={:x}", raw as usize, 0x1111),
                format!("map_step:{}", map_addr),
                format!("dec:{}", count_addr(&node_a)),
                format!("dec:{}", count_addr(&local_a)),
                format!("ni_free:{}:sub0c={:x}", elem0 as usize, 0x1111),
                format!("map_step:{}", map_addr),
                format!("dec:{}", count_addr(&node_b)),
                format!("deleting:{}", counted_ptr(&node_b) as usize),
                format!("ni_free:{}:sub0c={:x}", elem1 as usize, 0x1111),
                format!("dec:{}", count_addr(&tail)),
                format!(
                    "map_teardown:{}:{}:table={:x}",
                    map_addr, map_arg as usize, NI_SEQUENCE_MAP_TABLE_WORD
                ),
                format!(
                    "ni_free:{}:sub0c={:x}",
                    elements_ptr as usize, NI_SEQUENCE_BASE_SUB_TABLE_WORD
                ),
                format!("base:{}", owner),
            ]
        );
        assert!(cell_a.is_null());
        assert!(cell_b.is_null());
        assert!(elements.iter().all(|slot| slot.is_null()));
        assert_eq!(state.element_count_0x16, 1);
        assert_eq!(state.live_count_0x18, 0);
        assert_eq!(state.map_table_0x1c, NI_SEQUENCE_MAP_TABLE_WORD);
        assert_eq!(state.base_sub_table_0x0c, NI_SEQUENCE_BASE_SUB_TABLE_WORD);
        assert_eq!(state.vtable, NI_SEQUENCE_TABLE_WORD);
        assert_eq!(node_a.ref_count, 1);
        assert_eq!(local_a.ref_count, 1);
        assert_eq!(tail.ref_count, 1);
    }

    #[test]
    fn sequence_zero_node_count_still_runs_tail_steps() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        script_passes(&[]);
        let mut state = NiSequenceState::new();
        let array_ptr = 0x7100_usize as *mut *mut u8;
        state.elements_0x10 = array_ptr;
        *SEQ_OWNER.lock().unwrap() = &mut state as *mut NiSequenceState as usize;
        let owner = &state as *const NiSequenceState as usize;
        destroy_ni_sequence(&mut state, &seq_tables(), &seq_hooks(), seq_recording_ni_free);
        assert_eq!(
            events(),
            vec![
                "ni_free:0:sub0c=0".to_string(),
                format!(
                    "map_teardown:{}:0:table={:x}",
                    owner + 0x1c,
                    NI_SEQUENCE_MAP_TABLE_WORD
                ),
                format!(
                    "ni_free:{}:sub0c={:x}",
                    array_ptr as usize, NI_SEQUENCE_BASE_SUB_TABLE_WORD
                ),
                format!("base:{}", owner),
            ]
        );
    }

    #[test]
    fn sequence_remove_at_out_of_range_frees_zero() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut cell: *mut u8 = ptr::null_mut();
        script_passes(&[(&mut cell as *mut *mut u8 as usize, 0)]);
        let mut state = NiSequenceState::new();
        state.node_count_0x26 = 1;
        state.element_count_0x16 = 0;
        *SEQ_OWNER.lock().unwrap() = &mut state as *mut NiSequenceState as usize;
        let owner = &state as *const NiSequenceState as usize;
        destroy_ni_sequence(&mut state, &seq_tables(), &seq_hooks(), seq_recording_ni_free);
        assert_eq!(
            events(),
            vec![
                "ni_free:0:sub0c=0".to_string(),
                format!("map_step:{}", owner + 0x1c),
                "ni_free:0:sub0c=0".to_string(),
                format!(
                    "map_teardown:{}:0:table={:x}",
                    owner + 0x1c,
                    NI_SEQUENCE_MAP_TABLE_WORD
                ),
                "ni_free:0:sub0c=dc1014".to_string(),
                format!("base:{}", owner),
            ]
        );
    }

    #[test]
    fn sequence_node_value_and_local_both_delete_at_zero() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let node = counted(1);
        let local = counted(1);
        let mut cell: *mut u8 = counted_ptr(&node);
        script_passes(&[(
            &mut cell as *mut *mut u8 as usize,
            counted_ptr(&local) as usize,
        )]);
        let mut state = NiSequenceState::new();
        state.node_count_0x26 = 1;
        *SEQ_OWNER.lock().unwrap() = &mut state as *mut NiSequenceState as usize;
        let owner = &state as *const NiSequenceState as usize;
        destroy_ni_sequence(&mut state, &seq_tables(), &seq_hooks(), seq_recording_ni_free);
        assert_eq!(
            events(),
            vec![
                "ni_free:0:sub0c=0".to_string(),
                format!("map_step:{}", owner + 0x1c),
                format!("dec:{}", count_addr(&node)),
                format!("deleting:{}", counted_ptr(&node) as usize),
                format!("dec:{}", count_addr(&local)),
                format!("deleting:{}", counted_ptr(&local) as usize),
                "ni_free:0:sub0c=0".to_string(),
                format!(
                    "map_teardown:{}:0:table={:x}",
                    owner + 0x1c,
                    NI_SEQUENCE_MAP_TABLE_WORD
                ),
                "ni_free:0:sub0c=dc1014".to_string(),
                format!("base:{}", owner),
            ]
        );
        assert!(cell.is_null());
    }

    #[test]
    fn sequence_remove_at_null_element_and_last_index_rule() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut cell: *mut u8 = ptr::null_mut();
        script_passes(&[(&mut cell as *mut *mut u8 as usize, 0)]);
        let other0 = 0x7200_usize as *mut u8;
        let other1 = 0x7210_usize as *mut u8;
        let mut elements: Vec<*mut u8> = vec![ptr::null_mut(), other0, other1];
        let elements_ptr = elements.as_mut_ptr();
        let mut state = NiSequenceState::new();
        state.node_count_0x26 = 1;
        state.elements_0x10 = elements_ptr;
        state.element_count_0x16 = 3;
        state.live_count_0x18 = 5;
        *SEQ_OWNER.lock().unwrap() = &mut state as *mut NiSequenceState as usize;
        destroy_ni_sequence(&mut state, &seq_tables(), &seq_hooks(), seq_recording_ni_free);
        // Index 0 takes the null element: the slot is zeroed
        // (already null), the live count is untouched, the free
        // receives zero, and the element count is not the last
        // index, so it stays at three.
        assert!(events().contains(&"ni_free:0:sub0c=0".to_string()));
        assert_eq!(state.live_count_0x18, 5);
        assert_eq!(state.element_count_0x16, 3);
        assert_eq!(elements[1], other0);
        assert_eq!(elements[2], other1);
    }

    #[test]
    fn sequence_loop_rereads_node_count_on_every_pass() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut cell_a: *mut u8 = ptr::null_mut();
        let mut cell_b: *mut u8 = ptr::null_mut();
        script_passes(&[
            (&mut cell_a as *mut *mut u8 as usize, 0),
            (&mut cell_b as *mut *mut u8 as usize, 0),
        ]);
        let mut state = NiSequenceState::new();
        state.node_count_0x26 = 2;
        *SEQ_OWNER.lock().unwrap() = &mut state as *mut NiSequenceState as usize;
        let mut hooks = seq_hooks();
        hooks.map_step = shrinking_map_step;
        destroy_ni_sequence(&mut state, &seq_tables(), &hooks, seq_recording_ni_free);
        // The first pass shrinks the count to one, so the
        // second scripted pass never runs.
        assert_eq!(
            events()
                .iter()
                .filter(|event| event.starts_with("map_step"))
                .count(),
            1
        );
        assert_eq!(MAP_SCRIPT.lock().unwrap().len(), 1);
        assert_eq!(state.node_count_0x26, 1);
    }
}

// ---------------------------------------------------------------------------
// Slice N3-D (Ni side): screen geometry data + the distant LOD
// resource record.
//
// The screen geometry data body walks its entry array with a
// word-sized count that it re-reads on every pass, applying a
// bounds step that can grow the count, zeroing each slot before
// releasing the entry's three owned blocks and its string.
// The distant LOD resource record is a reference-object-derived
// record of extent 0x34 with no RTTI registration of its own:
// its two-word table (at 0xe8feec) holds only its scalar
// deleting wrapper and the shared second slot of the reference
// object table. Its body stores no own table word; it releases
// five reference-counted members in reverse declaration order
// and ends with the inlined reference-object base teardown.
// ---------------------------------------------------------------------------

/// Signature of the memory-manager free entry used by the
/// screen geometry data body. The entry receives the block to
/// release; the manager itself is implicit in the entry.
pub type NiManagerFreeFn = fn(*mut u8);

/// Signature of the entry string release entry of the screen
/// geometry data body. The entry receives the entry pointer;
/// the string manager it runs against is implicit in the
/// entry (in the original it is the manager word at 0x1090848,
/// called with a pointer to the entry value).
pub type NiEntryStringReleaseFn = fn(*mut u8);

/// Signature of the entries-array teardown entry. The entry
/// receives the entries member sub-object and the body's fixed
/// flag word 0.
pub type NiEntriesArrayTeardownFn = fn(*mut u8, u32);

/// Signature of the base teardown the screen geometry data
/// body tail-calls. The entry receives the owner object.
pub type NiScreenGeometryBaseDestroyFn = fn(*mut u8);

/// The table words restored by the screen geometry data
/// teardown.
pub struct NiScreenGeometryDataTableWords {
    /// The object's own table word, restored at offset 0 before
    /// any other effect.
    pub own_vtable: usize,
    /// The entries member's base table word, stored at offset
    /// 0x60 after the entries-array teardown entry runs.
    pub member_vtable: usize,
}

/// The caller-supplied hooks for the screen geometry data
/// teardown.
pub struct NiScreenGeometryDataTeardownHooks {
    /// The memory-manager free entry, run on each live entry's
    /// blocks at offsets 8, 0x0c and 0x10, in that order.
    pub manager_free: NiManagerFreeFn,
    /// The entry string release entry, run on each live entry
    /// after its three blocks are freed.
    pub entry_string_release: NiEntryStringReleaseFn,
    /// The entries-array teardown entry, run on the member at
    /// offset 0x60 with the flag word 0 after the entry walk.
    pub entries_teardown: NiEntriesArrayTeardownFn,
    /// The plain free entry, run on the entries array pointer
    /// after the member table word is stored.
    pub ni_free: NiFreeFn,
    /// The base teardown, tail-run as the body's last step. It
    /// receives the owner object.
    pub base_destroy: NiScreenGeometryBaseDestroyFn,
}

/// State of the screen geometry data object. The object's
/// extent is 0x70 bytes. The destructor touches only the
/// entries member at offset 0x60: its table word, the array
/// pointer at offset 0x64, the entry count word at offset 0x6a
/// and the live count word at offset 0x6c.
#[repr(C)]
pub struct NiScreenGeometryDataState {
    /// Table word (offset 0).
    pub vtable: usize,
    /// Base and member region (offsets 0x04..0x60); the
    /// destructor never touches it.
    pub reserved_0x04: [u8; 0x5c],
    /// Entries member table word (offset 0x60).
    pub member_vtable_0x60: usize,
    /// Entries array pointer (offset 0x64); walked by the
    /// entry count and released through the plain free entry
    /// at the end. The slot is never written by the walk.
    pub entries_0x64: *mut *mut u8,
    /// Unmodelled word (offset 0x68); the destructor never
    /// touches it.
    pub reserved_0x68: u16,
    /// Entry count word (offset 0x6a); re-read on every walk
    /// pass and grown by the bounds step when the index runs
    /// past it.
    pub entry_count_0x6a: u16,
    /// Live entry count word (offset 0x6c); decremented once
    /// per in-bounds non-null entry.
    pub live_count_0x6c: u16,
    /// Trailing word (offset 0x6e); the destructor never
    /// touches it.
    pub reserved_0x6e: u16,
}

impl NiScreenGeometryDataState {
    /// An empty object: no table words, a null entries array
    /// and zero count words.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 0x5c],
            member_vtable_0x60: 0,
            entries_0x64: ptr::null_mut(),
            reserved_0x68: 0,
            entry_count_0x6a: 0,
            live_count_0x6c: 0,
            reserved_0x6e: 0,
        }
    }
}

/// Own class table word of the screen geometry data class.
pub const NI_SCREEN_GEOMETRY_DATA_TABLE_WORD: usize = 0xe2539c;
/// Base table word of its entries member.
pub const NI_SCREEN_GEOMETRY_DATA_MEMBER_TABLE_WORD: usize = 0xe2537c;

/// Extent of the screen geometry data class: the size its
/// scalar deleting wrapper releases under the deleting flag.
pub const NI_SCREEN_GEOMETRY_DATA_EXTENT: u32 = 0x70;

/// Teardown for the screen geometry data object. The steps run
/// in exactly this order:
///
/// 1. The own table word is restored at offset 0.
/// 2. The entry walk: the index starts at zero and the count
///    word at offset 0x6a is re-read on every pass. Each pass
///    loads the entry at the index first, then applies the
///    bounds step: when the index has run to or past the
///    count, the count is grown to index + 1; otherwise, when
///    the loaded slot is non-null, the live count word at
///    offset 0x6c is decremented by one. The slot is then
///    stored back as zero unconditionally. When the entry is
///    non-null, its blocks at offsets 8, 0x0c and 0x10 are
///    released through the memory-manager free entry in that
///    order, and the entry string release entry runs on it.
/// 3. The entries-array teardown entry runs on the member at
///    offset 0x60 with the flag word 0.
/// 4. The member's base table word is stored at offset 0x60,
///    then the plain free entry releases the entries array
///    pointer loaded at offset 0x64.
/// 5. The base teardown tail-runs.
pub fn destroy_ni_screen_geometry_data(
    state: &mut NiScreenGeometryDataState,
    tables: &NiScreenGeometryDataTableWords,
    hooks: &NiScreenGeometryDataTeardownHooks,
) {
    state.vtable = tables.own_vtable;
    let mut index: u32 = 0;
    while index < state.entry_count_0x6a as u32 {
        let entries = state.entries_0x64;
        let entry = unsafe { *entries.add(index as usize) };
        if index >= state.entry_count_0x6a as u32 {
            state.entry_count_0x6a = (index + 1) as u16;
        } else if !entry.is_null() {
            state.live_count_0x6c = state.live_count_0x6c.wrapping_sub(1);
        }
        unsafe {
            *entries.add(index as usize) = ptr::null_mut();
        }
        if !entry.is_null() {
            // The caller guarantees the entry carries its three
            // owned blocks at byte offsets 8, 0x0c and 0x10.
            let block_0x08 = unsafe { ptr::read_unaligned(entry.add(8) as *const *mut u8) };
            let block_0x0c = unsafe { ptr::read_unaligned(entry.add(0x0c) as *const *mut u8) };
            let block_0x10 = unsafe { ptr::read_unaligned(entry.add(0x10) as *const *mut u8) };
            (hooks.manager_free)(block_0x08);
            (hooks.manager_free)(block_0x0c);
            (hooks.manager_free)(block_0x10);
            (hooks.entry_string_release)(entry);
        }
        index += 1;
    }
    let member = state as *mut NiScreenGeometryDataState as *mut u8;
    let member = unsafe { member.add(0x60) };
    (hooks.entries_teardown)(member, 0);
    let entries = state.entries_0x64;
    state.member_vtable_0x60 = tables.member_vtable;
    (hooks.ni_free)(entries as *mut u8);
    (hooks.base_destroy)(state as *mut NiScreenGeometryDataState as *mut u8);
}

/// The caller-supplied hooks for the distant LOD resource
/// record teardown.
pub struct DistantLodResourceTeardownHooks {
    /// The interlocked decrement entry used by the checked
    /// reference releases and by the inlined base teardown.
    pub decrement: InterlockedDecrementFn,
    /// The deleting entry run on a released member when its
    /// count reaches zero.
    pub deleting_call: RefObjectDeletingCallFn,
}

/// State of the distant LOD resource record. The record's
/// extent is 0x34 bytes. It derives directly from the
/// reference object base (table word and count word at offsets
/// 0 and 4) and carries five reference-counted members at
/// offsets 0x08, 0x18, 0x1c, 0x20 and 0x24; the remaining
/// fields (a strips flag byte, a raw identifier pointer, a
/// vertex count, a radius, an instance count, a node flag byte
/// and a step word) are never touched by the destructor.
#[repr(C)]
pub struct DistantLodResourceState {
    /// Table word (offset 0).
    pub vtable: usize,
    /// Reference count word (offset 4).
    pub ref_count_0x04: u32,
    /// Combined geometry data reference (offset 0x08); the
    /// last of the five members released.
    pub ref_ptr_0x08: *mut u8,
    /// Unmodelled region (offsets 0x0c..0x18): the strips flag
    /// byte, padding, the raw identifier pointer and the
    /// vertex count; the destructor never touches it.
    pub reserved_0x0c: [u8; 0x0c],
    /// Texture property reference (offset 0x18).
    pub ref_ptr_0x18: *mut u8,
    /// Alpha property reference (offset 0x1c).
    pub ref_ptr_0x1c: *mut u8,
    /// Opaque property reference (offset 0x20).
    pub ref_ptr_0x20: *mut u8,
    /// Extra property reference (offset 0x24); the first of
    /// the five members released.
    pub ref_ptr_0x24: *mut u8,
    /// Trailing region (offsets 0x28..0x34): the radius, the
    /// instance count, the node flag byte, padding and the
    /// step word; the destructor never touches it.
    pub reserved_0x28: [u8; 0x0c],
}

impl DistantLodResourceState {
    /// An empty record: no table word, a zero count word and
    /// null member references.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            ref_count_0x04: 0,
            ref_ptr_0x08: ptr::null_mut(),
            reserved_0x0c: [0; 0x0c],
            ref_ptr_0x18: ptr::null_mut(),
            ref_ptr_0x1c: ptr::null_mut(),
            ref_ptr_0x20: ptr::null_mut(),
            ref_ptr_0x24: ptr::null_mut(),
            reserved_0x28: [0; 0x0c],
        }
    }
}

/// Table word of the distant LOD resource record: its two-word
/// table holds its scalar deleting wrapper in the first slot
/// and the shared second slot of the reference object table in
/// the second. The body itself stores no table word of its
/// own.
pub const DISTANT_LOD_RESOURCE_TABLE_WORD: usize = 0xe8feec;

/// Extent of the distant LOD resource record: the size its
/// scalar deleting wrapper releases under the deleting flag.
pub const DISTANT_LOD_RESOURCE_EXTENT: u32 = 0x34;

/// Teardown for the distant LOD resource record. The steps run
/// in exactly this order:
///
/// 1. The five reference-counted members receive the checked
///    reference release in reverse declaration order: offset
///    0x24, offset 0x20, offset 0x1c, offset 0x18, then offset
///    0x08. No member slot is ever written.
/// 2. The inlined reference-object base teardown: the base
///    table word is stored at offset 0 and the global
///    live-object counter (caller-supplied) is decremented,
///    its result discarded.
pub fn destroy_distant_lod_resource_record(
    state: &mut DistantLodResourceState,
    global_counter: &mut u32,
    hooks: &DistantLodResourceTeardownHooks,
) {
    let extra = state.ref_ptr_0x24;
    checked_ref_release(extra, hooks.decrement, hooks.deleting_call);
    let opaque = state.ref_ptr_0x20;
    checked_ref_release(opaque, hooks.decrement, hooks.deleting_call);
    let alpha = state.ref_ptr_0x1c;
    checked_ref_release(alpha, hooks.decrement, hooks.deleting_call);
    let texture = state.ref_ptr_0x18;
    checked_ref_release(texture, hooks.decrement, hooks.deleting_call);
    let data = state.ref_ptr_0x08;
    checked_ref_release(data, hooks.decrement, hooks.deleting_call);
    ref_object_base_teardown(&mut state.vtable, global_counter, hooks.decrement);
}

#[cfg(test)]
mod s2_n3d_ni_dtor_tests {
    use super::*;
    use std::sync::Mutex;

    /// Ordered event log shared by the recording entries below.
    static EVENTS: Mutex<Vec<String>> = Mutex::new(Vec::new());
    /// Serialises these tests, which share the recording entries.
    static TEST_LOCK: Mutex<()> = Mutex::new(());
    /// Address of the screen geometry state under destroy, for
    /// the observing free entry below.
    static SCREEN_OWNER: Mutex<usize> = Mutex::new(0);

    fn reset_events() {
        EVENTS.lock().unwrap().clear();
    }

    fn events() -> Vec<String> {
        EVENTS.lock().unwrap().clone()
    }

    fn log(text: String) {
        EVENTS.lock().unwrap().push(text);
    }

    fn recording_decrement(counter: &mut u32) -> u32 {
        log(format!("dec:{}", counter as *mut u32 as usize));
        *counter = counter.wrapping_sub(1);
        *counter
    }

    fn recording_deleting_call(object: *mut u8) {
        log(format!("deleting:{}", object as usize));
    }

    fn recording_manager_free(block: *mut u8) {
        log(format!("manager_free:{}", block as usize));
    }

    fn recording_string_release(entry: *mut u8) {
        log(format!("string_release:{}", entry as usize));
    }

    fn recording_entries_teardown(member: *mut u8, flag: u32) {
        log(format!("entries_teardown:{}:{}", member as usize, flag));
    }

    fn recording_ni_free(block: *mut u8) {
        log(format!("ni_free:{}", block as usize));
    }

    fn recording_base(owner: *mut u8) {
        log(format!("base:{}", owner as usize));
    }

    fn fake_block(tag: u8) -> *mut u8 {
        let words = vec![tag as u64; 16];
        Box::leak(words.into_boxed_slice()).as_mut_ptr() as *mut u8
    }

    /// Builds one entry block carrying the three owned blocks
    /// at offsets 8, 0x0c and 0x10.
    fn fake_entry(b8: *mut u8, bc: *mut u8, b10: *mut u8) -> *mut u8 {
        let entry = fake_block(0xee);
        unsafe {
            ptr::write_unaligned(entry.add(8) as *mut *mut u8, b8);
            ptr::write_unaligned(entry.add(0x0c) as *mut *mut u8, bc);
            ptr::write_unaligned(entry.add(0x10) as *mut *mut u8, b10);
        }
        entry
    }

    /// Builds one entry block from raw 32-bit block words at
    /// offsets 8, 0x0c and 0x10, on a zeroed block. The body's
    /// pointer-sized reads at those offsets then compose as
    /// word pairs: the read at offset 8 is w8 | w12 << 32, the
    /// read at offset 0x0c is w12 | w16 << 32 and the read at
    /// offset 0x10 is w16 alone (the following bytes are zero).
    fn fake_entry_words(w8: u32, w12: u32, w16: u32) -> *mut u8 {
        let entry = fake_block(0);
        unsafe {
            ptr::write_unaligned(entry.add(8) as *mut u32, w8);
            ptr::write_unaligned(entry.add(0x0c) as *mut u32, w12);
            ptr::write_unaligned(entry.add(0x10) as *mut u32, w16);
        }
        entry
    }

    /// The composed pointer-sized read of the block word pair
    /// starting at the first of two adjacent entry words.
    fn composed(low: u32, high: u32) -> usize {
        (low as usize) | ((high as usize) << 32)
    }

    // --- Screen geometry data ---

    fn screen_tables() -> NiScreenGeometryDataTableWords {
        NiScreenGeometryDataTableWords {
            own_vtable: NI_SCREEN_GEOMETRY_DATA_TABLE_WORD,
            member_vtable: NI_SCREEN_GEOMETRY_DATA_MEMBER_TABLE_WORD,
        }
    }

    fn screen_hooks() -> NiScreenGeometryDataTeardownHooks {
        NiScreenGeometryDataTeardownHooks {
            manager_free: recording_manager_free,
            entry_string_release: recording_string_release,
            entries_teardown: recording_entries_teardown,
            ni_free: recording_ni_free,
            base_destroy: recording_base,
        }
    }

    #[test]
    fn screen_walk_frees_entry_blocks_in_order_and_zeroes_slots() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let entry_a = fake_entry_words(0xa8, 0xac, 0xa10);
        let entry_b = fake_entry_words(0xb8, 0xbc, 0xb10);
        let (a8, ac, a10) = (
            composed(0xa8, 0xac),
            composed(0xac, 0xa10),
            0xa10usize,
        );
        let (b8, bc, b10) = (
            composed(0xb8, 0xbc),
            composed(0xbc, 0xb10),
            0xb10usize,
        );
        let slots: Vec<*mut u8> = vec![entry_a, entry_b];
        let array = Box::leak(slots.into_boxed_slice()).as_mut_ptr();
        let mut state = NiScreenGeometryDataState::new();
        state.entries_0x64 = array;
        state.entry_count_0x6a = 2;
        state.live_count_0x6c = 2;
        let owner = &state as *const NiScreenGeometryDataState as usize;
        destroy_ni_screen_geometry_data(&mut state, &screen_tables(), &screen_hooks());
        assert_eq!(
            events(),
            vec![
                format!("manager_free:{}", a8 as usize),
                format!("manager_free:{}", ac as usize),
                format!("manager_free:{}", a10 as usize),
                format!("string_release:{}", entry_a as usize),
                format!("manager_free:{}", b8 as usize),
                format!("manager_free:{}", bc as usize),
                format!("manager_free:{}", b10 as usize),
                format!("string_release:{}", entry_b as usize),
                format!("entries_teardown:{}:0", owner + 0x60),
                format!("ni_free:{}", array as usize),
                format!("base:{}", owner),
            ]
        );
        assert_eq!(state.live_count_0x6c, 0);
        assert_eq!(state.entry_count_0x6a, 2);
        let after = unsafe { std::slice::from_raw_parts(array, 2) };
        assert!(after.iter().all(|slot| slot.is_null()));
        assert_eq!(state.member_vtable_0x60, NI_SCREEN_GEOMETRY_DATA_MEMBER_TABLE_WORD);
        assert_eq!(state.vtable, NI_SCREEN_GEOMETRY_DATA_TABLE_WORD);
    }

    #[test]
    fn screen_null_entry_is_zeroed_without_frees_or_live_decrement() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let entry_a = fake_entry_words(0xa8, 0xac, 0xa10);
        let a8 = composed(0xa8, 0xac);
        let slots: Vec<*mut u8> = vec![ptr::null_mut(), entry_a];
        let array = Box::leak(slots.into_boxed_slice()).as_mut_ptr();
        let mut state = NiScreenGeometryDataState::new();
        state.entries_0x64 = array;
        state.entry_count_0x6a = 2;
        state.live_count_0x6c = 1;
        destroy_ni_screen_geometry_data(&mut state, &screen_tables(), &screen_hooks());
        let ev = events();
        // Only the live entry's frees appear, in position after
        // the (silent) null pass.
        assert_eq!(ev[0], format!("manager_free:{}", a8 as usize));
        assert_eq!(ev.len(), 7);
        assert_eq!(state.live_count_0x6c, 0);
        let after = unsafe { std::slice::from_raw_parts(array, 2) };
        assert!(after.iter().all(|slot| slot.is_null()));
    }

    #[test]
    fn screen_zero_count_skips_walk_but_runs_teardown_chain() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = NiScreenGeometryDataState::new();
        let owner = &state as *const NiScreenGeometryDataState as usize;
        destroy_ni_screen_geometry_data(&mut state, &screen_tables(), &screen_hooks());
        assert_eq!(
            events(),
            vec![
                format!("entries_teardown:{}:0", owner + 0x60),
                format!("ni_free:{}", 0),
                format!("base:{}", owner),
            ]
        );
        assert_eq!(state.member_vtable_0x60, NI_SCREEN_GEOMETRY_DATA_MEMBER_TABLE_WORD);
    }

    #[test]
    fn screen_entry_with_null_blocks_still_frees_all_three_and_releases_string() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let entry = fake_entry(ptr::null_mut(), ptr::null_mut(), ptr::null_mut());
        let slots: Vec<*mut u8> = vec![entry];
        let array = Box::leak(slots.into_boxed_slice()).as_mut_ptr();
        let mut state = NiScreenGeometryDataState::new();
        state.entries_0x64 = array;
        state.entry_count_0x6a = 1;
        state.live_count_0x6c = 1;
        destroy_ni_screen_geometry_data(&mut state, &screen_tables(), &screen_hooks());
        let ev = events();
        assert_eq!(
            ev[..4],
            [
                format!("manager_free:{}", 0),
                format!("manager_free:{}", 0),
                format!("manager_free:{}", 0),
                format!("string_release:{}", entry as usize),
            ]
        );
        assert_eq!(state.live_count_0x6c, 0);
    }

    #[test]
    fn screen_member_table_store_precedes_array_free() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        fn observing_ni_free(block: *mut u8) {
            let owner = *SCREEN_OWNER.lock().unwrap() as *const NiScreenGeometryDataState;
            let word = unsafe { (*owner).member_vtable_0x60 };
            log(format!("ni_free:{}:member_table:{:x}", block as usize, word));
        }
        let mut hooks = screen_hooks();
        hooks.ni_free = observing_ni_free;
        let slots: Vec<*mut u8> = vec![];
        let array = Box::leak(slots.into_boxed_slice()).as_mut_ptr();
        let mut state = NiScreenGeometryDataState::new();
        state.entries_0x64 = array;
        *SCREEN_OWNER.lock().unwrap() =
            &state as *const NiScreenGeometryDataState as usize;
        destroy_ni_screen_geometry_data(&mut state, &screen_tables(), &hooks);
        assert!(events().contains(&format!(
            "ni_free:{}:member_table:{:x}",
            array as usize, NI_SCREEN_GEOMETRY_DATA_MEMBER_TABLE_WORD
        )));
    }

    // --- Distant LOD resource record ---

    fn lod_hooks() -> DistantLodResourceTeardownHooks {
        DistantLodResourceTeardownHooks {
            decrement: recording_decrement,
            deleting_call: recording_deleting_call,
        }
    }

    /// Builds one reference-counted member object: a table word
    /// at offset 0 and the count word at offset 4.
    fn fake_ref_object(count: u32) -> *mut u8 {
        let object = fake_block(0xdd);
        unsafe {
            *(object.add(4) as *mut u32) = count;
        }
        object
    }

    fn ref_count_of(object: *mut u8) -> u32 {
        unsafe { *(object.add(4) as *const u32) }
    }

    #[test]
    fn lod_releases_five_members_in_reverse_order_then_base() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let m08 = fake_ref_object(3);
        let m18 = fake_ref_object(3);
        let m1c = fake_ref_object(3);
        let m20 = fake_ref_object(3);
        let m24 = fake_ref_object(3);
        let mut state = DistantLodResourceState::new();
        state.ref_ptr_0x08 = m08;
        state.ref_ptr_0x18 = m18;
        state.ref_ptr_0x1c = m1c;
        state.ref_ptr_0x20 = m20;
        state.ref_ptr_0x24 = m24;
        let mut global: u32 = 7;
        let global_addr = &mut global as *mut u32 as usize;
        destroy_distant_lod_resource_record(&mut state, &mut global, &lod_hooks());
        assert_eq!(
            events(),
            vec![
                format!("dec:{}", m24 as usize + 4),
                format!("dec:{}", m20 as usize + 4),
                format!("dec:{}", m1c as usize + 4),
                format!("dec:{}", m18 as usize + 4),
                format!("dec:{}", m08 as usize + 4),
                format!("dec:{}", global_addr),
            ]
        );
        // No count reached zero, so no deleting call ran.
        assert_eq!(ref_count_of(m24), 2);
        assert_eq!(global, 6);
        assert_eq!(state.vtable, NI_REF_OBJECT_TABLE_WORD);
    }

    #[test]
    fn lod_member_reaching_zero_receives_deleting_call_in_position() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let m08 = fake_ref_object(2);
        let m18 = fake_ref_object(2);
        let m1c = fake_ref_object(1);
        let m20 = fake_ref_object(2);
        let m24 = fake_ref_object(2);
        let mut state = DistantLodResourceState::new();
        state.ref_ptr_0x08 = m08;
        state.ref_ptr_0x18 = m18;
        state.ref_ptr_0x1c = m1c;
        state.ref_ptr_0x20 = m20;
        state.ref_ptr_0x24 = m24;
        let mut global: u32 = 1;
        destroy_distant_lod_resource_record(&mut state, &mut global, &lod_hooks());
        let ev = events();
        // The deleting call for the +0x1c member sits between
        // its decrement and the +0x18 decrement.
        let dec_1c = ev.iter().position(|e| *e == format!("dec:{}", m1c as usize + 4)).unwrap();
        assert_eq!(ev[dec_1c + 1], format!("deleting:{}", m1c as usize));
        assert_eq!(ev.iter().filter(|e| e.starts_with("deleting:")).count(), 1);
        assert_eq!(global, 0);
    }

    #[test]
    fn lod_null_members_are_skipped_and_slots_never_written() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let m20 = fake_ref_object(5);
        let mut state = DistantLodResourceState::new();
        state.ref_ptr_0x20 = m20;
        let mut global: u32 = 2;
        let global_addr = &mut global as *mut u32 as usize;
        destroy_distant_lod_resource_record(&mut state, &mut global, &lod_hooks());
        assert_eq!(
            events(),
            vec![
                format!("dec:{}", m20 as usize + 4),
                format!("dec:{}", global_addr),
            ]
        );
        // No zero stores anywhere: the live slot keeps its
        // pointer and the null slots stay null.
        assert_eq!(state.ref_ptr_0x20, m20);
        assert!(state.ref_ptr_0x24.is_null());
        assert!(state.ref_ptr_0x08.is_null());
        assert_eq!(state.vtable, NI_REF_OBJECT_TABLE_WORD);
    }

    #[test]
    fn lod_all_null_still_runs_inlined_base_teardown() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = DistantLodResourceState::new();
        state.vtable = DISTANT_LOD_RESOURCE_TABLE_WORD;
        let mut global: u32 = 9;
        let global_addr = &mut global as *mut u32 as usize;
        destroy_distant_lod_resource_record(&mut state, &mut global, &lod_hooks());
        assert_eq!(events(), vec![format!("dec:{}", global_addr)]);
        assert_eq!(global, 8);
        assert_eq!(state.vtable, NI_REF_OBJECT_TABLE_WORD);
    }
}
