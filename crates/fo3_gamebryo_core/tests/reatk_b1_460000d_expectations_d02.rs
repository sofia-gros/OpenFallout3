//! d02 のトレース期待値（本体トレースだけから実装より先に記述）。
//! 対象: 0x00464330, 0x0046f470, 0x004613b0。
use fo3_gamebryo_core::reatk_b1_460000d::d02::*;
use fo3_gamebryo_core::reatk_b1_460000d::d02b::*;
use std::cell::RefCell;
use std::rc::Rc;

// ---------- 0x00464330 ----------

#[derive(Default)]
struct AnimRec {
    log: Vec<String>,
    queue: bool,
    lookup_results: Vec<bool>,
    models: Vec<Option<ModelInfo>>,
    sequence: Option<usize>,
    anim_seq: Option<usize>,
}

impl LoadAnimSeams for AnimRec {
    fn find_node(&mut self, _root: usize, name: &str, recursive: bool) -> Option<usize> {
        self.log.push(format!("find:{name}:{recursive}"));
        Some(name.len())
    }
    fn make_manager(&mut self, root: usize, cumulative: bool) -> usize {
        self.log.push(format!("manager:{root}:{cumulative}"));
        42
    }
    fn can_queue(&mut self) -> bool {
        self.log.push("can_queue".into());
        self.queue
    }
    fn load_model(&mut self, file: &str) -> Option<ModelInfo> {
        self.log.push(format!("load:{file}"));
        self.models.pop().flatten()
    }
    fn register_model(&mut self, model: usize, queue: bool) {
        self.log.push(format!("register:{model}:{queue}"));
    }
    fn free_file(&mut self, file: &str) {
        self.log.push(format!("free:{file}"));
    }
    fn seq_lookup(&mut self, key: u16) -> Option<usize> {
        self.log.push(format!("lookup:{key}"));
        let ok = self.lookup_results.pop().unwrap_or(false);
        if ok { self.sequence } else { None }
    }
    fn get_sequence(&mut self, _base: usize, index: i32) -> Option<usize> {
        self.log.push(format!("get_seq:{index}"));
        self.anim_seq
    }
    fn seq_activate(&mut self, seq: usize, priority: i32, start_over: i32, weight: f32, ease_in: f32, time_sync: i32, dest_frame: i32) {
        self.log.push(format!("activate:{seq}:{priority}:{start_over}:{weight}:{ease_in}:{time_sync}:{dest_frame}"));
    }
    fn seq_deactivate(&mut self, seq: usize, ease_out: f32, transition: bool) {
        self.log.push(format!("deactivate:{seq}:{ease_out}:{transition}"));
    }
    fn node_update(&mut self, root: usize, time: f32, controllers: bool) {
        self.log.push(format!("update:{root}:{time}:{controllers}"));
    }
}

fn names8() -> [Option<String>; 8] {
    [Some("a".into()), None, Some("ccc".into()), None, None, None, None, None]
}

fn file_list(items: &[&str]) -> FileList {
    let mut head: Option<FileList> = None;
    for it in items.iter().rev() {
        head = Some(FileList { item: Some(it.to_string()), next: head.map(Box::new) });
    }
    head.unwrap()
}

#[test]
fn anim_null_args_return_false_and_restore_tag() {
    let mut st = AnimationState::default();
    let mut rec = AnimRec::default();
    let mut tag = 7;
    let mut done = |_: &FileList| true;
    let r = load_animation(&mut st, None, Some(AnimNode::default()), Some(3), false, &names8(), [[0.0; 3]; 3], &mut rec, &mut tag, &mut done);
    assert!(!r);
    assert_eq!(tag, 7);
    assert!(st.attached_reference.is_none());
}

#[test]
fn anim_existing_sequence_returns_false_after_attach() {
    let mut st = AnimationState { has_sequences: true, ..Default::default() };
    let mut rec = AnimRec { lookup_results: vec![true], sequence: Some(5), ..Default::default() };
    let mut tag = 0;
    let mut done = |_: &FileList| true;
    let files = file_list(&["x.kf"]);
    let r = load_animation(&mut st, Some(files), Some(AnimNode::default()), Some(9), false, &names8(), [[0.0; 3]; 3], &mut rec, &mut tag, &mut done);
    assert!(!r);
    assert_eq!(st.attached_reference, Some(9));
    assert_eq!(rec.log, vec!["lookup:0"]);
}

#[test]
fn anim_happy_path_full_trace() {
    let mut st = AnimationState { has_sequences: true, object_node: Some(AnimNode { id: 77, ..Default::default() }), ..Default::default() };
    let mut rec = AnimRec {
        queue: true,
        // 最終 lookup が先に pop される: [final=true, entry=false]
        lookup_results: vec![true, false],
        sequence: Some(5),
        anim_seq: Some(6),
        // load は pop 順: 2番目のファイルから
        models: vec![None, Some(ModelInfo { id: 11, has_controller_sequence: true })],
        ..Default::default()
    };
    let mut tag = 1;
    let mut calls = 0usize;
    let mut done = move |_: &FileList| { calls += 1; calls > 2 };
    let files = file_list(&["f1.kf", "f2.kf"]);
    let root = AnimNode { id: 3, flags: 0b111, ..Default::default() };
    let ident = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let r = load_animation(&mut st, Some(files), Some(root), Some(9), true, &names8(), ident, &mut rec, &mut tag, &mut done);
    assert!(r);
    assert_eq!(tag, 1);
    assert_eq!(st.root.as_ref().unwrap().flags, 0b101);
    assert_eq!(st.nodes[0], Some(1));
    assert_eq!(st.nodes[2], Some(3));
    assert_eq!(st.controller_manager, Some(42));
    assert_eq!(st.object_node.as_ref().unwrap().local_rotate, ident);
    let log = &rec.log;
    assert!(log.contains(&"register:11:true".to_string()));
    assert!(log.contains(&"free:f1.kf".to_string()) && log.contains(&"free:f2.kf".to_string()));
    assert!(log.contains(&"activate:6:100:1:1:0:0:0".to_string()), "{log:?}");
    assert!(log.contains(&"update:3:0:true".to_string()));
    assert!(log.contains(&"deactivate:6:0:false".to_string()));
}

#[test]
fn anim_no_activate_skips_activation() {
    let mut st = AnimationState { has_sequences: true, ..Default::default() };
    let mut rec = AnimRec { lookup_results: vec![true, false], sequence: Some(5), anim_seq: Some(6), ..Default::default() };
    let mut tag = 0;
    let mut done = |_: &FileList| true;
    let r = load_animation(&mut st, Some(file_list(&["only.kf"])), Some(AnimNode::default()), Some(1), false, &names8(), [[0.0; 3]; 3], &mut rec, &mut tag, &mut done);
    assert!(r);
    assert!(!rec.log.iter().any(|l| l.starts_with("activate")));
}

// ---------- 0x0046f470 ----------

fn water(shape: Option<WaterGeom>) -> Option<WaterData> {
    Some(WaterData { has_root: true, root_valid: true, shape })
}

#[test]
fn cell_count_dedupes_across_nodes_and_erases_per_node() {
    let mut owner = CellOwner::default();
    let cell = vec![
        Some(vec![CellItem { id: 1, ref_id: 100 }, CellItem { id: 2, ref_id: 200 }]),
        Some(vec![CellItem { id: 1, ref_id: 100 }, CellItem { id: 3, ref_id: 100 }]),
        None,
    ];
    count_cell_references(&mut owner, &cell, 100, &[]);
    // data マップは全ノード通しで保持: id1 は1回、id3 は1回。id2 は ref 不一致。
    assert_eq!(owner.count24, 2);
    // items を持つノードは2つ → erase は2回。items 無しノードでは呼ばれない。
    assert_eq!(owner.erase_calls, 2);
}

#[test]
fn cell_water_size_sums_present_streams_and_stops_at_null_data() {
    let mut owner = CellOwner::default();
    let g = WaterGeom { vertex_count: 10, has_vertices: true, has_colors: true, has_normals: false, has_textures: true };
    // 10*12 + 10*16 + 10*8 = 360
    let waters = vec![water(Some(g)), None, water(Some(g))];
    count_cell_references(&mut owner, &[], 100, &waters);
    assert_eq!(owner.total30, 360);
}

#[test]
fn cell_water_invalid_root_and_missing_shape_skipped() {
    let mut owner = CellOwner::default();
    let g = WaterGeom { vertex_count: 4, has_vertices: true, has_colors: false, has_normals: true, has_textures: false };
    let waters = vec![
        Some(WaterData { has_root: false, root_valid: false, shape: Some(g) }),
        Some(WaterData { has_root: true, root_valid: false, shape: Some(g) }),
        Some(WaterData { has_root: true, root_valid: true, shape: None }),
        Some(WaterData { has_root: true, root_valid: true, shape: Some(g) }),
    ];
    count_cell_references(&mut owner, &[], 100, &waters);
    assert_eq!(owner.total30, 4 * 12 + 4 * 12);
}

// ---------- 0x004613b0 ----------

#[derive(Default)]
struct DtorRec {
    log: Rc<RefCell<Vec<String>>>,
}

impl DtorSeams for DtorRec {
    fn cleanup(&mut self) { self.log.borrow_mut().push("cleanup".into()); }
    fn registry_remove(&mut self) { self.log.borrow_mut().push("registry_remove".into()); }
    fn cast_query(&mut self, _obj: usize, token: usize) -> Option<usize> {
        self.log.borrow_mut().push(format!("cast:{token}"));
        if token == TOKEN_A { Some(501) } else { None }
    }
    fn release_from(&mut self, obj: usize, target: usize) { self.log.borrow_mut().push(format!("release_from:{obj}:{target}")); }
    fn anim_set_ease(&mut self, anim: usize, value: f32) { self.log.borrow_mut().push(format!("ease:{anim}:{value}")); }
    fn anim_stop(&mut self, anim: usize) { self.log.borrow_mut().push(format!("stop:{anim}")); }
    fn inner_check(&mut self, obj: usize) -> bool { self.log.borrow_mut().push(format!("check:{obj}")); true }
    fn kill_value(&mut self, val: usize, arg: i32) { self.log.borrow_mut().push(format!("kill:{val}:{arg}")); }
    fn item_release(&mut self, item: usize) { self.log.borrow_mut().push(format!("item_release:{item}")); }
    fn free_mem(&mut self, item: Option<usize>) { self.log.borrow_mut().push(format!("free:{item:?}")); }
}

#[test]
fn dtor_full_order_and_refcount_delete() {
    let mut st = DtorState {
        obj08: Some(10),
        anim: Some(AnimPtr { obj: RefObj { id: 20, ref_count: 1, deleted: false }, inner2c: Some(RefObj { id: 21, ref_count: 5, deleted: false }) }),
        map: Some(vec![(1, Some(31)), (2, None), (3, Some(33))]),
        items104: vec![ListNode { item: Some(41) }, ListNode { item: None }],
        field0c: 99,
        list128: vec![ListNode { item: Some(51) }, ListNode { item: Some(52) }],
        ..Default::default()
    };
    let mut rec = DtorRec::default();
    destroy(&mut st, &mut rec, TOKEN_A, TOKEN_B);
    let log = rec.log.borrow();
    assert_eq!(log[0], "cleanup");
    assert_eq!(log[1], "registry_remove");
    assert!(log.contains(&"cast:4096".to_string()) || log.contains(&format!("cast:{}", TOKEN_A)));
    assert!(log.contains(&"release_from:10:501".to_string()));
    assert!(log.contains(&"ease:20:0".to_string()));
    assert!(log.contains(&"stop:20".to_string()));
    assert!(log.contains(&"release_from:21:20".to_string()));
    assert!(log.contains(&"kill:31:1".to_string()) && log.contains(&"kill:33:1".to_string()));
    assert!(log.contains(&"item_release:41".to_string()));
    assert!(log.contains(&"free:Some(51)".to_string()) && log.contains(&"free:Some(52)".to_string()));
    drop(log);
    assert!(st.anim.is_none());
    assert!(st.map.is_none());
    assert_eq!(st.field0c, 0);
    assert!(st.list104_cleared && st.list128_cleared);
}

#[test]
fn dtor_without_anim_skips_block() {
    let mut st = DtorState { field0c: 5, ..Default::default() };
    let mut rec = DtorRec::default();
    destroy(&mut st, &mut rec, TOKEN_A, TOKEN_B);
    let log = rec.log.borrow();
    assert_eq!(log.as_slice(), ["cleanup", "registry_remove"]);
    assert_eq!(st.field0c, 0);
}

#[test]
fn dtor_refcount_nonzero_keeps_object_but_clears_pointer() {
    let mut st = DtorState {
        anim: Some(AnimPtr { obj: RefObj { id: 20, ref_count: 3, deleted: false }, inner2c: None }),
        ..Default::default()
    };
    let mut rec = DtorRec::default();
    destroy(&mut st, &mut rec, TOKEN_A, TOKEN_B);
    assert!(st.anim.is_none());
    assert_eq!(st.last_anim_ref_count, Some(2));
    assert_eq!(st.last_anim_deleted, Some(false));
}
