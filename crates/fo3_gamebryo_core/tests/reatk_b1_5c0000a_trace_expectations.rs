use fo3_gamebryo_core::reatk_b1_5c0000a::m01::*;
use fo3_gamebryo_core::reatk_b1_5c0000a::m02::*;

#[test]
fn t9080_copy_with_bounds_alloc_and_unk20_untouched() {
    let src = NavOwner { nav_id: 1, parent_id: 2, flags: 3, path_flags: 4,
        position: Vec3 { x: 1.0, y: 2.0, z: 3.0 }, parent_space: 5, unk20: 99,
        connected: vec![7], preferred: vec![8], doors: vec![9], location: 6,
        bounds: Some([10; 14]) };
    let mut dst = NavOwner { unk20: 42, ..Default::default() };
    let mut log = Vec::new();
    v005d9080(&src, &mut dst, &mut log);
    assert_eq!(dst.nav_id, 1); assert_eq!(dst.location, 6);
    assert_eq!(dst.unk20, 42); // never copied
    assert_eq!(dst.bounds, Some([10; 14]));
    assert_eq!(log, ["copy_connected", "copy_preferred", "copy_doors", "alloc_bounds", "copy_bounds"]);
}

#[test]
fn t9080_no_bounds_frees_destination() {
    let src = NavOwner::default();
    let mut dst = NavOwner { bounds: Some([1; 14]), ..Default::default() };
    let mut log = Vec::new();
    v005d9080(&src, &mut dst, &mut log);
    assert_eq!(dst.bounds, None);
    assert_eq!(log.last().copied(), Some("free_bounds"));
}

#[test]
fn t3ca0_count_squared_items_and_tail_overwrite() {
    let src = CopyRecord { n: 3, f04: 1.5, f08: 2.5,
        tail: CopyTail { f0c: 7.0, n10: 1, ..Default::default() },
        items: Some(vec![[1, 2, 3]; 9]) };
    let mut dst = CopyRecord { items: Some(vec![[9, 9, 9]]), ..Default::default() };
    let mut log = Vec::new();
    v005c3ca0(&src, &mut dst, 123.0, &mut log);
    assert_eq!(dst.n, 3);
    assert_eq!(dst.items.as_ref().unwrap().len(), 9);
    assert_eq!(dst.items.as_ref().unwrap()[8], [1, 2, 3]);
    // tail assignment runs after the seam float store, so source tail wins.
    assert_eq!(dst.tail.f0c, 7.0);
    assert_eq!(log[0], "free_items");
    assert_eq!(log.iter().filter(|e| **e == "copy_item").count(), 9);
}

#[test]
fn t4b00_entry_fields_and_prior_count() {
    let mut queue: Vec<SearchEntry> = vec![SearchEntry { key: SearchKey::default(), link: SearchLink::default(), generation: 0, prior_count: 0, next: 0 }];
    let key = SearchKey { object: 11, index: 2 };
    let link = SearchLink { object: 12, index: 3, parent: 13 };
    let mut grow = |q: &mut Vec<SearchEntry>, e: SearchEntry| { q.push(e); q.len() - 1 };
    let idx = v005d4b00(&key, &link, 77, &mut queue, &mut grow);
    assert_eq!(idx, 1);
    assert_eq!(queue[1].generation, 77);
    assert_eq!(queue[1].prior_count, 1);
    assert_eq!(queue[1].next, -1);
    assert_eq!(queue[1].key.object, 11);
    assert_eq!(queue[1].link.parent, 13);
}

#[test]
fn t4d50_factory_argument_order() {
    let mut seen: Vec<i32> = Vec::new();
    let mut factory = |a: i32, b: i32, c: i32, d: i32, e: i32| { seen = vec![a, b, c, d, e]; 55 };
    let mut log = Vec::new();
    let obj = v005c4d50(1, 2, 3, &mut factory, &mut log);
    assert_eq!(seen, [1, 3, 2, 3, 1]); // (a1, a3, a2, a3, 1)
    assert_eq!(obj, 55);
    assert_eq!(log, ["addref:55", "setup:55", "configure_default:55", "manager_add:55:1", "release:55"]);
}

#[test]
fn t97a0_two_pass_sizes_and_swap() {
    let records = [SaveRecord { id: 0x01020304, data_size: Some(10), count_a: 1, count_b: 2, count_c: 3 },
                   SaveRecord { id: 5, data_size: None, count_a: 0, count_b: 0, count_c: 0 }];
    let mut log = Vec::new();
    v005d97a0(&records, true, &mut log);
    assert_eq!(log[0], "begin");
    assert_eq!(log[1], "write_header:REVN:11");
    // pass 1 sizes: (10+28)+4=42 and 28+4=32
    assert!(log.contains(&"alloc:42".to_string()));
    assert!(log.contains(&"alloc:32".to_string()));
    // pass 2 size: (1+2+3)*4+12+4 = 40, swapped id 0x04030201 = 67372545
    assert!(log.contains(&"alloc:40".to_string()));
    assert!(log.contains(&"write_id:67305985".to_string()));
    assert_eq!(log.last().map(|s| s.as_str()), Some("finish"));
}

#[test]
fn tf580_corner_skip_and_rejections() {
    let verts = [TriPoint { x: 0.0, y: 0.0, z: 0.0 }, TriPoint { x: 3.0, y: 0.0, z: 0.0 },
                 TriPoint { x: 0.0, y: 3.0, z: 0.0 }, TriPoint { x: 1.0, y: 1.0, z: 0.0 }];
    let mut no_hit = |_: TriPoint, _: TriPoint, _: TriPoint, _: TriPoint, _: f32, _: f32| false;
    let mut no_region = |_: TriPoint, _: f32, _: f32| false;
    assert!(v005df580(&verts, &[0, 1, 2, 3], 0, 1, 2, &mut no_hit, &mut no_region));
    let mut hit = |_: TriPoint, _: TriPoint, _: TriPoint, _: TriPoint, _: f32, _: f32| true;
    assert!(!v005df580(&verts, &[3], 0, 1, 2, &mut hit, &mut no_region));
    let mut region_hit = |_: TriPoint, _: f32, _: f32| true;
    assert!(!v005df580(&verts, &[], 0, 1, 2, &mut no_hit, &mut region_hit));
}

#[test]
fn t2d60_zero_verts_writes_no_triangle_block() {
    let mut log = Vec::new();
    let out = v005c2d60([1, 2, 3], [4, 5, 6], &[], &[[7, 8, 9]], false, &mut log);
    assert_eq!(out.len(), 24 + 4); // two triples + two halfword counts only
    assert!(log.is_empty());
    let mut log2 = Vec::new();
    let out2 = v005c2d60([0x01020304, 0, 0], [0, 0, 0], &[[1, 2, 3]], &[[4, 5, 6]], true, &mut log2);
    assert_eq!(out2.len(), 24 + 4 + 12 + 6);
    assert_eq!(&out2[0..4], &[0x01, 0x02, 0x03, 0x04]); // native-order bytes of swapped value on LE host readback
    assert_eq!(log2, ["alloc_verts", "free_verts", "alloc_tris", "free_tris"]);
}

#[test]
fn tf640_negative_cell_paths() {
    let mut st = PickState { nearest_dist: 1000.0, last_form: 999, ..Default::default() };
    let mut map = |_key: u32| Some(0i32);
    // cell -1, point within radius (dist 0 < 4): first set, reject
    let r = v005cf640(&mut st, 7, 42, 0, [0.0, 0.0, 0.0], &mut map, 10, &[-1], &[[0.0, 0.0, 9.0]], 2.0, [5.0, 5.0, 5.0]);
    assert!(!r); assert_eq!(st.first, Some(7));
    // cell -1, no point within radius: accept
    let mut st2 = PickState { nearest_dist: 1000.0, last_form: 999, ..Default::default() };
    let r2 = v005cf640(&mut st2, 7, 42, 0, [0.0, 0.0, 0.0], &mut map, 10, &[-1], &[[10.0, 0.0, 0.0]], 2.0, [5.0, 5.0, 5.0]);
    assert!(r2);
}

#[test]
fn tf640_blocked_cell_and_nearest_update() {
    let mut st = PickState { nearest_dist: 1000.0, last_form: 999, ..Default::default() };
    let mut map = |_key: u32| Some(0i32);
    let r = v005cf640(&mut st, 7, 42, 0, [0.0; 3], &mut map, 10, &[3], &[], 2.0, [5.0; 3]);
    assert!(!r); assert_eq!(st.blocked, Some(7));
    // no hit: blocked already set -> reject before nearest update
    let mut nomap = |_key: u32| None;
    let r2 = v005cf640(&mut st, 8, 43, 1, [0.0; 3], &mut nomap, 10, &[3], &[], 2.0, [1.0, 0.0, 0.0]);
    assert!(!r2); assert_eq!(st.nearest, None);
    // fresh state, no hit: nearest updated (dist 1 < 1000), still returns false
    let mut st3 = PickState { nearest_dist: 1000.0, last_form: 999, ..Default::default() };
    let r3 = v005cf640(&mut st3, 8, 43, 1, [0.0; 3], &mut nomap, 10, &[3], &[], 2.0, [1.0, 0.0, 0.0]);
    assert!(!r3); assert_eq!(st3.nearest, Some(8)); assert_eq!(st3.nearest_dist, 1.0);
}

use fo3_gamebryo_core::reatk_b1_5c0000a::m03::*;
use fo3_gamebryo_core::reatk_b1_5c0000a::m04::*;

#[test]
fn t7000_empty_segments_fail() {
    let mut log = Vec::new();
    let r = v005d7000(&[], &[WEntry::default()], WPoint::default(), 1.0, 9, 10.0, false,
        &mut |_, _, _, _, _| None, &mut |_, _, _| None, &mut |_, _, _| false,
        &mut |_, _| None, &mut |_, _| None, &mut |_, _, _, _| true,
        &mut |_, _| 0.0, &mut |p| p, &mut log);
    assert!(!r);
}

#[test]
fn t7000_happy_path_narrow_probe() {
    let seg = WSegment { second: [4.0, 5.0], b: WLocation { p: WPoint { x: 0.0, y: 0.0, z: 0.0 }, ..Default::default() }, ..Default::default() };
    let entry = WEntry { node: 3, node_pos: WPoint { x: 0.0, y: 0.0, z: 0.0 }, node_radius: 2.0, index: 7, val: 0.0 };
    let mut log = Vec::new();
    let r = v005d7000(&[seg], &[entry], WPoint { x: 10.0, y: 0.0, z: 1.0 }, 2.0, 9, 10.0, false,
        &mut |_, _, _, _, _| Some(WTangents { x: 1.0, y: 0.0, u: 0.0, v: 1.0, side: 4 }),
        &mut |_, _, _| Some(WLocation { p: WPoint { x: 0.0, y: 0.0, z: 0.0 }, ..Default::default() }),
        &mut |_, _, _| true,
        &mut |_, _| None,
        &mut |_, _| Some(WLocation { p: WPoint { x: 10.0, y: 2.0, z: 1.0 }, ..Default::default() }),
        &mut |_, _, _, _| true,
        &mut |_, _| 0.0,
        &mut |p| p, // identity normalise seam: delta (10,2,0) scaled by 20
        &mut log);
    assert!(r);
    // hit.p.x = 10 - 10*20 = -190
    assert_eq!(log[0], "append_segment:4:-190");
    assert_eq!(log[1], "append_entry:9:4:0");
}

#[test]
fn t7000_tangents_failure_stops() {
    let seg = WSegment::default();
    let entry = WEntry::default();
    let mut log = Vec::new();
    let r = v005d7000(&[seg], &[entry], WPoint::default(), 1.0, 9, 200.0, false,
        &mut |_, _, _, _, _| None, &mut |_, _, _| None, &mut |_, _, _| false,
        &mut |_, _| None, &mut |_, _| None, &mut |_, _, _, _| true,
        &mut |_, _| 0.0, &mut |p| p, &mut log);
    assert!(!r); assert!(log.is_empty());
}

#[test]
fn tdef10_no_redraw_when_sum_within_one() {
    let mut g = [0.25f32, 0.5].into_iter();
    let mut global = move || g.next().unwrap();
    let mut fallback_calls = 0;
    let mut fallback = || { fallback_calls += 1; 0.0 };
    let p = v005def10(TPoint { x: 0.0, y: 0.0, z: 0.0 }, TPoint { x: 4.0, y: 0.0, z: 0.0 }, TPoint { x: 0.0, y: 4.0, z: 0.0 }, &mut global, &mut fallback);
    assert_eq!(fallback_calls, 0);
    // 0 + (4,0,0)*0.25 + (0,4,0)*0.5 = (1, 2, 0)
    assert_eq!(p, TPoint { x: 1.0, y: 2.0, z: 0.0 });
}

#[test]
fn tdef10_redraw_loop_uses_fallback() {
    let mut g = [0.9f32, 0.9].into_iter();
    let mut global = move || g.next().unwrap();
    let mut f = [0.8f32, 0.8, 0.25, 0.25].into_iter();
    let mut fallback = move || f.next().unwrap();
    let p = v005def10(TPoint { x: 0.0, y: 0.0, z: 0.0 }, TPoint { x: 4.0, y: 0.0, z: 0.0 }, TPoint { x: 0.0, y: 4.0, z: 0.0 }, &mut global, &mut fallback);
    // first fallback pair (0.8,0.8) still >1, second pair (0.25,0.25) used
    assert_eq!(p, TPoint { x: 1.0, y: 1.0, z: 0.0 });
}

#[test]
fn tda310_absent_key_noop_and_update_path() {
    let mut log = Vec::new();
    v005da310(5, &mut |_| None, &mut |_| None, &mut |_| None, &mut log);
    assert!(log.is_empty());
    let mut log2 = Vec::new();
    v005da310(5, &mut |_| Some(77), &mut |_| Some(88), &mut |_| Some(true), &mut log2);
    assert_eq!(log2, ["notify:77", "smart_from:77", "cleanup:77", "free:77", "erase:5", "table_update:true", "smart_release"]);
    // predicate false: no update
    let mut log3 = Vec::new();
    v005da310(5, &mut |_| Some(77), &mut |_| Some(88), &mut |_| Some(false), &mut log3);
    assert!(!log3.iter().any(|e| e.starts_with("table_update")));
}

#[test]
fn t73e0_threshold_is_strict() {
    let edges = [NEdge { mesh: 1, triangle: 2, edge: 0 }, NEdge { mesh: 1, triangle: 3, edge: 1 }];
    let mut log = Vec::new();
    // radius 1 -> threshold 4. edge0 dist_sq = 1 (<4, added); edge1 dist_sq = 4 (not <4)
    let r = v005d73e0(true, &edges, 1.0, &mut |e| if e.triangle == 2 { ([0.0, 0.0, 0.0], [1.0, 0.0, 0.0]) } else { ([0.0, 0.0, 0.0], [2.0, 0.0, 0.0]) }, &mut log);
    assert!(r); assert_eq!(log, ["add:2:0"]);
    let mut log2 = Vec::new();
    assert!(!v005d73e0(false, &edges, 1.0, &mut |_| ([0.0; 3], [0.0; 3]), &mut log2));
}

#[test]
fn t8890_enabled_preset_and_versions() {
    let mut o = OpacityOwner::default();
    let mut log = Vec::new();
    v005c8890(&mut o, true, &mut log);
    assert_eq!(o.f94.value, 0.10000000149011612f32);
    assert_eq!(o.fa4.value, 0.17499999701976776f32);
    assert_eq!(o.f50.value, 0.25);
    assert_eq!(o.f78.value, 0.3499999940395355f32);
    assert_eq!(o.f50.version, 1); assert_eq!(o.f78.version, 1);
    assert_eq!(log, ["refresh:0x1f:false"]);
    let mut o2 = OpacityOwner::default();
    let mut log2 = Vec::new();
    v005c8890(&mut o2, false, &mut log2);
    assert_eq!(o2.fa4.value, 1.0);
    assert_eq!(o2.f50.value, 0.5);
    assert_eq!(o2.f78.value, 0.75);
    assert_eq!(log2, ["refresh:0x1f:true"]);
}

#[test]
fn t9990_teardown_order() {
    let mut log = Vec::new();
    v005d9990(&[Some(10), None, Some(11)], &[vec![20, 21], vec![]], &mut log);
    assert_eq!(log, ["cleanup:10", "free:10", "cleanup:11", "free:11", "clear_map1",
                      "delete_obj:20", "delete_obj:21", "delete_inner:true", "delete_inner:true",
                      "clear_map2", "set_flag:true"]);
}

#[test]
fn t3410_short_segment_early_return() {
    let (ok, cost) = v005d3410(0, None, OPoint { x: 0.0, y: 0.0, z: 0.0 }, OPoint { x: 0.01, y: 0.0, z: 3.0 },
        &[], false, 2.0, 10.0, &mut |_, _, _| true, &mut |_, _, _| HitInfo::default(), &mut |_, _, _| 0.0);
    assert!(ok);
    assert!((cost - 3.0).abs() < 0.001); // 3D length, 2D len_sq 0.0001 < 0.001
}

#[test]
fn t3410_type5_gate_and_multiplier() {
    let obs = [Obstacle { kind: 5, center: OPoint { x: 5.0, y: 0.0, z: 0.0 }, radius: 2.0, id: 1 }];
    // gate on, mode != 2 -> fail with cost = initial length 10
    let (ok, cost) = v005d3410(1, None, OPoint::default(), OPoint { x: 10.0, y: 0.0, z: 0.0 },
        &obs, true, 2.0, 10.0, &mut |_, _, _| true, &mut |_, _, _| HitInfo { kind: 5, t0: 0.0, t1: 0.0 }, &mut |_, _, _| 1.0);
    assert!(!ok); assert_eq!(cost, 10.0);
    // gate off: cost = 10*2 + (frac (2-1)/2=0.5 * 10 + 1) * seg_len 10 = 20 + 60 = 80
    let (ok2, cost2) = v005d3410(1, None, OPoint::default(), OPoint { x: 10.0, y: 0.0, z: 0.0 },
        &obs, false, 2.0, 10.0, &mut |_, _, _| true, &mut |_, _, _| HitInfo { kind: 5, t0: 0.0, t1: 0.0 }, &mut |_, _, _| 1.0);
    assert!(ok2); assert_eq!(cost2, 80.0);
    // hit type 0: skipped entirely
    let (ok3, cost3) = v005d3410(1, None, OPoint::default(), OPoint { x: 10.0, y: 0.0, z: 0.0 },
        &obs, false, 2.0, 10.0, &mut |_, _, _| true, &mut |_, _, _| HitInfo { kind: 0, t0: 0.0, t1: 0.0 }, &mut |_, _, _| 1.0);
    assert!(ok3); assert_eq!(cost3, 10.0);
}
