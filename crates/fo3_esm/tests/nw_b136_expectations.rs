//! B136 下書きモジュールのトレース由来の期待値。
//! すべての期待値は実装を書く前に、正典の計算トレースだけから書いた。

use fo3_esm::nw_b136_access::*;
use fo3_esm::nw_b136_compare::*;
use fo3_esm::nw_b136_geom::*;
use fo3_esm::nw_b136_init::*;
use fo3_esm::nw_b136_lists::*;
use fo3_esm::nw_b136_random::*;
use fo3_esm::nw_b136_resets::*;
use fo3_esm::nw_b136_setters::*;

// ---------- geometry ----------

#[test]
fn point2_constructors() {
    let p = Point2::zeroed();
    assert_eq!((p.x, p.y), (0.0, 0.0));
    let q = Point2::from_xy(1.5, -2.5);
    assert_eq!((q.x, q.y), (1.5, -2.5));
    let r = Point2::copied_from(&q);
    assert_eq!((r.x, r.y), (1.5, -2.5));
}

#[test]
fn point2_near_equal_uses_seam_in_order() {
    // near(other.x, x) を先に、次に near(other.y, y) を評価する。eps は 0.001。
    let a = Point2::from_xy(1.0, 2.0);
    let b = Point2::from_xy(3.0, 4.0);
    let mut calls: Vec<(f32, f32, f32)> = Vec::new();
    let out = a.near_equal(&b, |u, v, e| {
        calls.push((u, v, e));
        true
    });
    assert!(out);
    assert_eq!(calls, vec![(3.0, 1.0, 0.001), (4.0, 2.0, 0.001)]);
    // 第1成分が偽なら第2の呼び出しは短絡される。
    let mut n = 0;
    let out2 = a.near_equal(&b, |_, _, _| {
        n += 1;
        false
    });
    assert!(!out2);
    assert_eq!(n, 1);
}

#[test]
fn interp_x_at_y_cases() {
    // first=(0,10), second=(2,4), value=7 のとき
    // 2 - ((0-2)/(10-4)) * (4-7) = 2 - (-2/6)*(-3) = 2 - 1 = 1
    let f = [0.0f32, 10.0];
    let s = [2.0f32, 4.0];
    assert!((interp_x_at_y(Some(&f), Some(&s), 7.0) - 1.0).abs() < 1e-6);
    assert_eq!(interp_x_at_y(None, Some(&s), 7.0), 0.0);
    assert_eq!(interp_x_at_y(Some(&f), None, 7.0), 0.0);
}

#[test]
fn segment_intersect_cases() {
    let a = Point2::from_xy(0.0, 0.0);
    let b = Point2::from_xy(2.0, 2.0);
    let c = Point2::from_xy(0.0, 2.0);
    let d = Point2::from_xy(2.0, 0.0);
    assert!(segments_intersect(Some(&a), Some(&b), Some(&c), Some(&d)));
    assert!(!segments_intersect(None, Some(&b), Some(&c), Some(&d)));
    // 平行で離れている場合は x 範囲（hi/lo）で棄却される
    let e = Point2::from_xy(0.0, 5.0);
    let f = Point2::from_xy(2.0, 5.0);
    assert!(!segments_intersect(Some(&a), Some(&b), Some(&e), Some(&f)));
    // 同一直線上で重なる場合は分母ゼロで true
    let g = Point2::from_xy(1.0, 1.0);
    let h = Point2::from_xy(3.0, 3.0);
    assert!(segments_intersect(Some(&a), Some(&b), Some(&g), Some(&h)));
}

#[test]
fn point_distance() {
    let a = Point2::from_xy(0.0, 0.0);
    let b = Point2::from_xy(3.0, 4.0);
    assert_eq!(a.distance_to(Some(&b)), 5.0);
    assert_eq!(a.distance_to(None), -1.0);
    // 二乗版: 相手が null ならシーム定数を返す
    assert_eq!(a.distance_squared_to(None, 42.5), 42.5);
    assert_eq!(a.distance_squared_to(Some(&b), 42.5), 25.0);
}

#[test]
fn bounds_init_and_extremes() {
    let bd = BoundsAccum::new(7);
    assert_eq!(bd.flag, 7);
    assert_eq!(bd.min_x, f32::MAX);
    assert_eq!(bd.max_x, -f32::MAX);
    assert_eq!(bd.capacity, 0x400);
    // チェーン最小: キャッシュが番兵未満ならそのまま返す
    let chain = [Some(3.0f32), Some(1.5), None, Some(0.5)];
    assert_eq!(chain_min(2.0, &chain), 2.0); // cached < FLT_MAX wins
    assert_eq!(chain_min(f32::MAX, &chain), 1.5); // None の要素で打ち切る
    // ポインタ値チェーンの最大
    assert_eq!(chain_max_ptr(-5.0, &[Some(2.0), Some(9.0), None]), -5.0);
    assert_eq!(chain_max_ptr(-(f32::MAX as f64), &[Some(2.0), Some(9.0), None]), 9.0);
    assert_eq!(chain_min_obj(f32::MAX, &[Some(4.0), Some(1.0)]), 1.0);
    assert_eq!(chain_max_do(-f32::MAX, &[Some(4.0), None, Some(99.0)]), 4.0);
}

#[test]
fn point_in_polygon_square() {
    let sq = [
        Point2::from_xy(0.0, 0.0),
        Point2::from_xy(10.0, 0.0),
        Point2::from_xy(10.0, 10.0),
        Point2::from_xy(0.0, 10.0),
    ];
    let inside = Point2::from_xy(5.0, 5.0);
    let outside = Point2::from_xy(20.0, 5.0);
    assert!(point_in_polygon(Some(&inside), 4, &sq, 0.0, 10.0, 0.0, 10.0, interp_x_at_y));
    assert!(!point_in_polygon(Some(&outside), 4, &sq, 0.0, 10.0, 0.0, 10.0, interp_x_at_y));
    assert!(!point_in_polygon(None, 4, &sq, 0.0, 10.0, 0.0, 10.0, interp_x_at_y));
    assert!(!point_in_polygon(Some(&inside), 2, &sq, 0.0, 10.0, 0.0, 10.0, interp_x_at_y));
}

// ---------- init / reset ----------

#[test]
fn init_defaults() {
    let e = SoundEntry::new();
    assert_eq!((e.field_00, e.field_04, e.field_08), (0, 15, 0));
    let g = GrassObjectList::new(3);
    assert_eq!((g.flag, g.value), (3, 0));
    let v = VolatileTriple::new();
    assert_eq!((v.value_0c, v.value_10, v.value_08), (0, 0, 0));
    let f = FormTypeInit::stat_form();
    assert_eq!(f.form_type, 0x20);
    let f2 = FormTypeInit::anm_form();
    assert_eq!((f2.form_type, f2.field_38), (0x4d, 0));
    let ar = ArmorFormInit::new();
    assert_eq!((ar.form_type, ar.armor_data, ar.casting_type), (0x18, 0, 3));
    let big = BigFormInit::new();
    assert_eq!(big.form_type, 0x61);
    assert_eq!(big.field_2c, 0);
    let pk = PackedReset::new();
    let mut packed = PackedState { packed_all: 7, field_080: 9 };
    pk.reset(&mut packed);
    // 正典は u16 パック値: 全体 0 の後に上位バイト 0xff で 0xff00
    assert_eq!(packed.packed_all, 0xff00);
    assert_eq!(packed.field_080, 0);
}

#[test]
fn reset_sequences() {
    let mut s = ZeroFields54 { field_54: 9, field_58: 9, field_5c: 9 };
    s.zero_fields();
    assert_eq!((s.field_54, s.field_58, s.field_5c), (0, 0, 0));
    let mut o = WideReset::default();
    o.field_a4 = 0;
    o.reset_wide();
    assert_eq!(o.field_a4, 1);
    assert_eq!(o.field_70, 0);
    assert_eq!(o.field_74, 0.0);
    let mut d = LevelDefaults::default();
    d.apply_defaults();
    assert_eq!(d.value_54, 32.0);
    assert_eq!(d.first_48, 0x1e);
    assert_eq!(d.last_4a, 0x5a);
    assert_eq!(d.value_58, 0.20000000298023224f32);
    assert_eq!(d.value_5c, 0.5);
    assert_eq!(d.value_60, 10.0);
}

// ---------- accessors / validators ----------

#[test]
fn replace_if_different() {
    let mut o = Replaceable { value: 5usize };
    assert!(!o.replace_if_different(0)); // null の置換は拒否
    assert!(!o.replace_if_different(5)); // 同じ値は拒否
    assert!(o.replace_if_different(9));
    assert_eq!(o.value, 9);
}

#[test]
fn flag_and_mode_accessors() {
    let mut m = MaskFlags { field_48: 0 };
    m.set_mask(0b1010, true);
    assert_eq!(m.field_48, 0b1010);
    m.set_mask(0b0010, false);
    assert_eq!(m.field_48, 0b1000);
    let mut init = ActorFlagsInit { flags_48: 99, flags_4c: 99 };
    init.init_flags();
    assert_eq!(init.flags_4c, 0);
    assert_eq!(init.flags_48, 0x1000_0a4d);
    assert_eq!(mode_code(0x40000), 0x3f);
    assert_eq!(mode_code(0x10000), 0x3d);
    assert_eq!(mode_code(0x20000), 0x3e);
    assert_eq!(mode_code(0x80000), 0x40);
    assert_eq!(mode_code(0x0), 0);
    assert_eq!(mode_code(0x50000), 0); // マスク後の値が列挙ケースに無い
}

#[test]
fn validated_setters() {
    let mut p = PercentHolder { percent_48: 0 };
    assert!(p.set_percent(100));
    assert_eq!(p.percent_48, 100);
    assert!(!p.set_percent(101));
    let mut t = CappedByte { field_49: 0, field_4a: 0x5a };
    assert_eq!(t.set_capped(0x5a), 1);
    assert_eq!(t.set_capped(0x5b), 0);
    let mut lv = LevelHolder { value: 0, min_value: 10 };
    assert!(!lv.set_level(9));
    assert!(lv.set_level(90));
    assert!(!lv.set_level(91));
    let mut r = RangeFloat { field_54: 0.0 };
    assert!(r.set_ranged_512(512.0));
    assert!(!r.set_ranged_512(512.5));
    assert!(!r.set_ranged_512(-0.5));
    let mut u = UnitFloat { field_58: 0.0 };
    assert!(u.set_unit(1.0));
    assert!(!u.set_unit(1.01));
    let mut h = HundredFloat { field_60: 0.0 };
    assert!(!h.set_hundred(0.0)); // ゼロより大きいことが必須
    assert!(h.set_hundred(100.0));
}

#[test]
fn small_predicates() {
    assert!(range_10_to_20(10));
    assert!(range_10_to_20(20));
    assert!(!range_10_to_20(9));
    assert!(!range_10_to_20(21));
    assert!(below_10(9));
    assert!(!below_10(10));
    assert!(bit_is_set(0b100, 2));
    assert!(!bit_is_set(0b100, 32)); // 添字の上限を先に判定
    assert!(!bit_is_set(0b100, 1));
    assert!((to_radians(180.0) - std::f32::consts::PI).abs() < 1e-5);
    assert_eq!(either_flag(0, 3), 1);
    assert_eq!(either_flag(0, 0), 0);
    assert_eq!(level_with_bonus(0x20, 10), 31); // 10+25=35 を 31 に丸める
    assert_eq!(level_with_bonus(0x20, 3), 28);
    assert_eq!(level_with_bonus(0x00, 3), -1);
}

// ---------- lists ----------

#[test]
fn list_search_and_compare() {
    let items = [Some(7i32), Some(8), None, Some(7)];
    assert_eq!(find_first_match(&items, |v| *v == 8), Some(8));
    assert_eq!(find_first_match(&items, |v| *v == 7), Some(7));
    assert_eq!(find_first_match(&items, |v| *v == 1), None);
    let nodes = [
        IdNode { item: Some(IdItem { id: 3 }) },
        IdNode { item: None },
        IdNode { item: Some(IdItem { id: 5 }) },
    ];
    assert_eq!(find_by_id(&nodes, 5).map(|i| i.id), Some(5));
    assert_eq!(find_by_id(&nodes, 4), None);
    assert!(chains_equal(&[1, 2, 3], &[1, 2, 3]));
    assert!(!chains_equal(&[1, 2], &[1, 2, 3]));
    assert!(!chains_equal(&[1, 9], &[1, 2]));
    assert_eq!(index_of_item(&[10usize, 20, 30], 20), 1);
    assert_eq!(index_of_item(&[10usize, 20, 30], 99), -1);
    assert_eq!(index_of_item(&[10usize], 10), 0);
}

#[test]
fn string_find_semantics() {
    let hay = b"hello world hello";
    assert_eq!(string_find(hay, 0, b"world"), 6);
    assert_eq!(string_find(hay, 7, b"hello"), 12);
    assert_eq!(string_find(hay, 0, b"xyz"), u32::MAX);
    assert_eq!(string_find(hay, 3, b""), 3); // 空の検索文字列は count==0 の経路
    assert_eq!(string_find(hay, 99, b""), u32::MAX); // off がサイズ超過
    assert_eq!(string_find(hay, 0, b"hello hello"), u32::MAX);
}

#[test]
fn arena_unlink_and_append() {
    let mut list = ArenaList::new();
    let a = list.push_node();
    let b = list.push_node();
    let c = list.push_node();
    assert_eq!(list.count, 3);
    list.unlink(b);
    assert_eq!(list.count, 2);
    assert_eq!(list.head, Some(a));
    assert_eq!(list.tail, Some(c));
    assert_eq!(list.nodes[a].next, Some(c));
    assert_eq!(list.nodes[c].prev, Some(a));
    assert!(!list.nodes[b].owned);
    let d = list.push_node();
    assert_eq!(list.tail, Some(d));
    assert_eq!(list.nodes[c].next, Some(d));
    assert_eq!(list.count, 3);
}

// ---------- compare / forward ----------

#[test]
fn differs_predicates() {
    let a = DebrisEntry { field_00: 1, text: "x".to_string(), field_01: 2 };
    let b = DebrisEntry { field_00: 1, text: "x".to_string(), field_01: 2 };
    let c = DebrisEntry { field_00: 9, text: "x".to_string(), field_01: 2 };
    assert!(!debris_differs(&[Some(a.clone())], Some(&[Some(b.clone())])));
    assert!(debris_differs(&[Some(a.clone())], Some(&[Some(c.clone())])));
    assert!(debris_differs(&[Some(DebrisEntry::default())], Some(&[])));
    assert!(debris_differs(&[Some(a.clone())], None));
    // 正典は非 null 件数同士の比較: 自リスト末尾の余分な null ノードは
    // 結果に影響しない（旧スライス長比較では true になっていた）
    assert!(!debris_differs(&[Some(a.clone()), None], Some(&[Some(b.clone())])));
    // 非 null 件数が違えば true
    assert!(debris_differs(&[Some(a.clone()), None], Some(&[Some(b.clone()), Some(c.clone())])));
    assert!(debris_differs(&[Some(a)], Some(&[Some(b), Some(c)])));
    // 要素比較: 型は降順、文字列は strcmp 昇順
    let e1 = SortElem { elem_type: 1, text: "b".to_string() };
    let e2 = SortElem { elem_type: 2, text: "a".to_string() };
    assert_eq!(compare_elems(&e2, &e1), -1);
    assert_eq!(compare_elems(&e1, &e2), 1);
    let e3 = SortElem { elem_type: 1, text: "a".to_string() };
    assert!(compare_elems(&e3, &e1) < 0);
}

#[test]
fn chance_and_random() {
    // 生成値は符号なし: 0xFFFFFFFF % 100 = 95（旧符号付き剰余では巨大値化）
    assert!(!chance_roll(0.5, 0xffff_ffff));
    assert!(chance_roll(1.0, 0xffff_ffff)); // 95 < 100
    assert!(chance_roll(0.5, 30));
    assert!(!chance_roll(0.5, 50));
    assert!(chance_roll(1.0, 99));
    assert_eq!(random_item(&[10usize, 20, 30], 5), Some(30)); // 5 % 3 = 2
    assert_eq!(random_item::<usize>(&[], 5), None);
    assert_eq!(random_item(&[10usize], -7), Some(10)); // 符号なしとして回り込む
}

#[test]
fn scaled_value_and_sums() {
    let t = ScaleTarget { value: 2.9, mult: 4, cap: 100 };
    assert_eq!(scaled_result(0x00000, Some(&t)), 24); // (int)2.9=2、2*4*3
    assert_eq!(scaled_result(0x40000, Some(&t)), 0);
    assert_eq!(scaled_result(0x80000, Some(&t)), 0);
    assert_eq!(scaled_result(0x00000, None), 5);
    let big = ScaleTarget { value: 100.0, mult: 4, cap: 50 };
    assert_eq!(scaled_result(0x00000, Some(&big)), 50); // 上限で丸める
    assert_eq!(scaled_result(0x20000, Some(&big)), 1200); // モード 0x20000 は上限を飛ばす
    assert_eq!(sum_two_calls(3u16, 4u16), 7);
    assert_eq!(sum_two_calls(60000u16, 10000u16), 4464); // u16 で回り込む
    assert_eq!(indexed_or_minus_one(255, |_, _| 77), -1);
    assert_eq!(indexed_or_minus_one(3, |a, b| a + b), 5);
}

#[test]
fn scalar_deleting_dtor() {
    use std::cell::RefCell;
    let log = RefCell::new(Vec::new());
    let out = scalar_deleting_destroy(
        0x55usize,
        1,
        || log.borrow_mut().push("dtor"),
        |_| log.borrow_mut().push("free"),
    );
    assert_eq!(out, 0x55);
    assert_eq!(*log.borrow(), vec!["dtor", "free"]);
    let log2 = RefCell::new(Vec::new());
    scalar_deleting_destroy(
        0x55usize,
        0,
        || log2.borrow_mut().push("dtor"),
        |_| log2.borrow_mut().push("free"),
    );
    assert_eq!(*log2.borrow(), vec!["dtor"]);
}

#[test]
fn billboard_path() {
    let mut buf: Vec<u8> = Vec::new();
    build_billboard_path(&mut buf, "tree01.nif");
    assert_eq!(buf, b"Textures\\Trees\\Billboardstree01.dds\0");
    let mut buf2: Vec<u8> = Vec::new();
    build_billboard_path(&mut buf2, "plain");
    // 拡張子なしでも終端 0 は常時書かれる（正典形。旧期待値は終端なし）
    assert_eq!(buf2, b"Textures\\Trees\\Billboardsplain\0");
}

#[test]
fn normalize_with_table() {
    // テーブルはゼロ埋めを使う。value = 3^2+4^2+0 = 25 でビットは非ゼロ。
    let table = [0u32; 256];
    let mut p = Point3f { x: 3.0, y: 4.0, z: 0.0 };
    normalize_point(&mut p, &table);
    // ゼロテーブルでは近似根が微小になり、x,y は 1/value 倍される
    assert!(p.x.is_finite() && p.y.is_finite());
    let mut z = Point3f { x: 0.0, y: 0.0, z: 0.0 };
    normalize_point(&mut z, &table);
    assert_eq!((z.x, z.y, z.z), (0.0, 0.0, 0.0)); // 長さゼロなら scale は 0
}

#[test]
fn normalize_sqrt_table_high_index() {
    // |p|^2 = 2.0: 指数 1 は奇数なので bits に 0x800000 が OR され、
    // 添字は (0x800000 >> 16) = 0x80 = 128 になる。128 要素テーブルでは
    // この定義済み経路がパニックする（実測で確認済み）。
    // ゼロテーブルでは近似根は 1.0 になり、点はそのまま返る。
    let table = [0u32; 256];
    let mut p = Point3f { x: 1.0, y: 1.0, z: 0.0 };
    normalize_point(&mut p, &table);
    assert_eq!((p.x, p.y, p.z), (1.0, 1.0, 0.0));
}

#[test]
fn misc_seams() {
    assert_eq!(oscillator(2.0, 0.5, 3.0, 0.25), (0.25f32 * 3.0 * 2.0).sin() * 0.5);
    assert_eq!(oscillator(2.0, 0.0, 3.0, 0.25), 1.0);
    // 範囲述語は NOR 構造: どちらかの範囲チェックが真なら false、
    // 両方偽なら true（旧 AND 形の期待値を正典側へ直した）
    assert!(!range_within(100.0, 200.0, 350.0));
    assert!(!range_within(100.0, 400.0, 350.0));
    assert!(!range_within(0.0, 200.0, 350.0));
    assert!(range_within(0.0, 0.0, 350.0));
    assert!(range_within(-1.0, 400.0, 350.0));
    // グローバルスロット: 零化前に delete の副作用
    // （センチネルでなければ参照数デクリメント→ヒープ解放）
    use std::cell::RefCell;
    let log = RefCell::new(Vec::new());
    let mut slot = Some(false);
    {
        let mut dec = || log.borrow_mut().push("dec");
        let mut free = || log.borrow_mut().push("free");
        let mut seams = SlotDeleteSeams { decrement_refcount: &mut dec, free_heap: &mut free };
        clear_global_slot(&mut slot, &mut seams);
    }
    assert_eq!(slot, None);
    assert_eq!(*log.borrow(), vec!["dec", "free"]);
    // センチネル（空文字列）ならデクリメントなしで解放のみ
    let log2 = RefCell::new(Vec::new());
    let mut slot2 = Some(true);
    {
        let mut dec = || log2.borrow_mut().push("dec");
        let mut free = || log2.borrow_mut().push("free");
        let mut seams = SlotDeleteSeams { decrement_refcount: &mut dec, free_heap: &mut free };
        clear_global_slot(&mut slot2, &mut seams);
    }
    assert_eq!(slot2, None);
    assert_eq!(*log2.borrow(), vec!["free"]);
    // 保持オブジェクトなしなら delete は無操作
    let log3 = RefCell::new(Vec::new());
    let mut slot3: Option<bool> = None;
    {
        let mut dec = || log3.borrow_mut().push("dec");
        let mut free = || log3.borrow_mut().push("free");
        let mut seams = SlotDeleteSeams { decrement_refcount: &mut dec, free_heap: &mut free };
        clear_global_slot(&mut slot3, &mut seams);
    }
    assert_eq!(slot3, None);
    assert!(log3.borrow().is_empty());
    assert!(form_is_type_with_flag(Some(&FormProbe { form_type: 0x16, flag_a: true, flag_b: true })));
    assert!(!form_is_type_with_flag(Some(&FormProbe { form_type: 0x16, flag_a: true, flag_b: false })));
    assert!(!form_is_type_with_flag(None));
    // 単一フラグ版: 第2条件は存在しないため flag_b は結果に影響しない
    assert!(form_is_type_with_single_flag(Some(&FormProbe { form_type: 0x16, flag_a: true, flag_b: false })));
    assert!(!form_is_type_with_single_flag(Some(&FormProbe { form_type: 0x16, flag_a: false, flag_b: true })));
    assert!(!form_is_type_with_single_flag(Some(&FormProbe { form_type: 0x15, flag_a: true, flag_b: false })));
    assert!(!form_is_type_with_single_flag(None));
}

#[test]
fn weapon_body_chain() {
    // キャスト null なら true
    let mine = WeaponBodyData::default();
    assert!(fo3_esm::nw_b136_compare::body_forward(&mine, None));
    // 全て同じなら false、末尾フィールドだけ違えば true
    let same = WeaponBodyData::default();
    assert!(!fo3_esm::nw_b136_compare::body_forward(&mine, Some(&same)));
    let mut tail = WeaponBodyData::default();
    tail.field_208 = 1;
    assert!(fo3_esm::nw_b136_compare::body_forward(&mine, Some(&tail)));
    // 名前比較は大文字小文字を区別しない
    let mut named = WeaponBodyData::default();
    named.name = Some("Iron".to_string());
    let mut named2 = WeaponBodyData::default();
    named2.name = Some("iron".to_string());
    assert!(!fo3_esm::nw_b136_compare::body_forward(&named, Some(&named2)));
    named2.name = Some("steel".to_string());
    assert!(fo3_esm::nw_b136_compare::body_forward(&named, Some(&named2)));
    // ブロック比較（0x88 バイト側の末尾バイト差）
    let mut blocked = WeaponBodyData::default();
    blocked.block_0f4[0x87] = 1;
    assert!(fo3_esm::nw_b136_compare::body_forward(&mine, Some(&blocked)));
    // パート比較シーム
    let mut parted = WeaponBodyData::default();
    parted.part_1bc_differs = true;
    assert!(fo3_esm::nw_b136_compare::body_forward(&parted, Some(&same)));
}

#[test]
fn short_triple_sign_extends() {
    // 正典フィールドは符号付き short: -1 は -1.0 になる（旧 u16 では 65535.0）
    let t = ShortTriple { field_24: -1, field_26: -2, field_28: 3 };
    let mut out = [0.0f32; 3];
    t.write_floats(&mut out);
    assert_eq!(out, [-1.0, -2.0, 3.0]);
    assert_eq!(t.to_vec3(), [-1.0, -2.0, 3.0]);
    let alt = ShortTripleAlt { field_2a: -1, field_2c: 0, field_2e: 32767 };
    assert_eq!(alt.to_vec3(), [-1.0, 0.0, 32767.0]);
}
