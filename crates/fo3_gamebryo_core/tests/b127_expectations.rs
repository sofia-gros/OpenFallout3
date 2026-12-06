//! 期待値: 実装を書く前に各行の計算トレースだけから導出した。
use fo3_gamebryo_core::b127_flagged::*;
use fo3_gamebryo_core::b127_pure::*;
use fo3_gamebryo_core::b127_state::*;
use std::cell::Cell;

#[test]
fn dist_and_vec_traces() {
    // 空間が違えば FLT_MAX、同じなら差の二乗長
    assert_eq!(va004c0dc0(1, [0.0, 0.0, 0.0], 2, [3.0, 4.0, 0.0]), f32::MAX);
    assert_eq!(va004c0dc0(1, [0.0, 0.0, 0.0], 1, [3.0, 4.0, 0.0]), 25.0);
    // セルが違えば番兵定数（シーム値）、同じなら差の長さ
    assert_eq!(va004c0e20(1, [0.0, 0.0, 0.0], 2, [3.0, 4.0, 0.0], 777.0), 777.0);
    assert_eq!(va004c0e20(1, [0.0, 0.0, 0.0], 1, [3.0, 4.0, 0.0], 777.0), 5.0);
    // スケール後の二乗和
    assert_eq!(va004c0e90(7, [1.0, 2.0, 3.0], 7, [2.0, 4.0, 6.0], [2.0, 1.0, 1.0]), 4.0 + 4.0 + 9.0);
    assert_eq!(va004c0e90(7, [0.0; 3], 8, [1.0; 3], [1.0; 3]), f32::MAX);
    // 色加算・ベクトル拡縮
    assert_eq!(va004c3790([1.0, 2.0, 3.0, 4.0], [10.0, 20.0, 30.0, 40.0]), [11.0, 22.0, 33.0, 44.0]);
    assert_eq!(va004c3830(2.0, [1.0, 2.0, 3.0, 4.0]), [2.0, 4.0, 6.0, 8.0]);
    assert_eq!(va004c3880(3.0, [1.0, 2.0]), [3.0, 6.0]);
    assert_eq!(va004c37e0([1.0, 2.0, 3.0, 4.0], 2.0), [2.0, 4.0, 6.0, 8.0]);
    // クランプ: 上限→上限、下限→下限、範囲内は不変
    let mut v = 9.0f32; va004c4bd0(&mut v, 0.0, 5.0); assert_eq!(v, 5.0);
    let mut v = -1.0f32; va004c4bd0(&mut v, 0.0, 5.0); assert_eq!(v, 0.0);
    let mut v = 3.0f32; va004c4bd0(&mut v, 0.0, 5.0); assert_eq!(v, 3.0);
    // 逆数で割る
    assert_eq!(va004c8dc0([2.0, 4.0, 6.0], 2.0), [1.0, 2.0, 3.0]);
    // 外積を正規化、長さ 1e-6 以下は零
    assert_eq!(va004c8df0([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]), [0.0, 0.0, 1.0]);
    assert_eq!(va004c8df0([1.0, 0.0, 0.0], [2.0, 0.0, 0.0]), [0.0, 0.0, 0.0]);
    // 2次元距離
    assert_eq!(va004d3800(0.0, 0.0, 3.0, 4.0), 5.0);
    // 文字述語: 0x3a..=0x40 と 0x42,0x43 のみ真（0x41 は偽）
    assert!(va004d3c60(b':')); assert!(va004d3c60(b'@')); assert!(va004d3c60(b'B'));
    assert!(!va004d3c60(b'A')); assert!(!va004d3c60(b'D')); assert!(!va004d7420(b'A')); assert!(va004d7420(b'C'));
    // 乱数範囲: 下限 + 乱数(上限-下限)
    assert_eq!(va004d32a0(10, 20, |n| { assert_eq!(n, 10); 3 }), 13);
    // グリッドハッシュへの引数は右シフト後
    assert_eq!(va004d32e0(64, 32, |a, b| a * 100 + b), 201);
    assert_eq!(va004d3300(64, 32, |a, b| a * 100 + b), 804);
}

#[test]
fn flagged_traces() {
    // 0x20 ビットで 1、それ以外は bit6
    assert_eq!(va004d3380(0x20), 1); assert_eq!(va004d3380(0x40), 1); assert_eq!(va004d3380(0x00), 0);
    assert_eq!(va004d3390(1, 42), 0); assert_eq!(va004d3390(0, 42), 42);
    assert_eq!(va004d33a0(0, 9), 0); assert_eq!(va004d33a0(1, 9), 9);
    assert_eq!(va004d3430(0, Some(7)), 7); assert_eq!(va004d3430(1, Some(7)), 0); assert_eq!(va004d3430(0, None), 0);
    assert_eq!(va004d3490(Some(&11)), &11); assert!(va004d3490(None).is_null());
    assert_eq!(va004d34c0(-1), 0); assert_eq!(va004d34c0(5), 5);
    assert_eq!(va004d36a0(1, || 8), 8); assert_eq!(va004d36a0(0, || 8), 0);
    assert_eq!(va004d36d0(1, 1, 2, |a, b| a + b), 0); assert_eq!(va004d36d0(0, 1, 2, |a, b| a + b), 3);
    assert_eq!(va004d37b0(1, 6), 6); assert_eq!(va004d37b0(0, 6), 0);
    // レベル << 12（主→副→0 の順）
    assert_eq!(va004c8f00(Some(3), Some(9)), 3);
    assert_eq!(va004c8f00(None, Some(9)), 9);
    assert_eq!(va004c8f00(None, None), 0);
    assert_eq!(va004c8f20(Some(4), Some(9)), 4);
    assert_eq!(va004c8f80(None, Some(2)), (2i32 << 12) as f32);
    assert_eq!(va004c8f80(Some(1), Some(2)), (1i32 << 12) as f32);
    assert_eq!(va004c8f40(Some(2), Some(9)), (2i32 << 12) as f32);
    assert_eq!(va004c8f40(None, None), 0.0);
    // 時刻比較: 期間 0 なら偽、経過が期間超過で真
    assert!(!va004c1f10(100.0, 90.0, 0.0));
    assert!(va004c1f10(100.0, 90.0, 5.0));
    assert!(!va004c1f10(100.0, 99.0, 5.0));
    assert!(!va004c46e0(0, 50.0, 0.0, 100.0, 5.0));
    assert!(va004c46e0(1, 50.0, 40.0, 100.0, 5.0));
    // 色 unpack: 各バイト / 255
    let c = va004d4cf0(1, Some(0x00030201), 0, None);
    assert_eq!(c, [1.0 / 255.0, 2.0 / 255.0, 3.0 / 255.0]);
    assert_eq!(va004d4cf0(0, None, 0, None), [0.0, 0.0, 0.0]);
}

#[test]
fn state_traces() {
    // 型タグ 0x65 + データ零化
    let mut s = Init0180 { tag: 0, data: [9u8; 4] };
    va004c0180(&mut s); assert_eq!(s.tag, 0x65); assert_eq!(s.data, [0; 4]);
    // kind 0x36 + 零化 + [5] |= 0x3f
    let mut t = Init3190 { kind: 0, settings: [0xFFu8; 8] };
    va004c3190(&mut t); assert_eq!(t.kind, 0x36); assert_eq!(t.settings[5], 0x3f); assert_eq!(t.settings[0], 0);
    // リセット: field=0, word=0, flags |= 0x3f
    let mut r = Reset2d60 { field: 5, word: 7, flags: 0x80 };
    va004c2d60(&mut r); assert_eq!((r.field, r.word, r.flags), (0, 0, 0xbf));
    // 初期値群
    let d = va004d2ad0(); assert_eq!((d.a, d.b, d.c, d.dd, d.e), (0, 2, 0x1e, 0x1e, 0x1e));
    let d2 = va004d2ca0(|_| {}); assert_eq!((d2.tag, d2.red, d2.green, d2.blue, d2.flags), (0x12, 0x1e, 0x1e, 0x1e, 2));
    // ノード構築: 引数順 e,a,b,c,d と末尾 0
    let n = va004ca620(1, 2, 3, 4, 5);
    assert_eq!((n.f0, n.f1, n.f2, n.f3, n.f4, n.f5), (5, 1, 2, 3, 4, 0));
    // 保持構造体の3フィールド代入
    let mut h = Holder9180 { a: 0, b: 0, c: 0 };
    va004d9180(&mut h, &Holder9180 { a: 1, b: 2, c: 3 }); assert_eq!((h.a, h.b, h.c), (1, 2, 3));
    va004ddf20(&mut h, 7, &Holder9180 { a: 4, b: 5, c: 6 });
    // フラグでビット切替し、その後に必ずコールバック(2)
    let seen = Cell::new(0u32);
    let mut f = Flag3340 { flags: 0 };
    va004d3340(&mut f, true, |v| seen.set(v)); assert_eq!(f.flags, 0x20); assert_eq!(seen.get(), 2);
    va004d3340(&mut f, false, |v| seen.set(v + 10)); assert_eq!(f.flags, 0); assert_eq!(seen.get(), 12);
    let mut f2 = Flag3360 { flags: 0 };
    va004d3360(&mut f2, true, |_| {}); assert_eq!(f2.flags, 0x40);
    va004d3360(&mut f2, false, |_| {}); assert_eq!(f2.flags, 0);
    // 0x400 ビット
    let mut f3 = Flag3bc0 { flags: 0 };
    va004d3bc0(&mut f3, true); assert_eq!(f3.flags, 0x400);
    va004d3bc0(&mut f3, false); assert_eq!(f3.flags, 0);
    // テーブル合計: 行が無ければ 1-0、あれば 1-合計
    assert_eq!(va004c9540(0, 0, |_, _| None::<[f32; 6]>), 1.0);
    assert_eq!(va004c9540(0, 0, |_, _| Some([1.0, 2.0, 3.0, 4.0, 5.0, 6.0])), -20.0);
    assert_eq!(va004c9540(9, 0, |_, _| Some([1.0; 6])), 1.0);
    assert_eq!(va004c95d0(0, 0, 3, |_, _| Some([0.0, 0.0, 0.0, 7.0, 0.0, 0.0])), 7.0);
    assert_eq!(va004c95d0(0, 0, 9, |_, _| Some([1.0; 6])), 0.0);
}
