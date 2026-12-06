//! トレースだけから書いた期待値 (実装前作成)。
use fo3_gamebryo_core::reatk_b1_e0000b::m03::*;
use fo3_gamebryo_core::reatk_b1_e0000b::Log;

#[test]
fn e7a00_gate() {
    assert!(!form_list_result(false, false, true));
    assert!(!form_list_result(true, false, true));
    assert!(form_list_result(true, true, true));
    assert!(!form_list_result(true, true, false));
}
#[test]
fn e7a30_branches() {
    let mut log = Log::new();
    pair_dispatch(false, true, true, &mut log);
    assert!(log.is_empty());
    let mut log = Log::new();
    pair_dispatch(true, true, true, &mut log);
    assert_eq!(log, ["direct40000", "extra_pair"]);
    let mut log = Log::new();
    pair_dispatch(true, false, true, &mut log);
    assert_eq!(log, ["virtual40000", "extra_pair"]);
    let mut log = Log::new();
    pair_dispatch(true, true, false, &mut log);
    assert_eq!(log, ["virtual40000", "extra_pair"]);
}
#[test]
fn e7e60_dir() {
    // angle seam: normalize is identity seam here; rotation of (0,1,0) around Z by 0 -> (0,1,0) normalized
    let d = direction_from_angle(2.0, 0.0, &|x| x, &|(x, y, z)| {
        let c = 0.0f32.cos(); let s = 0.0f32.sin();
        (x * c - y * s, x * s + y * c, z)
    });
    assert_eq!(d, (0.0, 1.0, 0.0));
}
#[test]
fn e80c0_value4() {
    let mut log = Log::new();
    set_value_flag(4, true, true, &mut log);
    assert_eq!(log, ["clear800000", "store"]);
    let mut log = Log::new();
    set_value_flag(4, true, false, &mut log);
    assert_eq!(log, ["set800000", "store"]);
    let mut log = Log::new();
    set_value_flag(4, false, true, &mut log);
    assert_eq!(log, ["set800000", "store"]);
    let mut log = Log::new();
    set_value_flag(3, true, true, &mut log);
    assert_eq!(log, ["store"]);
}
#[test]
fn e82e0_container_offset() {
    // no base -> false, no calls
    let mut log = Log::new();
    assert!(!container_call(None, 1, 2, 3, 4, &mut log));
    assert!(log.is_empty());
    // type 0x1b -> offset 0x30; type 0x2a -> 0x64; type 0x10 -> no container
    let mut log = Log::new();
    assert!(container_call(Some(0x1b), 1, 2, 3, 4, &mut log));
    assert_eq!(log, ["get_list", "pre_call", "list_call"]);
    let mut log = Log::new();
    assert!(container_call(Some(0x2b), 1, 2, 3, 4, &mut log));
    let mut log = Log::new();
    assert!(!container_call(Some(0x10), 1, 2, 3, 4, &mut log));
    assert!(log.is_empty());
}
#[test]
fn e84e0_has_item() {
    let mut log = Log::new();
    assert!(!has_item(false, true, &mut log));
    assert!(log.is_empty());
    let mut log = Log::new();
    assert!(has_item(true, true, &mut log));
    assert_eq!(log, ["get_list", "query"]);
    let mut log = Log::new();
    assert!(!has_item(true, false, &mut log));
}
#[test]
fn e86c0_pos() {
    let (p, normed) = set_position((1.0, 2.0, 3.0), true, 9.0);
    assert_eq!(p, (1.0, 2.0, 9.0));
    assert!(normed);
    let (p, normed) = set_position((1.0, 2.0, 3.0), false, 9.0);
    assert_eq!(p.2, 3.0);
    assert!(!normed);
}
#[test]
fn e8750_value() {
    assert_eq!(set_scalar(1.5, true, 2.5), (2.5, true));
    assert_eq!(set_scalar(1.5, false, 2.5), (1.5, true));
}
#[test]
fn e88b0_caster() {
    let mut log = Log::new();
    assert!(!get_or_create_caster(true, &mut log));
    assert!(log.is_empty());
    let mut log = Log::new();
    assert!(get_or_create_caster(false, &mut log));
    assert_eq!(log, ["create", "add", "mark"]);
}
#[test]
fn e8980_target() {
    let mut log = Log::new();
    assert_eq!(get_or_create_target(false, false, &mut log), TargetOut::None);
    assert!(log.is_empty());
    let mut log = Log::new();
    assert_eq!(get_or_create_target(true, true, &mut log), TargetOut::Existing);
    let mut log = Log::new();
    assert_eq!(get_or_create_target(true, false, &mut log), TargetOut::Created);
    assert_eq!(log, ["create", "add", "mark"]);
}
#[test]
fn e8eb0_activate() {
    let mut log = Log::new();
    activate_by_id(true, true, true, &mut log);
    assert_eq!(log, ["lookup", "get_extra", "activate"]);
    let mut log = Log::new();
    activate_by_id(true, false, true, &mut log);
    assert_eq!(log, ["lookup"]);
    let mut log = Log::new();
    activate_by_id(false, true, true, &mut log);
    assert_eq!(log, ["lookup"]);
}
#[test]
fn e92b0_unlink() {
    let mut v = vec![true, false, true];
    let n = unlink_children(&mut v);
    assert_eq!(n, 3);
    assert_eq!(v, [false, false, false]);
}
#[test]
fn e93a0_scaled_apply() {
    let mut log = Log::new();
    let out = scaled_apply((2.0, 0.0, -2.0), true, true, &mut log);
    assert!((out.0 - 0.28575346f32).abs() < 1e-6);
    assert_eq!(log, ["lock", "refresh", "apply", "lock"]);
    let mut log = Log::new();
    scaled_apply((2.0, 0.0, -2.0), false, true, &mut log);
    assert!(log.is_empty());
}
#[test]
fn e9410_forward() {
    let mut log = Log::new();
    forward_vec(true, true, (1.0, 2.0, 3.0), &mut log);
    assert_eq!(log, ["lock", "method", "subcall", "lock"]);
    let mut log = Log::new();
    forward_vec(true, false, (1.0, 2.0, 3.0), &mut log);
    assert!(log.is_empty());
}
#[test]
fn e9520_sphere() {
    let mut log = Log::new();
    let (count, radius) = sphere_shape_new(10.0, true, 5, &mut log);
    assert_eq!(count, 6);
    assert!((radius - 1.4287673f32).abs() < 1e-5);
    assert_eq!(log, ["set_cinfo"]);
    let (_, radius) = sphere_shape_new(10.0, false, 5, &mut Log::new());
    assert_eq!(radius, 10.0);
}
#[test]
fn e9610_save_ref() {
    // flag bit5 set -> only begin/end
    let mut log = Log::new();
    save_reference(1 << 5, 42, 1.0, false, false, &mut log);
    assert_eq!(log, ["begin", "end"]);
    // normal: scale 1 -> no scale record; extra8 false
    let mut log = Log::new();
    save_reference(0, 42, 1.0, false, false, &mut log);
    assert_eq!(log, ["begin", "name_rec", "extras_out", "data_rec", "end"]);
    // scale != 1, extra8, swap flag -> swap twice around data record
    let mut log = Log::new();
    save_reference(0, 42, 2.0, true, true, &mut log);
    assert_eq!(log, ["begin", "name_rec", "extras_out", "scale_rec", "mana_rec", "swap", "data_rec", "swap", "end"]);
}
