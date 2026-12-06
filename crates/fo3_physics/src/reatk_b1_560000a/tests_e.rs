use crate::reatk_b1_560000a::band_e_00569d60::*;
use crate::reatk_b1_560000a::band_e_0056d6f0::*;
use crate::reatk_b1_560000a::band_e_0056d930::*;

#[test]
fn world_object_gates() {
    let objs = [
        WorldObj { has_shape: false, filter: 0x1e, ref_present: true, ref_ready: true },
        WorldObj { has_shape: true, filter: 0x9e, ref_present: true, ref_ready: true },
        WorldObj { has_shape: true, filter: 0x1f, ref_present: true, ref_ready: true },
        WorldObj { has_shape: true, filter: 0x1e, ref_present: true, ref_ready: false },
    ];
    let mut done = Vec::new();
    process_world_objects(&objs, &|_| false, &mut |i| done.push(i));
    assert_eq!(done, vec![1]);
}

#[test]
fn snap_clears_bit() {
    let mut ev = Vec::new();
    assert_eq!(snap_actor(true, 0xffff, &mut ev), 0xffdf);
    assert_eq!(snap_actor(false, 0xffff, &mut ev), 0xffff);
}

#[test]
fn segment_scale() {
    let mut target = None;
    let mut counter = 99i32;
    let mut f04 = 0.0f32;
    let mut ev = Vec::new();
    let r = segment_query(2.0, true, true, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], &mut target, &mut counter, &mut f04, &mut |sa, _sb, cnt| {
        assert!((sa[0] - 0.14287673).abs() < 1e-7);
        *cnt = 3;
    }, &mut ev);
    assert_eq!(r, 3);
    assert!((target.unwrap() - 0.28575346).abs() < 1e-7);
    assert_eq!(f04, 3.40282e38);
}
