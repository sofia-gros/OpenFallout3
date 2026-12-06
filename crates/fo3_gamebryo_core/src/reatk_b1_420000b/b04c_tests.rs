//! b04c テスト。期待値は各本体の計算トレースだけから導いた。
use super::*;
use crate::reatk_b1_420000b::b01::RefCounted;

// ---------- 0x00430df0 poll_queue ----------

#[derive(Default)]
struct PollMock {
    now_values: Vec<i64>,
    now_idx: usize,
    fetch_results: Vec<u32>,
    fetch_idx: usize,
    fetch_flags: Vec<u8>,
    calls: Vec<String>,
}
impl PollSeams for PollMock {
    fn now(&mut self) -> i64 {
        let v = self.now_values[self.now_idx];
        self.now_idx += 1;
        v
    }
    fn fetch(&mut self, flags: &mut u8, out: &mut i32) -> u32 {
        *flags = self.fetch_flags[self.fetch_idx];
        *out = 10 + self.fetch_idx as i32;
        let r = self.fetch_results[self.fetch_idx];
        self.fetch_idx += 1;
        r
    }
    fn call_ref(&mut self, r: u32) {
        self.calls.push(format!("v8({r})"));
    }
    fn call_mgr(&mut self, out: i32) {
        self.calls.push(format!("v5({out})"));
    }
}

#[test]
fn poll_processes_until_flag_bit2_and_returns_bit1() {
    let mut objs = vec![
        RefCounted { ref_count: 1, delete_this_calls: 0 },
        RefCounted { ref_count: 1, delete_this_calls: 0 },
    ];
    // start=0、制限内 now=10、次ループ now=20 で flags に bit2 が立つ想定でも
    // 本体は「時刻超過チェック→取得」を先に実行する
    let mut mock = PollMock {
        now_values: vec![0, 10, 20],
        fetch_results: vec![1, 2],
        fetch_flags: vec![0, 2],
        ..Default::default()
    };
    let g = PollGlobals { mode40: 0, rate: 1.0 };
    let r = poll_queue(&g, &mut objs, &mut mock);
    assert!(r); // flags=2 → (2>>1)&1 = 1
    assert_eq!(mock.calls, vec!["v8(1)".to_string(), "v5(10)".to_string(), "v8(2)".to_string(), "v5(11)".to_string()]);
    // 取得した参照は各反復で DecRef される
    assert_eq!(objs[0].delete_this_calls, 1);
    assert_eq!(objs[1].delete_this_calls, 1);
}

#[test]
fn poll_breaks_immediately_when_over_limit() {
    let mut objs: Vec<RefCounted> = Vec::new();
    let mut mock = PollMock { now_values: vec![0, 200_000], ..Default::default() };
    let g = PollGlobals { mode40: 0, rate: 1.0 }; // limit = 100000
    assert!(!poll_queue(&g, &mut objs, &mut mock));
    assert!(mock.calls.is_empty());
}

// ---------- 0x004322d0 insert_named_value ----------

#[derive(Default)]
struct InsertMock {
    lookup: Option<u32>,
    calls: Vec<String>,
}
impl InsertSeams for InsertMock {
    fn map_char(&mut self, c: u8) -> u8 {
        c.to_ascii_lowercase()
    }
    fn tls_lookup(&mut self) -> Option<u32> {
        self.calls.push("lookup".into());
        self.lookup
    }
    fn tls_create(&mut self) -> u32 {
        self.calls.push("create".into());
        77
    }
    fn hash(&mut self, key: &str) -> u32 {
        self.calls.push(format!("hash({key})"));
        1234
    }
    fn insert(&mut self, hash: u32, key: &str, value: u32, overwrite: u32) -> bool {
        self.calls.push(format!("insert({hash},{key},{value},{overwrite})"));
        true
    }
}

#[test]
fn insert_normalizes_and_uses_existing_tls() {
    let mut mock = InsertMock { lookup: Some(5), ..Default::default() };
    assert!(insert_named_value("AbC", 10, 1, &mut mock));
    assert_eq!(
        mock.calls,
        vec!["lookup".to_string(), "hash(abc)".to_string(), "insert(1234,abc,10,1)".to_string()]
    );
}

#[test]
fn insert_creates_tls_when_missing() {
    let mut mock = InsertMock { lookup: None, ..Default::default() };
    assert!(insert_named_value("X", 1, 0, &mut mock));
    assert_eq!(mock.calls[0], "lookup");
    assert_eq!(mock.calls[1], "create");
}

// ---------- 0x00435550 update_cell_flags ----------

#[derive(Default)]
struct FlagsMock {
    calls: Vec<String>,
    grid: Vec<u32>,
}
impl CellFlagsSeams for FlagsMock {
    fn notify(&mut self, cell: u32, enabled: bool, kind: i32) {
        self.calls.push(format!("notify({cell},{enabled},{kind})"));
    }
    fn create_flags(&mut self, flags: &mut Vec<FlagsObj>) -> u32 {
        flags.push(FlagsObj::default());
        flags.len() as u32
    }
    fn grid_lookup(&mut self, i: u32, j: u32) -> u32 {
        self.grid[(i * 2 + j) as usize]
    }
}

fn flags_obj(f30: u32, u24: i32) -> FlagsObj {
    FlagsObj { flags30: f30, unk24: u24 }
}

#[test]
fn flags_kind11_returns_new_when_active_unusable() {
    let mut flags = vec![flags_obj(0, 0)];
    let mut cells: Vec<FlagCell> = Vec::new();
    let mut mask = 0u32;
    let state = CellFlagsState { main: 0, cells: vec![], others: vec![], active: 1, self_id: 99 };
    let mut mock = FlagsMock::default();
    // active の unk24 に bit1 が無い → 新規作成して返す
    let r = update_cell_flags(11, false, false, &state, &mut cells, &mut flags, &mut mask, 0, 0, 2, &mut mock);
    assert_eq!(r, 2);
    assert_eq!(flags[1].flags30, 1);
    assert_eq!(mask, 1 << 11);
}

#[test]
fn flags_kind11_returns_active_when_usable() {
    let mut flags = vec![flags_obj(0, 2)];
    let mut cells: Vec<FlagCell> = Vec::new();
    let mut mask = 0u32;
    let state = CellFlagsState { main: 0, cells: vec![], others: vec![], active: 1, self_id: 99 };
    let mut mock = FlagsMock::default();
    let r = update_cell_flags(11, true, false, &state, &mut cells, &mut flags, &mut mask, 0, 0, 2, &mut mock);
    assert_eq!(r, 1);
    assert_eq!(mask, 0);
}

#[test]
fn flags_normal_kind_updates_main_cells_others() {
    let mut flags = vec![flags_obj(0, 0), flags_obj(0, 0), flags_obj(0, 0)];
    // main=cell1（entries[3]=flags1）、cells=[cell2（entries[3]=flags2）]、
    // others=[cell3（entries[3]=flags3）]
    let mut e1 = vec![0; 12];
    e1[3] = 1;
    let mut e2 = vec![0; 12];
    e2[3] = 2;
    let mut e3 = vec![0; 12];
    e3[3] = 3;
    let mut cells = vec![
        FlagCell { entries: Some(e1) },
        FlagCell { entries: Some(e2) },
        FlagCell { entries: Some(e3) },
    ];
    let mut mask = 0u32;
    let state = CellFlagsState { main: 1, cells: vec![2], others: vec![3], active: 0, self_id: 99 };
    let mut mock = FlagsMock::default();
    let r = update_cell_flags(3, false, false, &state, &mut cells, &mut flags, &mut mask, 1, 1, 2, &mut mock);
    assert_eq!(r, 99);
    assert_eq!(flags[0].flags30, 1);
    assert_eq!(flags[1].flags30, 1);
    assert_eq!(flags[2].flags30, 1);
    // notify は main/cells の update 経由でのみ呼ばれる（others は process 形で通知なし）
    assert_eq!(mock.calls, vec!["notify(1,true,3)".to_string(), "notify(2,true,3)".to_string()]);
    assert_eq!(mask, 1 << 3);
}

#[test]
fn flags_grid_mode_returns_grid_size() {
    let mut flags = vec![flags_obj(0, 0)];
    let mut e1 = vec![0; 12];
    e1[0] = 1;
    let mut cells = vec![FlagCell { entries: Some(e1) }];
    let mut mask = 0u32;
    let state = CellFlagsState { main: 0, cells: vec![], others: vec![], active: 0, self_id: 99 };
    let mut mock = FlagsMock { grid: vec![1, 0, 0, 0], ..Default::default() };
    let r = update_cell_flags(0, true, true, &state, &mut cells, &mut flags, &mut mask, 0, 0, 2, &mut mock);
    assert_eq!(r, 2);
    assert_eq!(flags[0].flags30, 0); // disable でクリア（元々 0）
    assert!(mock.calls.is_empty()); // grid 経路は notify なし
}
