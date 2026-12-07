// 期待値は台帳トレースだけから先に書いた (実装より前)
use fo3_ui::b116_c::*;
use std::cell::RefCell;

#[test]
fn t_toggle_stats() {
    // 00685b10: flag = (flag==0) で反転 → query(sub) → tile へ (0xfaf, result を float 化, true) → refresh
    let log = RefCell::new(Vec::new());
    let mut o = Stats { flag_21c: false, sub: 11, tile: 22 };
    toggle_stats(&mut o, |s| { assert_eq!(s, 11); true }, |t, id, v, n| log.borrow_mut().push((t, id, v, n)), || log.borrow_mut().push((0, 0, 9.0, false)));
    assert!(o.flag_21c);
    assert_eq!(*log.borrow(), vec![(22, 0xfaf, 1.0, true), (0, 0, 9.0, false)]);
}

#[test]
fn t_mgr_sequences() {
    // 00680580: mgr があれば part(0) → mgr(8)
    let log = RefCell::new(Vec::new());
    mgr_part_reset(true, |v| log.borrow_mut().push(("p", v)), |v| log.borrow_mut().push(("m", v)));
    mgr_part_reset(false, |v| log.borrow_mut().push(("p", v)), |v| log.borrow_mut().push(("m", v)));
    assert_eq!(*log.borrow(), vec![("p", 0), ("m", 8)]);
    // 006805b0: tile(0xfa3, 1.0, true) → part(0) → mgr(0x10)
    let log2 = RefCell::new(Vec::new());
    mgr_tile_part(true, |id, v, n| log2.borrow_mut().push(("t", id as i64, v, n)), |v| log2.borrow_mut().push(("p", v as i64, 0.0, false)), |v| log2.borrow_mut().push(("m", v as i64, 0.0, false)));
    assert_eq!(*log2.borrow(), vec![("t", 0xfa3, 1.0, true), ("p", 0, 0.0, false), ("m", 0x10, 0.0, false)]);
    // 00680920: tile(0xfc4, text, true) → state(0x80, false)
    let log3 = RefCell::new(Vec::new());
    mgr_tile_state(true, 4242, |id, t, n| log3.borrow_mut().push((id, t, n, 0)), |v, f| log3.borrow_mut().push((v, 0, f, 0)));
    mgr_tile_state(false, 4242, |id, t, n| log3.borrow_mut().push((id, t, n, 0)), |v, f| log3.borrow_mut().push((v, 0, f, 0)));
    assert_eq!(*log3.borrow(), vec![(0xfc4, 4242, true, 0), (0x80, 0, false, 0)]);
}

#[test]
fn t_name_compares() {
    // 00684d90: 名前が無ければ "" にして cmp(first, second)
    assert_eq!(name_compare(Some("a"), None, |a, b| a.len() as i32 - b.len() as i32), 1);
    assert_eq!(name_compare(None, None, |a, b| { assert_eq!((a, b), ("", "")); 0 }), 0);
    // 00684e00: a=second の名前, b=first の名前で cmp(b, a) (引数が入れ替わる)
    let seen = RefCell::new(Vec::new());
    name_compare_rev(Some("first"), Some("second"), |a, b| { seen.borrow_mut().push((a.to_string(), b.to_string())); 0 });
    assert_eq!(*seen.borrow(), vec![("first".to_string(), "second".to_string())]);
    // 006859c0: 大文字小文字を区別しない比較の符号
    assert_eq!(stricmp_names("abc", "ABC"), 0);
    assert_eq!(stricmp_names("abc", "abd"), -1);
    assert_eq!(stricmp_names("B", "a"), 1);
}

#[test]
fn t_elapsed_and_mode() {
    // 0068d9c0: 対象あり・flag!=0・(now-stamp) が 0x1f4 超で true
    let o = Elapsed { flag108: 1, stamp: 100 };
    assert!(elapsed_flag(Some(&o), 100 + 0x1f5));
    assert!(!elapsed_flag(Some(&o), 100 + 0x1f4));
    assert!(!elapsed_flag(Some(&Elapsed { flag108: 0, stamp: 100 }), 99999));
    assert!(!elapsed_flag(None, 99999));
    // 0068de70: (global_a==0 || global_b!=0) の時だけ mode 2..=5 で flag106=1
    let mut m = ModeO { flag106: 0 };
    mode_set_flag(&mut m, 3, 0, 0);
    assert_eq!(m.flag106, 1);
    let mut m2 = ModeO { flag106: 0 };
    mode_set_flag(&mut m2, 3, 1, 0);
    assert_eq!(m2.flag106, 0);
    mode_set_flag(&mut m2, 6, 0, 0);
    assert_eq!(m2.flag106, 0);
    mode_set_flag(&mut m2, 5, 1, 2);
    assert_eq!(m2.flag106, 1);
}

#[test]
fn t_actor_value_check() {
    // 00684920: arg[2]!=0 かつ GetValue(0x36) > 0.0 で true
    assert!(actor_value_check(&[0, 0, 1], |id| { assert_eq!(id, 0x36); 0.5 }));
    assert!(!actor_value_check(&[0, 0, 0], |_| 0.5));
    assert!(!actor_value_check(&[0, 0, 1], |_| 0.0));
    assert!(!actor_value_check(&[0, 0, 1], |_| -1.0));
}

#[test]
fn t_stamp_update() {
    // 0069ba80: x-prev>gap なら prev=x, stamp=(rand%1000)*scale。
    // active なら vcall(x)。非 active で x>threshold なら active=1, start=now, delta=0
    let vc = RefCell::new(Vec::new());
    let mut o = Stamp { prev: 0.0, stamp: 0.0, active: 0, start: 0.0, delta: 9.0, threshold: 5.0 };
    stamp_update(&mut o, 10.0, 1.0, || 1234, 0.5, 77.0, |x| vc.borrow_mut().push(x));
    assert_eq!(o.prev, 10.0);
    assert_eq!(o.stamp, 117.0); // (1234%1000)=234 * 0.5
    assert_eq!(o.active, 1);
    assert_eq!(o.start, 77.0);
    assert_eq!(o.delta, 0.0);
    assert!(vc.borrow().is_empty());
    stamp_update(&mut o, 10.5, 1.0, || 0, 0.5, 78.0, |x| vc.borrow_mut().push(x));
    assert_eq!(*vc.borrow(), vec![10.5]);
}

#[test]
fn t_scene_radius() {
    // 0069b3f0: material があればその radius、無ければ既定 radius。call(scene, radius*3*value)
    let got = RefCell::new(Vec::new());
    scene_radius_call(&SceneO { scene: 5, mat_radius: Some(2.0) }, 4.0, 9.0, |s, v| got.borrow_mut().push((s, v)));
    scene_radius_call(&SceneO { scene: 6, mat_radius: None }, 1.0, 3.0, |s, v| got.borrow_mut().push((s, v)));
    assert_eq!(*got.borrow(), vec![(5, 24.0), (6, 9.0)]);
}

#[test]
fn t_normalized_input() {
    // 00689060: mgr があり disabled でない時だけ (x/extent_x, y/extent_y) を float 化して呼ぶ
    let got = RefCell::new(Vec::new());
    normalized_input(Some(false), 50, 25, 100, 50, |a, b| got.borrow_mut().push((a, b)));
    normalized_input(Some(true), 50, 25, 100, 50, |a, b| got.borrow_mut().push((a, b)));
    normalized_input(None, 50, 25, 100, 50, |a, b| got.borrow_mut().push((a, b)));
    assert_eq!(*got.borrow(), vec![(0.5, 0.5)]);
}

#[test]
fn t_widget_flags() {
    // 0069a6a0: 3 widget を先に全部読み first/second/third を決めてから、true のものに flags|=1
    let mut w: [Option<W>; 3] = [Some(W { low: 0, flags: 0 }), Some(W { low: 1, flags: 0 }), None];
    widget_flags(&mut w);
    assert_eq!(w[0].as_ref().unwrap().flags, 1); // ~0 & 1 = 1
    assert_eq!(w[1].as_ref().unwrap().flags, 0); // ~1 & 1 = 0
}
