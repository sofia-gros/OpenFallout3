//! VV-94 判別テスト: RA-101 の修正16行のうち本クレート分。
//! 各テストは旧形 (f32 逐次計算 / i32 カウンタ / カメラ入力なし) では落ちる値で固定する。
use fo3_gamebryo_core::reatk_b1_680000b::m03::*;
use fo3_gamebryo_core::reatk_b1_680000b::m04::*;
use fo3_gamebryo_core::reatk_b1_680000b::m06::*;
use fo3_gamebryo_core::reatk_b1_680000b::m08::*;
use fo3_gamebryo_core::reatk_b1_680000b::m10::*;
use fo3_gamebryo_core::reatk_b1_680000b::Log;

#[test]
fn vv94_add_entry_count_wraps_at_65536() {
    let mut inp = AddEntryIn::default();
    inp.menu_present = true;
    inp.unk018_present = true;
    inp.tile_has_faa = true;
    inp.count = 65535;
    let out = add_entry_686800(&mut inp, &mut Log::new());
    assert_eq!(out.fac_value, Some(65535u16));
    assert_eq!(out.count_after, 0u16);
}

#[test]
fn vv94_add_entry2_count_wraps_at_65536() {
    let mut inp = AddEntry2In::default();
    inp.parent_present = true;
    inp.template_name = Some("tpl");
    inp.tile_has_faa = true;
    inp.count = 65535;
    let out = add_entry_694bf0(&mut inp, &mut Log::new());
    assert_eq!(out.fac_value, Some(65535u16));
    assert_eq!(inp.count, 0u16);
}

#[test]
fn vv94_node_value_time_uses_double_division() {
    // 16777219 は f32 へ先に丸めると 16777220 になり結果がずれる
    let v = node_value_689260(true, 25.0, 16777219, &mut Log::new()).unwrap();
    assert_eq!(v.1, 0.25);
    assert_eq!(v.2, 16777.21875f32);
}

#[test]
fn vv94_map_inside_offset_sum_uses_double() {
    // scale_x*0.5 + cursor = 1.99999997 (倍精度では切捨て 1、f32 では 2.0 へ丸まる)
    let g = MapGeom { center: Some((0.0, 0.0, 0.0)), frame: Some((0.8, 0.0, 0.0)), scale_x: 3.0, scale_y: 2.0 };
    assert!(map_inside_689650(&g, &mut |p| (p.0, p.1), false, false, 0.49999997, 0.0));
}

#[test]
fn vv94_selection_compare_camera_absent_returns_minus1() {
    let first = vec![(true, Some((0.5f32, 0.5f32)))];
    let second = vec![(false, Some((0.01f32, 0.995f32)))];
    // カメラ無し: 第2リストに近い点があっても両ループは回らず -1
    let r = selection_compare_689d00(true, false, (0.5, 0.5), 100.0, 100.0, 10.0, &first, &second, &mut |p| p);
    assert_eq!(r, -1);
}

#[test]
fn vv94_pick_uv_correction_uses_double() {
    // 正典は2段丸め (積を f32 へ丸めてから倍精度で加算): 1.0498857。
    // 単一丸め (倍精度で積和) では 1.0498859 になり一致しない。
    // (VV-95: RA-105 の再照合で期待値を正典値へ訂正。旧固定値 1.049885869026184 は誤値)
    let adj = UvAdj { mul_x: 0.7124422788619995, add_x: 0.45258384943008423, mul_y: 0.0, add_y: 0.0 };
    let c = UvConsts { x_scale: 1.0 };
    let (ok, out) = pick_screen_uv_69a010(&mut 0, true, Some((true, (0.8383864760398865, 0.0))), true, adj, &c, 1, &mut Log::new());
    assert!(ok);
    assert_eq!(out, Some((1.0498857498168945f32, 0.0)));
}

#[test]
fn vv95_pick_uv_two_stage_rounding_real_consts() {
    // 実定数 (mul_x=0.63, add_x=0.37) での分岐入力:
    // 正典形 (積を f32 丸め→f64 加算) = 0.4710255265235901、
    // 旧単一丸め形 = 0.4710255563259125 で落ちる。
    let adj = UvAdj { mul_x: 0.63, add_x: 0.37, mul_y: 0.0, add_y: 0.0 };
    let c = UvConsts { x_scale: 1.0 };
    let (ok, out) = pick_screen_uv_69a010(&mut 0, true, Some((true, (0.1603579968214035, 0.0))), true, adj, &c, 1, &mut Log::new());
    assert!(ok);
    assert_eq!(out, Some((0.4710255265235901f32, 0.0)));
}

#[test]
fn vv94_progress_threshold_compare_uses_double() {
    // threshold = 1 - 2^-24: 倍精度の境界は 2 - 2^-24、f32 では 2.0 に丸まる。
    // value = 2.0 は倍精度でのみ「超えた」になる
    let mut st = ProgressState { active: true, start: 0.0, next: 0.0 };
    let v = progress_69e230(&mut st, 2.0, 1.0, 0.99999994, 100, 250);
    assert_eq!(v, 2.0);
    assert!(!st.active);
}
