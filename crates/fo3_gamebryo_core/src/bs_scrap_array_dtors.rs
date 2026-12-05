//! Scrap array destructor bodies.
//!
//! The scrap array container carries a sixteen-byte header: a vtable
//! word, a heap buffer pointer, a size and a capacity. Five
//! instantiations share one destructor shape, verified body by body:
//! the destructor first restores the object's own vtable word, then
//! runs an array-member teardown that hands a non-null buffer to the
//! release entry read from the eighth byte of the current table (the
//! entry receives the object and the buffer) and clears the header
//! fields in the order buffer, capacity, size. The destructor then
//! restores the base table word and runs the same teardown a second
//! time against the base table's release entry. The second teardown
//! is provably dead: the buffer word is reloaded only after the
//! first teardown's post-call zero stores have cleared it (and on
//! the null path it was already null), so the base table's release
//! entry can never run. The bodies still emit the full second
//! teardown, and this port keeps it in the same position.
//!
//! These bodies contain no reference-count release of any kind: no
//! interlocked decrement and no deleting call appears in any of the
//! five. The only release is the table-slot entry described above.

use std::ptr;

/// Signature of the array-member release entry read from the eighth
/// byte of a scrap array table. The entry receives the owner object
/// and the buffer being released.
pub type ScrapArrayReleaseFn = fn(*mut BsScrapArrayState, *mut u8);

/// State of a scrap array object. The extent is sixteen bytes: the
/// table word, the buffer pointer, the size and the capacity, in
/// storage order.
#[repr(C)]
pub struct BsScrapArrayState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Heap buffer pointer (offset 0x04); null when the array owns
    /// no buffer.
    pub buffer_0x04: *mut u8,
    /// Number of elements currently stored (offset 0x08).
    pub size_0x08: u32,
    /// Number of elements the buffer can hold (offset 0x0c).
    pub capacity_0x0c: u32,
}

impl BsScrapArrayState {
    /// An empty object: no table word, no buffer, zero size and
    /// capacity.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            buffer_0x04: ptr::null_mut(),
            size_0x08: 0,
            capacity_0x0c: 0,
        }
    }
}

/// The table words restored by a scrap array teardown.
pub struct BsScrapArrayTableWords {
    /// The object's own table word, restored at offset 0 before the
    /// first array-member teardown.
    pub own_vtable: usize,
    /// The base table word, restored at offset 0 between the two
    /// array-member teardowns.
    pub base_vtable: usize,
}

/// The caller-supplied release entries for a scrap array teardown,
/// one per table the body restores.
pub struct BsScrapArrayTeardownHooks {
    /// The release entry of the object's own table, run by the first
    /// teardown.
    pub own_release: ScrapArrayReleaseFn,
    /// The release entry of the base table, run by the second
    /// teardown.
    pub base_release: ScrapArrayReleaseFn,
}

/// One array-member teardown: when the buffer word is non-null, the
/// buffer is handed to the table's release entry (which receives the
/// object and the buffer), and the header fields are then cleared in
/// the order buffer, capacity, size. A null buffer writes nothing.
fn scrap_array_member_teardown(state: &mut BsScrapArrayState, release: ScrapArrayReleaseFn) {
    let buffer = state.buffer_0x04;
    if !buffer.is_null() {
        release(state as *mut BsScrapArrayState, buffer);
        state.buffer_0x04 = ptr::null_mut();
        state.capacity_0x0c = 0;
        state.size_0x08 = 0;
    }
}

/// The shared scrap array destructor body. The steps run in exactly
/// this order:
///
/// 1. The own table word is restored at offset 0.
/// 2. The first array-member teardown runs against the own table's
///    release entry.
/// 3. The base table word is restored at offset 0.
/// 4. The second array-member teardown runs against the base
///    table's release entry, on the buffer word reloaded after
///    step 2. That word is always null at this point (step 2's
///    zero stores follow its release call), so this step is dead;
///    it is kept because the original bodies emit it.
pub fn destroy_bs_scrap_array(
    state: &mut BsScrapArrayState,
    tables: &BsScrapArrayTableWords,
    hooks: &BsScrapArrayTeardownHooks,
) {
    state.vtable = tables.own_vtable;
    scrap_array_member_teardown(state, hooks.own_release);
    state.vtable = tables.base_vtable;
    scrap_array_member_teardown(state, hooks.base_release);
}

/// Own table word of the combat plan node pointer scrap array.
pub const BS_SCRAP_ARRAY_COMBAT_PLAN_NODE_OWN_VTABLE: usize = 0xe1ab6c;
/// Base table word of the combat plan node pointer scrap array.
pub const BS_SCRAP_ARRAY_COMBAT_PLAN_NODE_BASE_VTABLE: usize = 0xe1ab58;

/// Teardown for the scrap array of combat plan node pointers: the
/// shared body with this instantiation's own and base table words.
pub fn destroy_bs_scrap_array_combat_plan_node(
    state: &mut BsScrapArrayState,
    hooks: &BsScrapArrayTeardownHooks,
) {
    destroy_bs_scrap_array(
        state,
        &BsScrapArrayTableWords {
            own_vtable: BS_SCRAP_ARRAY_COMBAT_PLAN_NODE_OWN_VTABLE,
            base_vtable: BS_SCRAP_ARRAY_COMBAT_PLAN_NODE_BASE_VTABLE,
        },
        hooks,
    );
}

/// Own table word of the combat plan link pointer scrap array.
pub const BS_SCRAP_ARRAY_COMBAT_PLAN_LINK_OWN_VTABLE: usize = 0xe1ab94;
/// Base table word of the combat plan link pointer scrap array.
pub const BS_SCRAP_ARRAY_COMBAT_PLAN_LINK_BASE_VTABLE: usize = 0xe1ab80;

/// Teardown for the scrap array of combat plan link pointers: the
/// shared body with this instantiation's own and base table words.
pub fn destroy_bs_scrap_array_combat_plan_link(
    state: &mut BsScrapArrayState,
    hooks: &BsScrapArrayTeardownHooks,
) {
    destroy_bs_scrap_array(
        state,
        &BsScrapArrayTableWords {
            own_vtable: BS_SCRAP_ARRAY_COMBAT_PLAN_LINK_OWN_VTABLE,
            base_vtable: BS_SCRAP_ARRAY_COMBAT_PLAN_LINK_BASE_VTABLE,
        },
        hooks,
    );
}

/// Own table word of the A-star node scrap array.
pub const BS_SCRAP_ARRAY_A_STAR_NODE_OWN_VTABLE: usize = 0xe1aba8;
/// Base table word of the A-star node scrap array.
pub const BS_SCRAP_ARRAY_A_STAR_NODE_BASE_VTABLE: usize = 0xe1ab44;

/// Teardown for the scrap array of A-star nodes over combat plan
/// nodes and links: the shared body with this instantiation's own
/// and base table words.
pub fn destroy_bs_scrap_array_a_star_node(
    state: &mut BsScrapArrayState,
    hooks: &BsScrapArrayTeardownHooks,
) {
    destroy_bs_scrap_array(
        state,
        &BsScrapArrayTableWords {
            own_vtable: BS_SCRAP_ARRAY_A_STAR_NODE_OWN_VTABLE,
            base_vtable: BS_SCRAP_ARRAY_A_STAR_NODE_BASE_VTABLE,
        },
        hooks,
    );
}

/// Own table word of the nav mesh obstacle edge pointer scrap array.
pub const BS_SCRAP_ARRAY_NAV_MESH_OBSTACLE_EDGE_OWN_VTABLE: usize = 0xe01b08;
/// Base table word of the nav mesh obstacle edge pointer scrap
/// array.
pub const BS_SCRAP_ARRAY_NAV_MESH_OBSTACLE_EDGE_BASE_VTABLE: usize = 0xe01ad8;

/// Teardown for the scrap array of nav mesh obstacle edge pointers:
/// the shared body with this instantiation's own and base table
/// words.
pub fn destroy_bs_scrap_array_nav_mesh_obstacle_edge(
    state: &mut BsScrapArrayState,
    hooks: &BsScrapArrayTeardownHooks,
) {
    destroy_bs_scrap_array(
        state,
        &BsScrapArrayTableWords {
            own_vtable: BS_SCRAP_ARRAY_NAV_MESH_OBSTACLE_EDGE_OWN_VTABLE,
            base_vtable: BS_SCRAP_ARRAY_NAV_MESH_OBSTACLE_EDGE_BASE_VTABLE,
        },
        hooks,
    );
}

/// Own table word of the crossed triangle scrap array.
pub const BS_SCRAP_ARRAY_CROSSED_TRIANGLE_OWN_VTABLE: usize = 0xe02154;
/// Base table word of the crossed triangle scrap array.
pub const BS_SCRAP_ARRAY_CROSSED_TRIANGLE_BASE_VTABLE: usize = 0xe02100;

/// Teardown for the scrap array of crossed triangles: the shared
/// body with this instantiation's own and base table words.
pub fn destroy_bs_scrap_array_crossed_triangle(
    state: &mut BsScrapArrayState,
    hooks: &BsScrapArrayTeardownHooks,
) {
    destroy_bs_scrap_array(
        state,
        &BsScrapArrayTableWords {
            own_vtable: BS_SCRAP_ARRAY_CROSSED_TRIANGLE_OWN_VTABLE,
            base_vtable: BS_SCRAP_ARRAY_CROSSED_TRIANGLE_BASE_VTABLE,
        },
        hooks,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Mutex;

    static TEST_LOCK: Mutex<()> = Mutex::new(());
    static EVENTS: Mutex<Vec<String>> = Mutex::new(Vec::new());
    /// Buffer word the re-arming own-table release installs into the
    /// object, standing in for an external release entry that leaves
    /// a new buffer behind.
    static REARMED_BUFFER: AtomicUsize = AtomicUsize::new(0);

    fn reset_events() {
        EVENTS.lock().unwrap().clear();
        REARMED_BUFFER.store(0, Ordering::SeqCst);
    }

    fn events() -> Vec<String> {
        EVENTS.lock().unwrap().clone()
    }

    fn recording_own_release(owner: *mut BsScrapArrayState, buffer: *mut u8) {
        // The caller guarantees the owner is a live scrap array
        // state; the table word visible at call time is recorded.
        let vtable = unsafe { (*owner).vtable };
        EVENTS
            .lock()
            .unwrap()
            .push(format!("own_release:{:x}:{}", vtable, buffer as usize));
    }

    fn recording_base_release(owner: *mut BsScrapArrayState, buffer: *mut u8) {
        let vtable = unsafe { (*owner).vtable };
        EVENTS
            .lock()
            .unwrap()
            .push(format!("base_release:{:x}:{}", vtable, buffer as usize));
    }

    fn rearming_own_release(owner: *mut BsScrapArrayState, buffer: *mut u8) {
        recording_own_release(owner, buffer);
        let rearmed = REARMED_BUFFER.load(Ordering::SeqCst);
        // The caller guarantees the owner is a live scrap array
        // state whose buffer word this entry rewrites.
        unsafe {
            (*owner).buffer_0x04 = rearmed as *mut u8;
        }
    }

    fn hooks() -> BsScrapArrayTeardownHooks {
        BsScrapArrayTeardownHooks {
            own_release: recording_own_release,
            base_release: recording_base_release,
        }
    }

    type DestroyFn = fn(&mut BsScrapArrayState, &BsScrapArrayTeardownHooks);

    /// A non-null buffer is released once, through the own table's
    /// entry, while the own table word is stored; afterwards the
    /// buffer, capacity and size words are all zero and the base
    /// table word is stored. The base entry never runs.
    fn check_non_null_buffer(destroy: DestroyFn, own_vtable: usize, base_vtable: usize) {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut buffer_block = 0_u32;
        let mut state = BsScrapArrayState::new();
        state.vtable = 0xdead;
        state.buffer_0x04 = &mut buffer_block as *mut u32 as *mut u8;
        state.size_0x08 = 7;
        state.capacity_0x0c = 9;
        let buffer = state.buffer_0x04;
        destroy(&mut state, &hooks());
        assert_eq!(
            events(),
            vec![format!("own_release:{:x}:{}", own_vtable, buffer as usize)]
        );
        assert_eq!(state.vtable, base_vtable);
        assert!(state.buffer_0x04.is_null());
        assert_eq!(state.size_0x08, 0);
        assert_eq!(state.capacity_0x0c, 0);
    }

    /// A null buffer runs no release at all; the size and capacity
    /// words keep their values (the zero stores sit inside the
    /// non-null branch) and the base table word is stored.
    fn check_null_buffer(destroy: DestroyFn, base_vtable: usize) {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = BsScrapArrayState::new();
        state.vtable = 0xdead;
        state.size_0x08 = 7;
        state.capacity_0x0c = 9;
        destroy(&mut state, &hooks());
        assert!(events().is_empty());
        assert_eq!(state.vtable, base_vtable);
        assert!(state.buffer_0x04.is_null());
        assert_eq!(state.size_0x08, 7);
        assert_eq!(state.capacity_0x0c, 9);
    }

    /// When the own table's release writes a new buffer word into
    /// the object, the zero stores that follow the release call
    /// clobber it, so the reloaded word is null and the second
    /// teardown stays dead: the base table's entry never runs. This
    /// pins the store-after-call order of the first teardown.
    fn check_rearmed_buffer(destroy: DestroyFn, own_vtable: usize, base_vtable: usize) {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut buffer_block = 0_u32;
        let mut rearmed_block = 0_u32;
        let rearmed = &mut rearmed_block as *mut u32 as *mut u8;
        REARMED_BUFFER.store(rearmed as usize, Ordering::SeqCst);
        let mut state = BsScrapArrayState::new();
        state.vtable = 0xdead;
        state.buffer_0x04 = &mut buffer_block as *mut u32 as *mut u8;
        state.size_0x08 = 7;
        state.capacity_0x0c = 9;
        let buffer = state.buffer_0x04;
        destroy(
            &mut state,
            &BsScrapArrayTeardownHooks {
                own_release: rearming_own_release,
                base_release: recording_base_release,
            },
        );
        assert_eq!(
            events(),
            vec![format!("own_release:{:x}:{}", own_vtable, buffer as usize)]
        );
        assert_eq!(state.vtable, base_vtable);
        assert!(state.buffer_0x04.is_null());
        assert_eq!(state.size_0x08, 0);
        assert_eq!(state.capacity_0x0c, 0);
    }

    #[test]
    fn combat_plan_node_non_null_buffer() {
        check_non_null_buffer(
            destroy_bs_scrap_array_combat_plan_node,
            BS_SCRAP_ARRAY_COMBAT_PLAN_NODE_OWN_VTABLE,
            BS_SCRAP_ARRAY_COMBAT_PLAN_NODE_BASE_VTABLE,
        );
    }

    #[test]
    fn combat_plan_node_null_buffer() {
        check_null_buffer(
            destroy_bs_scrap_array_combat_plan_node,
            BS_SCRAP_ARRAY_COMBAT_PLAN_NODE_BASE_VTABLE,
        );
    }

    #[test]
    fn combat_plan_node_rearmed_buffer() {
        check_rearmed_buffer(
            destroy_bs_scrap_array_combat_plan_node,
            BS_SCRAP_ARRAY_COMBAT_PLAN_NODE_OWN_VTABLE,
            BS_SCRAP_ARRAY_COMBAT_PLAN_NODE_BASE_VTABLE,
        );
    }

    #[test]
    fn combat_plan_link_non_null_buffer() {
        check_non_null_buffer(
            destroy_bs_scrap_array_combat_plan_link,
            BS_SCRAP_ARRAY_COMBAT_PLAN_LINK_OWN_VTABLE,
            BS_SCRAP_ARRAY_COMBAT_PLAN_LINK_BASE_VTABLE,
        );
    }

    #[test]
    fn combat_plan_link_null_buffer() {
        check_null_buffer(
            destroy_bs_scrap_array_combat_plan_link,
            BS_SCRAP_ARRAY_COMBAT_PLAN_LINK_BASE_VTABLE,
        );
    }

    #[test]
    fn combat_plan_link_rearmed_buffer() {
        check_rearmed_buffer(
            destroy_bs_scrap_array_combat_plan_link,
            BS_SCRAP_ARRAY_COMBAT_PLAN_LINK_OWN_VTABLE,
            BS_SCRAP_ARRAY_COMBAT_PLAN_LINK_BASE_VTABLE,
        );
    }

    #[test]
    fn a_star_node_non_null_buffer() {
        check_non_null_buffer(
            destroy_bs_scrap_array_a_star_node,
            BS_SCRAP_ARRAY_A_STAR_NODE_OWN_VTABLE,
            BS_SCRAP_ARRAY_A_STAR_NODE_BASE_VTABLE,
        );
    }

    #[test]
    fn a_star_node_null_buffer() {
        check_null_buffer(
            destroy_bs_scrap_array_a_star_node,
            BS_SCRAP_ARRAY_A_STAR_NODE_BASE_VTABLE,
        );
    }

    #[test]
    fn a_star_node_rearmed_buffer() {
        check_rearmed_buffer(
            destroy_bs_scrap_array_a_star_node,
            BS_SCRAP_ARRAY_A_STAR_NODE_OWN_VTABLE,
            BS_SCRAP_ARRAY_A_STAR_NODE_BASE_VTABLE,
        );
    }

    #[test]
    fn nav_mesh_obstacle_edge_non_null_buffer() {
        check_non_null_buffer(
            destroy_bs_scrap_array_nav_mesh_obstacle_edge,
            BS_SCRAP_ARRAY_NAV_MESH_OBSTACLE_EDGE_OWN_VTABLE,
            BS_SCRAP_ARRAY_NAV_MESH_OBSTACLE_EDGE_BASE_VTABLE,
        );
    }

    #[test]
    fn nav_mesh_obstacle_edge_null_buffer() {
        check_null_buffer(
            destroy_bs_scrap_array_nav_mesh_obstacle_edge,
            BS_SCRAP_ARRAY_NAV_MESH_OBSTACLE_EDGE_BASE_VTABLE,
        );
    }

    #[test]
    fn nav_mesh_obstacle_edge_rearmed_buffer() {
        check_rearmed_buffer(
            destroy_bs_scrap_array_nav_mesh_obstacle_edge,
            BS_SCRAP_ARRAY_NAV_MESH_OBSTACLE_EDGE_OWN_VTABLE,
            BS_SCRAP_ARRAY_NAV_MESH_OBSTACLE_EDGE_BASE_VTABLE,
        );
    }

    #[test]
    fn crossed_triangle_non_null_buffer() {
        check_non_null_buffer(
            destroy_bs_scrap_array_crossed_triangle,
            BS_SCRAP_ARRAY_CROSSED_TRIANGLE_OWN_VTABLE,
            BS_SCRAP_ARRAY_CROSSED_TRIANGLE_BASE_VTABLE,
        );
    }

    #[test]
    fn crossed_triangle_null_buffer() {
        check_null_buffer(
            destroy_bs_scrap_array_crossed_triangle,
            BS_SCRAP_ARRAY_CROSSED_TRIANGLE_BASE_VTABLE,
        );
    }

    #[test]
    fn crossed_triangle_rearmed_buffer() {
        check_rearmed_buffer(
            destroy_bs_scrap_array_crossed_triangle,
            BS_SCRAP_ARRAY_CROSSED_TRIANGLE_OWN_VTABLE,
            BS_SCRAP_ARRAY_CROSSED_TRIANGLE_BASE_VTABLE,
        );
    }
}
