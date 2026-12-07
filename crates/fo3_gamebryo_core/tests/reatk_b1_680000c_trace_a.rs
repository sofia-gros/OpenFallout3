// トレース期待値（実装より先に原典トレースから記述）: m01〜m05
use fo3_gamebryo_core::reatk_b1_680000c::m01::*;
use fo3_gamebryo_core::reatk_b1_680000c::m02::*;
use fo3_gamebryo_core::reatk_b1_680000c::m03::*;
use fo3_gamebryo_core::reatk_b1_680000c::m04::*;
use fo3_gamebryo_core::reatk_b1_680000c::m05::*;

fn id(x: f32) -> f32 { x }

// 0068e730: アクター不在なら 0。キュー命中分だけ current が減り、
// 現在体力が上限ならそのまま、そうでなければ current/基準値。
#[test]
fn e730_no_actor() {
    assert_eq!(vats_damage_fraction(true, false, &[], 5.0, 10.0, 20.0, &id), 0.0);
    assert_eq!(vats_damage_fraction(false, true, &[], 5.0, 10.0, 20.0, &id), 0.0);
}
#[test]
fn e730_ratio_and_cap() {
    // queue: 対象命中 30 → current=-30、新規コマンド 10 → current=-40。
    // current(=-40) > 現在体力(50) ではない → -40/100 = -0.4
    // apply seam は「適用関数が正のダメージ量を返す」形で与える
    let q = [(true, 30.0), (false, 999.0)];
    let neg = |x: f32| -x;
    assert_eq!(vats_damage_fraction(true, true, &q, 10.0, 50.0, 100.0, &neg), -0.4);
    // current が現在体力を上回るケース: apply が負値を返す seam で current=80 > 50 → 50 を返す
    assert_eq!(vats_damage_fraction(true, true, &[(true, 30.0)], 50.0, 50.0, 100.0, &id), 50.0);
    // 現在体力 0 → 0
    assert_eq!(vats_damage_fraction(true, true, &q, 10.0, 0.0, 100.0, &id), 0.0);
}

// 0069e2a0: 初回は基準を記録。基準差し引き後に割る。flag_b5 かつ
// 閾値+1 超過でのみ遷移し start/end と tick を書き込む。
#[test]
fn e2a0_timer() {
    let mut s = TimerState { base: -1.0, norm: 0.0, flag_b5: true, flag_b4: true, active: 0, a0: 0.0, a8: 0.0, a4: 0.0, tick_f: 0.0 };
    timer_update(&mut s, 10.0, 2.0, 0.5, 3.0, 7.0, 42);
    assert_eq!(s.base, 10.0);
    assert_eq!(s.norm, 0.0); // (10-10)/2、閾値未超過で遷移なし
    assert_eq!(s.active, 0);
    timer_update(&mut s, 14.0, 2.0, 0.5, 3.0, 7.0, 42);
    // (14-10)/2 = 2.0 > 0.5+1 → 遷移
    assert_eq!(s.norm, 2.0);
    assert_eq!(s.active, 1);
    assert_eq!(s.a0, 3.0);
    assert_eq!(s.a8, 7.0);
    assert_eq!(s.a4, 7.0);
    assert_eq!(s.tick_f, 42.0);
    assert!(!s.flag_b5 && !s.flag_b4);
}

// 00685860: 6タブの最小値（厳密に <）の添字。初期 idx は 6。
#[test]
fn stats_pick_lowest() {
    assert_eq!(pick_lowest_tab([5.0, 3.0, 9.0, 3.0, 1.0, 8.0]), 4);
    assert_eq!(pick_lowest_tab([f32::MAX; 6]), 6); // 何も FLT_MAX 未満でない
    assert_eq!(pick_lowest_tab([1.0, 1.0, 2.0, 2.0, 2.0, 2.0]), 0); // 同値は先勝ち
}

// 00699c50: 両方 false なら即 false。それ以外は毎回 true でサブ更新が走る。
#[test]
fn owner_tick_gate() {
    let mut log = Vec::new();
    let mut s = OwnerTick { deadline: 1000.0, ..Default::default() };
    assert!(!owner_tick(&mut s, 0.0, false, false, &mut |t| log.push(t)));
    assert!(log.is_empty());
    assert!(owner_tick(&mut s, 1.0, true, false, &mut |t| log.push(t)));
    assert_eq!(log, vec!["v48", "v44"]);
    // 一度 active になった後は manager が落ちても wasActive で継続
    log.clear();
    assert!(owner_tick(&mut s, 2.0, false, false, &mut |t| log.push(t)));
    assert_eq!(log, vec!["v48", "v44"]);
    // 期限超過で flag95 が立ち、次回から v4c が走る
    let mut s2 = OwnerTick { deadline: 5.0, ..Default::default() };
    let mut log2 = Vec::new();
    owner_tick(&mut s2, 9.0, true, false, &mut |t| log2.push(t));
    assert!(s2.flag95);
    assert_eq!(s2.start, 9.0);
    log2.clear();
    owner_tick(&mut s2, 10.0, true, false, &mut |t| log2.push(t));
    assert_eq!(log2, vec!["v48", "v44", "v4c"]);
}

// 0068d920: 部位があればその値。無ければ id==14 で -1、それ以外 26。
// アクターでなければ常に 26。
#[test]
fn d920_body_part() {
    let parts = [(3, 40), (14, 55)];
    assert_eq!(body_part_value(true, true, Some(&parts), 3), 40);
    assert_eq!(body_part_value(true, true, Some(&parts), 14), 55);
    assert_eq!(body_part_value(true, true, Some(&parts), 9), 26);
    assert_eq!(body_part_value(true, true, None, 14), -1);
    assert_eq!(body_part_value(true, true, None, 9), 26);
    assert_eq!(body_part_value(false, true, Some(&parts), 3), 26);
    assert_eq!(body_part_value(true, false, Some(&parts), 14), 26);
}

// 0068d9f0: 無効なら 1。結果が 0 でも 1。有効+フラグで value*scale を u8 化。
#[test]
fn d9f0_shots() {
    let d = ShotsData { flags: 2, flag: false, value: 10.0 };
    assert_eq!(shots_count(Some(d), 0, false, 0.5, 0.25), 1);
    assert_eq!(shots_count(Some(d), 1, false, 0.5, 0.25), 5);
    // alternate かつ data.flag のときだけ別スケール
    let d2 = ShotsData { flags: 2, flag: true, value: 10.0 };
    assert_eq!(shots_count(Some(d2), 1, true, 0.5, 0.25), 2);
    assert_eq!(shots_count(Some(d2), 1, false, 0.5, 0.25), 5);
    // フラグが立たず data あり → 1
    let d3 = ShotsData { flags: 0, flag: false, value: 10.0 };
    assert_eq!(shots_count(Some(d3), 1, false, 0.5, 0.25), 1);
    // 丸めて 0 → 1
    let d4 = ShotsData { flags: 2, flag: false, value: 1.0 };
    assert_eq!(shots_count(Some(d4), 1, false, 0.5, 0.25), 1);
}

// 00698b40: ボタンノードがあれば可用性を3名分コピー。グローノードが
// あればグロー3件を登録し ActivateButton(0) で全てカリングされる。
#[test]
fn pipboy_buttons_update() {
    let mut st = PipboyState::default();
    let nodes = PipboyNodes { button_node: true, avail: [true, false, true], unk28_set: true, glow_node: true, glows: [true, true, false] };
    pipboy_buttons(&nodes, &mut st);
    assert_eq!(st.availability, [true, false, true]);
    assert_eq!(st.glow_present, [true, true, false]);
    assert_eq!(st.glow_culled, [true, true, true]);
    let mut st2 = PipboyState::default();
    pipboy_buttons(&PipboyNodes { button_node: false, avail: [true; 3], unk28_set: false, glow_node: false, glows: [true; 3] }, &mut st2);
    assert_eq!(st2, PipboyState::default());
}

// 00685a70: 引数なし→false。index 決定規則と current<maximum。
#[test]
fn below_max_check() {
    let read = |idx: i32| if idx == 16 { (100, 40) } else { (10, 10) };
    // メニュー無し → index=16 の値で判定 40<100
    assert!(below_max(true, None, false, false, &read));
    // フラグ条件で強制 16
    assert!(below_max(true, Some(3), false, false, &read));
    // メニュー有効 index=3 → (10,10) で false
    assert!(!below_max(true, Some(3), true, false, &read));
    assert!(!below_max(false, None, true, false, &read));
}

// 006866b0: index>4 は無動作。1→flags5、2→flags0x20、3→リスト非空なら適用。
#[test]
fn tab_select() {
    let mut log = Vec::new();
    let mut s = TabState { sub_ready: false, flag21c: false, list_first: Some(7) };
    menu_tab_select(&mut s, 5, &mut |t| log.push(t));
    assert!(log.is_empty());
    menu_tab_select(&mut s, 1, &mut |t| log.push(t));
    assert_eq!(log, vec!["fade", "tile:4100:1", "flags:5"]);
    log.clear();
    menu_tab_select(&mut s, 3, &mut |t| log.push(t));
    assert_eq!(log, vec!["fade", "tile:4100:3", "apply_first"]);
    log.clear();
    s.list_first = None;
    menu_tab_select(&mut s, 3, &mut |t| log.push(t));
    assert_eq!(log, vec!["fade", "tile:4100:3", "tile:4003:0"]);
    log.clear();
    menu_tab_select(&mut s, 0, &mut |t| log.push(t));
    assert_eq!(log, vec!["fade", "tile:4100:0", "tile:4003:0"]);
}

// 0069e670: 重複は無動作。count+1>=32 で満杯。追加後の通知は
// 増分後のスロット（次の空き）の参照という原典の癖を再現する。
#[test]
fn ref_list_append_quirk() {
    let mut l = RefList::default();
    let mut notes = Vec::new();
    ref_list_append(&mut l, 10, 100, &mut |r| notes.push(r));
    assert_eq!(l.count, 1);
    assert_eq!(l.first, Some(10));
    assert_eq!(notes, vec![0]); // entries[1] はまだ空 = 0
    ref_list_append(&mut l, 10, 100, &mut |r| notes.push(r));
    assert_eq!(l.count, 1); // 重複
    ref_list_append(&mut l, 11, 101, &mut |r| notes.push(r));
    assert_eq!(l.count, 2);
    assert_eq!(l.first, Some(10));
    for i in 0..30u32 { ref_list_append(&mut l, 100 + i, i, &mut |_| {}); }
    assert_eq!(l.count, 31); // 31 件で打ち止め (count+1>=32)
}

// 00682fd0: reason 分岐の順序（5→809b0、4→保存系、15→DL系、1、0）。
#[test]
fn start_reason_dispatch() {
    let mut log = Vec::new();
    let mut s = StartState::default();
    start_menu_reason(&mut s, 5, &mut |t| log.push(t));
    assert_eq!(log, vec!["refresh_all"]);
    log.clear();
    s.save_ready = true;
    start_menu_reason(&mut s, 4, &mut |t| log.push(t));
    assert_eq!(log, vec!["flag:8192:1", "load_game", "flag:8192:0"]);
    log.clear();
    s.save_ready = false;
    s.flag12 = true;
    start_menu_reason(&mut s, 4, &mut |t| log.push(t));
    assert_eq!(log, vec!["confirm_dialog"]);
    log.clear();
    s.flag12 = false;
    start_menu_reason(&mut s, 4, &mut |t| log.push(t));
    assert_eq!(log, vec!["populate_saves"]);
    log.clear();
    s.dl_ready = true;
    start_menu_reason(&mut s, 15, &mut |t| log.push(t));
    assert_eq!(log, vec!["populate_downloads", "be30", "f6e0"]);
}
