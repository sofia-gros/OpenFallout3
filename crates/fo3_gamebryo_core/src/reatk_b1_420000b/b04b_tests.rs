//! b04b テスト。期待値は各本体の計算トレースだけから導いた。
use super::*;
use crate::reatk_b1_420000b::chain::Chain;

// ---------- 0x00437290 tick_scene ----------

#[derive(Default)]
struct TickMock {
    calls: Vec<String>,
    flag_result: bool,
}
impl TickSeams for TickMock {
    fn set_pos_a(&mut self, x: f32, y: f32) {
        self.calls.push(format!("pos_a({x},{y})"));
    }
    fn set_pos_b(&mut self, x: f32, y: f32) {
        self.calls.push(format!("pos_b({x},{y})"));
    }
    fn lock_init(&mut self) {
        self.calls.push("lock_init".into());
    }
    fn register_exit(&mut self) {
        self.calls.push("atexit".into());
    }
    fn lock_enter(&mut self) {
        self.calls.push("enter".into());
    }
    fn lock_leave(&mut self) {
        self.calls.push("leave".into());
    }
    fn scene_advance(&mut self, scene: u32, t: f32, flag: i32) {
        self.calls.push(format!("scene({scene},{t},{flag})"));
    }
    fn clock_advance(&mut self, clock: u32, t: f32) {
        self.calls.push(format!("clock({clock},{t})"));
    }
    fn mover(&mut self) {
        self.calls.push("mover".into());
    }
    fn singleton_tick(&mut self) {
        self.calls.push("singleton".into());
    }
    fn check_flag(&mut self) -> bool {
        self.calls.push("check".into());
        self.flag_result
    }
    fn focus_advance(&mut self, delta: f32) {
        self.calls.push(format!("focus({delta})"));
    }
    fn post(&mut self) {
        self.calls.push("post".into());
    }
    fn sky(&mut self) {
        self.calls.push("sky".into());
    }
}

#[test]
fn tick_with_scene_uses_zero_pos_and_scene_advance() {
    let owner = TickOwner { scene: 5, clock: 9, focus: (3.0, 4.0) };
    let mut g = TickGlobals { time_acc: 10.0, mode: 2, lock_inited: false, rate_a: 2.0, rate_b: 3.0 };
    let mut mock = TickMock::default();
    tick_scene(1.5, &owner, &mut g, &mut mock);
    assert_eq!(g.time_acc, 11.5);
    assert_eq!(
        mock.calls,
        vec![
            "pos_a(0,0)".to_string(),
            "pos_b(0,0)".to_string(),
            "lock_init".to_string(),
            "atexit".to_string(),
            "enter".to_string(),
            "scene(5,11.5,0)".to_string(),
            "leave".to_string(),
            "mover".to_string(),
            "singleton".to_string(),
            "sky".to_string(),
        ]
    );
}

#[test]
fn tick_mode1_uses_focus_and_recomputes_delta() {
    let owner = TickOwner { scene: 0, clock: 9, focus: (3.0, 4.0) };
    let mut g = TickGlobals { time_acc: 0.0, mode: 1, lock_inited: true, rate_a: 2.0, rate_b: 3.0 };
    let mut mock = TickMock { flag_result: true, ..Default::default() };
    tick_scene(1.5, &owner, &mut g, &mut mock);
    // mode==1 ではロックの enter/leave は呼ばれない
    assert!(!mock.calls.iter().any(|c| c == "enter" || c == "leave"));
    assert!(mock.calls.contains(&"clock(9,1.5)".to_string()));
    // delta は 2.0*3.0=6.0 に置き換わる
    assert!(mock.calls.contains(&"focus(6)".to_string()));
    assert!(mock.calls.contains(&"post".to_string()));
}

// ---------- 0x00435140 update_global_once ----------

#[derive(Default)]
struct OnceMock {
    ready: bool,
    calls: Vec<String>,
    update_result: bool,
    grid: Vec<u32>,
}
impl OnceSeams for OnceMock {
    fn check_ready(&mut self) -> bool {
        self.ready
    }
    fn item_call(&mut self, item: u32) {
        self.calls.push(format!("item({item})"));
    }
    fn cell_update(&mut self, cell: u32, a: bool, b: bool) -> bool {
        self.calls.push(format!("update({cell},{a},{b})"));
        self.update_result
    }
    fn grid_cell(&mut self, x: u32, y: u32) -> u32 {
        self.grid[(x * 2 + y) as usize]
    }
    fn updater(&mut self) {
        self.calls.push("updater".into());
    }
}

#[test]
fn once_busy_or_not_ready_noop() {
    let chain = Chain::new();
    let items: Vec<ItemFlag> = Vec::new();
    let cells: Vec<GridCell> = Vec::new();
    let mut state = OnceState { busy: true, current: 0 };
    let mut mock = OnceMock { ready: true, ..Default::default() };
    update_global_once(&mut state, &chain, &items, &cells, 2, &mut mock);
    assert!(mock.calls.is_empty());
    state.busy = false;
    mock.ready = false;
    update_global_once(&mut state, &chain, &items, &cells, 2, &mut mock);
    assert!(mock.calls.is_empty());
}

#[test]
fn once_processes_flagged_items_and_current_cell() {
    let chain = Chain::from_items(vec![1, 2, 3]);
    let items = vec![
        ItemFlag { flags3c: 1 },
        ItemFlag { flags3c: 0 },
        ItemFlag { flags3c: 3 },
    ];
    let cells: Vec<GridCell> = Vec::new();
    let mut state = OnceState { busy: false, current: 9 };
    let mut mock = OnceMock { ready: true, ..Default::default() };
    update_global_once(&mut state, &chain, &items, &cells, 2, &mut mock);
    assert_eq!(
        mock.calls,
        vec!["item(1)".to_string(), "item(3)".to_string(), "update(9,false,false)".to_string(), "updater".to_string()]
    );
    assert!(!state.busy);
}

#[test]
fn once_grid_scan_stops_at_first_successful_type6() {
    let chain = Chain::new();
    let items: Vec<ItemFlag> = Vec::new();
    // セル id 1 は type 5、2 は type 6
    let cells = vec![GridCell { cell_type: 5 }, GridCell { cell_type: 6 }];
    let mut state = OnceState { busy: false, current: 0 };
    let mut mock = OnceMock { ready: true, update_result: true, grid: vec![1, 2, 0, 0], ..Default::default() };
    update_global_once(&mut state, &chain, &items, &cells, 2, &mut mock);
    assert_eq!(mock.calls, vec!["update(2,false,false)".to_string(), "updater".to_string()]);
}

