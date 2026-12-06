//! d01 のトレース期待値（本体トレースだけから実装より先に記述）。
//! 対象: 0x00479030, 0x0046cae0, 0x0047b2f0。
use fo3_gamebryo_core::reatk_b1_460000d::d01::*;
use std::cell::RefCell;
use std::rc::Rc;

fn tex(chain: &[usize], name: &str) -> Texture {
    Texture { rtti_chain: chain.to_vec(), file_name: name.to_string() }
}

#[test]
fn refresh_no_property_returns_false() {
    let mut obj = AvObject { property3: None, children: None };
    let mut conv = |_: &str| -> Option<String> { None };
    let mut load = |_: &str| -> Option<Texture> { None };
    assert!(!refresh_source_textures(&mut obj, 99, &mut conv, &mut load));
}

#[test]
fn refresh_property_type_out_of_range_returns_false() {
    // IsTexturing: type が 7..=11 の範囲外なら対象外。
    let mut prop = TexProp { prop_type: 6, map_count: 1, textures: vec![vec![Some(tex(&[99], "a.dds"))]] };
    let mut obj = AvObject { property3: Some(prop.clone()), children: None };
    let mut conv = |_: &str| -> Option<String> { Some("x".to_string()) };
    let mut load = |_: &str| -> Option<Texture> { Some(tex(&[99], "b.dds")) };
    assert!(!refresh_source_textures(&mut obj, 99, &mut conv, &mut load));
    prop.prop_type = 12;
    obj.property3 = Some(prop);
    assert!(!refresh_source_textures(&mut obj, 99, &mut conv, &mut load));
}

#[test]
fn refresh_source_texture_replaced_and_marks_changed() {
    let prop = TexProp { prop_type: 7, map_count: 1, textures: vec![vec![Some(tex(&[1, 99], "old.dds")), None, None, None, None, None]] };
    let mut obj = AvObject { property3: Some(prop), children: None };
    let seen = Rc::new(RefCell::new(Vec::new()));
    let seen2 = seen.clone();
    let mut conv = move |name: &str| -> Option<String> { seen2.borrow_mut().push(name.to_string()); Some("converted".to_string()) };
    let mut load = |_: &str| -> Option<Texture> { Some(tex(&[99], "new.dds")) };
    assert!(refresh_source_textures(&mut obj, 99, &mut conv, &mut load));
    assert_eq!(seen.borrow().as_slice(), ["old.dds"]);
    let p = obj.property3.as_ref().unwrap();
    assert_eq!(p.textures[0][0].as_ref().unwrap().file_name, "new.dds");
}

#[test]
fn refresh_loader_failure_keeps_texture_and_false() {
    let prop = TexProp { prop_type: 11, map_count: 1, textures: vec![vec![Some(tex(&[99], "old.dds")), None, None, None, None, None]] };
    let mut obj = AvObject { property3: Some(prop), children: None };
    let mut conv = |_: &str| -> Option<String> { Some("converted".to_string()) };
    let mut load = |_: &str| -> Option<Texture> { None };
    assert!(!refresh_source_textures(&mut obj, 99, &mut conv, &mut load));
    assert_eq!(obj.property3.as_ref().unwrap().textures[0][0].as_ref().unwrap().file_name, "old.dds");
}

#[test]
fn refresh_non_source_and_empty_path_skipped() {
    // 非 SourceTexture は変換 seam 自体が呼ばれない。変換結果が空文字なら読み込みしない。
    let prop = TexProp { prop_type: 8, map_count: 1, textures: vec![vec![Some(tex(&[5], "other.dds")), Some(tex(&[99], "src.dds")), None, None, None, None]] };
    let mut obj = AvObject { property3: Some(prop), children: None };
    let calls = Rc::new(RefCell::new(0usize));
    let c2 = calls.clone();
    let mut conv = move |_: &str| -> Option<String> { *c2.borrow_mut() += 1; Some(String::new()) };
    let loads = Rc::new(RefCell::new(0usize));
    let l2 = loads.clone();
    let mut load = move |_: &str| -> Option<Texture> { *l2.borrow_mut() += 1; None };
    assert!(!refresh_source_textures(&mut obj, 99, &mut conv, &mut load));
    assert_eq!(*calls.borrow(), 1);
    assert_eq!(*loads.borrow(), 0);
}

#[test]
fn refresh_recurses_into_children() {
    let child_prop = TexProp { prop_type: 9, map_count: 1, textures: vec![vec![Some(tex(&[99], "kid.dds")), None, None, None, None, None]] };
    let child = AvObject { property3: Some(child_prop), children: None };
    let mut obj = AvObject { property3: None, children: Some(vec![child]) };
    let mut conv = |_: &str| -> Option<String> { Some("p".to_string()) };
    let mut load = |_: &str| -> Option<Texture> { Some(tex(&[99], "loaded.dds")) };
    assert!(refresh_source_textures(&mut obj, 99, &mut conv, &mut load));
}

#[test]
fn box_dimensions_mutates_input_and_extents() {
    let mut b = DebugBox::default();
    let mut dims = Point3 { x: -2.0, y: 5.0, z: -3.0 };
    set_box_dimensions(&mut b, &mut dims, Point3 { x: 0.0, y: 0.0, z: 0.0 });
    assert_eq!((dims.x, dims.y, dims.z), (2.0, 0.0, 3.0));
    assert_eq!((b.extents.x, b.extents.y, b.extents.z), (2.0, 0.0, 3.0));
}

#[test]
fn box_mesh24_vertices_written_in_trace_order() {
    let mut b = DebugBox::default();
    b.mesh24 = Some(DebugNodeBox::default());
    let mut dims = Point3 { x: 2.0, y: 9.0, z: 3.0 };
    set_box_dimensions(&mut b, &mut dims, Point3::default());
    let v = &b.mesh24.as_ref().unwrap().data.vertices;
    // y は 0 に潰された後の extents で書かれる。
    let expect = [
        (-2.0, 0.0, 3.0), (2.0, 0.0, 3.0), (2.0, 0.0, 3.0), (-2.0, 0.0, 3.0),
        (-2.0, 0.0, -3.0), (2.0, 0.0, -3.0), (2.0, 0.0, -3.0), (-2.0, 0.0, -3.0),
    ];
    assert_eq!(v.len(), 8);
    for (i, e) in expect.iter().enumerate() {
        assert_eq!((v[i].x, v[i].y, v[i].z), *e, "vertex {i}");
    }
    assert_eq!(b.mesh24.as_ref().unwrap().data.notify_log, vec![1]);
}

#[test]
fn box_mesh28_strip_uses_corner_reuse_pattern() {
    let mut b = DebugBox::default();
    b.mesh28 = Some(DebugNodeBox::default());
    let mut dims = Point3 { x: 1.0, y: 4.0, z: 2.0 };
    set_box_dimensions(&mut b, &mut dims, Point3::default());
    let v = &b.mesh28.as_ref().unwrap().data.vertices;
    assert_eq!(v.len(), 16);
    // corner0=(-x,0,z), corner4=(-x,0,-z): v[4]==v[0], v[9]==v[5]。
    assert_eq!((v[4].x, v[4].y, v[4].z), (v[0].x, v[0].y, v[0].z));
    assert_eq!((v[9].x, v[9].y, v[9].z), (v[5].x, v[5].y, v[5].z));
    assert_eq!((v[10].x, v[10].y, v[10].z), (v[3].x, v[3].y, v[3].z));
    assert_eq!(b.mesh28.as_ref().unwrap().data.notify_log, vec![1]);
}

#[test]
fn box_root_path_radius_and_call_order() {
    let mut b = DebugBox::default();
    b.mesh24 = Some(DebugNodeBox::default());
    b.root = Some(RootNode::default());
    let mut dims = Point3 { x: 2.0, y: 5.0, z: 3.0 };
    set_box_dimensions(&mut b, &mut dims, Point3 { x: 7.0, y: 8.0, z: 9.0 });
    // 変更後の寸法は (2,0,3): radius は x=2 から始まり z 条件 (3>0 && 3>2) で 3 になる。
    let data = &b.mesh24.as_ref().unwrap().data;
    assert_eq!(data.bound_radius, 3.0);
    assert_eq!((data.bound_center.x, data.bound_center.y, data.bound_center.z), (7.0, 8.0, 9.0));
    assert_eq!(b.root.as_ref().unwrap().log, vec!["update_geometry", "update_downward"]);
    assert_eq!(b.mesh24.as_ref().unwrap().refresh_count, 1);
    assert_eq!(b.root.as_ref().unwrap().upward_calls, 1);
}

#[test]
fn updater_flag_off_calls_first_only() {
    let state = GameStateBig::default();
    let log = Rc::new(RefCell::new(Vec::new()));
    let l1 = log.clone();
    let mut first = move || l1.borrow_mut().push("first");
    let l2 = log.clone();
    let mut second = move || l2.borrow_mut().push("second");
    updater_tick(&state, &mut first, &mut second);
    assert_eq!(log.borrow().as_slice(), ["first"]);
}

#[test]
fn updater_flag_on_calls_both_in_order() {
    let mut state = GameStateBig::default();
    state.flag5a9 = true;
    let log = Rc::new(RefCell::new(Vec::new()));
    let l1 = log.clone();
    let mut first = move || l1.borrow_mut().push("first");
    let l2 = log.clone();
    let mut second = move || l2.borrow_mut().push("second");
    updater_tick(&state, &mut first, &mut second);
    assert_eq!(log.borrow().as_slice(), ["first", "second"]);
}
