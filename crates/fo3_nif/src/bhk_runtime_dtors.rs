//! Havok shape runtime destructor core.
//!
//! Three destructor bodies of the Havok shape family are modelled
//! here, together with the one member-teardown body all three
//! share. Each body has the same shape: restore the object's own
//! class table word at offset 0; run the shared member teardown;
//! decrement the class's own global instance counter by one (a
//! plain decrement of a 32-bit counter word, not an interlocked
//! operation); then call the base class teardown. The bodies touch
//! no member field directly: every member-side effect lives inside
//! the shared teardown.
//!
//! The shared member teardown reads the member word at offset 8
//! and, only when that word is non-null, calls the table entry at
//! offset 0x8c of the object's current table with the flag word 0.
//! It then unconditionally calls the table entry at offset 0xa4
//! with the flag word 1. The member word itself is only tested,
//! never dereferenced and never written. In the original the table
//! word is re-read before the second call, which is observable
//! only if the first entry rewrites the table word; no modelled
//! entry does, so both entries are supplied by the caller as one
//! slot pair for the object's current table.
//!
//! The three classes differ only in the values they carry: the
//! shape body restores table word 0xdcdbac, decrements the counter
//! word at 0x10f3174 and calls the serializable base teardown; the
//! convex shape body restores 0xdcdfec, decrements the counter
//! word at 0x10f3264 and calls the sphere-representation base
//! teardown; the bounding-volume tree shape body restores
//! 0xde6ebc, decrements the counter word at 0x10f32c0 and calls
//! the shape base teardown (the first body above). One runtime
//! state shape and one parameterised destroy therefore serve all
//! three, with a thin named entry per class. Each class's extent
//! is 0x14 bytes, the size its scalar deleting wrapper releases
//! when the deleting flag's bit zero is set; that release rides on
//! the wrapper, not on these bodies.

use std::ptr;

/// Signature of a virtual release entry of the shape family's
/// tables. The entry receives the owner object and one flag word
/// whose value is fixed by the call site (0 for the gated entry,
/// 1 for the unconditional entry).
pub type BhkVirtualReleaseFn = fn(*mut BhkShapeRuntimeState, u32);

/// Signature of the per-class instance counter decrement. The
/// entry receives the class's counter word and lowers it by one;
/// the original performs a plain decrement, so the value wraps.
pub type BhkInstanceCounterDecrementFn = fn(&mut u32);

/// Signature of a base class teardown run as a body's last step.
/// The entry receives the owner object.
pub type BhkShapeBaseDestroyFn = fn(*mut BhkShapeRuntimeState);

/// The two table entries the shared member teardown calls,
/// supplied by the caller for the object's current table.
pub struct BhkShapeMemberTeardownSlots {
    /// Entry at table offset 0x8c; called with flag word 0, only
    /// when the member word at offset 8 is non-null.
    pub gated_release: BhkVirtualReleaseFn,
    /// Entry at table offset 0xa4; called with flag word 1,
    /// unconditionally.
    pub final_release: BhkVirtualReleaseFn,
}

/// The caller-supplied hooks for a shape family teardown, one per
/// distinct external effect in the body traces beyond the shared
/// member teardown.
pub struct BhkShapeTeardownHooks {
    /// The per-class instance counter decrement, run after the
    /// shared member teardown.
    pub decrement_instance_counter: BhkInstanceCounterDecrementFn,
    /// The base class teardown, run as the body's last step.
    pub base_destroy: BhkShapeBaseDestroyFn,
}

/// The table words restored by a shape family teardown.
pub struct BhkShapeTableWords {
    /// The object's own class table word, restored at offset 0
    /// before any other effect.
    pub own_vtable: usize,
}

/// Runtime state of a Havok shape object in the destructor's
/// view. The object's extent is 0x14 bytes. The destructors read
/// only the member word at offset 8 (inside the shared teardown)
/// and write only the table word at offset 0; the remaining words
/// belong to members and base subobjects whose teardown lives
/// inside the supplied hooks.
#[repr(C)]
pub struct BhkShapeRuntimeState {
    /// Table word (offset 0).
    pub vtable: usize,
    /// Unmodelled word (offsets 0x04..0x08); never read or
    /// written by any of the modelled bodies.
    pub reserved_0x04: [u8; 4],
    /// Member word (offset 8); the shared teardown calls the
    /// gated table entry only when this word is non-null. The
    /// word is never dereferenced and never written.
    pub member_ptr_0x08: *mut u8,
    /// Unmodelled region (offsets 0x0c..0x14); never read or
    /// written by any of the modelled bodies.
    pub reserved_0x0c: [u8; 8],
}

impl BhkShapeRuntimeState {
    /// An empty object: no table word, a null member word and
    /// zeroed unmodelled regions.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 4],
            member_ptr_0x08: ptr::null_mut(),
            reserved_0x0c: [0; 8],
        }
    }
}

/// The plain per-class instance counter decrement: the counter
/// word is lowered by one, wrapping at zero, exactly as the
/// original's plain decrement of the counter word behaves.
pub fn decrement_bhk_instance_counter(counter: &mut u32) {
    *counter = counter.wrapping_sub(1);
}

/// The shared Havok member teardown used by all three shape
/// bodies. The steps run in exactly this order:
///
/// 1. If the member word at offset 8 is non-null, the gated
///    release entry runs on the object with flag word 0.
/// 2. The final release entry runs on the object with flag
///    word 1, unconditionally.
///
/// Nothing is read besides the member word and nothing is
/// written.
pub fn teardown_havok_shape_members(
    state: &mut BhkShapeRuntimeState,
    slots: &BhkShapeMemberTeardownSlots,
) {
    if !state.member_ptr_0x08.is_null() {
        (slots.gated_release)(state, 0);
    }
    (slots.final_release)(state, 1);
}

/// The parameterised shape family teardown behind the three
/// named entries below. The steps run in exactly this order:
///
/// 1. The own class table word is restored at offset 0.
/// 2. The shared member teardown runs.
/// 3. The per-class instance counter decrement hook runs on
///    the caller-supplied counter word.
/// 4. The base teardown hook runs.
///
/// No member slot is ever written.
pub fn destroy_havok_shape(
    state: &mut BhkShapeRuntimeState,
    tables: &BhkShapeTableWords,
    slots: &BhkShapeMemberTeardownSlots,
    instance_counter: &mut u32,
    hooks: &BhkShapeTeardownHooks,
) {
    state.vtable = tables.own_vtable;
    teardown_havok_shape_members(state, slots);
    (hooks.decrement_instance_counter)(instance_counter);
    (hooks.base_destroy)(state);
}

/// Own class table word of the shape class.
pub const BHK_SHAPE_TABLE_WORD: usize = 0xdcdbac;
/// Own class table word of the convex shape class.
pub const BHK_CONVEX_SHAPE_TABLE_WORD: usize = 0xdcdfec;
/// Own class table word of the bounding-volume tree shape class.
pub const BHK_BV_TREE_SHAPE_TABLE_WORD: usize = 0xde6ebc;

/// Extent of the shape class: the size its scalar deleting
/// wrapper releases under the deleting flag.
pub const BHK_SHAPE_EXTENT: u32 = 0x14;
/// Extent of the convex shape class.
pub const BHK_CONVEX_SHAPE_EXTENT: u32 = 0x14;
/// Extent of the bounding-volume tree shape class.
pub const BHK_BV_TREE_SHAPE_EXTENT: u32 = 0x14;

/// Teardown of the shape class: restores its own table word,
/// runs the shared member teardown, decrements the shape
/// instance counter through the hook and runs the serializable
/// base teardown hook.
pub fn destroy_bhk_shape(
    state: &mut BhkShapeRuntimeState,
    slots: &BhkShapeMemberTeardownSlots,
    instance_counter: &mut u32,
    hooks: &BhkShapeTeardownHooks,
) {
    destroy_havok_shape(
        state,
        &BhkShapeTableWords {
            own_vtable: BHK_SHAPE_TABLE_WORD,
        },
        slots,
        instance_counter,
        hooks,
    );
}

/// Teardown of the convex shape class: restores its own table
/// word, runs the shared member teardown, decrements the convex
/// shape instance counter through the hook and runs the
/// sphere-representation base teardown hook.
pub fn destroy_bhk_convex_shape(
    state: &mut BhkShapeRuntimeState,
    slots: &BhkShapeMemberTeardownSlots,
    instance_counter: &mut u32,
    hooks: &BhkShapeTeardownHooks,
) {
    destroy_havok_shape(
        state,
        &BhkShapeTableWords {
            own_vtable: BHK_CONVEX_SHAPE_TABLE_WORD,
        },
        slots,
        instance_counter,
        hooks,
    );
}

/// Teardown of the bounding-volume tree shape class: restores
/// its own table word, runs the shared member teardown,
/// decrements the tree shape instance counter through the hook
/// and runs the shape base teardown hook.
pub fn destroy_bhk_bv_tree_shape(
    state: &mut BhkShapeRuntimeState,
    slots: &BhkShapeMemberTeardownSlots,
    instance_counter: &mut u32,
    hooks: &BhkShapeTeardownHooks,
) {
    destroy_havok_shape(
        state,
        &BhkShapeTableWords {
            own_vtable: BHK_BV_TREE_SHAPE_TABLE_WORD,
        },
        slots,
        instance_counter,
        hooks,
    );
}

#[cfg(test)]
mod s2_r4a_bhk_dtor_tests {
    use super::*;
    use std::sync::Mutex;

    /// Ordered event log shared by the recording entries below.
    /// Each entry names the effect, the flag word it carried and
    /// the table word the object held at that moment, so the
    /// table-word restoration is pinned to its position at the
    /// head of the order.
    static EVENTS: Mutex<Vec<String>> = Mutex::new(Vec::new());
    /// Serialises these tests, which share the recording entries.
    static TEST_LOCK: Mutex<()> = Mutex::new(());

    fn reset_events() {
        EVENTS.lock().unwrap().clear();
    }

    fn events() -> Vec<String> {
        EVENTS.lock().unwrap().clone()
    }

    fn table_word_of(owner: *mut BhkShapeRuntimeState) -> usize {
        // The recording entries only ever receive the live state
        // object the test built.
        unsafe { (*owner).vtable }
    }

    fn recording_gated_release(owner: *mut BhkShapeRuntimeState, flag: u32) {
        EVENTS.lock().unwrap().push(format!(
            "gated_release:flag={}:table={:x}",
            flag,
            table_word_of(owner)
        ));
    }

    fn recording_final_release(owner: *mut BhkShapeRuntimeState, flag: u32) {
        EVENTS.lock().unwrap().push(format!(
            "final_release:flag={}:table={:x}",
            flag,
            table_word_of(owner)
        ));
    }

    fn recording_counter_decrement(counter: &mut u32) {
        EVENTS
            .lock()
            .unwrap()
            .push("counter_decrement".to_string());
        decrement_bhk_instance_counter(counter);
    }

    fn recording_base_serializable(owner: *mut BhkShapeRuntimeState) {
        EVENTS.lock().unwrap().push(format!(
            "base_serializable:table={:x}",
            table_word_of(owner)
        ));
    }

    fn recording_base_sphere_rep_shape(owner: *mut BhkShapeRuntimeState) {
        EVENTS.lock().unwrap().push(format!(
            "base_sphere_rep_shape:table={:x}",
            table_word_of(owner)
        ));
    }

    fn recording_base_shape(owner: *mut BhkShapeRuntimeState) {
        EVENTS.lock().unwrap().push(format!(
            "base_shape:table={:x}",
            table_word_of(owner)
        ));
    }

    fn slots() -> BhkShapeMemberTeardownSlots {
        BhkShapeMemberTeardownSlots {
            gated_release: recording_gated_release,
            final_release: recording_final_release,
        }
    }

    fn shape_hooks() -> BhkShapeTeardownHooks {
        BhkShapeTeardownHooks {
            decrement_instance_counter: recording_counter_decrement,
            base_destroy: recording_base_serializable,
        }
    }

    fn convex_shape_hooks() -> BhkShapeTeardownHooks {
        BhkShapeTeardownHooks {
            decrement_instance_counter: recording_counter_decrement,
            base_destroy: recording_base_sphere_rep_shape,
        }
    }

    fn bv_tree_shape_hooks() -> BhkShapeTeardownHooks {
        BhkShapeTeardownHooks {
            decrement_instance_counter: recording_counter_decrement,
            base_destroy: recording_base_shape,
        }
    }

    /// A state carrying a live member word and patterned
    /// unmodelled regions, under a stale table word.
    fn live_state(member: *mut u8) -> BhkShapeRuntimeState {
        let mut state = BhkShapeRuntimeState::new();
        state.vtable = 0xdead;
        state.reserved_0x04 = [0x11, 0x22, 0x33, 0x44];
        state.member_ptr_0x08 = member;
        state.reserved_0x0c = [0x55; 8];
        state
    }

    fn assert_unmodelled_regions_untouched(state: &BhkShapeRuntimeState) {
        assert_eq!(state.reserved_0x04, [0x11, 0x22, 0x33, 0x44]);
        assert_eq!(state.reserved_0x0c, [0x55; 8]);
    }

    #[test]
    fn bhk_shape_destroy_runs_full_teardown_in_trace_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut member_block = 0_u32;
        let member = &mut member_block as *mut u32 as *mut u8;
        let mut state = live_state(member);
        let mut counter: u32 = 5;
        destroy_bhk_shape(&mut state, &slots(), &mut counter, &shape_hooks());
        assert_eq!(
            events(),
            vec![
                "gated_release:flag=0:table=dcdbac".to_string(),
                "final_release:flag=1:table=dcdbac".to_string(),
                "counter_decrement".to_string(),
                "base_serializable:table=dcdbac".to_string(),
            ]
        );
        assert_eq!(counter, 4);
        assert_eq!(state.vtable, BHK_SHAPE_TABLE_WORD);
        assert_eq!(state.member_ptr_0x08, member);
        assert_unmodelled_regions_untouched(&state);
    }

    #[test]
    fn bhk_shape_destroy_with_null_member_skips_only_the_gated_release() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = live_state(ptr::null_mut());
        let mut counter: u32 = 5;
        destroy_bhk_shape(&mut state, &slots(), &mut counter, &shape_hooks());
        assert_eq!(
            events(),
            vec![
                "final_release:flag=1:table=dcdbac".to_string(),
                "counter_decrement".to_string(),
                "base_serializable:table=dcdbac".to_string(),
            ]
        );
        assert_eq!(counter, 4);
        assert_eq!(state.vtable, BHK_SHAPE_TABLE_WORD);
        assert!(state.member_ptr_0x08.is_null());
        assert_unmodelled_regions_untouched(&state);
    }

    #[test]
    fn bhk_shape_destroy_of_empty_state_wraps_counter_and_still_releases() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = BhkShapeRuntimeState::new();
        let mut counter: u32 = 0;
        destroy_bhk_shape(&mut state, &slots(), &mut counter, &shape_hooks());
        assert_eq!(
            events(),
            vec![
                "final_release:flag=1:table=dcdbac".to_string(),
                "counter_decrement".to_string(),
                "base_serializable:table=dcdbac".to_string(),
            ]
        );
        // The plain decrement wraps at zero.
        assert_eq!(counter, u32::MAX);
        assert_eq!(state.vtable, BHK_SHAPE_TABLE_WORD);
    }

    #[test]
    fn bhk_convex_shape_destroy_runs_full_teardown_in_trace_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut member_block = 0_u32;
        let member = &mut member_block as *mut u32 as *mut u8;
        let mut state = live_state(member);
        let mut counter: u32 = 5;
        destroy_bhk_convex_shape(&mut state, &slots(), &mut counter, &convex_shape_hooks());
        assert_eq!(
            events(),
            vec![
                "gated_release:flag=0:table=dcdfec".to_string(),
                "final_release:flag=1:table=dcdfec".to_string(),
                "counter_decrement".to_string(),
                "base_sphere_rep_shape:table=dcdfec".to_string(),
            ]
        );
        assert_eq!(counter, 4);
        assert_eq!(state.vtable, BHK_CONVEX_SHAPE_TABLE_WORD);
        assert_eq!(state.member_ptr_0x08, member);
        assert_unmodelled_regions_untouched(&state);
    }

    #[test]
    fn bhk_convex_shape_destroy_with_null_member_skips_only_the_gated_release() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = live_state(ptr::null_mut());
        let mut counter: u32 = 5;
        destroy_bhk_convex_shape(&mut state, &slots(), &mut counter, &convex_shape_hooks());
        assert_eq!(
            events(),
            vec![
                "final_release:flag=1:table=dcdfec".to_string(),
                "counter_decrement".to_string(),
                "base_sphere_rep_shape:table=dcdfec".to_string(),
            ]
        );
        assert_eq!(counter, 4);
        assert_eq!(state.vtable, BHK_CONVEX_SHAPE_TABLE_WORD);
        assert!(state.member_ptr_0x08.is_null());
        assert_unmodelled_regions_untouched(&state);
    }

    #[test]
    fn bhk_convex_shape_destroy_of_empty_state_wraps_counter_and_still_releases() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = BhkShapeRuntimeState::new();
        let mut counter: u32 = 0;
        destroy_bhk_convex_shape(&mut state, &slots(), &mut counter, &convex_shape_hooks());
        assert_eq!(
            events(),
            vec![
                "final_release:flag=1:table=dcdfec".to_string(),
                "counter_decrement".to_string(),
                "base_sphere_rep_shape:table=dcdfec".to_string(),
            ]
        );
        assert_eq!(counter, u32::MAX);
        assert_eq!(state.vtable, BHK_CONVEX_SHAPE_TABLE_WORD);
    }

    #[test]
    fn bhk_bv_tree_shape_destroy_runs_full_teardown_in_trace_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut member_block = 0_u32;
        let member = &mut member_block as *mut u32 as *mut u8;
        let mut state = live_state(member);
        let mut counter: u32 = 5;
        destroy_bhk_bv_tree_shape(&mut state, &slots(), &mut counter, &bv_tree_shape_hooks());
        assert_eq!(
            events(),
            vec![
                "gated_release:flag=0:table=de6ebc".to_string(),
                "final_release:flag=1:table=de6ebc".to_string(),
                "counter_decrement".to_string(),
                "base_shape:table=de6ebc".to_string(),
            ]
        );
        assert_eq!(counter, 4);
        assert_eq!(state.vtable, BHK_BV_TREE_SHAPE_TABLE_WORD);
        assert_eq!(state.member_ptr_0x08, member);
        assert_unmodelled_regions_untouched(&state);
    }

    #[test]
    fn bhk_bv_tree_shape_destroy_with_null_member_skips_only_the_gated_release() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = live_state(ptr::null_mut());
        let mut counter: u32 = 5;
        destroy_bhk_bv_tree_shape(&mut state, &slots(), &mut counter, &bv_tree_shape_hooks());
        assert_eq!(
            events(),
            vec![
                "final_release:flag=1:table=de6ebc".to_string(),
                "counter_decrement".to_string(),
                "base_shape:table=de6ebc".to_string(),
            ]
        );
        assert_eq!(counter, 4);
        assert_eq!(state.vtable, BHK_BV_TREE_SHAPE_TABLE_WORD);
        assert!(state.member_ptr_0x08.is_null());
        assert_unmodelled_regions_untouched(&state);
    }

    #[test]
    fn bhk_bv_tree_shape_destroy_of_empty_state_wraps_counter_and_still_releases() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = BhkShapeRuntimeState::new();
        let mut counter: u32 = 0;
        destroy_bhk_bv_tree_shape(&mut state, &slots(), &mut counter, &bv_tree_shape_hooks());
        assert_eq!(
            events(),
            vec![
                "final_release:flag=1:table=de6ebc".to_string(),
                "counter_decrement".to_string(),
                "base_shape:table=de6ebc".to_string(),
            ]
        );
        assert_eq!(counter, u32::MAX);
        assert_eq!(state.vtable, BHK_BV_TREE_SHAPE_TABLE_WORD);
    }

    #[test]
    fn havok_member_teardown_releases_gated_then_final() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut member_block = 0_u32;
        let member = &mut member_block as *mut u32 as *mut u8;
        let mut state = live_state(member);
        teardown_havok_shape_members(&mut state, &slots());
        assert_eq!(
            events(),
            vec![
                "gated_release:flag=0:table=dead".to_string(),
                "final_release:flag=1:table=dead".to_string(),
            ]
        );
        // The shared teardown itself never writes the table word
        // or the member word.
        assert_eq!(state.vtable, 0xdead);
        assert_eq!(state.member_ptr_0x08, member);
    }

    #[test]
    fn havok_member_teardown_without_member_runs_only_final_release() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = live_state(ptr::null_mut());
        teardown_havok_shape_members(&mut state, &slots());
        assert_eq!(
            events(),
            vec!["final_release:flag=1:table=dead".to_string()]
        );
        assert_eq!(state.vtable, 0xdead);
        assert!(state.member_ptr_0x08.is_null());
    }

    #[test]
    fn bhk_shape_extents_match_the_deleting_wrappers() {
        // Each class's scalar deleting wrapper releases exactly
        // this many bytes under the deleting flag.
        assert_eq!(BHK_SHAPE_EXTENT, 0x14);
        assert_eq!(BHK_CONVEX_SHAPE_EXTENT, 0x14);
        assert_eq!(BHK_BV_TREE_SHAPE_EXTENT, 0x14);
        // The three own table words are the distinct class words
        // the bodies restore.
        assert_eq!(BHK_SHAPE_TABLE_WORD, 0xdcdbac);
        assert_eq!(BHK_CONVEX_SHAPE_TABLE_WORD, 0xdcdfec);
        assert_eq!(BHK_BV_TREE_SHAPE_TABLE_WORD, 0xde6ebc);
    }
}

// ----------------------------------------------------------------
// The derived shape destructors.
//
// Six further destructor bodies of the same family follow the
// identical shape as the three above: restore the object's own
// class table word at offset 0; run the shared member teardown;
// decrement the class's own global instance counter by one (a
// plain decrement of a 32-bit counter word, not an interlocked
// operation); then call the base class teardown. None of the six
// bodies touches a member field directly, and all six call the
// shared member teardown directly, so the same runtime state and
// the same parameterised destroy serve them, with a thin named
// entry per class.
//
// The transform shape body restores table word 0xdfcfd4,
// decrements the counter word at 0x10f3210 and calls the shape
// base teardown. The sphere shape body restores 0xdce474,
// decrements the counter word at 0x10f32ac and calls the convex
// shape base teardown. The cylinder shape body restores
// 0xe7b6ec, decrements the counter word at 0x116923c and calls
// the convex shape base teardown. The convex vertices shape body
// restores 0xe7b7d4, decrements the counter word at 0x1169248
// and calls the convex shape base teardown. The convex transform
// shape body restores 0xe7b8b4, decrements the counter word at
// 0x1169254 and calls the convex shape base teardown. The shape
// collection body restores 0xe3348c, decrements the counter word
// at 0x11692b0 and calls the shape base teardown. Each class's
// extent is 0x14 bytes, the size its scalar deleting wrapper
// releases when the deleting flag's bit zero is set; that release
// rides on the wrapper, not on these bodies.

/// Own class table word of the transform shape class.
pub const BHK_TRANSFORM_SHAPE_TABLE_WORD: usize = 0xdfcfd4;
/// Own class table word of the sphere shape class.
pub const BHK_SPHERE_SHAPE_TABLE_WORD: usize = 0xdce474;
/// Own class table word of the cylinder shape class.
pub const BHK_CYLINDER_SHAPE_TABLE_WORD: usize = 0xe7b6ec;
/// Own class table word of the convex vertices shape class.
pub const BHK_CONVEX_VERTICES_SHAPE_TABLE_WORD: usize = 0xe7b7d4;
/// Own class table word of the convex transform shape class.
pub const BHK_CONVEX_TRANSFORM_SHAPE_TABLE_WORD: usize = 0xe7b8b4;
/// Own class table word of the shape collection class.
pub const BHK_SHAPE_COLLECTION_TABLE_WORD: usize = 0xe3348c;

/// Extent of the transform shape class: the size its scalar
/// deleting wrapper releases under the deleting flag.
pub const BHK_TRANSFORM_SHAPE_EXTENT: u32 = 0x14;
/// Extent of the sphere shape class.
pub const BHK_SPHERE_SHAPE_EXTENT: u32 = 0x14;
/// Extent of the cylinder shape class.
pub const BHK_CYLINDER_SHAPE_EXTENT: u32 = 0x14;
/// Extent of the convex vertices shape class.
pub const BHK_CONVEX_VERTICES_SHAPE_EXTENT: u32 = 0x14;
/// Extent of the convex transform shape class.
pub const BHK_CONVEX_TRANSFORM_SHAPE_EXTENT: u32 = 0x14;
/// Extent of the shape collection class.
pub const BHK_SHAPE_COLLECTION_EXTENT: u32 = 0x14;

/// Teardown of the transform shape class: restores its own table
/// word, runs the shared member teardown, decrements the
/// transform shape instance counter through the hook and runs
/// the shape base teardown hook.
pub fn destroy_bhk_transform_shape(
    state: &mut BhkShapeRuntimeState,
    slots: &BhkShapeMemberTeardownSlots,
    instance_counter: &mut u32,
    hooks: &BhkShapeTeardownHooks,
) {
    destroy_havok_shape(
        state,
        &BhkShapeTableWords {
            own_vtable: BHK_TRANSFORM_SHAPE_TABLE_WORD,
        },
        slots,
        instance_counter,
        hooks,
    );
}

/// Teardown of the sphere shape class: restores its own table
/// word, runs the shared member teardown, decrements the sphere
/// shape instance counter through the hook and runs the convex
/// shape base teardown hook.
pub fn destroy_bhk_sphere_shape(
    state: &mut BhkShapeRuntimeState,
    slots: &BhkShapeMemberTeardownSlots,
    instance_counter: &mut u32,
    hooks: &BhkShapeTeardownHooks,
) {
    destroy_havok_shape(
        state,
        &BhkShapeTableWords {
            own_vtable: BHK_SPHERE_SHAPE_TABLE_WORD,
        },
        slots,
        instance_counter,
        hooks,
    );
}

/// Teardown of the cylinder shape class: restores its own table
/// word, runs the shared member teardown, decrements the
/// cylinder shape instance counter through the hook and runs the
/// convex shape base teardown hook.
pub fn destroy_bhk_cylinder_shape(
    state: &mut BhkShapeRuntimeState,
    slots: &BhkShapeMemberTeardownSlots,
    instance_counter: &mut u32,
    hooks: &BhkShapeTeardownHooks,
) {
    destroy_havok_shape(
        state,
        &BhkShapeTableWords {
            own_vtable: BHK_CYLINDER_SHAPE_TABLE_WORD,
        },
        slots,
        instance_counter,
        hooks,
    );
}

/// Teardown of the convex vertices shape class: restores its
/// own table word, runs the shared member teardown, decrements
/// the convex vertices shape instance counter through the hook
/// and runs the convex shape base teardown hook.
pub fn destroy_bhk_convex_vertices_shape(
    state: &mut BhkShapeRuntimeState,
    slots: &BhkShapeMemberTeardownSlots,
    instance_counter: &mut u32,
    hooks: &BhkShapeTeardownHooks,
) {
    destroy_havok_shape(
        state,
        &BhkShapeTableWords {
            own_vtable: BHK_CONVEX_VERTICES_SHAPE_TABLE_WORD,
        },
        slots,
        instance_counter,
        hooks,
    );
}

/// Teardown of the convex transform shape class: restores its
/// own table word, runs the shared member teardown, decrements
/// the convex transform shape instance counter through the hook
/// and runs the convex shape base teardown hook.
pub fn destroy_bhk_convex_transform_shape(
    state: &mut BhkShapeRuntimeState,
    slots: &BhkShapeMemberTeardownSlots,
    instance_counter: &mut u32,
    hooks: &BhkShapeTeardownHooks,
) {
    destroy_havok_shape(
        state,
        &BhkShapeTableWords {
            own_vtable: BHK_CONVEX_TRANSFORM_SHAPE_TABLE_WORD,
        },
        slots,
        instance_counter,
        hooks,
    );
}

/// Teardown of the shape collection class: restores its own
/// table word, runs the shared member teardown, decrements the
/// shape collection instance counter through the hook and runs
/// the shape base teardown hook.
pub fn destroy_bhk_shape_collection(
    state: &mut BhkShapeRuntimeState,
    slots: &BhkShapeMemberTeardownSlots,
    instance_counter: &mut u32,
    hooks: &BhkShapeTeardownHooks,
) {
    destroy_havok_shape(
        state,
        &BhkShapeTableWords {
            own_vtable: BHK_SHAPE_COLLECTION_TABLE_WORD,
        },
        slots,
        instance_counter,
        hooks,
    );
}

#[cfg(test)]
mod s2_r4b_bhk_dtor_tests {
    use super::*;
    use std::sync::Mutex;

    /// Ordered event log shared by the recording entries below.
    /// Each entry names the effect, the flag word it carried and
    /// the table word the object held at that moment, so the
    /// table-word restoration is pinned to its position at the
    /// head of the order.
    static EVENTS: Mutex<Vec<String>> = Mutex::new(Vec::new());
    /// Serialises these tests, which share the recording entries.
    static TEST_LOCK: Mutex<()> = Mutex::new(());

    fn reset_events() {
        EVENTS.lock().unwrap().clear();
    }

    fn events() -> Vec<String> {
        EVENTS.lock().unwrap().clone()
    }

    fn table_word_of(owner: *mut BhkShapeRuntimeState) -> usize {
        // The recording entries only ever receive the live state
        // object the test built.
        unsafe { (*owner).vtable }
    }

    fn recording_gated_release(owner: *mut BhkShapeRuntimeState, flag: u32) {
        EVENTS.lock().unwrap().push(format!(
            "gated_release:flag={}:table={:x}",
            flag,
            table_word_of(owner)
        ));
    }

    fn recording_final_release(owner: *mut BhkShapeRuntimeState, flag: u32) {
        EVENTS.lock().unwrap().push(format!(
            "final_release:flag={}:table={:x}",
            flag,
            table_word_of(owner)
        ));
    }

    fn recording_counter_decrement(counter: &mut u32) {
        EVENTS
            .lock()
            .unwrap()
            .push("counter_decrement".to_string());
        decrement_bhk_instance_counter(counter);
    }

    fn recording_base_shape(owner: *mut BhkShapeRuntimeState) {
        EVENTS.lock().unwrap().push(format!(
            "base_shape:table={:x}",
            table_word_of(owner)
        ));
    }

    fn recording_base_convex_shape(owner: *mut BhkShapeRuntimeState) {
        EVENTS.lock().unwrap().push(format!(
            "base_convex_shape:table={:x}",
            table_word_of(owner)
        ));
    }

    fn slots() -> BhkShapeMemberTeardownSlots {
        BhkShapeMemberTeardownSlots {
            gated_release: recording_gated_release,
            final_release: recording_final_release,
        }
    }

    fn shape_base_hooks() -> BhkShapeTeardownHooks {
        BhkShapeTeardownHooks {
            decrement_instance_counter: recording_counter_decrement,
            base_destroy: recording_base_shape,
        }
    }

    fn convex_shape_base_hooks() -> BhkShapeTeardownHooks {
        BhkShapeTeardownHooks {
            decrement_instance_counter: recording_counter_decrement,
            base_destroy: recording_base_convex_shape,
        }
    }

    /// A state carrying a live member word and patterned
    /// unmodelled regions, under a stale table word.
    fn live_state(member: *mut u8) -> BhkShapeRuntimeState {
        let mut state = BhkShapeRuntimeState::new();
        state.vtable = 0xdead;
        state.reserved_0x04 = [0x11, 0x22, 0x33, 0x44];
        state.member_ptr_0x08 = member;
        state.reserved_0x0c = [0x55; 8];
        state
    }

    fn assert_unmodelled_regions_untouched(state: &BhkShapeRuntimeState) {
        assert_eq!(state.reserved_0x04, [0x11, 0x22, 0x33, 0x44]);
        assert_eq!(state.reserved_0x0c, [0x55; 8]);
    }

    /// Signature shared by all six named teardown entries.
    type DestroyFn = fn(
        &mut BhkShapeRuntimeState,
        &BhkShapeMemberTeardownSlots,
        &mut u32,
        &BhkShapeTeardownHooks,
    );

    /// Runs one class's full-order case: a live member word, a
    /// counter at 5, and the complete event order with the own
    /// table word visible inside every hook event.
    fn run_full_order(
        destroy: DestroyFn,
        hooks: &BhkShapeTeardownHooks,
        table_word: usize,
        table_hex: &str,
        base_label: &str,
    ) {
        reset_events();
        let mut member_block = 0_u32;
        let member = &mut member_block as *mut u32 as *mut u8;
        let mut state = live_state(member);
        let mut counter: u32 = 5;
        destroy(&mut state, &slots(), &mut counter, hooks);
        assert_eq!(
            events(),
            vec![
                format!("gated_release:flag=0:table={}", table_hex),
                format!("final_release:flag=1:table={}", table_hex),
                "counter_decrement".to_string(),
                format!("{}:table={}", base_label, table_hex),
            ]
        );
        assert_eq!(counter, 4);
        assert_eq!(state.vtable, table_word);
        assert_eq!(state.member_ptr_0x08, member);
        assert_unmodelled_regions_untouched(&state);
    }

    /// Runs one class's gate-off case: a null member word skips
    /// only the gated release; every other step is identical.
    fn run_gate_off(
        destroy: DestroyFn,
        hooks: &BhkShapeTeardownHooks,
        table_word: usize,
        table_hex: &str,
        base_label: &str,
    ) {
        reset_events();
        let mut state = live_state(ptr::null_mut());
        let mut counter: u32 = 5;
        destroy(&mut state, &slots(), &mut counter, hooks);
        assert_eq!(
            events(),
            vec![
                format!("final_release:flag=1:table={}", table_hex),
                "counter_decrement".to_string(),
                format!("{}:table={}", base_label, table_hex),
            ]
        );
        assert_eq!(counter, 4);
        assert_eq!(state.vtable, table_word);
        assert!(state.member_ptr_0x08.is_null());
        assert_unmodelled_regions_untouched(&state);
    }

    /// Runs one class's empty-state case: a null member word and
    /// a counter at zero, which the plain decrement wraps.
    fn run_empty_state(
        destroy: DestroyFn,
        hooks: &BhkShapeTeardownHooks,
        table_word: usize,
        table_hex: &str,
        base_label: &str,
    ) {
        reset_events();
        let mut state = BhkShapeRuntimeState::new();
        let mut counter: u32 = 0;
        destroy(&mut state, &slots(), &mut counter, hooks);
        assert_eq!(
            events(),
            vec![
                format!("final_release:flag=1:table={}", table_hex),
                "counter_decrement".to_string(),
                format!("{}:table={}", base_label, table_hex),
            ]
        );
        // The plain decrement wraps at zero.
        assert_eq!(counter, u32::MAX);
        assert_eq!(state.vtable, table_word);
    }

    #[test]
    fn bhk_transform_shape_destroy_runs_full_teardown_in_trace_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        run_full_order(
            destroy_bhk_transform_shape,
            &shape_base_hooks(),
            BHK_TRANSFORM_SHAPE_TABLE_WORD,
            "dfcfd4",
            "base_shape",
        );
    }

    #[test]
    fn bhk_transform_shape_destroy_with_null_member_skips_only_the_gated_release() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        run_gate_off(
            destroy_bhk_transform_shape,
            &shape_base_hooks(),
            BHK_TRANSFORM_SHAPE_TABLE_WORD,
            "dfcfd4",
            "base_shape",
        );
    }

    #[test]
    fn bhk_transform_shape_destroy_of_empty_state_wraps_counter_and_still_releases() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        run_empty_state(
            destroy_bhk_transform_shape,
            &shape_base_hooks(),
            BHK_TRANSFORM_SHAPE_TABLE_WORD,
            "dfcfd4",
            "base_shape",
        );
    }

    #[test]
    fn bhk_sphere_shape_destroy_runs_full_teardown_in_trace_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        run_full_order(
            destroy_bhk_sphere_shape,
            &convex_shape_base_hooks(),
            BHK_SPHERE_SHAPE_TABLE_WORD,
            "dce474",
            "base_convex_shape",
        );
    }

    #[test]
    fn bhk_sphere_shape_destroy_with_null_member_skips_only_the_gated_release() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        run_gate_off(
            destroy_bhk_sphere_shape,
            &convex_shape_base_hooks(),
            BHK_SPHERE_SHAPE_TABLE_WORD,
            "dce474",
            "base_convex_shape",
        );
    }

    #[test]
    fn bhk_sphere_shape_destroy_of_empty_state_wraps_counter_and_still_releases() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        run_empty_state(
            destroy_bhk_sphere_shape,
            &convex_shape_base_hooks(),
            BHK_SPHERE_SHAPE_TABLE_WORD,
            "dce474",
            "base_convex_shape",
        );
    }

    #[test]
    fn bhk_cylinder_shape_destroy_runs_full_teardown_in_trace_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        run_full_order(
            destroy_bhk_cylinder_shape,
            &convex_shape_base_hooks(),
            BHK_CYLINDER_SHAPE_TABLE_WORD,
            "e7b6ec",
            "base_convex_shape",
        );
    }

    #[test]
    fn bhk_cylinder_shape_destroy_with_null_member_skips_only_the_gated_release() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        run_gate_off(
            destroy_bhk_cylinder_shape,
            &convex_shape_base_hooks(),
            BHK_CYLINDER_SHAPE_TABLE_WORD,
            "e7b6ec",
            "base_convex_shape",
        );
    }

    #[test]
    fn bhk_cylinder_shape_destroy_of_empty_state_wraps_counter_and_still_releases() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        run_empty_state(
            destroy_bhk_cylinder_shape,
            &convex_shape_base_hooks(),
            BHK_CYLINDER_SHAPE_TABLE_WORD,
            "e7b6ec",
            "base_convex_shape",
        );
    }

    #[test]
    fn bhk_convex_vertices_shape_destroy_runs_full_teardown_in_trace_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        run_full_order(
            destroy_bhk_convex_vertices_shape,
            &convex_shape_base_hooks(),
            BHK_CONVEX_VERTICES_SHAPE_TABLE_WORD,
            "e7b7d4",
            "base_convex_shape",
        );
    }

    #[test]
    fn bhk_convex_vertices_shape_destroy_with_null_member_skips_only_the_gated_release() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        run_gate_off(
            destroy_bhk_convex_vertices_shape,
            &convex_shape_base_hooks(),
            BHK_CONVEX_VERTICES_SHAPE_TABLE_WORD,
            "e7b7d4",
            "base_convex_shape",
        );
    }

    #[test]
    fn bhk_convex_vertices_shape_destroy_of_empty_state_wraps_counter_and_still_releases() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        run_empty_state(
            destroy_bhk_convex_vertices_shape,
            &convex_shape_base_hooks(),
            BHK_CONVEX_VERTICES_SHAPE_TABLE_WORD,
            "e7b7d4",
            "base_convex_shape",
        );
    }

    #[test]
    fn bhk_convex_transform_shape_destroy_runs_full_teardown_in_trace_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        run_full_order(
            destroy_bhk_convex_transform_shape,
            &convex_shape_base_hooks(),
            BHK_CONVEX_TRANSFORM_SHAPE_TABLE_WORD,
            "e7b8b4",
            "base_convex_shape",
        );
    }

    #[test]
    fn bhk_convex_transform_shape_destroy_with_null_member_skips_only_the_gated_release() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        run_gate_off(
            destroy_bhk_convex_transform_shape,
            &convex_shape_base_hooks(),
            BHK_CONVEX_TRANSFORM_SHAPE_TABLE_WORD,
            "e7b8b4",
            "base_convex_shape",
        );
    }

    #[test]
    fn bhk_convex_transform_shape_destroy_of_empty_state_wraps_counter_and_still_releases() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        run_empty_state(
            destroy_bhk_convex_transform_shape,
            &convex_shape_base_hooks(),
            BHK_CONVEX_TRANSFORM_SHAPE_TABLE_WORD,
            "e7b8b4",
            "base_convex_shape",
        );
    }

    #[test]
    fn bhk_shape_collection_destroy_runs_full_teardown_in_trace_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        run_full_order(
            destroy_bhk_shape_collection,
            &shape_base_hooks(),
            BHK_SHAPE_COLLECTION_TABLE_WORD,
            "e3348c",
            "base_shape",
        );
    }

    #[test]
    fn bhk_shape_collection_destroy_with_null_member_skips_only_the_gated_release() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        run_gate_off(
            destroy_bhk_shape_collection,
            &shape_base_hooks(),
            BHK_SHAPE_COLLECTION_TABLE_WORD,
            "e3348c",
            "base_shape",
        );
    }

    #[test]
    fn bhk_shape_collection_destroy_of_empty_state_wraps_counter_and_still_releases() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        run_empty_state(
            destroy_bhk_shape_collection,
            &shape_base_hooks(),
            BHK_SHAPE_COLLECTION_TABLE_WORD,
            "e3348c",
            "base_shape",
        );
    }

    #[test]
    fn bhk_derived_shape_extents_match_the_deleting_wrappers() {
        // Each class's scalar deleting wrapper releases exactly
        // this many bytes under the deleting flag.
        assert_eq!(BHK_TRANSFORM_SHAPE_EXTENT, 0x14);
        assert_eq!(BHK_SPHERE_SHAPE_EXTENT, 0x14);
        assert_eq!(BHK_CYLINDER_SHAPE_EXTENT, 0x14);
        assert_eq!(BHK_CONVEX_VERTICES_SHAPE_EXTENT, 0x14);
        assert_eq!(BHK_CONVEX_TRANSFORM_SHAPE_EXTENT, 0x14);
        assert_eq!(BHK_SHAPE_COLLECTION_EXTENT, 0x14);
        // The six own table words are the distinct class words
        // the bodies restore.
        assert_eq!(BHK_TRANSFORM_SHAPE_TABLE_WORD, 0xdfcfd4);
        assert_eq!(BHK_SPHERE_SHAPE_TABLE_WORD, 0xdce474);
        assert_eq!(BHK_CYLINDER_SHAPE_TABLE_WORD, 0xe7b6ec);
        assert_eq!(BHK_CONVEX_VERTICES_SHAPE_TABLE_WORD, 0xe7b7d4);
        assert_eq!(BHK_CONVEX_TRANSFORM_SHAPE_TABLE_WORD, 0xe7b8b4);
        assert_eq!(BHK_SHAPE_COLLECTION_TABLE_WORD, 0xe3348c);
    }
}

// ----------------------------------------------------------------
// The shape phantom destructors.
//
// Two further destructor bodies of the same family follow the
// identical shape as the nine above: restore the object's own
// class table word at offset 0; run the shared member teardown;
// decrement the class's own global instance counter by one (a
// plain decrement of a 32-bit counter word, not an interlocked
// operation); then call the base class teardown. Neither body
// touches a member field directly, and both call the shared
// member teardown directly, so the same runtime state and the
// same parameterised destroy serve them, with a thin named
// entry per class. Both bodies call the same base teardown,
// the shape phantom base teardown.
//
// The simple shape phantom body restores table word 0xdce334,
// decrements the counter word at 0x10f32a0 and calls the shape
// phantom base teardown. The caching shape phantom body
// restores 0xe3314c, decrements the counter word at 0x1169150
// and calls the shape phantom base teardown. Each class's
// extent is 0x18 bytes, the size its scalar deleting wrapper
// releases when the deleting flag's bit zero is set; that
// release rides on the wrapper, not on these bodies.

/// Own class table word of the simple shape phantom class.
pub const BHK_SIMPLE_SHAPE_PHANTOM_TABLE_WORD: usize = 0xdce334;
/// Own class table word of the caching shape phantom class.
pub const BHK_CACHING_SHAPE_PHANTOM_TABLE_WORD: usize = 0xe3314c;

/// Extent of the simple shape phantom class: the size its
/// scalar deleting wrapper releases under the deleting flag.
pub const BHK_SIMPLE_SHAPE_PHANTOM_EXTENT: u32 = 0x18;
/// Extent of the caching shape phantom class.
pub const BHK_CACHING_SHAPE_PHANTOM_EXTENT: u32 = 0x18;

/// Teardown of the simple shape phantom class: restores its
/// own table word, runs the shared member teardown, decrements
/// the simple shape phantom instance counter through the hook
/// and runs the shape phantom base teardown hook.
pub fn destroy_bhk_simple_shape_phantom(
    state: &mut BhkShapeRuntimeState,
    slots: &BhkShapeMemberTeardownSlots,
    instance_counter: &mut u32,
    hooks: &BhkShapeTeardownHooks,
) {
    destroy_havok_shape(
        state,
        &BhkShapeTableWords {
            own_vtable: BHK_SIMPLE_SHAPE_PHANTOM_TABLE_WORD,
        },
        slots,
        instance_counter,
        hooks,
    );
}

/// Teardown of the caching shape phantom class: restores its
/// own table word, runs the shared member teardown, decrements
/// the caching shape phantom instance counter through the hook
/// and runs the shape phantom base teardown hook.
pub fn destroy_bhk_caching_shape_phantom(
    state: &mut BhkShapeRuntimeState,
    slots: &BhkShapeMemberTeardownSlots,
    instance_counter: &mut u32,
    hooks: &BhkShapeTeardownHooks,
) {
    destroy_havok_shape(
        state,
        &BhkShapeTableWords {
            own_vtable: BHK_CACHING_SHAPE_PHANTOM_TABLE_WORD,
        },
        slots,
        instance_counter,
        hooks,
    );
}

#[cfg(test)]
mod s2_r4c_bhk_dtor_tests {
    use super::*;
    use std::sync::Mutex;

    /// Ordered event log shared by the recording entries below.
    /// Each entry names the effect, the flag word it carried and
    /// the table word the object held at that moment, so the
    /// table-word restoration is pinned to its position at the
    /// head of the order.
    static EVENTS: Mutex<Vec<String>> = Mutex::new(Vec::new());
    /// Serialises these tests, which share the recording entries.
    static TEST_LOCK: Mutex<()> = Mutex::new(());

    fn reset_events() {
        EVENTS.lock().unwrap().clear();
    }

    fn events() -> Vec<String> {
        EVENTS.lock().unwrap().clone()
    }

    fn table_word_of(owner: *mut BhkShapeRuntimeState) -> usize {
        // The recording entries only ever receive the live state
        // object the test built.
        unsafe { (*owner).vtable }
    }

    fn recording_gated_release(owner: *mut BhkShapeRuntimeState, flag: u32) {
        EVENTS.lock().unwrap().push(format!(
            "gated_release:flag={}:table={:x}",
            flag,
            table_word_of(owner)
        ));
    }

    fn recording_final_release(owner: *mut BhkShapeRuntimeState, flag: u32) {
        EVENTS.lock().unwrap().push(format!(
            "final_release:flag={}:table={:x}",
            flag,
            table_word_of(owner)
        ));
    }

    fn recording_counter_decrement(counter: &mut u32) {
        EVENTS
            .lock()
            .unwrap()
            .push("counter_decrement".to_string());
        decrement_bhk_instance_counter(counter);
    }

    fn recording_base_shape_phantom(owner: *mut BhkShapeRuntimeState) {
        EVENTS.lock().unwrap().push(format!(
            "base_shape_phantom:table={:x}",
            table_word_of(owner)
        ));
    }

    fn slots() -> BhkShapeMemberTeardownSlots {
        BhkShapeMemberTeardownSlots {
            gated_release: recording_gated_release,
            final_release: recording_final_release,
        }
    }

    fn shape_phantom_base_hooks() -> BhkShapeTeardownHooks {
        BhkShapeTeardownHooks {
            decrement_instance_counter: recording_counter_decrement,
            base_destroy: recording_base_shape_phantom,
        }
    }

    /// A state carrying a live member word and patterned
    /// unmodelled regions, under a stale table word.
    fn live_state(member: *mut u8) -> BhkShapeRuntimeState {
        let mut state = BhkShapeRuntimeState::new();
        state.vtable = 0xdead;
        state.reserved_0x04 = [0x11, 0x22, 0x33, 0x44];
        state.member_ptr_0x08 = member;
        state.reserved_0x0c = [0x55; 8];
        state
    }

    fn assert_unmodelled_regions_untouched(state: &BhkShapeRuntimeState) {
        assert_eq!(state.reserved_0x04, [0x11, 0x22, 0x33, 0x44]);
        assert_eq!(state.reserved_0x0c, [0x55; 8]);
    }

    /// Signature shared by both named teardown entries.
    type DestroyFn = fn(
        &mut BhkShapeRuntimeState,
        &BhkShapeMemberTeardownSlots,
        &mut u32,
        &BhkShapeTeardownHooks,
    );

    /// Runs one class's full-order case: a live member word, a
    /// counter at 5, and the complete event order with the own
    /// table word visible inside every hook event.
    fn run_full_order(
        destroy: DestroyFn,
        table_word: usize,
        table_hex: &str,
    ) {
        reset_events();
        let mut member_block = 0_u32;
        let member = &mut member_block as *mut u32 as *mut u8;
        let mut state = live_state(member);
        let mut counter: u32 = 5;
        destroy(
            &mut state,
            &slots(),
            &mut counter,
            &shape_phantom_base_hooks(),
        );
        assert_eq!(
            events(),
            vec![
                format!("gated_release:flag=0:table={}", table_hex),
                format!("final_release:flag=1:table={}", table_hex),
                "counter_decrement".to_string(),
                format!("base_shape_phantom:table={}", table_hex),
            ]
        );
        assert_eq!(counter, 4);
        assert_eq!(state.vtable, table_word);
        assert_eq!(state.member_ptr_0x08, member);
        assert_unmodelled_regions_untouched(&state);
    }

    /// Runs one class's gate-off case: a null member word skips
    /// only the gated release; every other step is identical.
    fn run_gate_off(destroy: DestroyFn, table_word: usize, table_hex: &str) {
        reset_events();
        let mut state = live_state(ptr::null_mut());
        let mut counter: u32 = 5;
        destroy(
            &mut state,
            &slots(),
            &mut counter,
            &shape_phantom_base_hooks(),
        );
        assert_eq!(
            events(),
            vec![
                format!("final_release:flag=1:table={}", table_hex),
                "counter_decrement".to_string(),
                format!("base_shape_phantom:table={}", table_hex),
            ]
        );
        assert_eq!(counter, 4);
        assert_eq!(state.vtable, table_word);
        assert!(state.member_ptr_0x08.is_null());
        assert_unmodelled_regions_untouched(&state);
    }

    /// Runs one class's empty-state case: a null member word and
    /// a counter at zero, which the plain decrement wraps.
    fn run_empty_state(destroy: DestroyFn, table_word: usize, table_hex: &str) {
        reset_events();
        let mut state = BhkShapeRuntimeState::new();
        let mut counter: u32 = 0;
        destroy(
            &mut state,
            &slots(),
            &mut counter,
            &shape_phantom_base_hooks(),
        );
        assert_eq!(
            events(),
            vec![
                format!("final_release:flag=1:table={}", table_hex),
                "counter_decrement".to_string(),
                format!("base_shape_phantom:table={}", table_hex),
            ]
        );
        // The plain decrement wraps at zero.
        assert_eq!(counter, u32::MAX);
        assert_eq!(state.vtable, table_word);
    }

    #[test]
    fn bhk_simple_shape_phantom_destroy_runs_full_teardown_in_trace_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        run_full_order(
            destroy_bhk_simple_shape_phantom,
            BHK_SIMPLE_SHAPE_PHANTOM_TABLE_WORD,
            "dce334",
        );
    }

    #[test]
    fn bhk_simple_shape_phantom_destroy_with_null_member_skips_only_the_gated_release() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        run_gate_off(
            destroy_bhk_simple_shape_phantom,
            BHK_SIMPLE_SHAPE_PHANTOM_TABLE_WORD,
            "dce334",
        );
    }

    #[test]
    fn bhk_simple_shape_phantom_destroy_of_empty_state_wraps_counter_and_still_releases() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        run_empty_state(
            destroy_bhk_simple_shape_phantom,
            BHK_SIMPLE_SHAPE_PHANTOM_TABLE_WORD,
            "dce334",
        );
    }

    #[test]
    fn bhk_caching_shape_phantom_destroy_runs_full_teardown_in_trace_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        run_full_order(
            destroy_bhk_caching_shape_phantom,
            BHK_CACHING_SHAPE_PHANTOM_TABLE_WORD,
            "e3314c",
        );
    }

    #[test]
    fn bhk_caching_shape_phantom_destroy_with_null_member_skips_only_the_gated_release() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        run_gate_off(
            destroy_bhk_caching_shape_phantom,
            BHK_CACHING_SHAPE_PHANTOM_TABLE_WORD,
            "e3314c",
        );
    }

    #[test]
    fn bhk_caching_shape_phantom_destroy_of_empty_state_wraps_counter_and_still_releases() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        run_empty_state(
            destroy_bhk_caching_shape_phantom,
            BHK_CACHING_SHAPE_PHANTOM_TABLE_WORD,
            "e3314c",
        );
    }

    #[test]
    fn bhk_shape_phantom_extents_match_the_deleting_wrappers() {
        // Each class's scalar deleting wrapper releases exactly
        // this many bytes under the deleting flag.
        assert_eq!(BHK_SIMPLE_SHAPE_PHANTOM_EXTENT, 0x18);
        assert_eq!(BHK_CACHING_SHAPE_PHANTOM_EXTENT, 0x18);
        // The two own table words are the distinct class words
        // the bodies restore.
        assert_eq!(BHK_SIMPLE_SHAPE_PHANTOM_TABLE_WORD, 0xdce334);
        assert_eq!(BHK_CACHING_SHAPE_PHANTOM_TABLE_WORD, 0xe3314c);
    }
}

// ----------------------------------------------------------------
// The constraint and rigid body destructors.
//
// The limited hinge constraint body follows the identical shape
// as the eleven above: restore the object's own class table word
// at offset 0; run the shared member teardown; decrement the
// class's own global instance counter by one (a plain decrement
// of a 32-bit counter word, not an interlocked operation); then
// call the base class teardown. It restores table word 0xe3443c,
// decrements the counter word at 0x10f3340 and calls the
// constraint base teardown. Its extent is 0x10 bytes, the size
// its scalar deleting wrapper releases when the deleting flag's
// bit zero is set; that release rides on the wrapper, not on
// this body. The same runtime state and the same parameterised
// destroy serve it, with a thin named entry.
//
// The rigid body template body differs. It restores table word
// 0xe36b44, then runs a variant member teardown: first a teardown
// call on the sub-object at offset 0x14 (the call receives the
// address of that sub-object, not the word stored there), then a
// tail jump into the shared member teardown above, so the gated
// and final releases follow the offset-0x14 call. Only after the
// whole variant teardown does the body decrement the counter
// word at 0x10f33b0 (a plain decrement, as above), and its last
// step calls the rigid body base teardown. Its deleting wrapper
// has no fixed extent: under the deleting flag, and only for a
// non-null object, it reads the allocation size byte stored one
// byte before the object and releases the allocation starting
// that many bytes before the object through the memory manager
// free entry. That wrapper is modelled explicitly below.

/// Own class table word of the limited hinge constraint class.
pub const BHK_LIMITED_HINGE_CONSTRAINT_TABLE_WORD: usize = 0xe3443c;
/// Own class table word of the rigid body template class.
pub const BHK_RIGID_BODY_T_TABLE_WORD: usize = 0xe36b44;

/// Extent of the limited hinge constraint class: the size its
/// scalar deleting wrapper releases under the deleting flag.
pub const BHK_LIMITED_HINGE_CONSTRAINT_EXTENT: u32 = 0x10;

/// Canon offset of the rigid body template sub-object whose
/// address the variant member teardown passes to its teardown
/// call before the shared member teardown runs.
pub const BHK_RIGID_BODY_T_MEMBER_OFFSET: usize = 0x14;

/// Teardown of the limited hinge constraint class: restores its
/// own table word, runs the shared member teardown, decrements
/// the limited hinge constraint instance counter through the
/// hook and runs the constraint base teardown hook.
pub fn destroy_bhk_limited_hinge_constraint(
    state: &mut BhkShapeRuntimeState,
    slots: &BhkShapeMemberTeardownSlots,
    instance_counter: &mut u32,
    hooks: &BhkShapeTeardownHooks,
) {
    destroy_havok_shape(
        state,
        &BhkShapeTableWords {
            own_vtable: BHK_LIMITED_HINGE_CONSTRAINT_TABLE_WORD,
        },
        slots,
        instance_counter,
        hooks,
    );
}

/// Signature of the rigid body template sub-object teardown.
/// The entry receives the address of the sub-object at offset
/// 0x14 of the owner object; the original passes that address,
/// not the word stored there.
pub type BhkRigidBodyMemberTeardownFn = fn(*mut u8);

/// Signature of a base class teardown run as the rigid body
/// template body's last step. The entry receives the owner
/// object.
pub type BhkRigidBodyBaseDestroyFn = fn(*mut BhkShapeRuntimeState);

/// The caller-supplied hooks for the rigid body template
/// teardown, one per distinct external effect in its trace.
pub struct BhkRigidBodyTeardownHooks {
    /// The sub-object teardown at offset 0x14, run before the
    /// shared member teardown.
    pub member_teardown: BhkRigidBodyMemberTeardownFn,
    /// The per-class instance counter decrement, run after the
    /// whole variant member teardown.
    pub decrement_instance_counter: BhkInstanceCounterDecrementFn,
    /// The base class teardown, run as the body's last step.
    pub base_destroy: BhkRigidBodyBaseDestroyFn,
}

/// The variant member teardown of the rigid body template
/// class. The steps run in exactly this order:
///
/// 1. The sub-object teardown runs on the address of the
///    sub-object at offset 0x14.
/// 2. The shared member teardown runs (the original reaches it
///    by a tail jump, which is why the counter decrement and
///    the base call in the body run only after both releases).
pub fn teardown_rigid_body_members(
    state: &mut BhkShapeRuntimeState,
    member_teardown: BhkRigidBodyMemberTeardownFn,
    slots: &BhkShapeMemberTeardownSlots,
) {
    // The original computes the sub-object address from the
    // object base and the canon offset; the model does the
    // same. The address is passed on, never dereferenced here.
    let member_address = (state as *mut BhkShapeRuntimeState as *mut u8)
        .wrapping_add(BHK_RIGID_BODY_T_MEMBER_OFFSET);
    member_teardown(member_address);
    teardown_havok_shape_members(state, slots);
}

/// Teardown of the rigid body template class. The steps run in
/// exactly this order:
///
/// 1. The own class table word is restored at offset 0.
/// 2. The variant member teardown runs: the offset-0x14
///    sub-object teardown, then the shared member teardown.
/// 3. The per-class instance counter decrement hook runs on
///    the caller-supplied counter word.
/// 4. The base teardown hook runs.
///
/// No member slot is ever written.
pub fn destroy_bhk_rigid_body_t(
    state: &mut BhkShapeRuntimeState,
    slots: &BhkShapeMemberTeardownSlots,
    instance_counter: &mut u32,
    hooks: &BhkRigidBodyTeardownHooks,
) {
    state.vtable = BHK_RIGID_BODY_T_TABLE_WORD;
    teardown_rigid_body_members(state, hooks.member_teardown, slots);
    (hooks.decrement_instance_counter)(instance_counter);
    (hooks.base_destroy)(state);
}

/// Signature of the memory manager free entry used by the
/// rigid body template deleting wrapper. The entry receives
/// the allocation base pointer (the object pointer lowered by
/// the allocation size byte) and that size byte.
pub type BhkManagerFreeFn = fn(*mut u8, u8);

/// The deleting wrapper of the rigid body template class. The
/// steps run in exactly this order:
///
/// 1. The destructor body runs on the object.
/// 2. Only when bit zero of the deleting flag is set and the
///    object pointer is non-null, the allocation size byte
///    stored one byte before the object (`alloc_header_byte`,
///    read by the caller at that position) is used to lower
///    the object pointer, and the manager free entry runs on
///    the lowered pointer with that byte.
///
/// The wrapper returns the object pointer. In the original the
/// body runs before the null test, so a null object pointer is
/// undefined there; this model runs the body only for a
/// non-null object and guarantees the free-side gate exactly.
pub fn destroy_bhk_rigid_body_t_deleting(
    state: *mut BhkShapeRuntimeState,
    deleting_flag: u32,
    alloc_header_byte: u8,
    slots: &BhkShapeMemberTeardownSlots,
    instance_counter: &mut u32,
    hooks: &BhkRigidBodyTeardownHooks,
    manager_free: BhkManagerFreeFn,
) -> *mut BhkShapeRuntimeState {
    if !state.is_null() {
        // The wrapper only ever receives the live state object
        // its caller owns.
        let state_ref = unsafe { &mut *state };
        destroy_bhk_rigid_body_t(state_ref, slots, instance_counter, hooks);
        if deleting_flag & 1 != 0 {
            let allocation_base =
                (state as *mut u8).wrapping_sub(alloc_header_byte as usize);
            manager_free(allocation_base, alloc_header_byte);
        }
    }
    state
}

#[cfg(test)]
mod s2_r4d_bhk_dtor_tests {
    use super::*;
    use std::sync::Mutex;

    /// Ordered event log shared by the recording entries below.
    /// Each entry names the effect, the flag word it carried and
    /// the table word the object held at that moment, so the
    /// table-word restoration is pinned to its position at the
    /// head of the order.
    static EVENTS: Mutex<Vec<String>> = Mutex::new(Vec::new());
    /// Serialises these tests, which share the recording entries.
    static TEST_LOCK: Mutex<()> = Mutex::new(());

    fn reset_events() {
        EVENTS.lock().unwrap().clear();
    }

    fn events() -> Vec<String> {
        EVENTS.lock().unwrap().clone()
    }

    fn table_word_of(owner: *mut BhkShapeRuntimeState) -> usize {
        // The recording entries only ever receive the live state
        // object the test built.
        unsafe { (*owner).vtable }
    }

    fn recording_gated_release(owner: *mut BhkShapeRuntimeState, flag: u32) {
        EVENTS.lock().unwrap().push(format!(
            "gated_release:flag={}:table={:x}",
            flag,
            table_word_of(owner)
        ));
    }

    fn recording_final_release(owner: *mut BhkShapeRuntimeState, flag: u32) {
        EVENTS.lock().unwrap().push(format!(
            "final_release:flag={}:table={:x}",
            flag,
            table_word_of(owner)
        ));
    }

    fn recording_counter_decrement(counter: &mut u32) {
        EVENTS
            .lock()
            .unwrap()
            .push("counter_decrement".to_string());
        decrement_bhk_instance_counter(counter);
    }

    fn recording_base_constraint(owner: *mut BhkShapeRuntimeState) {
        EVENTS.lock().unwrap().push(format!(
            "base_constraint:table={:x}",
            table_word_of(owner)
        ));
    }

    fn recording_base_rigid_body(owner: *mut BhkShapeRuntimeState) {
        EVENTS.lock().unwrap().push(format!(
            "base_rigid_body:table={:x}",
            table_word_of(owner)
        ));
    }

    /// Records the sub-object teardown. The event carries the
    /// offset of the received address from the owner object,
    /// recovered from the owner pointer the test stashes in the
    /// log setup; here the address itself is checked by the
    /// tests through the recorded difference to the object base
    /// kept in OWNER_BASE.
    static OWNER_BASE: Mutex<usize> = Mutex::new(0);

    fn recording_member_teardown(member_address: *mut u8) {
        let base = *OWNER_BASE.lock().unwrap();
        EVENTS.lock().unwrap().push(format!(
            "member_teardown:offset={:x}",
            (member_address as usize).wrapping_sub(base)
        ));
    }

    fn recording_manager_free(allocation_base: *mut u8, header_byte: u8) {
        let owner = *OWNER_BASE.lock().unwrap();
        EVENTS.lock().unwrap().push(format!(
            "manager_free:header={:x}:base_delta={}",
            header_byte,
            (owner as isize).wrapping_sub(allocation_base as isize)
        ));
    }

    fn slots() -> BhkShapeMemberTeardownSlots {
        BhkShapeMemberTeardownSlots {
            gated_release: recording_gated_release,
            final_release: recording_final_release,
        }
    }

    fn constraint_hooks() -> BhkShapeTeardownHooks {
        BhkShapeTeardownHooks {
            decrement_instance_counter: recording_counter_decrement,
            base_destroy: recording_base_constraint,
        }
    }

    fn rigid_body_hooks() -> BhkRigidBodyTeardownHooks {
        BhkRigidBodyTeardownHooks {
            member_teardown: recording_member_teardown,
            decrement_instance_counter: recording_counter_decrement,
            base_destroy: recording_base_rigid_body,
        }
    }

    /// A state carrying a live member word and patterned
    /// unmodelled regions, under a stale table word.
    fn live_state(member: *mut u8) -> BhkShapeRuntimeState {
        let mut state = BhkShapeRuntimeState::new();
        state.vtable = 0xdead;
        state.reserved_0x04 = [0x11, 0x22, 0x33, 0x44];
        state.member_ptr_0x08 = member;
        state.reserved_0x0c = [0x55; 8];
        state
    }

    fn assert_unmodelled_regions_untouched(state: &BhkShapeRuntimeState) {
        assert_eq!(state.reserved_0x04, [0x11, 0x22, 0x33, 0x44]);
        assert_eq!(state.reserved_0x0c, [0x55; 8]);
    }

    #[test]
    fn bhk_limited_hinge_constraint_destroy_runs_full_teardown_in_trace_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut member_block = 0_u32;
        let member = &mut member_block as *mut u32 as *mut u8;
        let mut state = live_state(member);
        let mut counter: u32 = 5;
        destroy_bhk_limited_hinge_constraint(
            &mut state,
            &slots(),
            &mut counter,
            &constraint_hooks(),
        );
        assert_eq!(
            events(),
            vec![
                "gated_release:flag=0:table=e3443c".to_string(),
                "final_release:flag=1:table=e3443c".to_string(),
                "counter_decrement".to_string(),
                "base_constraint:table=e3443c".to_string(),
            ]
        );
        assert_eq!(counter, 4);
        assert_eq!(state.vtable, BHK_LIMITED_HINGE_CONSTRAINT_TABLE_WORD);
        assert_eq!(state.member_ptr_0x08, member);
        assert_unmodelled_regions_untouched(&state);
    }

    #[test]
    fn bhk_limited_hinge_constraint_destroy_with_null_member_skips_only_the_gated_release() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = live_state(ptr::null_mut());
        let mut counter: u32 = 5;
        destroy_bhk_limited_hinge_constraint(
            &mut state,
            &slots(),
            &mut counter,
            &constraint_hooks(),
        );
        assert_eq!(
            events(),
            vec![
                "final_release:flag=1:table=e3443c".to_string(),
                "counter_decrement".to_string(),
                "base_constraint:table=e3443c".to_string(),
            ]
        );
        assert_eq!(counter, 4);
        assert_eq!(state.vtable, BHK_LIMITED_HINGE_CONSTRAINT_TABLE_WORD);
        assert!(state.member_ptr_0x08.is_null());
        assert_unmodelled_regions_untouched(&state);
    }

    #[test]
    fn bhk_limited_hinge_constraint_destroy_of_empty_state_wraps_counter_and_still_releases() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = BhkShapeRuntimeState::new();
        let mut counter: u32 = 0;
        destroy_bhk_limited_hinge_constraint(
            &mut state,
            &slots(),
            &mut counter,
            &constraint_hooks(),
        );
        assert_eq!(
            events(),
            vec![
                "final_release:flag=1:table=e3443c".to_string(),
                "counter_decrement".to_string(),
                "base_constraint:table=e3443c".to_string(),
            ]
        );
        // The plain decrement wraps at zero.
        assert_eq!(counter, u32::MAX);
        assert_eq!(state.vtable, BHK_LIMITED_HINGE_CONSTRAINT_TABLE_WORD);
    }

    #[test]
    fn bhk_rigid_body_t_destroy_runs_member_teardown_before_shared_teardown() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut member_block = 0_u32;
        let member = &mut member_block as *mut u32 as *mut u8;
        let mut state = live_state(member);
        *OWNER_BASE.lock().unwrap() = &state as *const BhkShapeRuntimeState as usize;
        let mut counter: u32 = 5;
        destroy_bhk_rigid_body_t(&mut state, &slots(), &mut counter, &rigid_body_hooks());
        assert_eq!(
            events(),
            vec![
                "member_teardown:offset=14".to_string(),
                "gated_release:flag=0:table=e36b44".to_string(),
                "final_release:flag=1:table=e36b44".to_string(),
                "counter_decrement".to_string(),
                "base_rigid_body:table=e36b44".to_string(),
            ]
        );
        assert_eq!(counter, 4);
        assert_eq!(state.vtable, BHK_RIGID_BODY_T_TABLE_WORD);
        assert_eq!(state.member_ptr_0x08, member);
        assert_unmodelled_regions_untouched(&state);
    }

    #[test]
    fn bhk_rigid_body_t_destroy_with_null_member_still_runs_member_teardown_first() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = live_state(ptr::null_mut());
        *OWNER_BASE.lock().unwrap() = &state as *const BhkShapeRuntimeState as usize;
        let mut counter: u32 = 5;
        destroy_bhk_rigid_body_t(&mut state, &slots(), &mut counter, &rigid_body_hooks());
        assert_eq!(
            events(),
            vec![
                "member_teardown:offset=14".to_string(),
                "final_release:flag=1:table=e36b44".to_string(),
                "counter_decrement".to_string(),
                "base_rigid_body:table=e36b44".to_string(),
            ]
        );
        assert_eq!(counter, 4);
        assert_eq!(state.vtable, BHK_RIGID_BODY_T_TABLE_WORD);
        assert!(state.member_ptr_0x08.is_null());
        assert_unmodelled_regions_untouched(&state);
    }

    #[test]
    fn bhk_rigid_body_t_destroy_of_empty_state_wraps_counter_and_still_releases() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = BhkShapeRuntimeState::new();
        *OWNER_BASE.lock().unwrap() = &state as *const BhkShapeRuntimeState as usize;
        let mut counter: u32 = 0;
        destroy_bhk_rigid_body_t(&mut state, &slots(), &mut counter, &rigid_body_hooks());
        assert_eq!(
            events(),
            vec![
                "member_teardown:offset=14".to_string(),
                "final_release:flag=1:table=e36b44".to_string(),
                "counter_decrement".to_string(),
                "base_rigid_body:table=e36b44".to_string(),
            ]
        );
        // The plain decrement wraps at zero.
        assert_eq!(counter, u32::MAX);
        assert_eq!(state.vtable, BHK_RIGID_BODY_T_TABLE_WORD);
    }

    #[test]
    fn bhk_rigid_body_t_deleting_wrapper_frees_from_the_header_byte() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        for header in [0x10_u8, 0x24_u8] {
            reset_events();
            let mut member_block = 0_u32;
            let member = &mut member_block as *mut u32 as *mut u8;
            let mut state = live_state(member);
            *OWNER_BASE.lock().unwrap() =
                &state as *const BhkShapeRuntimeState as usize;
            let mut counter: u32 = 5;
            let returned = destroy_bhk_rigid_body_t_deleting(
                &mut state,
                1,
                header,
                &slots(),
                &mut counter,
                &rigid_body_hooks(),
                recording_manager_free,
            );
            assert_eq!(
                returned as usize,
                *OWNER_BASE.lock().unwrap()
            );
            assert_eq!(
                events(),
                vec![
                    "member_teardown:offset=14".to_string(),
                    "gated_release:flag=0:table=e36b44".to_string(),
                    "final_release:flag=1:table=e36b44".to_string(),
                    "counter_decrement".to_string(),
                    "base_rigid_body:table=e36b44".to_string(),
                    format!(
                        "manager_free:header={:x}:base_delta={}",
                        header, header
                    ),
                ]
            );
            assert_eq!(counter, 4);
        }
    }

    #[test]
    fn bhk_rigid_body_t_deleting_wrapper_without_flag_runs_body_without_free() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut member_block = 0_u32;
        let member = &mut member_block as *mut u32 as *mut u8;
        let mut state = live_state(member);
        *OWNER_BASE.lock().unwrap() = &state as *const BhkShapeRuntimeState as usize;
        let mut counter: u32 = 5;
        destroy_bhk_rigid_body_t_deleting(
            &mut state,
            0,
            0x10,
            &slots(),
            &mut counter,
            &rigid_body_hooks(),
            recording_manager_free,
        );
        assert_eq!(
            events(),
            vec![
                "member_teardown:offset=14".to_string(),
                "gated_release:flag=0:table=e36b44".to_string(),
                "final_release:flag=1:table=e36b44".to_string(),
                "counter_decrement".to_string(),
                "base_rigid_body:table=e36b44".to_string(),
            ]
        );
        assert_eq!(counter, 4);
    }

    #[test]
    fn bhk_rigid_body_t_deleting_wrapper_with_null_object_frees_nothing() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        *OWNER_BASE.lock().unwrap() = 0;
        let mut counter: u32 = 5;
        let returned = destroy_bhk_rigid_body_t_deleting(
            ptr::null_mut(),
            1,
            0x10,
            &slots(),
            &mut counter,
            &rigid_body_hooks(),
            recording_manager_free,
        );
        assert!(returned.is_null());
        // No body effect and no free run for a null object; the
        // counter is untouched because the body never ran.
        assert_eq!(events(), Vec::<String>::new());
        assert_eq!(counter, 5);
    }

    #[test]
    fn bhk_r4d_extents_and_table_words_match_the_wrappers() {
        // The limited hinge constraint's scalar deleting wrapper
        // releases exactly this many bytes under the deleting
        // flag; the rigid body template wrapper is variable-size
        // and has no fixed extent constant.
        assert_eq!(BHK_LIMITED_HINGE_CONSTRAINT_EXTENT, 0x10);
        assert_eq!(BHK_LIMITED_HINGE_CONSTRAINT_TABLE_WORD, 0xe3443c);
        assert_eq!(BHK_RIGID_BODY_T_TABLE_WORD, 0xe36b44);
        assert_eq!(BHK_RIGID_BODY_T_MEMBER_OFFSET, 0x14);
    }
}

// ----------------------------------------------------------------
// The list and mopp tree shape destructors.
//
// Two further destructor bodies of the same family follow the
// identical shape as the bodies above: restore the object's own
// class table word at offset 0; run the shared member teardown;
// decrement the class's own global instance counter by one (a
// plain decrement of a 32-bit counter word, not an interlocked
// operation); then call the base class teardown. The bodies
// touch no member field directly: every member-side effect lives
// inside the shared teardown.
//
// The two classes differ only in the values they carry: the
// convex list shape body restores table word 0xe7ba74,
// decrements the counter word at 0x1169268 and calls the convex
// shape teardown (modelled above as `destroy_bhk_convex_shape`);
// the mopp bounding-volume tree shape body restores table
// word 0xe7b11c, decrements the counter word at 0x1169204 and
// calls the bounding-volume tree shape teardown (modelled above
// as `destroy_bhk_bv_tree_shape`). Both bases are therefore
// existing destroys of this module, called here, not remodelled.
// Each class's extent is 0x14 bytes, the size its scalar
// deleting wrapper releases when the deleting flag's bit zero
// is set; that release rides on the wrapper, not on these
// bodies.

/// Own class table word of the convex list shape class.
pub const BHK_CONVEX_LIST_SHAPE_TABLE_WORD: usize = 0xe7ba74;
/// Own class table word of the mopp bounding-volume tree
/// shape class.
pub const BHK_MOPP_BV_TREE_SHAPE_TABLE_WORD: usize = 0xe7b11c;

/// Extent of the convex list shape class: the size its scalar
/// deleting wrapper releases under the deleting flag.
pub const BHK_CONVEX_LIST_SHAPE_EXTENT: u32 = 0x14;
/// Extent of the mopp bounding-volume tree shape class.
pub const BHK_MOPP_BV_TREE_SHAPE_EXTENT: u32 = 0x14;

/// Teardown of the convex list shape class: restores its own
/// table word, runs the shared member teardown, decrements the
/// convex list shape instance counter through the hook and runs
/// the convex shape base teardown hook.
pub fn destroy_bhk_convex_list_shape(
    state: &mut BhkShapeRuntimeState,
    slots: &BhkShapeMemberTeardownSlots,
    instance_counter: &mut u32,
    hooks: &BhkShapeTeardownHooks,
) {
    destroy_havok_shape(
        state,
        &BhkShapeTableWords {
            own_vtable: BHK_CONVEX_LIST_SHAPE_TABLE_WORD,
        },
        slots,
        instance_counter,
        hooks,
    );
}

/// Teardown of the mopp bounding-volume tree shape class:
/// restores its own table word, runs the shared member
/// teardown, decrements the mopp tree shape instance
/// counter through the hook and runs the bounding-volume tree
/// shape base teardown hook.
pub fn destroy_bhk_mopp_bv_tree_shape(
    state: &mut BhkShapeRuntimeState,
    slots: &BhkShapeMemberTeardownSlots,
    instance_counter: &mut u32,
    hooks: &BhkShapeTeardownHooks,
) {
    destroy_havok_shape(
        state,
        &BhkShapeTableWords {
            own_vtable: BHK_MOPP_BV_TREE_SHAPE_TABLE_WORD,
        },
        slots,
        instance_counter,
        hooks,
    );
}

#[cfg(test)]
mod s2_m7_bhk_dtor_tests {
    use super::*;
    use std::sync::Mutex;

    /// Ordered event log shared by the recording entries below.
    /// Each entry names the effect, the flag word it carried
    /// and the table word the object held at that moment, so
    /// the table-word restoration is pinned to its position at
    /// the head of the order.
    static EVENTS: Mutex<Vec<String>> = Mutex::new(Vec::new());
    /// Serialises these tests, which share the recording
    /// entries.
    static TEST_LOCK: Mutex<()> = Mutex::new(());
    /// The base class's own instance counter, for the tests
    /// whose base hook runs an existing destroy of this module.
    static BASE_COUNTER: Mutex<u32> = Mutex::new(0);

    fn reset_events() {
        EVENTS.lock().unwrap().clear();
    }

    fn events() -> Vec<String> {
        EVENTS.lock().unwrap().clone()
    }

    fn table_word_of(owner: *mut BhkShapeRuntimeState) -> usize {
        // The recording entries only ever receive the live
        // state object the test built.
        unsafe { (*owner).vtable }
    }

    fn recording_gated_release(owner: *mut BhkShapeRuntimeState, flag: u32) {
        EVENTS.lock().unwrap().push(format!(
            "gated_release:flag={}:table={:x}",
            flag,
            table_word_of(owner)
        ));
    }

    fn recording_final_release(owner: *mut BhkShapeRuntimeState, flag: u32) {
        EVENTS.lock().unwrap().push(format!(
            "final_release:flag={}:table={:x}",
            flag,
            table_word_of(owner)
        ));
    }

    fn recording_counter_decrement(counter: &mut u32) {
        EVENTS
            .lock()
            .unwrap()
            .push("counter_decrement".to_string());
        decrement_bhk_instance_counter(counter);
    }

    fn recording_base_counter_decrement(counter: &mut u32) {
        EVENTS
            .lock()
            .unwrap()
            .push("base_counter_decrement".to_string());
        decrement_bhk_instance_counter(counter);
    }

    fn recording_base_convex_shape(owner: *mut BhkShapeRuntimeState) {
        EVENTS.lock().unwrap().push(format!(
            "base_convex_shape:table={:x}",
            table_word_of(owner)
        ));
    }

    fn recording_base_bv_tree_shape(owner: *mut BhkShapeRuntimeState) {
        EVENTS.lock().unwrap().push(format!(
            "base_bv_tree_shape:table={:x}",
            table_word_of(owner)
        ));
    }

    fn recording_base_gated_release(
        owner: *mut BhkShapeRuntimeState,
        flag: u32,
    ) {
        EVENTS.lock().unwrap().push(format!(
            "base_gated_release:flag={}:table={:x}",
            flag,
            table_word_of(owner)
        ));
    }

    fn recording_base_final_release(
        owner: *mut BhkShapeRuntimeState,
        flag: u32,
    ) {
        EVENTS.lock().unwrap().push(format!(
            "base_final_release:flag={}:table={:x}",
            flag,
            table_word_of(owner)
        ));
    }

    fn recording_base_sphere_rep_shape(owner: *mut BhkShapeRuntimeState) {
        EVENTS.lock().unwrap().push(format!(
            "base_sphere_rep_shape:table={:x}",
            table_word_of(owner)
        ));
    }

    fn recording_base_shape(owner: *mut BhkShapeRuntimeState) {
        EVENTS.lock().unwrap().push(format!(
            "base_shape:table={:x}",
            table_word_of(owner)
        ));
    }

    /// The base hook of the convex list shape, wired to the
    /// existing convex shape destroy of this module, exactly
    /// as the original body calls its base body.
    fn base_via_convex_shape_destroy(owner: *mut BhkShapeRuntimeState) {
        let mut counter = BASE_COUNTER.lock().unwrap();
        // The hook only ever receives the live state object
        // the test built.
        let state = unsafe { &mut *owner };
        destroy_bhk_convex_shape(
            state,
            &BhkShapeMemberTeardownSlots {
                gated_release: recording_base_gated_release,
                final_release: recording_base_final_release,
            },
            &mut counter,
            &BhkShapeTeardownHooks {
                decrement_instance_counter: recording_base_counter_decrement,
                base_destroy: recording_base_sphere_rep_shape,
            },
        );
    }

    /// The base hook of the mopp tree shape, wired to the
    /// existing bounding-volume tree shape destroy of this
    /// module, exactly as the original body calls its base
    /// body.
    fn base_via_bv_tree_shape_destroy(owner: *mut BhkShapeRuntimeState) {
        let mut counter = BASE_COUNTER.lock().unwrap();
        // The hook only ever receives the live state object
        // the test built.
        let state = unsafe { &mut *owner };
        destroy_bhk_bv_tree_shape(
            state,
            &BhkShapeMemberTeardownSlots {
                gated_release: recording_base_gated_release,
                final_release: recording_base_final_release,
            },
            &mut counter,
            &BhkShapeTeardownHooks {
                decrement_instance_counter: recording_base_counter_decrement,
                base_destroy: recording_base_shape,
            },
        );
    }

    fn slots() -> BhkShapeMemberTeardownSlots {
        BhkShapeMemberTeardownSlots {
            gated_release: recording_gated_release,
            final_release: recording_final_release,
        }
    }

    fn convex_list_shape_hooks() -> BhkShapeTeardownHooks {
        BhkShapeTeardownHooks {
            decrement_instance_counter: recording_counter_decrement,
            base_destroy: recording_base_convex_shape,
        }
    }

    fn mopp_bv_tree_shape_hooks() -> BhkShapeTeardownHooks {
        BhkShapeTeardownHooks {
            decrement_instance_counter: recording_counter_decrement,
            base_destroy: recording_base_bv_tree_shape,
        }
    }

    /// A state carrying a live member word and patterned
    /// unmodelled regions, under a stale table word.
    fn live_state(member: *mut u8) -> BhkShapeRuntimeState {
        let mut state = BhkShapeRuntimeState::new();
        state.vtable = 0xdead;
        state.reserved_0x04 = [0x11, 0x22, 0x33, 0x44];
        state.member_ptr_0x08 = member;
        state.reserved_0x0c = [0x55; 8];
        state
    }

    fn assert_unmodelled_regions_untouched(state: &BhkShapeRuntimeState) {
        assert_eq!(state.reserved_0x04, [0x11, 0x22, 0x33, 0x44]);
        assert_eq!(state.reserved_0x0c, [0x55; 8]);
    }

    #[test]
    fn bhk_convex_list_shape_destroy_runs_full_teardown_in_trace_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut member_block = 0_u32;
        let member = &mut member_block as *mut u32 as *mut u8;
        let mut state = live_state(member);
        let mut counter: u32 = 5;
        destroy_bhk_convex_list_shape(
            &mut state,
            &slots(),
            &mut counter,
            &convex_list_shape_hooks(),
        );
        assert_eq!(
            events(),
            vec![
                "gated_release:flag=0:table=e7ba74".to_string(),
                "final_release:flag=1:table=e7ba74".to_string(),
                "counter_decrement".to_string(),
                "base_convex_shape:table=e7ba74".to_string(),
            ]
        );
        assert_eq!(counter, 4);
        assert_eq!(state.vtable, BHK_CONVEX_LIST_SHAPE_TABLE_WORD);
        assert_eq!(state.member_ptr_0x08, member);
        assert_unmodelled_regions_untouched(&state);
    }

    #[test]
    fn bhk_convex_list_shape_destroy_of_empty_state_wraps_counter() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = BhkShapeRuntimeState::new();
        let mut counter: u32 = 0;
        destroy_bhk_convex_list_shape(
            &mut state,
            &slots(),
            &mut counter,
            &convex_list_shape_hooks(),
        );
        assert_eq!(
            events(),
            vec![
                "final_release:flag=1:table=e7ba74".to_string(),
                "counter_decrement".to_string(),
                "base_convex_shape:table=e7ba74".to_string(),
            ]
        );
        // The plain decrement wraps at zero.
        assert_eq!(counter, u32::MAX);
        assert_eq!(state.vtable, BHK_CONVEX_LIST_SHAPE_TABLE_WORD);
        assert_eq!(BHK_CONVEX_LIST_SHAPE_EXTENT, 0x14);
    }

    #[test]
    fn bhk_convex_list_shape_base_call_is_the_convex_shape_destroy() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        *BASE_COUNTER.lock().unwrap() = 7;
        let mut member_block = 0_u32;
        let member = &mut member_block as *mut u32 as *mut u8;
        let mut state = live_state(member);
        let mut counter: u32 = 5;
        let hooks = BhkShapeTeardownHooks {
            decrement_instance_counter: recording_counter_decrement,
            base_destroy: base_via_convex_shape_destroy,
        };
        destroy_bhk_convex_list_shape(
            &mut state,
            &slots(),
            &mut counter,
            &hooks,
        );
        // After the list body's own steps, the base call runs
        // the whole convex shape body on the same object: its
        // table word, its member teardown, its own counter and
        // its own base, in that order.
        assert_eq!(
            events(),
            vec![
                "gated_release:flag=0:table=e7ba74".to_string(),
                "final_release:flag=1:table=e7ba74".to_string(),
                "counter_decrement".to_string(),
                "base_gated_release:flag=0:table=dcdfec".to_string(),
                "base_final_release:flag=1:table=dcdfec".to_string(),
                "base_counter_decrement".to_string(),
                "base_sphere_rep_shape:table=dcdfec".to_string(),
            ]
        );
        assert_eq!(counter, 4);
        assert_eq!(*BASE_COUNTER.lock().unwrap(), 6);
        assert_eq!(state.vtable, BHK_CONVEX_SHAPE_TABLE_WORD);
    }

    #[test]
    fn bhk_mopp_bv_tree_shape_destroy_runs_full_teardown_in_trace_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut member_block = 0_u32;
        let member = &mut member_block as *mut u32 as *mut u8;
        let mut state = live_state(member);
        let mut counter: u32 = 5;
        destroy_bhk_mopp_bv_tree_shape(
            &mut state,
            &slots(),
            &mut counter,
            &mopp_bv_tree_shape_hooks(),
        );
        assert_eq!(
            events(),
            vec![
                "gated_release:flag=0:table=e7b11c".to_string(),
                "final_release:flag=1:table=e7b11c".to_string(),
                "counter_decrement".to_string(),
                "base_bv_tree_shape:table=e7b11c".to_string(),
            ]
        );
        assert_eq!(counter, 4);
        assert_eq!(state.vtable, BHK_MOPP_BV_TREE_SHAPE_TABLE_WORD);
        assert_eq!(state.member_ptr_0x08, member);
        assert_unmodelled_regions_untouched(&state);
    }

    #[test]
    fn bhk_mopp_bv_tree_shape_destroy_of_empty_state_wraps_counter() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = BhkShapeRuntimeState::new();
        let mut counter: u32 = 0;
        destroy_bhk_mopp_bv_tree_shape(
            &mut state,
            &slots(),
            &mut counter,
            &mopp_bv_tree_shape_hooks(),
        );
        assert_eq!(
            events(),
            vec![
                "final_release:flag=1:table=e7b11c".to_string(),
                "counter_decrement".to_string(),
                "base_bv_tree_shape:table=e7b11c".to_string(),
            ]
        );
        // The plain decrement wraps at zero.
        assert_eq!(counter, u32::MAX);
        assert_eq!(state.vtable, BHK_MOPP_BV_TREE_SHAPE_TABLE_WORD);
        assert_eq!(BHK_MOPP_BV_TREE_SHAPE_EXTENT, 0x14);
    }

    #[test]
    fn bhk_mopp_bv_tree_shape_base_call_is_the_bv_tree_shape_destroy() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        *BASE_COUNTER.lock().unwrap() = 7;
        let mut member_block = 0_u32;
        let member = &mut member_block as *mut u32 as *mut u8;
        let mut state = live_state(member);
        let mut counter: u32 = 5;
        let hooks = BhkShapeTeardownHooks {
            decrement_instance_counter: recording_counter_decrement,
            base_destroy: base_via_bv_tree_shape_destroy,
        };
        destroy_bhk_mopp_bv_tree_shape(
            &mut state,
            &slots(),
            &mut counter,
            &hooks,
        );
        // After the mopp tree body's own steps, the base
        // call runs the whole bounding-volume tree shape body
        // on the same object: its table word, its member
        // teardown, its own counter and its own base, in that
        // order.
        assert_eq!(
            events(),
            vec![
                "gated_release:flag=0:table=e7b11c".to_string(),
                "final_release:flag=1:table=e7b11c".to_string(),
                "counter_decrement".to_string(),
                "base_gated_release:flag=0:table=de6ebc".to_string(),
                "base_final_release:flag=1:table=de6ebc".to_string(),
                "base_counter_decrement".to_string(),
                "base_shape:table=de6ebc".to_string(),
            ]
        );
        assert_eq!(counter, 4);
        assert_eq!(*BASE_COUNTER.lock().unwrap(), 6);
        assert_eq!(state.vtable, BHK_BV_TREE_SHAPE_TABLE_WORD);
    }
}

// ----------------------------------------------------------------
// The triangle shape, constraint and extended mesh destructors.
//
// Six further destructor bodies follow the identical shape as
// the bodies above: restore the object's own class table word
// at offset 0; run the shared member teardown; decrement the
// class's own global instance counter by one (a plain decrement
// of a 32-bit counter word, not an interlocked operation); then
// call the base class teardown. None of the six bodies touches
// a member field directly, and all six call the shared member
// teardown directly, so the same runtime state and the same
// parameterised destroy serve them, with a thin named entry per
// class.
//
// The triangle shape body restores table word 0xe7b2bc,
// decrements the counter word at 0x1169210 and calls the base
// class teardown. The ragdoll limits constraint body restores
// 0xe7a9e4, decrements the counter word at 0x11691b0 and calls
// the constraint base teardown. The prismatic constraint body
// restores 0xe7ab5c, decrements the counter word at 0x11691c8
// and calls the constraint base teardown. The fixed constraint
// body restores 0xe7ac54, decrements the counter word at
// 0x11691d4 and calls the generic constraint body below as its
// base teardown. The ball socket constraint chain body restores
// 0xe7af3c, decrements the counter word at 0x11691ec and calls
// the base class teardown. The generic constraint body restores
// 0xe7ad2c, decrements the counter word at 0x11697b4 and calls
// the constraint base teardown.
//
// The triangle shape's extent is 0x14 bytes; each constraint
// class's extent is 0x10 bytes, the size its scalar deleting
// wrapper releases when the deleting flag's bit zero is set;
// that release rides on the wrapper, not on these bodies.
//
// The extended mesh shape body differs. It restores table word
// 0xe7b5fc, runs the shared member teardown and decrements the
// counter word at 0x1169228 by one, and then — before its base
// call — runs a checked release on the reference-counted member
// word at offset 0x14 twice: the first release zeroes the slot
// after running, inside the same non-null branch; the second
// step reloads the slot and repeats the checked release with no
// zero store. Because the first step always leaves the slot
// null and no call intervenes between the zero store and the
// reload, the second step's branch never fires in practice; it
// is the member-destroy position step of the body, kept here as
// an explicit second step. The body's last step calls the base
// class teardown. Its extent is 0x18 bytes.

/// Own class table word of the triangle shape class.
pub const BHK_TRIANGLE_SHAPE_TABLE_WORD: usize = 0xe7b2bc;
/// Own class table word of the ragdoll limits constraint class.
pub const BHK_RAGDOLL_LIMITS_CONSTRAINT_TABLE_WORD: usize = 0xe7a9e4;
/// Own class table word of the prismatic constraint class.
pub const BHK_PRISMATIC_CONSTRAINT_TABLE_WORD: usize = 0xe7ab5c;
/// Own class table word of the fixed constraint class.
pub const BHK_FIXED_CONSTRAINT_TABLE_WORD: usize = 0xe7ac54;
/// Own class table word of the ball socket constraint
/// chain class.
pub const BHK_BALL_SOCKET_CONSTRAINT_CHAIN_TABLE_WORD: usize = 0xe7af3c;
/// Own class table word of the generic constraint class.
pub const BHK_GENERIC_CONSTRAINT_TABLE_WORD: usize = 0xe7ad2c;
/// Own class table word of the extended mesh shape class.
pub const BHK_EXTENDED_MESH_SHAPE_TABLE_WORD: usize = 0xe7b5fc;

/// Extent of the triangle shape class: the size its scalar
/// deleting wrapper releases under the deleting flag.
pub const BHK_TRIANGLE_SHAPE_EXTENT: u32 = 0x14;
/// Extent of the ragdoll limits constraint class.
pub const BHK_RAGDOLL_LIMITS_CONSTRAINT_EXTENT: u32 = 0x10;
/// Extent of the prismatic constraint class.
pub const BHK_PRISMATIC_CONSTRAINT_EXTENT: u32 = 0x10;
/// Extent of the fixed constraint class.
pub const BHK_FIXED_CONSTRAINT_EXTENT: u32 = 0x10;
/// Extent of the ball socket constraint chain class.
pub const BHK_BALL_SOCKET_CONSTRAINT_CHAIN_EXTENT: u32 = 0x10;
/// Extent of the generic constraint class.
pub const BHK_GENERIC_CONSTRAINT_EXTENT: u32 = 0x10;
/// Extent of the extended mesh shape class.
pub const BHK_EXTENDED_MESH_SHAPE_EXTENT: u32 = 0x18;

/// Canon offset of the extended mesh shape's reference-counted
/// member word, the slot both checked releases of its body run
/// on.
pub const BHK_EXTENDED_MESH_SHAPE_MEMBER_OFFSET: usize = 0x14;

/// Teardown of the triangle shape class: restores its own table
/// word, runs the shared member teardown, decrements the
/// triangle shape instance counter through the hook and runs
/// the base class teardown hook.
pub fn destroy_bhk_triangle_shape(
    state: &mut BhkShapeRuntimeState,
    slots: &BhkShapeMemberTeardownSlots,
    instance_counter: &mut u32,
    hooks: &BhkShapeTeardownHooks,
) {
    destroy_havok_shape(
        state,
        &BhkShapeTableWords {
            own_vtable: BHK_TRIANGLE_SHAPE_TABLE_WORD,
        },
        slots,
        instance_counter,
        hooks,
    );
}

/// Teardown of the ragdoll limits constraint class: restores
/// its own table word, runs the shared member teardown,
/// decrements the ragdoll limits constraint instance counter
/// through the hook and runs the constraint base teardown hook.
pub fn destroy_bhk_ragdoll_limits_constraint(
    state: &mut BhkShapeRuntimeState,
    slots: &BhkShapeMemberTeardownSlots,
    instance_counter: &mut u32,
    hooks: &BhkShapeTeardownHooks,
) {
    destroy_havok_shape(
        state,
        &BhkShapeTableWords {
            own_vtable: BHK_RAGDOLL_LIMITS_CONSTRAINT_TABLE_WORD,
        },
        slots,
        instance_counter,
        hooks,
    );
}

/// Teardown of the prismatic constraint class: restores its own
/// table word, runs the shared member teardown, decrements the
/// prismatic constraint instance counter through the hook and
/// runs the constraint base teardown hook.
pub fn destroy_bhk_prismatic_constraint(
    state: &mut BhkShapeRuntimeState,
    slots: &BhkShapeMemberTeardownSlots,
    instance_counter: &mut u32,
    hooks: &BhkShapeTeardownHooks,
) {
    destroy_havok_shape(
        state,
        &BhkShapeTableWords {
            own_vtable: BHK_PRISMATIC_CONSTRAINT_TABLE_WORD,
        },
        slots,
        instance_counter,
        hooks,
    );
}

/// Teardown of the fixed constraint class: restores its own
/// table word, runs the shared member teardown, decrements the
/// fixed constraint instance counter through the hook and runs
/// the generic constraint teardown hook. In the original the
/// base call is the generic constraint body itself, modelled in
/// this module as `destroy_bhk_generic_constraint`.
pub fn destroy_bhk_fixed_constraint(
    state: &mut BhkShapeRuntimeState,
    slots: &BhkShapeMemberTeardownSlots,
    instance_counter: &mut u32,
    hooks: &BhkShapeTeardownHooks,
) {
    destroy_havok_shape(
        state,
        &BhkShapeTableWords {
            own_vtable: BHK_FIXED_CONSTRAINT_TABLE_WORD,
        },
        slots,
        instance_counter,
        hooks,
    );
}

/// Teardown of the ball socket constraint chain class: restores
/// its own table word, runs the shared member teardown,
/// decrements the ball socket constraint chain instance counter
/// through the hook and runs the base class teardown hook.
pub fn destroy_bhk_ball_socket_constraint_chain(
    state: &mut BhkShapeRuntimeState,
    slots: &BhkShapeMemberTeardownSlots,
    instance_counter: &mut u32,
    hooks: &BhkShapeTeardownHooks,
) {
    destroy_havok_shape(
        state,
        &BhkShapeTableWords {
            own_vtable: BHK_BALL_SOCKET_CONSTRAINT_CHAIN_TABLE_WORD,
        },
        slots,
        instance_counter,
        hooks,
    );
}

/// Teardown of the generic constraint class: restores its own
/// table word, runs the shared member teardown, decrements the
/// generic constraint instance counter through the hook and runs
/// the constraint base teardown hook.
pub fn destroy_bhk_generic_constraint(
    state: &mut BhkShapeRuntimeState,
    slots: &BhkShapeMemberTeardownSlots,
    instance_counter: &mut u32,
    hooks: &BhkShapeTeardownHooks,
) {
    destroy_havok_shape(
        state,
        &BhkShapeTableWords {
            own_vtable: BHK_GENERIC_CONSTRAINT_TABLE_WORD,
        },
        slots,
        instance_counter,
        hooks,
    );
}

/// Signature of the reference-count release entry used by the
/// extended mesh shape body. It is invoked with a live
/// reference-counted object: the object's count (the word at
/// byte offset 4 of the object) is decremented as an interlocked
/// operation, and when the decrement reaches zero the object's
/// own deleting teardown (the table entry at offset 4) runs.
/// Releasing a slot never writes back to the slot itself; any
/// zero store is the caller's own step.
pub type BhkRefCountReleaseFn = fn(*mut u8);

/// The caller-supplied hooks for the extended mesh shape
/// teardown, one per distinct external effect in its trace
/// beyond the shared member teardown.
pub struct BhkExtendedMeshShapeTeardownHooks {
    /// The per-class instance counter decrement, run after the
    /// shared member teardown and before both member releases.
    pub decrement_instance_counter: BhkInstanceCounterDecrementFn,
    /// The checked release entry for the reference-counted
    /// member at offset 0x14, run by each of the two release
    /// steps whose slot is non-null at that step.
    pub release_refcounted_member: BhkRefCountReleaseFn,
    /// The base class teardown, run as the body's last step.
    pub base_destroy: BhkShapeBaseDestroyFn,
}

/// Runtime state of an extended mesh shape object in the
/// destructor's view. The object's extent is 0x18 bytes. The
/// destructor writes the table word at offset 0 (through the
/// shape base subobject) and the member word at offset 0x14,
/// and reads the member word at offset 8 (inside the shared
/// teardown) and the member word at offset 0x14.
#[repr(C)]
pub struct BhkExtendedMeshShapeRuntimeState {
    /// The shape base subobject (offsets 0x00..0x14): its table
    /// word, its shared-teardown member word and its unmodelled
    /// regions, exactly as the shape family state above.
    pub shape: BhkShapeRuntimeState,
    /// Reference-counted member word (offset 0x14); both checked
    /// release steps of the body run on this slot. The first
    /// step zeroes it after a release; the second step only
    /// reloads it.
    pub refcounted_member_0x14: *mut u8,
}

impl BhkExtendedMeshShapeRuntimeState {
    /// An empty object: an empty shape base subobject and a null
    /// reference-counted member word.
    pub const fn new() -> Self {
        Self {
            shape: BhkShapeRuntimeState::new(),
            refcounted_member_0x14: ptr::null_mut(),
        }
    }
}

/// One checked release step of the extended mesh shape body on
/// the member word at offset 0x14: a null slot is skipped
/// entirely, and a live slot is handed to the release entry.
/// Only the first step passes `zero_slot_after`, matching the
/// body, whose zero store sits inside the first step's non-null
/// branch and nowhere else.
fn release_extended_mesh_member(
    state: &mut BhkExtendedMeshShapeRuntimeState,
    release: BhkRefCountReleaseFn,
    zero_slot_after: bool,
) {
    if !state.refcounted_member_0x14.is_null() {
        release(state.refcounted_member_0x14);
        if zero_slot_after {
            state.refcounted_member_0x14 = ptr::null_mut();
        }
    }
}

/// Teardown of the extended mesh shape class. The steps run in
/// exactly this order:
///
/// 1. The own class table word is restored at offset 0.
/// 2. The shared member teardown runs.
/// 3. The per-class instance counter decrement hook runs on the
///    caller-supplied counter word.
/// 4. The first checked release runs on the member word at
///    offset 0x14; a live slot is zeroed after its release.
/// 5. The second checked release reloads the member word at
///    offset 0x14 and runs on it with no zero store; the first
///    step has always left the slot null, so this step's branch
///    never fires in practice.
/// 6. The base teardown hook runs on the shape base subobject.
pub fn destroy_bhk_extended_mesh_shape(
    state: &mut BhkExtendedMeshShapeRuntimeState,
    slots: &BhkShapeMemberTeardownSlots,
    instance_counter: &mut u32,
    hooks: &BhkExtendedMeshShapeTeardownHooks,
) {
    state.shape.vtable = BHK_EXTENDED_MESH_SHAPE_TABLE_WORD;
    teardown_havok_shape_members(&mut state.shape, slots);
    (hooks.decrement_instance_counter)(instance_counter);
    release_extended_mesh_member(state, hooks.release_refcounted_member, true);
    release_extended_mesh_member(state, hooks.release_refcounted_member, false);
    (hooks.base_destroy)(&mut state.shape);
}

#[cfg(test)]
mod s2_n1_bhk_dtor_tests {
    use super::*;
    use std::sync::Mutex;

    /// Ordered event log shared by the recording entries below.
    /// Each entry names the effect, the flag word it carried and
    /// the table word the object held at that moment, so the
    /// table-word restoration is pinned to its position at the
    /// head of the order.
    static EVENTS: Mutex<Vec<String>> = Mutex::new(Vec::new());
    /// Serialises these tests, which share the recording entries.
    static TEST_LOCK: Mutex<()> = Mutex::new(());
    /// The base class's own instance counter, for the test whose
    /// base hook runs an existing destroy of this module.
    static BASE_COUNTER: Mutex<u32> = Mutex::new(0);

    fn reset_events() {
        EVENTS.lock().unwrap().clear();
    }

    fn events() -> Vec<String> {
        EVENTS.lock().unwrap().clone()
    }

    fn table_word_of(owner: *mut BhkShapeRuntimeState) -> usize {
        // The recording entries only ever receive the live state
        // object the test built.
        unsafe { (*owner).vtable }
    }

    fn recording_gated_release(owner: *mut BhkShapeRuntimeState, flag: u32) {
        EVENTS.lock().unwrap().push(format!(
            "gated_release:flag={}:table={:x}",
            flag,
            table_word_of(owner)
        ));
    }

    fn recording_final_release(owner: *mut BhkShapeRuntimeState, flag: u32) {
        EVENTS.lock().unwrap().push(format!(
            "final_release:flag={}:table={:x}",
            flag,
            table_word_of(owner)
        ));
    }

    fn recording_counter_decrement(counter: &mut u32) {
        EVENTS
            .lock()
            .unwrap()
            .push("counter_decrement".to_string());
        decrement_bhk_instance_counter(counter);
    }

    fn recording_base_counter_decrement(counter: &mut u32) {
        EVENTS
            .lock()
            .unwrap()
            .push("base_counter_decrement".to_string());
        decrement_bhk_instance_counter(counter);
    }

    fn recording_base_teardown(owner: *mut BhkShapeRuntimeState) {
        EVENTS.lock().unwrap().push(format!(
            "base_teardown:table={:x}",
            table_word_of(owner)
        ));
    }

    fn recording_base_constraint(owner: *mut BhkShapeRuntimeState) {
        EVENTS.lock().unwrap().push(format!(
            "base_constraint:table={:x}",
            table_word_of(owner)
        ));
    }

    fn recording_base_generic_constraint(owner: *mut BhkShapeRuntimeState) {
        EVENTS.lock().unwrap().push(format!(
            "base_generic_constraint:table={:x}",
            table_word_of(owner)
        ));
    }

    fn recording_base_gated_release(
        owner: *mut BhkShapeRuntimeState,
        flag: u32,
    ) {
        EVENTS.lock().unwrap().push(format!(
            "base_gated_release:flag={}:table={:x}",
            flag,
            table_word_of(owner)
        ));
    }

    fn recording_base_final_release(
        owner: *mut BhkShapeRuntimeState,
        flag: u32,
    ) {
        EVENTS.lock().unwrap().push(format!(
            "base_final_release:flag={}:table={:x}",
            flag,
            table_word_of(owner)
        ));
    }

    /// A fake reference-counted member block: a table word
    /// followed by the count word the release entry decrements,
    /// standing in for the member object the extended mesh
    /// shape's release steps run on.
    #[repr(C)]
    struct FakeRefCountedMember {
        table_word: usize,
        ref_count: u32,
    }

    /// The checked release entry, simulated on the fake member
    /// object: the count word is decremented, and when the
    /// decrement reaches zero the member's deleting teardown
    /// event is recorded, exactly the entry's contract.
    fn recording_member_release(member: *mut u8) {
        EVENTS
            .lock()
            .unwrap()
            .push("member_release".to_string());
        // The entry only ever receives the fake member block
        // the test built.
        let block = unsafe { &mut *(member as *mut FakeRefCountedMember) };
        block.ref_count = block.ref_count.wrapping_sub(1);
        if block.ref_count == 0 {
            EVENTS.lock().unwrap().push(format!(
                "member_deleting_teardown:table={:x}",
                block.table_word
            ));
        }
    }

    /// The base hook of the fixed constraint, wired to the
    /// existing generic constraint destroy of this module,
    /// exactly as the original body calls its base body.
    fn base_via_generic_constraint_destroy(owner: *mut BhkShapeRuntimeState) {
        let mut counter = BASE_COUNTER.lock().unwrap();
        // The hook only ever receives the live state object
        // the test built.
        let state = unsafe { &mut *owner };
        destroy_bhk_generic_constraint(
            state,
            &BhkShapeMemberTeardownSlots {
                gated_release: recording_base_gated_release,
                final_release: recording_base_final_release,
            },
            &mut counter,
            &BhkShapeTeardownHooks {
                decrement_instance_counter: recording_base_counter_decrement,
                base_destroy: recording_base_constraint,
            },
        );
    }

    fn slots() -> BhkShapeMemberTeardownSlots {
        BhkShapeMemberTeardownSlots {
            gated_release: recording_gated_release,
            final_release: recording_final_release,
        }
    }

    fn hooks_with_base(base: BhkShapeBaseDestroyFn) -> BhkShapeTeardownHooks {
        BhkShapeTeardownHooks {
            decrement_instance_counter: recording_counter_decrement,
            base_destroy: base,
        }
    }

    fn extended_mesh_hooks() -> BhkExtendedMeshShapeTeardownHooks {
        BhkExtendedMeshShapeTeardownHooks {
            decrement_instance_counter: recording_counter_decrement,
            release_refcounted_member: recording_member_release,
            base_destroy: recording_base_teardown,
        }
    }

    /// A state carrying a live member word and patterned
    /// unmodelled regions, under a stale table word.
    fn live_state(member: *mut u8) -> BhkShapeRuntimeState {
        let mut state = BhkShapeRuntimeState::new();
        state.vtable = 0xdead;
        state.reserved_0x04 = [0x11, 0x22, 0x33, 0x44];
        state.member_ptr_0x08 = member;
        state.reserved_0x0c = [0x55; 8];
        state
    }

    fn assert_unmodelled_regions_untouched(state: &BhkShapeRuntimeState) {
        assert_eq!(state.reserved_0x04, [0x11, 0x22, 0x33, 0x44]);
        assert_eq!(state.reserved_0x0c, [0x55; 8]);
    }

    /// Signature shared by the six simple named teardown
    /// entries of this section.
    type DestroyFn = fn(
        &mut BhkShapeRuntimeState,
        &BhkShapeMemberTeardownSlots,
        &mut u32,
        &BhkShapeTeardownHooks,
    );

    /// Runs one class's full-order case: a live member word, a
    /// counter at 5, and the complete event order with the own
    /// table word visible inside every hook event.
    fn run_full_order(
        destroy: DestroyFn,
        table_word: usize,
        table_hex: &str,
        base_label: &str,
        base: BhkShapeBaseDestroyFn,
    ) {
        reset_events();
        let mut member_block = 0_u32;
        let member = &mut member_block as *mut u32 as *mut u8;
        let mut state = live_state(member);
        let mut counter: u32 = 5;
        destroy(&mut state, &slots(), &mut counter, &hooks_with_base(base));
        assert_eq!(
            events(),
            vec![
                format!("gated_release:flag=0:table={}", table_hex),
                format!("final_release:flag=1:table={}", table_hex),
                "counter_decrement".to_string(),
                format!("{}:table={}", base_label, table_hex),
            ]
        );
        assert_eq!(counter, 4);
        assert_eq!(state.vtable, table_word);
        assert_eq!(state.member_ptr_0x08, member);
        assert_unmodelled_regions_untouched(&state);
    }

    /// Runs one class's gate-off case: a null member word skips
    /// only the gated release; every other step is identical,
    /// so the counter still decrements exactly once and the
    /// base still runs after it.
    fn run_null_member(
        destroy: DestroyFn,
        table_word: usize,
        table_hex: &str,
        base_label: &str,
        base: BhkShapeBaseDestroyFn,
    ) {
        reset_events();
        let mut state = live_state(ptr::null_mut());
        let mut counter: u32 = 5;
        destroy(&mut state, &slots(), &mut counter, &hooks_with_base(base));
        assert_eq!(
            events(),
            vec![
                format!("final_release:flag=1:table={}", table_hex),
                "counter_decrement".to_string(),
                format!("{}:table={}", base_label, table_hex),
            ]
        );
        assert_eq!(counter, 4);
        assert_eq!(state.vtable, table_word);
        assert!(state.member_ptr_0x08.is_null());
        assert_unmodelled_regions_untouched(&state);
    }

    /// Runs one class's empty-state case: a null member word and
    /// a counter at zero, which the plain decrement wraps.
    fn run_empty_state(
        destroy: DestroyFn,
        table_word: usize,
        table_hex: &str,
        base_label: &str,
        base: BhkShapeBaseDestroyFn,
    ) {
        reset_events();
        let mut state = BhkShapeRuntimeState::new();
        let mut counter: u32 = 0;
        destroy(&mut state, &slots(), &mut counter, &hooks_with_base(base));
        assert_eq!(
            events(),
            vec![
                format!("final_release:flag=1:table={}", table_hex),
                "counter_decrement".to_string(),
                format!("{}:table={}", base_label, table_hex),
            ]
        );
        // The plain decrement wraps at zero.
        assert_eq!(counter, u32::MAX);
        assert_eq!(state.vtable, table_word);
    }

    #[test]
    fn bhk_triangle_shape_destroy_runs_full_teardown_in_trace_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        run_full_order(
            destroy_bhk_triangle_shape,
            BHK_TRIANGLE_SHAPE_TABLE_WORD,
            "e7b2bc",
            "base_teardown",
            recording_base_teardown,
        );
    }

    #[test]
    fn bhk_triangle_shape_destroy_with_null_member_skips_only_the_gated_release() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        run_null_member(
            destroy_bhk_triangle_shape,
            BHK_TRIANGLE_SHAPE_TABLE_WORD,
            "e7b2bc",
            "base_teardown",
            recording_base_teardown,
        );
    }

    #[test]
    fn bhk_triangle_shape_destroy_of_empty_state_wraps_counter_and_still_releases() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        run_empty_state(
            destroy_bhk_triangle_shape,
            BHK_TRIANGLE_SHAPE_TABLE_WORD,
            "e7b2bc",
            "base_teardown",
            recording_base_teardown,
        );
        assert_eq!(BHK_TRIANGLE_SHAPE_EXTENT, 0x14);
    }

    #[test]
    fn bhk_ragdoll_limits_constraint_destroy_runs_full_teardown_in_trace_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        run_full_order(
            destroy_bhk_ragdoll_limits_constraint,
            BHK_RAGDOLL_LIMITS_CONSTRAINT_TABLE_WORD,
            "e7a9e4",
            "base_constraint",
            recording_base_constraint,
        );
    }

    #[test]
    fn bhk_ragdoll_limits_constraint_destroy_with_null_member_skips_only_the_gated_release() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        run_null_member(
            destroy_bhk_ragdoll_limits_constraint,
            BHK_RAGDOLL_LIMITS_CONSTRAINT_TABLE_WORD,
            "e7a9e4",
            "base_constraint",
            recording_base_constraint,
        );
    }

    #[test]
    fn bhk_ragdoll_limits_constraint_destroy_of_empty_state_wraps_counter() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        run_empty_state(
            destroy_bhk_ragdoll_limits_constraint,
            BHK_RAGDOLL_LIMITS_CONSTRAINT_TABLE_WORD,
            "e7a9e4",
            "base_constraint",
            recording_base_constraint,
        );
        assert_eq!(BHK_RAGDOLL_LIMITS_CONSTRAINT_EXTENT, 0x10);
    }

    #[test]
    fn bhk_prismatic_constraint_destroy_runs_full_teardown_in_trace_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        run_full_order(
            destroy_bhk_prismatic_constraint,
            BHK_PRISMATIC_CONSTRAINT_TABLE_WORD,
            "e7ab5c",
            "base_constraint",
            recording_base_constraint,
        );
    }

    #[test]
    fn bhk_prismatic_constraint_destroy_with_null_member_skips_only_the_gated_release() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        run_null_member(
            destroy_bhk_prismatic_constraint,
            BHK_PRISMATIC_CONSTRAINT_TABLE_WORD,
            "e7ab5c",
            "base_constraint",
            recording_base_constraint,
        );
    }

    #[test]
    fn bhk_prismatic_constraint_destroy_of_empty_state_wraps_counter() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        run_empty_state(
            destroy_bhk_prismatic_constraint,
            BHK_PRISMATIC_CONSTRAINT_TABLE_WORD,
            "e7ab5c",
            "base_constraint",
            recording_base_constraint,
        );
        assert_eq!(BHK_PRISMATIC_CONSTRAINT_EXTENT, 0x10);
    }

    #[test]
    fn bhk_fixed_constraint_destroy_runs_full_teardown_in_trace_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        run_full_order(
            destroy_bhk_fixed_constraint,
            BHK_FIXED_CONSTRAINT_TABLE_WORD,
            "e7ac54",
            "base_generic_constraint",
            recording_base_generic_constraint,
        );
    }

    #[test]
    fn bhk_fixed_constraint_destroy_of_empty_state_wraps_counter() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        run_empty_state(
            destroy_bhk_fixed_constraint,
            BHK_FIXED_CONSTRAINT_TABLE_WORD,
            "e7ac54",
            "base_generic_constraint",
            recording_base_generic_constraint,
        );
        assert_eq!(BHK_FIXED_CONSTRAINT_EXTENT, 0x10);
    }

    #[test]
    fn bhk_fixed_constraint_base_call_is_the_generic_constraint_destroy() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        *BASE_COUNTER.lock().unwrap() = 7;
        let mut member_block = 0_u32;
        let member = &mut member_block as *mut u32 as *mut u8;
        let mut state = live_state(member);
        let mut counter: u32 = 5;
        let hooks = BhkShapeTeardownHooks {
            decrement_instance_counter: recording_counter_decrement,
            base_destroy: base_via_generic_constraint_destroy,
        };
        destroy_bhk_fixed_constraint(&mut state, &slots(), &mut counter, &hooks);
        // After the fixed body's own steps, the base call runs
        // the whole generic constraint body on the same object:
        // its table word, its member teardown, its own counter
        // and its own base, in that order.
        assert_eq!(
            events(),
            vec![
                "gated_release:flag=0:table=e7ac54".to_string(),
                "final_release:flag=1:table=e7ac54".to_string(),
                "counter_decrement".to_string(),
                "base_gated_release:flag=0:table=e7ad2c".to_string(),
                "base_final_release:flag=1:table=e7ad2c".to_string(),
                "base_counter_decrement".to_string(),
                "base_constraint:table=e7ad2c".to_string(),
            ]
        );
        assert_eq!(counter, 4);
        assert_eq!(*BASE_COUNTER.lock().unwrap(), 6);
        assert_eq!(state.vtable, BHK_GENERIC_CONSTRAINT_TABLE_WORD);
    }

    #[test]
    fn bhk_ball_socket_constraint_chain_destroy_runs_full_teardown_in_trace_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        run_full_order(
            destroy_bhk_ball_socket_constraint_chain,
            BHK_BALL_SOCKET_CONSTRAINT_CHAIN_TABLE_WORD,
            "e7af3c",
            "base_teardown",
            recording_base_teardown,
        );
    }

    #[test]
    fn bhk_ball_socket_constraint_chain_destroy_with_null_member_skips_only_the_gated_release() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        run_null_member(
            destroy_bhk_ball_socket_constraint_chain,
            BHK_BALL_SOCKET_CONSTRAINT_CHAIN_TABLE_WORD,
            "e7af3c",
            "base_teardown",
            recording_base_teardown,
        );
    }

    #[test]
    fn bhk_ball_socket_constraint_chain_destroy_of_empty_state_wraps_counter() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        run_empty_state(
            destroy_bhk_ball_socket_constraint_chain,
            BHK_BALL_SOCKET_CONSTRAINT_CHAIN_TABLE_WORD,
            "e7af3c",
            "base_teardown",
            recording_base_teardown,
        );
        assert_eq!(BHK_BALL_SOCKET_CONSTRAINT_CHAIN_EXTENT, 0x10);
    }

    #[test]
    fn bhk_generic_constraint_destroy_runs_full_teardown_in_trace_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        run_full_order(
            destroy_bhk_generic_constraint,
            BHK_GENERIC_CONSTRAINT_TABLE_WORD,
            "e7ad2c",
            "base_constraint",
            recording_base_constraint,
        );
    }

    #[test]
    fn bhk_generic_constraint_destroy_with_null_member_skips_only_the_gated_release() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        run_null_member(
            destroy_bhk_generic_constraint,
            BHK_GENERIC_CONSTRAINT_TABLE_WORD,
            "e7ad2c",
            "base_constraint",
            recording_base_constraint,
        );
    }

    #[test]
    fn bhk_generic_constraint_destroy_of_empty_state_wraps_counter() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        run_empty_state(
            destroy_bhk_generic_constraint,
            BHK_GENERIC_CONSTRAINT_TABLE_WORD,
            "e7ad2c",
            "base_constraint",
            recording_base_constraint,
        );
        assert_eq!(BHK_GENERIC_CONSTRAINT_EXTENT, 0x10);
    }

    /// An extended mesh shape state carrying a live shared
    /// member word, patterned unmodelled regions and the given
    /// reference-counted member word, under a stale table word.
    fn live_extended_state(
        member: *mut u8,
        refcounted_member: *mut u8,
    ) -> BhkExtendedMeshShapeRuntimeState {
        let mut state = BhkExtendedMeshShapeRuntimeState::new();
        state.shape.vtable = 0xdead;
        state.shape.reserved_0x04 = [0x11, 0x22, 0x33, 0x44];
        state.shape.member_ptr_0x08 = member;
        state.shape.reserved_0x0c = [0x55; 8];
        state.refcounted_member_0x14 = refcounted_member;
        state
    }

    #[test]
    fn bhk_extended_mesh_shape_destroy_runs_full_teardown_in_trace_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut member_block = 0_u32;
        let member = &mut member_block as *mut u32 as *mut u8;
        let mut fake = FakeRefCountedMember {
            table_word: 0xbeef,
            ref_count: 2,
        };
        let fake_ptr = &mut fake as *mut FakeRefCountedMember as *mut u8;
        let mut state = live_extended_state(member, fake_ptr);
        let mut counter: u32 = 5;
        destroy_bhk_extended_mesh_shape(
            &mut state,
            &slots(),
            &mut counter,
            &extended_mesh_hooks(),
        );
        // The member release runs after the counter decrement
        // and before the base call; a count of two decrements to
        // one, so no deleting teardown fires inside the release.
        assert_eq!(
            events(),
            vec![
                "gated_release:flag=0:table=e7b5fc".to_string(),
                "final_release:flag=1:table=e7b5fc".to_string(),
                "counter_decrement".to_string(),
                "member_release".to_string(),
                "base_teardown:table=e7b5fc".to_string(),
            ]
        );
        assert_eq!(counter, 4);
        assert_eq!(fake.ref_count, 1);
        // The first release step zeroed the member slot.
        assert!(state.refcounted_member_0x14.is_null());
        assert_eq!(state.shape.vtable, BHK_EXTENDED_MESH_SHAPE_TABLE_WORD);
        assert_eq!(state.shape.member_ptr_0x08, member);
        assert_unmodelled_regions_untouched(&state.shape);
    }

    #[test]
    fn bhk_extended_mesh_shape_destroy_releases_member_to_zero_and_runs_its_teardown() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut member_block = 0_u32;
        let member = &mut member_block as *mut u32 as *mut u8;
        let mut fake = FakeRefCountedMember {
            table_word: 0xbeef,
            ref_count: 1,
        };
        let fake_ptr = &mut fake as *mut FakeRefCountedMember as *mut u8;
        let mut state = live_extended_state(member, fake_ptr);
        let mut counter: u32 = 5;
        destroy_bhk_extended_mesh_shape(
            &mut state,
            &slots(),
            &mut counter,
            &extended_mesh_hooks(),
        );
        // A count of one decrements to zero inside the release,
        // so the member's deleting teardown fires there, before
        // the base call.
        assert_eq!(
            events(),
            vec![
                "gated_release:flag=0:table=e7b5fc".to_string(),
                "final_release:flag=1:table=e7b5fc".to_string(),
                "counter_decrement".to_string(),
                "member_release".to_string(),
                "member_deleting_teardown:table=beef".to_string(),
                "base_teardown:table=e7b5fc".to_string(),
            ]
        );
        assert_eq!(counter, 4);
        assert_eq!(fake.ref_count, 0);
        assert!(state.refcounted_member_0x14.is_null());
        assert_eq!(state.shape.vtable, BHK_EXTENDED_MESH_SHAPE_TABLE_WORD);
    }

    #[test]
    fn bhk_extended_mesh_shape_destroy_with_null_member_skips_both_release_steps() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut member_block = 0_u32;
        let member = &mut member_block as *mut u32 as *mut u8;
        let mut state = live_extended_state(member, ptr::null_mut());
        let mut counter: u32 = 5;
        destroy_bhk_extended_mesh_shape(
            &mut state,
            &slots(),
            &mut counter,
            &extended_mesh_hooks(),
        );
        assert_eq!(
            events(),
            vec![
                "gated_release:flag=0:table=e7b5fc".to_string(),
                "final_release:flag=1:table=e7b5fc".to_string(),
                "counter_decrement".to_string(),
                "base_teardown:table=e7b5fc".to_string(),
            ]
        );
        assert_eq!(counter, 4);
        assert!(state.refcounted_member_0x14.is_null());
        assert_eq!(state.shape.vtable, BHK_EXTENDED_MESH_SHAPE_TABLE_WORD);
        assert_unmodelled_regions_untouched(&state.shape);
    }

    #[test]
    fn bhk_extended_mesh_shape_second_release_step_never_re_releases() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut fake = FakeRefCountedMember {
            table_word: 0xbeef,
            ref_count: 3,
        };
        let fake_ptr = &mut fake as *mut FakeRefCountedMember as *mut u8;
        let mut state = live_extended_state(ptr::null_mut(), fake_ptr);
        let mut counter: u32 = 5;
        destroy_bhk_extended_mesh_shape(
            &mut state,
            &slots(),
            &mut counter,
            &extended_mesh_hooks(),
        );
        // The first step released the member and zeroed the
        // slot, so the second step's reload sees a null slot:
        // exactly one release runs in the whole body, and the
        // count fell by exactly one.
        assert_eq!(
            events(),
            vec![
                "final_release:flag=1:table=e7b5fc".to_string(),
                "counter_decrement".to_string(),
                "member_release".to_string(),
                "base_teardown:table=e7b5fc".to_string(),
            ]
        );
        assert_eq!(counter, 4);
        assert_eq!(fake.ref_count, 2);
        assert!(state.refcounted_member_0x14.is_null());
    }

    #[test]
    fn bhk_extended_mesh_shape_destroy_of_empty_state_wraps_counter() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = BhkExtendedMeshShapeRuntimeState::new();
        let mut counter: u32 = 0;
        destroy_bhk_extended_mesh_shape(
            &mut state,
            &slots(),
            &mut counter,
            &extended_mesh_hooks(),
        );
        assert_eq!(
            events(),
            vec![
                "final_release:flag=1:table=e7b5fc".to_string(),
                "counter_decrement".to_string(),
                "base_teardown:table=e7b5fc".to_string(),
            ]
        );
        // The plain decrement wraps at zero.
        assert_eq!(counter, u32::MAX);
        assert_eq!(state.shape.vtable, BHK_EXTENDED_MESH_SHAPE_TABLE_WORD);
        assert!(state.refcounted_member_0x14.is_null());
        // The class's extent, member offset and own table word
        // are the values the body and its deleting wrapper
        // carry.
        assert_eq!(BHK_EXTENDED_MESH_SHAPE_EXTENT, 0x18);
        assert_eq!(BHK_EXTENDED_MESH_SHAPE_MEMBER_OFFSET, 0x14);
        assert_eq!(BHK_EXTENDED_MESH_SHAPE_TABLE_WORD, 0xe7b5fc);
    }
}

// ----------------------------------------------------------------
// The Havok constraint data destructors.
//
// Two constraint data bodies share one member release shape and
// one base table word. The member release operates on a
// reference-counted member object through its raw layout: the
// word at byte offset 4 is a gate (the release runs only when
// it is non-zero), the word at byte offset 6 is the reference
// count, decremented by one, and only when the count reaches
// zero does the member's own deleting entry (the first word of
// its table) run on it with the deleting flag fixed at one.
//
// The ragdoll data body walks exactly three member slots at
// offsets 0xe0, 0xe4 and 0xe8, skipping null slots before the
// gate test. The generic data body walks a caller-sized array
// of member pointers under a signed count — with NO null test
// on the elements: the body dereferences every element the
// count covers, so the caller guarantees they are all live.
// After its walk it runs the teardown of the sub-object
// embedded at offset 0x18. Both bodies restore their own table
// word first and store the shared base table word last.

/// Signature of the deleting entry run on a member object
/// whose reference count has reached zero (the first word of
/// the member's table). The bodies fix the deleting flag
/// argument at one.
pub type HavokMemberDeletingCallFn = fn(*mut u8, u32);

/// Shared base table word stored at the end of both
/// constraint data bodies.
pub const HKP_CONSTRAINT_DATA_BASE_TABLE_WORD: usize = 0xdcc494;

/// Runs the shared member release on one member object whose
/// presence the caller has already established: when the gate
/// word at byte offset 4 is zero nothing happens; otherwise
/// the count word at byte offset 6 is decremented, and when it
/// reaches zero the member's deleting entry runs with the
/// flag fixed at one.
fn release_havok_constraint_member(
    object: *mut u8,
    deleting_call: HavokMemberDeletingCallFn,
) {
    // The caller guarantees the object is a live member with
    // the gate and count words at byte offsets 4 and 6.
    let gate_word = unsafe { *(object.add(4) as *const u16) };
    if gate_word == 0 {
        return;
    }
    let count_word = unsafe { &mut *(object.add(6) as *mut u16) };
    *count_word = count_word.wrapping_sub(1);
    if *count_word == 0 {
        deleting_call(object, 1);
    }
}

/// The table words restored by the ragdoll constraint data
/// teardown.
pub struct HkpRagdollConstraintDataTableWords {
    /// The object's own table word, restored at offset 0 before
    /// any other effect.
    pub own_vtable: usize,
    /// The shared base table word, stored at offset 0 as the
    /// body's last step.
    pub base_vtable: usize,
}

/// State of the ragdoll constraint data object. The destructor
/// reads only the three member slots at offsets 0xe0..0xec and
/// writes only the vtable word.
#[repr(C)]
pub struct HkpRagdollConstraintDataState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Base and member region (offsets 0x04..0xe0); the
    /// destructor never touches it.
    pub reserved_0x04: [u8; 0xdc],
    /// The three member object slots at offsets 0xe0, 0xe4 and
    /// 0xe8, walked in order. Null slots are skipped; live
    /// slots receive the shared member release. The slots are
    /// never written.
    pub member_slots_0xe0: [*mut u8; 3],
}

impl HkpRagdollConstraintDataState {
    /// An empty object: no table word and all three member
    /// slots null.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 0xdc],
            member_slots_0xe0: [ptr::null_mut(); 3],
        }
    }
}

/// Own class table word of the ragdoll constraint data class.
pub const HKP_RAGDOLL_CONSTRAINT_DATA_TABLE_WORD: usize = 0xe7c094;

/// Teardown for the ragdoll constraint data object. The steps
/// run in exactly this order:
///
/// 1. The own table word is restored at offset 0.
/// 2. The three member slots at offsets 0xe0, 0xe4 and 0xe8
///    are walked in order: a null slot is skipped; a live slot
///    receives the shared member release (gate word test,
///    count decrement, deleting call only at zero).
/// 3. The shared base table word is stored at offset 0.
///
/// No member slot is ever written.
pub fn destroy_hkp_ragdoll_constraint_data(
    state: &mut HkpRagdollConstraintDataState,
    tables: &HkpRagdollConstraintDataTableWords,
    deleting_call: HavokMemberDeletingCallFn,
) {
    state.vtable = tables.own_vtable;
    for slot in state.member_slots_0xe0.iter() {
        let object = *slot;
        if !object.is_null() {
            release_havok_constraint_member(object, deleting_call);
        }
    }
    state.vtable = tables.base_vtable;
}

/// Signature of the sub-object teardown entry run by the
/// generic constraint data body after its element walk. The
/// entry receives the sub-object embedded at offset 0x18 of
/// the owner.
pub type ConstraintDataSubObjectTeardownFn = fn(*mut HkpConstraintDataSubObjectState);

/// State of the sub-object embedded at offset 0x18 of the
/// generic constraint data object. Its teardown lives entirely
/// inside the teardown entry; this body never touches its
/// bytes.
#[repr(C)]
pub struct HkpConstraintDataSubObjectState {
    /// Sub-object region (offsets 0x00..0x30 of the
    /// sub-object); untouched by this body.
    pub reserved_0x00: [u8; 0x30],
}

impl HkpConstraintDataSubObjectState {
    /// An empty sub-object: a zeroed region.
    pub const fn new() -> Self {
        Self {
            reserved_0x00: [0; 0x30],
        }
    }
}

/// The table words restored by the generic constraint data
/// teardown.
pub struct HkpGenericConstraintDataTableWords {
    /// The object's own table word, restored at offset 0 after
    /// the element count has been read for the first test.
    pub own_vtable: usize,
    /// The shared base table word, stored at offset 0 as the
    /// body's last step.
    pub base_vtable: usize,
}

/// The caller-supplied hooks for the generic constraint data
/// teardown.
pub struct HkpGenericConstraintDataTeardownHooks {
    /// The deleting entry run on an element whose count
    /// reaches zero, with the flag fixed at one.
    pub deleting_call: HavokMemberDeletingCallFn,
    /// The sub-object teardown entry, run on the sub-object at
    /// offset 0x18 after the element walk.
    pub sub_object_teardown: ConstraintDataSubObjectTeardownFn,
}

/// State of the generic constraint data object. The destructor
/// reads the element array pointer at offset 0x4c and the
/// signed element count at offset 0x50, and writes only the
/// vtable word.
#[repr(C)]
pub struct HkpGenericConstraintDataState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Base and member region (offsets 0x04..0x18); the
    /// destructor never touches it.
    pub reserved_0x04: [u8; 0x14],
    /// Sub-object at offset 0x18, torn down by the sub-object
    /// teardown entry after the element walk.
    pub sub_object_0x18: HkpConstraintDataSubObjectState,
    /// Bytes between the sub-object and the array pointer
    /// (offsets 0x48..0x4c); the destructor never touches
    /// them.
    pub reserved_0x48: [u8; 4],
    /// Element array pointer (offset 0x4c): an array of member
    /// object pointers, re-read on every walk iteration. The
    /// slot is never written.
    pub elements_0x4c: *mut *mut u8,
    /// Signed element count (offset 0x50), re-read on every
    /// walk iteration; the walk runs while the running index
    /// is below it, so a zero or negative count skips the walk
    /// entirely. The field is never written.
    pub element_count_0x50: i32,
}

impl HkpGenericConstraintDataState {
    /// An empty object: no table word, an empty sub-object, a
    /// null element array and a zero count.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 0x14],
            sub_object_0x18: HkpConstraintDataSubObjectState::new(),
            reserved_0x48: [0; 4],
            elements_0x4c: ptr::null_mut(),
            element_count_0x50: 0,
        }
    }
}

/// Own class table word of the generic constraint data class.
pub const HKP_GENERIC_CONSTRAINT_DATA_TABLE_WORD: usize = 0xe803ac;

/// Teardown for the generic constraint data object. The steps
/// run in exactly this order:
///
/// 1. The element count at offset 0x50 is read for the first
///    walk test.
/// 2. The own table word is restored at offset 0.
/// 3. The walk runs for each index below the (re-read) signed
///    count: the element pointer is loaded from the (re-read)
///    array at offset 0x4c and receives the shared member
///    release — with NO null test, exactly as the body
///    dereferences every element it covers.
/// 4. The sub-object teardown entry runs on the sub-object at
///    offset 0x18.
/// 5. The shared base table word is stored at offset 0.
pub fn destroy_hkp_generic_constraint_data(
    state: &mut HkpGenericConstraintDataState,
    tables: &HkpGenericConstraintDataTableWords,
    hooks: &HkpGenericConstraintDataTeardownHooks,
) {
    state.vtable = tables.own_vtable;
    let mut index: i32 = 0;
    while index < state.element_count_0x50 {
        let array = state.elements_0x4c;
        // The caller guarantees the array holds at least
        // `element_count_0x50` live member objects: the body
        // dereferences each element with no null test.
        let object = unsafe { *array.add(index as usize) };
        release_havok_constraint_member(object, hooks.deleting_call);
        index += 1;
    }
    (hooks.sub_object_teardown)(&mut state.sub_object_0x18);
    state.vtable = tables.base_vtable;
}

#[cfg(test)]
mod s2_n2_hkp_data_dtor_tests {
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

    fn recording_member_deleting(object: *mut u8, flag: u32) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("member_delete:{}:{}", object as usize, flag));
    }

    fn recording_sub_object_teardown(sub_object: *mut HkpConstraintDataSubObjectState) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("sub_teardown:{}", sub_object as usize));
    }

    /// Writes the gate word at byte offset 4 of a fake member
    /// object living in `block`.
    fn set_gate(block: *mut u8, gate: u16) {
        unsafe {
            *(block.add(4) as *mut u16) = gate;
        }
    }

    /// Writes the count word at byte offset 6 of a fake member
    /// object living in `block`.
    fn set_count(block: *mut u8, count: u16) {
        unsafe {
            *(block.add(6) as *mut u16) = count;
        }
    }

    fn count_of(block: *mut u8) -> u16 {
        unsafe { *(block.add(6) as *const u16) }
    }

    fn ragdoll_tables() -> HkpRagdollConstraintDataTableWords {
        HkpRagdollConstraintDataTableWords {
            own_vtable: 0xe7c094,
            base_vtable: 0xdcc494,
        }
    }

    fn generic_tables() -> HkpGenericConstraintDataTableWords {
        HkpGenericConstraintDataTableWords {
            own_vtable: 0xe803ac,
            base_vtable: 0xdcc494,
        }
    }

    fn generic_hooks() -> HkpGenericConstraintDataTeardownHooks {
        HkpGenericConstraintDataTeardownHooks {
            deleting_call: recording_member_deleting,
            sub_object_teardown: recording_sub_object_teardown,
        }
    }

    // --- hkpRagdollConstraintData ---

    #[test]
    fn ragdoll_data_decrements_to_zero_and_deletes_member() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut block = [0_u32; 4];
        let object = block.as_mut_ptr() as *mut u8;
        set_gate(object, 1);
        set_count(object, 1);
        let mut state = HkpRagdollConstraintDataState::new();
        state.vtable = 0xdead;
        state.member_slots_0xe0[0] = object;
        destroy_hkp_ragdoll_constraint_data(
            &mut state,
            &ragdoll_tables(),
            recording_member_deleting,
        );
        assert_eq!(HKP_RAGDOLL_CONSTRAINT_DATA_TABLE_WORD, 0xe7c094);
        assert_eq!(HKP_CONSTRAINT_DATA_BASE_TABLE_WORD, 0xdcc494);
        assert_eq!(
            events(),
            vec![format!("member_delete:{}:1", object as usize)]
        );
        assert_eq!(count_of(object), 0);
        assert_eq!(state.vtable, 0xdcc494);
        // The slot itself is never written.
        assert_eq!(state.member_slots_0xe0[0], object);
    }

    #[test]
    fn ragdoll_data_zero_gate_word_leaves_member_untouched() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut block = [0_u32; 4];
        let object = block.as_mut_ptr() as *mut u8;
        set_gate(object, 0);
        set_count(object, 1);
        let mut state = HkpRagdollConstraintDataState::new();
        state.member_slots_0xe0[1] = object;
        destroy_hkp_ragdoll_constraint_data(
            &mut state,
            &ragdoll_tables(),
            recording_member_deleting,
        );
        assert_eq!(events(), Vec::<String>::new());
        // The count is not decremented when the gate is closed.
        assert_eq!(count_of(object), 1);
        assert_eq!(state.vtable, 0xdcc494);
    }

    #[test]
    fn ragdoll_data_nonzero_count_after_decrement_skips_delete() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut block = [0_u32; 4];
        let object = block.as_mut_ptr() as *mut u8;
        set_gate(object, 2);
        set_count(object, 2);
        let mut state = HkpRagdollConstraintDataState::new();
        state.member_slots_0xe0[2] = object;
        destroy_hkp_ragdoll_constraint_data(
            &mut state,
            &ragdoll_tables(),
            recording_member_deleting,
        );
        assert_eq!(events(), Vec::<String>::new());
        assert_eq!(count_of(object), 1);
        assert_eq!(state.vtable, 0xdcc494);
    }

    #[test]
    fn ragdoll_data_walks_exactly_three_slots_and_skips_nulls() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut block_a = [0_u32; 4];
        let object_a = block_a.as_mut_ptr() as *mut u8;
        set_gate(object_a, 1);
        set_count(object_a, 1);
        let mut block_b = [0_u32; 4];
        let object_b = block_b.as_mut_ptr() as *mut u8;
        set_gate(object_b, 1);
        set_count(object_b, 1);
        let mut state = HkpRagdollConstraintDataState::new();
        // Slot order: live, null, live — both live members are
        // reached, in slot order, and the null slot is skipped.
        state.member_slots_0xe0[0] = object_a;
        state.member_slots_0xe0[1] = ptr::null_mut();
        state.member_slots_0xe0[2] = object_b;
        destroy_hkp_ragdoll_constraint_data(
            &mut state,
            &ragdoll_tables(),
            recording_member_deleting,
        );
        assert_eq!(
            events(),
            vec![
                format!("member_delete:{}:1", object_a as usize),
                format!("member_delete:{}:1", object_b as usize),
            ]
        );
        assert_eq!(state.vtable, 0xdcc494);
    }

    // --- hkpGenericConstraintData ---

    #[test]
    fn generic_data_walks_elements_then_tears_down_sub_object() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut block_a = [0_u32; 4];
        let object_a = block_a.as_mut_ptr() as *mut u8;
        set_gate(object_a, 1);
        set_count(object_a, 1);
        let mut block_b = [0_u32; 4];
        let object_b = block_b.as_mut_ptr() as *mut u8;
        set_gate(object_b, 1);
        set_count(object_b, 3);
        let mut elements: [*mut u8; 2] = [object_a, object_b];
        let mut state = HkpGenericConstraintDataState::new();
        state.vtable = 0xdead;
        state.elements_0x4c = elements.as_mut_ptr();
        state.element_count_0x50 = 2;
        let sub_ptr = &mut state.sub_object_0x18 as *mut HkpConstraintDataSubObjectState as usize;
        destroy_hkp_generic_constraint_data(&mut state, &generic_tables(), &generic_hooks());
        assert_eq!(HKP_GENERIC_CONSTRAINT_DATA_TABLE_WORD, 0xe803ac);
        // The first element reaches zero and is deleted; the
        // second is only decremented; the sub-object teardown
        // runs after the whole walk.
        assert_eq!(
            events(),
            vec![
                format!("member_delete:{}:1", object_a as usize),
                format!("sub_teardown:{}", sub_ptr),
            ]
        );
        assert_eq!(count_of(object_b), 2);
        assert_eq!(state.vtable, 0xdcc494);
    }

    #[test]
    fn generic_data_zero_gate_word_leaves_element_untouched() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut block = [0_u32; 4];
        let object = block.as_mut_ptr() as *mut u8;
        set_gate(object, 0);
        set_count(object, 1);
        let mut elements: [*mut u8; 1] = [object];
        let mut state = HkpGenericConstraintDataState::new();
        state.elements_0x4c = elements.as_mut_ptr();
        state.element_count_0x50 = 1;
        let sub_ptr = &mut state.sub_object_0x18 as *mut HkpConstraintDataSubObjectState as usize;
        destroy_hkp_generic_constraint_data(&mut state, &generic_tables(), &generic_hooks());
        assert_eq!(
            events(),
            vec![format!("sub_teardown:{}", sub_ptr)]
        );
        assert_eq!(count_of(object), 1);
        assert_eq!(state.vtable, 0xdcc494);
    }

    #[test]
    fn generic_data_zero_count_skips_walk_but_runs_sub_teardown() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = HkpGenericConstraintDataState::new();
        state.element_count_0x50 = 0;
        let sub_ptr = &mut state.sub_object_0x18 as *mut HkpConstraintDataSubObjectState as usize;
        destroy_hkp_generic_constraint_data(&mut state, &generic_tables(), &generic_hooks());
        assert_eq!(
            events(),
            vec![format!("sub_teardown:{}", sub_ptr)]
        );
        assert_eq!(state.vtable, 0xdcc494);
    }

    #[test]
    fn generic_data_negative_count_skips_walk_but_runs_sub_teardown() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = HkpGenericConstraintDataState::new();
        // The count is signed and the first test is a
        // signed less-or-equal jump: a negative count behaves
        // exactly like zero.
        state.element_count_0x50 = -3;
        let sub_ptr = &mut state.sub_object_0x18 as *mut HkpConstraintDataSubObjectState as usize;
        destroy_hkp_generic_constraint_data(&mut state, &generic_tables(), &generic_hooks());
        assert_eq!(
            events(),
            vec![format!("sub_teardown:{}", sub_ptr)]
        );
        assert_eq!(state.vtable, 0xdcc494);
    }
}

// ----------------------------------------------------------------
// The Havok array-and-release destructor family.
//
// Nine bodies share three release shapes. The first is the
// Havok array buffer free: when the signed capacity-and-flags
// word is non-negative, the buffer is released through the
// Havok heap free with a byte count of the masked capacity
// times the element size and the fixed tag word 0x17. The
// second is the common Havok object release, called on array
// elements and members, in most of these bodies with no null
// test on the element. The third is the shared word-counted
// member release already used by the constraint data bodies
// above (gate word at byte offset 4, count word at byte
// offset 6, deleting entry at count zero with flag one).
//
// Two bodies call sibling bodies of this same family on an
// embedded sub-object: the physics context body runs the
// process context body on its offset-0x08 sub-object, and the
// simple constraint contact manager body runs the constraint
// instance body on its offset-0x44 sub-object. The chain
// instance body ends with a tail jump into the constraint
// instance body on the very same object, whose leading layout
// (offsets 0x00..0x1c) the chain body shares.

/// Signature of the Havok heap buffer free. The entry receives
/// the buffer pointer, the byte count and the tag word the
/// call site fixes.
pub type HavokHeapBufferFreeFn = fn(*mut u8, u32, u32);

/// Signature of the Havok heap scalar free. The entry receives
/// the scalar pointer.
pub type HavokHeapScalarFreeFn = fn(*mut u8);

/// Signature of the memory manager free. The entry receives
/// the pointer to release; the manager itself is implicit.
pub type MemoryManagerFreeFn = fn(*mut u8);

/// Signature of the plain allocator free. The entry receives
/// the pointer to release, which may be null; the call is made
/// unconditionally at its call sites.
pub type NiAllocatorFreeFn = fn(*mut u8);

/// Signature of the vector destructor iterator. The entry
/// receives the array pointer, the element size, the element
/// count (read by the caller from the word four bytes before
/// the array) and the element destructor word.
pub type VectorDtorIteratorFn = fn(*mut u8, u32, u32, usize);

/// Signature of the common Havok object release. The entry
/// receives the object to release.
pub type HavokObjectReleaseFn = fn(*mut u8);

/// Signature of a teardown entry that receives a raw object
/// pointer: a base class body or a member teardown whose
/// effects live entirely inside the entry.
pub type RawTeardownFn = fn(*mut u8);

/// Tag word carried by every Havok array buffer free in this
/// family.
pub const HAVOK_ARRAY_FREE_TAG: u32 = 0x17;

/// Mask that strips the flag bits from a Havok array
/// capacity-and-flags word, leaving the capacity.
pub const HAVOK_ARRAY_CAPACITY_MASK: u32 = 0x3fffffff;

/// Runs one Havok array buffer free: only when the signed
/// capacity-and-flags word is non-negative, the buffer is
/// released with a byte count of the masked capacity times
/// the element size and the fixed tag word. The array's own
/// fields are never written here; any reset is the caller's
/// own step.
fn free_havok_array_buffer(
    heap_free: HavokHeapBufferFreeFn,
    data: *mut u8,
    cap_flags: u32,
    elem_size: u32,
) {
    if (cap_flags as i32) >= 0 {
        heap_free(
            data,
            (cap_flags & HAVOK_ARRAY_CAPACITY_MASK).wrapping_mul(elem_size),
            HAVOK_ARRAY_FREE_TAG,
        );
    }
}

// ----------------------------------------------------------------
// The pose array body: a counted string array, then a counted
// entry array whose entries each own a heap scalar buffer.

/// Own class table word of the pose array class.
pub const BHK_POSE_ARRAY_TABLE_WORD: usize = 0xe7a2b4;

/// Extent of the pose array class: the size its scalar
/// deleting wrapper releases under the deleting flag.
pub const BHK_POSE_ARRAY_EXTENT: u32 = 0x18;

/// Element destructor word run over the bone-name array.
pub const BHK_POSE_ARRAY_NAME_ELEMENT_DTOR_WORD: usize = 0x422950;

/// The caller-supplied hooks for the pose array teardown.
pub struct BhkPoseArrayTeardownHooks {
    /// The vector destructor iterator, run over the bone-name
    /// array when it is non-null.
    pub vector_dtor_iterator: VectorDtorIteratorFn,
    /// The memory manager free, run on the bone-name array's
    /// header word, on each entry and on the entry array.
    pub memory_manager_free: MemoryManagerFreeFn,
    /// The Havok heap scalar free, run on an entry's buffer
    /// when that buffer is non-null.
    pub heap_scalar_free: HavokHeapScalarFreeFn,
    /// The base class teardown, run as the body's last step.
    pub base_destroy: RawTeardownFn,
}

/// State of the pose array object. The destructor reads the
/// bone-name array word at offset 0x0c, the entry count at
/// offset 0x10 and the entry array word at offset 0x14, and
/// writes only the table word.
#[repr(C)]
pub struct BhkPoseArrayState {
    /// Table word (offset 0).
    pub vtable: usize,
    /// Unmodelled region (offsets 0x04..0x0c); never read or
    /// written by the body.
    pub reserved_0x04: [u8; 8],
    /// Bone-name array word (offset 0x0c): an array of counted
    /// strings whose element count sits in the word four bytes
    /// before it. The word is never written.
    pub bone_names_0x0c: *mut u8,
    /// Entry count (offset 0x10), compared unsigned. The field
    /// is never written.
    pub entry_count_0x10: u32,
    /// Entry array word (offset 0x14): an array of entry
    /// pointers, re-read on every loop iteration together with
    /// the count. The word is never written.
    pub entries_0x14: *mut *mut u8,
}

impl BhkPoseArrayState {
    /// An empty object: no table word, null arrays and a zero
    /// entry count.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 8],
            bone_names_0x0c: ptr::null_mut(),
            entry_count_0x10: 0,
            entries_0x14: ptr::null_mut(),
        }
    }
}

/// Teardown for the pose array object. The steps run in
/// exactly this order:
///
/// 1. The own table word is restored at offset 0.
/// 2. When the bone-name array word is non-null, the vector
///    destructor iterator runs over it (element size 4, count
///    read from the word four bytes before the array, the
///    name element destructor word), then the memory manager
///    free runs on that header word.
/// 3. When the entry array word is non-null, each entry below
///    the unsigned count is visited: a null entry is skipped;
///    a live entry whose buffer word at its offset 4 is
///    non-null releases that buffer through the heap scalar
///    free, and the entry itself is then released through the
///    memory manager free. After the loop the memory manager
///    free runs on the entry array itself — inside the same
///    branch, so it runs even when the count is zero.
/// 4. The base teardown hook runs.
pub fn destroy_bhk_pose_array(
    state: &mut BhkPoseArrayState,
    hooks: &BhkPoseArrayTeardownHooks,
) {
    state.vtable = BHK_POSE_ARRAY_TABLE_WORD;
    let names = state.bone_names_0x0c;
    if !names.is_null() {
        // The caller guarantees the array carries its element
        // count in the word four bytes before it.
        let count = unsafe { *(names.sub(4) as *const u32) };
        (hooks.vector_dtor_iterator)(
            names,
            4,
            count,
            BHK_POSE_ARRAY_NAME_ELEMENT_DTOR_WORD,
        );
        (hooks.memory_manager_free)(unsafe { names.sub(4) });
    }
    if !state.entries_0x14.is_null() {
        let mut index: u32 = 0;
        while index < state.entry_count_0x10 {
            let array = state.entries_0x14;
            // The caller guarantees the array holds at least
            // `entry_count_0x10` entry slots.
            let item = unsafe { *array.add(index as usize) };
            if !item.is_null() {
                // The buffer word sits at the entry's offset
                // 4, a word-aligned but pointer-unaligned
                // position in this layout.
                let buffer =
                    unsafe { ptr::read_unaligned(item.add(4) as *const *mut u8) };
                if !buffer.is_null() {
                    (hooks.heap_scalar_free)(buffer);
                }
                (hooks.memory_manager_free)(item);
            }
            index += 1;
        }
        let array = state.entries_0x14;
        (hooks.memory_manager_free)(array as *mut u8);
    }
    (hooks.base_destroy)(state as *mut BhkPoseArrayState as *mut u8);
}

// ----------------------------------------------------------------
// The extended mesh shape data body: one counted item array,
// then the same base teardown as the pose array body.

/// Own class table word of the extended mesh shape data class.
pub const BHK_EXTENDED_MESH_SHAPE_DATA_TABLE_WORD: usize = 0xe7b56c;

/// Extent of the extended mesh shape data class.
pub const BHK_EXTENDED_MESH_SHAPE_DATA_EXTENT: u32 = 0x10;

/// Element destructor word run over the item array.
pub const BHK_EXTENDED_MESH_SHAPE_DATA_ELEMENT_DTOR_WORD: usize = 0x94edd0;

/// The caller-supplied hooks for the extended mesh shape data
/// teardown.
pub struct BhkExtendedMeshShapeDataTeardownHooks {
    /// The vector destructor iterator, run over the item array
    /// when it is non-null.
    pub vector_dtor_iterator: VectorDtorIteratorFn,
    /// The memory manager free, run on the item array's header
    /// word.
    pub memory_manager_free: MemoryManagerFreeFn,
    /// The base class teardown, run as the body's last step.
    pub base_destroy: RawTeardownFn,
}

/// State of the extended mesh shape data object. The
/// destructor reads only the item array word at offset 0x0c
/// and writes only the table word.
#[repr(C)]
pub struct BhkExtendedMeshShapeDataState {
    /// Table word (offset 0).
    pub vtable: usize,
    /// Unmodelled region (offsets 0x04..0x0c); never read or
    /// written by the body.
    pub reserved_0x04: [u8; 8],
    /// Item array word (offset 0x0c): an array whose element
    /// count sits in the word four bytes before it. The word
    /// is never written.
    pub items_0x0c: *mut u8,
}

impl BhkExtendedMeshShapeDataState {
    /// An empty object: no table word and a null item array.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 8],
            items_0x0c: ptr::null_mut(),
        }
    }
}

/// Teardown for the extended mesh shape data object. The
/// steps run in exactly this order:
///
/// 1. The own table word is restored at offset 0.
/// 2. When the item array word is non-null, the vector
///    destructor iterator runs over it (element size 0x14,
///    count read from the word four bytes before the array,
///    the item element destructor word), then the memory
///    manager free runs on that header word.
/// 3. The base teardown hook runs.
pub fn destroy_bhk_extended_mesh_shape_data(
    state: &mut BhkExtendedMeshShapeDataState,
    hooks: &BhkExtendedMeshShapeDataTeardownHooks,
) {
    state.vtable = BHK_EXTENDED_MESH_SHAPE_DATA_TABLE_WORD;
    let items = state.items_0x0c;
    if !items.is_null() {
        // The caller guarantees the array carries its element
        // count in the word four bytes before it.
        let count = unsafe { *(items.sub(4) as *const u32) };
        (hooks.vector_dtor_iterator)(
            items,
            0x14,
            count,
            BHK_EXTENDED_MESH_SHAPE_DATA_ELEMENT_DTOR_WORD,
        );
        (hooks.memory_manager_free)(unsafe { items.sub(4) });
    }
    (hooks.base_destroy)(state as *mut BhkExtendedMeshShapeDataState as *mut u8);
}

// ----------------------------------------------------------------
// The extra data body: a member teardown on the embedded
// member at offset 0x0c, the member's own table store, and an
// unconditional free of the member's buffer word.

/// Own class table word of the extra data class.
pub const BHK_EXTRA_DATA_TABLE_WORD: usize = 0xe7a35c;

/// Table word stored on the embedded member after its
/// teardown runs.
pub const BHK_EXTRA_DATA_MEMBER_TABLE_WORD: usize = 0xe7a348;

/// Extent of the extra data class.
pub const BHK_EXTRA_DATA_EXTENT: u32 = 0x24;

/// State of the member embedded at offset 0x0c of the extra
/// data object. The body runs the member teardown on it,
/// stores its table word and frees its buffer word at its
/// offset 4.
#[repr(C)]
pub struct BhkExtraDataMemberState {
    /// Member table word (offset 0 of the member).
    pub vtable: usize,
    /// Member buffer word (offset 4 of the member), freed
    /// unconditionally. The word is never written.
    pub buffer_0x04: *mut u8,
}

impl BhkExtraDataMemberState {
    /// An empty member: no table word and a null buffer word.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            buffer_0x04: ptr::null_mut(),
        }
    }
}

/// The caller-supplied hooks for the extra data teardown.
pub struct BhkExtraDataTeardownHooks {
    /// The member teardown, run on the embedded member before
    /// its table word is stored.
    pub member_teardown: RawTeardownFn,
    /// The plain allocator free, run on the member's buffer
    /// word unconditionally.
    pub ni_free: NiAllocatorFreeFn,
    /// The base class teardown, run as the body's last step.
    pub base_destroy: RawTeardownFn,
}

/// State of the extra data object. The destructor touches
/// only the table word and the embedded member at offset
/// 0x0c.
#[repr(C)]
pub struct BhkExtraDataState {
    /// Table word (offset 0).
    pub vtable: usize,
    /// Unmodelled region (offsets 0x04..0x0c); never read or
    /// written by the body.
    pub reserved_0x04: [u8; 8],
    /// The embedded member at offset 0x0c.
    pub member_0x0c: BhkExtraDataMemberState,
}

impl BhkExtraDataState {
    /// An empty object: no table word and an empty member.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 8],
            member_0x0c: BhkExtraDataMemberState::new(),
        }
    }
}

/// Teardown for the extra data object. The steps run in
/// exactly this order:
///
/// 1. The own table word is restored at offset 0.
/// 2. The member teardown hook runs on the embedded member
///    at offset 0x0c.
/// 3. The member's table word is stored.
/// 4. The plain allocator free runs on the member's buffer
///    word — unconditionally, so a null buffer is passed
///    through exactly as the body passes it.
/// 5. The base teardown hook runs.
pub fn destroy_bhk_extra_data(
    state: &mut BhkExtraDataState,
    hooks: &BhkExtraDataTeardownHooks,
) {
    state.vtable = BHK_EXTRA_DATA_TABLE_WORD;
    (hooks.member_teardown)(&mut state.member_0x0c as *mut BhkExtraDataMemberState as *mut u8);
    state.member_0x0c.vtable = BHK_EXTRA_DATA_MEMBER_TABLE_WORD;
    (hooks.ni_free)(state.member_0x0c.buffer_0x04);
    (hooks.base_destroy)(state as *mut BhkExtraDataState as *mut u8);
}

// ----------------------------------------------------------------
// The process context body: two Havok array buffer frees and
// nothing else. It is also the body the physics context body
// runs on its embedded sub-object.

/// Own class table word of the process context class.
pub const HK_PROCESS_CONTEXT_TABLE_WORD: usize = 0xe7bf2c;

/// State of the process context object. The destructor reads
/// the two array data words at offsets 0x08 and 0x2c and the
/// two capacity-and-flags words at offsets 0x10 and 0x34,
/// and writes only the table word.
#[repr(C)]
pub struct HkProcessContextState {
    /// Table word (offset 0).
    pub vtable: usize,
    /// Unmodelled word (offset 0x04); never read or written.
    pub reserved_0x04: [u8; 4],
    /// First array data word (offset 0x08). Never written.
    pub first_data_0x08: *mut u8,
    /// First array size word (offset 0x0c); never read or
    /// written by the body.
    pub first_size_0x0c: u32,
    /// First array capacity-and-flags word (offset 0x10).
    /// Never written.
    pub first_cap_0x10: u32,
    /// Unmodelled region (offsets 0x14..0x2c); never read or
    /// written by the body.
    pub reserved_0x14: [u8; 0x18],
    /// Second array data word (offset 0x2c). Never written.
    pub second_data_0x2c: *mut u8,
    /// Second array size word (offset 0x30); never read or
    /// written by the body.
    pub second_size_0x30: u32,
    /// Second array capacity-and-flags word (offset 0x34).
    /// Never written.
    pub second_cap_0x34: u32,
}

impl HkProcessContextState {
    /// An empty object: no table word, null array data words
    /// and zero capacity words.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 4],
            first_data_0x08: ptr::null_mut(),
            first_size_0x0c: 0,
            first_cap_0x10: 0,
            reserved_0x14: [0; 0x18],
            second_data_0x2c: ptr::null_mut(),
            second_size_0x30: 0,
            second_cap_0x34: 0,
        }
    }
}

/// Teardown for the process context object. The steps run in
/// exactly this order:
///
/// 1. The own table word is restored at offset 0.
/// 2. The second array's buffer free runs (data at offset
///    0x2c, capacity-and-flags at offset 0x34, element size
///    4).
/// 3. The first array's buffer free runs (data at offset
///    0x08, capacity-and-flags at offset 0x10, element size
///    4).
///
/// There is no base call and no final store: the body simply
/// returns after the two frees.
pub fn destroy_hk_process_context(
    state: &mut HkProcessContextState,
    heap_free: HavokHeapBufferFreeFn,
) {
    state.vtable = HK_PROCESS_CONTEXT_TABLE_WORD;
    free_havok_array_buffer(heap_free, state.second_data_0x2c, state.second_cap_0x34, 4);
    free_havok_array_buffer(heap_free, state.first_data_0x08, state.first_cap_0x10, 4);
}

// ----------------------------------------------------------------
// The physics context body: listener table stores, a reverse
// entity-removal walk over its entity array, two array buffer
// frees, a second round of listener table stores, the process
// context body on the embedded sub-object, and the shared
// base table store.

/// Own class table word of the physics context class.
pub const HKP_PHYSICS_CONTEXT_TABLE_WORD: usize = 0xe7bfa8;

/// Table word first stored on the embedded process context
/// sub-object at offset 0x08.
pub const HKP_PHYSICS_CONTEXT_SUB_OBJECT_TABLE_WORD: usize = 0xe7bf98;

/// Table words first stored on the five listener sub-objects
/// at offsets 0x58, 0x5c, 0x60, 0x64 and 0x68, in that order.
pub const HKP_PHYSICS_CONTEXT_LISTENER_TABLE_WORDS: [usize; 5] =
    [0xe7bf8c, 0xe7bf74, 0xe7bf5c, 0xe7bf4c, 0xe7bf3c];

/// Table words stored on the five listener sub-objects in
/// the second round, at offsets 0x68, 0x64, 0x60, 0x5c and
/// 0x58, in that order.
pub const HKP_PHYSICS_CONTEXT_LISTENER_BASE_TABLE_WORDS: [usize; 5] =
    [0xe7bf00, 0xe7bf10, 0xde7434, 0xdcd094, 0xe7bef4];

/// Signature of the entity-removal entry of the physics
/// context body. The entry receives the owner object and one
/// entity pointer from the entity array.
pub type PhysicsContextEntityRemoveFn = fn(*mut u8, *mut u8);

/// The caller-supplied hooks for the physics context
/// teardown.
pub struct HkpPhysicsContextTeardownHooks {
    /// The entity-removal entry, run once per entity in
    /// reverse index order.
    pub entity_remove: PhysicsContextEntityRemoveFn,
    /// The Havok heap buffer free, run on both arrays and,
    /// through the embedded process context body, on the
    /// sub-object's two arrays.
    pub heap_free: HavokHeapBufferFreeFn,
}

/// State of the physics context object. The destructor reads
/// the entity array word at offset 0x6c and its signed count
/// at offset 0x70 before any store, the array fields at
/// offsets 0x74..0x84, and writes the table words at offsets
/// 0, 0x08 and 0x58..0x6c.
#[repr(C)]
pub struct HkpPhysicsContextState {
    /// Table word (offset 0).
    pub vtable: usize,
    /// The embedded process context sub-object region
    /// (offsets 0x08..0x58); its teardown is the process
    /// context body run on the address at offset 0x08.
    pub process_context_0x08: [u8; 0x50],
    /// Listener sub-object table word (offset 0x58).
    pub listener_table_0x58: usize,
    /// Listener sub-object table word (offset 0x5c).
    pub listener_table_0x5c: usize,
    /// Listener sub-object table word (offset 0x60).
    pub listener_table_0x60: usize,
    /// Listener sub-object table word (offset 0x64).
    pub listener_table_0x64: usize,
    /// Listener sub-object table word (offset 0x68).
    pub listener_table_0x68: usize,
    /// Entity array word (offset 0x6c): an array of entity
    /// pointers, re-read on every walk iteration. Never
    /// written.
    pub entities_0x6c: *mut *mut u8,
    /// Signed entity count (offset 0x70), read once before
    /// the table stores to form the starting index. Never
    /// written.
    pub entity_count_0x70: i32,
    /// Entity array capacity-and-flags word (offset 0x74).
    /// Never written.
    pub entities_cap_0x74: u32,
    /// Second array data word (offset 0x78). Never written.
    pub second_data_0x78: *mut u8,
    /// Second array size word (offset 0x7c); never read or
    /// written by the body.
    pub second_size_0x7c: u32,
    /// Second array capacity-and-flags word (offset 0x80).
    /// Never written.
    pub second_cap_0x80: u32,
}

impl HkpPhysicsContextState {
    /// An empty object: no table words, a null entity array
    /// and zero counts and capacities.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            process_context_0x08: [0; 0x50],
            listener_table_0x58: 0,
            listener_table_0x5c: 0,
            listener_table_0x60: 0,
            listener_table_0x64: 0,
            listener_table_0x68: 0,
            entities_0x6c: ptr::null_mut(),
            entity_count_0x70: 0,
            entities_cap_0x74: 0,
            second_data_0x78: ptr::null_mut(),
            second_size_0x7c: 0,
            second_cap_0x80: 0,
        }
    }
}

/// Teardown for the physics context object. The steps run in
/// exactly this order:
///
/// 1. The starting index is formed as the entity count minus
///    one, read before any store.
/// 2. The own table word is restored at offset 0; the
///    sub-object table word is stored at offset 0x08; the
///    five listener table words are stored at offsets
///    0x58..0x6c.
/// 3. The entity-removal entry runs on each entity from the
///    starting index down to zero; a negative starting index
///    skips the walk entirely.
/// 4. The second array's buffer free runs (data at offset
///    0x78, capacity-and-flags at offset 0x80, element size
///    4), then the entity array's buffer free runs (data at
///    offset 0x6c, capacity-and-flags at offset 0x74, element
///    size 4).
/// 5. The second round of listener table words is stored at
///    offsets 0x68, 0x64, 0x60, 0x5c and 0x58.
/// 6. The process context body runs on the sub-object at
///    offset 0x08.
/// 7. The shared base table word is stored at offset 0.
pub fn destroy_hkp_physics_context(
    state: &mut HkpPhysicsContextState,
    hooks: &HkpPhysicsContextTeardownHooks,
) {
    let owner = state as *mut HkpPhysicsContextState as *mut u8;
    let mut index: i32 = state.entity_count_0x70.wrapping_sub(1);
    state.vtable = HKP_PHYSICS_CONTEXT_TABLE_WORD;
    // The sub-object's first table store, at offset 0x08.
    let sub_object = unsafe { &mut *(owner.add(0x08) as *mut HkProcessContextState) };
    sub_object.vtable = HKP_PHYSICS_CONTEXT_SUB_OBJECT_TABLE_WORD;
    state.listener_table_0x58 = HKP_PHYSICS_CONTEXT_LISTENER_TABLE_WORDS[0];
    state.listener_table_0x5c = HKP_PHYSICS_CONTEXT_LISTENER_TABLE_WORDS[1];
    state.listener_table_0x60 = HKP_PHYSICS_CONTEXT_LISTENER_TABLE_WORDS[2];
    state.listener_table_0x64 = HKP_PHYSICS_CONTEXT_LISTENER_TABLE_WORDS[3];
    state.listener_table_0x68 = HKP_PHYSICS_CONTEXT_LISTENER_TABLE_WORDS[4];
    while index >= 0 {
        let array = state.entities_0x6c;
        // The caller guarantees the array holds at least
        // `entity_count_0x70` entity pointers.
        let entity = unsafe { *array.add(index as usize) };
        (hooks.entity_remove)(owner, entity);
        index = index.wrapping_sub(1);
    }
    free_havok_array_buffer(hooks.heap_free, state.second_data_0x78, state.second_cap_0x80, 4);
    free_havok_array_buffer(
        hooks.heap_free,
        state.entities_0x6c as *mut u8,
        state.entities_cap_0x74,
        4,
    );
    state.listener_table_0x68 = HKP_PHYSICS_CONTEXT_LISTENER_BASE_TABLE_WORDS[0];
    state.listener_table_0x64 = HKP_PHYSICS_CONTEXT_LISTENER_BASE_TABLE_WORDS[1];
    state.listener_table_0x60 = HKP_PHYSICS_CONTEXT_LISTENER_BASE_TABLE_WORDS[2];
    state.listener_table_0x5c = HKP_PHYSICS_CONTEXT_LISTENER_BASE_TABLE_WORDS[3];
    state.listener_table_0x58 = HKP_PHYSICS_CONTEXT_LISTENER_BASE_TABLE_WORDS[4];
    destroy_hk_process_context(sub_object, hooks.heap_free);
    state.vtable = HKP_CONSTRAINT_DATA_BASE_TABLE_WORD;
}

// ----------------------------------------------------------------
// The constraint instance body: a sub-object table store, two
// gated object releases, a type-tagged node-list walk whose
// tail node survives, a word-counted member release, and the
// shared base table store.

/// Table word stored at offset 0 by the constraint instance
/// body; the body stores no own-class table word of its own.
pub const HKP_CONSTRAINT_INSTANCE_TABLE_WORD: usize = 0xe7ce98;

/// Type word at or above which a node of the constraint
/// instance's node list is released by the walk; the first
/// node below it ends the walk and is not freed.
pub const HKP_CONSTRAINT_INSTANCE_NODE_FREE_TYPE: u16 = 0x17;

/// Tag word carried by the node walk's heap frees.
pub const HKP_CONSTRAINT_INSTANCE_NODE_FREE_TAG: u32 = 0x2c;

/// The caller-supplied hooks for the constraint instance
/// teardown.
pub struct HkpConstraintInstanceTeardownHooks {
    /// The Havok heap buffer free, run on each freed node
    /// with the byte count read from the node's own word at
    /// its offset 0x10 and the node tag word.
    pub heap_free: HavokHeapBufferFreeFn,
    /// The common Havok object release, run on the two gated
    /// member words.
    pub object_release: HavokObjectReleaseFn,
    /// The deleting entry run on the offset-0x0c member when
    /// its word-counted release reaches zero.
    pub deleting_call: HavokMemberDeletingCallFn,
}

/// State of the constraint instance object. The destructor
/// reads the member words at offsets 0x0c, 0x14 and 0x18 and
/// the node list head at offset 0x10, and writes only the
/// table word at offset 0.
#[repr(C)]
pub struct HkpConstraintInstanceState {
    /// Table word (offset 0).
    pub vtable: usize,
    /// Unmodelled region (offsets 0x04..0x0c); never read or
    /// written by the body.
    pub reserved_0x04: [u8; 8],
    /// Word-counted member word (offset 0x0c), released last
    /// through the shared member release when non-null. The
    /// word is never written.
    pub member_0x0c: *mut u8,
    /// Node list head word (offset 0x10). The word is never
    /// written; the nodes it chains are read and freed by
    /// the walk.
    pub node_list_0x10: *mut u8,
    /// First gated member word (offset 0x14), released when
    /// non-null. The word is never written.
    pub first_0x14: *mut u8,
    /// Second gated member word (offset 0x18), released when
    /// non-null. The word is never written.
    pub second_0x18: *mut u8,
}

impl HkpConstraintInstanceState {
    /// An empty object: no table word and all member words
    /// null.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 8],
            member_0x0c: ptr::null_mut(),
            node_list_0x10: ptr::null_mut(),
            first_0x14: ptr::null_mut(),
            second_0x18: ptr::null_mut(),
        }
    }
}

/// Teardown for the constraint instance object. The steps
/// run in exactly this order:
///
/// 1. The sub-object table word is stored at offset 0.
/// 2. When the member word at offset 0x14 is non-null, the
///    object release runs on it.
/// 3. When the member word at offset 0x18 is non-null, the
///    object release runs on it.
/// 4. The node walk: starting from the head word at offset
///    0x10, while the current node is non-null-checked once
///    at entry and its type word at its offset 0 is at or
///    above the free threshold, the node's next word at its
///    offset 0x14 is read, the node is freed through the
///    heap free with the byte count from its word at offset
///    0x10 and the node tag word, and the walk continues at
///    the next node. The first node below the threshold is
///    NOT freed and ends the walk.
/// 5. When the member word at offset 0x0c is non-null, the
///    shared word-counted member release runs on it.
/// 6. The shared base table word is stored at offset 0.
pub fn destroy_hkp_constraint_instance(
    state: &mut HkpConstraintInstanceState,
    hooks: &HkpConstraintInstanceTeardownHooks,
) {
    state.vtable = HKP_CONSTRAINT_INSTANCE_TABLE_WORD;
    let first = state.first_0x14;
    if !first.is_null() {
        (hooks.object_release)(first);
    }
    let second = state.second_0x18;
    if !second.is_null() {
        (hooks.object_release)(second);
    }
    let mut node = state.node_list_0x10;
    if !node.is_null() && unsafe { *(node as *const u16) } >= HKP_CONSTRAINT_INSTANCE_NODE_FREE_TYPE
    {
        loop {
            // The caller guarantees the chain holds together
            // exactly as the body walks it: each freed node
            // supplies its own next word before it is freed,
            // and the walk's last test reads the tail node's
            // type word.
            // The next word sits at the node's offset 0x14,
            // a word-aligned but pointer-unaligned position
            // in this layout.
            let next =
                unsafe { ptr::read_unaligned(node.add(0x14) as *const *mut u8) };
            let bytes = unsafe { *(node.add(0x10) as *const u16) } as u32;
            (hooks.heap_free)(node, bytes, HKP_CONSTRAINT_INSTANCE_NODE_FREE_TAG);
            node = next;
            if unsafe { *(node as *const u16) } < HKP_CONSTRAINT_INSTANCE_NODE_FREE_TYPE {
                break;
            }
        }
    }
    let member = state.member_0x0c;
    if !member.is_null() {
        release_havok_constraint_member(member, hooks.deleting_call);
    }
    state.vtable = HKP_CONSTRAINT_DATA_BASE_TABLE_WORD;
}

// ----------------------------------------------------------------
// The simple constraint contact manager body: a gated detach
// call on behalf of its embedded constraint instance, three
// zero stores into that instance, the constraint instance
// body on it, a member teardown, and the shared base table
// store. The manager word is loaded before the table store
// and dereferenced with no null test.

/// Own class table word of the simple constraint contact
/// manager class.
pub const HKP_SIMPLE_CONSTRAINT_CONTACT_MGR_TABLE_WORD: usize = 0xe7d804;

/// Signature of the detach entry of the contact manager
/// body. The entry receives the word stored at offset 0x0c,
/// the address of the embedded instance at offset 0x44 and
/// the fixed flag word 1.
pub type ContactMgrDetachFn = fn(*mut u8, *mut u8, u32);

/// The caller-supplied hooks for the contact manager
/// teardown.
pub struct HkpSimpleConstraintContactMgrTeardownHooks {
    /// The detach entry, run when the manager word's gate
    /// word at its offset 4 is non-zero.
    pub detach_call: ContactMgrDetachFn,
    /// The member teardown, run on the sub-object at offset
    /// 0x14 after the embedded instance body.
    pub member_teardown: RawTeardownFn,
    /// The hooks the embedded constraint instance body runs
    /// with.
    pub instance_hooks: HkpConstraintInstanceTeardownHooks,
}

/// State of the simple constraint contact manager object.
/// The destructor reads the word at offset 0x0c and the
/// manager word at offset 0x3c, writes the table word and
/// the three zero stores inside the embedded instance at
/// offset 0x44, and runs the instance body on that instance.
#[repr(C)]
pub struct HkpSimpleConstraintContactMgrState {
    /// Table word (offset 0).
    pub vtable: usize,
    /// Unmodelled region (offsets 0x04..0x0c); never read or
    /// written by the body.
    pub reserved_0x04: [u8; 8],
    /// The word at offset 0x0c, passed to the detach entry.
    /// The word is never written.
    pub word_0x0c: *mut u8,
    /// The sub-object region at offset 0x14 (offsets
    /// 0x14..0x3c); only its address is passed to the member
    /// teardown.
    pub member_0x14: [u8; 0x28],
    /// Manager word (offset 0x3c), loaded before the table
    /// store; its gate word at its offset 4 decides the
    /// detach call. The word is never written.
    pub manager_0x3c: *mut u8,
    /// Unmodelled word (offset 0x40) and the padding that
    /// keeps the embedded instance region pointer-aligned in
    /// this layout; never read or written.
    pub reserved_0x40: [u8; 8],
    /// The embedded constraint instance region (offsets
    /// 0x44..0x60); the constraint instance body runs on the
    /// address at offset 0x44. The region is sized to hold
    /// the full instance state view the body runs through.
    pub instance_0x44: [u8; 0x30],
}

impl HkpSimpleConstraintContactMgrState {
    /// An empty object: no table word and null member words.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 8],
            word_0x0c: ptr::null_mut(),
            member_0x14: [0; 0x28],
            manager_0x3c: ptr::null_mut(),
            reserved_0x40: [0; 8],
            instance_0x44: [0; 0x30],
        }
    }
}

/// Teardown for the simple constraint contact manager
/// object. The steps run in exactly this order:
///
/// 1. The manager word at offset 0x3c is loaded.
/// 2. The own table word is restored at offset 0.
/// 3. When the manager's gate word at its offset 4 is
///    non-zero — the manager word itself is dereferenced
///    with no null test — the detach entry runs with the
///    word at offset 0x0c, the address of the embedded
///    instance at offset 0x44 and flag word 1.
/// 4. Three zero stores land inside the embedded instance,
///    at its offsets 0x14, 0x18 and 0x0c, in that order
///    (absolute offsets 0x58, 0x5c and 0x50).
/// 5. The constraint instance body runs on the embedded
///    instance at offset 0x44 — after the zero stores, so
///    the instance body sees those three member words as
///    null.
/// 6. The member teardown hook runs on the sub-object at
///    offset 0x14.
/// 7. The shared base table word is stored at offset 0.
pub fn destroy_hkp_simple_constraint_contact_mgr(
    state: &mut HkpSimpleConstraintContactMgrState,
    hooks: &HkpSimpleConstraintContactMgrTeardownHooks,
) {
    let manager = state.manager_0x3c;
    state.vtable = HKP_SIMPLE_CONSTRAINT_CONTACT_MGR_TABLE_WORD;
    // The caller guarantees the manager word points at a live
    // manager whose gate word sits at its offset 4: the body
    // dereferences it with no null test.
    let gate_word = unsafe { *(manager.add(4) as *const u16) };
    // The embedded instance at offset 0x44 and the sub-object
    // at offset 0x14 are passed by address.
    let instance_ptr = &mut state.instance_0x44 as *mut [u8; 0x30] as *mut u8;
    let member_ptr = &mut state.member_0x14 as *mut [u8; 0x28] as *mut u8;
    if gate_word != 0 {
        (hooks.detach_call)(state.word_0x0c, instance_ptr, 1);
    }
    let instance = unsafe { &mut *(instance_ptr as *mut HkpConstraintInstanceState) };
    instance.first_0x14 = ptr::null_mut();
    instance.second_0x18 = ptr::null_mut();
    instance.member_0x0c = ptr::null_mut();
    destroy_hkp_constraint_instance(instance, &hooks.instance_hooks);
    (hooks.member_teardown)(member_ptr);
    state.vtable = HKP_CONSTRAINT_DATA_BASE_TABLE_WORD;
}

// ----------------------------------------------------------------
// The constraint chain instance body: an ungated element
// release loop, a word-counted member release with no outer
// null test, one array buffer free, and a tail jump into the
// constraint instance body on the same object.

/// Own class table word of the constraint chain instance
/// class.
pub const HKP_CONSTRAINT_CHAIN_INSTANCE_TABLE_WORD: usize = 0xe84bf8;

/// The caller-supplied hooks for the chain instance
/// teardown.
pub struct HkpConstraintChainInstanceTeardownHooks {
    /// The common Havok object release, run on every element
    /// the signed count covers, with no null test.
    pub object_release: HavokObjectReleaseFn,
    /// The deleting entry run on the offset-0x38 member when
    /// its word-counted release reaches zero.
    pub deleting_call: HavokMemberDeletingCallFn,
    /// The Havok heap buffer free, run on the element array
    /// and, through the tail-called instance body, on its
    /// nodes.
    pub heap_free: HavokHeapBufferFreeFn,
}

/// State of the constraint chain instance object. The
/// destructor reads the element array word at offset 0x2c,
/// the signed count at offset 0x30, the capacity-and-flags
/// word at offset 0x34 and the member word at offset 0x38,
/// and writes only the table word. Its leading layout
/// (offsets 0x00..0x1c) is the constraint instance layout,
/// which the tail-called instance body then reads.
#[repr(C)]
pub struct HkpConstraintChainInstanceState {
    /// Table word (offset 0).
    pub vtable: usize,
    /// Leading region shared with the constraint instance
    /// layout (offsets 0x04..0x2c); the chain body itself
    /// never reads or writes it, the tail-called instance
    /// body does.
    pub reserved_0x04: [u8; 0x28],
    /// Element array word (offset 0x2c): an array of object
    /// pointers, re-read on every loop iteration. The word
    /// is never written.
    pub elements_0x2c: *mut *mut u8,
    /// Signed element count (offset 0x30), re-read on every
    /// loop iteration. The field is never written.
    pub element_count_0x30: i32,
    /// Element array capacity-and-flags word (offset 0x34).
    /// The field is never written.
    pub elements_cap_0x34: u32,
    /// Word-counted member word (offset 0x38), released with
    /// no outer null test. The word is never written.
    pub member_0x38: *mut u8,
}

impl HkpConstraintChainInstanceState {
    /// An empty object: no table word, a null element array
    /// and a zero count.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 0x28],
            elements_0x2c: ptr::null_mut(),
            element_count_0x30: 0,
            elements_cap_0x34: 0,
            member_0x38: ptr::null_mut(),
        }
    }
}

/// Teardown for the constraint chain instance object. The
/// steps run in exactly this order:
///
/// 1. The own table word is restored at offset 0.
/// 2. The object release runs on every element below the
///    signed count — ungated, exactly as the body
///    dereferences every element it covers.
/// 3. The shared word-counted member release runs on the
///    member word at offset 0x38 — with NO outer null test;
///    the member's own gate word decides.
/// 4. The element array's buffer free runs (data at offset
///    0x2c, capacity-and-flags at offset 0x34, element size
///    4).
/// 5. The body tail-jumps into the constraint instance body
///    on this very object: the instance body stores its
///    table word at offset 0, runs its gated releases and
///    node walk over the shared leading layout, releases
///    the member at offset 0x0c and stores the shared base
///    table word.
pub fn destroy_hkp_constraint_chain_instance(
    state: &mut HkpConstraintChainInstanceState,
    hooks: &HkpConstraintChainInstanceTeardownHooks,
) {
    state.vtable = HKP_CONSTRAINT_CHAIN_INSTANCE_TABLE_WORD;
    let mut index: i32 = 0;
    while index < state.element_count_0x30 {
        let array = state.elements_0x2c;
        // The caller guarantees the array holds at least
        // `element_count_0x30` live objects: the body
        // dereferences each element with no null test.
        let object = unsafe { *array.add(index as usize) };
        (hooks.object_release)(object);
        index += 1;
    }
    release_havok_constraint_member(state.member_0x38, hooks.deleting_call);
    free_havok_array_buffer(
        hooks.heap_free,
        state.elements_0x2c as *mut u8,
        state.elements_cap_0x34,
        4,
    );
    let instance_hooks = HkpConstraintInstanceTeardownHooks {
        heap_free: hooks.heap_free,
        object_release: hooks.object_release,
        deleting_call: hooks.deleting_call,
    };
    let instance = unsafe {
        &mut *(state as *mut HkpConstraintChainInstanceState as *mut HkpConstraintInstanceState)
    };
    destroy_hkp_constraint_instance(instance, &instance_hooks);
}

// ----------------------------------------------------------------
// The character point collector body: an ungated element
// release loop over its point array, then six Havok array
// buffer frees over its three arrays. The first free of each
// array is followed by an array-state reset (data word zero,
// size word zero, capacity word keeping only its top two
// flag bits and gaining the sign bit), which makes the
// second free of each array — issued later in member-destroy
// order — dead in practice: its capacity word always has
// the sign bit set after the reset.

/// Own class table word of the character point collector
/// class.
pub const BHK_CHARACTER_POINT_COLLECTOR_TABLE_WORD: usize = 0xe7c654;

/// The caller-supplied hooks for the character point
/// collector teardown.
pub struct BhkCharacterPointCollectorTeardownHooks {
    /// The common Havok object release, run on every point
    /// element the signed count covers, with no null test.
    pub object_release: HavokObjectReleaseFn,
    /// The Havok heap buffer free, run at the six array free
    /// sites.
    pub heap_free: HavokHeapBufferFreeFn,
    /// The base class teardown, run as the body's last step.
    pub base_destroy: RawTeardownFn,
}

/// State of the character point collector object. The
/// destructor reads the point array at offsets 0x224..0x230
/// and the two further arrays at offsets 0x230..0x23c and
/// 0x23c..0x248, writes the table word, and rewrites all
/// three arrays' fields in the three resets.
#[repr(C)]
pub struct BhkCharacterPointCollectorState {
    /// Table word (offset 0).
    pub vtable: usize,
    /// Unmodelled region (offsets 0x04..0x224); never read
    /// or written by the body.
    pub reserved_0x04: [u8; 0x220],
    /// Point array data word (offset 0x224): an array of
    /// object pointers.
    pub points_data_0x224: *mut u8,
    /// Point array signed size (offset 0x228).
    pub points_size_0x228: i32,
    /// Point array capacity-and-flags word (offset 0x22c).
    pub points_cap_0x22c: u32,
    /// Third array data word (offset 0x230).
    pub third_data_0x230: *mut u8,
    /// Third array size word (offset 0x234).
    pub third_size_0x234: i32,
    /// Third array capacity-and-flags word (offset 0x238).
    pub third_cap_0x238: u32,
    /// Second array data word (offset 0x23c).
    pub second_data_0x23c: *mut u8,
    /// Second array size word (offset 0x240).
    pub second_size_0x240: i32,
    /// Second array capacity-and-flags word (offset 0x244).
    pub second_cap_0x244: u32,
}

impl BhkCharacterPointCollectorState {
    /// An empty object: no table word, null array data words
    /// and zero sizes and capacities.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 0x220],
            points_data_0x224: ptr::null_mut(),
            points_size_0x228: 0,
            points_cap_0x22c: 0,
            third_data_0x230: ptr::null_mut(),
            third_size_0x234: 0,
            third_cap_0x238: 0,
            second_data_0x23c: ptr::null_mut(),
            second_size_0x240: 0,
            second_cap_0x244: 0,
        }
    }
}

/// One array-state reset of the point collector body: the
/// data word and the size word are zeroed, and the capacity
/// word keeps only its top two flag bits and gains the sign
/// bit. The reset runs whether or not the preceding buffer
/// free fired.
fn reset_collector_array(data: &mut *mut u8, size: &mut i32, cap_flags: &mut u32) {
    let old = *cap_flags;
    *data = ptr::null_mut();
    *size = 0;
    *cap_flags = (old & 0xc0000000) | 0x80000000;
}

/// Teardown for the character point collector object. The
/// steps run in exactly this order:
///
/// 1. The own table word is restored at offset 0.
/// 2. The object release runs on every point element below
///    the signed size at offset 0x228 — ungated.
/// 3. The point array's buffer free runs (element size 4),
///    then the point array's fields are reset.
/// 4. The second array's buffer free runs (element size
///    0x40), then its fields are reset.
/// 5. The third array's buffer free runs (element size 4),
///    then its fields are reset.
/// 6. The second array's buffer free runs a second time,
///    then the third array's, then the point array's — each
///    dead after its reset, whose capacity word carries the
///    sign bit, so none of the three reaches the heap free.
/// 7. The base teardown hook runs.
pub fn destroy_bhk_character_point_collector(
    state: &mut BhkCharacterPointCollectorState,
    hooks: &BhkCharacterPointCollectorTeardownHooks,
) {
    state.vtable = BHK_CHARACTER_POINT_COLLECTOR_TABLE_WORD;
    let mut index: i32 = 0;
    while index < state.points_size_0x228 {
        let array = state.points_data_0x224 as *mut *mut u8;
        // The caller guarantees the array holds at least
        // `points_size_0x228` live objects: the body
        // dereferences each element with no null test.
        let object = unsafe { *array.add(index as usize) };
        (hooks.object_release)(object);
        index += 1;
    }
    free_havok_array_buffer(
        hooks.heap_free,
        state.points_data_0x224,
        state.points_cap_0x22c,
        4,
    );
    reset_collector_array(
        &mut state.points_data_0x224,
        &mut state.points_size_0x228,
        &mut state.points_cap_0x22c,
    );
    free_havok_array_buffer(hooks.heap_free, state.second_data_0x23c, state.second_cap_0x244, 0x40);
    reset_collector_array(
        &mut state.second_data_0x23c,
        &mut state.second_size_0x240,
        &mut state.second_cap_0x244,
    );
    free_havok_array_buffer(hooks.heap_free, state.third_data_0x230, state.third_cap_0x238, 4);
    reset_collector_array(
        &mut state.third_data_0x230,
        &mut state.third_size_0x234,
        &mut state.third_cap_0x238,
    );
    // Second frees, in member-destroy order: second array,
    // third array, point array. Each is dead after its
    // reset above; the calls are kept as explicit steps.
    free_havok_array_buffer(hooks.heap_free, state.second_data_0x23c, state.second_cap_0x244, 0x40);
    free_havok_array_buffer(hooks.heap_free, state.third_data_0x230, state.third_cap_0x238, 4);
    free_havok_array_buffer(
        hooks.heap_free,
        state.points_data_0x224,
        state.points_cap_0x22c,
        4,
    );
    (hooks.base_destroy)(state as *mut BhkCharacterPointCollectorState as *mut u8);
}

// ----------------------------------------------------------------
// The physics system body: two gated element release loops,
// two gated word-counted element release loops, four array
// buffer frees in reverse array order, and the shared base
// table store. Each loop's count is read once, before its
// first iteration; each loop's array word is re-read on every
// iteration.

/// Own class table word of the physics system class.
pub const HKP_PHYSICS_SYSTEM_TABLE_WORD: usize = 0xe7d9ac;

/// The caller-supplied hooks for the physics system teardown.
pub struct HkpPhysicsSystemTeardownHooks {
    /// The common Havok object release, run on every non-null
    /// element of the first and fourth arrays.
    pub object_release: HavokObjectReleaseFn,
    /// The deleting entry run on an element of the second or
    /// third array when its word-counted release reaches zero.
    pub deleting_call: HavokMemberDeletingCallFn,
    /// The Havok heap buffer free, run on the four arrays.
    pub heap_free: HavokHeapBufferFreeFn,
}

/// State of the physics system object. The destructor reads
/// the four array triples at offsets 0x08..0x38 and writes
/// only the table word.
#[repr(C)]
pub struct HkpPhysicsSystemState {
    /// Table word (offset 0).
    pub vtable: usize,
    /// Unmodelled word (offset 0x04); never read or written.
    pub reserved_0x04: [u8; 4],
    /// First array data word (offset 0x08): an array of
    /// object pointers, re-read on every loop iteration.
    pub first_data_0x08: *mut *mut u8,
    /// First array signed count (offset 0x0c), read once
    /// before the first loop.
    pub first_count_0x0c: i32,
    /// First array capacity-and-flags word (offset 0x10).
    pub first_cap_0x10: u32,
    /// Second array data word (offset 0x14), re-read on every
    /// loop iteration.
    pub second_data_0x14: *mut *mut u8,
    /// Second array signed count (offset 0x18), read once
    /// before its loop.
    pub second_count_0x18: i32,
    /// Second array capacity-and-flags word (offset 0x1c).
    pub second_cap_0x1c: u32,
    /// Third array data word (offset 0x20), re-read on every
    /// loop iteration.
    pub third_data_0x20: *mut *mut u8,
    /// Third array signed count (offset 0x24), read once
    /// before its loop.
    pub third_count_0x24: i32,
    /// Third array capacity-and-flags word (offset 0x28).
    pub third_cap_0x28: u32,
    /// Fourth array data word (offset 0x2c), re-read on every
    /// loop iteration.
    pub fourth_data_0x2c: *mut *mut u8,
    /// Fourth array signed count (offset 0x30), read once
    /// before its loop.
    pub fourth_count_0x30: i32,
    /// Fourth array capacity-and-flags word (offset 0x34).
    pub fourth_cap_0x34: u32,
}

impl HkpPhysicsSystemState {
    /// An empty object: no table word, null array data words
    /// and zero counts and capacities.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 4],
            first_data_0x08: ptr::null_mut(),
            first_count_0x0c: 0,
            first_cap_0x10: 0,
            second_data_0x14: ptr::null_mut(),
            second_count_0x18: 0,
            second_cap_0x1c: 0,
            third_data_0x20: ptr::null_mut(),
            third_count_0x24: 0,
            third_cap_0x28: 0,
            fourth_data_0x2c: ptr::null_mut(),
            fourth_count_0x30: 0,
            fourth_cap_0x34: 0,
        }
    }
}

/// Teardown for the physics system object. The steps run in
/// exactly this order:
///
/// 1. The own table word is restored at offset 0.
/// 2. The object release runs on every non-null element of
///    the first array (data at offset 0x08, count at offset
///    0x0c).
/// 3. The object release runs on every non-null element of
///    the fourth array (data at offset 0x2c, count at offset
///    0x30).
/// 4. The shared word-counted release runs on every non-null
///    element of the second array (data at offset 0x14,
///    count at offset 0x18).
/// 5. The shared word-counted release runs on every non-null
///    element of the third array (data at offset 0x20, count
///    at offset 0x24).
/// 6. Four array buffer frees run in reverse array order:
///    fourth (capacity at offset 0x34), third (offset 0x28),
///    second (offset 0x1c), first (offset 0x10), each with
///    element size 4.
/// 7. The shared base table word is stored at offset 0.
pub fn destroy_hkp_physics_system(
    state: &mut HkpPhysicsSystemState,
    hooks: &HkpPhysicsSystemTeardownHooks,
) {
    state.vtable = HKP_PHYSICS_SYSTEM_TABLE_WORD;
    let first_count = state.first_count_0x0c;
    let mut index: i32 = 0;
    while index < first_count {
        let array = state.first_data_0x08;
        // The caller guarantees the array holds at least
        // `first_count_0x0c` elements.
        let object = unsafe { *array.add(index as usize) };
        if !object.is_null() {
            (hooks.object_release)(object);
        }
        index += 1;
    }
    let fourth_count = state.fourth_count_0x30;
    let mut index: i32 = 0;
    while index < fourth_count {
        let array = state.fourth_data_0x2c;
        let object = unsafe { *array.add(index as usize) };
        if !object.is_null() {
            (hooks.object_release)(object);
        }
        index += 1;
    }
    let second_count = state.second_count_0x18;
    let mut index: i32 = 0;
    while index < second_count {
        let array = state.second_data_0x14;
        let object = unsafe { *array.add(index as usize) };
        if !object.is_null() {
            release_havok_constraint_member(object, hooks.deleting_call);
        }
        index += 1;
    }
    let third_count = state.third_count_0x24;
    let mut index: i32 = 0;
    while index < third_count {
        let array = state.third_data_0x20;
        let object = unsafe { *array.add(index as usize) };
        if !object.is_null() {
            release_havok_constraint_member(object, hooks.deleting_call);
        }
        index += 1;
    }
    free_havok_array_buffer(
        hooks.heap_free,
        state.fourth_data_0x2c as *mut u8,
        state.fourth_cap_0x34,
        4,
    );
    free_havok_array_buffer(
        hooks.heap_free,
        state.third_data_0x20 as *mut u8,
        state.third_cap_0x28,
        4,
    );
    free_havok_array_buffer(
        hooks.heap_free,
        state.second_data_0x14 as *mut u8,
        state.second_cap_0x1c,
        4,
    );
    free_havok_array_buffer(
        hooks.heap_free,
        state.first_data_0x08 as *mut u8,
        state.first_cap_0x10,
        4,
    );
    state.vtable = HKP_CONSTRAINT_DATA_BASE_TABLE_WORD;
}

// ----------------------------------------------------------------
// The three-axis sweep body: a per-row buffer free over a
// strided row array, an unconditional scalar free of the row
// array itself, three array buffer frees in reverse offset
// order, one wider-element array free, and a tail jump into
// the base body. Each row is viewed four bytes into its
// sixteen-byte stride: the row's data word sits at the view
// base and its capacity-and-flags word eight bytes later.

/// Own class table word of the three-axis sweep class.
pub const HKP3_AXIS_SWEEP_TABLE_WORD: usize = 0xe7dd3c;

/// Byte stride of one row of the sweep's row array.
pub const HKP3_AXIS_SWEEP_ROW_STRIDE: usize = 0x10;

/// Byte offset of a row's view inside its stride: the row's
/// data word is read four bytes into the stride and its
/// capacity-and-flags word twelve bytes into the stride.
pub const HKP3_AXIS_SWEEP_ROW_VIEW_OFFSET: usize = 4;

/// The caller-supplied hooks for the three-axis sweep
/// teardown.
pub struct Hkp3AxisSweepTeardownHooks {
    /// The Havok heap buffer free, run on each row buffer and
    /// on the four arrays.
    pub heap_free: HavokHeapBufferFreeFn,
    /// The Havok heap scalar free, run unconditionally on the
    /// row array base.
    pub heap_scalar_free: HavokHeapScalarFreeFn,
    /// The base class teardown, tail-jumped into as the
    /// body's last step.
    pub base_destroy: RawTeardownFn,
}

/// State of the three-axis sweep object. The destructor reads
/// the array triples at offsets 0xa0..0xd0, the signed row
/// count at offset 0xd0 and the row array base at offset
/// 0xd8, and writes only the table word.
#[repr(C)]
pub struct Hkp3AxisSweepState {
    /// Table word (offset 0).
    pub vtable: usize,
    /// Unmodelled region (offsets 0x04..0xa0); never read or
    /// written by the body.
    pub reserved_0x04: [u8; 0x9c],
    /// Wide-element array data word (offset 0xa0). Never
    /// written.
    pub wide_data_0xa0: *mut u8,
    /// Wide-element array size word (offset 0xa4); never read
    /// or written by the body.
    pub wide_size_0xa4: i32,
    /// Wide-element array capacity-and-flags word (offset
    /// 0xa8). Never written.
    pub wide_cap_0xa8: u32,
    /// First list array data word (offset 0xac). Never
    /// written.
    pub list0_data_0xac: *mut u8,
    /// First list array size word (offset 0xb0); never read
    /// or written by the body.
    pub list0_size_0xb0: i32,
    /// First list array capacity-and-flags word (offset
    /// 0xb4). Never written.
    pub list0_cap_0xb4: u32,
    /// Second list array data word (offset 0xb8). Never
    /// written.
    pub list1_data_0xb8: *mut u8,
    /// Second list array size word (offset 0xbc); never read
    /// or written by the body.
    pub list1_size_0xbc: i32,
    /// Second list array capacity-and-flags word (offset
    /// 0xc0). Never written.
    pub list1_cap_0xc0: u32,
    /// Third list array data word (offset 0xc4). Never
    /// written.
    pub list2_data_0xc4: *mut u8,
    /// Third list array size word (offset 0xc8); never read
    /// or written by the body.
    pub list2_size_0xc8: i32,
    /// Third list array capacity-and-flags word (offset
    /// 0xcc). Never written.
    pub list2_cap_0xcc: u32,
    /// Signed row count (offset 0xd0), re-read on every loop
    /// iteration. Never written.
    pub row_count_0xd0: i32,
    /// Unmodelled word (offset 0xd4); never read or written.
    pub reserved_0xd4: [u8; 4],
    /// Row array base word (offset 0xd8), re-read on every
    /// loop iteration and freed through the scalar free.
    /// Never written.
    pub rows_0xd8: *mut u8,
}

impl Hkp3AxisSweepState {
    /// An empty object: no table word, null array data words
    /// and zero counts and capacities.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 0x9c],
            wide_data_0xa0: ptr::null_mut(),
            wide_size_0xa4: 0,
            wide_cap_0xa8: 0,
            list0_data_0xac: ptr::null_mut(),
            list0_size_0xb0: 0,
            list0_cap_0xb4: 0,
            list1_data_0xb8: ptr::null_mut(),
            list1_size_0xbc: 0,
            list1_cap_0xc0: 0,
            list2_data_0xc4: ptr::null_mut(),
            list2_size_0xc8: 0,
            list2_cap_0xcc: 0,
            row_count_0xd0: 0,
            reserved_0xd4: [0; 4],
            rows_0xd8: ptr::null_mut(),
        }
    }
}

/// Teardown for the three-axis sweep object. The steps run
/// in exactly this order:
///
/// 1. The own table word is restored at offset 0.
/// 2. For each row below the signed count at offset 0xd0:
///    the row view sits four bytes into the row's
///    sixteen-byte stride from the base at offset 0xd8; when
///    the row's capacity-and-flags word (eight bytes into
///    the view) is non-negative, the row's buffer (at the
///    view base) is freed with a byte count of the masked
///    capacity times two and the fixed tag word.
/// 3. The heap scalar free runs on the row array base,
///    unconditionally.
/// 4. Three array buffer frees run in reverse offset order:
///    data at offset 0xc4 (capacity at offset 0xcc), data at
///    offset 0xb8 (capacity at offset 0xc0), data at offset
///    0xac (capacity at offset 0xb4), each with element
///    size 4.
/// 5. The wide-element array's buffer free runs (data at
///    offset 0xa0, capacity at offset 0xa8, element size
///    0x10).
/// 6. The body tail-jumps into the base teardown hook.
pub fn destroy_hkp3_axis_sweep(
    state: &mut Hkp3AxisSweepState,
    hooks: &Hkp3AxisSweepTeardownHooks,
) {
    state.vtable = HKP3_AXIS_SWEEP_TABLE_WORD;
    let mut index: i32 = 0;
    while index < state.row_count_0xd0 {
        let base = state.rows_0xd8;
        // The caller guarantees the row array holds at least
        // `row_count_0xd0` rows of the fixed stride.
        let row = unsafe {
            base.add(HKP3_AXIS_SWEEP_ROW_VIEW_OFFSET)
                .add((index as usize) * HKP3_AXIS_SWEEP_ROW_STRIDE)
        };
        // The row view sits four bytes into the stride, so
        // both row words are read unaligned.
        let cap_flags = unsafe { ptr::read_unaligned(row.add(8) as *const u32) };
        if (cap_flags as i32) >= 0 {
            let data = unsafe { ptr::read_unaligned(row as *const *mut u8) };
            (hooks.heap_free)(
                data,
                (cap_flags & HAVOK_ARRAY_CAPACITY_MASK).wrapping_mul(2),
                HAVOK_ARRAY_FREE_TAG,
            );
        }
        index += 1;
    }
    (hooks.heap_scalar_free)(state.rows_0xd8);
    free_havok_array_buffer(hooks.heap_free, state.list2_data_0xc4, state.list2_cap_0xcc, 4);
    free_havok_array_buffer(hooks.heap_free, state.list1_data_0xb8, state.list1_cap_0xc0, 4);
    free_havok_array_buffer(hooks.heap_free, state.list0_data_0xac, state.list0_cap_0xb4, 4);
    free_havok_array_buffer(hooks.heap_free, state.wide_data_0xa0, state.wide_cap_0xa8, 0x10);
    (hooks.base_destroy)(state as *mut Hkp3AxisSweepState as *mut u8);
}

// ----------------------------------------------------------------
// The storage mesh shape body: two table stores, a
// word-counted release over every element with NO per-element
// null test, one array buffer free, and a tail jump into the
// base body.

/// Own class table word of the storage mesh shape class.
pub const HKP_STORAGE_MESH_SHAPE_TABLE_WORD: usize = 0xe7fd70;

/// Table word stored on the sub-object at offset 0x10.
pub const HKP_STORAGE_MESH_SHAPE_SUB_OBJECT_TABLE_WORD: usize = 0xe7fd4c;

/// The caller-supplied hooks for the storage mesh shape
/// teardown.
pub struct HkpStorageMeshShapeTeardownHooks {
    /// The deleting entry run on an element when its
    /// word-counted release reaches zero.
    pub deleting_call: HavokMemberDeletingCallFn,
    /// The Havok heap buffer free, run on the element array.
    pub heap_free: HavokHeapBufferFreeFn,
    /// The base class teardown, tail-jumped into as the
    /// body's last step.
    pub base_destroy: RawTeardownFn,
}

/// State of the storage mesh shape object. The destructor
/// reads the element array word at offset 0x60, its signed
/// count at offset 0x64 and its capacity-and-flags word at
/// offset 0x68, and writes the two table words.
#[repr(C)]
pub struct HkpStorageMeshShapeState {
    /// Table word (offset 0).
    pub vtable: usize,
    /// Unmodelled region (offsets 0x04..0x10); never read or
    /// written by the body.
    pub reserved_0x04: [u8; 0x0c],
    /// Sub-object table word (offset 0x10).
    pub sub_table_0x10: usize,
    /// Unmodelled region (offsets 0x14..0x60); never read or
    /// written by the body.
    pub reserved_0x14: [u8; 0x4c],
    /// Element array word (offset 0x60): an array of object
    /// pointers, re-read on every loop iteration. Never
    /// written.
    pub elements_0x60: *mut *mut u8,
    /// Signed element count (offset 0x64), re-read on every
    /// loop iteration. Never written.
    pub element_count_0x64: i32,
    /// Element array capacity-and-flags word (offset 0x68).
    /// Never written.
    pub elements_cap_0x68: u32,
}

impl HkpStorageMeshShapeState {
    /// An empty object: no table words, a null element array
    /// and a zero count.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 0x0c],
            sub_table_0x10: 0,
            reserved_0x14: [0; 0x4c],
            elements_0x60: ptr::null_mut(),
            element_count_0x64: 0,
            elements_cap_0x68: 0,
        }
    }
}

/// Teardown for the storage mesh shape object. The steps run
/// in exactly this order:
///
/// 1. The own table word is restored at offset 0 and the
///    sub-object table word is stored at offset 0x10.
/// 2. The shared word-counted release runs on every element
///    below the signed count at offset 0x64 — with NO
///    per-element null test: the element's gate word is read
///    directly, exactly as the body does.
/// 3. The element array's buffer free runs (data at offset
///    0x60, capacity-and-flags at offset 0x68, element
///    size 4).
/// 4. The body tail-jumps into the base teardown hook.
pub fn destroy_hkp_storage_mesh_shape(
    state: &mut HkpStorageMeshShapeState,
    hooks: &HkpStorageMeshShapeTeardownHooks,
) {
    state.vtable = HKP_STORAGE_MESH_SHAPE_TABLE_WORD;
    state.sub_table_0x10 = HKP_STORAGE_MESH_SHAPE_SUB_OBJECT_TABLE_WORD;
    let mut index: i32 = 0;
    while index < state.element_count_0x64 {
        let array = state.elements_0x60;
        // The caller guarantees the array holds at least
        // `element_count_0x64` live elements: the body reads
        // each element's gate word with no null test.
        let object = unsafe { *array.add(index as usize) };
        release_havok_constraint_member(object, hooks.deleting_call);
        index += 1;
    }
    free_havok_array_buffer(
        hooks.heap_free,
        state.elements_0x60 as *mut u8,
        state.elements_cap_0x68,
        4,
    );
    (hooks.base_destroy)(state as *mut HkpStorageMeshShapeState as *mut u8);
}

// ----------------------------------------------------------------
// The character proxy body: three table stores, two listener
// removal loops each followed by an unconditional zero store
// of its count word, an unconditional world lock-and-release
// pair, four array buffer frees, and three base table stores.

/// Own class table word of the character proxy class.
pub const HKP_CHARACTER_PROXY_TABLE_WORD: usize = 0xe3691c;

/// Table words first stored on the two listener sub-objects
/// at offsets 0x08 and 0x0c.
pub const HKP_CHARACTER_PROXY_LISTENER_TABLE_WORDS: [usize; 2] = [0xe36904, 0xe368ec];

/// Table words stored on the two listener sub-objects in the
/// final round, at offsets 0x0c and 0x08, in that order.
pub const HKP_CHARACTER_PROXY_LISTENER_BASE_TABLE_WORDS: [usize; 2] = [0xde7434, 0xdcd094];

/// Fixed mode word carried by the world lock call.
pub const HKP_CHARACTER_PROXY_WORLD_LOCK_MODE: u32 = 0x1300;

/// Signature of a listener removal entry of the character
/// proxy body. The entry receives one array element and the
/// address of the listener sub-object it is removed from.
pub type CharacterProxyListenerRemoveFn = fn(*mut u8, *mut u8);

/// Signature of the world lock entry of the character proxy
/// body. The entry receives the world object and the fixed
/// mode word; its scratch output word is internal to the
/// entry and carries no modelled state.
pub type CharacterProxyWorldLockFn = fn(*mut u8, u32);

/// The caller-supplied hooks for the character proxy
/// teardown.
pub struct HkpCharacterProxyTeardownHooks {
    /// The entity listener removal entry, run once per
    /// element of the array at offset 0x8c with the address
    /// of the sub-object at offset 0x08.
    pub entity_listener_remove: CharacterProxyListenerRemoveFn,
    /// The phantom listener removal entry, run once per
    /// element of the array at offset 0x98 with the address
    /// of the sub-object at offset 0x0c.
    pub phantom_listener_remove: CharacterProxyListenerRemoveFn,
    /// The world lock entry, run unconditionally on the world
    /// word at offset 0x30 with the fixed mode word.
    pub world_lock: CharacterProxyWorldLockFn,
    /// The common Havok object release, run unconditionally
    /// on the world word right after the lock entry.
    pub object_release: HavokObjectReleaseFn,
    /// The Havok heap buffer free, run on the four arrays.
    pub heap_free: HavokHeapBufferFreeFn,
}

/// State of the character proxy object. The destructor reads
/// the world word at offset 0x30 and the four array triples
/// at offsets 0x74..0xa4, writes the table words at offsets
/// 0, 0x08 and 0x0c, and zeroes the two counts at offsets
/// 0x90 and 0x9c.
#[repr(C)]
pub struct HkpCharacterProxyState {
    /// Table word (offset 0).
    pub vtable: usize,
    /// First listener sub-object table word (offset 0x08).
    pub listener_table_0x08: usize,
    /// Second listener sub-object table word (offset 0x0c).
    pub listener_table_0x0c: usize,
    /// Unmodelled region (offsets 0x10..0x30); never read or
    /// written by the body.
    pub reserved_0x10: [u8; 0x20],
    /// World word (offset 0x30), read twice: once for the
    /// lock entry and once for the release. Never written.
    pub world_0x30: *mut u8,
    /// Unmodelled region (offsets 0x34..0x74); never read or
    /// written by the body.
    pub reserved_0x34: [u8; 0x40],
    /// Fourth array data word (offset 0x74). Never written.
    pub fourth_data_0x74: *mut u8,
    /// Fourth array size word (offset 0x78); never read or
    /// written by the body.
    pub fourth_size_0x78: i32,
    /// Fourth array capacity-and-flags word (offset 0x7c).
    /// Never written.
    pub fourth_cap_0x7c: u32,
    /// Third array data word (offset 0x80). Never written.
    pub third_data_0x80: *mut u8,
    /// Third array size word (offset 0x84); never read or
    /// written by the body.
    pub third_size_0x84: i32,
    /// Third array capacity-and-flags word (offset 0x88).
    /// Never written.
    pub third_cap_0x88: u32,
    /// Entity array data word (offset 0x8c): an array of
    /// object pointers, re-read on every loop iteration.
    /// Never written.
    pub entities_0x8c: *mut *mut u8,
    /// Entity array signed count (offset 0x90), re-read on
    /// every loop iteration and zeroed after the first loop.
    pub entity_count_0x90: i32,
    /// Entity array capacity-and-flags word (offset 0x94).
    /// Never written.
    pub entities_cap_0x94: u32,
    /// Phantom array data word (offset 0x98): an array of
    /// object pointers, re-read on every loop iteration.
    /// Never written.
    pub phantoms_0x98: *mut *mut u8,
    /// Phantom array signed count (offset 0x9c), re-read on
    /// every loop iteration and zeroed before the world
    /// sequence.
    pub phantom_count_0x9c: i32,
    /// Phantom array capacity-and-flags word (offset 0xa0).
    /// Never written.
    pub phantoms_cap_0xa0: u32,
}

impl HkpCharacterProxyState {
    /// An empty object: no table words, a null world word,
    /// null array data words and zero counts and capacities.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            listener_table_0x08: 0,
            listener_table_0x0c: 0,
            reserved_0x10: [0; 0x20],
            world_0x30: ptr::null_mut(),
            reserved_0x34: [0; 0x40],
            fourth_data_0x74: ptr::null_mut(),
            fourth_size_0x78: 0,
            fourth_cap_0x7c: 0,
            third_data_0x80: ptr::null_mut(),
            third_size_0x84: 0,
            third_cap_0x88: 0,
            entities_0x8c: ptr::null_mut(),
            entity_count_0x90: 0,
            entities_cap_0x94: 0,
            phantoms_0x98: ptr::null_mut(),
            phantom_count_0x9c: 0,
            phantoms_cap_0xa0: 0,
        }
    }
}

/// Teardown for the character proxy object. The steps run in
/// exactly this order:
///
/// 1. The own table word is restored at offset 0 and the two
///    listener table words are stored at offsets 0x08 and
///    0x0c.
/// 2. The entity listener removal entry runs on every
///    element of the array at offset 0x8c below the signed
///    count at offset 0x90, with the address of the
///    sub-object at offset 0x08.
/// 3. The count word at offset 0x90 is zeroed,
///    unconditionally.
/// 4. The phantom listener removal entry runs on every
///    element of the array at offset 0x98 below the signed
///    count at offset 0x9c, with the address of the
///    sub-object at offset 0x0c.
/// 5. The count word at offset 0x9c is zeroed,
///    unconditionally.
/// 6. The world lock entry runs on the world word at offset
///    0x30 with the fixed mode word, then the object release
///    runs on the world word — both unconditionally, with no
///    null test on the world word.
/// 7. Four array buffer frees run in order: data at offset
///    0x98 (capacity at offset 0xa0, element size 4), data
///    at offset 0x8c (capacity at offset 0x94, element size
///    4), data at offset 0x80 (capacity at offset 0x88,
///    element size 4), data at offset 0x74 (capacity at
///    offset 0x7c, element size 0x40).
/// 8. The base table words are stored at offsets 0x0c and
///    0x08, and the shared base table word at offset 0.
pub fn destroy_hkp_character_proxy(
    state: &mut HkpCharacterProxyState,
    hooks: &HkpCharacterProxyTeardownHooks,
) {
    let owner = state as *mut HkpCharacterProxyState as *mut u8;
    state.vtable = HKP_CHARACTER_PROXY_TABLE_WORD;
    state.listener_table_0x08 = HKP_CHARACTER_PROXY_LISTENER_TABLE_WORDS[0];
    state.listener_table_0x0c = HKP_CHARACTER_PROXY_LISTENER_TABLE_WORDS[1];
    let mut index: i32 = 0;
    while index < state.entity_count_0x90 {
        let array = state.entities_0x8c;
        // The caller guarantees the array holds at least
        // `entity_count_0x90` elements.
        let object = unsafe { *array.add(index as usize) };
        // The listener sub-object address is formed from the
        // owner address, exactly as the body forms it.
        let listener = unsafe { owner.add(0x08) };
        (hooks.entity_listener_remove)(object, listener);
        index += 1;
    }
    state.entity_count_0x90 = 0;
    let mut index: i32 = 0;
    while index < state.phantom_count_0x9c {
        let array = state.phantoms_0x98;
        let object = unsafe { *array.add(index as usize) };
        let listener = unsafe { owner.add(0x0c) };
        (hooks.phantom_listener_remove)(object, listener);
        index += 1;
    }
    state.phantom_count_0x9c = 0;
    let world = state.world_0x30;
    (hooks.world_lock)(world, HKP_CHARACTER_PROXY_WORLD_LOCK_MODE);
    (hooks.object_release)(state.world_0x30);
    free_havok_array_buffer(
        hooks.heap_free,
        state.phantoms_0x98 as *mut u8,
        state.phantoms_cap_0xa0,
        4,
    );
    free_havok_array_buffer(
        hooks.heap_free,
        state.entities_0x8c as *mut u8,
        state.entities_cap_0x94,
        4,
    );
    free_havok_array_buffer(hooks.heap_free, state.third_data_0x80, state.third_cap_0x88, 4);
    free_havok_array_buffer(hooks.heap_free, state.fourth_data_0x74, state.fourth_cap_0x7c, 0x40);
    state.listener_table_0x0c = HKP_CHARACTER_PROXY_LISTENER_BASE_TABLE_WORDS[0];
    state.listener_table_0x08 = HKP_CHARACTER_PROXY_LISTENER_BASE_TABLE_WORDS[1];
    state.vtable = HKP_CONSTRAINT_DATA_BASE_TABLE_WORD;
}


#[cfg(test)]
mod s2_n3a_array_release_dtor_tests {
    use super::*;
    use std::sync::Mutex;

    /// Ordered event log shared by the recording entries below.
    static EVENTS: Mutex<Vec<String>> = Mutex::new(Vec::new());
    /// Serialises these tests, which share the recording entries.
    static TEST_LOCK: Mutex<()> = Mutex::new(());
    /// Owner pointer whose table word the table-recording
    /// release entry reads, pinning a table store to its
    /// position in the body's order.
    static OWNER: Mutex<usize> = Mutex::new(0);

    fn reset_events() {
        EVENTS.lock().unwrap().clear();
    }

    fn events() -> Vec<String> {
        EVENTS.lock().unwrap().clone()
    }

    fn rec_heap_free(data: *mut u8, bytes: u32, tag: u32) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("heap_free:{}:{}:{:x}", data as usize, bytes, tag));
    }

    fn rec_heap_scalar_free(pointer: *mut u8) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("scalar_free:{}", pointer as usize));
    }

    fn rec_mem_free(pointer: *mut u8) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("mem_free:{}", pointer as usize));
    }

    fn rec_ni_free(pointer: *mut u8) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("ni_free:{}", pointer as usize));
    }

    fn rec_vec_iter(array: *mut u8, elem_size: u32, count: u32, dtor_word: usize) {
        EVENTS.lock().unwrap().push(format!(
            "vec_iter:{}:{}:{}:{:x}",
            array as usize, elem_size, count, dtor_word
        ));
    }

    fn rec_release(pointer: *mut u8) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("release:{}", pointer as usize));
    }

    fn rec_release_with_owner_table(pointer: *mut u8) {
        let owner = *OWNER.lock().unwrap();
        let table = unsafe { *(owner as *const usize) };
        EVENTS.lock().unwrap().push(format!(
            "release:{}:owner_table={:x}",
            pointer as usize, table
        ));
    }

    fn rec_base(pointer: *mut u8) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("base:{}", pointer as usize));
    }

    fn rec_member_teardown(pointer: *mut u8) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("member_teardown:{}", pointer as usize));
    }

    fn rec_deleting(object: *mut u8, flag: u32) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("member_delete:{}:{}", object as usize, flag));
    }

    fn rec_entity_remove(owner: *mut u8, entity: *mut u8) {
        EVENTS.lock().unwrap().push(format!(
            "entity_remove:{}:{}",
            owner as usize, entity as usize
        ));
    }

    fn rec_detach(word: *mut u8, instance: *mut u8, flag: u32) {
        EVENTS.lock().unwrap().push(format!(
            "detach:{}:{}:{}",
            word as usize, instance as usize, flag
        ));
    }

    fn set_gate(block: *mut u8, gate: u16) {
        unsafe {
            *(block.add(4) as *mut u16) = gate;
        }
    }

    fn set_count(block: *mut u8, count: u16) {
        unsafe {
            *(block.add(6) as *mut u16) = count;
        }
    }

    fn count_of(block: *mut u8) -> u16 {
        unsafe { *(block.add(6) as *const u16) }
    }

    fn set_node(node: *mut u8, type_word: u16, size_word: u16, next: *mut u8) {
        unsafe {
            *(node as *mut u16) = type_word;
            *(node.add(0x10) as *mut u16) = size_word;
            ptr::write_unaligned(node.add(0x14) as *mut *mut u8, next);
        }
    }

    fn pose_hooks() -> BhkPoseArrayTeardownHooks {
        BhkPoseArrayTeardownHooks {
            vector_dtor_iterator: rec_vec_iter,
            memory_manager_free: rec_mem_free,
            heap_scalar_free: rec_heap_scalar_free,
            base_destroy: rec_base,
        }
    }

    fn instance_hooks() -> HkpConstraintInstanceTeardownHooks {
        HkpConstraintInstanceTeardownHooks {
            heap_free: rec_heap_free,
            object_release: rec_release,
            deleting_call: rec_deleting,
        }
    }

    // --- bhkPoseArray ---

    #[test]
    fn pose_array_full_teardown_runs_in_trace_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        // Bone-name array with its count word four bytes before it.
        let mut names_backing = [0_u32; 4];
        names_backing[0] = 3;
        let names = unsafe { (names_backing.as_mut_ptr() as *mut u8).add(4) };
        // Two entries: the first owns a buffer, the second does not.
        let mut buffer = [0_u8; 8];
        let buffer_ptr = buffer.as_mut_ptr();
        let mut item_a = [0_u32; 4];
        let item_a_ptr = item_a.as_mut_ptr() as *mut u8;
        unsafe {
            ptr::write_unaligned(item_a_ptr.add(4) as *mut *mut u8, buffer_ptr);
        }
        let mut item_b = [0_u32; 4];
        let item_b_ptr = item_b.as_mut_ptr() as *mut u8;
        let mut entries: [*mut u8; 2] = [item_a_ptr, item_b_ptr];
        let entries_ptr = entries.as_mut_ptr();
        let mut state = BhkPoseArrayState::new();
        state.bone_names_0x0c = names;
        state.entry_count_0x10 = 2;
        state.entries_0x14 = entries_ptr;
        let owner = &mut state as *mut BhkPoseArrayState as usize;
        destroy_bhk_pose_array(&mut state, &pose_hooks());
        assert_eq!(BHK_POSE_ARRAY_TABLE_WORD, 0xe7a2b4);
        assert_eq!(BHK_POSE_ARRAY_EXTENT, 0x18);
        assert_eq!(
            events(),
            vec![
                format!("vec_iter:{}:4:3:422950", names as usize),
                format!("mem_free:{}", names_backing.as_ptr() as usize),
                format!("scalar_free:{}", buffer_ptr as usize),
                format!("mem_free:{}", item_a_ptr as usize),
                format!("mem_free:{}", item_b_ptr as usize),
                format!("mem_free:{}", entries_ptr as usize),
                format!("base:{}", owner),
            ]
        );
        assert_eq!(state.vtable, 0xe7a2b4);
    }

    #[test]
    fn pose_array_null_names_skips_iterator_but_processes_entries() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut item = [0_u32; 4];
        let item_ptr = item.as_mut_ptr() as *mut u8;
        let mut entries: [*mut u8; 1] = [item_ptr];
        let entries_ptr = entries.as_mut_ptr();
        let mut state = BhkPoseArrayState::new();
        state.entry_count_0x10 = 1;
        state.entries_0x14 = entries_ptr;
        let owner = &mut state as *mut BhkPoseArrayState as usize;
        destroy_bhk_pose_array(&mut state, &pose_hooks());
        assert_eq!(
            events(),
            vec![
                format!("mem_free:{}", item_ptr as usize),
                format!("mem_free:{}", entries_ptr as usize),
                format!("base:{}", owner),
            ]
        );
    }

    #[test]
    fn pose_array_null_entries_skips_entry_phase_but_runs_base() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut names_backing = [0_u32; 2];
        names_backing[0] = 1;
        let names = unsafe { (names_backing.as_mut_ptr() as *mut u8).add(4) };
        let mut state = BhkPoseArrayState::new();
        state.bone_names_0x0c = names;
        state.entry_count_0x10 = 5;
        let owner = &mut state as *mut BhkPoseArrayState as usize;
        destroy_bhk_pose_array(&mut state, &pose_hooks());
        // No entry effect at all: the array free sits inside
        // the non-null branch, so a null entry array frees
        // nothing even with a nonzero count.
        assert_eq!(
            events(),
            vec![
                format!("vec_iter:{}:4:1:422950", names as usize),
                format!("mem_free:{}", names_backing.as_ptr() as usize),
                format!("base:{}", owner),
            ]
        );
    }

    #[test]
    fn pose_array_zero_count_still_frees_the_entry_array() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut entries: [*mut u8; 1] = [ptr::null_mut()];
        let entries_ptr = entries.as_mut_ptr();
        let mut state = BhkPoseArrayState::new();
        state.entry_count_0x10 = 0;
        state.entries_0x14 = entries_ptr;
        let owner = &mut state as *mut BhkPoseArrayState as usize;
        destroy_bhk_pose_array(&mut state, &pose_hooks());
        assert_eq!(
            events(),
            vec![
                format!("mem_free:{}", entries_ptr as usize),
                format!("base:{}", owner),
            ]
        );
    }

    #[test]
    fn pose_array_null_entry_slot_is_skipped() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut item = [0_u32; 4];
        let item_ptr = item.as_mut_ptr() as *mut u8;
        let mut entries: [*mut u8; 2] = [ptr::null_mut(), item_ptr];
        let entries_ptr = entries.as_mut_ptr();
        let mut state = BhkPoseArrayState::new();
        state.entry_count_0x10 = 2;
        state.entries_0x14 = entries_ptr;
        let owner = &mut state as *mut BhkPoseArrayState as usize;
        destroy_bhk_pose_array(&mut state, &pose_hooks());
        // The null slot produces nothing; the live entry has a
        // null buffer word, so it is freed with no scalar free.
        assert_eq!(
            events(),
            vec![
                format!("mem_free:{}", item_ptr as usize),
                format!("mem_free:{}", entries_ptr as usize),
                format!("base:{}", owner),
            ]
        );
    }

    // --- bhkExtendedMeshShapeData ---

    #[test]
    fn extended_mesh_shape_data_full_teardown() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut backing = [0_u32; 6];
        backing[0] = 2;
        let items = unsafe { (backing.as_mut_ptr() as *mut u8).add(4) };
        let mut state = BhkExtendedMeshShapeDataState::new();
        state.items_0x0c = items;
        let owner = &mut state as *mut BhkExtendedMeshShapeDataState as usize;
        destroy_bhk_extended_mesh_shape_data(
            &mut state,
            &BhkExtendedMeshShapeDataTeardownHooks {
                vector_dtor_iterator: rec_vec_iter,
                memory_manager_free: rec_mem_free,
                base_destroy: rec_base,
            },
        );
        assert_eq!(
            events(),
            vec![
                format!("vec_iter:{}:20:2:94edd0", items as usize),
                format!("mem_free:{}", backing.as_ptr() as usize),
                format!("base:{}", owner),
            ]
        );
        assert_eq!(state.vtable, 0xe7b56c);
    }

    #[test]
    fn extended_mesh_shape_data_null_items_runs_only_base() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = BhkExtendedMeshShapeDataState::new();
        let owner = &mut state as *mut BhkExtendedMeshShapeDataState as usize;
        destroy_bhk_extended_mesh_shape_data(
            &mut state,
            &BhkExtendedMeshShapeDataTeardownHooks {
                vector_dtor_iterator: rec_vec_iter,
                memory_manager_free: rec_mem_free,
                base_destroy: rec_base,
            },
        );
        assert_eq!(events(), vec![format!("base:{}", owner)]);
        assert_eq!(state.vtable, 0xe7b56c);
    }

    #[test]
    fn extended_mesh_shape_data_words_and_extent() {
        assert_eq!(BHK_EXTENDED_MESH_SHAPE_DATA_TABLE_WORD, 0xe7b56c);
        assert_eq!(BHK_EXTENDED_MESH_SHAPE_DATA_EXTENT, 0x10);
        assert_eq!(BHK_EXTENDED_MESH_SHAPE_DATA_ELEMENT_DTOR_WORD, 0x94edd0);
    }

    // --- bhkExtraData ---

    #[test]
    fn extra_data_member_teardown_then_table_store_then_free() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut buffer = [0_u8; 4];
        let buffer_ptr = buffer.as_mut_ptr();
        let mut state = BhkExtraDataState::new();
        state.member_0x0c.buffer_0x04 = buffer_ptr;
        let member_ptr = &mut state.member_0x0c as *mut BhkExtraDataMemberState as usize;
        let owner = &mut state as *mut BhkExtraDataState as usize;
        destroy_bhk_extra_data(
            &mut state,
            &BhkExtraDataTeardownHooks {
                member_teardown: rec_member_teardown,
                ni_free: rec_ni_free,
                base_destroy: rec_base,
            },
        );
        assert_eq!(
            events(),
            vec![
                format!("member_teardown:{}", member_ptr),
                format!("ni_free:{}", buffer_ptr as usize),
                format!("base:{}", owner),
            ]
        );
        assert_eq!(state.member_0x0c.vtable, 0xe7a348);
        assert_eq!(state.vtable, 0xe7a35c);
    }

    #[test]
    fn extra_data_null_buffer_still_calls_the_free() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = BhkExtraDataState::new();
        let owner = &mut state as *mut BhkExtraDataState as usize;
        destroy_bhk_extra_data(
            &mut state,
            &BhkExtraDataTeardownHooks {
                member_teardown: rec_member_teardown,
                ni_free: rec_ni_free,
                base_destroy: rec_base,
            },
        );
        // The free is unconditional: a null buffer word is
        // passed through, not gated away.
        assert_eq!(
            events(),
            vec![
                format!(
                    "member_teardown:{}",
                    &mut state.member_0x0c as *mut BhkExtraDataMemberState as usize
                ),
                "ni_free:0".to_string(),
                format!("base:{}", owner),
            ]
        );
    }

    #[test]
    fn extra_data_words_and_extent() {
        assert_eq!(BHK_EXTRA_DATA_TABLE_WORD, 0xe7a35c);
        assert_eq!(BHK_EXTRA_DATA_MEMBER_TABLE_WORD, 0xe7a348);
        assert_eq!(BHK_EXTRA_DATA_EXTENT, 0x24);
    }

    // --- hkProcessContext ---

    #[test]
    fn process_context_frees_second_array_then_first() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut first = [0_u8; 8];
        let mut second = [0_u8; 8];
        let mut state = HkProcessContextState::new();
        state.first_data_0x08 = first.as_mut_ptr();
        state.first_cap_0x10 = 2;
        state.second_data_0x2c = second.as_mut_ptr();
        state.second_cap_0x34 = 3;
        destroy_hk_process_context(&mut state, rec_heap_free);
        assert_eq!(
            events(),
            vec![
                format!("heap_free:{}:12:17", second.as_ptr() as usize),
                format!("heap_free:{}:8:17", first.as_ptr() as usize),
            ]
        );
        assert_eq!(state.vtable, 0xe7bf2c);
    }

    #[test]
    fn process_context_negative_cap_skips_only_that_free() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut first = [0_u8; 8];
        let mut second = [0_u8; 8];
        let mut state = HkProcessContextState::new();
        state.first_data_0x08 = first.as_mut_ptr();
        state.first_cap_0x10 = 1;
        state.second_data_0x2c = second.as_mut_ptr();
        state.second_cap_0x34 = 0x80000003;
        destroy_hk_process_context(&mut state, rec_heap_free);
        assert_eq!(
            events(),
            vec![format!("heap_free:{}:4:17", first.as_ptr() as usize)]
        );
    }

    #[test]
    fn process_context_capacity_is_masked_before_scaling() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut second = [0_u8; 8];
        let mut state = HkProcessContextState::new();
        state.first_cap_0x10 = 0x80000000;
        state.second_data_0x2c = second.as_mut_ptr();
        // Flag bit 0x40000000 set: the byte count uses only
        // the masked capacity 5.
        state.second_cap_0x34 = 0x40000005;
        destroy_hk_process_context(&mut state, rec_heap_free);
        assert_eq!(
            events(),
            vec![format!("heap_free:{}:20:17", second.as_ptr() as usize)]
        );
    }

    // --- hkpPhysicsContext ---

    fn physics_hooks() -> HkpPhysicsContextTeardownHooks {
        HkpPhysicsContextTeardownHooks {
            entity_remove: rec_entity_remove,
            heap_free: rec_heap_free,
        }
    }

    fn sub_context_of(state: &mut HkpPhysicsContextState) -> *mut HkProcessContextState {
        (state as *mut HkpPhysicsContextState as *mut u8).wrapping_add(0x08)
            as *mut HkProcessContextState
    }

    #[test]
    fn physics_context_reverse_walk_then_frees_then_sub_body() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut e0 = [0_u8; 4];
        let mut e1 = [0_u8; 4];
        let mut e2 = [0_u8; 4];
        let mut entities: [*mut u8; 3] = [e0.as_mut_ptr(), e1.as_mut_ptr(), e2.as_mut_ptr()];
        let entities_ptr = entities.as_mut_ptr();
        let mut second = [0_u8; 8];
        let second_ptr = second.as_mut_ptr();
        let mut sub_first = [0_u8; 8];
        let mut sub_second = [0_u8; 8];
        let (sub_first_ptr, sub_second_ptr) = (sub_first.as_mut_ptr(), sub_second.as_mut_ptr());
        let mut state = HkpPhysicsContextState::new();
        state.entities_0x6c = entities_ptr;
        state.entity_count_0x70 = 3;
        state.entities_cap_0x74 = 3;
        state.second_data_0x78 = second_ptr;
        state.second_cap_0x80 = 2;
        let owner = &mut state as *mut HkpPhysicsContextState as usize;
        unsafe {
            let sub = &mut *sub_context_of(&mut state);
            sub.first_data_0x08 = sub_first_ptr;
            sub.first_cap_0x10 = 2;
            sub.second_data_0x2c = sub_second_ptr;
            sub.second_cap_0x34 = 1;
        }
        destroy_hkp_physics_context(&mut state, &physics_hooks());
        assert_eq!(
            events(),
            vec![
                format!("entity_remove:{}:{}", owner, e2.as_ptr() as usize),
                format!("entity_remove:{}:{}", owner, e1.as_ptr() as usize),
                format!("entity_remove:{}:{}", owner, e0.as_ptr() as usize),
                format!("heap_free:{}:8:17", second_ptr as usize),
                format!("heap_free:{}:12:17", entities_ptr as usize),
                format!("heap_free:{}:4:17", sub_second_ptr as usize),
                format!("heap_free:{}:8:17", sub_first_ptr as usize),
            ]
        );
        assert_eq!(state.vtable, 0xdcc494);
        // Second-round listener table words are the final ones.
        assert_eq!(state.listener_table_0x58, 0xe7bef4);
        assert_eq!(state.listener_table_0x5c, 0xdcd094);
        assert_eq!(state.listener_table_0x60, 0xde7434);
        assert_eq!(state.listener_table_0x64, 0xe7bf10);
        assert_eq!(state.listener_table_0x68, 0xe7bf00);
        // The sub-object body stored its own table word last.
        let sub_table = unsafe { (*(sub_context_of(&mut state))).vtable };
        assert_eq!(sub_table, 0xe7bf2c);
    }

    #[test]
    fn physics_context_zero_count_skips_the_walk() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = HkpPhysicsContextState::new();
        state.entity_count_0x70 = 0;
        // Suppress every array free so the walk is the only
        // possible source of events.
        state.entities_cap_0x74 = 0x80000000;
        state.second_cap_0x80 = 0x80000000;
        unsafe {
            let sub = &mut *sub_context_of(&mut state);
            sub.first_cap_0x10 = 0x80000000;
            sub.second_cap_0x34 = 0x80000000;
        }
        destroy_hkp_physics_context(&mut state, &physics_hooks());
        assert_eq!(events(), Vec::<String>::new());
        assert_eq!(state.vtable, 0xdcc494);
    }

    #[test]
    fn physics_context_negative_count_skips_the_walk() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = HkpPhysicsContextState::new();
        state.entity_count_0x70 = -4;
        state.entities_cap_0x74 = 0x80000000;
        state.second_cap_0x80 = 0x80000000;
        unsafe {
            let sub = &mut *sub_context_of(&mut state);
            sub.first_cap_0x10 = 0x80000000;
            sub.second_cap_0x34 = 0x80000000;
        }
        destroy_hkp_physics_context(&mut state, &physics_hooks());
        assert_eq!(events(), Vec::<String>::new());
        assert_eq!(state.vtable, 0xdcc494);
    }

    #[test]
    fn physics_context_negative_caps_skip_frees_but_sub_body_runs() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut sub_first = [0_u8; 8];
        let sub_first_ptr = sub_first.as_mut_ptr();
        let mut state = HkpPhysicsContextState::new();
        state.entities_cap_0x74 = 0x80000001;
        state.second_cap_0x80 = 0xffffffff;
        unsafe {
            let sub = &mut *sub_context_of(&mut state);
            sub.first_data_0x08 = sub_first_ptr;
            sub.first_cap_0x10 = 1;
        }
        destroy_hkp_physics_context(&mut state, &physics_hooks());
        // Both own frees are sign-gated away; the embedded
        // process context body still runs: its second array
        // (null data, zero capacity) is freed before its
        // first.
        assert_eq!(
            events(),
            vec![
                "heap_free:0:0:17".to_string(),
                format!("heap_free:{}:4:17", sub_first_ptr as usize),
            ]
        );
        assert_eq!(state.vtable, 0xdcc494);
    }

    // --- hkpConstraintInstance ---

    #[test]
    fn constraint_instance_gated_releases_run_in_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut first = [0_u8; 4];
        let mut second = [0_u8; 4];
        let mut state = HkpConstraintInstanceState::new();
        state.first_0x14 = first.as_mut_ptr();
        state.second_0x18 = second.as_mut_ptr();
        destroy_hkp_constraint_instance(&mut state, &instance_hooks());
        assert_eq!(
            events(),
            vec![
                format!("release:{}", first.as_ptr() as usize),
                format!("release:{}", second.as_ptr() as usize),
            ]
        );
        assert_eq!(state.vtable, 0xdcc494);
    }

    #[test]
    fn constraint_instance_table_store_precedes_the_releases() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut first = [0_u8; 4];
        let mut state = HkpConstraintInstanceState::new();
        state.first_0x14 = first.as_mut_ptr();
        *OWNER.lock().unwrap() = &mut state as *mut HkpConstraintInstanceState as usize;
        let hooks = HkpConstraintInstanceTeardownHooks {
            heap_free: rec_heap_free,
            object_release: rec_release_with_owner_table,
            deleting_call: rec_deleting,
        };
        destroy_hkp_constraint_instance(&mut state, &hooks);
        // At the moment of the first release the object's
        // table word is already the sub-object table word.
        assert_eq!(
            events(),
            vec![format!(
                "release:{}:owner_table=e7ce98",
                first.as_ptr() as usize
            )]
        );
    }

    #[test]
    fn constraint_instance_null_members_skip_their_releases() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = HkpConstraintInstanceState::new();
        destroy_hkp_constraint_instance(&mut state, &instance_hooks());
        assert_eq!(events(), Vec::<String>::new());
        assert_eq!(state.vtable, 0xdcc494);
    }

    #[test]
    fn constraint_instance_node_walk_frees_until_the_tail_node() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut n3 = [0_u32; 8];
        let n3_ptr = n3.as_mut_ptr() as *mut u8;
        set_node(n3_ptr, 0x05, 0x99, ptr::null_mut());
        let mut n2 = [0_u32; 8];
        let n2_ptr = n2.as_mut_ptr() as *mut u8;
        set_node(n2_ptr, 0x17, 0x10, n3_ptr);
        let mut n1 = [0_u32; 8];
        let n1_ptr = n1.as_mut_ptr() as *mut u8;
        set_node(n1_ptr, 0x20, 0x30, n2_ptr);
        let mut state = HkpConstraintInstanceState::new();
        state.node_list_0x10 = n1_ptr;
        destroy_hkp_constraint_instance(&mut state, &instance_hooks());
        // Both nodes at or above the threshold are freed with
        // their own byte words and the node tag; the tail node
        // below the threshold is not freed.
        assert_eq!(
            events(),
            vec![
                format!("heap_free:{}:48:2c", n1_ptr as usize),
                format!("heap_free:{}:16:2c", n2_ptr as usize),
            ]
        );
    }

    #[test]
    fn constraint_instance_node_walk_stops_at_a_low_first_node() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut n1 = [0_u32; 8];
        let n1_ptr = n1.as_mut_ptr() as *mut u8;
        set_node(n1_ptr, 0x10, 0x30, ptr::null_mut());
        let mut state = HkpConstraintInstanceState::new();
        state.node_list_0x10 = n1_ptr;
        destroy_hkp_constraint_instance(&mut state, &instance_hooks());
        assert_eq!(events(), Vec::<String>::new());
        // A null head likewise frees nothing.
        let mut state = HkpConstraintInstanceState::new();
        destroy_hkp_constraint_instance(&mut state, &instance_hooks());
        assert_eq!(events(), Vec::<String>::new());
    }

    #[test]
    fn constraint_instance_member_release_decrements_and_deletes() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut member = [0_u32; 4];
        let member_ptr = member.as_mut_ptr() as *mut u8;
        set_gate(member_ptr, 1);
        set_count(member_ptr, 1);
        let mut state = HkpConstraintInstanceState::new();
        state.member_0x0c = member_ptr;
        destroy_hkp_constraint_instance(&mut state, &instance_hooks());
        assert_eq!(
            events(),
            vec![format!("member_delete:{}:1", member_ptr as usize)]
        );
        assert_eq!(count_of(member_ptr), 0);
    }

    #[test]
    fn constraint_instance_member_release_gate_and_partial_count() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut member = [0_u32; 4];
        let member_ptr = member.as_mut_ptr() as *mut u8;
        set_gate(member_ptr, 0);
        set_count(member_ptr, 1);
        let mut state = HkpConstraintInstanceState::new();
        state.member_0x0c = member_ptr;
        destroy_hkp_constraint_instance(&mut state, &instance_hooks());
        assert_eq!(events(), Vec::<String>::new());
        assert_eq!(count_of(member_ptr), 1);
        // Gate open with count two: decremented, not deleted.
        set_gate(member_ptr, 3);
        set_count(member_ptr, 2);
        destroy_hkp_constraint_instance(&mut state, &instance_hooks());
        assert_eq!(events(), Vec::<String>::new());
        assert_eq!(count_of(member_ptr), 1);
    }

    // --- hkpSimpleConstraintContactMgr ---

    fn contact_mgr_hooks() -> HkpSimpleConstraintContactMgrTeardownHooks {
        HkpSimpleConstraintContactMgrTeardownHooks {
            detach_call: rec_detach,
            member_teardown: rec_member_teardown,
            instance_hooks: instance_hooks(),
        }
    }

    fn embedded_instance_of(
        state: &mut HkpSimpleConstraintContactMgrState,
    ) -> *mut HkpConstraintInstanceState {
        &mut state.instance_0x44 as *mut [u8; 0x30] as *mut HkpConstraintInstanceState
    }

    fn member_sub_object_addr(state: &mut HkpSimpleConstraintContactMgrState) -> usize {
        &mut state.member_0x14 as *mut [u8; 0x28] as usize
    }

    #[test]
    fn contact_mgr_detach_then_instance_body_then_member_teardown() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut mgr = [0_u32; 4];
        let mgr_ptr = mgr.as_mut_ptr() as *mut u8;
        set_gate(mgr_ptr, 1);
        let mut word = [0_u8; 4];
        let word_ptr = word.as_mut_ptr();
        let mut live = [0_u8; 4];
        let live_ptr = live.as_mut_ptr();
        let mut state = HkpSimpleConstraintContactMgrState::new();
        state.manager_0x3c = mgr_ptr;
        state.word_0x0c = word_ptr;
        let instance_addr = embedded_instance_of(&mut state) as usize;
        let member_addr = member_sub_object_addr(&mut state);
        unsafe {
            // A live word in the embedded instance's first
            // gated slot: the zero stores land before the
            // instance body runs, so it is never released.
            let instance = &mut *embedded_instance_of(&mut state);
            instance.first_0x14 = live_ptr;
        }
        destroy_hkp_simple_constraint_contact_mgr(&mut state, &contact_mgr_hooks());
        assert_eq!(
            events(),
            vec![
                format!("detach:{}:{}:1", word_ptr as usize, instance_addr),
                format!("member_teardown:{}", member_addr),
            ]
        );
        assert_eq!(state.vtable, 0xdcc494);
        let instance_table = unsafe { (*(embedded_instance_of(&mut state))).vtable };
        assert_eq!(instance_table, 0xdcc494);
    }

    #[test]
    fn contact_mgr_closed_gate_skips_only_the_detach() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut mgr = [0_u32; 4];
        let mgr_ptr = mgr.as_mut_ptr() as *mut u8;
        set_gate(mgr_ptr, 0);
        let mut state = HkpSimpleConstraintContactMgrState::new();
        state.manager_0x3c = mgr_ptr;
        let member_addr = member_sub_object_addr(&mut state);
        destroy_hkp_simple_constraint_contact_mgr(&mut state, &contact_mgr_hooks());
        assert_eq!(
            events(),
            vec![format!("member_teardown:{}", member_addr)]
        );
        assert_eq!(state.vtable, 0xdcc494);
    }

    #[test]
    fn contact_mgr_zero_stores_disarm_the_embedded_member() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut mgr = [0_u32; 4];
        let mgr_ptr = mgr.as_mut_ptr() as *mut u8;
        set_gate(mgr_ptr, 0);
        let mut member = [0_u32; 4];
        let member_ptr = member.as_mut_ptr() as *mut u8;
        set_gate(member_ptr, 1);
        set_count(member_ptr, 1);
        let mut state = HkpSimpleConstraintContactMgrState::new();
        state.manager_0x3c = mgr_ptr;
        let member_addr = member_sub_object_addr(&mut state);
        unsafe {
            let instance = &mut *embedded_instance_of(&mut state);
            instance.member_0x0c = member_ptr;
        }
        destroy_hkp_simple_constraint_contact_mgr(&mut state, &contact_mgr_hooks());
        // The member word was zeroed before the instance body
        // ran: no release, and the member's count is intact.
        assert_eq!(
            events(),
            vec![format!("member_teardown:{}", member_addr)]
        );
        assert_eq!(count_of(member_ptr), 1);
    }

    #[test]
    fn contact_mgr_embedded_instance_body_walks_its_nodes() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut mgr = [0_u32; 4];
        let mgr_ptr = mgr.as_mut_ptr() as *mut u8;
        set_gate(mgr_ptr, 0);
        let mut tail = [0_u32; 8];
        let tail_ptr = tail.as_mut_ptr() as *mut u8;
        set_node(tail_ptr, 0x02, 0x77, ptr::null_mut());
        let mut node = [0_u32; 8];
        let node_ptr = node.as_mut_ptr() as *mut u8;
        set_node(node_ptr, 0x40, 0x24, tail_ptr);
        let mut state = HkpSimpleConstraintContactMgrState::new();
        state.manager_0x3c = mgr_ptr;
        let member_addr = member_sub_object_addr(&mut state);
        unsafe {
            let instance = &mut *embedded_instance_of(&mut state);
            instance.node_list_0x10 = node_ptr;
        }
        destroy_hkp_simple_constraint_contact_mgr(&mut state, &contact_mgr_hooks());
        // The real instance body ran on the embedded object:
        // its node was freed with the node tag, its tail
        // survived.
        assert_eq!(
            events(),
            vec![
                format!("heap_free:{}:36:2c", node_ptr as usize),
                format!("member_teardown:{}", member_addr),
            ]
        );
    }

    // --- hkpConstraintChainInstance ---

    fn chain_hooks() -> HkpConstraintChainInstanceTeardownHooks {
        HkpConstraintChainInstanceTeardownHooks {
            object_release: rec_release,
            deleting_call: rec_deleting,
            heap_free: rec_heap_free,
        }
    }

    fn as_instance_of(
        state: &mut HkpConstraintChainInstanceState,
    ) -> *mut HkpConstraintInstanceState {
        state as *mut HkpConstraintChainInstanceState as *mut HkpConstraintInstanceState
    }

    #[test]
    fn chain_instance_loop_member_free_then_tail_body() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut e0 = [0_u8; 4];
        let mut e1 = [0_u8; 4];
        let mut elements: [*mut u8; 2] = [e0.as_mut_ptr(), e1.as_mut_ptr()];
        let elements_ptr = elements.as_mut_ptr();
        let mut member = [0_u32; 4];
        let member_ptr = member.as_mut_ptr() as *mut u8;
        set_gate(member_ptr, 1);
        set_count(member_ptr, 1);
        let mut tail_member = [0_u8; 4];
        let tail_member_ptr = tail_member.as_mut_ptr();
        let mut state = HkpConstraintChainInstanceState::new();
        state.elements_0x2c = elements_ptr;
        state.element_count_0x30 = 2;
        state.elements_cap_0x34 = 2;
        state.member_0x38 = member_ptr;
        unsafe {
            let instance = &mut *as_instance_of(&mut state);
            instance.first_0x14 = tail_member_ptr;
        }
        destroy_hkp_constraint_chain_instance(&mut state, &chain_hooks());
        assert_eq!(
            events(),
            vec![
                format!("release:{}", e0.as_ptr() as usize),
                format!("release:{}", e1.as_ptr() as usize),
                format!("member_delete:{}:1", member_ptr as usize),
                format!("heap_free:{}:8:17", elements_ptr as usize),
                // The tail-called instance body then releases
                // the word in the shared leading layout.
                format!("release:{}", tail_member_ptr as usize),
            ]
        );
        assert_eq!(state.vtable, 0xdcc494);
    }

    #[test]
    fn chain_instance_zero_count_skips_loop_but_rest_runs() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut member = [0_u32; 4];
        let member_ptr = member.as_mut_ptr() as *mut u8;
        set_gate(member_ptr, 1);
        set_count(member_ptr, 2);
        let mut state = HkpConstraintChainInstanceState::new();
        state.element_count_0x30 = 0;
        state.member_0x38 = member_ptr;
        destroy_hkp_constraint_chain_instance(&mut state, &chain_hooks());
        // The only event is the array buffer free: a zero
        // capacity is non-negative, so the free fires on the
        // null data word with a zero byte count.
        assert_eq!(events(), vec!["heap_free:0:0:17".to_string()]);
        assert_eq!(count_of(member_ptr), 1);
        assert_eq!(state.vtable, 0xdcc494);
    }

    #[test]
    fn chain_instance_negative_cap_skips_free_but_tail_body_runs() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut member = [0_u32; 4];
        let member_ptr = member.as_mut_ptr() as *mut u8;
        set_gate(member_ptr, 1);
        set_count(member_ptr, 1);
        let mut tail_member = [0_u32; 4];
        let tail_member_ptr = tail_member.as_mut_ptr() as *mut u8;
        set_gate(tail_member_ptr, 1);
        set_count(tail_member_ptr, 2);
        let mut state = HkpConstraintChainInstanceState::new();
        state.elements_cap_0x34 = 0x80000002;
        state.member_0x38 = member_ptr;
        unsafe {
            let instance = &mut *as_instance_of(&mut state);
            instance.member_0x0c = tail_member_ptr;
        }
        destroy_hkp_constraint_chain_instance(&mut state, &chain_hooks());
        // No array free (sign-gated), no element release
        // (count zero), but the chain member is deleted and
        // the tail body decrements the shared-layout member.
        assert_eq!(
            events(),
            vec![format!("member_delete:{}:1", member_ptr as usize)]
        );
        assert_eq!(count_of(tail_member_ptr), 1);
    }

    #[test]
    fn chain_instance_tail_body_walks_the_shared_node_list() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut member = [0_u32; 4];
        let member_ptr = member.as_mut_ptr() as *mut u8;
        set_gate(member_ptr, 0);
        let mut tail = [0_u32; 8];
        let tail_ptr = tail.as_mut_ptr() as *mut u8;
        set_node(tail_ptr, 0x01, 0x55, ptr::null_mut());
        let mut node = [0_u32; 8];
        let node_ptr = node.as_mut_ptr() as *mut u8;
        set_node(node_ptr, 0x18, 0x28, tail_ptr);
        let mut state = HkpConstraintChainInstanceState::new();
        state.member_0x38 = member_ptr;
        unsafe {
            let instance = &mut *as_instance_of(&mut state);
            instance.node_list_0x10 = node_ptr;
        }
        destroy_hkp_constraint_chain_instance(&mut state, &chain_hooks());
        // The chain body's own array free (zero capacity on a
        // null data word) precedes the tail body's node free.
        assert_eq!(
            events(),
            vec![
                "heap_free:0:0:17".to_string(),
                format!("heap_free:{}:40:2c", node_ptr as usize),
            ]
        );
        assert_eq!(state.vtable, 0xdcc494);
    }

    // --- bhkCharacterPointCollector ---

    fn collector_hooks() -> BhkCharacterPointCollectorTeardownHooks {
        BhkCharacterPointCollectorTeardownHooks {
            object_release: rec_release,
            heap_free: rec_heap_free,
            base_destroy: rec_base,
        }
    }

    #[test]
    fn collector_loop_first_frees_and_resets_in_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut e0 = [0_u8; 4];
        let mut e1 = [0_u8; 4];
        let mut points: [*mut u8; 2] = [e0.as_mut_ptr(), e1.as_mut_ptr()];
        let points_ptr = points.as_mut_ptr() as *mut u8;
        let mut second = [0_u8; 16];
        let second_ptr = second.as_mut_ptr();
        let mut third = [0_u8; 16];
        let third_ptr = third.as_mut_ptr();
        let mut state = BhkCharacterPointCollectorState::new();
        state.points_data_0x224 = points_ptr;
        state.points_size_0x228 = 2;
        state.points_cap_0x22c = 0x40000003;
        state.second_data_0x23c = second_ptr;
        state.second_cap_0x244 = 2;
        state.third_data_0x230 = third_ptr;
        state.third_cap_0x238 = 5;
        let owner = &mut state as *mut BhkCharacterPointCollectorState as usize;
        destroy_bhk_character_point_collector(&mut state, &collector_hooks());
        // Exactly three heap frees reach the heap: the second
        // free of each array is dead after its reset.
        assert_eq!(
            events(),
            vec![
                format!("release:{}", e0.as_ptr() as usize),
                format!("release:{}", e1.as_ptr() as usize),
                format!("heap_free:{}:12:17", points_ptr as usize),
                format!("heap_free:{}:128:17", second_ptr as usize),
                format!("heap_free:{}:20:17", third_ptr as usize),
                format!("base:{}", owner),
            ]
        );
        assert_eq!(state.vtable, 0xe7c654);
        assert!(state.points_data_0x224.is_null());
        assert_eq!(state.points_size_0x228, 0);
        assert_eq!(state.points_cap_0x22c, 0xc0000000);
        assert!(state.second_data_0x23c.is_null());
        assert_eq!(state.second_size_0x240, 0);
        assert_eq!(state.second_cap_0x244, 0x80000000);
        assert!(state.third_data_0x230.is_null());
        assert_eq!(state.third_size_0x234, 0);
        assert_eq!(state.third_cap_0x238, 0x80000000);
    }

    #[test]
    fn collector_resets_keep_only_the_top_flag_bits() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = BhkCharacterPointCollectorState::new();
        state.points_cap_0x22c = 0x7fffffff;
        state.second_cap_0x244 = 0x80000009;
        state.third_cap_0x238 = 0x00000000;
        destroy_bhk_character_point_collector(&mut state, &collector_hooks());
        // The second array's free is sign-gated away (its cap
        // already carries the sign bit), the other two fire
        // with masked capacities; every reset keeps the top
        // two flag bits and sets the sign bit.
        assert_eq!(state.points_cap_0x22c, 0xc0000000);
        assert_eq!(state.second_cap_0x244, 0x80000000);
        assert_eq!(state.third_cap_0x238, 0x80000000);
        let heap_events: Vec<String> = events()
            .into_iter()
            .filter(|e| e.starts_with("heap_free"))
            .collect();
        assert_eq!(heap_events.len(), 2);
    }

    #[test]
    fn collector_negative_size_and_cap_still_reset() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = BhkCharacterPointCollectorState::new();
        state.points_size_0x228 = -3;
        state.points_cap_0x22c = 0x80000007;
        state.second_cap_0x244 = 0x80000000;
        state.third_cap_0x238 = 0x80000000;
        let owner = &mut state as *mut BhkCharacterPointCollectorState as usize;
        destroy_bhk_character_point_collector(&mut state, &collector_hooks());
        // No element release (negative size), no point free
        // (negative cap) — but the reset still lands and the
        // base teardown still runs.
        assert_eq!(events(), vec![format!("base:{}", owner)]);
        assert_eq!(state.points_size_0x228, 0);
        assert_eq!(state.points_cap_0x22c, 0x80000000);
        assert!(state.points_data_0x224.is_null());
    }

    #[test]
    fn collector_second_array_scales_by_its_element_size() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut second = [0_u8; 16];
        let second_ptr = second.as_mut_ptr();
        let mut state = BhkCharacterPointCollectorState::new();
        state.points_cap_0x22c = 0x80000000;
        state.third_cap_0x238 = 0x80000000;
        state.second_data_0x23c = second_ptr;
        state.second_cap_0x244 = 3;
        destroy_bhk_character_point_collector(&mut state, &collector_hooks());
        assert_eq!(
            events()
                .into_iter()
                .filter(|e| e.starts_with("heap_free"))
                .collect::<Vec<String>>(),
            vec![format!("heap_free:{}:192:17", second_ptr as usize)]
        );
    }
}

#[cfg(test)]
mod s2_n3b_havok_system_dtor_tests {
    use super::*;
    use std::sync::Mutex;

    /// Ordered event log shared by the recording entries below.
    static EVENTS: Mutex<Vec<String>> = Mutex::new(Vec::new());
    /// Serialises these tests, which share the recording entries.
    static TEST_LOCK: Mutex<()> = Mutex::new(());
    /// Owner pointer the recording entries use to read the
    /// owner's live fields, pinning stores to their positions.
    static OWNER: Mutex<usize> = Mutex::new(0);

    fn reset_events() {
        EVENTS.lock().unwrap().clear();
    }

    fn events() -> Vec<String> {
        EVENTS.lock().unwrap().clone()
    }

    fn rec_heap_free(data: *mut u8, bytes: u32, tag: u32) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("heap_free:{}:{}:{:x}", data as usize, bytes, tag));
    }

    fn rec_heap_scalar_free(pointer: *mut u8) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("scalar_free:{}", pointer as usize));
    }

    fn rec_release(pointer: *mut u8) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("release:{}", pointer as usize));
    }

    fn rec_release_with_owner_table(pointer: *mut u8) {
        let owner = *OWNER.lock().unwrap();
        let table = unsafe { *(owner as *const usize) };
        EVENTS.lock().unwrap().push(format!(
            "release:{}:owner_table={:x}",
            pointer as usize, table
        ));
    }

    fn rec_deleting(object: *mut u8, flag: u32) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("member_delete:{}:{}", object as usize, flag));
    }

    fn rec_base(pointer: *mut u8) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("base:{}", pointer as usize));
    }

    fn rec_entity_remove(object: *mut u8, listener: *mut u8) {
        let owner = *OWNER.lock().unwrap();
        EVENTS.lock().unwrap().push(format!(
            "entity_remove:{}:listener_off={}",
            object as usize,
            listener as usize - owner
        ));
    }

    fn rec_phantom_remove(object: *mut u8, listener: *mut u8) {
        let owner = *OWNER.lock().unwrap();
        // By the time the phantom loop runs, the entity count
        // store has already landed: reading it here pins the
        // zero store of the first count to before this loop.
        let entity_count = unsafe { (*(owner as *const HkpCharacterProxyState)).entity_count_0x90 };
        EVENTS.lock().unwrap().push(format!(
            "phantom_remove:{}:listener_off={}:entity_count={}",
            object as usize,
            listener as usize - owner,
            entity_count
        ));
    }

    fn rec_world_lock(world: *mut u8, mode: u32) {
        let owner = *OWNER.lock().unwrap();
        // Both count stores have landed by the time the world
        // sequence runs; reading them here pins the second
        // zero store to before the lock call.
        let entity_count = unsafe { (*(owner as *const HkpCharacterProxyState)).entity_count_0x90 };
        let phantom_count = unsafe { (*(owner as *const HkpCharacterProxyState)).phantom_count_0x9c };
        EVENTS.lock().unwrap().push(format!(
            "world_lock:{}:{:x}:counts={}/{}",
            world as usize, mode, entity_count, phantom_count
        ));
    }

    fn set_gate(block: *mut u8, gate: u16) {
        unsafe {
            *(block.add(4) as *mut u16) = gate;
        }
    }

    fn set_count(block: *mut u8, count: u16) {
        unsafe {
            *(block.add(6) as *mut u16) = count;
        }
    }

    fn count_of(block: *mut u8) -> u16 {
        unsafe { *(block.add(6) as *const u16) }
    }

    fn physics_hooks() -> HkpPhysicsSystemTeardownHooks {
        HkpPhysicsSystemTeardownHooks {
            object_release: rec_release_with_owner_table,
            deleting_call: rec_deleting,
            heap_free: rec_heap_free,
        }
    }

    fn sweep_hooks() -> Hkp3AxisSweepTeardownHooks {
        Hkp3AxisSweepTeardownHooks {
            heap_free: rec_heap_free,
            heap_scalar_free: rec_heap_scalar_free,
            base_destroy: rec_base,
        }
    }

    fn storage_hooks() -> HkpStorageMeshShapeTeardownHooks {
        HkpStorageMeshShapeTeardownHooks {
            deleting_call: rec_deleting,
            heap_free: rec_heap_free,
            base_destroy: rec_base,
        }
    }

    fn proxy_hooks() -> HkpCharacterProxyTeardownHooks {
        HkpCharacterProxyTeardownHooks {
            entity_listener_remove: rec_entity_remove,
            phantom_listener_remove: rec_phantom_remove,
            world_lock: rec_world_lock,
            object_release: rec_release,
            heap_free: rec_heap_free,
        }
    }

    // --- hkpPhysicsSystem ---

    #[test]
    fn physics_system_full_teardown_runs_in_trace_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut obj_a = [0_u32; 4];
        let obj_a_ptr = obj_a.as_mut_ptr() as *mut u8;
        let mut obj_b = [0_u32; 4];
        let obj_b_ptr = obj_b.as_mut_ptr() as *mut u8;
        let mut first: [*mut u8; 3] = [obj_a_ptr, ptr::null_mut(), obj_b_ptr];
        let first_ptr = first.as_mut_ptr();
        let mut fourth: [*mut u8; 1] = [obj_b_ptr];
        let fourth_ptr = fourth.as_mut_ptr();
        // Word-counted members: one deletes (count 1), one only
        // decrements (count 2), one is gate-closed.
        let mut mem_a = [0_u32; 4];
        let mem_a_ptr = mem_a.as_mut_ptr() as *mut u8;
        set_gate(mem_a_ptr, 1);
        set_count(mem_a_ptr, 1);
        let mut mem_b = [0_u32; 4];
        let mem_b_ptr = mem_b.as_mut_ptr() as *mut u8;
        set_gate(mem_b_ptr, 1);
        set_count(mem_b_ptr, 2);
        let mut mem_c = [0_u32; 4];
        let mem_c_ptr = mem_c.as_mut_ptr() as *mut u8;
        set_gate(mem_c_ptr, 0);
        set_count(mem_c_ptr, 5);
        let mut second: [*mut u8; 3] = [mem_a_ptr, ptr::null_mut(), mem_b_ptr];
        let second_ptr = second.as_mut_ptr();
        let mut third: [*mut u8; 1] = [mem_c_ptr];
        let third_ptr = third.as_mut_ptr();
        let mut state = HkpPhysicsSystemState::new();
        state.first_data_0x08 = first_ptr;
        state.first_count_0x0c = 3;
        state.first_cap_0x10 = 3;
        state.second_data_0x14 = second_ptr;
        state.second_count_0x18 = 3;
        state.second_cap_0x1c = 2;
        state.third_data_0x20 = third_ptr;
        state.third_count_0x24 = 1;
        state.third_cap_0x28 = 1;
        state.fourth_data_0x2c = fourth_ptr;
        state.fourth_count_0x30 = 1;
        state.fourth_cap_0x34 = 4;
        *OWNER.lock().unwrap() = &mut state as *mut HkpPhysicsSystemState as usize;
        destroy_hkp_physics_system(&mut state, &physics_hooks());
        assert_eq!(HKP_PHYSICS_SYSTEM_TABLE_WORD, 0xe7d9ac);
        assert_eq!(
            events(),
            vec![
                format!("release:{}:owner_table=e7d9ac", obj_a_ptr as usize),
                format!("release:{}:owner_table=e7d9ac", obj_b_ptr as usize),
                format!("release:{}:owner_table=e7d9ac", obj_b_ptr as usize),
                format!("member_delete:{}:1", mem_a_ptr as usize),
                format!("heap_free:{}:16:17", fourth_ptr as usize),
                format!("heap_free:{}:4:17", third_ptr as usize),
                format!("heap_free:{}:8:17", second_ptr as usize),
                format!("heap_free:{}:12:17", first_ptr as usize),
            ]
        );
        // The decrement-only member kept a count of one; the
        // gate-closed member was never touched.
        assert_eq!(count_of(mem_b_ptr), 1);
        assert_eq!(count_of(mem_c_ptr), 5);
        assert_eq!(state.vtable, 0xdcc494);
    }

    #[test]
    fn physics_system_negative_caps_skip_all_frees() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = HkpPhysicsSystemState::new();
        state.first_cap_0x10 = 0x80000003;
        state.second_cap_0x1c = 0xffffffff;
        state.third_cap_0x28 = 0x80000000;
        state.fourth_cap_0x34 = 0xc0000001;
        *OWNER.lock().unwrap() = &mut state as *mut HkpPhysicsSystemState as usize;
        destroy_hkp_physics_system(&mut state, &physics_hooks());
        // Zero counts run no loop and every capacity word has
        // its sign bit set, so the only observable effect is
        // the final base table store.
        assert_eq!(events(), Vec::<String>::new());
        assert_eq!(state.vtable, 0xdcc494);
    }

    // --- hkp3AxisSweep ---

    #[test]
    fn axis_sweep_full_teardown_runs_in_trace_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        // Row array backing: each row view starts four bytes
        // into its sixteen-byte stride, so row zero's data word
        // is the second word and its capacity word the fourth.
        let mut row_buf_a = [0_u8; 8];
        let row_buf_a_ptr = row_buf_a.as_mut_ptr();
        let mut row_buf_b = [0_u8; 8];
        let row_buf_b_ptr = row_buf_b.as_mut_ptr();
        let mut rows = [0_u8; 40];
        let rows_ptr = rows.as_mut_ptr();
        unsafe {
            ptr::write_unaligned(rows_ptr.add(4) as *mut *mut u8, row_buf_a_ptr);
            ptr::write_unaligned(rows_ptr.add(12) as *mut u32, 3);
            ptr::write_unaligned(rows_ptr.add(20) as *mut *mut u8, row_buf_b_ptr);
            ptr::write_unaligned(rows_ptr.add(28) as *mut u32, 0x80000002);
        }
        let mut wide = [0_u8; 8];
        let wide_ptr = wide.as_mut_ptr();
        let mut list0 = [0_u8; 8];
        let list0_ptr = list0.as_mut_ptr();
        let mut list1 = [0_u8; 8];
        let list1_ptr = list1.as_mut_ptr();
        let mut list2 = [0_u8; 8];
        let list2_ptr = list2.as_mut_ptr();
        let mut state = Hkp3AxisSweepState::new();
        state.rows_0xd8 = rows_ptr;
        state.row_count_0xd0 = 2;
        state.wide_data_0xa0 = wide_ptr;
        state.wide_cap_0xa8 = 2;
        state.list0_data_0xac = list0_ptr;
        state.list0_cap_0xb4 = 1;
        state.list1_data_0xb8 = list1_ptr;
        state.list1_cap_0xc0 = 2;
        state.list2_data_0xc4 = list2_ptr;
        state.list2_cap_0xcc = 3;
        let owner = &mut state as *mut Hkp3AxisSweepState as usize;
        destroy_hkp3_axis_sweep(&mut state, &sweep_hooks());
        assert_eq!(HKP3_AXIS_SWEEP_TABLE_WORD, 0xe7dd3c);
        assert_eq!(HKP3_AXIS_SWEEP_ROW_STRIDE, 0x10);
        assert_eq!(
            events(),
            vec![
                // Row zero frees 3 * 2 bytes; row one's capacity
                // word is negative, so its buffer is skipped.
                format!("heap_free:{}:6:17", row_buf_a_ptr as usize),
                format!("scalar_free:{}", rows_ptr as usize),
                format!("heap_free:{}:12:17", list2_ptr as usize),
                format!("heap_free:{}:8:17", list1_ptr as usize),
                format!("heap_free:{}:4:17", list0_ptr as usize),
                format!("heap_free:{}:32:17", wide_ptr as usize),
                format!("base:{}", owner),
            ]
        );
        assert_eq!(state.vtable, 0xe7dd3c);
        let _ = row_buf_b_ptr;
    }

    #[test]
    fn axis_sweep_row_capacity_flag_bits_are_masked() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut row_buf = [0_u8; 8];
        let row_buf_ptr = row_buf.as_mut_ptr();
        let mut rows = [0_u8; 24];
        let rows_ptr = rows.as_mut_ptr();
        unsafe {
            ptr::write_unaligned(rows_ptr.add(4) as *mut *mut u8, row_buf_ptr);
            ptr::write_unaligned(rows_ptr.add(12) as *mut u32, 0x40000003);
        }
        let mut state = Hkp3AxisSweepState::new();
        state.rows_0xd8 = rows_ptr;
        state.row_count_0xd0 = 1;
        state.wide_cap_0xa8 = 0x80000000;
        state.list0_cap_0xb4 = 0x80000000;
        state.list1_cap_0xc0 = 0x80000000;
        state.list2_cap_0xcc = 0x80000000;
        let owner = &mut state as *mut Hkp3AxisSweepState as usize;
        destroy_hkp3_axis_sweep(&mut state, &sweep_hooks());
        // The flag bit at 0x40000000 does not block the free
        // and is masked out of the byte count: 3 * 2 bytes.
        // Every array capacity is negative, so only the row
        // free, the unconditional scalar free and the base
        // call remain.
        assert_eq!(
            events(),
            vec![
                format!("heap_free:{}:6:17", row_buf_ptr as usize),
                format!("scalar_free:{}", rows_ptr as usize),
                format!("base:{}", owner),
            ]
        );
    }

    #[test]
    fn axis_sweep_zero_rows_still_scalar_frees_and_calls_base() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = Hkp3AxisSweepState::new();
        state.wide_cap_0xa8 = 0x80000000;
        state.list0_cap_0xb4 = 0x80000000;
        state.list1_cap_0xc0 = 0x80000000;
        state.list2_cap_0xcc = 0x80000000;
        let owner = &mut state as *mut Hkp3AxisSweepState as usize;
        destroy_hkp3_axis_sweep(&mut state, &sweep_hooks());
        assert_eq!(
            events(),
            vec![
                format!("scalar_free:{}", 0_usize),
                format!("base:{}", owner),
            ]
        );
        assert_eq!(state.vtable, 0xe7dd3c);
    }

    // --- hkpStorageMeshShape ---

    #[test]
    fn storage_mesh_shape_releases_elements_then_frees_then_base() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut mem_a = [0_u32; 4];
        let mem_a_ptr = mem_a.as_mut_ptr() as *mut u8;
        set_gate(mem_a_ptr, 1);
        set_count(mem_a_ptr, 1);
        let mut mem_b = [0_u32; 4];
        let mem_b_ptr = mem_b.as_mut_ptr() as *mut u8;
        set_gate(mem_b_ptr, 3);
        set_count(mem_b_ptr, 2);
        let mut elements: [*mut u8; 2] = [mem_a_ptr, mem_b_ptr];
        let elements_ptr = elements.as_mut_ptr();
        let mut state = HkpStorageMeshShapeState::new();
        state.elements_0x60 = elements_ptr;
        state.element_count_0x64 = 2;
        state.elements_cap_0x68 = 2;
        let owner = &mut state as *mut HkpStorageMeshShapeState as usize;
        destroy_hkp_storage_mesh_shape(&mut state, &storage_hooks());
        assert_eq!(HKP_STORAGE_MESH_SHAPE_TABLE_WORD, 0xe7fd70);
        assert_eq!(HKP_STORAGE_MESH_SHAPE_SUB_OBJECT_TABLE_WORD, 0xe7fd4c);
        assert_eq!(
            events(),
            vec![
                format!("member_delete:{}:1", mem_a_ptr as usize),
                format!("heap_free:{}:8:17", elements_ptr as usize),
                format!("base:{}", owner),
            ]
        );
        assert_eq!(count_of(mem_b_ptr), 1);
        assert_eq!(state.vtable, 0xe7fd70);
        assert_eq!(state.sub_table_0x10, 0xe7fd4c);
    }

    #[test]
    fn storage_mesh_shape_zero_count_and_negative_cap_only_calls_base() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = HkpStorageMeshShapeState::new();
        state.elements_cap_0x68 = 0x80000002;
        let owner = &mut state as *mut HkpStorageMeshShapeState as usize;
        destroy_hkp_storage_mesh_shape(&mut state, &storage_hooks());
        assert_eq!(events(), vec![format!("base:{}", owner)]);
        assert_eq!(state.vtable, 0xe7fd70);
        assert_eq!(state.sub_table_0x10, 0xe7fd4c);
    }

    // --- hkpCharacterProxy ---

    #[test]
    fn character_proxy_full_teardown_runs_in_trace_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut ent_a = [0_u32; 2];
        let ent_a_ptr = ent_a.as_mut_ptr() as *mut u8;
        let mut ent_b = [0_u32; 2];
        let ent_b_ptr = ent_b.as_mut_ptr() as *mut u8;
        let mut entities: [*mut u8; 2] = [ent_a_ptr, ent_b_ptr];
        let entities_ptr = entities.as_mut_ptr();
        let mut pha_a = [0_u32; 2];
        let pha_a_ptr = pha_a.as_mut_ptr() as *mut u8;
        let mut phantoms: [*mut u8; 1] = [pha_a_ptr];
        let phantoms_ptr = phantoms.as_mut_ptr();
        let mut world = [0_u32; 2];
        let world_ptr = world.as_mut_ptr() as *mut u8;
        let mut third = [0_u8; 8];
        let third_ptr = third.as_mut_ptr();
        let mut fourth = [0_u8; 8];
        let fourth_ptr = fourth.as_mut_ptr();
        let mut state = HkpCharacterProxyState::new();
        state.world_0x30 = world_ptr;
        state.entities_0x8c = entities_ptr;
        state.entity_count_0x90 = 2;
        state.entities_cap_0x94 = 2;
        state.phantoms_0x98 = phantoms_ptr;
        state.phantom_count_0x9c = 1;
        state.phantoms_cap_0xa0 = 1;
        state.third_data_0x80 = third_ptr;
        state.third_cap_0x88 = 3;
        state.fourth_data_0x74 = fourth_ptr;
        state.fourth_cap_0x7c = 1;
        *OWNER.lock().unwrap() = &mut state as *mut HkpCharacterProxyState as usize;
        destroy_hkp_character_proxy(&mut state, &proxy_hooks());
        assert_eq!(HKP_CHARACTER_PROXY_TABLE_WORD, 0xe3691c);
        assert_eq!(HKP_CHARACTER_PROXY_WORLD_LOCK_MODE, 0x1300);
        assert_eq!(
            events(),
            vec![
                format!("entity_remove:{}:listener_off=8", ent_a_ptr as usize),
                format!("entity_remove:{}:listener_off=8", ent_b_ptr as usize),
                format!(
                    "phantom_remove:{}:listener_off=12:entity_count=0",
                    pha_a_ptr as usize
                ),
                format!("world_lock:{}:1300:counts=0/0", world_ptr as usize),
                format!("release:{}", world_ptr as usize),
                format!("heap_free:{}:4:17", phantoms_ptr as usize),
                format!("heap_free:{}:8:17", entities_ptr as usize),
                format!("heap_free:{}:12:17", third_ptr as usize),
                format!("heap_free:{}:64:17", fourth_ptr as usize),
            ]
        );
        assert_eq!(state.entity_count_0x90, 0);
        assert_eq!(state.phantom_count_0x9c, 0);
        assert_eq!(state.listener_table_0x0c, 0xde7434);
        assert_eq!(state.listener_table_0x08, 0xdcd094);
        assert_eq!(state.vtable, 0xdcc494);
    }

    #[test]
    fn character_proxy_zero_counts_still_runs_world_sequence() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut world = [0_u32; 2];
        let world_ptr = world.as_mut_ptr() as *mut u8;
        let mut state = HkpCharacterProxyState::new();
        state.world_0x30 = world_ptr;
        state.entities_cap_0x94 = 0x80000000;
        state.phantoms_cap_0xa0 = 0x80000000;
        state.third_cap_0x88 = 0x80000000;
        state.fourth_cap_0x7c = 0x80000000;
        *OWNER.lock().unwrap() = &mut state as *mut HkpCharacterProxyState as usize;
        destroy_hkp_character_proxy(&mut state, &proxy_hooks());
        // No listener calls and no frees, but the world lock
        // and release run unconditionally.
        assert_eq!(
            events(),
            vec![
                format!("world_lock:{}:1300:counts=0/0", world_ptr as usize),
                format!("release:{}", world_ptr as usize),
            ]
        );
        assert_eq!(state.entity_count_0x90, 0);
        assert_eq!(state.phantom_count_0x9c, 0);
        assert_eq!(state.listener_table_0x0c, 0xde7434);
        assert_eq!(state.listener_table_0x08, 0xdcd094);
        assert_eq!(state.vtable, 0xdcc494);
    }
}

// ---------------------------------------------------------------------------
// Slice N3-D: ragdoll template / penetration / liquid action bodies.
//
// Four destructor bodies of the bhk family share one member shape:
// an embedded array member whose layout is a table word, a data
// pointer at +0x04, a size word at +0x08 and a capacity word at
// +0x0c. Tearing such a member down stores nothing first (or a
// new table word, where the body does so), and only when the data
// pointer is non-null calls the free entry read from offset 8 of
// the member's current table with the member and its data
// pointer; the three field zero stores (data at +0x04, capacity
// at +0x0c, size at +0x08, in that order) sit inside that same
// non-null branch, so a null-data member keeps its size and
// capacity words untouched.
// ---------------------------------------------------------------------------

/// Signature of the free entry read from offset 8 of an array
/// member's table. The entry receives the member sub-object and
/// its data pointer.
pub type BhkArrayMemberFreeFn = fn(*mut u8, *mut u8);

/// Signature of the interlocked decrement entry used by the
/// fixed-string release. It receives the counter word and
/// returns its value after the decrement; the release discards
/// the result.
pub type BhkInterlockedDecrementFn = fn(&mut u32) -> u32;

/// State of one embedded array member in the destructor's view:
/// a table word, a data pointer, a size word and a capacity
/// word, in the member's own layout order.
#[repr(C)]
pub struct BhkArrayMemberState {
    /// Table word (member offset 0).
    pub vtable: usize,
    /// Data pointer (member offset 0x04).
    pub data_0x04: *mut u8,
    /// Size word (member offset 0x08).
    pub size_0x08: u32,
    /// Capacity word (member offset 0x0c).
    pub capacity_0x0c: u32,
}

impl BhkArrayMemberState {
    /// An empty member: no table word, a null data pointer and
    /// zero size and capacity words.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            data_0x04: ptr::null_mut(),
            size_0x08: 0,
            capacity_0x0c: 0,
        }
    }
}

/// Tears one embedded array member down: only when its data
/// pointer is non-null, the free entry runs on the member with
/// its data pointer, then zero is stored to the data field, the
/// capacity field and the size field, in that order. A null-data
/// member is left completely untouched. The member's table word
/// is the caller's concern: some bodies store a new table word
/// before this step, others deliberately run it against the
/// member's current table.
fn teardown_bhk_array_member(member: &mut BhkArrayMemberState, free_entry: BhkArrayMemberFreeFn) {
    let data = member.data_0x04;
    if data.is_null() {
        return;
    }
    free_entry(member as *mut BhkArrayMemberState as *mut u8, data);
    member.data_0x04 = ptr::null_mut();
    member.capacity_0x0c = 0;
    member.size_0x08 = 0;
}

/// Runs the fixed-string release on one loaded member value:
/// when the value differs from the shared empty-string
/// sentinel, the count word of the header eight bytes before
/// the string data is decremented and the result discarded.
/// The slot is never written.
fn bhk_fixed_string_release(
    value: *mut u8,
    empty_string_sentinel: usize,
    decrement: BhkInterlockedDecrementFn,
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

/// Signature of the member entry-clearing entry run by the
/// ragdoll penetration body on the owner object itself. The
/// entry receives the owner object.
pub type BhkPenetrationClearEntriesFn = fn(*mut u8);

/// Signature of a base teardown run as a body's last step. The
/// entry receives the owner object.
pub type BhkNamedBaseDestroyFn = fn(*mut u8);

/// The table words restored by the ragdoll penetration
/// teardown.
pub struct BhkRagdollPenetrationUtilTableWords {
    /// The object's own table word, restored at offset 0 before
    /// any other effect.
    pub own_vtable: usize,
    /// The embedded member's base table word, stored at offset
    /// 0x04 before the member teardown runs.
    pub member_vtable: usize,
    /// The base table word, stored at offset 0 as the body's
    /// last step.
    pub base_vtable: usize,
}

/// The caller-supplied hooks for the ragdoll penetration
/// teardown.
pub struct BhkRagdollPenetrationUtilTeardownHooks {
    /// The entry-clearing entry, run on the owner right after
    /// the own table word is restored.
    pub clear_entries: BhkPenetrationClearEntriesFn,
    /// The member free entry, read in the original from the
    /// word at 0xe36564 (offset 8 of the member's base table).
    pub member_free: BhkArrayMemberFreeFn,
}

/// State of the ragdoll penetration utility object. Its extent
/// is at least 0x14 bytes: the embedded array member at offset
/// 0x04 ends at 0x14 and no member beyond it is touched.
#[repr(C)]
pub struct BhkRagdollPenetrationUtilState {
    /// Table word (offset 0).
    pub vtable: usize,
    /// The embedded array member (offset 0x04).
    pub member_0x04: BhkArrayMemberState,
}

impl BhkRagdollPenetrationUtilState {
    /// An empty object: no table word and an empty member.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            member_0x04: BhkArrayMemberState::new(),
        }
    }
}

/// Own class table word of the ragdoll penetration utility.
pub const BHK_RAGDOLL_PENETRATION_UTIL_TABLE_WORD: usize = 0xe36570;
/// Base table word of its embedded array member.
pub const BHK_RAGDOLL_PENETRATION_UTIL_MEMBER_TABLE_WORD: usize = 0xe3655c;
/// Base table word stored at offset 0 as the body's last step.
pub const BHK_RAGDOLL_PENETRATION_UTIL_BASE_TABLE_WORD: usize = 0xe36550;

/// Teardown for the ragdoll penetration utility object. The
/// steps run in exactly this order:
///
/// 1. The own table word is restored at offset 0.
/// 2. The entry-clearing entry runs on the owner.
/// 3. The member's base table word is stored at offset 0x04,
///    then the member is torn down (its free entry runs only
///    when its data pointer is non-null, with the field zero
///    stores inside that branch).
/// 4. The base table word is stored at offset 0. There is no
///    base call.
pub fn destroy_bhk_ragdoll_penetration_util(
    state: &mut BhkRagdollPenetrationUtilState,
    tables: &BhkRagdollPenetrationUtilTableWords,
    hooks: &BhkRagdollPenetrationUtilTeardownHooks,
) {
    state.vtable = tables.own_vtable;
    (hooks.clear_entries)(state as *mut BhkRagdollPenetrationUtilState as *mut u8);
    state.member_0x04.vtable = tables.member_vtable;
    teardown_bhk_array_member(&mut state.member_0x04, hooks.member_free);
    state.vtable = tables.base_vtable;
}

/// Signature of the deleting entry run on one element of the
/// ragdoll template data body's element array (the first word
/// of the element's table). The body's deleting flag argument
/// is fixed at one.
pub type BhkTemplateElementDeletingCallFn = fn(*mut u8, u32);

/// The table words restored by the ragdoll template data
/// teardown.
pub struct BhkRagdollTemplateDataTableWords {
    /// The object's own table word, restored at offset 0 before
    /// any other effect.
    pub own_vtable: usize,
    /// The second member's base table word, stored at offset
    /// 0x1c before its teardown.
    pub member_0x1c_vtable: usize,
    /// The first member's base table word, stored at offset
    /// 0x0c before its second teardown.
    pub member_0x0c_vtable: usize,
}

/// The caller-supplied hooks for the ragdoll template data
/// teardown.
pub struct BhkRagdollTemplateDataTeardownHooks {
    /// The deleting entry run on each non-null element of the
    /// first member's array, with the flag fixed at one.
    pub element_deleting_call: BhkTemplateElementDeletingCallFn,
    /// The first member's free entry for its first teardown,
    /// read in the original from offset 8 of the member's
    /// current table (before any table store of this body).
    pub member_0x0c_free_current: BhkArrayMemberFreeFn,
    /// The second member's free entry, read in the original
    /// from the word at 0xe370b0 (offset 8 of its base table).
    pub member_0x1c_free: BhkArrayMemberFreeFn,
    /// The first member's free entry for its second teardown,
    /// read in the original from the word at 0xe3709c (offset 8
    /// of its base table).
    pub member_0x0c_free_again: BhkArrayMemberFreeFn,
    /// The interlocked decrement entry used by the fixed-string
    /// release of the name value at offset 8.
    pub decrement: BhkInterlockedDecrementFn,
    /// The base teardown, run as the body's last step after the
    /// string release. It receives the owner object.
    pub base_destroy: BhkNamedBaseDestroyFn,
}

/// State of the ragdoll template data object. The object's
/// extent is 0x40 bytes. The destructor reads the name value at
/// offset 8, walks the first member's element array and tears
/// both embedded array members down.
#[repr(C)]
pub struct BhkRagdollTemplateDataState {
    /// Table word (offset 0).
    pub vtable: usize,
    /// Fixed-string name value (offset 8); released at the end
    /// of the body unless it equals the empty-string sentinel.
    /// The slot is never written.
    pub name_value_0x08: *mut u8,
    /// The first embedded array member (offset 0x0c); its data
    /// pointer and size word form the element array the body
    /// walks first.
    pub member_0x0c: BhkArrayMemberState,
    /// The second embedded array member (offset 0x1c).
    pub member_0x1c: BhkArrayMemberState,
    /// Trailing region (offsets 0x2c..0x40); the destructor
    /// never touches it.
    pub reserved_0x2c: [u8; 0x14],
}

impl BhkRagdollTemplateDataState {
    /// An empty object: no table word, a null name value and
    /// two empty members.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            name_value_0x08: ptr::null_mut(),
            member_0x0c: BhkArrayMemberState::new(),
            member_0x1c: BhkArrayMemberState::new(),
            reserved_0x2c: [0; 0x14],
        }
    }
}

/// Own class table word of the ragdoll template data class.
pub const BHK_RAGDOLL_TEMPLATE_DATA_TABLE_WORD: usize = 0xe370bc;
/// Base table word of the second embedded member.
pub const BHK_RAGDOLL_TEMPLATE_DATA_MEMBER_0X1C_TABLE_WORD: usize = 0xe370a8;
/// Base table word of the first embedded member.
pub const BHK_RAGDOLL_TEMPLATE_DATA_MEMBER_0X0C_TABLE_WORD: usize = 0xe37094;

/// Extent of the ragdoll template data class: the size its
/// scalar deleting wrapper releases under the deleting flag.
pub const BHK_RAGDOLL_TEMPLATE_DATA_EXTENT: u32 = 0x40;

/// Teardown for the ragdoll template data object. The steps
/// run in exactly this order:
///
/// 1. The own table word is restored at offset 0.
/// 2. The first member's elements are walked by its unsigned
///    size word: each non-null element receives the deleting
///    entry with the flag fixed at one.
/// 3. The first member is torn down against its CURRENT table
///    (no table store precedes this step in the body).
/// 4. The second member's base table word is stored at offset
///    0x1c, then the second member is torn down.
/// 5. The first member's base table word is stored at offset
///    0x0c, then the first member is torn down a second time
///    (after step 3 its data pointer is null whenever step 3
///    ran, so this teardown is a dead step unless a hook
///    rewrote the member).
/// 6. The name value at offset 8 receives the fixed-string
///    release.
/// 7. The base teardown runs.
pub fn destroy_bhk_ragdoll_template_data(
    state: &mut BhkRagdollTemplateDataState,
    tables: &BhkRagdollTemplateDataTableWords,
    empty_string_sentinel: usize,
    hooks: &BhkRagdollTemplateDataTeardownHooks,
) {
    state.vtable = tables.own_vtable;
    // The walk re-reads the member's data pointer and size word
    // on every pass, exactly as the body does.
    let mut i: u32 = 0;
    while i < state.member_0x0c.size_0x08 {
        let data = state.member_0x0c.data_0x04;
        let element = unsafe { *(data as *const *mut u8).add(i as usize) };
        if !element.is_null() {
            (hooks.element_deleting_call)(element, 1);
        }
        i += 1;
    }
    teardown_bhk_array_member(&mut state.member_0x0c, hooks.member_0x0c_free_current);
    state.member_0x1c.vtable = tables.member_0x1c_vtable;
    teardown_bhk_array_member(&mut state.member_0x1c, hooks.member_0x1c_free);
    state.member_0x0c.vtable = tables.member_0x0c_vtable;
    teardown_bhk_array_member(&mut state.member_0x0c, hooks.member_0x0c_free_again);
    let name = state.name_value_0x08;
    bhk_fixed_string_release(name, empty_string_sentinel, hooks.decrement);
    (hooks.base_destroy)(state as *mut BhkRagdollTemplateDataState as *mut u8);
}

/// Signature of the element-clearing entry run by the ragdoll
/// template body on its embedded member. The entry receives
/// the member sub-object, its data pointer and its size word.
pub type BhkTemplateElementClearFn = fn(*mut u8, *mut u8, u32);

/// The table words restored by the ragdoll template teardown.
pub struct BhkRagdollTemplateTableWords {
    /// The object's own table word, restored at offset 0 before
    /// any other effect.
    pub own_vtable: usize,
    /// The embedded member's base table word, stored at offset
    /// 0x0c between the two member teardowns.
    pub member_vtable: usize,
}

/// The caller-supplied hooks for the ragdoll template
/// teardown.
pub struct BhkRagdollTemplateTeardownHooks {
    /// The element-clearing entry, run on the member with its
    /// data pointer and size word before the buffer free.
    pub element_clear: BhkTemplateElementClearFn,
    /// The member free entry, read in the original from offset
    /// 8 of the member's current table at each teardown.
    pub member_free: BhkArrayMemberFreeFn,
    /// The base teardown, run as the body's last step. It
    /// receives the owner object.
    pub base_destroy: BhkNamedBaseDestroyFn,
}

/// State of the ragdoll template object. The object's extent
/// is 0x1c bytes: the embedded array member at offset 0x0c ends
/// exactly at the extent.
#[repr(C)]
pub struct BhkRagdollTemplateState {
    /// Table word (offset 0).
    pub vtable: usize,
    /// Unmodelled word (offsets 0x04..0x0c); the destructor
    /// never touches it.
    pub reserved_0x04: [u8; 8],
    /// The embedded array member (offset 0x0c).
    pub member_0x0c: BhkArrayMemberState,
}

impl BhkRagdollTemplateState {
    /// An empty object: no table word and an empty member.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 8],
            member_0x0c: BhkArrayMemberState::new(),
        }
    }
}

/// Own class table word of the ragdoll template class.
pub const BHK_RAGDOLL_TEMPLATE_TABLE_WORD: usize = 0xe371a4;
/// Base table word of its embedded array member.
pub const BHK_RAGDOLL_TEMPLATE_MEMBER_TABLE_WORD: usize = 0xe3714c;

/// Extent of the ragdoll template class: the size its scalar
/// deleting wrapper releases under the deleting flag.
pub const BHK_RAGDOLL_TEMPLATE_EXTENT: u32 = 0x1c;

/// One teardown pass over the ragdoll template's embedded
/// member: only when the member's data pointer is non-null,
/// the element-clearing entry runs on the member with its data
/// pointer and size word, the member free entry runs on the
/// member with its data pointer, and zero is stored to the
/// data, capacity and size fields in that order.
fn teardown_bhk_ragdoll_template_member(
    member: &mut BhkArrayMemberState,
    hooks: &BhkRagdollTemplateTeardownHooks,
) {
    let data = member.data_0x04;
    if data.is_null() {
        return;
    }
    let member_ptr = member as *mut BhkArrayMemberState as *mut u8;
    (hooks.element_clear)(member_ptr, data, member.size_0x08);
    (hooks.member_free)(member_ptr, data);
    member.data_0x04 = ptr::null_mut();
    member.capacity_0x0c = 0;
    member.size_0x08 = 0;
}

/// Teardown for the ragdoll template object. The steps run in
/// exactly this order:
///
/// 1. The own table word is restored at offset 0.
/// 2. The embedded member is torn down against its current
///    table (element clear, then buffer free, then the field
///    zero stores, all inside the non-null data branch).
/// 3. The member's base table word is stored at offset 0x0c.
/// 4. The member is torn down a second time (a dead step after
///    step 2 zeroed its data pointer, unless a hook rewrote
///    the member).
/// 5. The base teardown runs.
pub fn destroy_bhk_ragdoll_template(
    state: &mut BhkRagdollTemplateState,
    tables: &BhkRagdollTemplateTableWords,
    hooks: &BhkRagdollTemplateTeardownHooks,
) {
    state.vtable = tables.own_vtable;
    teardown_bhk_ragdoll_template_member(&mut state.member_0x0c, hooks);
    state.member_0x0c.vtable = tables.member_vtable;
    teardown_bhk_ragdoll_template_member(&mut state.member_0x0c, hooks);
    (hooks.base_destroy)(state as *mut BhkRagdollTemplateState as *mut u8);
}

/// Signature of the registry lookup entry of the liquid action
/// teardown. The entry receives the name value and an out slot
/// it fills with the found registry entry (or leaves null).
pub type BhkLiquidRegistryFindFn = fn(*mut u8, &mut *mut u8);

/// Signature of the registry entry attach entry. The entry
/// receives the found registry entry and the owner object.
pub type BhkLiquidRegistryAttachFn = fn(*mut u8, *mut u8);

/// Signature of the registry removal entry. The entry receives
/// the name value.
pub type BhkLiquidRegistryRemoveFn = fn(*mut u8);

/// Signature of a teardown entry receiving one object pointer:
/// the registry list-head destroy and the shared shape
/// teardown of this body both have this shape.
pub type BhkLiquidObjectTeardownFn = fn(*mut u8);

/// Signature of the memory-manager free entry. The entry
/// receives the block to release.
pub type BhkLiquidManagerFreeFn = fn(*mut u8);

/// The caller-supplied hooks for the liquid action teardown.
/// The registry the lookups run against is the global registry
/// at 0xf7b6a8; it is implicit in the supplied entries, as in
/// the original.
pub struct BhkLiquidActionTeardownHooks {
    /// The registry lookup entry: fills the out slot with the
    /// found entry for the name, or leaves it null.
    pub registry_find: BhkLiquidRegistryFindFn,
    /// The registry entry attach entry, run on the found entry
    /// with the owner object.
    pub registry_attach: BhkLiquidRegistryAttachFn,
    /// The registry removal entry, run with the name value
    /// only when the found entry's first two words are both
    /// zero.
    pub registry_remove: BhkLiquidRegistryRemoveFn,
    /// The registry list-head destroy entry, run on the found
    /// entry right after the removal.
    pub list_head_destroy: BhkLiquidObjectTeardownFn,
    /// The memory-manager free entry, run on the found entry
    /// after the list-head destroy.
    pub manager_free: BhkLiquidManagerFreeFn,
    /// The shared shape teardown entry, run on the owner after
    /// the registry cascade, unconditionally.
    pub shape_teardown: BhkLiquidObjectTeardownFn,
    /// The base teardown, run as the body's last step. It
    /// receives the owner object.
    pub base_destroy: BhkNamedBaseDestroyFn,
}

/// State of the liquid action object. The object's extent is
/// 0x40 bytes. The destructor reads only the name pointer at
/// offset 0x10 besides the table word; every other effect
/// lives inside the supplied entries.
#[repr(C)]
pub struct BhkLiquidActionState {
    /// Table word (offset 0).
    pub vtable: usize,
    /// Base and member region (offsets 0x04..0x10); the
    /// destructor never touches it.
    pub reserved_0x04: [u8; 0x0c],
    /// Name pointer (offset 0x10); the registry cascade runs
    /// only when it is non-null. The slot is never written.
    pub name_ptr_0x10: *mut u8,
    /// Trailing region (offsets 0x14..0x40); the destructor
    /// never touches it.
    pub reserved_0x14: [u8; 0x2c],
}

impl BhkLiquidActionState {
    /// An empty object: no table word and a null name pointer.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 0x0c],
            name_ptr_0x10: ptr::null_mut(),
            reserved_0x14: [0; 0x2c],
        }
    }
}

/// Own class table word of the liquid action class.
pub const BHK_LIQUID_ACTION_TABLE_WORD: usize = 0xe1b724;

/// Address of the liquid action class's global instance
/// counter word, decremented once per body run by a plain
/// decrement.
pub const BHK_LIQUID_ACTION_COUNTER_ADDRESS: usize = 0x10f340c;

/// Extent of the liquid action class: the size its scalar
/// deleting wrapper releases under the deleting flag.
pub const BHK_LIQUID_ACTION_EXTENT: u32 = 0x40;

/// Teardown for the liquid action object. The steps run in
/// exactly this order:
///
/// 1. The own table word is restored at offset 0.
/// 2. The registry cascade, each step gated by the previous:
///    only when the name pointer is non-null, the registry
///    lookup runs with the name and a zero-initialised out
///    slot; only when the out slot comes back non-null, the
///    attach entry runs on the found entry with the owner;
///    only when the found entry's words at offsets 0 and 4
///    are both zero, the registry removal runs with the name,
///    the list-head destroy runs on the found entry and the
///    memory-manager free releases the found entry.
/// 3. The shared shape teardown entry runs on the owner,
///    unconditionally.
/// 4. The class instance counter is decremented by one (a
///    plain decrement; the counter word is caller-supplied).
/// 5. The base teardown runs.
pub fn destroy_bhk_liquid_action(
    state: &mut BhkLiquidActionState,
    instance_counter: &mut u32,
    hooks: &BhkLiquidActionTeardownHooks,
) {
    state.vtable = BHK_LIQUID_ACTION_TABLE_WORD;
    let name = state.name_ptr_0x10;
    if !name.is_null() {
        let mut found: *mut u8 = ptr::null_mut();
        (hooks.registry_find)(name, &mut found);
        if !found.is_null() {
            let owner = state as *mut BhkLiquidActionState as *mut u8;
            (hooks.registry_attach)(found, owner);
            // The caller guarantees the found entry carries the
            // two gate words at byte offsets 0 and 4.
            let gate_word_0x00 = unsafe { *(found as *const u32) };
            let gate_word_0x04 = unsafe { *(found.add(4) as *const u32) };
            if gate_word_0x04 == 0 && gate_word_0x00 == 0 {
                (hooks.registry_remove)(name);
                (hooks.list_head_destroy)(found);
                (hooks.manager_free)(found);
            }
        }
    }
    let owner = state as *mut BhkLiquidActionState as *mut u8;
    (hooks.shape_teardown)(owner);
    decrement_bhk_instance_counter(instance_counter);
    (hooks.base_destroy)(owner);
}

#[cfg(test)]
mod s2_n3d_bhk_dtor_tests {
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

    fn log(text: String) {
        EVENTS.lock().unwrap().push(text);
    }

    fn recording_clear_entries(owner: *mut u8) {
        log(format!("clear_entries:{}", owner as usize));
    }

    fn recording_member_free(member: *mut u8, data: *mut u8) {
        log(format!("member_free:{}:{}", member as usize, data as usize));
    }

    fn recording_member_free_again(member: *mut u8, data: *mut u8) {
        log(format!("member_free_again:{}:{}", member as usize, data as usize));
    }

    fn recording_element_deleting(element: *mut u8, flag: u32) {
        log(format!("element_delete:{}:{}", element as usize, flag));
    }

    fn recording_element_clear(member: *mut u8, data: *mut u8, size: u32) {
        log(format!("element_clear:{}:{}:{}", member as usize, data as usize, size));
    }

    fn recording_decrement(counter: &mut u32) -> u32 {
        log(format!("dec:{}", counter as *mut u32 as usize));
        *counter = counter.wrapping_sub(1);
        *counter
    }

    fn recording_base(owner: *mut u8) {
        log(format!("base:{}", owner as usize));
    }

    fn recording_registry_find(name: *mut u8, out: &mut *mut u8) {
        log(format!("registry_find:{}", name as usize));
        *out = *REGISTRY_FOUND.lock().unwrap() as *mut u8;
    }

    fn recording_registry_attach(found: *mut u8, owner: *mut u8) {
        log(format!("registry_attach:{}:{}", found as usize, owner as usize));
    }

    fn recording_registry_remove(name: *mut u8) {
        log(format!("registry_remove:{}", name as usize));
    }

    fn recording_list_head_destroy(found: *mut u8) {
        log(format!("list_head_destroy:{}", found as usize));
    }

    fn recording_manager_free(block: *mut u8) {
        log(format!("manager_free:{}", block as usize));
    }

    fn recording_shape_teardown(owner: *mut u8) {
        log(format!("shape_teardown:{}", owner as usize));
    }

    /// The registry entry the recording lookup returns.
    static REGISTRY_FOUND: Mutex<usize> = Mutex::new(0);

    fn fake_block(tag: u8) -> *mut u8 {
        let words = vec![tag as u64; 16];
        Box::leak(words.into_boxed_slice()).as_mut_ptr() as *mut u8
    }

    // --- Ragdoll penetration utility ---

    fn penetration_tables() -> BhkRagdollPenetrationUtilTableWords {
        BhkRagdollPenetrationUtilTableWords {
            own_vtable: BHK_RAGDOLL_PENETRATION_UTIL_TABLE_WORD,
            member_vtable: BHK_RAGDOLL_PENETRATION_UTIL_MEMBER_TABLE_WORD,
            base_vtable: BHK_RAGDOLL_PENETRATION_UTIL_BASE_TABLE_WORD,
        }
    }

    fn penetration_hooks() -> BhkRagdollPenetrationUtilTeardownHooks {
        BhkRagdollPenetrationUtilTeardownHooks {
            clear_entries: recording_clear_entries,
            member_free: recording_member_free,
        }
    }

    #[test]
    fn penetration_member_with_data_frees_and_zeroes_inside_branch() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = BhkRagdollPenetrationUtilState::new();
        let data = fake_block(1);
        state.member_0x04.data_0x04 = data;
        state.member_0x04.size_0x08 = 3;
        state.member_0x04.capacity_0x0c = 4;
        let owner = &state as *const BhkRagdollPenetrationUtilState as usize;
        let member = &state.member_0x04 as *const BhkArrayMemberState as usize;
        destroy_bhk_ragdoll_penetration_util(&mut state, &penetration_tables(), &penetration_hooks());
        assert_eq!(
            events(),
            vec![
                format!("clear_entries:{}", owner),
                format!("member_free:{}:{}", member, data as usize),
            ]
        );
        assert_eq!(state.vtable, BHK_RAGDOLL_PENETRATION_UTIL_BASE_TABLE_WORD);
        assert_eq!(state.member_0x04.vtable, BHK_RAGDOLL_PENETRATION_UTIL_MEMBER_TABLE_WORD);
        assert!(state.member_0x04.data_0x04.is_null());
        assert_eq!(state.member_0x04.size_0x08, 0);
        assert_eq!(state.member_0x04.capacity_0x0c, 0);
    }

    #[test]
    fn penetration_null_data_member_keeps_size_and_capacity() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = BhkRagdollPenetrationUtilState::new();
        state.member_0x04.size_0x08 = 5;
        state.member_0x04.capacity_0x0c = 6;
        let owner = &state as *const BhkRagdollPenetrationUtilState as usize;
        destroy_bhk_ragdoll_penetration_util(&mut state, &penetration_tables(), &penetration_hooks());
        // The clear entry still runs; the member free and its
        // zero stores do not.
        assert_eq!(events(), vec![format!("clear_entries:{}", owner)]);
        assert_eq!(state.member_0x04.size_0x08, 5);
        assert_eq!(state.member_0x04.capacity_0x0c, 6);
        assert_eq!(state.member_0x04.vtable, BHK_RAGDOLL_PENETRATION_UTIL_MEMBER_TABLE_WORD);
        assert_eq!(state.vtable, BHK_RAGDOLL_PENETRATION_UTIL_BASE_TABLE_WORD);
    }

    #[test]
    fn penetration_own_table_word_precedes_clear_entries() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        // A clear entry that observes the table word pins the
        // own-table store before the call.
        fn observing_clear(owner: *mut u8) {
            let word = unsafe { *(owner as *const usize) };
            log(format!("clear_entries_table:{:x}", word));
        }
        let hooks = BhkRagdollPenetrationUtilTeardownHooks {
            clear_entries: observing_clear,
            member_free: recording_member_free,
        };
        let mut state = BhkRagdollPenetrationUtilState::new();
        destroy_bhk_ragdoll_penetration_util(&mut state, &penetration_tables(), &hooks);
        assert_eq!(
            events(),
            vec![format!(
                "clear_entries_table:{:x}",
                BHK_RAGDOLL_PENETRATION_UTIL_TABLE_WORD
            )]
        );
    }

    // --- Ragdoll template data ---

    fn template_data_tables() -> BhkRagdollTemplateDataTableWords {
        BhkRagdollTemplateDataTableWords {
            own_vtable: BHK_RAGDOLL_TEMPLATE_DATA_TABLE_WORD,
            member_0x1c_vtable: BHK_RAGDOLL_TEMPLATE_DATA_MEMBER_0X1C_TABLE_WORD,
            member_0x0c_vtable: BHK_RAGDOLL_TEMPLATE_DATA_MEMBER_0X0C_TABLE_WORD,
        }
    }

    fn template_data_hooks() -> BhkRagdollTemplateDataTeardownHooks {
        BhkRagdollTemplateDataTeardownHooks {
            element_deleting_call: recording_element_deleting,
            member_0x0c_free_current: recording_member_free,
            member_0x1c_free: recording_member_free,
            member_0x0c_free_again: recording_member_free_again,
            decrement: recording_decrement,
            base_destroy: recording_base,
        }
    }

    #[test]
    fn template_data_walks_only_non_null_elements_with_flag_one() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let first = fake_block(2);
        let third = fake_block(3);
        let elements: Vec<*mut u8> = vec![first, ptr::null_mut(), third];
        let array = Box::leak(elements.into_boxed_slice()).as_mut_ptr() as *mut u8;
        let mut state = BhkRagdollTemplateDataState::new();
        state.name_value_0x08 = 0x1111 as *mut u8;
        state.member_0x0c.data_0x04 = array;
        state.member_0x0c.size_0x08 = 3;
        destroy_bhk_ragdoll_template_data(&mut state, &template_data_tables(), 0x1111, &template_data_hooks());
        let ev = events();
        assert_eq!(ev[0], format!("element_delete:{}:1", first as usize));
        assert_eq!(ev[1], format!("element_delete:{}:1", third as usize));
        // The walk precedes the first member free.
        assert!(ev[2].starts_with("member_free:"));
    }

    #[test]
    fn template_data_teardown_order_and_dead_second_teardown() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let data_a = fake_block(4);
        let data_b = fake_block(5);
        let mut state = BhkRagdollTemplateDataState::new();
        state.name_value_0x08 = 0x1111 as *mut u8;
        state.member_0x0c.data_0x04 = data_a;
        state.member_0x0c.size_0x08 = 0;
        state.member_0x0c.capacity_0x0c = 7;
        state.member_0x1c.data_0x04 = data_b;
        state.member_0x1c.size_0x08 = 2;
        state.member_0x1c.capacity_0x0c = 9;
        let owner = &state as *const BhkRagdollTemplateDataState as usize;
        let member_a = &state.member_0x0c as *const BhkArrayMemberState as usize;
        let member_b = &state.member_0x1c as *const BhkArrayMemberState as usize;
        destroy_bhk_ragdoll_template_data(&mut state, &template_data_tables(), 0x1111, &template_data_hooks());
        // First member free (current table), second member free,
        // then base. The first member's second free never runs:
        // its data pointer was zeroed by the first teardown.
        assert_eq!(
            events(),
            vec![
                format!("member_free:{}:{}", member_a, data_a as usize),
                format!("member_free:{}:{}", member_b, data_b as usize),
                format!("base:{}", owner),
            ]
        );
        assert_eq!(state.member_0x0c.vtable, BHK_RAGDOLL_TEMPLATE_DATA_MEMBER_0X0C_TABLE_WORD);
        assert_eq!(state.member_0x1c.vtable, BHK_RAGDOLL_TEMPLATE_DATA_MEMBER_0X1C_TABLE_WORD);
        assert!(state.member_0x1c.data_0x04.is_null());
        assert_eq!(state.member_0x1c.size_0x08, 0);
        assert_eq!(state.member_0x1c.capacity_0x0c, 0);
    }

    #[test]
    fn template_data_null_members_skip_all_frees_but_run_base() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = BhkRagdollTemplateDataState::new();
        state.name_value_0x08 = 0x1111 as *mut u8;
        state.member_0x0c.size_0x08 = 0;
        state.member_0x1c.size_0x08 = 4;
        state.member_0x1c.capacity_0x0c = 4;
        let owner = &state as *const BhkRagdollTemplateDataState as usize;
        destroy_bhk_ragdoll_template_data(&mut state, &template_data_tables(), 0x1111, &template_data_hooks());
        assert_eq!(events(), vec![format!("base:{}", owner)]);
        // Null-data members keep their size/capacity words.
        assert_eq!(state.member_0x1c.size_0x08, 4);
        assert_eq!(state.member_0x1c.capacity_0x0c, 4);
    }

    #[test]
    fn template_data_name_release_decrements_header_count() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        // A live fixed-string block: an 8-byte header whose
        // count word sits at its start, data right after.
        let mut block = vec![0u8; 64];
        block[0..4].copy_from_slice(&3u32.to_ne_bytes());
        let base = block.as_mut_ptr();
        let value = unsafe { base.add(8) };
        let mut state = BhkRagdollTemplateDataState::new();
        state.name_value_0x08 = value;
        destroy_bhk_ragdoll_template_data(&mut state, &template_data_tables(), 0x2222, &template_data_hooks());
        let count = u32::from_ne_bytes(block[0..4].try_into().unwrap());
        assert_eq!(count, 2);
        // The release runs after the member teardowns and
        // before the base call.
        let ev = events();
        assert_eq!(ev.len(), 2);
        assert!(ev[0].starts_with("dec:"));
        assert!(ev[1].starts_with("base:"));
        // The name slot itself is never written.
        assert_eq!(state.name_value_0x08, value);
    }

    /// Owner address for the reinstalling second-member free.
    static TEMPLATE_DATA_OWNER: Mutex<usize> = Mutex::new(0);
    /// Replacement data the reinstalling free installs into
    /// the first member.
    static TEMPLATE_DATA_REINSTALL: Mutex<usize> = Mutex::new(0);

    fn reinstalling_member_0x1c_free(member: *mut u8, data: *mut u8) {
        log(format!("member_free:{}:{}", member as usize, data as usize));
        let owner = *TEMPLATE_DATA_OWNER.lock().unwrap() as *mut BhkRagdollTemplateDataState;
        let replacement = *TEMPLATE_DATA_REINSTALL.lock().unwrap() as *mut u8;
        unsafe {
            (*owner).member_0x0c.data_0x04 = replacement;
            (*owner).member_0x0c.size_0x08 = 2;
            (*owner).member_0x0c.capacity_0x0c = 2;
        }
    }

    #[test]
    fn template_data_second_teardown_reloads_member_after_hook_rewrite() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let data_a = fake_block(12);
        let data_b = fake_block(13);
        let replacement = fake_block(14);
        let mut state = BhkRagdollTemplateDataState::new();
        state.name_value_0x08 = 0x1111 as *mut u8;
        state.member_0x0c.data_0x04 = data_a;
        state.member_0x0c.size_0x08 = 0;
        state.member_0x1c.data_0x04 = data_b;
        *TEMPLATE_DATA_OWNER.lock().unwrap() =
            &state as *const BhkRagdollTemplateDataState as usize;
        *TEMPLATE_DATA_REINSTALL.lock().unwrap() = replacement as usize;
        let mut hooks = template_data_hooks();
        hooks.member_0x1c_free = reinstalling_member_0x1c_free;
        let owner = *TEMPLATE_DATA_OWNER.lock().unwrap();
        let member_a = &state.member_0x0c as *const BhkArrayMemberState as usize;
        let member_b = &state.member_0x1c as *const BhkArrayMemberState as usize;
        destroy_bhk_ragdoll_template_data(&mut state, &template_data_tables(), 0x1111, &hooks);
        // The second teardown of the first member is a reload:
        // after the second member's free reinstalls its data
        // pointer, the second free entry runs on the new data.
        assert_eq!(
            events(),
            vec![
                format!("member_free:{}:{}", member_a, data_a as usize),
                format!("member_free:{}:{}", member_b, data_b as usize),
                format!("member_free_again:{}:{}", member_a, replacement as usize),
                format!("base:{}", owner),
            ]
        );
        assert!(state.member_0x0c.data_0x04.is_null());
    }

    #[test]
    fn template_data_sentinel_name_skips_release() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = BhkRagdollTemplateDataState::new();
        state.name_value_0x08 = 0x2222 as *mut u8;
        let owner = &state as *const BhkRagdollTemplateDataState as usize;
        destroy_bhk_ragdoll_template_data(&mut state, &template_data_tables(), 0x2222, &template_data_hooks());
        assert_eq!(events(), vec![format!("base:{}", owner)]);
    }

    // --- Ragdoll template ---

    fn template_tables() -> BhkRagdollTemplateTableWords {
        BhkRagdollTemplateTableWords {
            own_vtable: BHK_RAGDOLL_TEMPLATE_TABLE_WORD,
            member_vtable: BHK_RAGDOLL_TEMPLATE_MEMBER_TABLE_WORD,
        }
    }

    fn template_hooks() -> BhkRagdollTemplateTeardownHooks {
        BhkRagdollTemplateTeardownHooks {
            element_clear: recording_element_clear,
            member_free: recording_member_free,
            base_destroy: recording_base,
        }
    }

    #[test]
    fn template_member_teardown_runs_clear_then_free_then_zeroes() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let data = fake_block(6);
        let mut state = BhkRagdollTemplateState::new();
        state.member_0x0c.data_0x04 = data;
        state.member_0x0c.size_0x08 = 5;
        state.member_0x0c.capacity_0x0c = 8;
        let owner = &state as *const BhkRagdollTemplateState as usize;
        let member = &state.member_0x0c as *const BhkArrayMemberState as usize;
        destroy_bhk_ragdoll_template(&mut state, &template_tables(), &template_hooks());
        assert_eq!(
            events(),
            vec![
                format!("element_clear:{}:{}:5", member, data as usize),
                format!("member_free:{}:{}", member, data as usize),
                format!("base:{}", owner),
            ]
        );
        assert!(state.member_0x0c.data_0x04.is_null());
        assert_eq!(state.member_0x0c.size_0x08, 0);
        assert_eq!(state.member_0x0c.capacity_0x0c, 0);
        assert_eq!(state.member_0x0c.vtable, BHK_RAGDOLL_TEMPLATE_MEMBER_TABLE_WORD);
    }

    #[test]
    fn template_null_data_skips_both_teardown_passes() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = BhkRagdollTemplateState::new();
        state.member_0x0c.size_0x08 = 3;
        state.member_0x0c.capacity_0x0c = 3;
        let owner = &state as *const BhkRagdollTemplateState as usize;
        destroy_bhk_ragdoll_template(&mut state, &template_tables(), &template_hooks());
        assert_eq!(events(), vec![format!("base:{}", owner)]);
        // The member table store between the passes still runs.
        assert_eq!(state.member_0x0c.vtable, BHK_RAGDOLL_TEMPLATE_MEMBER_TABLE_WORD);
        assert_eq!(state.member_0x0c.size_0x08, 3);
        assert_eq!(state.member_0x0c.capacity_0x0c, 3);
    }

    #[test]
    fn template_second_pass_is_dead_after_first_zeroes() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let data = fake_block(7);
        let mut state = BhkRagdollTemplateState::new();
        state.member_0x0c.data_0x04 = data;
        state.member_0x0c.size_0x08 = 1;
        destroy_bhk_ragdoll_template(&mut state, &template_tables(), &template_hooks());
        // Exactly one clear and one free: the second pass sees
        // the zeroed data pointer and does nothing.
        let clears = events().iter().filter(|e| e.starts_with("element_clear:")).count();
        let frees = events().iter().filter(|e| e.starts_with("member_free:")).count();
        assert_eq!(clears, 1);
        assert_eq!(frees, 1);
    }

    #[test]
    fn template_own_table_word_precedes_element_clear() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        fn observing_clear(member: *mut u8, _data: *mut u8, _size: u32) {
            // The owner sits one member offset before the
            // member field.
            let owner = unsafe {
                member.sub(std::mem::offset_of!(BhkRagdollTemplateState, member_0x0c))
            };
            let word = unsafe { *(owner as *const usize) };
            log(format!("clear_table:{:x}", word));
        }
        let hooks = BhkRagdollTemplateTeardownHooks {
            element_clear: observing_clear,
            member_free: recording_member_free,
            base_destroy: recording_base,
        };
        let data = fake_block(15);
        let mut state = BhkRagdollTemplateState::new();
        state.member_0x0c.data_0x04 = data;
        state.member_0x0c.size_0x08 = 1;
        destroy_bhk_ragdoll_template(&mut state, &template_tables(), &hooks);
        assert_eq!(
            events()[0],
            format!("clear_table:{:x}", BHK_RAGDOLL_TEMPLATE_TABLE_WORD)
        );
    }

    // --- Liquid action ---

    fn liquid_hooks() -> BhkLiquidActionTeardownHooks {
        BhkLiquidActionTeardownHooks {
            registry_find: recording_registry_find,
            registry_attach: recording_registry_attach,
            registry_remove: recording_registry_remove,
            list_head_destroy: recording_list_head_destroy,
            manager_free: recording_manager_free,
            shape_teardown: recording_shape_teardown,
            base_destroy: recording_base,
        }
    }

    #[test]
    fn liquid_null_name_skips_cascade_but_runs_teardown_counter_base() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        *REGISTRY_FOUND.lock().unwrap() = 0;
        let mut state = BhkLiquidActionState::new();
        let mut counter: u32 = 10;
        let owner = &state as *const BhkLiquidActionState as usize;
        destroy_bhk_liquid_action(&mut state, &mut counter, &liquid_hooks());
        assert_eq!(
            events(),
            vec![format!("shape_teardown:{}", owner), format!("base:{}", owner)]
        );
        assert_eq!(counter, 9);
        assert_eq!(state.vtable, BHK_LIQUID_ACTION_TABLE_WORD);
    }

    #[test]
    fn liquid_lookup_miss_stops_cascade() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        *REGISTRY_FOUND.lock().unwrap() = 0;
        let name = fake_block(8);
        let mut state = BhkLiquidActionState::new();
        state.name_ptr_0x10 = name;
        let mut counter: u32 = 1;
        let owner = &state as *const BhkLiquidActionState as usize;
        destroy_bhk_liquid_action(&mut state, &mut counter, &liquid_hooks());
        assert_eq!(
            events(),
            vec![
                format!("registry_find:{}", name as usize),
                format!("shape_teardown:{}", owner),
                format!("base:{}", owner),
            ]
        );
        assert_eq!(counter, 0);
    }

    #[test]
    fn liquid_nonzero_gate_words_stop_before_removal() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        // Found entry whose word at offset 4 is non-zero.
        let mut entry = vec![0u8; 64];
        entry[4..8].copy_from_slice(&1u32.to_ne_bytes());
        let found = entry.as_mut_ptr();
        *REGISTRY_FOUND.lock().unwrap() = found as usize;
        let name = fake_block(9);
        let mut state = BhkLiquidActionState::new();
        state.name_ptr_0x10 = name;
        let mut counter: u32 = 5;
        let owner = &state as *const BhkLiquidActionState as usize;
        destroy_bhk_liquid_action(&mut state, &mut counter, &liquid_hooks());
        assert_eq!(
            events(),
            vec![
                format!("registry_find:{}", name as usize),
                format!("registry_attach:{}:{}", found as usize, owner),
                format!("shape_teardown:{}", owner),
                format!("base:{}", owner),
            ]
        );
        assert_eq!(counter, 4);
    }

    #[test]
    fn liquid_nonzero_first_gate_word_stops_before_removal() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        // Found entry whose word at offset 0 is non-zero
        // while its word at offset 4 is zero.
        let mut entry = vec![0u8; 64];
        entry[0..4].copy_from_slice(&1u32.to_ne_bytes());
        let found = entry.as_mut_ptr();
        *REGISTRY_FOUND.lock().unwrap() = found as usize;
        let name = fake_block(10);
        let mut state = BhkLiquidActionState::new();
        state.name_ptr_0x10 = name;
        let mut counter: u32 = 7;
        let owner = &state as *const BhkLiquidActionState as usize;
        destroy_bhk_liquid_action(&mut state, &mut counter, &liquid_hooks());
        assert_eq!(
            events(),
            vec![
                format!("registry_find:{}", name as usize),
                format!("registry_attach:{}:{}", found as usize, owner),
                format!("shape_teardown:{}", owner),
                format!("base:{}", owner),
            ]
        );
        assert_eq!(counter, 6);
    }

    #[test]
    fn liquid_full_cascade_removes_destroys_and_frees() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let found = fake_block(0);
        *REGISTRY_FOUND.lock().unwrap() = found as usize;
        let name = fake_block(11);
        let mut state = BhkLiquidActionState::new();
        state.name_ptr_0x10 = name;
        let mut counter: u32 = 3;
        let owner = &state as *const BhkLiquidActionState as usize;
        destroy_bhk_liquid_action(&mut state, &mut counter, &liquid_hooks());
        assert_eq!(
            events(),
            vec![
                format!("registry_find:{}", name as usize),
                format!("registry_attach:{}:{}", found as usize, owner),
                format!("registry_remove:{}", name as usize),
                format!("list_head_destroy:{}", found as usize),
                format!("manager_free:{}", found as usize),
                format!("shape_teardown:{}", owner),
                format!("base:{}", owner),
            ]
        );
        assert_eq!(counter, 2);
    }

    #[test]
    fn liquid_counter_wraps_at_zero() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = BhkLiquidActionState::new();
        let mut counter: u32 = 0;
        destroy_bhk_liquid_action(&mut state, &mut counter, &liquid_hooks());
        assert_eq!(counter, u32::MAX);
    }
}
