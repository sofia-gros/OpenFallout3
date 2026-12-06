//! b01b テスト。期待値は各本体の計算トレースだけから導いた。
use super::*;
use crate::reatk_b1_420000b::chain::Chain;

// ---------- 0x0043bb60 form_can_apply ----------

#[derive(Default)]
struct FormMock {
    found: u32,
    bits: u32,
    apply28_result: bool,
    apply34_result: bool,
    calls: Vec<String>,
}
impl FormSeam for FormMock {
    fn find_target(&mut self, index: i32) -> u32 {
        self.calls.push(format!("find({index})"));
        self.found
    }
    fn test_bit(&self, bit: u32) -> bool {
        (self.bits >> bit) & 1 == 1
    }
    fn apply_slot28(&mut self, _t: u32) -> bool {
        self.calls.push("apply28".into());
        self.apply28_result
    }
    fn apply_slot34(&mut self, _t: u32) -> bool {
        self.calls.push("apply34".into());
        self.apply34_result
    }
}
struct TargetMock {
    check_result: bool,
    check_calls: u32,
}
impl TargetSeam for TargetMock {
    fn check(&mut self) -> bool {
        self.check_calls += 1;
        self.check_result
    }
}

#[test]
fn apply_no_target_is_false_without_calls() {
    let mut form = FormMock::default();
    let mut tgt = TargetMock { check_result: false, check_calls: 0 };
    assert!(!form_can_apply(0, &mut form, &mut tgt));
    assert!(form.calls.is_empty());
    assert_eq!(tgt.check_calls, 0);
}

#[test]
fn apply_found_differs_short_circuits_check_and_needs_bit1() {
    // found != target: check は呼ばれない。bit1 が無ければ false。
    let mut form = FormMock { found: 9, ..Default::default() };
    let mut tgt = TargetMock { check_result: true, check_calls: 0 };
    assert!(!form_can_apply(5, &mut form, &mut tgt));
    assert_eq!(tgt.check_calls, 0);
    // bit1 あり・bit0 なし・bit5 なし → apply28
    let mut form = FormMock { found: 9, bits: 0b10, apply28_result: true, ..Default::default() };
    assert!(form_can_apply(5, &mut form, &mut tgt));
    assert_eq!(form.calls, vec!["find(-1)".to_string(), "apply28".to_string()]);
}

#[test]
fn apply_found_same_and_check_false_skips_bit1_gate() {
    // found == target で check()==false: bit1 ゲートを素通りし bit0 で apply34
    let mut form = FormMock { found: 5, bits: 0b01, apply34_result: true, ..Default::default() };
    let mut tgt = TargetMock { check_result: false, check_calls: 0 };
    assert!(form_can_apply(5, &mut form, &mut tgt));
    assert_eq!(tgt.check_calls, 1);
    assert_eq!(form.calls.last().unwrap(), "apply34");
}

#[test]
fn apply_bit5_blocks_when_bit0_clear() {
    let mut form = FormMock { found: 5, bits: 0b100010, ..Default::default() };
    let mut tgt = TargetMock { check_result: false, check_calls: 0 };
    assert!(!form_can_apply(5, &mut form, &mut tgt));
    assert_eq!(form.calls, vec!["find(-1)".to_string()]);
}

// ---------- 0x0043bf10 place_reference ----------

#[derive(Default)]
struct PlaceMock {
    cell_result: u32,
    extra: u32,
    created: u32,
    calls: Vec<String>,
}
impl PlaceWorld for PlaceMock {
    fn cell_at(&mut self, x: i32, y: i32) -> u32 {
        self.calls.push(format!("cell_at({x},{y})"));
        self.cell_result
    }
    fn player_cell(&mut self) {
        self.calls.push("player_cell".into());
    }
    fn world_extra(&mut self) -> u32 {
        self.calls.push("world_extra".into());
        self.extra
    }
}
impl PlaceSeams for PlaceMock {
    fn build_matrix(&mut self, z: f32, y: f32, x: f32) -> [f32; 9] {
        self.calls.push(format!("matrix({z},{y},{x})"));
        [0.0; 9]
    }
    fn create_ref(&mut self, form: u32, a: i32, b: i32, cell: u32, _pos: [f32; 3], _m: [f32; 9]) -> u32 {
        self.calls.push(format!("create({form},{a},{b},{cell})"));
        self.created
    }
    fn ref_set_flag(&mut self, r: u32, flag: bool) {
        self.calls.push(format!("set_flag({r},{flag})"));
    }
    fn ref_extra_add(&mut self, r: u32, extra: u32) {
        self.calls.push(format!("extra_add({r},{extra})"));
    }
}

#[test]
fn place_rejects_wrong_type_and_null_form() {
    let mut mock = PlaceMock::default();
    let mut world = PlaceMock::default();
    assert_eq!(place_reference(0, 0x51, [0.0; 3], [0.0; 3], 7, Some(&mut world), |v| v as i32, &mut mock), 0);
    assert_eq!(place_reference(3, 0x50, [0.0; 3], [0.0; 3], 7, Some(&mut world), |v| v as i32, &mut mock), 0);
    assert!(mock.calls.is_empty() && world.calls.is_empty());
}

#[test]
fn place_with_world_missing_cell_calls_player_and_marks_ref() {
    let mut seams = PlaceMock { created: 42, ..Default::default() };
    let mut world = PlaceMock { cell_result: 0, extra: 77, ..Default::default() };
    // 座標 8192.0 → int 8192 → >>12 = 2
    let r = place_reference(3, 0x51, [8192.0, 4096.0, 0.0], [1.0, 2.0, 3.0], 7, Some(&mut world), |v| v as i32, &mut seams);
    assert_eq!(r, 42);
    assert_eq!(world.calls, vec!["cell_at(2,1)".to_string(), "player_cell".to_string(), "world_extra".to_string()]);
    assert_eq!(
        seams.calls,
        vec![
            "matrix(3,2,1)".to_string(),
            "create(3,0,0,0)".to_string(),
            "set_flag(42,true)".to_string(),
            "extra_add(42,77)".to_string(),
        ]
    );
}

#[test]
fn place_without_world_uses_given_cell_and_no_marking() {
    let mut seams = PlaceMock { created: 9, ..Default::default() };
    let r = place_reference(3, 0x51, [0.0; 3], [0.0; 3], 7, None::<&mut PlaceMock>, |v| v as i32, &mut seams);
    assert_eq!(r, 9);
    assert_eq!(seams.calls, vec!["matrix(0,0,0)".to_string(), "create(3,0,0,7)".to_string()]);
}

// ---------- 0x0042b6e0 process_all_items ----------

#[test]
fn process_zero_count_calls_nothing_and_false() {
    let chain = Chain::from_items(vec![1, 2]);
    let mut ctx = 0i32;
    let mut calls = Vec::new();
    let r = process_all_items(&chain, 0, &mut ctx, &mut |item| {
        calls.push(item);
        true
    });
    assert!(!r);
    assert!(calls.is_empty());
    assert_eq!(ctx, 0);
}

#[test]
fn process_calls_every_nonnull_even_after_false() {
    let chain = Chain::from_items(vec![1, 0, 2]);
    let mut ctx = 0i32;
    let mut calls = Vec::new();
    let r = process_all_items(&chain, 3, &mut ctx, &mut |item| {
        calls.push(item);
        item != 1 // 最初の item で false になるが残りも呼ばれる
    });
    assert!(!r);
    assert_eq!(calls, vec![1, 2]);
}

#[test]
fn process_all_true_is_true() {
    let chain = Chain::from_items(vec![4, 5]);
    let mut ctx = 0i32;
    assert!(process_all_items(&chain, 2, &mut ctx, &mut |_| true));
}

// ---------- 0x00437c70 add_key_node ----------

fn objs(n: usize) -> Vec<RefCounted> {
    (0..n).map(|_| RefCounted { ref_count: 0, delete_this_calls: 0 }).collect()
}

#[test]
fn key_node_null_key_noop() {
    let mut nodes = Vec::new();
    let mut head = 0u32;
    let mut o = objs(2);
    add_key_node(&mut nodes, &mut head, &mut o, 0, &mut |k| k + 10);
    assert!(nodes.is_empty() && head == 0);
}

#[test]
fn key_node_new_prepends_and_fills_values() {
    let mut nodes = Vec::new();
    let mut head = 0u32;
    let mut o = objs(3);
    add_key_node(&mut nodes, &mut head, &mut o, 1, &mut |k| k + 1);
    assert_eq!(head, 1);
    assert_eq!(nodes[0].key, 1);
    assert_eq!(nodes[0].next, 0);
    // values[0]=key(1)、values[1..3]=derive(1)=2
    assert_eq!(nodes[0].values, [1, 2, 2]);
    // key は node->key と values[0] の2回 incref、derive 結果は2回 incref
    assert_eq!(o[0].ref_count, 2);
    assert_eq!(o[1].ref_count, 2);
    // 既存キーの再追加は無変化
    add_key_node(&mut nodes, &mut head, &mut o, 1, &mut |k| k + 1);
    assert_eq!(nodes.len(), 1);
    assert_eq!(o[0].ref_count, 2);
}

#[test]
fn key_node_second_key_prepends() {
    let mut nodes = Vec::new();
    let mut head = 0u32;
    let mut o = objs(4);
    add_key_node(&mut nodes, &mut head, &mut o, 1, &mut |k| k + 2);
    add_key_node(&mut nodes, &mut head, &mut o, 2, &mut |k| k + 2);
    assert_eq!(head, 2);
    assert_eq!(nodes[1].next, 1);
    assert_eq!(nodes[1].key, 2);
}

// ---------- 0x00430ff0 construct_registered_form ----------

#[test]
fn registered_form_creates_registry_once_and_registers() {
    let mut reg: Option<FormRegistryState> = None;
    let f1 = construct_registered_form(&mut reg, 10, 7, 2.5);
    assert_eq!(f1.id, 7);
    assert_eq!(f1.value, 2.5);
    assert_eq!(f1.vtable, VtableTag::RegisteredForm);
    let r = reg.as_ref().unwrap();
    assert!(r.created);
    assert_eq!(r.registered, vec![10]);
    let _f2 = construct_registered_form(&mut reg, 11, 8, 1.0);
    let r = reg.as_ref().unwrap();
    assert_eq!(r.registered, vec![10, 11]);
}
