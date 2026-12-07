//! B054 エージェント機械 (1n / Nm) の独立期待値テスト。
//! 期待値は正典本文のトレースから組み立てたバイト列と呼び出し順で検証する。
use fo3_physics::b054_havok_agent::*;
use fo3_physics::b054_havok_agent_1n::run_agent_machine_1n;
use fo3_physics::b054_havok_agent_nm::run_agent_machine_nm;
use glam::{Mat4, Vec4};

#[derive(Default)]
struct Mock {
    ops: Vec<String>,
    process_size: usize,
    create_size: usize,
    cleanup_size: usize,
    agent_type_result: u8,
    symmetry_result: Option<AgentSymmetry>,
    sep_normal_result: bool,
    filter_1n: bool,
    filter_nm: bool,
    child_shape_type: u8,
    tim_info: Vec4,
    add_contact_on_process: bool,
    add_potential_on_process: bool,
    change_toi_on_process: bool,
    sep_normal_writes: Option<Vec4>,
    process_flipped: Vec<bool>,
    process_dist_at_t1: Vec<f32>,
    process_sep_w: Vec<f32>,
    destroy_calls: Vec<(u8, usize, u32)>,
    child_shape_calls: Vec<(u8, u32)>,
    agent_ids: Vec<u64>,
    create_calls: usize,
    cleanup_calls: usize,
    sep_normal_calls: usize,
    weld_calls: usize,
    potential_present_on_process: Vec<bool>,
}

impl Mock {
    fn new() -> Self {
        Self {
            process_size: 32,
            create_size: 32,
            cleanup_size: 32,
            agent_type_result: 3,
            filter_1n: true,
            filter_nm: true,
            child_shape_type: 9,
            ..Default::default()
        }
    }
}

impl AgentDispatcher for Mock {
    fn child_shape(&mut self, container: u8, key: u32) -> u8 {
        self.ops.push("child_shape".into());
        self.child_shape_calls.push((container, key));
        self.child_shape_type
    }

    fn collision_enabled_1n(&mut self, _input: &AgentProcessInput, _key_b: u32) -> bool {
        self.ops.push("filter".into());
        self.filter_1n
    }

    fn collision_enabled_nm(&mut self, _input: &AgentProcessInput, _a: u32, _b: u32) -> bool {
        self.ops.push("filter".into());
        self.filter_nm
    }

    fn agent_type(&mut self, _a: u8, _b: u8, _p: bool) -> u8 {
        self.ops.push("agent_type".into());
        self.agent_type_result
    }

    fn symmetry(&mut self, _t: u8) -> AgentSymmetry {
        self.symmetry_result.unwrap_or(AgentSymmetry::Symmetric)
    }

    fn has_sep_normal_func(&mut self, _t: u8) -> bool {
        self.sep_normal_result
    }

    fn create(&mut self, _input: &AgentProcessInput, _entry: &mut [u8]) -> usize {
        self.ops.push("create".into());
        self.create_calls += 1;
        self.create_size
    }

    fn destroy(&mut self, entry: &[u8], agent_data_offset: usize) {
        self.ops.push("destroy".into());
        self.destroy_calls.push((entry[0], agent_data_offset, entry_shape_key_b(entry)));
    }

    fn process(
        &mut self,
        input: &mut AgentProcessInput,
        _entry: &mut [u8],
        sep_normal: Option<&mut Vec4>,
        output: &mut AgentProcessOutput,
    ) -> usize {
        self.ops.push("process".into());
        self.process_flipped.push(input.body_a.shape_key != 111);
        self.process_dist_at_t1.push(input.dist_at_t1);
        self.potential_present_on_process.push(output.potential_contacts.is_some());
        if let Some(n) = sep_normal {
            self.process_sep_w.push(n.w);
        }
        if self.add_contact_on_process {
            output.contact_points.push(AgentContactPoint::default());
        }
        if self.add_potential_on_process {
            if let Some(p) = &mut output.potential_contacts {
                p.contacts.push((0, 0));
            }
        }
        if self.change_toi_on_process {
            output.toi.time += 1.0;
        }
        if self.process_size == 0 {
            _entry[3] as usize
        } else {
            self.process_size
        }
    }

    fn cleanup(&mut self, _entry: &mut [u8]) -> usize {
        self.ops.push("cleanup".into());
        self.cleanup_calls += 1;
        self.cleanup_size
    }

    fn sep_normal(&mut self, _input: &Agent3InputView, _entry: &[u8], out: &mut Vec4) {
        self.ops.push("sep_normal".into());
        self.sep_normal_calls += 1;
        if let Some(v) = self.sep_normal_writes {
            *out = v;
        }
    }

    fn process_agent(&mut self, agent_id: u64, _a: &AgentBody, _b: &AgentBody, _o: &mut AgentProcessOutput) {
        self.ops.push("process_agent".into());
        self.agent_ids.push(agent_id);
    }

    fn calc_tim_info(&mut self, _a: &AgentBody, _b: &AgentBody, _dt: f32) -> Vec4 {
        self.ops.push("calc_tim_info".into());
        self.tim_info
    }

    fn swept_transform_at_start(&mut self, _body: &AgentBody) -> Mat4 {
        Mat4::IDENTITY
    }

    fn weld(&mut self, _input: &AgentProcessInput, _output: &mut AgentProcessOutput) {
        self.ops.push("weld".into());
        self.weld_calls += 1;
    }
}

/// エントリのバイト列を作る (ヘッダ 4 + キー 8 + 残りは 0)。
fn make_entry(cmd: u8, agent_type: u8, num_cp: u8, size: u8, key_a: u32, key_b: u32) -> Vec<u8> {
    let mut e = vec![0u8; size as usize];
    e[0] = cmd;
    e[1] = agent_type;
    e[2] = num_cp;
    e[3] = size;
    e[4..8].copy_from_slice(&key_a.to_le_bytes());
    e[8..12].copy_from_slice(&key_b.to_le_bytes());
    e
}

/// TIM エントリ (32 バイト) を作る。
fn make_tim_entry(cmd: u8, time: f32, normal: Vec4, num_cp: u8, key_b: u32) -> Vec<u8> {
    let mut e = make_entry(cmd, 3, num_cp, 32, 0, key_b);
    set_entry_time_of_separating_normal(&mut e, time);
    set_entry_separating_normal(&mut e, normal);
    e
}

fn sector_with(entries: &[Vec<u8>]) -> AgentSector {
    let mut sector = AgentSector::default();
    let mut off = 0;
    for e in entries {
        sector.data[off..off + e.len()].copy_from_slice(e);
        off += e.len();
    }
    sector.bytes_allocated = off as u32;
    sector
}

fn base_input() -> AgentProcessInput {
    let mut input = AgentProcessInput::default();
    input.body_a.shape_key = 111;
    input.body_b.shape_key = 222;
    input.start_time = 0.0;
    input.end_time = 1.0;
    input.tolerance = 0.1;
    input.min_separation = 2.0;
    input
}

#[test]
fn copy_forward_and_end_1n() {
    let e1 = make_entry(2, 5, 0, 32, 0, 7);
    let e2 = make_entry(1, 0, 0, 16, 0, 0);
    let mut original = e1.clone();
    original.extend_from_slice(&e2);
    let mut track = vec![sector_with(&[e1, e2])];
    let mut mock = Mock::new();
    let mut output = AgentProcessOutput::default();
    let n = run_agent_machine_1n(&mut track, None, &base_input(), false, &mut output, &mut mock);
    assert_eq!(n, 0);
    assert_eq!(track.len(), 1);
    assert_eq!(track[0].bytes_allocated, 48);
    assert_eq!(&track[0].data[..48], &original[..]);
    assert_eq!(mock.ops.iter().filter(|o| *o == "process").count(), 1);
}

#[test]
fn merge_destroy_then_create_1n() {
    let e1 = make_entry(2, 5, 0, 16, 0, 3);
    let e2 = make_entry(1, 0, 0, 16, 0, 9);
    let mut track = vec![sector_with(&[e1, e2.clone()])];
    let mut mock = Mock::new();
    let mut output = AgentProcessOutput::default();
    run_agent_machine_1n(&mut track, Some(&[5]), &base_input(), false, &mut output, &mut mock);
    // 破棄 (cmd=2 → データ開始 16, キーB=3) → 生成 → 処理 の順。
    assert_eq!(mock.destroy_calls, vec![(2, 16, 3)]);
    let pos = |name: &str| mock.ops.iter().position(|o| o == name).unwrap();
    assert!(pos("destroy") < pos("create"));
    assert!(pos("create") < pos("process"));
    assert_eq!(track[0].bytes_allocated, 48);
    assert_eq!(track[0].data[0], 2);
    assert_eq!(track[0].data[3], 32);
    assert_eq!(&track[0].data[32..48], &e2[..]);
}

#[test]
fn merge_equal_key_copies_1n() {
    let e1 = make_entry(2, 5, 0, 32, 0, 5);
    let e2 = make_entry(1, 0, 0, 16, 0, 9);
    let mut track = vec![sector_with(&[e1, e2])];
    let mut mock = Mock::new();
    let mut output = AgentProcessOutput::default();
    run_agent_machine_1n(&mut track, Some(&[5]), &base_input(), false, &mut output, &mut mock);
    assert_eq!(mock.create_calls, 0);
    assert!(mock.destroy_calls.is_empty());
    assert_eq!(track[0].bytes_allocated, 48);
}

#[test]
fn create_with_tim_and_flipped_variants_1n() {
    // 分離法線関数あり → 生成エントリは TIM (cmd 4)、時刻 -1、法線 0 で作られ、
    // 非連続物理のため係数 0.1 で即処理される。
    let end = make_entry(1, 0, 0, 16, 0, 9);
    let mut track = vec![sector_with(&[end.clone()])];
    let mut mock = Mock::new();
    mock.sep_normal_result = true;
    mock.create_size = 48;
    mock.process_size = 48;
    let mut output = AgentProcessOutput::default();
    run_agent_machine_1n(&mut track, Some(&[5]), &base_input(), false, &mut output, &mut mock);
    assert_eq!(track[0].data[0], 4);
    assert_eq!(mock.process_dist_at_t1, vec![0.2]);
    // 非対称かつ反転 → TIM_FLIPPED (cmd 5)、係数 0.5、反転入力で処理される。
    let mut track = vec![sector_with(&[end])];
    let mut mock = Mock::new();
    mock.sep_normal_result = true;
    mock.symmetry_result = Some(AgentSymmetry::NotSymmetricAndFlipped);
    mock.create_size = 48;
    mock.process_size = 48;
    let mut output = AgentProcessOutput::default();
    run_agent_machine_1n(&mut track, Some(&[5]), &base_input(), false, &mut output, &mut mock);
    assert_eq!(track[0].data[0], 5);
    assert_eq!(mock.process_dist_at_t1, vec![1.0]);
    assert_eq!(mock.process_flipped, vec![true]);
}

#[test]
fn tim_early_out_skips_process_1n() {
    // time=終了時刻 → 戻し時間分岐。共通計算: dist = w - (lin·n + w) = -(lin·n)。
    // lin=(0,0,-1,0), n=(0,0,1,2) → dist = 1 >= 許容誤差 0.1 → 早期終了。
    let e = make_tim_entry(4, 1.0, Vec4::new(0.0, 0.0, 1.0, 2.0), 0, 7);
    let mut track = vec![sector_with(&[e])];
    let mut mock = Mock::new();
    let mut input = base_input();
    input.linear_tim_info = Vec4::new(0.0, 0.0, -1.0, 0.0);
    let mut output = AgentProcessOutput::default();
    let n = run_agent_machine_1n(&mut track, None, &input, false, &mut output, &mut mock);
    assert_eq!(n, 1);
    assert!(!mock.ops.iter().any(|o| o == "process"));
    let normal = entry_separating_normal(&track[0].data[..]);
    assert_eq!(normal.w, 1.0);
    assert_eq!(entry_time_of_separating_normal(&track[0].data[..]), 1.0);
}

#[test]
fn tim_no_continuous_processes_at_t1_1n() {
    // time が開始と終了の間 + 非連続物理 → dist = minSeparation * 0.1 = 0.2、
    // 法線は (0,0,0,0.2) に初期化されて処理される。
    let e = make_tim_entry(4, 0.5, Vec4::new(9.0, 9.0, 9.0, 9.0), 0, 7);
    let mut track = vec![sector_with(&[e])];
    let mut mock = Mock::new();
    let mut output = AgentProcessOutput::default();
    let n = run_agent_machine_1n(&mut track, None, &base_input(), false, &mut output, &mut mock);
    assert_eq!(n, 0);
    assert_eq!(mock.process_dist_at_t1, vec![0.2]);
    assert_eq!(mock.process_sep_w, vec![0.2]);
    assert_eq!(entry_time_of_separating_normal(&track[0].data[..]), 1.0);
}

#[test]
fn tim_sep_normal_recompute_1n() {
    // 連続物理あり + time が区間内 → 前回入力で分離法線を再導出する。
    // 再導出値 (0,0,1,3) と lin=0 から dist = 3 - (0+3) = 0 ではなく
    // dot4xyz1(0, n) = n.w = 3 → dist = 0 < 許容誤差 → 処理へ進む。
    let e = make_tim_entry(4, 0.5, Vec4::new(9.0, 9.0, 9.0, 9.0), 0, 7);
    let mut track = vec![sector_with(&[e])];
    let mut mock = Mock::new();
    mock.sep_normal_writes = Some(Vec4::new(0.0, 0.0, 1.0, 3.0));
    let mut input = base_input();
    input.use_continuous_physics = true;
    let mut output = AgentProcessOutput::default();
    run_agent_machine_1n(&mut track, None, &input, false, &mut output, &mut mock);
    assert_eq!(mock.sep_normal_calls, 1);
    assert_eq!(mock.process_sep_w, vec![3.0]);
    assert_eq!(mock.process_dist_at_t1, vec![0.0]);
}

#[test]
fn call_flipped_flips_contacts_and_toi_1n() {
    let e = make_entry(3, 5, 0, 32, 0, 7);
    let mut track = vec![sector_with(&[e])];
    let mut mock = Mock::new();
    mock.add_contact_on_process = true;
    mock.change_toi_on_process = true;
    let mut output = AgentProcessOutput::default();
    run_agent_machine_1n(&mut track, None, &base_input(), false, &mut output, &mut mock);
    assert_eq!(mock.process_flipped, vec![true]);
    assert_eq!(output.contact_points.len(), 1);
    assert_eq!(output.contact_points[0].flip_count, 1);
    assert!(output.toi.cache_flipped);
}

#[test]
fn call_agent_reads_pointer_1n() {
    let mut e = make_entry(6, 0, 0, 32, 0, 7);
    e[16..24].copy_from_slice(&0x1122_3344_5566_7788u64.to_le_bytes());
    let mut track = vec![sector_with(&[e])];
    let mut mock = Mock::new();
    let mut output = AgentProcessOutput::default();
    run_agent_machine_1n(&mut track, None, &base_input(), false, &mut output, &mut mock);
    assert_eq!(mock.agent_ids, vec![0x1122_3344_5566_7788]);
    assert!(!mock.ops.iter().any(|o| o == "process"));
    assert_eq!(track[0].bytes_allocated, 32);
}

#[test]
fn sector_rollover_1n() {
    // CALL 240 + CALL 240 + CALL 16 = 496 (処理関数は入力サイズをそのまま返す想定)。
    // 2 件目の後は次エントリ 16 が 240+16 <= 496-80 を満たすため、
    // セクタは [240, 256] の 2 つになる。
    let e1 = make_entry(2, 5, 0, 240, 0, 1);
    let e2 = make_entry(2, 5, 0, 240, 0, 2);
    let e3 = make_entry(2, 5, 0, 16, 0, 3);
    let mut track = vec![sector_with(&[e1, e2, e3])];
    let mut mock = Mock::new();
    mock.process_size = 0; // 0 のときは入力エントリのサイズを返す特別扱いを process 側で模す
    let mut output = AgentProcessOutput::default();
    run_agent_machine_1n(&mut track, None, &base_input(), false, &mut output, &mut mock);
    assert_eq!(track.len(), 2);
    assert_eq!(track[0].bytes_allocated, 240);
    assert_eq!(track[1].bytes_allocated, 256);
}

#[test]
fn welding_potential_and_restore_1n() {
    let e = make_entry(2, 5, 0, 32, 0, 7);
    let mut track = vec![sector_with(&[e])];
    let mut mock = Mock::new();
    mock.add_potential_on_process = true;
    let mut output = AgentProcessOutput::default();
    run_agent_machine_1n(&mut track, None, &base_input(), true, &mut output, &mut mock);
    assert_eq!(mock.potential_present_on_process, vec![true]);
    assert_eq!(mock.weld_calls, 1);
    assert!(output.potential_contacts.is_none());
}

#[test]
fn nm_pair_merge_create_and_cache() {
    let e1 = make_entry(2, 5, 0, 32, 1, 9);
    let e2 = make_entry(1, 0, 0, 16, 3, 3);
    let mut track = vec![sector_with(&[e1, e2])];
    let mut mock = Mock::new();
    let mut output = AgentProcessOutput::default();
    run_agent_machine_nm(&mut track, Some(&[(2, 0)]), &base_input(), &mut output, &mut mock);
    // 生成時に B(0) → A(2) の順で抽出し、生成エントリ配送時の抽出はキャッシュで省略される。
    // その後コピーされる既存エントリ (1,9) の配送では改めて (1,9) → (0,1) が抽出される。
    assert_eq!(mock.child_shape_calls, vec![(1, 0), (0, 2), (1, 9), (0, 1)]);
    assert!(mock.destroy_calls.is_empty());
    assert_eq!(mock.create_calls, 1);
    assert_eq!(track[0].bytes_allocated, 80);
}

#[test]
fn nm_pair_merge_destroy_uses_pair_order() {
    // 新キー (2,6) は既存 (2,5) より大きい (B 優先) → 破棄され、生成は起きない。
    let e1 = make_entry(2, 5, 0, 16, 2, 5);
    let mut track = vec![sector_with(&[e1])];
    let mut mock = Mock::new();
    let mut output = AgentProcessOutput::default();
    run_agent_machine_nm(&mut track, Some(&[(2, 6)]), &base_input(), &mut output, &mut mock);
    assert_eq!(mock.destroy_calls, vec![(2, 16, 5)]);
    assert_eq!(mock.create_calls, 0);
    assert_eq!(track[0].bytes_allocated, 0);
}

#[test]
fn nm_tim_flipped_factor_and_flip() {
    // TIM_FLIPPED + 非連続物理 → dist = minSeparation * 0.5 = 1.0、反転入力で処理され、
    // 新規接触点と toi が反転される。
    let e = make_tim_entry(5, 0.5, Vec4::new(9.0, 9.0, 9.0, 9.0), 0, 7);
    let mut track = vec![sector_with(&[e])];
    let mut mock = Mock::new();
    mock.add_contact_on_process = true;
    mock.change_toi_on_process = true;
    let mut output = AgentProcessOutput::default();
    run_agent_machine_nm(&mut track, None, &base_input(), &mut output, &mut mock);
    assert_eq!(mock.process_dist_at_t1, vec![1.0]);
    assert_eq!(mock.process_flipped, vec![true]);
    assert_eq!(output.contact_points[0].flip_count, 1);
    assert!(output.toi.cache_flipped);
}
