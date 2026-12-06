//! 波B1-7b m01/m02 のトレース期待値テスト（原典本体のトレースだけから実装前に確定）。
use fo3_gamebryo_core::reatk_b1_460000b::m01::*;
use fo3_gamebryo_core::reatk_b1_460000b::m02::*;
use std::cell::RefCell;
use std::rc::Rc;

// ---------- m01 ----------

#[test]
fn a0_drains_until_empty_in_order() {
    // 0x004646a0: flag を先に読み、空でない間 item→lookup→apply→free→RemoveHead。
    let log = Rc::new(RefCell::new(Vec::new()));
    let l2 = log.clone();
    let l3 = log.clone();
    let mut seams = DrainSeams {
        check_flag: Box::new(move || { l2.borrow_mut().push("flag".to_string()); true }),
        lookup: Box::new(|item| item as i32 * 10),
        apply: Box::new(move |v, f| l3.borrow_mut().push(format!("apply{v}:{f}"))),
        free_item: Box::new(|_| {}),
        destroy_node: Box::new(|_| {}),
    };
    let list = DrainNode::chain(vec![1, 2]);
    drain_list(Some(Box::new(list)), &mut seams, &mut 0);
    let entries = log.borrow().clone();
    assert_eq!(entries[0], "flag");
    assert_eq!(entries[1], "apply10:true");
    assert_eq!(entries[2], "apply20:true");
}

#[test]
fn a0_null_list_returns_immediately() {
    let mut seams = DrainSeams {
        check_flag: Box::new(|| panic!("must not be called")),
        lookup: Box::new(|_| 0),
        apply: Box::new(|_, _| panic!("must not be called")),
        free_item: Box::new(|_| {}),
        destroy_node: Box::new(|_| {}),
    };
    let mut tag = 7;
    drain_list(None, &mut seams, &mut tag);
    assert_eq!(tag, 7);
}

#[test]
fn e0_found_in_result_table_short_circuits() {
    // 0x004776e0: table[0]!=0 なら value/values を埋めて即 return。
    let mut owner = ProbeOwner { bound: 5, slots: vec![0; 5], index_of: Box::new(|v| v) };
    let (mut value, mut values) = (0, [0; 3]);
    let found = probe_table(&[9, 1, 2, 3, 4], &mut owner, &mut value, &mut values);
    assert_eq!(found, Some(9));
    assert_eq!(value, 1);
    assert_eq!(values, [2, 3, 4]);
}

#[test]
fn e0_scans_slots_from_index_plus_one() {
    let mut owner = ProbeOwner { bound: 4, slots: vec![0, 0, 0, 77], index_of: Box::new(|v| v) };
    let (mut value, mut values) = (0, [0; 3]);
    // table[1]=1 → index=2 から走査し slots[3]=77 を見つける。
    let found = probe_table(&[0, 1, 2, 3, 4], &mut owner, &mut value, &mut values);
    assert_eq!(found, Some(77));
}

#[test]
fn e0_scan_miss_returns_none() {
    let mut owner = ProbeOwner { bound: 2, slots: vec![0, 0], index_of: Box::new(|v| v) };
    let (mut value, mut values) = (0, [0; 3]);
    let found = probe_table(&[0, 0, 0, 0, 0], &mut owner, &mut value, &mut values);
    assert_eq!(found, None);
}

#[test]
fn d0_negative_base_count_is_true() {
    // 0x0047e9d0: 一致フォームの base count が負なら即 true。
    let inv = Inventory {
        container: Some(vec![Some(ContainerEntry { count: -3, form: 0 })]),
        forms: vec![Form { ref_id: 42 }],
        entries: vec![],
        extra_form: Box::new(|_| None),
    };
    assert!(has_ref_id(&inv, 42));
    assert!(!has_ref_id(&inv, 43));
}

#[test]
fn d0_extra_list_match_is_true() {
    let inv = Inventory {
        container: Some(vec![]),
        forms: vec![Form { ref_id: 7 }],
        entries: vec![Some(InvEntry { form: 0, count_delta: 0, extras: vec![Some(0)] })],
        extra_form: Box::new(|_| Some(0)),
    };
    assert!(has_ref_id(&inv, 7));
}

#[test]
fn b860_disposes_all_cells_then_marks_done() {
    // 0x0047b860: x 外側・y 内側、dim*x+y 順に obj 処理→cell 処理。done 後は無動作。
    let log = Rc::new(RefCell::new(Vec::new()));
    let l2 = log.clone();
    let l3 = log.clone();
    let l4 = log.clone();
    let mut grid = GridDispose {
        dim: 2,
        cells: vec![Some(10), None, Some(30), Some(40)],
        done: false,
        cell_object: Box::new(move |c| { l2.borrow_mut().push(format!("obj{c}")); c + 1 }),
        object_dispose: Box::new(move |o| l4.borrow_mut().push(format!("disp{o}"))),
        cell_dispose: Box::new(move |c| l3.borrow_mut().push(format!("cell{c}"))),
    };
    grid.dispose_all(&mut 0);
    assert!(grid.done);
    assert_eq!(log.borrow().clone(), vec!["obj10", "disp11", "cell10", "obj30", "disp31", "cell30", "obj40", "disp41", "cell40"]);
    grid.dispose_all(&mut 0);
    assert_eq!(log.borrow().len(), 9);
}

#[test]
fn e90_destroy_zeroes_header_and_removes_all() {
    // 0x00474e90: header=0 の後、空になるまで remove-head seam。
    let mut owner = RefListOwner {
        header: 5,
        list: RefList { item: Some(1), next: Some(Box::new(RefList { item: Some(2), next: None })) },
    };
    let mut calls = 0;
    owner.destroy(&mut |list| {
        calls += 1;
        let next = list.next.take();
        match next {
            Some(n) => { list.item = n.item; list.next = n.next; }
            None => list.item = None,
        }
    });
    assert_eq!(owner.header, 0);
    assert_eq!(calls, 2);
    assert!(owner.list.is_empty());
}

// ---------- m02 ----------

#[test]
fn ff0_processes_and_removes_done_items() {
    // 0x0046bff0: 全ノードを走査し done な item を Remove→destroy→free。
    let mut owner = SweepOwner::new(vec![(1, false), (2, true), (3, false)]);
    let log = Rc::new(RefCell::new(Vec::new()));
    let l2 = log.clone();
    let l3 = log.clone();
    let l4 = log.clone();
    let mut seams = SweepSeams {
        process: Box::new(move |i| l4.borrow_mut().push(format!("proc{i}"))),
        destroy: Box::new(move |i| l2.borrow_mut().push(format!("del{i}"))),
        free_item: Box::new(|_| {}),
        remove_head: Box::new(|_| {}),
        remove_tail: Box::new(|_| {}),
        free_node: Box::new(move |n| l3.borrow_mut().push(format!("node{n}"))),
    };
    owner.sweep(&mut seams);
    // Remove（中間ノード解放 node1）が destroy（del2）より先 — 原典の呼び出し順。
    assert_eq!(log.borrow().clone(), vec!["proc1", "proc2", "node1", "del2", "proc3"]);
    assert_eq!(owner.list.count, 2);
    assert_eq!(owner.remaining_items(), vec![1, 3]);
}

#[test]
fn d620_small_rotation_makes_plain_shape() {
    // 0x0046d620: 全成分 |r|<=0.01 なら回転なし形状。
    let seams = ShapeSeams { origin: [9.0, 8.0, 7.0], identity: [1.0; 9], build_rotation: Box::new(|_, _, _| [0.0; 9]) };
    match make_shape([1.0, 2.0, 3.0], [0.01, -0.01, 0.0], &seams) {
        Shape::Plain { a, b } => { assert_eq!(a, [9.0, 8.0, 7.0]); assert_eq!(b, [1.0, 2.0, 3.0]); }
        _ => panic!("expected plain"),
    }
}

#[test]
fn d620_large_component_makes_rotated_shape() {
    let seams = ShapeSeams { origin: [0.0; 3], identity: [2.0; 9], build_rotation: Box::new(|x, y, z| [x, y, z, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]) };
    match make_shape([5.0, 6.0, 7.0], [0.0, 0.5, 0.0], &seams) {
        Shape::Rotated { a, b, preset, rot } => {
            assert_eq!(a, [0.0; 3]); assert_eq!(b, [5.0, 6.0, 7.0]);
            assert_eq!(preset, [2.0; 9]); assert_eq!(rot, [0.0, 0.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
        }
        _ => panic!("expected rotated"),
    }
}

#[test]
fn f570_scene_detach_uses_queue_when_flag_set() {
    // 0x00471570: scene があれば detach→(queue 判定)→load→scene=0。clear で parent/model 差し替え。
    let log = Rc::new(RefCell::new(Vec::new()));
    let l = |log: &Rc<RefCell<Vec<String>>>, s: String| log.borrow_mut().push(s);
    let (a, b, c, d, e) = (log.clone(), log.clone(), log.clone(), log.clone(), log.clone());
    let mut seams = PartSeams {
        detach_scene: Box::new(move |s| l(&a, format!("detach{s}"))),
        use_queue: Box::new(|| true),
        scene_cleanup: Box::new(move |s| l(&b, format!("cleanup{s}"))),
        queue_push: Box::new(move |s| l(&c, format!("queue{s}"))),
        model_path: Box::new(move |m| { l(&d, format!("path{m}")); "p.nif".to_string() }),
        loader_load: Box::new(move |p, x, y| l(&e, format!("load{p}:{x}:{y}"))),
    };
    let mut part = Part { parent: 3, model: 8, scene: Some(4) };
    replace_part(&mut part, true, 9, &mut seams);
    assert_eq!(log.borrow().clone(), vec!["detach4", "queue4", "path8", "loadp.nif:true:true"]);
    assert_eq!(part.scene, None);
    assert_eq!(part.parent, 0);
    assert_eq!(part.model, 9);
}

#[test]
fn bc0_collects_leaf_within_sphere() {
    // 0x00477bc0: 視覚オブジェクトで距離 < r+radius の葉を collect→test。
    let mut world = SphereWorld {
        objects: vec![SphereObj { flags: 0, bound: Some(([3.0, 0.0, 0.0], 2.0)), node: None, children: vec![] }],
        collect: Box::new(|_| {}),
        test: Box::new(|_, _, _| true),
    };
    assert!(sphere_collect(&mut world, Some(0), true, [0.0; 3], 1.5, 0));
    // 距離 3 >= 2+0.5 なら対象外。
    assert!(!sphere_collect(&mut world, Some(0), true, [0.0; 3], 0.5, 0));
}

#[test]
fn bc0_flagged_object_skipped_when_blocked() {
    let mut world = SphereWorld {
        objects: vec![SphereObj { flags: 1, bound: Some(([0.0; 3], 2.0)), node: None, children: vec![] }],
        collect: Box::new(|_| {}),
        test: Box::new(|_, _, _| true),
    };
    assert!(!sphere_collect(&mut world, Some(0), true, [0.0; 3], 1.0, 0));
}

#[test]
fn f750_writes_count_and_patches_block_size() {
    // 0x0047f750: BLOK+size 仮書き→count 仮書き→item 処理で count++→count 書戻し→size 書戻し。
    let mut writer = SaveWriter { buf: Vec::new(), ent: None, chunked: true, log_flag: false };
    let items: Vec<Option<usize>> = vec![Some(1), Some(2), None];
    let mut processed = Vec::new();
    save_list(&mut writer, &items, &mut |i| processed.push(i), &mut SaveLogSeams {
        lookup: Box::new(|_| 0),
        get_id: Box::new(|_| 0),
        log: Box::new(|_| {}),
    });
    assert_eq!(processed, vec![1, 2]);
    // buf: 'BLOK'(4) + size(2) + count(2) = 8 bytes; size = pos(8)-size_pos(4)=4, count=2。
    assert_eq!(&writer.buf[0..4], b"BLOK");
    assert_eq!(i16::from_le_bytes([writer.buf[4], writer.buf[5]]), 4);
    assert_eq!(i16::from_le_bytes([writer.buf[6], writer.buf[7]]), 2);
}
