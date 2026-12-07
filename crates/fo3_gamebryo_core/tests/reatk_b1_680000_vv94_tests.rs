//! VV-94 判別テスト: 本クレート分 (0068d700 / 00691300)。
use fo3_gamebryo_core::reatk_b1_680000::m04::*;
use fo3_gamebryo_core::reatk_b1_680000::m05::*;
use std::cell::RefCell;

#[test]
fn vv94_compare_angles_accepts_double_scale() {
    // スケールは倍精度 seam: view=1.0 に倍精度定数を掛けた値を angle_a にすると
    // 水平差が 0 になり -1 を返す
    let scale: f64 = 57.2957763671875;
    let view_angle = ((1.0f64 * scale) as f32) as f32;
    let r = compare_target_angles([0.0, 0.0], 1.0, scale, 180.0, 360.0, &mut |_| view_angle, &mut |_| 0.0);
    assert_eq!(r, -1);
    let r2 = compare_target_angles([0.0, 0.0], 1.0, scale, 180.0, 360.0, &mut |_| 0.0, &mut |_| view_angle);
    assert_eq!(r2, 1);
}

#[test]
fn vv94_remove_key_removes_first_match_and_skips_shifted() {
    // 隣接する重複キー: 正典は最初一致だけを除去し、繰り上がった要素は再検査しない
    let mut entries = vec![
        Entry { actor: 5, data: 9 },
        Entry { actor: 5, data: 9 },
        Entry { actor: 7, data: 3 },
    ];
    let log = RefCell::new(Vec::new());
    remove_actor_entries(&mut entries, true, 5, 7, true, &mut |e| log.borrow_mut().push(e));
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0], Entry { actor: 5, data: 9 });
    assert_eq!(entries[1], Entry { actor: 7, data: 3 });
}

#[test]
fn vv94_remove_key_can_remove_earlier_entry() {
    // 一致要素より前に同じキーを持つ要素があれば、そちらが除去される
    let mut entries = vec![
        Entry { actor: 7, data: 9 },
        Entry { actor: 5, data: 9 },
        Entry { actor: 5, data: 4 },
    ];
    let log = RefCell::new(Vec::new());
    remove_actor_entries(&mut entries, true, 5, 7, true, &mut |e| log.borrow_mut().push(e));
    // i=1 の一致でキー 9 の最初一致 (添字0) が除去され、次検査は除去後の添字1
    // (= 元の添字2、actor 5) へ進むため、それも一致して除去される
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0], Entry { actor: 5, data: 9 });
}
