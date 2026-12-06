//! b06 テスト。期待値は各本体の計算トレースだけから導いた。
use super::*;

// ---------- 0x0042c3c0 run_task_with_level ----------

#[derive(Default)]
struct TaskMock {
    calls: Vec<String>,
}
impl TaskSeams for TaskMock {
    fn set_value(&mut self, task: u32, value: i32) {
        self.calls.push(format!("set_value({task},{value})"));
    }
    fn set_level(&mut self, task: u32, level: i32) {
        self.calls.push(format!("set_level({task},{level})"));
    }
    fn mgr_notify(&mut self) {
        self.calls.push("mgr_notify".into());
    }
}

fn task(state: i64, flags10: i64, bits: u8) -> TaskObj {
    TaskObj { ref_count: 1, state, flags10, flag_bits: bits, delete_this_calls: 0 }
}

#[test]
fn task_full_path_uses_level_when_higher() {
    let mut tasks = vec![task(1, 5 << 16, 2)];
    let mut mock = TaskMock::default();
    // thread_flag=false なので bit2 はクリアされる。value 非 0 で set_value。
    // flags10 のレベル 5 > level 2 → set_level
    assert!(run_task_with_level(1, 2, 9, false, &mut tasks, &mut mock));
    assert_eq!(mock.calls, vec!["set_value(1,9)".to_string(), "set_level(1,2)".to_string()]);
    assert_eq!(tasks[0].flag_bits, 0);
    assert_eq!(tasks[0].state, 1); // 状態は元へ戻る
    // ローカルスマートポインタの Incref→DecRef で外部保持分 1 に戻る
    assert_eq!(tasks[0].ref_count, 1);
    assert_eq!(tasks[0].delete_this_calls, 0);
}

#[test]
fn task_lower_level_notifies_mgr() {
    let mut tasks = vec![task(0, 1 << 16, 0)];
    let mut mock = TaskMock::default();
    assert!(run_task_with_level(1, 2, 0, false, &mut tasks, &mut mock));
    assert_eq!(mock.calls, vec!["mgr_notify".to_string()]);
}

#[test]
fn task_state_at_limit_rejected() {
    let mut tasks = vec![task(3, 0, 0)];
    let mut mock = TaskMock::default();
    assert!(!run_task_with_level(1, 2, 9, false, &mut tasks, &mut mock));
    assert!(mock.calls.is_empty());
    // ローカル Ptr の Incref→DecRef で外部保持分 1 に戻る
    assert_eq!(tasks[0].ref_count, 1);
    assert_eq!(tasks[0].delete_this_calls, 0);
}

#[test]
fn task_missing_returns_false() {
    let mut tasks: Vec<TaskObj> = Vec::new();
    let mut mock = TaskMock::default();
    assert!(!run_task_with_level(0, 2, 9, false, &mut tasks, &mut mock));
}

// ---------- 0x0042f5f0 dispatch_task ----------

#[derive(Default)]
struct DispatchMock {
    calls: Vec<String>,
    tls_data: u32,
}
impl DispatchSeams for DispatchMock {
    fn tls_get(&mut self, index: u32) -> u32 {
        self.calls.push(format!("tls_get({index})"));
        self.tls_data
    }
    fn pool_create(&mut self, pool: u32, entry: u32) -> u32 {
        self.calls.push(format!("create({pool},{entry})"));
        55
    }
    fn data_add(&mut self, data: u32, _task: u32) {
        self.calls.push(format!("add({data})"));
    }
    fn table_call(&mut self) {
        self.calls.push("table_call".into());
    }
}

#[test]
fn dispatch_creates_data_when_tls_empty() {
    let mut dtask = DispatchTask { ref_count: 1, id: 2 << 16, delete_this_calls: 0 };
    let entries = vec![DispatchEntry { pool: 1 }, DispatchEntry { pool: 1 }, DispatchEntry { pool: 1 }];
    let pools = vec![DispatchPool { tls_index: 77 }];
    let mut mock = DispatchMock::default();
    dispatch_task(1, &mut dtask, &entries, &pools, &mut mock);
    assert_eq!(
        mock.calls,
        vec![
            "tls_get(77)".to_string(),
            "create(1,3)".to_string(),
            "add(55)".to_string(),
            "table_call".to_string(),
        ]
    );
    // ローカル Ptr の Incref→DecRef と data_add の Incref で +1 残る
    assert_eq!(dtask.ref_count, 2);
}

// ---------- 0x004362b0 write_save_block ----------

#[derive(Default)]
struct WriteMock {
    calls: Vec<String>,
}
impl WriteSeams for WriteMock {
    fn has_block(&mut self) -> bool {
        true
    }
    fn write_a(&mut self, bytes: &[u8], pos: &mut i64) {
        *pos += bytes.len() as i64;
        self.calls.push(format!("a({})", bytes.len()));
    }
    fn write_b(&mut self, bytes: &[u8], pos: &mut i64) {
        *pos += bytes.len() as i64;
        self.calls.push(format!("b({})", bytes.len()));
    }
    fn form_name(&mut self, _id: u32) -> String {
        "N".into()
    }
    fn debug_log(&mut self, delta: i64, id: u32, _name: String, flags: i32) {
        self.calls.push(format!("dbg({delta},{id},{flags})"));
    }
    fn patch_size(&mut self, at: i64, size: i16) {
        self.calls.push(format!("patch({at},{size})"));
    }
}

#[test]
fn write_block_sequence_and_patch() {
    let chain = Chain::from_items(vec![1, 0, 2]);
    let items = vec![
        SaveItem { owner: 1, m4: 10 },
        SaveItem { owner: 0, m4: 20 },
    ];
    let owners = vec![SaveOwner { mc: 1234 }];
    let mut pos = 0i64;
    let mut mock = WriteMock::default();
    // tag(4) + size(2) + count(4) + [id(4,write_b) + m4(2)] x2 + time(4) = 26
    write_save_block(&chain, &items, &owners, 0x32, 2.5, false, None, &mut pos, &mut mock);
    assert_eq!(
        mock.calls,
        vec![
            "a(4)".to_string(),
            "a(2)".to_string(),
            "a(4)".to_string(),
            "b(4)".to_string(),
            "a(2)".to_string(),
            "b(4)".to_string(),
            "a(2)".to_string(),
            "a(4)".to_string(),
            "patch(4,22)".to_string(),
        ]
    );
    assert_eq!(pos, 26);
}

// ---------- 0x00438ae0 place_cell ----------

#[derive(Default)]
struct PlaceCellMock {
    calls: Vec<String>,
    world_cell: u32,
    created: u32,
    grid_has: bool,
    land_check: bool,
    extents: (f32, f32),
    height: f32,
}
impl PlaceCellSeams for PlaceCellMock {
    fn world_cell(&mut self, cx: i32, cy: i32) -> u32 {
        self.calls.push(format!("world_cell({cx},{cy})"));
        self.world_cell
    }
    fn create_cell(&mut self, cx: i32, cy: i32, _w: u32, _f: bool) -> u32 {
        self.calls.push(format!("create({cx},{cy})"));
        self.created
    }
    fn world_add(&mut self, cell: u32) {
        self.calls.push(format!("world_add({cell})"));
    }
    fn cell_set_flag(&mut self, cell: u32, f: bool) {
        self.calls.push(format!("set_flag({cell},{f})"));
    }
    fn grid_has(&mut self, gx: i32, gy: i32) -> bool {
        self.calls.push(format!("has({gx},{gy})"));
        self.grid_has
    }
    fn add_cell_mru(&mut self, cell: u32) {
        self.calls.push(format!("mru({cell})"));
    }
    fn add_cell_insert(&mut self, cell: u32) {
        self.calls.push(format!("insert({cell})"));
    }
    fn format_msg(&mut self, name: &str, x: i32, y: i32, id: u32) -> String {
        self.calls.push(format!("msg({name},{x},{y},{id})"));
        String::new()
    }
    fn grid_set(&mut self, gx: i32, gy: i32, cell: u32) {
        self.calls.push(format!("grid_set({gx},{gy},{cell})"));
    }
    fn grid_place(&mut self, gx: i32, gy: i32) {
        self.calls.push(format!("grid_place({gx},{gy})"));
    }
    fn land_check(&mut self, cell: u32, f: bool) -> bool {
        self.calls.push(format!("land_check({cell},{f})"));
        self.land_check
    }
    fn land_reset(&mut self, cell: u32, a: i32, b: i32) {
        self.calls.push(format!("land_reset({cell},{a},{b})"));
    }
    fn land_extents(&mut self, cell: u32) -> (f32, f32) {
        self.calls.push(format!("extents({cell})"));
        self.extents
    }
    fn cell_height(&mut self, cell: u32) -> f32 {
        self.calls.push(format!("height({cell})"));
        self.height
    }
    fn extra_call(&mut self, cell: u32) {
        self.calls.push(format!("extra({cell})"));
    }
    fn land_apply_region(&mut self, cell: u32, region: bool) {
        self.calls.push(format!("region({cell},{region})"));
    }
}

fn place_cell_info(flags: u8) -> PlaceCellInfo {
    PlaceCellInfo { flags, unk50: 0, name: "Cell".into(), grid_x: 1, grid_y: 2, form_id: 0x55 }
}

#[test]
fn place_existing_cell_in_grid_adds_and_returns() {
    let mut cells = vec![place_cell_info(1)];
    let mut mock = PlaceCellMock { world_cell: 1, grid_has: true, ..Default::default() };
    place_cell(3, 4, 5, 6, 9, false, false, &mut cells, &mut mock);
    assert_eq!(
        mock.calls,
        vec!["world_cell(5,6)".to_string(), "has(3,4)".to_string(), "mru(1)".to_string()]
    );
}

#[test]
fn place_new_cell_full_sequence() {
    let mut cells = vec![place_cell_info(0)];
    let mut mock = PlaceCellMock {
        world_cell: 0,
        created: 1,
        grid_has: false,
        land_check: false,
        extents: (1.0, 0.0),
        height: 2.0,
        ..Default::default()
    };
    place_cell(3, 4, 5, 6, 9, true, true, &mut cells, &mut mock);
    assert_eq!(
        mock.calls,
        vec![
            "world_cell(5,6)".to_string(),
            "create(5,6)".to_string(),
            "world_add(1)".to_string(),
            "set_flag(1,true)".to_string(),
            "has(3,4)".to_string(),
            "msg(Cell,1,2,85)".to_string(),
            "grid_set(3,4,1)".to_string(),
            "grid_place(3,4)".to_string(),
            "land_check(1,true)".to_string(),
            "land_reset(1,0,0)".to_string(),
            "extents(1)".to_string(),
            "height(1)".to_string(),
            "extra(1)".to_string(),
            "region(1,true)".to_string(),
        ]
    );
    // extents.x(1.0) < height(2.0) → flag2 が立つ
    assert_eq!(cells[0].flags & 2, 2);
}

#[test]
fn place_no_world_noop() {
    let mut cells = vec![place_cell_info(0)];
    let mut mock = PlaceCellMock::default();
    place_cell(3, 4, 5, 6, 0, false, false, &mut cells, &mut mock);
    assert!(mock.calls.is_empty());
}

