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
