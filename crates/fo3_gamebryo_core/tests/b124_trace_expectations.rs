//! 期待値はトレースだけから先に書いたもの（実装に合わせていない）。
use fo3_gamebryo_core::b124_block46::geom::*;
use fo3_gamebryo_core::b124_block46::mat::*;
use fo3_gamebryo_core::b124_block46::text::*;
use fo3_gamebryo_core::b124_block46::walk::*;

#[test]
fn plane_classify_signs() {
    // d = n.p - c; d<0 -> 2, d>0 -> 1, d==0 -> 0
    let pl = Plane { nx: 1.0, ny: 0.0, nz: 0.0, constant: 5.0 };
    assert_eq!(plane_classify(&pl, &Point3 { x: 3.0, y: 9.0, z: 9.0 }), 2);
    assert_eq!(plane_classify(&pl, &Point3 { x: 7.0, y: 0.0, z: 0.0 }), 1);
    assert_eq!(plane_classify(&pl, &Point3 { x: 5.0, y: 0.0, z: 0.0 }), 0);
}

#[test]
fn points_within_tolerance() {
    let a = Point3 { x: 1.0, y: 2.0, z: 3.0 };
    let b = Point3 { x: 1.05, y: 2.0, z: 3.4 };
    assert_eq!(points_close(&a, &b, 0.1), 0); // z diff 0.4 > tol
    assert_eq!(points_close(&a, &b, 0.5), 1);
    assert_eq!(points_close(&a, &a, 0.0), 1);
}

#[test]
fn float_compare() {
    assert_eq!(compare_floats(&2.0, &1.0), 1);
    assert_eq!(compare_floats(&1.0, &2.0), -1);
    assert_eq!(compare_floats(&2.0, &2.0), 0);
    assert_eq!(compare_entry_values(&EntryVal { value: 5 }, &EntryVal { value: 5 }), 0);
    assert_eq!(compare_entry_values(&EntryVal { value: 6 }, &EntryVal { value: 5 }), 1);
}

#[test]
fn t_vec3_equal() {
    let a = Point3 { x: 1.0, y: 2.0, z: 3.0 };
    assert_eq!(vec3_equal(&a, &a), 1);
    assert_eq!(vec3_equal(&a, &Point3 { x: 1.0, y: 2.0, z: 4.0 }), 0);
}

#[test]
fn scale_vectors() {
    let s = Point3 { x: 2.0, y: -1.0, z: 0.5 };
    let mut o = Point3 { x: 0.0, y: 0.0, z: 0.0 };
    scale_vec(&mut o, 3.0, &s);
    assert_eq!(o, Point3 { x: 6.0, y: -3.0, z: 1.5 });
    let mut o2 = Point3 { x: 0.0, y: 0.0, z: 0.0 };
    scale_vec_havok(&mut o2, &s);
    assert!((o2.x - 2.0 * 0.1428767293691635) < 1e-12);
}

#[test]
fn t_normalize_vec() {
    let mut v = Point3 { x: 3.0, y: 0.0, z: 4.0 };
    normalize_vec(&mut v);
    assert!((v.x - 0.6).abs() < 1e-6 && (v.z - 0.8).abs() < 1e-6);
    let mut z = Point3 { x: 0.0, y: 0.0, z: 0.0 };
    normalize_vec(&mut z);
    assert_eq!(z, Point3 { x: 0.0, y: 0.0, z: 0.0 });
}

#[test]
fn flag_and_type_tests() {
    let mut words = [0u32; 4];
    words[1] = 1 << 3;
    assert!(flag_test(&words, 32 + 3));
    assert!(!flag_test(&words, 32 + 4));
    assert_eq!(type_in_small_range(None), 0);
    assert_eq!(type_in_small_range(Some(1)), 1);
    assert_eq!(type_in_small_range(Some(11)), 1);
    assert_eq!(type_in_small_range(Some(12)), 0);
    assert!(!typeid_excluded(0x23));
    assert!(!typeid_excluded(0x33));
    assert!(typeid_excluded(0x10));
}

#[test]
fn lengths_and_bounds() {
    let v = Point3 { x: 1.0, y: 2.0, z: 2.0 };
    assert_eq!(squared_length(&v), 9.0);
    assert!((vec_length(&v) - 3.0).abs() < 1e-6);
    let b = Bounds { hx: 1.0, hy: 2.0, hz: 3.0 };
    assert_eq!(point_in_bounds(&b, &[0.5, -2.0, 3.0]), 1);
    assert_eq!(point_in_bounds(&b, &[1.5, 0.0, 0.0]), 0);
    // 境界ちょうどは「< でも > でもない」ので内側
    assert_eq!(point_in_bounds(&b, &[1.0, 2.0, 3.0]), 1);
}

#[test]
fn find_with_pred() {
    let data = [10i32, 20, 30];
    let idx = find_first_from(&data, 0, |e, k| *e == *k, &20);
    assert_eq!(idx, 1);
    let idx2 = find_first_from(&data, 2, |e, k| *e == *k, &20);
    assert_eq!(idx2, u32::MAX);
    let empty: [i32; 0] = [];
    assert_eq!(find_first_from(&empty, 0, |e, k| *e == *k, &1), u32::MAX);
}

#[test]
fn t_any_point_in_area() {
    let pts = [Point3 { x: 0.0, y: 0.0, z: 0.0 }, Point3 { x: 5.0, y: 5.0, z: 0.0 }];
    assert!(any_point_in_area(&pts, |x, y| x > 4.0 && y > 4.0));
    assert!(!any_point_in_area(&pts, |_, _| false));
    assert!(!any_point_in_area(&[], |_, _| true));
}

#[test]
fn slot_and_pair_search() {
    let slots: [SlotEntry<i32>; 3] = [
        SlotEntry { key: 0x1000usize, val: 1 },
        SlotEntry { key: 0x2000usize, val: 2 },
        SlotEntry { key: 0x1000usize, val: 3 },
    ];
    // トレースは 20 スロット固定走査だが、ここでは保持分のみを同順で走査する
    assert!(find_slot(&slots, 0).is_none());
    assert_eq!(find_slot(&slots, 0x2000).map(|s| s.val), Some(2));
    let pairs = [(1u32, 2u32, 100i32), (3, 4, 200), (1, 2, 300)];
    // 一致しても走査は止まらず、最後の一致インデックスが残る
    assert_eq!(find_pair_last(&pairs, 1, 2), 2);
    assert_eq!(find_pair_last(&pairs, 9, 9), -1);
}

#[test]
fn day_of_year_clamps() {
    let dim: [u16; 12] = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    // month>12 -> m=11; day>=dim[m] -> d=dim[m]-1; day = d + sum(dim[0..m])
    assert_eq!(day_of_year(15, 13, &dim), 15 + (31 + 28 + 31 + 30 + 31 + 30 + 31 + 31 + 30 + 31 + 30));
    assert_eq!(day_of_year(1, 1, &dim), 32); // トレース再読: m=1 のとき先行月 dim[0]=31 が加わる（月は 0 始まり前提の写し）
    assert_eq!(day_of_year(31, 2, &dim), 30 + 31 + 28); // トレース再読: 丸めは dim[m]-1（同添字）
}

#[test]
fn matrix_ops() {
    let m = Mat3Rows { rows: [[1.0, 2.0, 3.0], [0.0, 1.0, 4.0], [5.0, 6.0, 0.0]] };
    let v = Point3 { x: 1.0, y: 1.0, z: 1.0 };
    let out = mat_apply(&m, &v);
    assert_eq!(out, Point3 { x: 6.0, y: 5.0, z: 11.0 });
    let t = vec_apply_transposed(&v, &m);
    assert_eq!(t, Point3 { x: 6.0, y: 9.0, z: 7.0 });
}

#[test]
fn matrix_inverse() {
    // 単位行列の随伴/逆行列は単位行列、戻り値 true
    let id = Mat3Rows { rows: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]] };
    let mut d = Mat3Rows { rows: [[0.0; 3]; 3] };
    assert!(mat_invert_into(&id, &mut d));
    assert_eq!(d.rows, id.rows);
    // 特異行列 -> false
    let sing = Mat3Rows { rows: [[0.0; 3]; 3] };
    let mut d2 = Mat3Rows { rows: [[0.0; 3]; 3] };
    assert!(!mat_invert_into(&sing, &mut d2));
    // 失敗時はゼロ化される（呼び出し側ラッパのトレース）
    let mut m = sing;
    invert_or_zero(&mut m);
    assert_eq!(m.rows, [[0.0; 3]; 3]);
}

#[test]
fn sphere_plane() {
    let s = Sphere { center: Point3 { x: 0.0, y: 0.0, z: 0.0 }, radius: 2.0 };
    let p = Plane4 { x: 1.0, y: 0.0, z: 0.0, d: 5.0 };
    // dist = 0 - 5 = -5 <= -2 -> 2
    assert_eq!(sphere_plane_side(&s, &p), 2);
    let p2 = Plane4 { x: 1.0, y: 0.0, z: 0.0, d: -5.0 };
    assert_eq!(sphere_plane_side(&s, &p2), 1);
    let p3 = Plane4 { x: 1.0, y: 0.0, z: 0.0, d: 0.0 };
    assert_eq!(sphere_plane_side(&s, &p3), 0);
}

#[test]
fn misc_math() {
    assert_eq!(round_to_step(2.26, 0.1), ((2.26f32 / 0.1) as i32 + 1) as f32 * 0.1);
    assert_eq!(round_to_step(2.24, 0.1), ((2.24f32 / 0.1) as i32) as f32 * 0.1);
    assert_eq!(percent_of(250), 2.5);
    assert!((lerp_formula(0.0, 10.0, 0.0, 4.0, 1.0) - 2.5).abs() < 1e-6);
    assert_eq!(radius_compare(3.0, 5.0), -1);
    assert_eq!(radius_compare(25.0, 5.0), 0);
    assert_eq!(radius_compare(26.0, 5.0), 1);
}

#[test]
fn angle_wrap_and_heading() {
    assert_eq!(wrap_angle(0.5), 0.5);
    let w = wrap_angle(-0.5);
    assert!((w - (2.0 * std::f32::consts::PI - 0.5)).abs() < 1e-4);
    assert_eq!(heading_angle(&[0.0, 1.0]), 0.0f32.atan2(1.0) + 0.0); // atan(0/1)=0
    assert!((heading_angle(&[1.0, 0.0]) - 1.5707964).abs() < 1e-6);
    assert!((heading_angle(&[-1.0, 0.0]) - 4.712389).abs() < 1e-6);
}

#[test]
fn text_validators() {
    assert_eq!(is_integer_text("123"), 1);
    assert_eq!(is_integer_text("-45"), 1);
    assert_eq!(is_integer_text("-"), 0); // トレース: 次文字が 0 かつ first=='-' のとき本体に入らず RET 0
    assert_eq!(is_integer_text("12a"), 0);
    assert_eq!(is_integer_text(""), 0);
    assert_eq!(is_number_text("1.5"), 1);
    assert_eq!(is_number_text("1.5.2"), 0);
    assert_eq!(is_number_text(""), 0);
    assert_eq!(is_number_text("-"), 0);
    assert_eq!(is_number_text("."), 0);
    assert_eq!(is_number_text("-.5"), 1);
}

#[test]
fn code_map() {
    assert_eq!(map_code(21), 0);
    assert_eq!(map_code(24), 1);
    assert_eq!(map_code(50), 66);
    assert_eq!(map_code(33), 72);
    assert_eq!(map_code(102), 71);
    assert_eq!(map_code(200), -1);
}

#[test]
fn find_text_casefold() {
    let fold = |c: u8| c.to_ascii_lowercase();
    assert_eq!(find_substring_folded(b"Hello World", b"world", fold), Some(6));
    assert_eq!(find_substring_folded(b"abc", b"abd", fold), None);
    assert_eq!(find_substring_folded(b"ab", b"abc", fold), None);
}

#[test]
fn walk_totals() {
    // 全項目走査: 条件を満たす項目の count 合計。途中の空項目で打ち切り。
    let items = [
        WalkItem { blocked: false, low: false, count: 3 },
        WalkItem { blocked: true, low: false, count: 100 },
        WalkItem { blocked: false, low: true, count: 5 },
    ];
    // flag=0 のとき low な項目は数えない
    assert_eq!(sum_counts(&items, false), 3);
    // flag!=0 のとき low も数える（blocked は常に除外）
    assert_eq!(sum_counts(&items, true), 8);
    assert!(any_flagged(&[false, false, true]));
    assert!(!any_flagged(&[false, false]));
    assert_eq!(total_counted(&[(true, 2), (false, 50), (true, 3)]), 5);
    assert_eq!(first_nonnegative(&[-1, -2, 7, 9]), 7);
    assert_eq!(first_nonnegative(&[-1, -2]), -1);
    assert_eq!(first_nonzero(&[0, 0, 4, 5]), 4);
    assert_eq!(first_nonzero(&[0, 0]), 0);
    assert!(any_high(&[(true, false), (true, true)]));
    assert!(!any_high(&[(false, true)]));
}

#[test]
fn group_search() {
    let groups: [(i32, &[i32]); 2] = [(7, &[10, 20, 30]), (8, &[40])];
    assert_eq!(group_index_of(&groups, 7, &20), 1);
    assert_eq!(group_index_of(&groups, 7, &99), -1);
    assert_eq!(group_index_of(&groups, 0, &20), -1);
    assert!(group_contains_key(&[(1, &[5]), (2, &[6])], 6));
    assert!(!group_contains_key(&[(1, &[5])], 9));
    assert_eq!(group_item_at(&groups, 8, 0), Some(&40));
    assert_eq!(group_item_at(&groups, 8, 1), None);
    assert_eq!(group_item_at(&groups, 0, 0), None);
}

#[test]
fn visit_counters() {
    // item と value が両方ある場合、count は 2 回増える（末尾の無条件分を含む）
    let mut out = VisitOut { count: 0, target: 0, selected: None };
    visit_count(&Some(&Some(42i32)), &mut out);
    assert_eq!(out.count, 2);
    assert_eq!(out.selected, Some(42));
    let mut out2: VisitOut<i32> = VisitOut { count: 0, target: 5, selected: None };
    visit_count(&None, &mut out2);
    assert_eq!(out2.count, 1);
    // リスト照合: 見た数が保存されるのは key 一致時のみ
    let mut l = ListMatch { key: 9, seen: 3, saved: 0 };
    visit_list_match(Some(9), &mut l);
    assert_eq!(l.saved, 3);
    assert_eq!(l.seen, 4);
    visit_list_match(Some(1), &mut l);
    assert_eq!(l.saved, 3);
    assert_eq!(l.seen, 5);
    visit_list_match(None, &mut l);
    assert_eq!(l.seen, 5);
}
