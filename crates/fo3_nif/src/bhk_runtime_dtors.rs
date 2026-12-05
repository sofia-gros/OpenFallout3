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
