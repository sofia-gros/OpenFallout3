//! Ni map destructor core.
//!
//! Six destructor bodies of the Ni hash map family are modelled
//! here. All six share one layout: a table word at offset 0, the
//! hash size word at offset 0x04 and the bucket array pointer at
//! offset 0x08. The string template maps add the owns-keys byte
//! at offset 0x10. A bucket holds the head of a node chain; each
//! node stores its next pointer at offset 0 and the key pointer
//! at offset 0x04.
//!
//! The four string template map bodies walk the chains first,
//! but only when the owns-keys byte is non-zero: for each bucket
//! index below the hash size, the chain is followed from its
//! head, and only each node's key pointer is released through
//! the plain free entry — the nodes themselves are left for the
//! base teardown that follows the walk. The two plain map
//! bodies have no inline walk at all: the walk lives inside the
//! shared base teardown entry they call.
//!
//! The unsigned-short string map body then stores the pointer
//! map table word and runs the shared base teardown, stores the
//! base table word and runs the shared base teardown a second
//! time, and finally releases the bucket array through the
//! plain free entry. The two plain map bodies have the same
//! two-call shape (own table, then base table) and the same
//! final bucket array release. The three remaining string map
//! bodies instead tail-run their own instantiation's pointer
//! map base destructor right after the walk, with no table word
//! stored in between and no bucket array release of their own.

use std::ptr;

/// Signature of the plain heap free entry used for the key
/// pointers and the bucket array. The entry receives the block
/// pointer; its own handling governs what a null value does.
pub type NiFreeFn = fn(*mut u8);

/// Signature of the shared Ni map base teardown entry. It
/// receives the owner object, with the table word the caller
/// just stored still in place at offset 0.
pub type NiTMapBaseTeardownFn = fn(*mut u8);

/// Signature of the pointer map base destructor a string
/// template map body tail-runs. It receives the owner object.
pub type NiTPointerMapBaseDestroyFn = fn(*mut u8);

/// One node of a map bucket chain. The next pointer is stored
/// at offset 0 and the key pointer at offset 0x04.
#[repr(C)]
pub struct NiMapChainNode {
    /// Next node in the chain (offset 0); null at the tail.
    pub next_0x00: *mut NiMapChainNode,
    /// Key pointer (offset 0x04). In the string template maps
    /// this is the owned key block the walk releases.
    pub key_0x04: *mut u8,
}

/// State of a plain Ni map object. The destructor touches
/// only the table word besides reading the two members named
/// here.
#[repr(C)]
pub struct NiTMapState {
    /// Table word (offset 0).
    pub vtable: usize,
    /// Hash size word (offset 0x04). Never read by these two
    /// bodies; the walk lives inside the base teardown entry.
    pub hash_size_0x04: u32,
    /// Bucket array pointer (offset 0x08), released through
    /// the plain free entry as the body's last step. The slot
    /// is never written.
    pub buckets_0x08: *mut *mut NiMapChainNode,
}

impl NiTMapState {
    /// An empty map: no table word, zero hash size and a null
    /// bucket array.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            hash_size_0x04: 0,
            buckets_0x08: ptr::null_mut(),
        }
    }
}

/// State of a string template map object. The object's extent
/// is at least 0x14 bytes.
#[repr(C)]
pub struct NiTStringTemplateMapState {
    /// Table word (offset 0).
    pub vtable: usize,
    /// Hash size word (offset 0x04): the bucket count the
    /// chain walk iterates over.
    pub hash_size_0x04: u32,
    /// Bucket array pointer (offset 0x08): an array of chain
    /// head pointers, one per bucket.
    pub buckets_0x08: *mut *mut NiMapChainNode,
    /// Bytes before the owns-keys byte (offsets 0x0c..0x10);
    /// the destructor never touches them.
    pub reserved_0x0c: [u8; 4],
    /// Owns-keys byte (offset 0x10). The chain walk runs only
    /// when this byte is non-zero.
    pub copy_flag_0x10: u8,
    /// Bytes after the owns-keys byte (offsets 0x11..0x14);
    /// the destructor never touches them.
    pub reserved_0x11: [u8; 3],
}

impl NiTStringTemplateMapState {
    /// An empty map: no table word, zero hash size, a null
    /// bucket array and a clear owns-keys byte.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            hash_size_0x04: 0,
            buckets_0x08: ptr::null_mut(),
            reserved_0x0c: [0; 4],
            copy_flag_0x10: 0,
            reserved_0x11: [0; 3],
        }
    }
}

/// The string map chain walk shared by the four string
/// template map bodies. When the owns-keys byte is clear,
/// nothing happens. Otherwise, for each bucket index below
/// the hash size, the bucket's chain is followed from its
/// head: the next pointer is saved first, then the node's key
/// pointer is released through the plain free entry. The
/// nodes themselves are never released here.
fn free_string_map_keys(state: &NiTStringTemplateMapState, ni_free: NiFreeFn) {
    if state.copy_flag_0x10 == 0 {
        return;
    }
    let mut index: u32 = 0;
    while index < state.hash_size_0x04 {
        // The caller guarantees the bucket array holds at
        // least the counted number of chain head pointers.
        let mut node = unsafe { *state.buckets_0x08.add(index as usize) };
        while !node.is_null() {
            let saved_next = unsafe { (*node).next_0x00 };
            let key = unsafe { (*node).key_0x04 };
            ni_free(key);
            node = saved_next;
        }
        index += 1;
    }
}

/// The table words restored by the unsigned-short string
/// template map teardown.
pub struct NiTStringTemplateMapU16TableWords {
    /// The object's own table word, restored at offset 0
    /// before the chain walk.
    pub own_vtable: usize,
    /// The pointer map table word, stored at offset 0 before
    /// the first base teardown call.
    pub pointer_map_vtable: usize,
    /// The base table word, stored at offset 0 before the
    /// second base teardown call.
    pub base_vtable: usize,
}

/// The caller-supplied hooks for the unsigned-short string
/// template map teardown.
pub struct NiTStringTemplateMapU16Hooks {
    /// The shared Ni map base teardown entry, run twice: once
    /// with the pointer map table word in place and once with
    /// the base table word in place.
    pub base_teardown: NiTMapBaseTeardownFn,
}

/// Own class table word of the unsigned-short string template
/// map class.
pub const NI_TSTRING_TEMPLATE_MAP_U16_TABLE_WORD: usize = 0xe21184;

/// Pointer map table word of the unsigned-short string
/// template map class, stored before the first base teardown
/// call.
pub const NI_TSTRING_TEMPLATE_MAP_U16_POINTER_MAP_TABLE_WORD: usize = 0xe21164;

/// Base table word of the unsigned-short string template map
/// class, stored before the second base teardown call.
pub const NI_TSTRING_TEMPLATE_MAP_U16_BASE_TABLE_WORD: usize = 0xe21144;

/// Extent of the unsigned-short string template map class:
/// the size its scalar deleting wrapper proves.
pub const NI_TSTRING_TEMPLATE_MAP_U16_EXTENT: u32 = 0x14;

/// Teardown for the unsigned-short string template map. The
/// steps run in exactly this order:
///
/// 1. The own table word is restored at offset 0.
/// 2. The string map chain walk runs (see the module docs):
///    only when the owns-keys byte at offset 0x10 is non-zero,
///    each node's key pointer is released through the plain
///    free entry; the nodes are left in place.
/// 3. The pointer map table word is stored at offset 0 and
///    the shared base teardown entry runs on the object.
/// 4. The base table word is stored at offset 0 and the
///    shared base teardown entry runs on the object again.
/// 5. The bucket array at offset 0x08 is released through the
///    plain free entry, unconditionally. Its slot is never
///    written.
pub fn destroy_ni_tstring_template_map_u16(
    state: &mut NiTStringTemplateMapState,
    tables: &NiTStringTemplateMapU16TableWords,
    hooks: &NiTStringTemplateMapU16Hooks,
    ni_free: NiFreeFn,
) {
    state.vtable = tables.own_vtable;
    free_string_map_keys(state, ni_free);
    let owner = state as *mut NiTStringTemplateMapState as *mut u8;
    state.vtable = tables.pointer_map_vtable;
    (hooks.base_teardown)(owner);
    state.vtable = tables.base_vtable;
    (hooks.base_teardown)(owner);
    ni_free(state.buckets_0x08 as *mut u8);
}

/// The table words restored by a plain map teardown.
pub struct NiTMapTableWords {
    /// The object's own table word, restored at offset 0
    /// before the first base teardown call.
    pub own_vtable: usize,
    /// The base table word, stored at offset 0 before the
    /// second base teardown call.
    pub base_vtable: usize,
}

/// The caller-supplied hooks for a plain map teardown.
pub struct NiTMapTeardownHooks {
    /// The shared Ni map base teardown entry, run twice: once
    /// with the own table word in place and once with the
    /// base table word in place.
    pub base_teardown: NiTMapBaseTeardownFn,
}

/// The shared body of the two plain map teardowns. The steps
/// run in exactly this order:
///
/// 1. The own table word is restored at offset 0.
/// 2. The shared base teardown entry runs on the object,
///    with the own table word still in place.
/// 3. The base table word is stored at offset 0 and the
///    shared base teardown entry runs on the object again.
/// 4. The bucket array at offset 0x08 is released through the
///    plain free entry, unconditionally. Its slot is never
///    written.
///
/// There is no inline bucket walk in this body; the walk
/// lives inside the base teardown entry.
fn destroy_ni_tmap_with_base_twice(
    state: &mut NiTMapState,
    tables: &NiTMapTableWords,
    hooks: &NiTMapTeardownHooks,
    ni_free: NiFreeFn,
) {
    state.vtable = tables.own_vtable;
    let owner = state as *mut NiTMapState as *mut u8;
    (hooks.base_teardown)(owner);
    state.vtable = tables.base_vtable;
    (hooks.base_teardown)(owner);
    ni_free(state.buckets_0x08 as *mut u8);
}

/// Own class table word of the map from unsigned keys to
/// setting pointers.
pub const NI_TMAP_SETTING_TABLE_WORD: usize = 0xdb397c;

/// Base table word of the map from unsigned keys to setting
/// pointers.
pub const NI_TMAP_SETTING_BASE_TABLE_WORD: usize = 0xdb395c;

/// Teardown for the map from unsigned keys to setting
/// pointers: the shared plain map body (see
/// `destroy_ni_tmap_with_base_twice`) with this class's table
/// words. The shared base teardown entry runs twice, once
/// per table word, and the bucket array is released last.
pub fn destroy_ni_tmap_setting(
    state: &mut NiTMapState,
    tables: &NiTMapTableWords,
    hooks: &NiTMapTeardownHooks,
    ni_free: NiFreeFn,
) {
    destroy_ni_tmap_with_base_twice(state, tables, hooks, ni_free);
}

/// Own class table word of the map from unsigned keys to
/// file pointers.
pub const NI_TMAP_TES_FILE_TABLE_WORD: usize = 0xdbacc0;

/// Base table word of the map from unsigned keys to file
/// pointers.
pub const NI_TMAP_TES_FILE_BASE_TABLE_WORD: usize = 0xdbab5c;

/// Teardown for the map from unsigned keys to file pointers:
/// the shared plain map body (see
/// `destroy_ni_tmap_with_base_twice`) with this class's table
/// words. The shared base teardown entry runs twice, once
/// per table word, and the bucket array is released last.
pub fn destroy_ni_tmap_tes_file(
    state: &mut NiTMapState,
    tables: &NiTMapTableWords,
    hooks: &NiTMapTeardownHooks,
    ni_free: NiFreeFn,
) {
    destroy_ni_tmap_with_base_twice(state, tables, hooks, ni_free);
}

/// The table word restored by a string template map teardown
/// whose base destructor tail-runs.
pub struct NiTStringTemplateMapTableWords {
    /// The object's own table word, restored at offset 0
    /// before the chain walk.
    pub own_vtable: usize,
}

/// The caller-supplied hooks for a string template map
/// teardown whose base destructor tail-runs.
pub struct NiTStringTemplateMapHooks {
    /// This instantiation's pointer map base destructor,
    /// tail-run after the chain walk. It receives the owner
    /// object.
    pub base_destroy: NiTPointerMapBaseDestroyFn,
}

/// The shared body of the three string template map
/// teardowns whose base destructor tail-runs. The steps run
/// in exactly this order:
///
/// 1. The own table word is restored at offset 0.
/// 2. The string map chain walk runs (see the module docs):
///    only when the owns-keys byte at offset 0x10 is non-zero,
///    each node's key pointer is released through the plain
///    free entry; the nodes are left in place.
/// 3. The pointer map base destructor tail-runs on the
///    object. No further table word is stored and the bucket
///    array is not released by this body.
fn destroy_ni_tstring_template_map_with_base(
    state: &mut NiTStringTemplateMapState,
    tables: &NiTStringTemplateMapTableWords,
    hooks: &NiTStringTemplateMapHooks,
    ni_free: NiFreeFn,
) {
    state.vtable = tables.own_vtable;
    free_string_map_keys(state, ni_free);
    let owner = state as *mut NiTStringTemplateMapState as *mut u8;
    (hooks.base_destroy)(owner);
}

/// Own class table word of the string template map over the
/// signed-int pointer map.
pub const NI_TSTRING_TEMPLATE_MAP_I32_TABLE_WORD: usize = 0xea96ec;

/// Teardown for the string template map over the signed-int
/// pointer map: the shared tail-base body (see
/// `destroy_ni_tstring_template_map_with_base`) with this
/// class's table word.
pub fn destroy_ni_tstring_template_map_i32(
    state: &mut NiTStringTemplateMapState,
    tables: &NiTStringTemplateMapTableWords,
    hooks: &NiTStringTemplateMapHooks,
    ni_free: NiFreeFn,
) {
    destroy_ni_tstring_template_map_with_base(state, tables, hooks, ni_free);
}

/// Own class table word of the string template map over the
/// XML storage pointer map.
pub const NI_TSTRING_TEMPLATE_MAP_XML_STORAGE_TABLE_WORD: usize = 0xeaa8b8;

/// Teardown for the string template map over the XML storage
/// pointer map: the shared tail-base body (see
/// `destroy_ni_tstring_template_map_with_base`) with this
/// class's table word.
pub fn destroy_ni_tstring_template_map_xml_storage(
    state: &mut NiTStringTemplateMapState,
    tables: &NiTStringTemplateMapTableWords,
    hooks: &NiTStringTemplateMapHooks,
    ni_free: NiFreeFn,
) {
    destroy_ni_tstring_template_map_with_base(state, tables, hooks, ni_free);
}

/// Own class table word of the string template map over the
/// tile build storage pointer map.
pub const NI_TSTRING_TEMPLATE_MAP_TILE_BUILD_STORAGE_TABLE_WORD: usize = 0xeaa8f8;

/// Teardown for the string template map over the tile build
/// storage pointer map: the shared tail-base body (see
/// `destroy_ni_tstring_template_map_with_base`) with this
/// class's table word.
pub fn destroy_ni_tstring_template_map_tile_build_storage(
    state: &mut NiTStringTemplateMapState,
    tables: &NiTStringTemplateMapTableWords,
    hooks: &NiTStringTemplateMapHooks,
    ni_free: NiFreeFn,
) {
    destroy_ni_tstring_template_map_with_base(state, tables, hooks, ni_free);
}

#[cfg(test)]
mod ni_map_dtor_tests {
    use super::*;
    use std::sync::Mutex;

    /// Ordered event log shared by the recording entries.
    static EVENTS: Mutex<Vec<String>> = Mutex::new(Vec::new());
    /// Serialises these tests, which share the recording
    /// entries.
    static TEST_LOCK: Mutex<()> = Mutex::new(());

    fn reset_events() {
        EVENTS.lock().unwrap().clear();
    }

    fn events() -> Vec<String> {
        EVENTS.lock().unwrap().clone()
    }

    /// The recording plain free entry: logs the block pointer.
    fn recording_ni_free(block: *mut u8) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("free:{}", block as usize));
    }

    /// The recording base entry: logs the owner pointer and
    /// the table word currently stored at its offset 0, so a
    /// test can pin which table word each call observed.
    fn recording_base(owner: *mut u8) {
        let table = unsafe { *(owner as *const usize) };
        EVENTS
            .lock()
            .unwrap()
            .push(format!("base:{}:table={:x}", owner as usize, table));
    }

    /// Builds one chain node holding the given key pointer and
    /// next pointer. The node is leaked; the tests never free
    /// nodes, exactly as the bodies leave them in place.
    fn make_node(key: usize, next: *mut NiMapChainNode) -> *mut NiMapChainNode {
        Box::leak(Box::new(NiMapChainNode {
            next_0x00: next,
            key_0x04: key as *mut u8,
        }))
    }

    /// Builds a bucket array from the given chain heads and
    /// returns its pointer. The array is leaked.
    fn make_buckets(heads: &[*mut NiMapChainNode]) -> *mut *mut NiMapChainNode {
        let mut buckets: Vec<*mut NiMapChainNode> = heads.to_vec();
        let buckets_ptr = buckets.as_mut_ptr();
        std::mem::forget(buckets);
        buckets_ptr
    }

    fn u16_tables() -> NiTStringTemplateMapU16TableWords {
        NiTStringTemplateMapU16TableWords {
            own_vtable: NI_TSTRING_TEMPLATE_MAP_U16_TABLE_WORD,
            pointer_map_vtable: NI_TSTRING_TEMPLATE_MAP_U16_POINTER_MAP_TABLE_WORD,
            base_vtable: NI_TSTRING_TEMPLATE_MAP_U16_BASE_TABLE_WORD,
        }
    }

    fn u16_hooks() -> NiTStringTemplateMapU16Hooks {
        NiTStringTemplateMapU16Hooks {
            base_teardown: recording_base,
        }
    }

    fn plain_hooks() -> NiTMapTeardownHooks {
        NiTMapTeardownHooks {
            base_teardown: recording_base,
        }
    }

    fn string_hooks() -> NiTStringTemplateMapHooks {
        NiTStringTemplateMapHooks {
            base_destroy: recording_base,
        }
    }

    #[test]
    fn u16_full_walk_frees_keys_in_chain_order_then_two_base_calls() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let key_a = 0x8100_usize;
        let key_b = 0x8110_usize;
        let key_c = 0x8120_usize;
        let node_b = make_node(key_b, ptr::null_mut());
        let node_a = make_node(key_a, node_b);
        let node_c = make_node(key_c, ptr::null_mut());
        let buckets = make_buckets(&[node_a, ptr::null_mut(), node_c]);
        let mut state = NiTStringTemplateMapState::new();
        state.hash_size_0x04 = 3;
        state.buckets_0x08 = buckets;
        state.copy_flag_0x10 = 1;
        let owner = &state as *const NiTStringTemplateMapState as usize;
        destroy_ni_tstring_template_map_u16(
            &mut state,
            &u16_tables(),
            &u16_hooks(),
            recording_ni_free,
        );
        assert_eq!(
            events(),
            vec![
                format!("free:{}", key_a),
                format!("free:{}", key_b),
                format!("free:{}", key_c),
                format!(
                    "base:{}:table={:x}",
                    owner, NI_TSTRING_TEMPLATE_MAP_U16_POINTER_MAP_TABLE_WORD
                ),
                format!(
                    "base:{}:table={:x}",
                    owner, NI_TSTRING_TEMPLATE_MAP_U16_BASE_TABLE_WORD
                ),
                format!("free:{}", buckets as usize),
            ]
        );
        // The nodes themselves are never freed by the walk.
        assert_eq!(unsafe { (*node_a).key_0x04 } as usize, key_a);
        assert_eq!(state.vtable, NI_TSTRING_TEMPLATE_MAP_U16_BASE_TABLE_WORD);
        assert_eq!(state.buckets_0x08, buckets);
    }

    #[test]
    fn u16_clear_copy_flag_skips_walk_but_still_runs_base_calls() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let node = make_node(0x8130, ptr::null_mut());
        let buckets = make_buckets(&[node]);
        let mut state = NiTStringTemplateMapState::new();
        state.hash_size_0x04 = 1;
        state.buckets_0x08 = buckets;
        state.copy_flag_0x10 = 0;
        let owner = &state as *const NiTStringTemplateMapState as usize;
        destroy_ni_tstring_template_map_u16(
            &mut state,
            &u16_tables(),
            &u16_hooks(),
            recording_ni_free,
        );
        assert_eq!(
            events(),
            vec![
                format!(
                    "base:{}:table={:x}",
                    owner, NI_TSTRING_TEMPLATE_MAP_U16_POINTER_MAP_TABLE_WORD
                ),
                format!(
                    "base:{}:table={:x}",
                    owner, NI_TSTRING_TEMPLATE_MAP_U16_BASE_TABLE_WORD
                ),
                format!("free:{}", buckets as usize),
            ]
        );
        assert_eq!(state.vtable, NI_TSTRING_TEMPLATE_MAP_U16_BASE_TABLE_WORD);
    }

    #[test]
    fn u16_zero_hash_size_walks_nothing() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let buckets = make_buckets(&[]);
        let mut state = NiTStringTemplateMapState::new();
        state.hash_size_0x04 = 0;
        state.buckets_0x08 = buckets;
        state.copy_flag_0x10 = 1;
        destroy_ni_tstring_template_map_u16(
            &mut state,
            &u16_tables(),
            &u16_hooks(),
            recording_ni_free,
        );
        // No key is freed; the only free is the bucket array.
        assert_eq!(
            events()
                .iter()
                .filter(|event| event.starts_with("free:"))
                .count(),
            1
        );
        assert_eq!(
            events()
                .iter()
                .filter(|event| event.starts_with("base:"))
                .count(),
            2
        );
    }

    #[test]
    fn u16_null_buckets_still_frees_bucket_slot_value() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = NiTStringTemplateMapState::new();
        state.hash_size_0x04 = 0;
        state.copy_flag_0x10 = 1;
        destroy_ni_tstring_template_map_u16(
            &mut state,
            &u16_tables(),
            &u16_hooks(),
            recording_ni_free,
        );
        assert!(events().contains(&"free:0".to_string()));
        assert_eq!(state.vtable, NI_TSTRING_TEMPLATE_MAP_U16_BASE_TABLE_WORD);
    }

    #[test]
    fn setting_map_calls_base_twice_with_own_then_base_table() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let buckets = make_buckets(&[ptr::null_mut()]);
        let mut state = NiTMapState::new();
        state.hash_size_0x04 = 1;
        state.buckets_0x08 = buckets;
        let owner = &state as *const NiTMapState as usize;
        destroy_ni_tmap_setting(
            &mut state,
            &NiTMapTableWords {
                own_vtable: NI_TMAP_SETTING_TABLE_WORD,
                base_vtable: NI_TMAP_SETTING_BASE_TABLE_WORD,
            },
            &plain_hooks(),
            recording_ni_free,
        );
        assert_eq!(
            events(),
            vec![
                format!(
                    "base:{}:table={:x}",
                    owner, NI_TMAP_SETTING_TABLE_WORD
                ),
                format!(
                    "base:{}:table={:x}",
                    owner, NI_TMAP_SETTING_BASE_TABLE_WORD
                ),
                format!("free:{}", buckets as usize),
            ]
        );
        assert_eq!(state.vtable, NI_TMAP_SETTING_BASE_TABLE_WORD);
    }

    #[test]
    fn setting_map_has_no_inline_walk_over_live_chains() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        // A live chain is present; the plain map body must not
        // free any key itself — the walk lives in the base
        // teardown entry.
        let node = make_node(0x8200, ptr::null_mut());
        let buckets = make_buckets(&[node]);
        let mut state = NiTMapState::new();
        state.hash_size_0x04 = 1;
        state.buckets_0x08 = buckets;
        destroy_ni_tmap_setting(
            &mut state,
            &NiTMapTableWords {
                own_vtable: NI_TMAP_SETTING_TABLE_WORD,
                base_vtable: NI_TMAP_SETTING_BASE_TABLE_WORD,
            },
            &plain_hooks(),
            recording_ni_free,
        );
        assert!(!events().contains(&format!("free:{}", 0x8200_usize)));
        assert_eq!(
            events()
                .iter()
                .filter(|event| event.starts_with("free:"))
                .count(),
            1
        );
    }

    #[test]
    fn setting_map_null_buckets_frees_null_after_base_calls() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = NiTMapState::new();
        destroy_ni_tmap_setting(
            &mut state,
            &NiTMapTableWords {
                own_vtable: NI_TMAP_SETTING_TABLE_WORD,
                base_vtable: NI_TMAP_SETTING_BASE_TABLE_WORD,
            },
            &plain_hooks(),
            recording_ni_free,
        );
        assert_eq!(events().len(), 3);
        assert_eq!(events()[2], "free:0");
    }

    #[test]
    fn setting_map_own_table_is_in_place_for_first_base_call() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = NiTMapState::new();
        state.vtable = 0x9999;
        destroy_ni_tmap_setting(
            &mut state,
            &NiTMapTableWords {
                own_vtable: NI_TMAP_SETTING_TABLE_WORD,
                base_vtable: NI_TMAP_SETTING_BASE_TABLE_WORD,
            },
            &plain_hooks(),
            recording_ni_free,
        );
        // The first base call observes the own table word, not
        // the value the object carried on entry.
        assert!(events()[0].ends_with(&format!("{:x}", NI_TMAP_SETTING_TABLE_WORD)));
    }

    #[test]
    fn tes_file_map_calls_base_twice_with_own_then_base_table() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let buckets = make_buckets(&[ptr::null_mut()]);
        let mut state = NiTMapState::new();
        state.hash_size_0x04 = 1;
        state.buckets_0x08 = buckets;
        let owner = &state as *const NiTMapState as usize;
        destroy_ni_tmap_tes_file(
            &mut state,
            &NiTMapTableWords {
                own_vtable: NI_TMAP_TES_FILE_TABLE_WORD,
                base_vtable: NI_TMAP_TES_FILE_BASE_TABLE_WORD,
            },
            &plain_hooks(),
            recording_ni_free,
        );
        assert_eq!(
            events(),
            vec![
                format!(
                    "base:{}:table={:x}",
                    owner, NI_TMAP_TES_FILE_TABLE_WORD
                ),
                format!(
                    "base:{}:table={:x}",
                    owner, NI_TMAP_TES_FILE_BASE_TABLE_WORD
                ),
                format!("free:{}", buckets as usize),
            ]
        );
        assert_eq!(state.vtable, NI_TMAP_TES_FILE_BASE_TABLE_WORD);
    }

    #[test]
    fn tes_file_map_has_no_inline_walk_over_live_chains() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let node = make_node(0x8300, ptr::null_mut());
        let buckets = make_buckets(&[node]);
        let mut state = NiTMapState::new();
        state.hash_size_0x04 = 1;
        state.buckets_0x08 = buckets;
        destroy_ni_tmap_tes_file(
            &mut state,
            &NiTMapTableWords {
                own_vtable: NI_TMAP_TES_FILE_TABLE_WORD,
                base_vtable: NI_TMAP_TES_FILE_BASE_TABLE_WORD,
            },
            &plain_hooks(),
            recording_ni_free,
        );
        assert_eq!(
            events()
                .iter()
                .filter(|event| event.starts_with("free:"))
                .count(),
            1
        );
        assert_eq!(events().last().unwrap(), &format!("free:{}", buckets as usize));
    }

    #[test]
    fn tes_file_map_null_buckets_frees_null_after_base_calls() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = NiTMapState::new();
        destroy_ni_tmap_tes_file(
            &mut state,
            &NiTMapTableWords {
                own_vtable: NI_TMAP_TES_FILE_TABLE_WORD,
                base_vtable: NI_TMAP_TES_FILE_BASE_TABLE_WORD,
            },
            &plain_hooks(),
            recording_ni_free,
        );
        assert_eq!(events().len(), 3);
        assert_eq!(events()[2], "free:0");
    }

    #[test]
    fn tes_file_map_own_table_is_in_place_for_first_base_call() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = NiTMapState::new();
        state.vtable = 0x8888;
        destroy_ni_tmap_tes_file(
            &mut state,
            &NiTMapTableWords {
                own_vtable: NI_TMAP_TES_FILE_TABLE_WORD,
                base_vtable: NI_TMAP_TES_FILE_BASE_TABLE_WORD,
            },
            &plain_hooks(),
            recording_ni_free,
        );
        assert!(events()[0].ends_with(&format!("{:x}", NI_TMAP_TES_FILE_TABLE_WORD)));
    }

    /// Shared assertions for the three tail-base string maps:
    /// the walk frees the keys in chain order, the base entry
    /// runs exactly once with the own table word in place, and
    /// the bucket array itself is never freed by the body.
    fn check_tail_base_string_map(
        destroy: fn(
            &mut NiTStringTemplateMapState,
            &NiTStringTemplateMapTableWords,
            &NiTStringTemplateMapHooks,
            NiFreeFn,
        ),
        own_table: usize,
    ) {
        reset_events();
        let key_a = 0x8400_usize;
        let key_b = 0x8410_usize;
        let node_b = make_node(key_b, ptr::null_mut());
        let node_a = make_node(key_a, node_b);
        let buckets = make_buckets(&[node_a]);
        let mut state = NiTStringTemplateMapState::new();
        state.hash_size_0x04 = 1;
        state.buckets_0x08 = buckets;
        state.copy_flag_0x10 = 1;
        let owner = &state as *const NiTStringTemplateMapState as usize;
        destroy(
            &mut state,
            &NiTStringTemplateMapTableWords {
                own_vtable: own_table,
            },
            &string_hooks(),
            recording_ni_free,
        );
        assert_eq!(
            events(),
            vec![
                format!("free:{}", key_a),
                format!("free:{}", key_b),
                format!("base:{}:table={:x}", owner, own_table),
            ]
        );
        assert_eq!(state.vtable, own_table);
        assert_eq!(state.buckets_0x08, buckets);
    }

    fn check_tail_base_string_map_flag_clear(
        destroy: fn(
            &mut NiTStringTemplateMapState,
            &NiTStringTemplateMapTableWords,
            &NiTStringTemplateMapHooks,
            NiFreeFn,
        ),
        own_table: usize,
    ) {
        reset_events();
        let node = make_node(0x8500, ptr::null_mut());
        let buckets = make_buckets(&[node]);
        let mut state = NiTStringTemplateMapState::new();
        state.hash_size_0x04 = 1;
        state.buckets_0x08 = buckets;
        state.copy_flag_0x10 = 0;
        let owner = &state as *const NiTStringTemplateMapState as usize;
        destroy(
            &mut state,
            &NiTStringTemplateMapTableWords {
                own_vtable: own_table,
            },
            &string_hooks(),
            recording_ni_free,
        );
        assert_eq!(
            events(),
            vec![format!("base:{}:table={:x}", owner, own_table)]
        );
    }

    #[test]
    fn i32_map_walk_then_single_tail_base_call() {
        let _guard = TEST_LOCK.lock().unwrap();
        check_tail_base_string_map(
            destroy_ni_tstring_template_map_i32,
            NI_TSTRING_TEMPLATE_MAP_I32_TABLE_WORD,
        );
    }

    #[test]
    fn i32_map_clear_copy_flag_skips_walk() {
        let _guard = TEST_LOCK.lock().unwrap();
        check_tail_base_string_map_flag_clear(
            destroy_ni_tstring_template_map_i32,
            NI_TSTRING_TEMPLATE_MAP_I32_TABLE_WORD,
        );
    }

    #[test]
    fn i32_map_zero_hash_size_still_tail_calls_base() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = NiTStringTemplateMapState::new();
        state.hash_size_0x04 = 0;
        state.copy_flag_0x10 = 1;
        let owner = &state as *const NiTStringTemplateMapState as usize;
        destroy_ni_tstring_template_map_i32(
            &mut state,
            &NiTStringTemplateMapTableWords {
                own_vtable: NI_TSTRING_TEMPLATE_MAP_I32_TABLE_WORD,
            },
            &string_hooks(),
            recording_ni_free,
        );
        assert_eq!(
            events(),
            vec![format!(
                "base:{}:table={:x}",
                owner, NI_TSTRING_TEMPLATE_MAP_I32_TABLE_WORD
            )]
        );
    }

    #[test]
    fn i32_map_multi_bucket_walk_order() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let node_first = make_node(0x8600, ptr::null_mut());
        let node_second = make_node(0x8610, ptr::null_mut());
        let buckets = make_buckets(&[node_first, node_second]);
        let mut state = NiTStringTemplateMapState::new();
        state.hash_size_0x04 = 2;
        state.buckets_0x08 = buckets;
        state.copy_flag_0x10 = 1;
        destroy_ni_tstring_template_map_i32(
            &mut state,
            &NiTStringTemplateMapTableWords {
                own_vtable: NI_TSTRING_TEMPLATE_MAP_I32_TABLE_WORD,
            },
            &string_hooks(),
            recording_ni_free,
        );
        assert_eq!(events()[0], format!("free:{}", 0x8600_usize));
        assert_eq!(events()[1], format!("free:{}", 0x8610_usize));
        assert_eq!(events().len(), 3);
    }

    #[test]
    fn xml_storage_map_walk_then_single_tail_base_call() {
        let _guard = TEST_LOCK.lock().unwrap();
        check_tail_base_string_map(
            destroy_ni_tstring_template_map_xml_storage,
            NI_TSTRING_TEMPLATE_MAP_XML_STORAGE_TABLE_WORD,
        );
    }

    #[test]
    fn xml_storage_map_clear_copy_flag_skips_walk() {
        let _guard = TEST_LOCK.lock().unwrap();
        check_tail_base_string_map_flag_clear(
            destroy_ni_tstring_template_map_xml_storage,
            NI_TSTRING_TEMPLATE_MAP_XML_STORAGE_TABLE_WORD,
        );
    }

    #[test]
    fn xml_storage_map_zero_hash_size_still_tail_calls_base() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = NiTStringTemplateMapState::new();
        state.hash_size_0x04 = 0;
        state.copy_flag_0x10 = 1;
        let owner = &state as *const NiTStringTemplateMapState as usize;
        destroy_ni_tstring_template_map_xml_storage(
            &mut state,
            &NiTStringTemplateMapTableWords {
                own_vtable: NI_TSTRING_TEMPLATE_MAP_XML_STORAGE_TABLE_WORD,
            },
            &string_hooks(),
            recording_ni_free,
        );
        assert_eq!(
            events(),
            vec![format!(
                "base:{}:table={:x}",
                owner, NI_TSTRING_TEMPLATE_MAP_XML_STORAGE_TABLE_WORD
            )]
        );
    }

    #[test]
    fn xml_storage_map_multi_bucket_walk_order() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let node_first = make_node(0x8700, ptr::null_mut());
        let node_second = make_node(0x8710, ptr::null_mut());
        let buckets = make_buckets(&[node_first, node_second]);
        let mut state = NiTStringTemplateMapState::new();
        state.hash_size_0x04 = 2;
        state.buckets_0x08 = buckets;
        state.copy_flag_0x10 = 1;
        destroy_ni_tstring_template_map_xml_storage(
            &mut state,
            &NiTStringTemplateMapTableWords {
                own_vtable: NI_TSTRING_TEMPLATE_MAP_XML_STORAGE_TABLE_WORD,
            },
            &string_hooks(),
            recording_ni_free,
        );
        assert_eq!(events()[0], format!("free:{}", 0x8700_usize));
        assert_eq!(events()[1], format!("free:{}", 0x8710_usize));
        assert_eq!(events().len(), 3);
    }

    #[test]
    fn tile_build_storage_map_walk_then_single_tail_base_call() {
        let _guard = TEST_LOCK.lock().unwrap();
        check_tail_base_string_map(
            destroy_ni_tstring_template_map_tile_build_storage,
            NI_TSTRING_TEMPLATE_MAP_TILE_BUILD_STORAGE_TABLE_WORD,
        );
    }

    #[test]
    fn tile_build_storage_map_clear_copy_flag_skips_walk() {
        let _guard = TEST_LOCK.lock().unwrap();
        check_tail_base_string_map_flag_clear(
            destroy_ni_tstring_template_map_tile_build_storage,
            NI_TSTRING_TEMPLATE_MAP_TILE_BUILD_STORAGE_TABLE_WORD,
        );
    }

    #[test]
    fn tile_build_storage_map_zero_hash_size_still_tail_calls_base() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = NiTStringTemplateMapState::new();
        state.hash_size_0x04 = 0;
        state.copy_flag_0x10 = 1;
        let owner = &state as *const NiTStringTemplateMapState as usize;
        destroy_ni_tstring_template_map_tile_build_storage(
            &mut state,
            &NiTStringTemplateMapTableWords {
                own_vtable: NI_TSTRING_TEMPLATE_MAP_TILE_BUILD_STORAGE_TABLE_WORD,
            },
            &string_hooks(),
            recording_ni_free,
        );
        assert_eq!(
            events(),
            vec![format!(
                "base:{}:table={:x}",
                owner, NI_TSTRING_TEMPLATE_MAP_TILE_BUILD_STORAGE_TABLE_WORD
            )]
        );
    }

    #[test]
    fn tile_build_storage_map_multi_bucket_walk_order() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let node_first = make_node(0x8800, ptr::null_mut());
        let node_second = make_node(0x8810, ptr::null_mut());
        let buckets = make_buckets(&[node_first, node_second]);
        let mut state = NiTStringTemplateMapState::new();
        state.hash_size_0x04 = 2;
        state.buckets_0x08 = buckets;
        state.copy_flag_0x10 = 1;
        destroy_ni_tstring_template_map_tile_build_storage(
            &mut state,
            &NiTStringTemplateMapTableWords {
                own_vtable: NI_TSTRING_TEMPLATE_MAP_TILE_BUILD_STORAGE_TABLE_WORD,
            },
            &string_hooks(),
            recording_ni_free,
        );
        assert_eq!(events()[0], format!("free:{}", 0x8800_usize));
        assert_eq!(events()[1], format!("free:{}", 0x8810_usize));
        assert_eq!(events().len(), 3);
    }
}
