//! トレースだけから書いた期待値 (後半)。
use fo3_gamebryo_core::reatk_b1_aa0000c::m04::*;
use fo3_gamebryo_core::reatk_b1_aa0000c::m06::*;
use fo3_gamebryo_core::reatk_b1_aa0000c::m07::*;
use fo3_gamebryo_core::reatk_b1_aa0000c::m08::*;
use fo3_gamebryo_core::reatk_b1_aa0000c::m09::*;
use std::collections::HashMap;

#[test]
fn reflect_identity_plane() {
    // 法線 (0,0,1)・定数 0 の平面。方向 (1,0,0) は伸縮で (1,0,0)、
    // 反射で (-1,0,0) になるはず (法線・v=0 のため法線項は消え -v)。
    let rot: [f32; 9] = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
    let mut out_rot = [0.0f32; 9];
    let mut out_trans = [0.0f32; 3];
    let mut out_scale = 0.0f32;
    let mut frustum_calls = 0;
    let mut set_frustum = || frustum_calls += 1;
    let mut update = |t: f32, flags: [bool; 5]| {
        assert_eq!(t, 0.0);
        assert_eq!(flags, [false; 5]);
    };
    reflect_camera(
        rot,
        [0.0, 0.0, 2.0],
        -3.0,
        [0.0, 0.0, 1.0],
        0.0,
        &mut out_rot,
        &mut out_trans,
        &mut out_scale,
        &mut set_frustum,
        &mut update,
    );
    assert_eq!(out_trans, [0.0, 0.0, -2.0]);
    assert_eq!(out_scale, 3.0);
    assert_eq!(frustum_calls, 1);
    // 新方向は列0: v=(-1,0,0) を伸縮 (d=1) しても同じ、反射は -v = (1,0,0)。
    assert_eq!([out_rot[0], out_rot[1], out_rot[2]], [1.0, 0.0, 0.0]);
}

#[test]
fn save_state_order_and_sum() {
    let state = SaveState { red: 1.0, green: 2.0, blue: 3.0, alpha: 4.0, threshold: 5.0, blend_mode: 6.0 };
    let mut writer = Writer::default();
    let mut base = || {};
    let mut written: Vec<f32> = Vec::new();
    let mut write = |bytes: &[u8; 4], _n: u32, _w: &mut u32, _c: u32| {
        written.push(f32::from_le_bytes(*bytes));
        4u32
    };
    let mut colors: Vec<u8> = Vec::new();
    let mut save_color = |i: u8| colors.push(i);
    save_state(&state, &mut writer, &mut base, &mut write, &mut save_color);
    assert_eq!(written, vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
    assert_eq!(writer.bytes_written, 24);
    assert_eq!(colors, vec![0, 1, 2]);
}

#[test]
fn attach_decide_flag_paths() {
    use std::cell::RefCell;
    use std::rc::Rc;
    let host = AttachHost { fade_index: 0, has_extra: true, ctrl_present: true, ctrl_empty: false };
    let run = |host: &AttachHost, flags: u32, test_result: bool| -> Vec<&'static str> {
        let log = Rc::new(RefCell::new(Vec::new()));
        let l = log.clone();
        let mut attach = move |_o: u32| l.borrow_mut().push("attach");
        let l = log.clone();
        let mut fallback = move |_o: u32| l.borrow_mut().push("fallback");
        let mut state = || 10i32;
        let mut test = move |_o: u32| test_result;
        let l = log.clone();
        let mut restore = move |s: i32| {
            assert_eq!(s, 10);
            l.borrow_mut().push("restore");
        };
        attach_decide(host, 7, flags, &mut attach, &mut fallback, &mut state, &mut test, &mut restore);
        let out = log.borrow().clone();
        out
    };
    // フラグ無し・制御あり・追加物あり -> 制御判定経由で付着。
    assert_eq!(run(&host, 0, true), vec!["attach", "restore"]);
    // 指標1は無条件付着、指標2は何もしない。
    assert_eq!(run(&AttachHost { fade_index: 1, ..host }, 0, false), vec!["attach"]);
    assert_eq!(run(&AttachHost { fade_index: 2, ..host }, 0, false), Vec::<&str>::new());
    // 0x1000 があり 0x100000 が無ければ付着。両方あれば付着しない。
    assert_eq!(run(&host, 0x1000, false), vec!["attach"]);
    assert_eq!(run(&host, 0x1000 | 0x100000, false), Vec::<&str>::new());
}

#[test]
fn build_circle_first_points() {
    let mut create = |count: u16,
                      points: &[[f32; 3]],
                      colors: Option<&[[f32; 4]]>,
                      a: i32,
                      b: i32,
                      c: i32,
                      flags: &[u8]| {
        assert_eq!(count, 4);
        assert_eq!((a, b, c), (0, 1, 0));
        assert!(colors.is_none());
        assert_eq!(flags, &[1, 1, 1, 1]);
        assert_eq!(points[0], [0.0, 2.0, 0.0]);
        assert!((points[1][0] - 2.0).abs() < 1e-5);
        assert!(points[1][1].abs() < 1e-5);
        99u32
    };
    assert_eq!(build_circle_points(2.0, 4, None, &mut create), 99);
}

struct FakeScan {
    words: HashMap<u32, u32>,
    keys: HashMap<u32, i64>,
    nexts: HashMap<u32, u32>,
    assigned: Vec<u32>,
}
impl ScanMemory for FakeScan {
    fn bucket_word(&mut self, addr: u32) -> u32 {
        *self.words.get(&addr).unwrap_or(&0)
    }
    fn node_key(&mut self, node: u32) -> i64 {
        *self.keys.get(&node).unwrap_or(&0)
    }
    fn node_next(&mut self, node: u32) -> u32 {
        *self.nexts.get(&node).unwrap_or(&0)
    }
    fn assign_data(&mut self, node: u32) {
        self.assigned.push(node);
    }
    fn copy_key(&mut self, key: i64, out: &mut i64) {
        *out = key;
    }
}

#[test]
fn scanner_finds_unmarked_node() {
    let mut mem = FakeScan {
        words: [(0x1000, 0x2000)].into_iter().collect(),
        keys: [(0x2000, -7)].into_iter().collect(),
        nexts: [(0x2000, 0)].into_iter().collect(),
        assigned: Vec::new(),
    };
    let mut scanner = Scanner { buckets_addr: 0x1000, ..Default::default() };
    let mut key = 0i64;
    assert!(scanner.scan_first(0, &mut key, &mut mem));
    assert_eq!(key, -7);
    assert_eq!(mem.assigned, vec![0x2000]);
    assert_eq!(scanner.second_buffer, 0);
}

#[test]
fn scanner_empty_bucket() {
    let mut mem = FakeScan {
        words: HashMap::new(),
        keys: HashMap::new(),
        nexts: HashMap::new(),
        assigned: Vec::new(),
    };
    let mut scanner = Scanner { buckets_addr: 0x1000, ..Default::default() };
    let mut key = 0i64;
    assert!(!scanner.scan_first(3, &mut key, &mut mem));
}

struct FakeTable {
    tags: HashMap<u32, u32>,
    nexts: HashMap<u32, u32>,
    payloads: HashMap<u32, u32>,
    cleanups: u32,
}
impl TableMemory for FakeTable {
    fn tag(&mut self, addr: u32) -> u32 {
        *self.tags.get(&addr).unwrap_or(&0)
    }
    fn node_next(&mut self, node: u32) -> u32 {
        *self.nexts.get(&node).unwrap_or(&0)
    }
    fn node_payload(&mut self, node: u32) -> u32 {
        *self.payloads.get(&node).unwrap_or(&0)
    }
    fn node_key(&mut self, node: u32) -> (u32, u32) {
        (node, node + 1)
    }
    fn set_payload_object(&mut self, node: u32, object: u32) {
        self.payloads.insert(node, object);
    }
    fn cas_link(&mut self, addr: u32, exchange: u32, comparand: u32) -> u32 {
        let old = self.tag(addr);
        if old == comparand {
            self.tags.insert(addr, exchange);
        }
        old
    }
    fn cleanup(&mut self) {
        self.cleanups += 1;
    }
    fn compare_key(&mut self, k0: u32, _k1: u32, a: u32, _b: u32) -> bool {
        k0 == a
    }
    fn result_key(&mut self, k0: u32, _k1: u32, a: u32, _b: u32) -> bool {
        k0 == a
    }
}

#[test]
fn search_value_hit_and_miss() {
    let mut mem = FakeTable {
        tags: [(0x500, 0x600)].into_iter().collect(),
        nexts: [(0x600, 0)].into_iter().collect(),
        payloads: [(0x600, 42)].into_iter().collect(),
        cleanups: 0,
    };
    let mut st = SearchState { buckets_addr: 0x500, threshold: 99, ..Default::default() };
    let mut hz = Hazards::default();
    assert!(search_value(&mut st, &mut hz, 0, 42, &mut mem));
    let mut st2 = SearchState { buckets_addr: 0x500, threshold: 99, ..Default::default() };
    assert!(!search_value(&mut st2, &mut hz, 1, 42, &mut mem));
}

#[test]
fn search_key_result() {
    let mut mem = FakeTable {
        tags: [(0x500, 0x600)].into_iter().collect(),
        nexts: [(0x600, 0)].into_iter().collect(),
        payloads: HashMap::new(),
        cleanups: 0,
    };
    let mut st = SearchState { buckets_addr: 0x500, threshold: 99, ..Default::default() };
    let mut hz = Hazards::default();
    assert!(search_key(&mut st, &mut hz, 0, 0x600, 0x601, &mut mem));
    let mut st2 = SearchState { buckets_addr: 0x500, threshold: 99, ..Default::default() };
    assert!(!search_key(&mut st2, &mut hz, 0, 0x999, 0x601, &mut mem));
}

#[test]
fn insert_existing_no_replace() {
    let mut owner = InsertOwner { prev_next_addr: 0x900, left: 0x600, out1: 5, out2: 6, out3: 7 };
    let mut tls = 3i32;
    let mut deleted: Vec<u32> = Vec::new();
    let mut io = InsertIo {
        search: &mut |_i: i32, _k: (u32, u32)| true,
        make_key: &mut |_k: (u32, u32)| 0i64,
        create_node: &mut |_k: i64, _v: u32| 0u32,
        delete_node: &mut |n: u32| deleted.push(n),
        assign_left: &mut |_l: u32, _v: u32| panic!("must not assign"),
        set_node_next: &mut |_n: u32, _x: u32| {},
        cas: &mut |_a: u32, _e: i32, _c: i32| 0i32,
        done: &mut || {},
    };
    assert!(!insert_entry(&mut owner, 0, (1, 2), 9, false, &mut tls, &mut io));
    assert_eq!(tls, 3);
    assert_eq!((owner.out1, owner.out2, owner.out3), (0, 0, 0));
    assert_eq!(deleted, vec![0]);
}

#[test]
fn insert_new_success() {
    let mut owner = InsertOwner { prev_next_addr: 0x900, left: 0x603, out1: 1, out2: 1, out3: 1 };
    let mut tls = 0i32;
    let mut done_calls = 0;
    let mut next_written: Vec<(u32, u32)> = Vec::new();
    let mut io = InsertIo {
        search: &mut |_i: i32, _k: (u32, u32)| false,
        make_key: &mut |k: (u32, u32)| (k.0 as i64) << 32 | k.1 as i64,
        create_node: &mut |_k: i64, _v: u32| 0x700u32,
        delete_node: &mut |_n: u32| {},
        assign_left: &mut |_l: u32, _v: u32| {},
        set_node_next: &mut |n: u32, x: u32| next_written.push((n, x)),
        cas: &mut |addr: u32, exchange: i32, comparand: i32| {
            assert_eq!(addr, 0x900);
            assert_eq!(exchange, 0x700);
            assert_eq!(comparand, 0x602);
            comparand
        },
        done: &mut || done_calls += 1,
    };
    assert!(insert_entry(&mut owner, 0, (1, 2), 9, false, &mut tls, &mut io));
    assert_eq!(done_calls, 1);
    assert_eq!(next_written, vec![(0x700, 0x602)]);
    assert_eq!(tls, 0);
}
