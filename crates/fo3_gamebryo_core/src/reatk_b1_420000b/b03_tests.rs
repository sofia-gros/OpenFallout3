//! b03 テスト。期待値は各本体の計算トレースだけから導いた。
use super::*;
use crate::reatk_b1_420000b::b01::RefCounted;
use crate::reatk_b1_420000b::chain::Chain;

// ---------- 0x0042e210 load_ref_model ----------

#[derive(Default)]
struct LoadRefMock {
    calls: Vec<String>,
}
impl LoadRefSeams for LoadRefMock {
    fn fix_path(&mut self, full: &str) -> String {
        self.calls.push(format!("fix({full})"));
        format!("fixed:{full}")
    }
    fn mgr_load(&mut self, path: &str, level: u8, r: u32) {
        self.calls.push(format!("mgr({path},{level},{r})"));
    }
    fn load_part(&mut self, part: u32) {
        self.calls.push(format!("load({part})"));
    }
}

#[test]
fn ref_model_with_path_loads_then_loads_holder_part() {
    let info = RefModelInfo {
        base: Some(BaseInfo { prefix: "pre/".into(), path: Some("a.nif".into()) }),
        flags: 3 << 16,
        holder: 7,
    };
    let mut mock = LoadRefMock::default();
    load_ref_model(&info, 42, &mut mock);
    assert_eq!(
        mock.calls,
        vec![
            "fix(pre/a.nif)".to_string(),
            "mgr(fixed:pre/a.nif,3,42)".to_string(),
            "load(7)".to_string(),
        ]
    );
}

#[test]
fn ref_model_without_path_skips_mgr_but_still_loads() {
    let info = RefModelInfo {
        base: Some(BaseInfo { prefix: "pre/".into(), path: Some(String::new()) }),
        flags: 0,
        holder: 0,
    };
    let mut mock = LoadRefMock::default();
    load_ref_model(&info, 42, &mut mock);
    assert_eq!(mock.calls, vec!["load(0)".to_string()]);
}

// ---------- 0x00433ea0 apply_to_cells ----------

#[test]
fn apply_with_cell_calls_once() {
    let mut calls = Vec::new();
    apply_to_cells(9, 3, 55, &mut |x, y| x + y, &mut |c, a| calls.push((c, a)));
    assert_eq!(calls, vec![(9, 55)]);
}

#[test]
fn apply_without_cell_scans_grid_x_outer_y_inner() {
    let mut calls = Vec::new();
    apply_to_cells(0, 2, 55, &mut |x, y| x * 10 + y, &mut |c, a| calls.push((c, a)));
    assert_eq!(calls, vec![(0, 55), (1, 55), (10, 55), (11, 55)]);
}

// ---------- 0x00434080 set_owned ----------

#[test]
fn set_owned_deletes_old_even_if_same() {
    let mut slot = 5u32;
    let mut deleted = Vec::new();
    set_owned(&mut slot, 5, &mut |v| deleted.push(v));
    assert_eq!(deleted, vec![5]);
    assert_eq!(slot, 5);
    let mut slot = 0u32;
    set_owned(&mut slot, 3, &mut |v| deleted.push(v));
    assert_eq!(deleted, vec![5]);
    assert_eq!(slot, 3);
}

// ---------- 0x00437b20 drop_held_ref ----------

#[test]
fn drop_ref_decrements_and_deletes_at_zero_then_clears() {
    let mut objs = vec![RefCounted { ref_count: 1, delete_this_calls: 0 }];
    let mut slot = 1u32;
    drop_held_ref(&mut slot, &mut objs);
    assert_eq!(objs[0].ref_count, 0);
    assert_eq!(objs[0].delete_this_calls, 1);
    assert_eq!(slot, 0);
    // 既に null なら何もしない
    drop_held_ref(&mut slot, &mut objs);
    assert_eq!(objs[0].delete_this_calls, 1);
}

#[test]
fn drop_ref_above_zero_keeps_object() {
    let mut objs = vec![RefCounted { ref_count: 2, delete_this_calls: 0 }];
    let mut slot = 1u32;
    drop_held_ref(&mut slot, &mut objs);
    assert_eq!(objs[0].ref_count, 1);
    assert_eq!(objs[0].delete_this_calls, 0);
    assert_eq!(slot, 0);
}

// ---------- 0x00435780 apply_item ----------

#[derive(Default)]
struct ApplyMock {
    setup_calls: u32,
    applied: Vec<u32>,
    apply_result: bool,
    grid: Vec<u32>,
}
impl ApplySeams for ApplyMock {
    fn item_setup(&mut self, _item: u32) {
        self.setup_calls += 1;
    }
    fn apply_to(&mut self, target: u32, _item: u32, _b: i32, _c: i32, _d: f32, _e: bool) -> bool {
        self.applied.push(target);
        self.apply_result
    }
    fn grid_cell(&mut self, x: u32, y: u32) -> u32 {
        self.grid[(x * 2 + y) as usize]
    }
}

#[test]
fn apply_item_requires_item_and_flag() {
    let mut objs: Vec<RefCounted> = Vec::new();
    let mut mock = ApplyMock::default();
    let mut r = 0u32;
    assert!(!apply_item(0, &mut r, 0, 0, 0.0, true, 2, 8, &mut objs, &mut mock));
    assert!(!apply_item(5, &mut r, 0, 0, 0.0, false, 2, 8, &mut objs, &mut mock));
    assert_eq!(mock.setup_calls, 0);
}

#[test]
fn apply_item_releases_ref_and_uses_manager_target() {
    let mut objs = vec![RefCounted { ref_count: 1, delete_this_calls: 0 }];
    let mut mock = ApplyMock { apply_result: true, ..Default::default() };
    let mut r = 1u32;
    assert!(apply_item(5, &mut r, 1, 2, 3.0, true, 2, 8, &mut objs, &mut mock));
    assert_eq!(objs[0].ref_count, 0);
    assert_eq!(objs[0].delete_this_calls, 1);
    assert_eq!(r, 0);
    assert_eq!(mock.setup_calls, 1);
    assert_eq!(mock.applied, vec![8]);
}

#[test]
fn apply_item_grid_scan_collects_any_true() {
    let mut objs: Vec<RefCounted> = Vec::new();
    // grid 2x2: [0, 0, 0, 7]（x 外側・y 内側の順）
    let mut mock = ApplyMock { apply_result: true, grid: vec![0, 0, 0, 7], ..Default::default() };
    let mut r = 0u32;
    assert!(apply_item(5, &mut r, 0, 0, 0.0, true, 2, 0, &mut objs, &mut mock));
    assert_eq!(mock.applied, vec![7]);
}

// ---------- 0x0042e150 load_items_and_entries ----------

#[derive(Default)]
struct LoadItemsMock {
    calls: Vec<String>,
}
impl LoadItemsSeams for LoadItemsMock {
    fn mgr_load_item(&mut self, item: u32, level: u8, r: u32) {
        self.calls.push(format!("item({item},{level},{r})"));
    }
    fn target_call(&mut self, target: u32, level: u8, r: u32, flag: i32) {
        self.calls.push(format!("target({target},{level},{r},{flag})"));
    }
    fn v28(&mut self) {
        self.calls.push("v28".into());
    }
}

#[test]
fn load_items_then_entries_then_flag_and_v28() {
    let list = ItemList { count: 3, items: vec![10, 0, 20] };
    let entries = vec![EntryTarget { target: 0 }, EntryTarget { target: 77 }];
    let chain = Chain::from_items(vec![1, 2]);
    let mut flags3c = 0u8;
    let mut mock = LoadItemsMock::default();
    load_items_and_entries(
        Some(&list),
        Some((&chain, &entries)),
        2 << 16,
        9,
        &mut flags3c,
        &mut mock,
    );
    assert_eq!(
        mock.calls,
        vec![
            "item(10,2,9)".to_string(),
            "item(20,2,9)".to_string(),
            "target(77,2,9,0)".to_string(),
            "v28".to_string(),
        ]
    );
    assert_eq!(flags3c, 4);
}

#[test]
fn load_items_none_still_sets_flag_and_calls_v28() {
    let mut flags3c = 1u8;
    let mut mock = LoadItemsMock::default();
    load_items_and_entries(None, None, 0, 9, &mut flags3c, &mut mock);
    assert_eq!(mock.calls, vec!["v28".to_string()]);
    assert_eq!(flags3c, 1 | 4);
}

// ---------- 0x00435070 sweep_cells ----------

#[derive(Default)]
struct SweepMock {
    evicted: Vec<u32>,
    sub: u32,
    get_sub_calls: u32,
    sub_calls: Vec<u32>,
}
impl SweepSeams for SweepMock {
    fn evict(&mut self, cell: u32) {
        self.evicted.push(cell);
    }
    fn get_sub(&mut self, _owner: u32) -> u32 {
        self.get_sub_calls += 1;
        self.sub
    }
    fn sub_call(&mut self, sub: u32) {
        self.sub_calls.push(sub);
    }
}

fn cell(state: u8, check: bool, world: u32) -> SweepCell {
    SweepCell { state26: state, check_result: check, world_id: world }
}

#[test]
fn sweep_skips_attached_when_flag_and_checks_world() {
    // cell1: state 5（付着）→ flag 時スキップ。cell2: check 真 → 残る。
    // cell3: world 不一致 → 残る。cell4: 対象 → 追い出し。
    let cells = vec![cell(5, false, 1), cell(0, true, 1), cell(0, false, 2), cell(0, false, 1)];
    let mut items = vec![1, 2, 3, 4];
    let mut mock = SweepMock::default();
    let n = sweep_cells(&mut items, &cells, true, 1, 4, 0, &mut mock);
    assert_eq!(n, 1);
    assert_eq!(mock.evicted, vec![4]);
    assert_eq!(items, vec![1, 2, 3, 0]);
}

#[test]
fn sweep_first_empty_triggers_sub_call_twice_get() {
    let cells = vec![cell(0, false, 0)];
    let mut items = vec![1];
    let mut mock = SweepMock { sub: 9, ..Default::default() };
    let n = sweep_cells(&mut items, &cells, false, 0, 1, 55, &mut mock);
    assert_eq!(n, 1);
    assert_eq!(items, vec![0]);
    // 取得シームは条件判定と呼び出し用で 2 回呼ばれる（本体トレース）
    assert_eq!(mock.get_sub_calls, 2);
    assert_eq!(mock.sub_calls, vec![9]);
}

// ---------- 0x0042d8b0 load_model ----------

#[derive(Default)]
struct ModelMock {
    lookup_ok: bool,
    find_result: (u32, u32),
    calls: Vec<String>,
}
impl ModelSeams for ModelMock {
    fn get_lookup(&mut self) -> bool {
        self.calls.push("get_lookup".into());
        self.lookup_ok
    }
    fn find(&mut self, filename: &str) -> (u32, u32) {
        self.calls.push(format!("find({filename})"));
        self.find_result
    }
    fn make_task(&mut self, obj: u32, res: u32) -> u32 {
        self.calls.push(format!("task({obj},{res})"));
        100
    }
    fn task_set_parent(&mut self, task: u32, parent: u32) {
        self.calls.push(format!("set_parent({task},{parent})"));
    }
    fn task_execute(&mut self, task: u32) {
        self.calls.push(format!("execute({task})"));
    }
    fn load_fallback(&mut self, path: &str, priority: i32, parent: u32, flag: i32) {
        self.calls.push(format!("fallback({path},{priority},{parent},{flag})"));
    }
    fn release_locals(&mut self) {
        self.calls.push("release_locals".into());
    }
}

#[test]
fn model_found_with_parent_runs_task() {
    let mut mock = ModelMock { lookup_ok: true, find_result: (11, 22), ..Default::default() };
    load_model("sword.nif", 3, 7, &mut mock);
    assert_eq!(
        mock.calls,
        vec![
            "get_lookup".to_string(),
            "get_lookup".to_string(),
            "find(Meshes\\sword.nif)".to_string(),
            "task(11,22)".to_string(),
            "set_parent(100,7)".to_string(),
            "execute(100)".to_string(),
            "release_locals".to_string(),
        ]
    );
}

#[test]
fn model_found_without_parent_skips_task() {
    let mut mock = ModelMock { lookup_ok: true, find_result: (11, 22), ..Default::default() };
    load_model("sword.nif", 3, 0, &mut mock);
    assert!(!mock.calls.iter().any(|c| c.starts_with("task(")));
    assert_eq!(mock.calls.last().unwrap(), "release_locals");
}

#[test]
fn model_not_found_falls_back() {
    let mut mock = ModelMock { lookup_ok: false, ..Default::default() };
    load_model("sword.nif", 3, 7, &mut mock);
    assert_eq!(
        mock.calls,
        vec![
            "get_lookup".to_string(),
            "fallback(Meshes\\sword.nif,3,7,1)".to_string(),
            "release_locals".to_string(),
        ]
    );
}
