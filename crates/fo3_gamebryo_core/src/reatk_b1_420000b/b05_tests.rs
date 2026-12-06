//! b05 テスト。期待値は各本体の計算トレースだけから導いた。
use super::*;
use crate::reatk_b1_420000b::b01::RefCounted;
use crate::reatk_b1_420000b::chain::Chain;

// ---------- 0x00432380 lookup_and_set ----------

#[derive(Default)]
struct LookupMock {
    calls: Vec<String>,
}
impl LookupSeams for LookupMock {
    fn map_char(&mut self, c: u8) -> u8 {
        c.to_ascii_lowercase()
    }
    fn tls_lookup(&mut self) -> Option<u32> {
        Some(3)
    }
    fn tls_create(&mut self) -> u32 {
        3
    }
    fn lookup(&mut self, name: &str, key: &str) -> i32 {
        self.calls.push(format!("lookup({name},{key})"));
        42
    }
    fn set_value(&mut self, v: i32) {
        self.calls.push(format!("set({v})"));
    }
}

#[test]
fn lookup_and_set_normalizes_and_passes_same_key_twice() {
    let mut mock = LookupMock::default();
    lookup_and_set("HeLLo", &mut mock);
    assert_eq!(mock.calls, vec!["lookup(hello,hello)".to_string(), "set(42)".to_string()]);
}

// ---------- 0x00436500 process_state_items ----------

#[test]
fn state_items_calls_only_for_5_and_6() {
    let states = vec![2u8, 5, 6, 1, 3];
    let mut called = Vec::new();
    let mut list_calls = 0u32;
    process_state_items(
        &[1, 2, 3, 4, 5],
        &[0, 2],
        5,
        2,
        &states,
        &mut |item| called.push(item),
        &mut || list_calls += 1,
    );
    // リスト B の item2（状態 5）も処理される
    assert_eq!(called, vec![2, 3, 2]);
    assert_eq!(list_calls, 1);
}

// ---------- 0x00433420 release_counter_lock ----------

#[derive(Default)]
struct ReleaseMock {
    calls: Vec<String>,
    check_result: u8,
}
impl ReleaseSeams for ReleaseMock {
    fn check(&mut self) -> u8 {
        self.calls.push("check".into());
        self.check_result
    }
    fn lock_set(&mut self, v: i32) {
        self.calls.push(format!("lock_set({v})"));
    }
    fn set_flag(&mut self, v: i32) {
        self.calls.push(format!("flag({v})"));
    }
    fn reset(&mut self) {
        self.calls.push("reset".into());
    }
    fn compare_exchange(&mut self, lock: &mut i64, exchange: i64, comparand: i64) {
        self.calls.push(format!("cex({exchange},{comparand})"));
        *lock = exchange;
    }
}

#[test]
fn release_blocked_when_global_flag_and_check_zero() {
    let mut counter = 3i32;
    let mut lock = 7i64;
    let mut mock = ReleaseMock { check_result: 0, ..Default::default() };
    release_counter_lock(1, 0, 0, &mut counter, &mut lock, &mut mock);
    assert_eq!(mock.calls, vec!["check".to_string()]);
    assert_eq!(counter, 3);
}

#[test]
fn release_full_sequence_and_exchange_at_zero() {
    let mut counter = 1i32;
    let mut lock = 7i64;
    let mut mock = ReleaseMock::default();
    release_counter_lock(0, 0, 1, &mut counter, &mut lock, &mut mock);
    assert_eq!(
        mock.calls,
        vec![
            "lock_set(0)".to_string(),
            "flag(1)".to_string(),
            "reset".to_string(),
            "flag(1)".to_string(),
            "cex(0,7)".to_string(),
        ]
    );
    assert_eq!(counter, 0);
    assert_eq!(lock, 0);
}

#[test]
fn release_no_reset_when_byte_and_flag_clear_and_no_exchange() {
    let mut counter = 2i32;
    let mut lock = 7i64;
    let mut mock = ReleaseMock::default();
    release_counter_lock(0, 0, 0, &mut counter, &mut lock, &mut mock);
    assert_eq!(
        mock.calls,
        vec!["lock_set(0)".to_string(), "flag(1)".to_string(), "flag(1)".to_string()]
    );
    assert_eq!(counter, 1);
}

// ---------- 0x00434ff0 insert_item_displace ----------

#[derive(Default)]
struct InsertItemMock {
    calls: Vec<String>,
}
impl InsertItemSeams for InsertItemMock {
    fn refresh(&mut self) {
        self.calls.push("refresh".into());
    }
    fn evict(&mut self, item: u32) {
        self.calls.push(format!("evict({item})"));
    }
}

#[test]
fn insert_special_kind_goes_front_and_displaces_all() {
    // kind 6 → front。容量 3、slots [10,20,30] へ item 99 を挿入
    let mut slots = vec![10, 20, 30];
    let mut dirty = false;
    let mut mock = InsertItemMock::default();
    insert_item_displace(&mut slots, 99, 6, 1, 3, &mut dirty, &mut mock);
    assert_eq!(slots, vec![99, 10, 20]);
    assert_eq!(mock.calls, vec!["refresh".to_string(), "evict(30)".to_string()]);
    assert!(dirty);
}

#[test]
fn insert_normal_starts_at_cutoff_when_slot_occupied() {
    // grid 2 → cutoff 4。slots[3] が占有されているので front にならず、
    // index=4 から開始する想定だが容量 5 では index 4 のみ処理される
    let mut slots = vec![10, 20, 30, 40, 50];
    let mut dirty = false;
    let mut mock = InsertItemMock::default();
    insert_item_displace(&mut slots, 99, 1, 2, 5, &mut dirty, &mut mock);
    assert_eq!(slots, vec![10, 20, 30, 40, 99]);
    assert_eq!(mock.calls, vec!["refresh".to_string(), "evict(50)".to_string()]);
    assert!(dirty);
}

#[test]
fn insert_returns_early_when_displaced_is_item_itself() {
    let mut slots = vec![10, 99, 30];
    let mut dirty = false;
    let mut mock = InsertItemMock::default();
    insert_item_displace(&mut slots, 99, 6, 1, 3, &mut dirty, &mut mock);
    // index0: 10 を押し出し、index1: previous==99==item で早期 return
    assert_eq!(slots, vec![99, 10, 30]);
    assert_eq!(mock.calls, vec!["refresh".to_string()]);
    assert!(!dirty);
}

// ---------- 0x00436980 load_flagged_items ----------

#[derive(Default)]
struct LoadFlagMock {
    calls: Vec<String>,
}
impl LoadFlagSeams for LoadFlagMock {
    fn check(&mut self, item: u32) -> i32 {
        if item == 1 {
            1
        } else {
            0
        }
    }
    fn get_path(&mut self, item: u32, a: i32, b: i32) -> (String, u32) {
        self.calls.push(format!("get({item},{a},{b})"));
        ("path.nif".to_string(), 1)
    }
    fn load(&mut self, path: &str) {
        self.calls.push(format!("load({path})"));
    }
    fn attach(&mut self, item: u32, obj: u32) {
        self.calls.push(format!("attach({item},{obj})"));
    }
}

#[test]
fn load_flagged_processes_checked_items_and_restores_ctx() {
    let chain = Chain::from_items(vec![1, 2, 0]);
    let mut objs = vec![RefCounted { ref_count: 1, delete_this_calls: 0 }];
    let mut ctx = 4i32;
    let mut mock = LoadFlagMock::default();
    load_flagged_items(&chain, false, &mut ctx, &mut objs, &mut mock);
    // item1 のみ check が真。item2 は呼ばれない。末尾空ノードで打ち切り
    assert_eq!(
        mock.calls,
        vec!["get(1,1,0)".to_string(), "load(path.nif)".to_string(), "attach(1,1)".to_string()]
    );
    // ローカル RefPtr の破棄で DecRef
    assert_eq!(objs[0].delete_this_calls, 1);
    assert_eq!(ctx, 4);
}

#[test]
fn load_flagged_global_flag_returns_immediately() {
    let chain = Chain::from_items(vec![1]);
    let mut objs: Vec<RefCounted> = Vec::new();
    let mut ctx = 4i32;
    let mut mock = LoadFlagMock::default();
    load_flagged_items(&chain, true, &mut ctx, &mut objs, &mut mock);
    assert!(mock.calls.is_empty());
    assert_eq!(ctx, 4);
}

// ---------- 0x00436200 compute_save_size ----------

#[derive(Default)]
struct SaveSizeMock {
    calls: Vec<String>,
}
impl SaveSizeSeams for SaveSizeMock {
    fn has_extra(&mut self) -> bool {
        true
    }
    fn form_name(&mut self, _id: u32) -> String {
        "FormName".to_string()
    }
    fn log(&mut self, msg: String) {
        self.calls.push(msg);
    }
}

#[test]
fn save_size_sums_parts() {
    let chain = Chain::from_items(vec![1, 0, 2]);
    let mut mock = SaveSizeMock::default();
    // 6（extra）+ 4 + 非 null 2 件×6 + 4（version>=0x32） = 26
    let size = compute_save_size(&chain, 0x32, false, None, &mut mock);
    assert_eq!(size, 26);
    assert!(mock.calls.is_empty());
}

#[test]
fn save_size_debug_log_format() {
    let chain = Chain::from_items(vec![0]);
    let mut mock = SaveSizeMock::default();
    let entry = DbgEntry { id: 0x123, flags_at_5: 0xabcd };
    // 6+4+0+0(version<0x32) = 10
    let size = compute_save_size(&chain, 0x10, true, Some(&entry), &mut mock);
    assert_eq!(size, 10);
    assert_eq!(
        mock.calls,
        vec!["GetSaveSize(): 10    for form 00000123 FormName with flags 0000ABCD ending at line 6168 in file c:\\_Fallout3\\Platforms\\Common\\Code\\Fallout Shared\\TES.cpp".to_string()]
    );
}

// ---------- 0x0043cd30 update_list_items ----------

#[test]
fn list_items_update_until_null_then_finish() {
    let chain = Chain::from_items(vec![1, 2, 0, 3]);
    let calls = std::cell::RefCell::new(Vec::new());
    update_list_items(&chain, &mut |item| calls.borrow_mut().push(format!("u({item})")), &mut || calls.borrow_mut().push("finish".into()));
    assert_eq!(*calls.borrow(), vec!["u(1)".to_string(), "u(2)".to_string(), "finish".to_string()]);
}

// ---------- 0x0042bbb0 rebuild_list ----------

#[test]
fn rebuild_keeps_found_reversed_and_deletes_rest() {
    // ノード 1→2→3→0。entries に 3 と 1 が含まれる
    let mut nodes = vec![
        LinkNode2 { link: 2 },
        LinkNode2 { link: 3 },
        LinkNode2 { link: 0 },
    ];
    let source = RebuildSource { count: 1, entries: vec![3, 1] };
    let mut owner = RebuildOwner { head: 1, count: 0 };
    let mut ctx = 0i32;
    let mut deleted = Vec::new();
    rebuild_list(&mut owner, &mut nodes, &source, &mut ctx, &mut |n| deleted.push(n));
    // 処理順: 1（found→newHead）、2（not found→delete）、3（found→先頭）
    assert_eq!(deleted, vec![2]);
    assert_eq!(owner.head, 3);
    assert_eq!(owner.count, 2);
    assert_eq!(nodes[2].link, 1);
    assert_eq!(nodes[0].link, 0);
    assert_eq!(ctx, 0);
}
