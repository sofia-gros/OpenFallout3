use crate::decal_a::*;
use crate::decal_b::*;
use crate::decal_c::*;

#[test] fn decode_ids() {
    assert_eq!(decode_part_id(2500), 2);
    assert_eq!(decode_part_id(250), 50);
    assert_eq!(decode_part_id(100), 100);
    assert_eq!(decode_part_id(1000), 100); // 1000 is NOT >1000: else-branch loop 1000->100
}
#[test] fn weights_remainder() {
    let w = load_weights(&[0.25, 0.25, 0.25]);
    assert_eq!(w, [0.25, 0.25, 0.25, 0.25]);
}
#[test] fn coord_math() {
    let c = decal_coord(P3 { x: 0.0, y: 0.0, z: 0.0 }, P3::default(), P3 { x: 1.0, y: 0.0, z: 0.0 }, 2.0, 0.001, 0.0);
    assert_eq!(c.x, 0.5);
    assert_eq!(c.z, 1.0);
    let c2 = decal_coord(P3::default(), P3 { x: 1.0, y: 0.0, z: 0.0 }, P3 { x: 1.0, y: 0.0, z: 0.0 }, 2.0, 0.001, 0.0);
    assert_eq!(c2.z, 0.0);
}
#[test] fn select_and_swap() {
    let parts = vec![
        PartIn { enabled: true, id: 1, triangle_count: 10, vertex_count: 5 },
        PartIn { enabled: false, id: 2, triangle_count: 7, vertex_count: 3 },
        PartIn { enabled: true, id: 2500, triangle_count: 4, vertex_count: 2 },
    ];
    // decoded ids 1 and 2 -> mask bits 2 and 3
    let (total, any, sel) = select_parts(&parts, 0b1100);
    assert_eq!(total, 14);
    assert!(any);
    assert_eq!(sel, vec![0, 2]);
    let mut g = vec![1, 2, 3];
    let mut l = vec![4, 5, 6];
    parity_swap(&mut g, &mut l);
    assert_eq!(g, vec![3, 2, 1]);
    assert_eq!(l, vec![6, 5, 4]);
}
#[test] fn limb_walk() {
    // degenerate strip: flip toggles, advance 1, not accepted
    assert_eq!(walk_triangle(true, true, false, false), (1, true, false));
    // degenerate list: advance 3, flip unchanged
    assert_eq!(walk_triangle(false, true, false, true), (3, true, false));
    // accepted strip: advance 1, flip toggles at end
    assert_eq!(walk_triangle(true, false, true, false), (1, true, true));
    assert!(needs_swap(true, true));
    assert!(!needs_swap(false, true));
}
#[test] fn limb_opacity_and_compact() {
    assert_eq!(limb_opacity(0.5, 0.0, 0.001), 0.5);
    let map = vec![-1, 0, 1];
    assert_eq!(compact_weights(&[(0, 0.5), (1, 0.25), (2, 0.75)], &map), vec![(0, 0.25), (1, 0.75)]);
    let (a, any, keep) = limb_select(&[(true, 1, 10), (true, 2, 5)], 0b1100);
    assert_eq!((a, any, keep), (15, true, 2));
}
#[test] fn finalize_no_object() {
    let out = finalize_decal(&DecalIn::default());
    assert!(!out.result);
    assert!(out.was_playing);
    assert!(out.events.is_empty());
}
#[test] fn finalize_shader_path() {
    let inp = DecalIn { has_scene_object: true, shader_flag1: true, shader_flag3: true,
        flag_before_float: true, target_flagged: true, has_parent: true, ..Default::default() };
    let out = finalize_decal(&inp);
    assert!(out.result);
    let pos = |s: &str| out.events.iter().position(|e| e == s).unwrap();
    assert!(pos("shader:flag11") < pos("shader:flag28"));
    assert!(pos("shader:flag28") < pos("shader:flag27"));
    assert!(pos("shader:flag27") < pos("shader:flag53"));
}
#[test] fn finalize_tail_overflow() {
    let inp = DecalIn { has_scene_object: true, tail_count: 5, tail_limit: 5, has_parent: true, ..Default::default() };
    let out = finalize_decal(&inp);
    assert_eq!(out.tail_count, 5);
    assert!(out.events.iter().any(|e| e == "manager:remove-head"));
}
#[test] fn finalize_no_parent() {
    let inp = DecalIn { has_scene_object: true, has_parent: false, ..Default::default() };
    let out = finalize_decal(&inp);
    assert!(!out.result);
    assert!(out.was_playing);
}
#[test] fn effect_math() {
    assert_eq!(effect_level(Some('3'), 0), 3);
    assert_eq!(effect_level(None, 7), 7);
    assert_eq!(effect_chance(3, 0.5), 150.0);
    assert!(chance_passes(100, 150.0));
    assert!(!chance_passes(100, 50.0));
    assert_eq!(linear_speed(10.0, 50.0), 5.0);
    assert_eq!(angular_speed(2.0, 10.0), 2.0 * 90.1);
    assert_eq!(to_world(3.0, 2.0), 6.0);
}
