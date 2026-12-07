use fo3_gamebryo_core::reatk_b1_7e0000::m01::*;
use fo3_gamebryo_core::reatk_b1_7e0000::m02::*;
use fo3_gamebryo_core::reatk_b1_7e0000::Stream;

#[test]
fn t_e23e0() {
    assert_eq!(v007e23e0(0.0, 5.0), 1.0);
    assert_eq!(v007e23e0(100.0, 50.0), 0.5);
    assert_eq!(v007e23e0(100.0, 150.0), 1.0);
    assert_eq!(v007e23e0(100.0, -10.0), 0.0);
}
#[test]
fn t_ecfd0() {
    assert!(v007ecfd0(&[5, 0, 0], 5, false));
    assert!(!v007ecfd0(&[5, 7], 5, false));
    assert!(!v007ecfd0(&[5], 9, false));
    assert!(!v007ecfd0(&[5], 5, true));
}
#[test]
fn t_f1490() {
    let mut o = Vec::new(); v007f1490(100, 200, 3, &mut o); assert_eq!(o, vec![0, 1, 2]);
    let mut o = Vec::new(); v007f1490(200, 100, 3, &mut o); assert_eq!(o, vec![2, 1, 0]);
    let mut o = Vec::new(); v007f1490(100, 100, 3, &mut o); assert!(o.is_empty());
    let mut o = Vec::new(); v007f1490(100, 200, 0, &mut o); assert!(o.is_empty());
}
#[test]
fn t_f9d80() {
    let mut a = Vec::new();
    for p in [0, 1, 2, 3, 4, 5, 99] { v007f9d80(p, &mut a); }
    assert_eq!(a, vec![-2, -1, 0, 1, 2, 15, 0]);
}
#[test]
fn t_eb0e0() {
    let mut rep = Vec::new();
    assert_eq!(v007eb0e0(100, true, 0x6a, Some(10), false, false, &mut rep), 143);
    assert_eq!(v007eb0e0(100, false, 0x69, None, false, false, &mut rep), 122);
}
#[test]
fn t_ea5b0() {
    let mut counter = 7u32; let mut rc = false;
    let r = v007ea5b0(1, true, 2, 3, 4, 5, &mut counter, (1, 2, 3), 0.5, &mut rc);
    assert_eq!(r.6, 7); assert_eq!(counter, 8); assert_eq!(r.7, 9219); assert!(rc);
}
#[test]
fn t_ed020_e9bb0() {
    let mut rep = Vec::new();
    assert_eq!(v007ed020(10, true, &[true, false, true], false, false, &mut rep), 55);
    let mut rep = Vec::new();
    assert_eq!(v007e9bb0(10, true, false, false, &mut rep), 16);
}
#[test]
fn t_f00c0() {
    let mut slots = vec![[9u32; 4]; 3]; let mut seen = Vec::new();
    let idx = v007f00c0(&mut slots, 1, [5, 6, 7, 8], &mut seen);
    assert_eq!(idx, 1); assert_eq!(seen, vec![[0, 0xFFFF_FFFF, 0, 0]]); assert_eq!(slots[1], [5, 6, 7, 8]);
}
#[test]
fn t_f1200() {
    let mut s = Stream::default(); let mut refs = Vec::new();
    v007f1200(&mut s, 11, 100, 130, 12, [1, 2, 3], [4, 5, 6], 7, 8, &mut refs);
    assert_eq!(s.sizes, vec![4, 4, 4, 4, 4, 4, 4, 4, 4, 1, 1]);
    assert_eq!(s.data[4], 30); // elapsed = 130-100
    assert_eq!(refs, vec!["threat", "source"]);
}
#[test]
fn t_ea980() {
    let mut log = Vec::new();
    let list = v007ea980(None, Some(&[Some(1), Some(2)]), &mut log);
    assert_eq!(list, vec![Some(2), Some(1)]);
}
#[test]
fn t_eedf0() {
    let mut st = (Some(3u32), 5i32);
    assert!(v007eedf0(Some(3), 5, 9, &|_| Some(8), &mut st));
    assert_eq!(st, (Some(8), -1));
    let mut st = (Some(3u32), 5i32);
    assert!(!v007eedf0(Some(3), 5, 5, &|_| Some(8), &mut st));
}
#[test]
fn t_ecf20() {
    let mut seams = (None, None);
    assert!(!v007ecf20(false, true, true, &|f| *f = Some(4), &mut seams));
    assert_eq!(seams, (None, None));
    let mut seams = (None, None);
    assert!(v007ecf20(true, true, true, &|f| *f = Some(4), &mut seams));
    assert_eq!(seams, (None, None));
}
#[test]
fn t_f9ed0() {
    let mut freed = Vec::new(); v007f9ed0(false, &[vec![1, 2]], &mut freed); assert!(freed.is_empty());
    let mut freed = Vec::new(); v007f9ed0(true, &[vec![1, 2], vec![3]], &mut freed); assert_eq!(freed, vec![1, 2, 3]);
}
#[test]
fn t_f32b0() {
    let mut s = Stream::default(); let mut ids = Vec::new();
    v007f32b0(&mut s, [1, 2, 3, 4, 5], 0x6c, None, Some(9), &mut ids, &mut || {});
    assert_eq!(s.sizes, vec![4, 4, 4, 4, 4]); assert_eq!(ids, vec![0, 9]);
    let mut s = Stream::default(); let mut ids = Vec::new();
    v007f32b0(&mut s, [1, 2, 3, 4, 5], 0x6b, Some(2), None, &mut ids, &mut || {});
    assert_eq!(s.sizes, vec![4, 4, 4]); assert_eq!(ids, vec![2, 0]);
}
#[test]
fn t_f99f0_fb550() {
    let mut rel = Vec::new(); let mut freed = false;
    v007f99f0(true, &[Some(1), None, Some(3)], 3, &mut rel, &mut freed);
    assert_eq!(rel, vec![1, 3]); assert!(freed);
    let mut ins = Vec::new(); v007fb550(7, "abc", &mut ins);
    assert_eq!(ins, vec![(7, "abc".to_string())]);
}
#[test]
fn t_e3130() {
    let mut st = (0.0f32, 9.0f32, [0.0; 3], [0.0; 3], 0usize, true, 0u32); let mut t = 0.0f32;
    v007e3130(0, 0, 1.0, [1.0, 2.0, 3.0], 0.5, &|_| 4.0, &|_, _, _| (1.0, [9.0; 3]), &mut st, &mut t);
    assert_eq!(st.6, 0);
    v007e3130(3, 0, 1.0, [1.0, 2.0, 3.0], 0.5, &|_| 4.0, &|_, _, _| (1.0, [9.0; 3]), &mut st, &mut t);
    assert_eq!(t, 1.0); assert_eq!(st.4, 1); assert_eq!(st.3, [1.0, 2.0, 3.0]); assert_eq!(st.6, 1); assert!(!st.5);
}
#[test]
fn t_f24d0() {
    let mut s = Stream::default(); let mut elems = Vec::new();
    v007f24d0(&mut s, 50, 80, 1, 2, 3, 4, [5, 6, 7], 2, &mut elems, &mut |_| {});
    assert_eq!(s.sizes, vec![4, 4, 4, 4, 1, 4, 4, 4, 4]);
    assert_eq!(s.data[0], 30);
    assert_eq!(elems, vec![0, 1]);
}
#[test]
fn t_fb1e0_f0b70() {
    let mut log = Vec::new();
    let (cur, pending) = v007fb1e0(Some((3,)), Some((9,)), &mut log);
    assert_eq!(cur, Some((9,))); assert_eq!(pending, None);
    assert_eq!(log, vec!["notify:3".to_string(), "free".into(), "activate:9".into()]);
    let mut e = vec![(7u32, 5i32), (8, 5), (7, 6)]; let mut tail = 0;
    v007f0b70(&mut e, Some(7), &mut tail);
    assert_eq!(e, vec![(7, 0), (8, 5), (7, 0)]); assert_eq!(tail, 1);
}
#[test]
fn t_ea4f0_facb0() {
    let mut s = Stream::default(); let mut footer = Vec::new();
    v007ea4f0(&[Some((3, 0)), None, Some((4, 0))], 77, &|f, _v| (f as u16) * 10, &mut s, &mut footer);
    assert_eq!(s.sizes, vec![1, 2, 1, 2]); assert_eq!(footer, vec![(2, 77)]);
    let mut log = Vec::new(); v007facb0(true, -1, 42, &mut log);
    assert_eq!(log[3], "priority:42"); assert_eq!(log.len(), 6);
}
