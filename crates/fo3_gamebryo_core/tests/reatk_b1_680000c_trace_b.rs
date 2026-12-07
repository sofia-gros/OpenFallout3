// トレース期待値（実装より先に原典トレースから記述）: m06〜m10
use fo3_gamebryo_core::reatk_b1_680000c::m06::*;
use fo3_gamebryo_core::reatk_b1_680000c::m07::*;
use fo3_gamebryo_core::reatk_b1_680000c::m08::*;
use fo3_gamebryo_core::reatk_b1_680000c::m09::*;
use fo3_gamebryo_core::reatk_b1_680000c::m10::*;

// 0069f540: コンストラクタの初期値。乱数項は (rand % mod) + time。
#[test]
fn f540_ctor() {
    let s = vats_effect_new(10, 7, 100, 3.5, 0);
    assert_eq!(s.f294, 107.0);
    assert_eq!(s.f290, 3.5);
    assert_eq!(s.f129, 1);
    assert_eq!(s.f010, -1);
    assert_eq!(s.f2c8, 1);
    assert_eq!(s.f28c, 0.0);
    assert!(s.accum_created);
    assert_eq!(s.arr119, [0; 16]);
}

// 0068e980: 頭方位に最も近い正方向の対象を選ぶ。reverse では負方向。
// chance は type==1 かつ hit_area==1 の最後のものを採る。
#[test]
fn e980_cycle_heading() {
    let targets = vec![
        CycleTarget { actor: 1, kind: 0, bearing: 350.0, chances: vec![Chance { hit_area: 0 }] },
        CycleTarget { actor: 2, kind: 1, bearing: 300.0, chances: vec![Chance { hit_area: 0 }, Chance { hit_area: 1 }, Chance { hit_area: 1 }] },
    ];
    // heading=0: raw = 0-350=-350 (not >180, angle=-350, 不採用)、0-300=-300 不採用 → None
    assert_eq!(cycle_target_by_heading(&targets, 0.0, false, &mut |_| {}), None);
    // heading をラジアン換算した値が渡る前提: ここでは度換算済みの値を使う
    // heading=355: t1 raw=5 (>0, best), t2 raw=55 → t1
    assert_eq!(cycle_target_by_heading(&targets, 355.0, false, &mut |_| {}), Some(0));
    // heading=320: t1 raw=-30 不採用、t2 raw=20 → t2、chance は index2
    let sel = cycle_target_by_heading(&targets, 320.0, false, &mut |_| {});
    assert_eq!(sel, Some(1));
    // reverse: heading=320 → t1 raw=-30 (<0) 採用
    assert_eq!(cycle_target_by_heading(&targets, 320.0, true, &mut |_| {}), Some(0));
}

// 006911f0: 常に false。通過したときだけリストへ追加される。
#[test]
fn ref_filter_always_false() {
    let mut appended = Vec::new();
    let r = RefCand { pos: [3.0, 4.0, 0.0], flags0b: 1, available: true, state: None, target_is_player: false };
    let p = PlayerInfo { pos: [0.0, 0.0, 0.0], proc_state: None };
    assert!(!reference_filter(&r, &p, 100.0, &mut |v| appended.push(v)));
    assert_eq!(appended.len(), 1);
    // フラグ無し → 追加されない
    let r2 = RefCand { flags0b: 0, ..r };
    assert!(!reference_filter(&r2, &p, 100.0, &mut |v| appended.push(v)));
    assert_eq!(appended.len(), 1);
    // 状態 0x0b → 追加されない
    let r3 = RefCand { state: Some(0x0b), ..r };
    assert!(!reference_filter(&r3, &p, 100.0, &mut |v| appended.push(v)));
    assert_eq!(appended.len(), 1);
    // プレイヤー処理中 (state<=2) かつ距離超過 → 追加されない (距離=5 > 4)
    let p2 = PlayerInfo { proc_state: Some(2), ..p };
    assert!(!reference_filter(&r, &p2, 4.0, &mut |v| appended.push(v)));
    assert_eq!(appended.len(), 1);
}

// 00694950: フィルタ合成 (f & 0xffff0027) | 0x27。ヒット走査で
// キー一致→切替 true、現在のキー一致→ false。
#[test]
fn ray_filter_and_pick() {
    assert_eq!(pick_filter(0xdead_beef), (0xdead_beef & 0xffff_0027) | 0x27);
    let targets = [11u32, 22, 33];
    let hits = [(5u32, 0u32), (7, 22)];
    assert!(ray_pick(&hits, &targets, 11, true));
    assert!(!ray_pick(&hits, &targets, 22, true)); // 既に現在の対象
    assert!(!ray_pick(&[(5, 0)], &targets, 11, true));
}

// 0068c4e0: 痛みは dt/1000*30 で増え 100 で頭打ち。rng==1 のときだけ
// 閾値跨ぎで音が鳴る。
#[test]
fn pain_progression() {
    let mut log = Vec::new();
    let mut s = PainState { pain: 50.0, last: 0, last_hurt: 0, value_id: 37, current37: 0.0, speed: 0.0 };
    // dt=1000ms → +30 → 80。50<60 かつ 80>60 で Pain01
    pain_update(&mut s, 1000, 1, 1, &mut |t| log.push(t));
    assert_eq!(s.pain, 80.0);
    assert!(log.contains(&"sound:UISurgeryPain01"));
    log.clear();
    // rng != 1 → 音なし。80→100 で頭打ち
    pain_update(&mut s, 2000, 0, 0, &mut |t| log.push(t));
    assert_eq!(s.pain, 100.0);
    assert!(!log.iter().any(|t| t.starts_with("sound:")));
}

// 0068dfe0: 弾薬表示。効果 kind 9 で装填= min(clip, reserve) 等。
#[test]
fn ammo_basic() {
    let mut st = AmmoState::default();
    let w = WeaponInfo { kind: 0, clip: 12, capacity: 0, ammo_type: Some(0x29), extra_clip: None, health: 1.0, w: 2 };
    let inv = |_: Option<u32>| 30;
    let changed = ammo_display(&mut st, Some(&w), 0.0, &[], &inv, 0.0, 1.0);
    assert!(!changed);
    assert_eq!(st.loaded, 12.0); // extra 無し: min(total=30, clip=12)
    assert_eq!(st.reserve, 18.0);
    assert!(st.shown);
    // 武器なし → 非表示で loaded/reserve 0
    let mut st2 = AmmoState::default();
    ammo_display(&mut st2, None, 0.0, &[], &inv, 0.0, 1.0);
    assert!(!st2.shown);
    assert_eq!(st2.loaded, 0.0);
    // kind 9 効果: loaded = min(clip, available=reserve)、reserve は同量減る
    let mut st3 = AmmoState::default();
    ammo_display(&mut st3, Some(&w), 0.0, &[(9, 0)], &inv, 0.0, 1.0);
    assert_eq!(st3.loaded, 12.0);
    assert_eq!(st3.reserve, 6.0);
    // kind 3 効果で loaded が尽きたら再装填し changed=true
    let mut st4 = AmmoState::default();
    let ch4 = ammo_display(&mut st4, Some(&w), 0.0, &[(3, 20)], &inv, 0.0, 1.0);
    assert_eq!(st4.loaded, 12.0);
    assert!(ch4);
}

// 00697f00: ランプは [lo, lo+step, lo+2step, lo+3step, hi]、step=(hi-lo)/4。
#[test]
fn knob_ramp() {
    let mut s = KnobState::default();
    knob_init(&mut s, 10.0, 30.0, None, 2.0, 100.0, 50.0, &mut |_| {});
    assert_eq!(s.ramp, [10.0, 15.0, 20.0, 25.0, 30.0]);
    assert_eq!(s.angle3, 10.0);
    assert_eq!(s.f120, 10.0);
    // プレイヤー無し → 角度 0
    assert_eq!(s.f11c, 0.0);
    // プレイヤー有り: c1 - value/denom * c2 = 100 - 10/2*50 = -150
    let mut s2 = KnobState::default();
    knob_init(&mut s2, 10.0, 30.0, Some(10.0), 2.0, 100.0, 50.0, &mut |_| {});
    assert_eq!(s2.f11c, -150.0);
    assert_eq!(s2.angle2, -150.0);
}

// 00683fc0: 無効なら即戻る。pending は処理後にクリアされ onDone で flag2。
#[test]
fn start_tick_pending() {
    let mut log = Vec::new();
    let mut s = TickState { enabled: false, ..Default::default() };
    start_menu_tick(&mut s, &mut |t| log.push(t));
    assert!(log.is_empty());
    let mut s2 = TickState { enabled: true, pending: Some(true), unk1a8: -1, ..Default::default() };
    start_menu_tick(&mut s2, &mut |t| log.push(t));
    assert_eq!(s2.pending, None);
    assert!(s2.flags & 2 != 0);
    assert!(log.contains(&"pending_done"));
}
