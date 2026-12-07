use fo3_gamebryo_core::reatk_b1_7e0000::m03::*;
use fo3_gamebryo_core::reatk_b1_7e0000::m04::*;
use fo3_gamebryo_core::reatk_b1_7e0000::m05::*;
use fo3_gamebryo_core::reatk_b1_7e0000::m06::*;
use fo3_gamebryo_core::reatk_b1_7e0000::m07::*;
use fo3_gamebryo_core::reatk_b1_7e0000::m08::*;
use fo3_gamebryo_core::reatk_b1_7e0000::m09::*;
use fo3_gamebryo_core::reatk_b1_7e0000::m10::*;
use fo3_gamebryo_core::reatk_b1_7e0000::m11::*;
use fo3_gamebryo_core::reatk_b1_7e0000::Stream;

#[test]
fn t_ee3a0() {
    let mut s = Stream::default(); let mut refs = Vec::new();
    v007ee3a0(&mut s, [1, 2, 3, 4], [5, 6], 2, &mut refs);
    assert_eq!(s.sizes, vec![4, 4, 4, 1, 1, 4, 4]);
    assert_eq!(refs.len(), 3);
}
#[test]
fn t_ea3c0() {
    let mut rep = Vec::new();
    let (out, len, ovf) = v007ea3c0(true, false, false, 0, &mut rep, &mut || {});
    assert_eq!(&out[0..4], &0x424c4f4bu32.to_le_bytes());
    assert_eq!(len, Some((out.len() - 4) as u16));
    assert!(!ovf);
}
#[test]
fn t_eda90() {
    let mut cached = 9u32; let mut log = Vec::new();
    let adopted = v007eda90(9, 77, 0, Some(9), &mut cached, &mut log);
    assert_eq!(adopted, (Some(77), Some(77)));
    assert_eq!(cached, 0);
    let mut cached = 3u32; let mut log = Vec::new();
    let adopted = v007eda90(9, 0, 0, Some(9), &mut cached, &mut log);
    assert_eq!(adopted, (Some(0), Some(0)));
}
#[test]
fn t_e9f80_ed950() {
    let mut rep9 = Vec::new();
    assert_eq!(v007e9f80(true, &[true, false, true], false, false, 0, 0, 0, &mut rep9), 48);
    let mut s = Stream::new(vec![0; 64]);
    let list = v007ed950(&mut s, &[5, 7], &mut |_| {});
    assert_eq!(list, vec![7, 5]);
}
#[test]
fn t_efc90() {
    let mut st = (true, 5u32, 8u32); let mut ev = Vec::new();
    v007efc90(&mut st, 3, false, &mut ev);
    assert_eq!(st, (true, 3, 8));
    let mut st = (true, 5u32, 8u32); let mut ev = Vec::new();
    v007efc90(&mut st, 2, true, &mut ev);
    assert_eq!(st, (true, 2, 2));
    let mut st = (false, 0u32, 0u32); let mut ev = Vec::new();
    v007efc90(&mut st, 4, false, &mut ev);
    assert_eq!(st, (true, 4, 4));
}
#[test]
fn t_e9e80() {
    assert!(v007e9e80((1, 2, 3), 0, 100, 5, &[true]));
    assert!(!v007e9e80((0, 0, 0), 0, 100, 5, &[false]));
    assert!(v007e9e80((0, 0, 0), 0, 100, 0, &[false]));
}
#[test]
fn t_eefe0() {
    let mut out = (0i32, 0.0f32, 0u32, 0.0f32);
    v007eefe0(true, false, 9, 10, 20.0, &|_| (1.0, 2.0), &mut out);
    assert_eq!(out.0, 0);
    assert_eq!(out.2, 11);
}
#[test]
fn t_f2960_f9a40() {
    let mut st = (0u32, 0u32); let mut ev = Vec::new();
    v007f2960(&mut st, 5, true, &mut ev);
    assert_eq!(st, (5, 5)); assert_eq!(ev[0], "alloc");
    let mut cur = (3u32, 10u32);
    let r = v007f9a40(&mut cur, 2, 9, 7, 9, 16, true);
    assert_eq!(r, Some((0, 16, 16, 16)));
    assert_eq!(cur.0, 4);
    let mut cur = (10u32, 10u32);
    assert_eq!(v007f9a40(&mut cur, 2, 9, 7, 9, 16, true), None);
    assert_eq!(cur.0, 0);
}
#[test]
fn t_fa450() {
    let mut log = Vec::new();
    let q = v007fa450(2, 2, 8, 4, 16, (0.0, 0.0), (1.0, 1.0), &mut log);
    assert_eq!(q.len(), 9);
}
#[test]
fn t_eeb40() {
    let mut st = (false, 0i32);
    let mut log = Vec::new();
    let nodes = v007eeb40(Some(1), true, &|x| if x == 1 { Some(2) } else if x == 2 { Some(1) } else { None }, &mut st, &mut log);
    assert_eq!(nodes, vec![1, 2]);
    assert!(st.0); assert_eq!(st.1, 0);
}
#[test]
fn t_e13a0() {
    let mut st = (0.0f32, false, false); let mut log = Vec::new();
    assert!(!v007e13a0(true, 0.0, false, false, 0, (5.0, 1.0), 1.0, 2.0, true, &mut st, &mut log));
    let mut st = (0.0f32, false, false); let mut log = Vec::new();
    assert!(v007e13a0(false, 0.5, false, false, 0, (5.0, 1.0), 1.0, 2.0, true, &mut st, &mut log));
    assert!(st.1); assert!(st.2);
}
#[test]
fn t_ed0d0_e92d0() {
    let mut log = Vec::new();
    let (out, count) = v007ed0d0(true, &[11, 22], Some(3), None, [1, 2, 3, 4], 0, false, false, &mut log);
    assert_eq!(count, 2);
    assert_eq!(&out[6..8], &[2, 0]);
    let mut idx = 0usize; let mut log = Vec::new();
    assert_eq!(v007e92d0(false, Some(false), &mut idx, 5, 0.0, false, false, false, [0.0; 3], &mut [0.0; 3], &mut log), -1);
    let mut idx = 0usize; let mut log = Vec::new();
    assert_eq!(v007e92d0(false, None, &mut idx, 5, 20000.0, true, false, false, [0.0; 3], &mut [0.0; 3], &mut log), -2);
    let mut idx = 0usize; let mut log = Vec::new();
    assert_eq!(v007e92d0(false, None, &mut idx, 5, 0.0, false, true, true, [0.0; 3], &mut [0.0; 3], &mut log), 1);
    assert_eq!(idx, 2);
}
#[test]
fn t_e2a70_bucket_e3050() {
    assert!(v007e2a70(true, Some(7), None, None, None, &[(Some(7), None, None)]));
    assert!(!v007e2a70(false, Some(7), None, None, None, &[(Some(7), None, None)]));
    assert_eq!(round_up_bucket(3), 4);
    assert_eq!(round_up_bucket(5), 8);
    assert_eq!(round_up_bucket(17), 32);
    assert_eq!(round_up_bucket(100), 128);
    assert_eq!(round_up_bucket(600), 1024);
    assert_eq!(v007e3050(3, 1, &[[0.0; 3], [1.0; 3], [2.0; 3]], [9.0; 3]), [2.0; 3]);
    assert_eq!(v007e3050(3, 0, &[[0.0; 3], [1.0; 3], [2.0; 3]], [9.0; 3]), [1.0; 3]);
}
#[test]
fn t_f0140_e1730() {
    let mut added = Vec::new();
    let r = v007f0140(true, true, Some((1, 0)), false, true, true, false, 48, 0, true, true, false, false, false, None, &mut added);
    assert!(!r);
    assert_eq!(added, vec![(4, false, false, false)]);
    let mut pr: Vec<String> = Vec::new();
    let (a, b) = v007e1730(2, true, false, 1, 0.5, [1.0, 2.0, 3.0], &mut pr);
    assert_eq!(a, "Pathing State: Rotating");
    assert!(b.contains("OK") && b.contains(":detect"));
}
#[test]
fn t_e5cd0_fa9b0_e0ae0() {
    let mut st = 0i32; let mut log = Vec::new();
    let mut cur: Option<u32> = None;
    assert_eq!(v007e5cd0(&mut st, Some(3), false, true, true, &mut cur, &mut log), 1);
    assert_eq!(st, 1);
    let mut st = 1i32; let mut log = Vec::new();
    let mut cur: Option<u32> = None;
    assert_eq!(v007e5cd0(&mut st, None, false, false, false, &mut cur, &mut log), 2);
    let (mut frame, mut decoded) = (10u32, 0u32); let mut log = Vec::new();
    assert!(!v007fa9b0(true, true, false, 0, false, &mut frame, &mut decoded, 10, false, false, &mut log));
    let mut state = 0i32; let mut log = Vec::new();
    assert_eq!(v007e0ae0(1, true, 0, 1, 2, 3, false, &mut state, &mut log), None);
    assert_eq!(state, 7);
}
