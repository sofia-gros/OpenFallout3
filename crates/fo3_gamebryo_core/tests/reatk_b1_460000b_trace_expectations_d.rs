//! 波B1-7b m07/m08 のトレース期待値テスト（原典本体のトレースだけから実装前に確定）。
use fo3_gamebryo_core::reatk_b1_460000b::m07::*;
use fo3_gamebryo_core::reatk_b1_460000b::m08::*;
use std::cell::RefCell;
use std::rc::Rc;

// ---------- m07 ----------

#[test]
fn d790_fills_112_pixels() {
    // 0x0046d790: surface があれば 112 要素を色で埋めて notify(4)。
    let mut owner = ColorOwner112 {
        color: [0; 4],
        surface: Some(Surface112 { pixels: vec![[9; 4]; 112], notify: Box::new(|_| {}) }),
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let l2 = log.clone();
    owner.surface.as_mut().unwrap().notify = Box::new(move |f| l2.borrow_mut().push(f));
    owner.apply_color([1, 2, 3, 4]);
    assert_eq!(owner.color, [1, 2, 3, 4]);
    assert!(owner.surface.as_ref().unwrap().pixels.iter().all(|p| *p == [1, 2, 3, 4]));
    assert_eq!(log.borrow().clone(), vec![4]);
    let mut bare = ColorOwner112 { color: [0; 4], surface: None };
    bare.apply_color([5, 6, 7, 8]);
    assert_eq!(bare.color, [5, 6, 7, 8]);
}

#[test]
fn n1930_construction_order() {
    // 0x00461930: ref を get_ref(-1)→add_ref→リスト追加→vf1(0,0)→vf0(1) の順。
    let log = Rc::new(RefCell::new(Vec::new()));
    let (a, b, c, d) = (log.clone(), log.clone(), log.clone(), log.clone());
    let mut seams = SourceSeams {
        get_ref: Box::new(move |i| { a.borrow_mut().push(format!("get{i}")); 42 }),
        add_ref: Box::new(move |r| b.borrow_mut().push(format!("add{r}"))),
        call2: Box::new(move |x, y| c.borrow_mut().push(format!("c2:{x}:{y}"))),
        call1: Box::new(move |x| d.borrow_mut().push(format!("c1:{x}"))),
    };
    let made = construct(&mut seams);
    assert_eq!(made.list_items, vec![42]);
    assert_eq!(made.vtable, LIST_VTABLE_TOKEN);
    assert_eq!(log.borrow().clone(), vec!["get-1", "add42", "c2:0:0", "c1:1"]);
}

#[test]
fn af0_reset_all_slots_between_locks() {
    // 0x00472af0: lock→slot[0][i], slot[1][i] の順に全40スロットをリセット→unlock。
    let log = Rc::new(RefCell::new(Vec::new()));
    let (a, b, c, d, e, f) = (log.clone(), log.clone(), log.clone(), log.clone(), log.clone(), log.clone());
    let mut seams = ResetSeams {
        lock: Box::new(move || a.borrow_mut().push("lock".to_string())),
        unlock: Box::new(move || b.borrow_mut().push("unlock".to_string())),
        detach_obj: Box::new(move |o| c.borrow_mut().push(format!("detach{o}"))),
        use_queue: Box::new(|| false),
        collect: Box::new(move |o| d.borrow_mut().push(format!("collect{o}"))),
        manager_remove: Box::new(move |o| e.borrow_mut().push(format!("mgr{o}"))),
        detach_parent: Box::new(|_| {}),
        queue: Box::new(|_| {}),
        handle_value: Box::new(|h| h + 1000),
        release_handle: Box::new(move |v| f.borrow_mut().push(format!("rel{v}"))),
    };
    let mut owner = ResetOwner::default();
    owner.slots[0][0] = ResetSlot { key: 5, handle: Some(7), object: Some(ResetObj { token: 3, has_parent: false }) };
    owner.reset_all(&mut seams);
    let entries = log.borrow().clone();
    assert_eq!(entries.first().map(|s| s.as_str()), Some("lock"));
    assert_eq!(entries.last().map(|s| s.as_str()), Some("unlock"));
    assert!(entries.contains(&"detach3".to_string()));
    assert!(entries.contains(&"collect3".to_string()));
    assert!(entries.contains(&"mgr3".to_string()));
    assert!(entries.contains(&"rel1007".to_string()));
    assert_eq!(owner.slots[0][0].key, 0);
    assert_eq!(owner.slots[0][0].handle, None);
    assert_eq!(owner.slots[0][0].object, None);
}

#[test]
fn ff70_finds_first_extra_and_restarts_scan() {
    // 0x0047ff70: lev を持つ最初の extra を返し、フラグを設定する。走査は先頭から再開される。
    let mut world = ExtraWorld::new(vec![10, 11]);
    world.extras = vec![
        ExtraInfo { lev: Some(5), empty: false },
        ExtraInfo { lev: None, empty: false },
        ExtraInfo { lev: None, empty: false },
    ];
    // extras は item トークンで引く: トークン10→index0, 11→index1 に対応させる。
    world.token_index = vec![(10, 0), (11, 1)];
    let log = Rc::new(RefCell::new(Vec::new()));
    let l2 = log.clone();
    let mut seams = ExtraSeams {
        get_lev: Box::new(|e| match e { 10 => Some(5), _ => None }),
        mark: Box::new(move |e, lev, flag| l2.borrow_mut().push((e, lev, flag))),
        destroy_node: Box::new(|_| {}),
    };
    let result = find_extra(&mut world, &mut seams);
    assert_eq!(result, Some(5));
    assert_eq!(log.borrow().clone(), vec![(10, 5, 0)]);
}

#[test]
fn d90_recursive_search() {
    // 0x00477d90: check が 0 のときだけ owner の子を順に再帰し、最初の非0を返す。
    let world = SearchWorld {
        nodes: vec![
            SearchNode { owner: Some(0) },
            SearchNode { owner: None },
            SearchNode { owner: None },
        ],
        owners: vec![vec![1, 2]],
        check: Box::new(|n| if n == 2 { 7 } else { 0 }),
    };
    assert_eq!(search_value(&world, Some(0)), 7);
    assert_eq!(search_value(&world, None), 0);
    assert_eq!(search_value(&world, Some(1)), 0);
}

// ---------- m08 ----------

#[test]
fn e810_total_counts() {
    // 0x0047e810: コンテナ分＋（コンテナに無い delta>0 の）エントリ分を合計する。
    let owner = CountOwner {
        container: Some(vec![Some(CountEntry { count: 5, delta: 0, form: 0 }), None]),
        entries: vec![
            Some(CountEntry { count: 0, delta: 3, form: 0 }),
            Some(CountEntry { count: 0, delta: 4, form: 1 }),
            None,
        ],
        counted: Box::new(|_| true),
        contains: Box::new(|f| f == 0),
    };
    // form0: コンテナ 5（inv に一致あり→ delta+count=8? ではない: 一致時は delta+count を加算）
    // 一致する inv があるため form0 は 3+5=8。form1 はコンテナに無く delta 4 → +4。合計 12。
    assert_eq!(total_count(&owner), 12);
}

#[test]
fn e810_negative_container_count_becomes_positive_without_match() {
    let owner = CountOwner {
        container: Some(vec![Some(CountEntry { count: -5, delta: 0, form: 0 }), None]),
        entries: vec![None],
        counted: Box::new(|_| true),
        contains: Box::new(|_| false),
    };
    assert_eq!(total_count(&owner), 5);
}

#[test]
fn d970_cast_result_wins() {
    // 0x0047d970: cast があればそのバイト値が結果。
    let seams = ValueSeams {
        initial: 1.5,
        cast_byte: Some(42),
        call_v10: Box::new(|| {}),
        cost: Box::new(|_| 0.0),
        units: Box::new(|_| 1),
        apply_target: Box::new(|_, _, _, _, _, _| 0.0),
        round_step: Box::new(|v, _| v),
        level_raw: 0,
        level_divisor: 1.0,
        level_value: Box::new(|_, v| v),
        adjust: Box::new(|v| v),
        player_component: None,
    };
    assert_eq!(value_of(0x28, 0, &seams), 42.0);
}

#[test]
fn d970_type18_uses_level_path() {
    // cast が無く kind!=1 のとき、種別 0x18 なら level 計算経路。
    let mut seams = ValueSeams {
        initial: 1.5,
        cast_byte: None,
        call_v10: Box::new(|| {}),
        cost: Box::new(|_| 100.0),
        units: Box::new(|_| 4),
        apply_target: Box::new(|_, _, _, _, _, _| 0.0),
        round_step: Box::new(|v, _| v),
        level_raw: 10,
        level_divisor: 2.0,
        level_value: Box::new(|lv, per| lv as f32 + per),
        adjust: Box::new(|v| v * 2.0),
        player_component: None,
    };
    // perUnit = 100/4 = 25, level = (10/2)=5 → 5+25=30 → adjust で 60。
    assert_eq!(value_of(0x18, 0, &seams), 60.0);
    seams.cast_byte = None;
    // 種別 0x28 で cast が無ければ初期値のまま。
    assert_eq!(value_of(0x28, 0, &seams), 1.5);
}

#[test]
fn f4f0_prefix_lookup() {
    // 0x004784f0: prefix と前方一致する最初のエントリの値を返す。前方一致なしは 0。
    let mut seams = LookupSeams {
        registry_of: Box::new(|_| Some(1)),
        map_find: Box::new(|_, _| Some(vec![(1.0, Some("abc".to_string())), (2.0, Some("abd".to_string())), (3.0, None)])),
    };
    let obj = LookupObj { data: 9 };
    assert_eq!(lookup_value(Some(&obj), Some("key"), "ab", &mut seams), 1.0);
    assert_eq!(lookup_value(Some(&obj), Some("key"), "", &mut seams), 0.0);
    assert_eq!(lookup_value(Some(&obj), Some("key"), "ac", &mut seams), 0.0);
    assert_eq!(lookup_value(None, Some("key"), "ab", &mut seams), 0.0);
}

#[test]
fn af80_shift_left_by_one() {
    // 0x0047af80: dx=-1 では各行で末尾 detach→後方へ move→先頭 clear。
    let log = Rc::new(RefCell::new(Vec::new()));
    let (a, b, c, d) = (log.clone(), log.clone(), log.clone(), log.clone());
    let mut seams = ShiftSeams {
        detach_all: Box::new(|_| {}),
        detach: Box::new(move |x, y| a.borrow_mut().push(format!("d{x},{y}"))),
        move_item: Box::new(move |x1, y1, x2, y2| b.borrow_mut().push(format!("m{x1},{y1}>{x2},{y2}"))),
        clear_pair: Box::new(move |x, y| c.borrow_mut().push(format!("c{x},{y}"))),
    };
    let _ = d;
    let mut grid = ShiftGrid { center_x: 0, center_y: 0, dim: 2 };
    grid.shift(-1, 0, &mut seams);
    assert_eq!(grid.center_x, -1);
    assert_eq!(log.borrow().clone(), vec!["d1,0", "m0,0>1,0", "c0,0", "d1,1", "m0,1>1,1", "c0,1"]);
}

#[test]
fn af80_large_shift_detaches_all() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let l2 = log.clone();
    let mut seams = ShiftSeams {
        detach_all: Box::new(move |g| l2.borrow_mut().push(g.dim)),
        detach: Box::new(|_, _| panic!("must not detach")),
        move_item: Box::new(|_, _, _, _| panic!("must not move")),
        clear_pair: Box::new(|_, _| panic!("must not clear")),
    };
    let mut grid = ShiftGrid { center_x: 0, center_y: 0, dim: 2 };
    grid.shift(2, 0, &mut seams);
    assert_eq!(log.borrow().clone(), vec![2]);
    assert_eq!(grid.center_x, 2);
}

#[test]
fn dca0_item_size() {
    // 0x0047dca0: chunked なら 6、常に 12 を加え、各サブアイテムのサイズを加算する。
    let world = SizeWorld { chunked: true, log_flag: false, ent: None };
    let mut seams = SizeSeams {
        sub_size: Box::new(|i| (i * 2) as u16),
        lookup: Box::new(|_| 0),
        get_id: Box::new(|_| 0),
        log: Box::new(|_| {}),
    };
    let items: Vec<Option<usize>> = vec![Some(3), Some(4), None];
    assert_eq!(item_size(&items, &world, &mut seams), 6 + 12 + 6 + 8);
    let world2 = SizeWorld { chunked: false, log_flag: false, ent: None };
    assert_eq!(item_size(&items, &world2, &mut seams), 12 + 6 + 8);
}
