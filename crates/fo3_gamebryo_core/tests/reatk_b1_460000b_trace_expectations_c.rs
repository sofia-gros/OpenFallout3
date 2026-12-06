//! 波B1-7b m05/m06 のトレース期待値テスト（原典本体のトレースだけから実装前に確定）。
use fo3_gamebryo_core::reatk_b1_460000b::m05::*;
use fo3_gamebryo_core::reatk_b1_460000b::m06::*;
use std::cell::RefCell;
use std::rc::Rc;

// ---------- m05 ----------

#[test]
fn c20_fills_slots_and_logs_missing() {
    // 0x00470c20: root を検索し、5スロットを順に検索。ノード化できれば flags|=1 で格納、他はログ。
    let log = Rc::new(RefCell::new(Vec::new()));
    let l2 = log.clone();
    let mut seams = NamedSeams {
        find: Box::new(|_, name, _| match name { "root" => Some(100), "s0" => Some(101), "s2" => Some(102), _ => None }),
        as_node: Box::new(|o| o == 101),
        acquire: Box::new(|_| {}),
        release: Box::new(|_| {}),
        log: Box::new(move |slot, input| l2.borrow_mut().push(format!("{slot}:{input}"))),
    };
    let names = SlotNames { root: "root".to_string(), slots: ["s0", "s1", "s2", "s3", "s4"].map(|s| s.to_string()) };
    let input = NamedInput { token: 1, name: "input".to_string() };
    let mut set = NamedObjectSet::default();
    set.fill(&input, &names, &mut seams);
    assert_eq!(set.root, Some(100));
    assert_eq!(set.slots[0].object, Some(101));
    assert_eq!(set.slots[0].flags, 1);
    assert_eq!(set.slots[2].object, None);
    assert_eq!(log.borrow().clone(), vec!["s1:input", "s2:input", "s3:input", "s4:input"]);
}

#[test]
fn e280_returns_usable_or_activates_available() {
    // 0x0047e280: キー一致グループ内で usable(0) なエントリを返し、なければ
    // available かつ flag のときに activate(1,0) して返す。
    let make = |usable: bool, available: bool| SearchEntry {
        usable: Box::new(move |_| usable),
        available: Box::new(move || available),
        activate: Box::new(|_, _| {}),
    };
    let list = SearchList { groups: vec![Some(SearchGroup { key: 5, entries: vec![Some(0), Some(1)] }), None],
        entries: vec![make(false, false), make(true, false)] };
    assert_eq!(find_entry(&list, 5, false), Some(1));
    assert_eq!(find_entry(&list, 9, false), None);
    let log = Rc::new(RefCell::new(Vec::new()));
    let l2 = log.clone();
    let list2 = SearchList { groups: vec![Some(SearchGroup { key: 5, entries: vec![Some(0)] }), None],
        entries: vec![SearchEntry { usable: Box::new(|_| false), available: Box::new(|| true),
            activate: Box::new(move |a, b| l2.borrow_mut().push((a, b))) }] };
    assert_eq!(find_entry(&list2, 5, false), None);
    assert_eq!(find_entry(&list2, 5, true), Some(0));
    assert_eq!(log.borrow().clone(), vec![(1, 0)]);
}

#[test]
fn f930_saves_stream_fields_and_writes_groups_in_order() {
    // 0x0047f930: stream の3フィールドを退避→(0, 0x400, 0) に設定→全グループ全アイテム書込→復元。
    let mut stream = GroupStream { mode: 11, field24: 1, field17: 2, field2c: 3 };
    let log = Rc::new(RefCell::new(Vec::new()));
    let l2 = log.clone();
    let groups: Vec<Option<SaveGroup>> = vec![
        Some(SaveGroup { items: vec![Some(10), None, Some(11)], value: 7 }),
        None,
        Some(SaveGroup { items: vec![Some(12)], value: 8 }),
    ];
    save_groups(&groups, &mut stream, &mut |s, item, value| {
        l2.borrow_mut().push((item, value, s.field24, s.field17, s.field2c));
    });
    assert_eq!(log.borrow().clone(), vec![(10, 7, 0, 0x400, 0), (11, 7, 0, 0x400, 0), (12, 8, 0, 0x400, 0)]);
    assert_eq!((stream.field24, stream.field17, stream.field2c), (11, 2, 3));
}

#[test]
fn a9a0_destroy_order() {
    // 0x0046a9a0: 基底破棄→グローバル解放＆クリア→バリア→a8破棄→a14破棄→a20/a24 リセット。
    let log = Rc::new(RefCell::new(Vec::new()));
    let (a, b, c, d) = (log.clone(), log.clone(), log.clone(), log.clone());
    let mut seams = DestroySeams {
        base_destroy: Box::new(move || a.borrow_mut().push("base".to_string())),
        release: Box::new(move |o| b.borrow_mut().push(format!("rel{o}"))),
        barrier: Box::new(move || c.borrow_mut().push("barrier".to_string())),
        destroy_part: Box::new(move |n| d.borrow_mut().push(n.to_string())),
    };
    let mut owner = DestroyOwner { a20: Some(20), a24: Some(24) };
    let mut global = Some(99usize);
    owner.destroy(&mut global, &mut seams);
    assert_eq!(log.borrow().clone(), vec!["base", "rel99", "barrier", "a8", "a14", "rel20", "rel24"]);
    assert_eq!(global, None);
    assert_eq!(owner.a20, None);
    assert_eq!(owner.a24, None);
}

#[test]
fn bb0_registers_valid_leaf_controllers_recursively() {
    // 0x00478bb0: 葉なら kind 1..=11 のコントローラを登録。非葉なら子を順に再帰。
    let log = Rc::new(RefCell::new(Vec::new()));
    let l2 = log.clone();
    let mut world = CtrlWorld {
        objects: vec![
            CtrlObj { is_leaf: false, ctrl: None, children: Some(vec![1, 2]) },
            CtrlObj { is_leaf: true, ctrl: Some((50, 10)), children: None },
            CtrlObj { is_leaf: true, ctrl: Some((51, 12)), children: None },
        ],
        register: Box::new(move |c| l2.borrow_mut().push(c)),
    };
    register_controllers(&mut world, Some(0));
    assert_eq!(log.borrow().clone(), vec![50]);
    register_controllers(&mut world, None);
    assert_eq!(log.borrow().len(), 1);
}

// ---------- m06 ----------

#[test]
fn e60_corner_classification() {
    // 0x00464e60: 原点を加算し、コーナー座標（<<12）との一致パターンで分類する。
    let xs = Rc::new(RefCell::new(vec![2, 3, 2, 3]));
    let ys = Rc::new(RefCell::new(vec![5, 5, 6, 6]));
    let (x2, y2) = (xs.clone(), ys.clone());
    let mut seams = CornerSeams {
        get_origin: Box::new(|| [0.0, 0.0]),
        touch: Box::new(|| {}),
        next_x: Box::new(move || x2.borrow_mut().remove(0)),
        next_y: Box::new(move || y2.borrow_mut().remove(0)),
    };
    // x0=2<<12, y0=5<<12 → 両方一致で 9。
    assert_eq!(corner_classify(2.0 * 4096.0, 5.0 * 4096.0, &mut seams), 9);
    // x のみ x0 一致 → 1（新しい seam 列で再計算）。
    let xs2 = Rc::new(RefCell::new(vec![2, 3, 2, 3]));
    let ys2 = Rc::new(RefCell::new(vec![5, 5, 6, 6]));
    let (x3, y3) = (xs2.clone(), ys2.clone());
    let mut seams2 = CornerSeams {
        get_origin: Box::new(|| [0.0, 0.0]),
        touch: Box::new(|| {}),
        next_x: Box::new(move || x3.borrow_mut().remove(0)),
        next_y: Box::new(move || y3.borrow_mut().remove(0)),
    };
    assert_eq!(corner_classify(2.0 * 4096.0, 1.0, &mut seams2), 1);
    assert_eq!(corner_classify(1.0, 1.0, &mut CornerSeams {
        get_origin: Box::new(|| [0.0, 0.0]), touch: Box::new(|| {}),
        next_x: Box::new(|| 0), next_y: Box::new(|| 0),
    }), 0);
}

#[test]
fn dd0_initial_values() {
    // 0x00468dd0: 既定値の代入列（15.0/16.0 は原典コメントで同定済みの定数）。
    let s = InitStruct::new();
    assert_eq!(s.p0, [0.0; 3]);
    assert_eq!(s.p1, [0.0; 3]);
    assert_eq!(s.p2, [0; 3]);
    assert_eq!(s.p60, [1.0; 3]);
    assert_eq!(s.f54, 4.0);
    assert_eq!(s.f58, 15.0);
    assert_eq!(s.f5c, 16.0);
    assert_eq!(s.i34, -1);
    assert!(s.b72 && s.b74);
    assert!(!s.b70 && !s.b71 && !s.b73 && !s.b75 && !s.b76 && !s.b77 && !s.b78 && !s.b79);
}

#[test]
fn f930_preload_processes_nonempty_forms() {
    // 0x0046f930: 長さ>0 のフォームだけ load→(特殊でなければ process)→release の順。
    let log = Rc::new(RefCell::new(Vec::new()));
    let (a, b, c, d) = (log.clone(), log.clone(), log.clone(), log.clone());
    let mut seams = PreloadSeams {
        count: Box::new(|| 2),
        fetch_entry: Box::new(|_| {}),
        form_at: Box::new(|i| Some(i)),
        form_len: Box::new(|f| if f == 0 { 0 } else { 3 }),
        form_path: Box::new(|_| "a.nif".to_string()),
        load: Box::new(move |p, _, _, _, _, _| { a.borrow_mut().push(format!("load{p}")); Some(7) }),
        is_special: Box::new(|_| false),
        cast: Box::new(|o| o + 100),
        table_entry: Box::new(|i| i * 10),
        process: Box::new(move |n, e, _, _| b.borrow_mut().push(format!("proc{n}:{e}"))),
        release: Box::new(move |p, _, _| c.borrow_mut().push(format!("rel{p}"))),
    };
    let _ = d;
    preload_all(&mut seams);
    assert_eq!(log.borrow().clone(), vec!["loadMeshes\\a.nif", "proc107:10", "relMeshes\\a.nif"]);
}

#[test]
fn a660_quad_geometry_and_lighting() {
    // 0x0047a660: 頂点は (-s,-s),( -s,s),(s,s),(s,-s)（z=0）、色は全て引数、flags は全て 1。
    let log = Rc::new(RefCell::new(Vec::new()));
    let l2 = log.clone();
    let mut seams = QuadSeams { attach_lighting: Box::new(move || l2.borrow_mut().push("light")) };
    let q = make_quad(2.0, [1.0, 0.0, 0.0, 1.0], true, &mut seams);
    assert_eq!(q.verts, [[-2.0, -2.0, 0.0], [-2.0, 2.0, 0.0], [2.0, 2.0, 0.0], [2.0, -2.0, 0.0]]);
    assert!(q.colors.iter().all(|c| *c == [1.0, 0.0, 0.0, 1.0]));
    assert_eq!(q.flags, [1; 4]);
    assert_eq!(log.borrow().clone(), vec!["light"]);
    let q2 = make_quad(1.0, [0.0; 4], false, &mut seams);
    assert_eq!(log.borrow().len(), 1);
    assert_eq!(q2.verts[2], [1.0, 1.0, 0.0]);
}

#[test]
fn r220_set_form_detaches_old_scene() {
    // 0x00472220: 種別 0x28 以外は無動作。同フォーム＋シーンありは無動作。
    // シーンがあれば detach→queue 判定→load→scene=0、その後モデル差し替え。
    let log = Rc::new(RefCell::new(Vec::new()));
    let (a, b, c) = (log.clone(), log.clone(), log.clone());
    let mut seams = ActorSeams {
        detach: Box::new(move |s| a.borrow_mut().push(format!("detach{s}"))),
        use_queue: Box::new(|| false),
        cleanup: Box::new(move |s| b.borrow_mut().push(format!("cleanup{s}"))),
        queue: Box::new(|_| {}),
        model_path: Box::new(|m| format!("m{m}")),
        load: Box::new(move |p, _, _| c.borrow_mut().push(format!("load{p}"))),
        lookup_actor: Box::new(|_| 999),
    };
    let forms = vec![
        ActorForm { type_id: 0x28, model: 40, alt: None, alt_model: 0 },
        ActorForm { type_id: 0x10, model: 41, alt: None, alt_model: 0 },
    ];
    let mut actor = Actor { id: 1, form: None, model: Some(0), scene: Some(5) };
    actor.set_form(0, &forms, &mut seams);
    assert_eq!(log.borrow().clone(), vec!["detach5", "cleanup5", "loadm0"]);
    assert_eq!(actor.scene, None);
    assert_eq!(actor.form, Some(0));
    assert_eq!(actor.model, Some(40));
    // 種別違いは無動作。
    actor.set_form(1, &forms, &mut seams);
    assert_eq!(actor.form, Some(0));
    assert_eq!(log.borrow().len(), 3);
}
