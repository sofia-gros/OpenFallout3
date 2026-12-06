//! b07 テスト。期待値は各本体の計算トレースだけから導いた。
use super::*;

// ---------- 0x00433870 dispatch_child_state ----------

#[test]
fn child_state_dispatch_table() {
    let mut calls = Vec::new();
    let mut child = ChildState { state: 1 };
    dispatch_child_state(&mut child, 7, Some(1), &mut |c, v| calls.push((c, v)));
    dispatch_child_state(&mut child, 7, Some(-127), &mut |c, v| calls.push((c, v))); // -127 は 0x81 のビットパターン
    dispatch_child_state(&mut child, 7, Some(0), &mut |c, v| calls.push((c, v)));
    dispatch_child_state(&mut child, 7, None, &mut |c, v| calls.push((c, v)));
    assert_eq!(calls, vec![(7, 1), (7, 2), (7, 3), (7, 3)]);
    // state が 0 なら何も呼ばれない
    child.state = 0;
    dispatch_child_state(&mut child, 7, Some(1), &mut |c, v| calls.push((c, v)));
    assert_eq!(calls.len(), 4);
}

// ---------- 0x004346d0 update_cells_flag ----------

#[derive(Default)]
struct CellFlagMock {
    calls: Vec<String>,
    grid: Vec<u32>,
}
impl CellFlagSeams for CellFlagMock {
    fn sent_first(&mut self, flag: bool) {
        self.calls.push(format!("sent_first({flag})"));
    }
    fn sent_second(&mut self, flag: bool) {
        self.calls.push(format!("sent_second({flag})"));
    }
    fn grid_cell(&mut self, x: u32, y: u32) -> u32 {
        self.grid[(x * 2 + y) as usize]
    }
    fn cell_on(&mut self, cell: u32) {
        self.calls.push(format!("on({cell})"));
    }
    fn cell_off(&mut self, cell: u32) {
        self.calls.push(format!("off({cell})"));
    }
    fn grid_place(&mut self, a: i32, x: u32, y: u32) {
        self.calls.push(format!("place({a},{x},{y})"));
    }
    fn mgr_call(&mut self) {
        self.calls.push("mgr".into());
    }
    fn notify_flag(&mut self, v: bool) {
        self.calls.push(format!("notify({v})"));
    }
    fn node_update(&mut self, t: f32) {
        self.calls.push(format!("node({t})"));
    }
}

#[test]
fn cells_flag_true_processes_state6_only() {
    let cells = vec![GridCellState { state26: 6 }, GridCellState { state26: 3 }];
    let mut child_flags = 0i32;
    let mut mock = CellFlagMock { grid: vec![1, 2, 0, 0], ..Default::default() };
    update_cells_flag(true, true, 5, 8, &cells, 2, 8, &mut child_flags, &mut mock);
    assert_eq!(
        mock.calls,
        vec![
            "sent_first(true)".to_string(),
            "on(1)".to_string(),
            "sent_second(true)".to_string(),
            "notify(false)".to_string(),
            "node(0)".to_string(),
        ]
    );
    assert_eq!(child_flags, 1);
}

#[test]
fn cells_flag_false_processes_state3_and_calls_mgr() {
    let cells = vec![GridCellState { state26: 6 }, GridCellState { state26: 3 }];
    let mut child_flags = 1i32;
    let mut mock = CellFlagMock { grid: vec![1, 2, 0, 0], ..Default::default() };
    update_cells_flag(false, true, 5, 8, &cells, 2, 8, &mut child_flags, &mut mock);
    assert_eq!(
        mock.calls,
        vec![
            "sent_first(false)".to_string(),
            "place(5,0,1)".to_string(),
            "off(2)".to_string(),
            "sent_second(false)".to_string(),
            "mgr".to_string(),
            "notify(true)".to_string(),
            "node(0)".to_string(),
        ]
    );
    assert_eq!(child_flags, 0);
}

#[test]
fn cells_no_mgr_noop() {
    let cells: Vec<GridCellState> = Vec::new();
    let mut child_flags = 0i32;
    let mut mock = CellFlagMock::default();
    update_cells_flag(true, false, 5, 0, &cells, 2, 0, &mut child_flags, &mut mock);
    assert!(mock.calls.is_empty());
}

// ---------- 0x0042c500 load_asset_by_path ----------

#[derive(Default)]
struct AssetMock {
    calls: Vec<String>,
    asset: u32,
    entry: u32,
    entry_result: bool,
}
impl AssetLoadSeams for AssetMock {
    fn lookup_asset(&mut self, path: &str) -> u32 {
        self.calls.push(format!("lookup({path})"));
        self.asset
    }
    fn create_loaded_task(&mut self, asset: u32, prio: i32) -> u32 {
        self.calls.push(format!("loaded_task({asset},{prio})"));
        50
    }
    fn create_entry_task(&mut self, entry: u32, prio: i32) -> u32 {
        self.calls.push(format!("entry_task({entry},{prio})"));
        51
    }
    fn create_path_task(&mut self, path: &str, prio: i32) -> u32 {
        self.calls.push(format!("path_task({path},{prio})"));
        52
    }
    fn task_set_owner(&mut self, task: u32, owner: u32) {
        self.calls.push(format!("owner({task},{owner})"));
    }
    fn task_set_path(&mut self, task: u32, path: &str) {
        self.calls.push(format!("set_path({task},{path})"));
    }
    fn task_v28(&mut self, task: u32) {
        self.calls.push(format!("v28({task})"));
    }
    fn task_v20(&mut self, task: u32) {
        self.calls.push(format!("v20({task})"));
    }
    fn fix_path(&mut self, path: &str) -> String {
        self.calls.push(format!("fix({path})"));
        format!("fixed:{path}")
    }
    fn find_entry(&mut self, fixed: &str) -> u32 {
        self.calls.push(format!("find({fixed})"));
        self.entry
    }
    fn run_entry(&mut self, entry: u32, prio: i32, owner: u32) -> bool {
        self.calls.push(format!("run_entry({entry},{prio},{owner})"));
        self.entry_result
    }
}

fn asset_obj(kind: Option<i32>) -> AssetObj {
    AssetObj { refs: 1, kind, release_calls: 0 }
}

#[test]
fn asset_loaded_path_with_owner() {
    let mut assets = vec![asset_obj(Some(1))];
    let mut mock = AssetMock { asset: 1, ..Default::default() };
    assert!(load_asset_by_path("a.nif", 3, 9, 0, &mut assets, &mut mock));
    assert_eq!(
        mock.calls,
        vec![
            "lookup(a.nif)".to_string(),
            "loaded_task(1,3)".to_string(),
            "owner(50,9)".to_string(),
            "v28(50)".to_string(),
        ]
    );
    assert_eq!(assets[0].release_calls, 1);
}

#[test]
fn asset_loaded_without_owner_returns_false() {
    let mut assets = vec![asset_obj(Some(1))];
    let mut mock = AssetMock { asset: 1, ..Default::default() };
    assert!(!load_asset_by_path("a.nif", 3, 0, 0, &mut assets, &mut mock));
    assert_eq!(mock.calls, vec!["lookup(a.nif)".to_string()]);
    assert_eq!(assets[0].release_calls, 1);
}

#[test]
fn asset_kind3_without_tls_flag_falls_through_to_entry_task() {
    let mut assets = vec![asset_obj(Some(3))];
    let mut mock = AssetMock { asset: 1, entry: 7, entry_result: false, ..Default::default() };
    assert!(load_asset_by_path("a.nif", 3, 9, 0, &mut assets, &mut mock));
    assert_eq!(
        mock.calls,
        vec![
            "lookup(a.nif)".to_string(),
            "fix(a.nif)".to_string(),
            "find(fixed:a.nif)".to_string(),
            "run_entry(7,3,9)".to_string(),
            "entry_task(7,3)".to_string(),
            "set_path(51,fixed:a.nif)".to_string(),
            "owner(51,9)".to_string(),
            "v20(51)".to_string(),
        ]
    );
}

#[test]
fn asset_entry_success_short_circuits() {
    let mut assets: Vec<AssetObj> = Vec::new();
    let mut mock = AssetMock { asset: 0, entry: 7, entry_result: true, ..Default::default() };
    assert!(load_asset_by_path("a.nif", 3, 9, 0, &mut assets, &mut mock));
    assert_eq!(mock.calls.last().unwrap(), "run_entry(7,3,9)");
}

#[test]
fn asset_no_entry_uses_path_task_without_set_path() {
    let mut assets: Vec<AssetObj> = Vec::new();
    let mut mock = AssetMock { asset: 0, entry: 0, ..Default::default() };
    assert!(load_asset_by_path("a.nif", 3, 9, 0, &mut assets, &mut mock));
    assert_eq!(
        mock.calls,
        vec![
            "lookup(a.nif)".to_string(),
            "fix(a.nif)".to_string(),
            "find(fixed:a.nif)".to_string(),
            "path_task(a.nif,3)".to_string(),
            "owner(52,9)".to_string(),
            "v20(52)".to_string(),
        ]
    );
}

// ---------- 0x0043b7f0 construct_guard ----------

#[test]
fn guard_creates_singleton_and_notifies() {
    let mut singleton: Option<DispatchObj> = None;
    let g = construct_guard(11, 22, 5, &mut singleton);
    assert_eq!(g.field_b, 11); // unk08 = a
    assert_eq!(g.field_a, 22); // unk04 = b
    let obj = singleton.as_ref().unwrap();
    assert_eq!(obj.notify_calls, vec![5]);
    assert_eq!(obj.field108, 0);
    // 2 回目は生成せず通知だけ
    let _ = construct_guard(1, 2, 6, &mut singleton);
    assert_eq!(singleton.as_ref().unwrap().notify_calls, vec![5, 6]);
}

