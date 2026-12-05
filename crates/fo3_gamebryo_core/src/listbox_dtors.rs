//! List box destructor cores.
//!
//! Every list box instantiation in the menu layer shares one
//! destructor shape. The body stores the instantiation's own
//! class table word at offset 0, runs the instantiation's
//! element teardown entry on the box itself, removes the box
//! from the global menu registry, and destroys the list head
//! member at offset 0x04. The registry remove is a call on the
//! registry object whose single argument is the address of a
//! caller local holding the box pointer. No step is gated: the
//! three calls run unconditionally, in that order, and the body
//! performs no other stores, no reference count changes and no
//! string releases. The fifteen instantiations differ only in
//! their table word and their element teardown entry; the
//! registry address and the list head offset are the same for
//! all of them.

/// Address of the global menu registry object every list box
/// body removes itself from.
pub const LIST_BOX_REGISTRY_ADDRESS: usize = 0x1075bd4;

/// Own class table word of the actor value index list box.
pub const ACTOR_VALUE_INDEX_LIST_BOX_TABLE_WORD: usize = 0xe04718;

/// Address of the element teardown entry of the actor value
/// index list box.
pub const ACTOR_VALUE_INDEX_ELEMENT_TEARDOWN_ADDRESS: usize = 0x630240;

/// Own class table word of the perk rank data list box.
pub const PERK_RANK_DATA_LIST_BOX_TABLE_WORD: usize = 0xe04768;

/// Address of the element teardown entry of the perk rank data
/// list box.
pub const PERK_RANK_DATA_ELEMENT_TEARDOWN_ADDRESS: usize = 0x630380;

/// Own class table word of the misc stat identifier list box.
pub const MISC_STAT_ID_LIST_BOX_TABLE_WORD: usize = 0xe04790;

/// Address of the element teardown entry of the misc stat
/// identifier list box.
pub const MISC_STAT_ID_ELEMENT_TEARDOWN_ADDRESS: usize = 0x6304c0;

/// Own class table word of the status effect list box.
pub const STATUS_EFFECT_LIST_BOX_TABLE_WORD: usize = 0xe047b8;

/// Address of the element teardown entry of the status effect
/// list box.
pub const STATUS_EFFECT_ELEMENT_TEARDOWN_ADDRESS: usize = 0x630600;

/// Own class table word of the unsigned integer list box.
pub const UNSIGNED_INT_LIST_BOX_TABLE_WORD: usize = 0xe047e0;

/// Address of the element teardown entry of the unsigned
/// integer list box.
pub const UNSIGNED_INT_ELEMENT_TEARDOWN_ADDRESS: usize = 0x630740;

/// Own class table word of the item change list box.
pub const ITEM_CHANGE_LIST_BOX_TABLE_WORD: usize = 0xe0498c;

/// Address of the element teardown entry of the item change
/// list box.
pub const ITEM_CHANGE_ELEMENT_TEARDOWN_ADDRESS: usize = 0x6339b0;

/// Own class table word of the terminal menu item list box.
pub const TERMINAL_MENU_ITEM_LIST_BOX_TABLE_WORD: usize = 0xe04ce4;

/// Address of the element teardown entry of the terminal menu
/// item list box.
pub const TERMINAL_MENU_ITEM_ELEMENT_TEARDOWN_ADDRESS: usize = 0x637c40;

/// Own class table word of the integer list box.
pub const INT_LIST_BOX_TABLE_WORD: usize = 0xe04fd8;

/// Address of the element teardown entry of the integer list
/// box.
pub const INT_ELEMENT_TEARDOWN_ADDRESS: usize = 0x63de00;

/// Own class table word of the perk list box.
pub const PERK_LIST_BOX_TABLE_WORD: usize = 0xe06098;

/// Address of the element teardown entry of the perk list box.
pub const PERK_ELEMENT_TEARDOWN_ADDRESS: usize = 0x656280;

/// Own class table word of the note list box.
pub const NOTE_LIST_BOX_TABLE_WORD: usize = 0xe06988;

/// Address of the element teardown entry of the note list box.
pub const NOTE_ELEMENT_TEARDOWN_ADDRESS: usize = 0x661050;

/// Own class table word of the object reference list box.
pub const OBJECT_REFERENCE_LIST_BOX_TABLE_WORD: usize = 0xe069b0;

/// Address of the element teardown entry of the object
/// reference list box.
pub const OBJECT_REFERENCE_ELEMENT_TEARDOWN_ADDRESS: usize = 0x661720;

/// Own class table word of the quest objective list box.
pub const QUEST_OBJECTIVE_LIST_BOX_TABLE_WORD: usize = 0xe069d8;

/// Address of the element teardown entry of the quest
/// objective list box.
pub const QUEST_OBJECTIVE_ELEMENT_TEARDOWN_ADDRESS: usize = 0x661d80;

/// Own class table word of the quest list box.
pub const QUEST_LIST_BOX_TABLE_WORD: usize = 0xe06960;

/// Address of the element teardown entry of the quest list
/// box.
pub const QUEST_ELEMENT_TEARDOWN_ADDRESS: usize = 0x662c00;

/// Own class table word of the save/load file entry list box.
pub const SAVE_LOAD_FILE_ENTRY_LIST_BOX_TABLE_WORD: usize = 0xe0809c;

/// Address of the element teardown entry of the save/load file
/// entry list box.
pub const SAVE_LOAD_FILE_ENTRY_ELEMENT_TEARDOWN_ADDRESS: usize = 0x67da00;

/// Own class table word of the start menu option list box.
pub const START_MENU_OPTION_LIST_BOX_TABLE_WORD: usize = 0xe08074;

/// Address of the element teardown entry of the start menu
/// option list box.
pub const START_MENU_OPTION_ELEMENT_TEARDOWN_ADDRESS: usize = 0x67e690;

/// Signature of a list box instantiation's element teardown
/// entry. It receives the list box itself.
pub type ListBoxElementTeardownFn = fn(*mut u8);

/// Signature of the global registry remove entry. It receives
/// the address of the registry object and the address of a
/// caller local holding the list box pointer being removed.
pub type ListBoxRegistryRemoveFn = fn(usize, &*mut u8);

/// Signature of the list head destroy entry. It receives the
/// list head member sub-object (list box plus 0x04).
pub type ListBoxListHeadDestroyFn = fn(*mut u8);

/// The teardown entries every list box body uses. The element
/// teardown entry is the only one that varies between
/// instantiations.
pub struct ListBoxTeardownHooks {
    /// Runs the instantiation's element teardown on the box.
    pub element_teardown: ListBoxElementTeardownFn,
    /// Removes the box from the global menu registry.
    pub registry_remove: ListBoxRegistryRemoveFn,
    /// Destroys the list head member.
    pub list_head_destroy: ListBoxListHeadDestroyFn,
}

/// State of a list box. The destructor extent reaches at least
/// to the list head member at offset 0x04.
#[repr(C)]
pub struct ListBoxState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// List head member bytes (offset 0x04..0x08); only the
    /// member address is handed to the list head destroy entry.
    pub reserved_0x04: [u8; 4],
}

impl ListBoxState {
    /// An empty list box: no table word, no list head.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 4],
        }
    }
}

/// Shared teardown for every list box instantiation. The steps
/// run in exactly this order:
///
/// 1. The instantiation's own table word is stored at offset 0.
/// 2. The element teardown entry runs on the box.
/// 3. The box pointer is stored into a caller local and the
///    registry remove entry runs on the global menu registry
///    with the address of that local.
/// 4. The list head destroy entry runs on the box plus 0x04.
pub fn destroy_list_box(
    state: &mut ListBoxState,
    own_table_word: usize,
    hooks: &ListBoxTeardownHooks,
) {
    let owner = state as *mut ListBoxState as *mut u8;
    state.vtable = own_table_word;
    (hooks.element_teardown)(owner);
    let mut key: *mut u8 = owner;
    (hooks.registry_remove)(LIST_BOX_REGISTRY_ADDRESS, &mut key);
    // The list head member sits at offset 0x04 of the box.
    let list_head = unsafe { owner.add(0x04) };
    (hooks.list_head_destroy)(list_head);
}

/// Teardown for the actor value index list box: stores its own
/// table word, runs its element teardown entry, removes the box
/// from the global registry and destroys its list head member.
pub fn destroy_actor_value_index_list_box(state: &mut ListBoxState, hooks: &ListBoxTeardownHooks) {
    destroy_list_box(state, ACTOR_VALUE_INDEX_LIST_BOX_TABLE_WORD, hooks);
}

/// Teardown for the perk rank data list box: stores its own
/// table word, runs its element teardown entry, removes the box
/// from the global registry and destroys its list head member.
pub fn destroy_perk_rank_data_list_box(state: &mut ListBoxState, hooks: &ListBoxTeardownHooks) {
    destroy_list_box(state, PERK_RANK_DATA_LIST_BOX_TABLE_WORD, hooks);
}

/// Teardown for the misc stat identifier list box: stores its
/// own table word, runs its element teardown entry, removes the
/// box from the global registry and destroys its list head
/// member.
pub fn destroy_misc_stat_id_list_box(state: &mut ListBoxState, hooks: &ListBoxTeardownHooks) {
    destroy_list_box(state, MISC_STAT_ID_LIST_BOX_TABLE_WORD, hooks);
}

/// Teardown for the status effect list box: stores its own
/// table word, runs its element teardown entry, removes the box
/// from the global registry and destroys its list head member.
pub fn destroy_status_effect_list_box(state: &mut ListBoxState, hooks: &ListBoxTeardownHooks) {
    destroy_list_box(state, STATUS_EFFECT_LIST_BOX_TABLE_WORD, hooks);
}

/// Teardown for the unsigned integer list box: stores its own
/// table word, runs its element teardown entry, removes the box
/// from the global registry and destroys its list head member.
pub fn destroy_unsigned_int_list_box(state: &mut ListBoxState, hooks: &ListBoxTeardownHooks) {
    destroy_list_box(state, UNSIGNED_INT_LIST_BOX_TABLE_WORD, hooks);
}

/// Teardown for the item change list box: stores its own table
/// word, runs its element teardown entry, removes the box from
/// the global registry and destroys its list head member.
pub fn destroy_item_change_list_box(state: &mut ListBoxState, hooks: &ListBoxTeardownHooks) {
    destroy_list_box(state, ITEM_CHANGE_LIST_BOX_TABLE_WORD, hooks);
}

/// Teardown for the terminal menu item list box: stores its
/// own table word, runs its element teardown entry, removes the
/// box from the global registry and destroys its list head
/// member.
pub fn destroy_terminal_menu_item_list_box(state: &mut ListBoxState, hooks: &ListBoxTeardownHooks) {
    destroy_list_box(state, TERMINAL_MENU_ITEM_LIST_BOX_TABLE_WORD, hooks);
}

/// Teardown for the integer list box: stores its own table
/// word, runs its element teardown entry, removes the box from
/// the global registry and destroys its list head member.
pub fn destroy_int_list_box(state: &mut ListBoxState, hooks: &ListBoxTeardownHooks) {
    destroy_list_box(state, INT_LIST_BOX_TABLE_WORD, hooks);
}

/// Teardown for the perk list box: stores its own table word,
/// runs its element teardown entry, removes the box from the
/// global registry and destroys its list head member.
pub fn destroy_perk_list_box(state: &mut ListBoxState, hooks: &ListBoxTeardownHooks) {
    destroy_list_box(state, PERK_LIST_BOX_TABLE_WORD, hooks);
}

/// Teardown for the note list box: stores its own table word,
/// runs its element teardown entry, removes the box from the
/// global registry and destroys its list head member.
pub fn destroy_note_list_box(state: &mut ListBoxState, hooks: &ListBoxTeardownHooks) {
    destroy_list_box(state, NOTE_LIST_BOX_TABLE_WORD, hooks);
}

/// Teardown for the object reference list box: stores its own
/// table word, runs its element teardown entry, removes the box
/// from the global registry and destroys its list head member.
pub fn destroy_object_reference_list_box(state: &mut ListBoxState, hooks: &ListBoxTeardownHooks) {
    destroy_list_box(state, OBJECT_REFERENCE_LIST_BOX_TABLE_WORD, hooks);
}

/// Teardown for the quest objective list box: stores its own
/// table word, runs its element teardown entry, removes the box
/// from the global registry and destroys its list head member.
pub fn destroy_quest_objective_list_box(state: &mut ListBoxState, hooks: &ListBoxTeardownHooks) {
    destroy_list_box(state, QUEST_OBJECTIVE_LIST_BOX_TABLE_WORD, hooks);
}

/// Teardown for the quest list box: stores its own table word,
/// runs its element teardown entry, removes the box from the
/// global registry and destroys its list head member.
pub fn destroy_quest_list_box(state: &mut ListBoxState, hooks: &ListBoxTeardownHooks) {
    destroy_list_box(state, QUEST_LIST_BOX_TABLE_WORD, hooks);
}

/// Teardown for the save/load file entry list box: stores its
/// own table word, runs its element teardown entry, removes the
/// box from the global registry and destroys its list head
/// member.
pub fn destroy_save_load_file_entry_list_box(
    state: &mut ListBoxState,
    hooks: &ListBoxTeardownHooks,
) {
    destroy_list_box(state, SAVE_LOAD_FILE_ENTRY_LIST_BOX_TABLE_WORD, hooks);
}

/// Teardown for the start menu option list box: stores its own
/// table word, runs its element teardown entry, removes the box
/// from the global registry and destroys its list head member.
pub fn destroy_start_menu_option_list_box(state: &mut ListBoxState, hooks: &ListBoxTeardownHooks) {
    destroy_list_box(state, START_MENU_OPTION_LIST_BOX_TABLE_WORD, hooks);
}

#[cfg(test)]
mod listbox_dtor_tests {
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

    fn log(event: String) {
        EVENTS.lock().unwrap().push(event);
    }

    /// Records the element teardown call together with the
    /// table word visible at offset 0 of the box at call time,
    /// so a test can prove the own-table store already ran.
    fn recording_element_teardown(object: *mut u8) {
        let observed = unsafe { *(object as *const usize) };
        log(format!("element:{}:{observed:x}", object as usize));
    }

    /// Records the registry address, the address of the caller
    /// local it was handed, and the pointer stored in that
    /// local.
    fn recording_registry_remove(registry: usize, key: &*mut u8) {
        log(format!(
            "registry:{registry:x}:{}:{}",
            key as *const *mut u8 as usize, *key as usize
        ));
    }

    fn recording_list_head_destroy(member: *mut u8) {
        log(format!("list:{}", member as usize));
    }

    fn list_box_hooks() -> ListBoxTeardownHooks {
        ListBoxTeardownHooks {
            element_teardown: recording_element_teardown,
            registry_remove: recording_registry_remove,
            list_head_destroy: recording_list_head_destroy,
        }
    }

    /// Generates the three pinning tests for one list box
    /// instantiation: the own table word is already stored when
    /// the element teardown entry runs; the three steps run in
    /// the order element teardown, registry remove, list head
    /// destroy with the shared registry address and the member
    /// at offset 0x04; and the registry remove is handed a
    /// caller local holding the box pointer, with each step
    /// running exactly once.
    macro_rules! list_box_row_tests {
        ($test_table:ident, $test_order:ident, $test_key:ident,
         $destroy:ident, $table_word:expr) => {
            #[test]
            fn $test_table() {
                let _guard = TEST_LOCK.lock().unwrap();
                reset_events();
                let mut state = ListBoxState::new();
                state.vtable = 0xdead_beef;
                $destroy(&mut state, &list_box_hooks());
                let owner = &state as *const ListBoxState as usize;
                assert_eq!(state.vtable, $table_word);
                // The element entry observed the stored word,
                // not the value the box started with.
                assert_eq!(events()[0], format!("element:{owner}:{:x}", $table_word));
            }

            #[test]
            fn $test_order() {
                let _guard = TEST_LOCK.lock().unwrap();
                reset_events();
                let mut state = ListBoxState::new();
                $destroy(&mut state, &list_box_hooks());
                let owner = &state as *const ListBoxState as usize;
                let ev = events();
                assert_eq!(ev.len(), 3);
                assert_eq!(ev[0], format!("element:{owner}:{:x}", $table_word));
                // The registry event carries the shared registry
                // address and the box pointer as its key value.
                let registry_prefix = format!("registry:{:x}:", LIST_BOX_REGISTRY_ADDRESS);
                assert!(ev[1].starts_with(&registry_prefix));
                assert!(ev[1].ends_with(&format!(":{owner}")));
                assert_eq!(ev[2], format!("list:{}", owner + 0x04));
            }

            #[test]
            fn $test_key() {
                let _guard = TEST_LOCK.lock().unwrap();
                reset_events();
                let mut state = ListBoxState::new();
                $destroy(&mut state, &list_box_hooks());
                let owner = &state as *const ListBoxState as usize;
                let ev = events();
                assert_eq!(ev.iter().filter(|e| e.starts_with("element:")).count(), 1);
                assert_eq!(ev.iter().filter(|e| e.starts_with("registry:")).count(), 1);
                assert_eq!(ev.iter().filter(|e| e.starts_with("list:")).count(), 1);
                // The registry remove received the address of a
                // caller local (not the box itself) whose
                // contents are the box pointer.
                let fields: Vec<&str> = ev[1].split(':').collect();
                assert_eq!(fields.len(), 4);
                let key_address: usize = fields[2].parse().unwrap();
                let key_value: usize = fields[3].parse().unwrap();
                assert_ne!(key_address, owner);
                assert_eq!(key_value, owner);
            }
        };
    }

    list_box_row_tests!(
        actor_value_index_stores_own_table_word_before_element_teardown,
        actor_value_index_registry_remove_precedes_list_head_destroy,
        actor_value_index_registry_key_is_a_local_holding_the_box,
        destroy_actor_value_index_list_box,
        ACTOR_VALUE_INDEX_LIST_BOX_TABLE_WORD
    );
    list_box_row_tests!(
        perk_rank_data_stores_own_table_word_before_element_teardown,
        perk_rank_data_registry_remove_precedes_list_head_destroy,
        perk_rank_data_registry_key_is_a_local_holding_the_box,
        destroy_perk_rank_data_list_box,
        PERK_RANK_DATA_LIST_BOX_TABLE_WORD
    );
    list_box_row_tests!(
        misc_stat_id_stores_own_table_word_before_element_teardown,
        misc_stat_id_registry_remove_precedes_list_head_destroy,
        misc_stat_id_registry_key_is_a_local_holding_the_box,
        destroy_misc_stat_id_list_box,
        MISC_STAT_ID_LIST_BOX_TABLE_WORD
    );
    list_box_row_tests!(
        status_effect_stores_own_table_word_before_element_teardown,
        status_effect_registry_remove_precedes_list_head_destroy,
        status_effect_registry_key_is_a_local_holding_the_box,
        destroy_status_effect_list_box,
        STATUS_EFFECT_LIST_BOX_TABLE_WORD
    );
    list_box_row_tests!(
        unsigned_int_stores_own_table_word_before_element_teardown,
        unsigned_int_registry_remove_precedes_list_head_destroy,
        unsigned_int_registry_key_is_a_local_holding_the_box,
        destroy_unsigned_int_list_box,
        UNSIGNED_INT_LIST_BOX_TABLE_WORD
    );
    list_box_row_tests!(
        item_change_stores_own_table_word_before_element_teardown,
        item_change_registry_remove_precedes_list_head_destroy,
        item_change_registry_key_is_a_local_holding_the_box,
        destroy_item_change_list_box,
        ITEM_CHANGE_LIST_BOX_TABLE_WORD
    );
    list_box_row_tests!(
        terminal_menu_item_stores_own_table_word_before_element_teardown,
        terminal_menu_item_registry_remove_precedes_list_head_destroy,
        terminal_menu_item_registry_key_is_a_local_holding_the_box,
        destroy_terminal_menu_item_list_box,
        TERMINAL_MENU_ITEM_LIST_BOX_TABLE_WORD
    );
    list_box_row_tests!(
        int_stores_own_table_word_before_element_teardown,
        int_registry_remove_precedes_list_head_destroy,
        int_registry_key_is_a_local_holding_the_box,
        destroy_int_list_box,
        INT_LIST_BOX_TABLE_WORD
    );
    list_box_row_tests!(
        perk_stores_own_table_word_before_element_teardown,
        perk_registry_remove_precedes_list_head_destroy,
        perk_registry_key_is_a_local_holding_the_box,
        destroy_perk_list_box,
        PERK_LIST_BOX_TABLE_WORD
    );
    list_box_row_tests!(
        note_stores_own_table_word_before_element_teardown,
        note_registry_remove_precedes_list_head_destroy,
        note_registry_key_is_a_local_holding_the_box,
        destroy_note_list_box,
        NOTE_LIST_BOX_TABLE_WORD
    );
    list_box_row_tests!(
        object_reference_stores_own_table_word_before_element_teardown,
        object_reference_registry_remove_precedes_list_head_destroy,
        object_reference_registry_key_is_a_local_holding_the_box,
        destroy_object_reference_list_box,
        OBJECT_REFERENCE_LIST_BOX_TABLE_WORD
    );
    list_box_row_tests!(
        quest_objective_stores_own_table_word_before_element_teardown,
        quest_objective_registry_remove_precedes_list_head_destroy,
        quest_objective_registry_key_is_a_local_holding_the_box,
        destroy_quest_objective_list_box,
        QUEST_OBJECTIVE_LIST_BOX_TABLE_WORD
    );
    list_box_row_tests!(
        quest_stores_own_table_word_before_element_teardown,
        quest_registry_remove_precedes_list_head_destroy,
        quest_registry_key_is_a_local_holding_the_box,
        destroy_quest_list_box,
        QUEST_LIST_BOX_TABLE_WORD
    );
    list_box_row_tests!(
        save_load_file_entry_stores_own_table_word_before_element_teardown,
        save_load_file_entry_registry_remove_precedes_list_head_destroy,
        save_load_file_entry_registry_key_is_a_local_holding_the_box,
        destroy_save_load_file_entry_list_box,
        SAVE_LOAD_FILE_ENTRY_LIST_BOX_TABLE_WORD
    );
    list_box_row_tests!(
        start_menu_option_stores_own_table_word_before_element_teardown,
        start_menu_option_registry_remove_precedes_list_head_destroy,
        start_menu_option_registry_key_is_a_local_holding_the_box,
        destroy_start_menu_option_list_box,
        START_MENU_OPTION_LIST_BOX_TABLE_WORD
    );
}
