//! m04 のテスト。期待値は実装前に原典トレースだけから書いた。
use crate::reatk_b1_420000::m04::*;
use crate::reatk_b1_420000::m03::{TransformNode, TransformSource};

#[test]
fn make_outer_holder_traces() {
    let src = TransformSource { x: 0.0, y: 0.0, z: 0.0, pos: [1.0, 0.0, 0.0], rot: [0.0; 3], value: 5 };
    let out = make_outer_holder(Some(&src)).unwrap();
    assert!(matches!(out.holder.node, TransformNode::PositionOnly { value: 5, .. }));
    assert!(make_outer_holder(None).is_none());
}

#[test]
fn rect_segment_query_traces() {
    // 種別が対象外なら即 false（交差シームは呼ばれない）
    let obj = BoxObjView { type_id: 123, size: [1.0, 1.0, 1.0], pos: [0.0; 3], rot_cols: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]] };
    assert!(!box_intersects_cell(&obj, 10, 20, 0xAAAA, 0xBBBB, &mut |_, _, _| panic!("must not run")));
    // 対象種別: 矩形は x<<12, +4096 で作られる
    let obj2 = BoxObjView { type_id: 0xAAAA, ..obj };
    let mut seen: Vec<(i32, i32, i32, i32)> = Vec::new();
    let hit = box_intersects_cell(&obj2, 2, 3, 0xAAAA, 0xBBBB, &mut |rect, _a, _b| {
        seen.push((rect.left, rect.right, rect.bottom, rect.top));
        false
    });
    assert!(!hit);
    assert_eq!(seen[0], (8192, 12288, 12288, 16384));
    // 交差シームが真を返せば即 true
    let mut calls = 0;
    let hit2 = box_intersects_cell(&obj2, 0, 0, 0xAAAA, 0xBBBB, &mut |_, _, _| {
        calls += 1;
        calls == 3
    });
    assert!(hit2);
    assert_eq!(calls, 3);
}

#[test]
fn add_obj_below_type7() {
    let mut added: Vec<u32> = Vec::new();
    add_obj_if_type_below(6, 55, &mut |o| added.push(o));
    add_obj_if_type_below(7, 56, &mut |o| added.push(o));
    assert_eq!(added, vec![55]);
}

#[test]
fn load_teleport_text_traces() {
    let mut own = TeleportText::default();
    // 入力なし・タグ違いでは何もしない
    load_teleport_text(&mut own, None, &mut |_| panic!("no swap"));
    let view = TextStreamView { fourcc: 0x11111111, swap_flag: 0, data: TeleportText { door: 1, position: [1.0; 3], rotation: [2.0; 3], field_1c: 9 } };
    load_teleport_text(&mut own, Some(&view), &mut |_| panic!("no swap"));
    assert_eq!(own, TeleportText::default());
    // 正常系: 4 フィールドが複写される
    let view2 = TextStreamView { fourcc: 0x4C455458, swap_flag: 0, data: TeleportText { door: 77, position: [1.0, 2.0, 3.0], rotation: [4.0, 5.0, 6.0], field_1c: 3 } };
    load_teleport_text(&mut own, Some(&view2), &mut |_| panic!("no swap"));
    assert_eq!(own, TeleportText { door: 77, position: [1.0, 2.0, 3.0], rotation: [4.0, 5.0, 6.0], field_1c: 3 });
    // 交換フラグがあれば複写前に交換シームが掛かる
    let view3 = TextStreamView { fourcc: 0x4C455458, swap_flag: 1, data: TeleportText { door: 1, position: [9.0; 3], rotation: [9.0; 3], field_1c: 1 } };
    let mut own3 = TeleportText::default();
    load_teleport_text(&mut own3, Some(&view3), &mut |d| d.door = 4242);
    assert_eq!(own3.door, 4242);
}

#[test]
fn validate_teleport_traces() {
    let mut data = TeleportData { form_id: 100, reference: 0, position: [1.0, 2.0, 3.0], angles: [0.0, 0.0, 0.0] };
    let mut errors: Vec<TeleportError> = Vec::new();
    // 参照が引けない
    let ok = validate_teleport(
        &mut data,
        &mut |_id, _ctx| {},
        &mut |_| -1,
        &mut |_| 0,
        &mut |_| TypeInfo { base_type: 0x1c, table_name: String::new(), base_name: String::new(), base_id: 0 },
        [0.0, 0.0, 0.0],
        &mut |e| errors.push(e),
    );
    assert!(!ok);
    assert_eq!(errors, vec![TeleportError::MissingRef(100)]);
    assert_eq!(data.reference, 0);

    // 基底種別が違う: 参照は 0 に戻され、名前付きエラーが出る
    let mut data2 = TeleportData { form_id: 200, reference: 0, position: [0.0; 3], angles: [0.0; 3] };
    let mut errors2: Vec<TeleportError> = Vec::new();
    let ok2 = validate_teleport(
        &mut data2,
        &mut |_id, _ctx| {},
        &mut |_| 0,
        &mut |_| 66,
        &mut |_| TypeInfo { base_type: 0x10, table_name: "TN".into(), base_name: "BN".into(), base_id: 200 },
        [0.0; 3],
        &mut |e| errors2.push(e),
    );
    assert!(!ok2);
    assert_eq!(data2.reference, 0);
    assert_eq!(
        errors2,
        vec![TeleportError::WrongType { resolved: 200, table_name: "TN".into(), base_name: "BN".into(), base_id: 200 }]
    );

    // 位置が NaN: エラー記録のうえゼロベクトルへ置き換わり、全体は true
    let mut data3 = TeleportData { form_id: 300, reference: 0, position: [f32::NAN, 0.0, 0.0], angles: [0.0, f32::INFINITY, 0.0] };
    let mut errors3: Vec<TeleportError> = Vec::new();
    let ok3 = validate_teleport(
        &mut data3,
        &mut |_id, _ctx| {},
        &mut |_| 0,
        &mut |_| 77,
        &mut |_| TypeInfo { base_type: 0x1c, table_name: String::new(), base_name: String::new(), base_id: 0 },
        [0.0, 0.0, 0.0],
        &mut |e| errors3.push(e),
    );
    assert!(ok3);
    assert_eq!(data3.position, [0.0, 0.0, 0.0]);
    assert_eq!(data3.angles, [0.0, 0.0, 0.0]);
    assert_eq!(errors3, vec![TeleportError::BadPosition, TeleportError::BadAngles]);
}

#[test]
fn refresh_ref_handle_trace() {
    let mut h = RefHandle { refr: 12 };
    refresh_ref_handle(&mut h, &mut |id| id + 100);
    assert_eq!(h.refr, 112);
    // 0 のときは解決シームを呼ばない
    let mut h0 = RefHandle { refr: 0 };
    refresh_ref_handle(&mut h0, &mut |_| panic!("must not run"));
    assert_eq!(h0.refr, 0);
}

#[test]
fn notify_targets_order() {
    // 自分の保持者の対象が先、引数の保持者の対象が後
    let holders = vec![TargetHolder { target: 1 }, TargetHolder { target: 2 }];
    let mut notified: Vec<(u32, i32)> = Vec::new();
    notify_targets(
        Some(1),
        &holders,
        2,
        2,
        &mut |t| if t == 1 { 5 } else { 0 },
        &mut |t, a| notified.push((t, a)),
    );
    // 対象1は検査値 5（非ゼロ）で通知、対象2は検査値 0 で通知されない
    assert_eq!(notified, vec![(1, 2)]);
    // 引数が無効（0）なら何もしない
    let mut notified2: Vec<(u32, i32)> = Vec::new();
    notify_targets(Some(1), &holders, 0, 7, &mut |_| 5, &mut |t, a| notified2.push((t, a)));
    assert!(notified2.is_empty());
}

#[test]
fn call_vtable_slot10_trace() {
    let mut calls = 0;
    call_vtable_slot10(&mut || calls += 1);
    assert_eq!(calls, 1);
}
