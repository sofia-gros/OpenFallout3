//! 波B1-7b m03/m04 のトレース期待値テスト（原典本体のトレースだけから実装前に確定）。
use fo3_gamebryo_core::reatk_b1_460000b::m03::*;
use fo3_gamebryo_core::reatk_b1_460000b::m04::*;
use std::cell::RefCell;
use std::rc::Rc;

// ---------- m03 ----------

#[test]
fn v620_cached_cell_visited_once() {
    // 0x00470620: cached があればそのセルだけを訪問して return。
    let log = Rc::new(RefCell::new(Vec::new()));
    let l2 = log.clone();
    let mut world = VisitWorld {
        cached: Some(7),
        size: 10,
        lookup: Box::new(|_, _| panic!("must not look up")),
        cell_data: Box::new(|c| c * 100),
        visit: Box::new(move |d, a| l2.borrow_mut().push((d, a))),
    };
    let mut visitor = Visitor { cell: None };
    visitor.visit_cells(42, &mut world);
    assert_eq!(log.borrow().clone(), vec![(700, 42)]);
    assert_eq!(visitor.cell, Some(7));
}

#[test]
fn v620_grid_scan_is_x_major_and_skips_empty() {
    // center=5, lo=3, hi=7 の 5x5 を x 外側・y 内側順に走査。
    let log = Rc::new(RefCell::new(Vec::new()));
    let l2 = log.clone();
    let mut world = VisitWorld {
        cached: None,
        size: 10,
        lookup: Box::new(|x, y| if (x + y) % 2 == 0 { Some((x * 10 + y) as usize) } else { None }),
        cell_data: Box::new(|c| c),
        visit: Box::new(move |d, _| l2.borrow_mut().push(d)),
    };
    let mut visitor = Visitor { cell: None };
    visitor.visit_cells(0, &mut world);
    let got = log.borrow().clone();
    assert_eq!(got.first(), Some(&33));
    assert!(got.windows(2).all(|w| w[0] < w[1]));
    assert_eq!(got.len(), 13);
}

#[test]
fn b250_stores_in_range_and_queries_on_none() {
    // 0x0047b250: 値あり→範囲内なら data[stride*row+col] へ格納。値なし→query(col,row)。
    let mut grid = SetGrid { stride: 3, data: vec![None; 9], query: Box::new(|_, _| {}) };
    grid.set(1, 2, Some(55));
    assert_eq!(grid.data[5], Some(55));
    // 範囲外書き込みは原典が NULL 書き込み（未定義動作）のため下書きでは行わない。
    grid.set(3, 0, Some(56));
    assert_eq!(grid.data.iter().filter(|v| v.is_some()).count(), 1);
    let log = Rc::new(RefCell::new(Vec::new()));
    let l2 = log.clone();
    grid.query = Box::new(move |a, b| l2.borrow_mut().push((a, b)));
    grid.set(1, 2, None);
    assert_eq!(log.borrow().clone(), vec![(2, 1)]);
}

#[test]
fn cb20_flag_and_data_gate() {
    // 0x0047cb20: (flags&2) かつ data 判定が偽なら 1、他は 0。flag が無ければ data を呼ばない。
    let mut owner = FlagOwner { flags: 2, check: Box::new(|| false) };
    assert_eq!(owner.flag_check(), 1);
    owner.check = Box::new(|| true);
    assert_eq!(owner.flag_check(), 0);
    let mut owner2 = FlagOwner { flags: 0, check: Box::new(|| panic!("must not be called")) };
    assert_eq!(owner2.flag_check(), 0);
}

#[test]
fn cc10_pos_given_skips_offset_and_count_one_skips_counter() {
    // 0x0047cc10: pos があればそのまま。count>1 のときだけ counter を呼ぶ。flags は常に 0x400。
    let log = Rc::new(RefCell::new(Vec::new()));
    let l2 = log.clone();
    let l3 = log.clone();
    let l4 = log.clone();
    let mut seams = SpawnSeams {
        ref_pos: Box::new(|_| panic!("must not be called")),
        build_matrix: Box::new(|_, _, _| panic!("must not be called")),
        ref_model: Box::new(|_| 77),
        zero_point: [0.0; 3],
        create: Box::new(move |a2, p, r, u, m, a4, a7, a8| {
            l2.borrow_mut().push(format!("{a2},{p:?},{r:?},{u},{m},{a4},{a7},{a8}"));
            SpawnResult { count_arg: None, flags: None }
        }),
        set_count: Box::new(move |res, n| { res.count_arg = Some(n); l3.borrow_mut().push(format!("count{n}")); }),
        set_flags: Box::new(move |res, f| { res.flags = Some(f); l4.borrow_mut().push(format!("flags{f}")); }),
    };
    let r = RefInfo { pos: [1.0, 1.0, 1.0], rot: [0.0, 0.0, 0.0], unk3c: 5, model: 0 };
    let result = spawn_at(Some(&r), 2, 1, 4, Some([9.0, 8.0, 7.0]), None, &mut seams);
    assert_eq!(result.flags, Some(0x400));
    assert_eq!(result.count_arg, None);
    assert_eq!(log.borrow().clone(), vec!["2,[9.0, 8.0, 7.0],[0.0, 0.0, 0.0],5,77,4,0,0", "flags1024"]);
}

#[test]
fn cc10_no_pos_applies_forward_offset() {
    // pos が無ければ GetPos + 回転行列*(0,50,30)。単位行列なら (0,50,30) が加わる。
    let mut seams = SpawnSeams {
        ref_pos: Box::new(|_| [1.0, 2.0, 3.0]),
        build_matrix: Box::new(|_, _, _| [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]),
        ref_model: Box::new(|_| 0),
        zero_point: [0.0; 3],
        create: Box::new(|_, p, _, _, _, _, _, _| SpawnResult { count_arg: None, flags: None }),
        set_count: Box::new(|res, n| res.count_arg = Some(n)),
        set_flags: Box::new(|res, f| res.flags = Some(f)),
    };
    let r = RefInfo { pos: [0.0; 3], rot: [0.0; 3], unk3c: 0, model: 0 };
    let result = spawn_at(Some(&r), 0, 3, 0, None, Some([0.0; 3]), &mut seams);
    assert_eq!(result.count_arg, Some(3));
    assert_eq!(result.flags, Some(0x400));
}

#[test]
fn db40_health_percent_from_extra_or_base() {
    // 0x0047db40: extra 値が -1 でなければそれを、なければ base の最大値を使う。
    let info = HealthInfo::Health { max: 200, base: Some(BaseInfo { max: 200, extra: Some(50.0) }) };
    assert_eq!(health_percent(&info, false, &mut || 0.0), 25.0);
    let info2 = HealthInfo::Health { max: 200, base: Some(BaseInfo { max: 200, extra: Some(-1.0) }) };
    assert_eq!(health_percent(&info2, false, &mut || 0.0), 100.0);
    let info3 = HealthInfo::Health { max: 200, base: None };
    assert_eq!(health_percent(&info3, false, &mut || 0.0), -0.5);
}

#[test]
fn db40_uses_branch() {
    let info = HealthInfo::Uses { uses_type: 12.0 };
    assert_eq!(health_percent(&info, false, &mut || 0.0), 12.0);
    assert_eq!(health_percent(&info, true, &mut || 3.0), 3.0);
    assert_eq!(health_percent(&info, true, &mut || 0.0), -1.0);
    assert_eq!(health_percent(&HealthInfo::Other, true, &mut || 3.0), -1.0);
}

// ---------- m04 ----------

#[test]
fn d150_recolors_both_geoms_and_culls_second() {
    // 0x0046d150: geom24 があれば両 geom の全頂点色を書き換え notify(4)、geom28 を a<0.001 でカリング。
    let mut owner = ColorOwner {
        color: [0.0; 4],
        geom24: Some(Geom { colors: vec![[0.0; 4]; 3], notify: Box::new(|_| {}), culled: false }),
        geom28: Some(Geom { colors: vec![[0.0; 4]; 2], notify: Box::new(|_| {}), culled: false }),
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let l2 = log.clone();
    let l3 = log.clone();
    owner.geom24.as_mut().unwrap().notify = Box::new(move |f| l2.borrow_mut().push(f));
    owner.geom28.as_mut().unwrap().notify = Box::new(move |f| l3.borrow_mut().push(f));
    owner.apply_color([1.0, 0.5, 0.25, 0.0]);
    assert_eq!(owner.color, [1.0, 0.5, 0.25, 0.0]);
    assert!(owner.geom24.as_ref().unwrap().colors.iter().all(|c| *c == owner.color));
    assert!(owner.geom28.as_ref().unwrap().colors.iter().all(|c| *c == owner.color));
    assert_eq!(log.borrow().clone(), vec![4, 4]);
    assert!(owner.geom28.as_ref().unwrap().culled);
}

#[test]
fn d150_no_first_geom_does_nothing_else() {
    let mut owner = ColorOwner { color: [0.0; 4], geom24: None, geom28: Some(Geom { colors: vec![[9.0; 4]], notify: Box::new(|_| panic!("must not notify")), culled: false }) };
    owner.apply_color([1.0, 1.0, 1.0, 1.0]);
    assert_eq!(owner.geom28.as_ref().unwrap().colors[0], [9.0; 4]);
}

#[test]
fn od10_flag_bits_dispatch_in_order() {
    // 0x00470d10: flags&2→kind2, &4→kind4, &8→kind3 の順で呼び、その後 name→path→load。
    let log = Rc::new(RefCell::new(Vec::new()));
    let (a, b, c, d) = (log.clone(), log.clone(), log.clone(), log.clone());
    let mut seams = NpcSeams {
        apply_kind: Box::new(move |k, a2, a3| a.borrow_mut().push(format!("kind{k}:{a2}:{a3}"))),
        get_name: Box::new(move |_| { b.borrow_mut().push("name".to_string()); "n".to_string() }),
        get_path: Box::new(move |_, _| { c.borrow_mut().push("path".to_string()); Some("p".to_string()) }),
        load: Box::new(move |p, a2, a3| d.borrow_mut().push(format!("load{p}:{a2}:{a3}"))),
    };
    let mut owner = NpcOwner { npc: Some(3) };
    owner.run(0x0e, 7, 8, &mut seams);
    assert_eq!(log.borrow().clone(), vec!["kind2:7:8", "kind4:7:8", "kind3:7:8", "name", "path", "loadp:7:8"]);
    // flags=0 なら何もしない（npc の有無によらない）。
    let mut owner2 = NpcOwner { npc: None };
    owner2.run(0, 7, 8, &mut seams);
    assert_eq!(log.borrow().len(), 6);
}

#[test]
fn f040_finds_lighting_property_scanning_backwards() {
    // 0x00478040: 子を末尾から走査し、孫の property 種別 7..=11 を返す。なければ fallback seam。
    // 各オブジェクトの prop3_type は「種別3のプロパティの種別」を表す。
    let mut world = PropWorld {
        nodes: vec![
            PropNode { children: vec![1, 2], is_node: true, prop3_type: None },
            PropNode { children: vec![], is_node: false, prop3_type: Some(3) },
            PropNode { children: vec![3], is_node: true, prop3_type: None },
            PropNode { children: vec![], is_node: false, prop3_type: Some(9) },
        ],
        fallback: Box::new(|_| None),
    };
    // 末尾の子(2)から走査: その最初の子(3)のプロパティ種別 9 が 7..=11 に入る。
    assert_eq!(find_lighting(&mut world, 0), Some(3));
    // 子がなければ fallback seam の結果を返す。
    let mut empty = PropWorld { nodes: vec![PropNode { children: vec![], is_node: true, prop3_type: None }], fallback: Box::new(|_| Some(99)) };
    assert_eq!(find_lighting(&mut empty, 0), Some(99));
}

#[test]
fn f0_returns_zero_without_child_or_scene() {
    // 0x004690f0: 初期化 seam 呼び出し後、4フィールドを 0 にし vtable トークンを設定。
    let log = Rc::new(RefCell::new(Vec::new()));
    let l2 = log.clone();
    let mut owner = InitOwner { value090: 9, value0bc: 9, value0c0: 9, value0c4: 9, vtable: 0, init: Box::new(move |v| l2.borrow_mut().push(v)) };
    owner.initialize(33);
    assert_eq!(log.borrow().clone(), vec![33]);
    assert_eq!(owner.value090, 0);
    assert_eq!(owner.value0bc, 0);
    assert_eq!(owner.value0c0, 0);
    assert_eq!(owner.value0c4, 0);
    assert_eq!(owner.vtable, VTABLE_TOKEN);
}

#[test]
fn f710_delegates_to_child_component() {
    // 0x00475710: this と child があれば子の値を、なければ 0.0。
    let mut owner = ChildOwner { child: Some(ChildPart { value: Box::new(|| 2.5) }) };
    assert_eq!(owner.child_value(), 2.5);
    owner.child = None;
    assert_eq!(owner.child_value(), 0.0);
}
