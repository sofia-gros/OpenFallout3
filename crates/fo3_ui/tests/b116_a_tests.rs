// 期待値は台帳トレースだけから先に書いた (実装より前)
use fo3_ui::b116_a::*;
use fo3_ui::b116_d::*;

#[test]
fn t_tier_thresholds() {
    // 00689190: >=100→0, >=75→1, >=50→2, >=25→3, else 4
    assert_eq!(tier_from_value(100), 0);
    assert_eq!(tier_from_value(150), 0);
    assert_eq!(tier_from_value(99), 1);
    assert_eq!(tier_from_value(75), 1);
    assert_eq!(tier_from_value(74), 2);
    assert_eq!(tier_from_value(50), 2);
    assert_eq!(tier_from_value(49), 3);
    assert_eq!(tier_from_value(25), 3);
    assert_eq!(tier_from_value(24), 4);
    assert_eq!(tier_from_value(-5), 4);
}

#[test]
fn t_code_switch() {
    // 006841f0: 0→25,1→28,2→26,3→27,4→30,5→29, default→-1
    assert_eq!(code_for_value(0), 25);
    assert_eq!(code_for_value(1), 28);
    assert_eq!(code_for_value(2), 26);
    assert_eq!(code_for_value(3), 27);
    assert_eq!(code_for_value(4), 30);
    assert_eq!(code_for_value(5), 29);
    assert_eq!(code_for_value(6), -1);
    assert_eq!(code_for_value(-1), -1);
}

#[test]
fn t_identity_out() {
    // 006848a0: 0..=4 は *out=a かつ true、それ以外 false で out 不変
    let mut out = 99;
    assert!(identity_index_out(3, &mut out));
    assert_eq!(out, 3);
    assert!(!identity_index_out(5, &mut out));
    assert_eq!(out, 3);
}

#[test]
fn t_mask_flag() {
    // 0068d640: on→ |= mask, off→ &= !mask
    let mut f = 0b1010u32;
    set_mask_flag(&mut f, 0b0101, true);
    assert_eq!(f, 0b1111);
    set_mask_flag(&mut f, 0b0011, false);
    assert_eq!(f, 0b1100);
}

#[test]
fn t_global_flag_and_option_seams() {
    // 0068d900: 対象が存在する時だけフィールドへ書く
    let mut o = FlagF0 { field_f0: 0 };
    set_global_flag_f0(Some(&mut o), 7);
    assert_eq!(o.field_f0, 7);
    set_global_flag_f0(None, 9);
    // 006875a0: メニューが存在する時だけ option を u32 で渡す
    let mut seen: Vec<u32> = Vec::new();
    update_menu_option(Some(&mut |v: u32| seen.push(v)), 4);
    update_menu_option(None, 5);
    assert_eq!(seen, vec![4]);
    // 006847a0: 存在すれば tile 値 0x1004 を u32 化して char 化、無ければ 0
    let menu = MenuP { tile: TileF };
    assert_eq!(menu_page_char(Some(&menu), |_, id| { assert_eq!(id, 0x1004); 65.9 }), 65);
    assert_eq!(menu_page_char(None, |_, _| 1.0), 0);
}

#[test]
fn t_indexed_lookup() {
    // 0068d620: entry があれば value、無ければ None (原典は 0)
    let t = [Some(EntryV { value: 11 }), None, Some(EntryV { value: 33 })];
    assert_eq!(indexed_entry_value(&t, 0), Some(11));
    assert_eq!(indexed_entry_value(&t, 1), None);
    assert_eq!(indexed_entry_value(&t, 2), Some(33));
}

#[test]
fn t_activate_once() {
    // 0069e120: !active の時だけ value=-1, active=true, elapsed=0
    let mut o = ActivateO { active: false, value: 5.0, elapsed: 9.0 };
    activate_once(&mut o);
    assert!(o.active && o.value == -1.0 && o.elapsed == 0.0);
    o.value = 3.0;
    activate_once(&mut o);
    assert_eq!(o.value, 3.0);
}

#[test]
fn t_tile_queries() {
    // 00684310 / 00684350: tile の 0x1004 を unsigned 化して返す
    let t = TileF;
    assert_eq!(tile_value_u32_a(&t, |_, id| { assert_eq!(id, 0x1004); 12.7 }), 12);
    assert_eq!(tile_value_u32_b(&t, |_, _| 3.2), 3);
}

#[test]
fn t_lookup_value_seam() {
    // 006853e0: 見つかれば value、無ければ 0
    assert_eq!(lookup_entry_value(|a, b| Some(EntryKv { value: a + b }), 2, 3), 5);
    assert_eq!(lookup_entry_value(|_, _| None, 2, 3), 0);
}

#[test]
fn t_slots_filled() {
    // 0068d5f0: index=1..=29 を走査し、空きがあれば false、その間 index は進む
    let mut e = [1usize; 30];
    let mut idx = 0;
    assert!(all_slots_filled(&e, &mut idx));
    assert_eq!(idx, 30);
    e[7] = 0;
    let mut idx2 = 0;
    assert!(!all_slots_filled(&e, &mut idx2));
    assert_eq!(idx2, 7);
}

#[test]
fn t_byte_component() {
    // 006841c0: (values[index] & (255<<shift)) >> shift, shift=component*8
    let v = [0xAABBCCDDu32];
    assert_eq!(byte_component(&v, 0, 0), 0xDD);
    assert_eq!(byte_component(&v, 0, 1), 0xCC);
    assert_eq!(byte_component(&v, 0, 2), 0xBB);
    assert_eq!(byte_component(&v, 0, 3), 0xAA);
}

#[test]
fn t_rsqrt_bits() {
    // 0068d550: 二乗和が 0 なら 0。以外はビット操作: e=(bits>>23)-0x7f, mantissa&=0x7fffff,
    // e が奇数なら mantissa|=0x800000, e>>=1, bits = table[mantissa>>16] | ((e+0x7f)<<23)
    let table = [0x0012_3400u32; 128];
    assert_eq!(fast_rsqrt_approx(&[0.0, 0.0, 0.0], &table), 0.0);
    // v=[2,0,0] → f=4.0 bits=0x40800000: e=(0x81)-0x7f=2, mantissa=0, e>>=1 → 1,
    // bits = table[0] | ((1+0x7f)<<23) = 0x123400 | 0x40000000 = 0x40123400
    assert_eq!(fast_rsqrt_approx(&[2.0, 0.0, 0.0], &table).to_bits(), 0x4012_3400);
    // v=[1,0,0] → f=1.0 bits=0x3F800000: e=0, mantissa=0 → bits=table[0]|(0x7f<<23)=0x3F923400
    assert_eq!(fast_rsqrt_approx(&[1.0, 0.0, 0.0], &table).to_bits(), 0x3F92_3400);
}

#[test]
fn t_point_in_polygon_square() {
    // 006890f0: PNPoly 型。単位正方形: 内側 1、外側 0
    let sq = [[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]];
    assert_eq!(point_in_polygon(&sq, [5.0, 5.0]), 1);
    assert_eq!(point_in_polygon(&sq, [15.0, 5.0]), 0);
    assert_eq!(point_in_polygon(&sq, [-1.0, 5.0]), 0);
}

#[test]
fn t_timed_and_fades() {
    // 006996a0
    let mut t = Timed { active: false, start: 0.0, amount: 0.0, duration: 0.0, elapsed: 9.0 };
    start_timed(&mut t, 2.5, 500.0, 10.0);
    assert!(t.active && t.amount == 2.5 && t.start == 10.0 && t.elapsed == 0.0);
    assert!((t.duration - 0.5).abs() < 0.001);
    // 006996e0
    let mut a = FadeA { active: false, start: 0.0, m7c: 0.0, m80: 0.0, m84: 0.0, m88: 9.0 };
    fade_start_a(&mut a, 1.0, 2.0, 3.0, 7.0);
    assert!(a.active && a.m7c == 1.0 && a.m80 == 2.0 && a.m84 == 3.0 && a.start == 7.0 && a.m88 == 0.0);
    // 00696f90: m34 = m30 = a, m3c = m48 = 0
    let mut b = FadeB { active: false, start: 0.0, m30: 0.0, m34: 0.0, m38: 0.0, m3c: 9.0, m40: 0.0, m48: 9.0 };
    fade_start_b(&mut b, 1.0, 2.0, 3.0, 7.0);
    assert!(b.m30 == 1.0 && b.m34 == 1.0 && b.m38 == 2.0 && b.m40 == 3.0 && b.m3c == 0.0 && b.m48 == 0.0 && b.start == 7.0);
    // 0069e0b0: m2a4 = m2a8 = b (c は代入に使われない)
    let mut c = FadeC { active: false, start: 0.0, m2a0: 0.0, m2a4: 0.0, m2a8: 0.0 };
    fade_start_c(&mut c, 1.0, 2.0, 99.0, 7.0);
    assert!(c.m2a0 == 1.0 && c.m2a4 == 2.0 && c.m2a8 == 2.0 && c.start == 7.0);
    // 00696fd0
    let mut s = Snap { active: false, start: 0.0, first: (0, 0), second: (0, 0), third: (0, 0), saved: (0, 0) };
    snapshot_start(&mut s, (1, 2), (3, 4), (5, 6), (7, 8), 11.0);
    assert!(s.active && s.first == (1, 2) && s.second == (3, 4) && s.third == (5, 6) && s.saved == (7, 8) && s.start == 11.0);
}

#[test]
fn t_decay_rect_clear() {
    // 00699810: value-=unk50; value>unk54 なら unk4d=0 で終了。それ以外 value=1-value/unk54, unk5c=value*unk58
    let mut d = Decay { unk50: 1.0, unk54: 4.0, unk4d: 1, unk58: 2.0, unk5c: 0.0 };
    decay_update(&mut d, 9.0); // 9-1=8 > 4
    assert_eq!(d.unk4d, 0);
    assert_eq!(d.unk5c, 0.0);
    let mut d2 = Decay { unk50: 1.0, unk54: 4.0, unk4d: 1, unk58: 2.0, unk5c: 0.0 };
    decay_update(&mut d2, 3.0); // 3-1=2, 1-2/4=0.5, *2=1.0
    assert_eq!(d2.unk4d, 1);
    assert_eq!(d2.unk5c, 1.0);
    // 00697330: 矩形をそのままコピー
    let mut o = RectO { value: RectF { left: 0.0, right: 0.0, top: 0.0, bottom: 0.0 } };
    set_rect(&mut o, &RectF { left: 1.0, right: 2.0, top: 3.0, bottom: 4.0 });
    assert_eq!(o.value.right, 2.0);
    // 0069e7d0: count 件の key/obj を 0 にし、count=0, current=-1
    let mut e = EntriesO { count: 2, current: 5, entries: vec![EntryE { key: 1, obj: 2 }, EntryE { key: 3, obj: 4 }, EntryE { key: 9, obj: 9 }] };
    clear_entries(&mut e);
    assert_eq!(e.count, 0);
    assert_eq!(e.current, -1);
    assert_eq!(e.entries[0].key, 0);
    assert_eq!(e.entries[1].obj, 0);
    assert_eq!(e.entries[2].key, 9); // count 外は触らない
}

#[test]
fn t_oscillate_and_shake() {
    // 006997a0: time-=start; 超過で active=false。それ以外 value=sin(time*freq)*amp*(1-time/dur)
    let mut o = Osc { active: true, start: 10.0, duration: 4.0, amplitude: 2.0, frequency: 0.0, value: 9.0 };
    oscillate_update(&mut o, 11.0); // t=1, sin(0)=0 → 0
    assert_eq!(o.value, 0.0);
    assert!(o.active);
    oscillate_update(&mut o, 15.0); // t=5 > 4
    assert!(!o.active);
    // 00697030: 両 duration 超過で active=false, グローバル flag=true, 両値 0
    let mut s = Shake { active: true, start: 0.0, duration_x: 1.0, duration_y: 2.0, amplitude_x: 3.0, amplitude_y: 4.0, frequency_x: 0.0, frequency_y: 0.0, offset_x: 9.0, offset_y: 9.0 };
    let mut g = ShakeGlobals { flag: false, x: 9.0, y: 9.0 };
    shake_update(&mut s, 1.5, &mut g); // t=1.5: x は超過だが y は未超過 → sin(0)=0 で両 offset 0
    assert!(s.active);
    assert_eq!(s.offset_x, 0.0);
    shake_update(&mut s, 3.0, &mut g);
    assert!(!s.active && g.flag && g.x == 0.0 && g.y == 0.0);
}

#[test]
fn t_motion_phase() {
    // 00699930: phase=c1*phase; phase=2*cos(phase); x=c2*phase; y=phase*c3
    let mut m = Motion { x: 0.0, y: 0.0 };
    motion_phase(&mut m, 3.0, 2.0, 5.0, 7.0, |_| 0.25);
    // phase=6 → 2*0.25=0.5 → x=2.5, y=3.5
    assert_eq!(m.x, 2.5);
    assert_eq!(m.y, 3.5);
}
