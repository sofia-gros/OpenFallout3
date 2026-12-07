//! VV-94 判別テスト: 本クレート分 (00696f50 / 0069b3f0)。
use fo3_ui::b116_b::*;
use fo3_ui::b116_c::*;
use std::cell::RefCell;

#[test]
fn vv94_class_key_always_true_for_b() {
    // 内部条件 (mode==2 && flag!=0) が不成立でも 0x42/0x62 は常時 true。
    // 呼び出しは内部条件成立時だけ
    let calls = RefCell::new(0);
    let o = ClsF { flag: 0 };
    assert!(check_class_key(&o, 0x42, 1, |_, _| *calls.borrow_mut() += 1));
    assert!(check_class_key(&o, 0x62, 2, |_, _| *calls.borrow_mut() += 1));
    assert_eq!(*calls.borrow(), 0);
    let o2 = ClsF { flag: 1 };
    assert!(check_class_key(&o2, 0x62, 2, |a, b| {
        assert_eq!((a, b), (0, 0));
        *calls.borrow_mut() += 1;
    }));
    assert_eq!(*calls.borrow(), 1);
    assert!(!check_class_key(&o2, 0x41, 2, |_, _| *calls.borrow_mut() += 1));
}

#[test]
fn vv94_scene_radius_uses_double_chain() {
    // 倍精度チェーンでは 122.93053436279297、f32 逐次では 122.93052673339844
    let got = RefCell::new(Vec::new());
    scene_radius_call(&SceneO { scene: 5, mat_radius: Some(5.600756645202637) }, 7.316305160522461, 9.0, |s, v| got.borrow_mut().push((s, v)));
    assert_eq!(*got.borrow(), vec![(5, 122.93053436279297f32)]);
}
