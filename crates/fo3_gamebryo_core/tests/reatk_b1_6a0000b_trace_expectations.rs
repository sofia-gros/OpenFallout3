//! テスト期待値: 実装を書く前に、各原典本体の計算トレースだけから作成した。
use fo3_gamebryo_core::reatk_b1_6a0000b::m01::*;
use fo3_gamebryo_core::reatk_b1_6a0000b::m02::*;
use fo3_gamebryo_core::reatk_b1_6a0000b::m03::*;
use fo3_gamebryo_core::reatk_b1_6a0000b::m04::*;
use fo3_gamebryo_core::reatk_b1_6a0000b::m05::*;
use fo3_gamebryo_core::reatk_b1_6a0000b::m06::*;
use fo3_gamebryo_core::reatk_b1_6a0000b::m07::*;
use fo3_gamebryo_core::reatk_b1_6a0000b::m08::*;
use std::cell::RefCell;

fn log() -> RefCell<Vec<String>> { RefCell::new(Vec::new()) }

// 0x006b4a60: 基底保存の後に flag28(1),unk34(4),unk60(4),unk64(4),flag4c(1),form2c,form30 の順で書く。
#[test]
fn t4a60_save_order() {
    let l = log();
    save_effect_extra(0x11, 0x22, 0x33, 0x44, 0x55, 7, 8, |e| l.borrow_mut().push(e.to_string()));
    assert_eq!(*l.borrow(), vec!["base", "w:flag28:1", "w:unk34:4", "w:unk60:4", "w:unk64:4", "w:flag4c:1", "wf:7", "wf:8"]);
}
// 0x006b4ae0: version>=8 のときだけ unk60/unk64 を読む。2つのフォームを順に解決する。
#[test]
fn t4ae0_load_version_gate() {
    let l = log();
    let out = load_effect_extra(7, |e| l.borrow_mut().push(e.to_string()), |tag| if tag == 0 { 100 } else { 200 });
    assert_eq!(*l.borrow(), vec!["base", "r:flag28:1", "r:unk34:4", "r:flag4c:1", "resolve", "resolve"]);
    assert_eq!(out, (100, 200));
    let l2 = log();
    load_effect_extra(8, |e| l2.borrow_mut().push(e.to_string()), |_| 0);
    assert_eq!(*l2.borrow(), vec!["base", "r:flag28:1", "r:unk34:4", "r:unk60:4", "r:unk64:4", "r:flag4c:1", "resolve", "resolve"]);
}
// 0x006ba1a0: hasLocals=0 では何もしない。=1 で locals が無ければ生成して読み、あればそのまま読む。両方無ければ一時オブジェクトで読む。
#[test]
fn tba1a0_locals() {
    let l = log();
    load_script_locals(0, false, |e| l.borrow_mut().push(e.to_string()));
    assert_eq!(*l.borrow(), vec!["base", "r:has:1"]);
    let l2 = log();
    load_script_locals(1, false, |e| l2.borrow_mut().push(e.to_string()));
    assert_eq!(*l2.borrow(), vec!["base", "r:has:1", "create", "load"]);
    let l3 = log();
    load_script_locals(1, true, |e| l3.borrow_mut().push(e.to_string()));
    assert_eq!(*l3.borrow(), vec!["base", "r:has:1", "load"]);
}
// 0x006b2620: formID(4) を書き、長さ1バイト、名前バイト列、最後に登録(0,form)。
#[test]
fn t2620_save_name() {
    let l = log();
    save_form_name(0x1234, "abc", |e| l.borrow_mut().push(e.to_string()));
    assert_eq!(*l.borrow(), vec!["wid:4660", "wlen:3", "wname:abc", "reg:0"]);
}
// 0x006a11b0: version>=0x2a でサイズを読む。フォーム/アイテムが無ければ skip(size) して None。
#[test]
fn t11b0_load_paths() {
    let l = log();
    let r = load_by_index(0x29, 9, 0, false, false, 77, |e| l.borrow_mut().push(e.to_string()));
    assert_eq!(r, None);
    assert_eq!(*l.borrow(), vec!["rid", "ridx", "skip:28"]);
    let l2 = log();
    let r2 = load_by_index(0x2a, 9, 0x20, true, true, 77, |e| l2.borrow_mut().push(e.to_string()));
    assert_eq!(r2, Some(77));
    assert_eq!(*l2.borrow(), vec!["r:size:2", "rid", "ridx", "v08:9"]);
}
// 0x006ba940: id=0 かつ forced でなければ詳細を読み pending=0、そうでなければ pending=1。
#[test]
fn tba940_pending() {
    let l = log();
    let p = load_actor_ref(0, false, |e| l.borrow_mut().push(e.to_string()));
    assert_eq!(p, 0);
    assert_eq!(*l.borrow(), vec!["base", "rid", "r:loaded:1", "r:value54:4", "r:pos:12", "r:rot:12"]);
    let l2 = log();
    assert_eq!(load_actor_ref(3, false, |e| l2.borrow_mut().push(e.to_string())), 1);
    assert_eq!(*l2.borrow(), vec!["base", "rid", "r:loaded:1"]);
    let l3 = log();
    assert_eq!(load_actor_ref(0, true, |e| l3.borrow_mut().push(e.to_string())), 1);
}
// 0x006a8e80: version<0x64 で unk84 を読む。unka4==2 のときだけ追加で読んで unkb8 へ。
#[test]
fn t8e80_load_fields() {
    let l = log();
    let b8 = load_form_fields(0x63, 2, 42, |e| l.borrow_mut().push(e.to_string()));
    assert_eq!(b8, Some(42));
    assert_eq!(*l.borrow(), vec!["init", "base", "r:a0:4", "r:80:4", "r:84:4", "r:a4:4", "r:a8:4", "r:val:4"]);
    let l2 = log();
    let b8b = load_form_fields(0x64, 1, 42, |e| l2.borrow_mut().push(e.to_string()));
    assert_eq!(b8b, None);
    assert_eq!(*l2.borrow(), vec!["init", "base", "r:a0:4", "r:80:4", "r:a4:4", "r:a8:4"]);
}
// 0x006b1aa0: unk20(4),unk24(1) を書き、version>=0x72 で unk08(4)。
#[test]
fn t1aa0_save_small() {
    let l = log();
    save_small_fields(0x71, |e| l.borrow_mut().push(e.to_string()));
    assert_eq!(*l.borrow(), vec!["w:20:4", "w:24:1"]);
    let l2 = log();
    save_small_fields(0x72, |e| l2.borrow_mut().push(e.to_string()));
    assert_eq!(*l2.borrow(), vec!["w:20:4", "w:24:1", "w:08:4"]);
}
// 0x006b47d0: version>=0x37 で mode と id を読み、id!=0 のときだけフォーム解決。
#[test]
fn t47d0_load_form() {
    let l = log();
    load_effect_form(0x36, 0, |e| l.borrow_mut().push(e.to_string()));
    assert_eq!(*l.borrow(), vec!["base", "r:value:4"]);
    let l2 = log();
    load_effect_form(0x37, 9, |e| l2.borrow_mut().push(e.to_string()));
    assert_eq!(*l2.borrow(), vec!["base", "r:value:4", "r:mode:1", "rid", "resolve:9"]);
    let l3 = log();
    load_effect_form(0x37, 0, |e| l3.borrow_mut().push(e.to_string()));
    assert_eq!(*l3.borrow(), vec!["base", "r:value:4", "r:mode:1", "rid"]);
}
// 0x006bb710: id（無ければ0）を書き、version>=0x40 で unk50/unk54。
#[test]
fn tbb710_save_ref() {
    let l = log();
    save_form_ref(0x3f, Some(12), |e| l.borrow_mut().push(e.to_string()));
    assert_eq!(*l.borrow(), vec!["base", "wid:12"]);
    let l2 = log();
    save_form_ref(0x40, None, |e| l2.borrow_mut().push(e.to_string()));
    assert_eq!(*l2.borrow(), vec!["base", "wid:0", "w:50:4", "w:54:4"]);
}
// 0x006b4730: (u16)(base+4)。version<0x37 はそのまま、以上は +5。
#[test]
fn t4730_size() {
    assert_eq!(hit_record_size(10, 0x36), 14);
    assert_eq!(hit_record_size(10, 0x37), 19);
    assert_eq!(hit_record_size(65535, 0x36), 3);
}
// 0x006b0620: (u16)(base+20)。mode==1 で +4。version>=0x71 で +6 とノード毎 +5。
#[test]
fn t0620_size() {
    assert_eq!(owner_record_size(10, 2, 0x70, 3), 30);
    assert_eq!(owner_record_size(10, 1, 0x70, 3), 34);
    assert_eq!(owner_record_size(10, 2, 0x71, 3), 30 + 6 + 15);
}
// 0x006b0560: 既定1。unkAC==1 で0、そうでなく (unk08>>5)&1 で0。
#[test]
fn t0560_pred() {
    assert_eq!(flag_predicate(2, 0), 1);
    assert_eq!(flag_predicate(1, 0), 0);
    assert_eq!(flag_predicate(2, 0x20), 0);
    assert_eq!(flag_predicate(2, 0x10), 1);
}
// 0x006a1980: 0x1c から。version>=0x2a で 0x1d＋各エントリ (amount+1)。>=0x48 で +4、>=0x41 で +1。
#[test]
fn t1980_size() {
    assert_eq!(entries_total_size(0x29, &[3, 4]), 0x1c);
    assert_eq!(entries_total_size(0x2a, &[3, 4]), 0x1d + 4 + 5);
    assert_eq!(entries_total_size(0x41, &[]), 0x1d + 1);
    assert_eq!(entries_total_size(0x48, &[]), 0x1d + 4);
}
// 0x006a1730: (flags&0x180)==0x180 では何もしない。scale==1 でも何もしない。bit8 で unk20*=scale、他方は max(conv(scale*unk1C),1)。
#[test]
fn t1730_scale() {
    let (a, b) = scale_effect_fields(0x180, 2.0, 3.0, 4.0, |x| x);
    assert_eq!((a, b), (3.0, 4.0));
    let (a2, b2) = scale_effect_fields(0x100, 2.0, 3.0, 4.0, |x| x);
    assert_eq!((a2, b2), (3.0, 8.0));
    let (a3, b3) = scale_effect_fields(0x000, 2.0, 0.1, 4.0, |x| x * 2.0);
    assert_eq!((a3, b3), (1.0, 4.0));
    let (a4, b4) = scale_effect_fields(0x000, 1.0, 3.0, 4.0, |x| x);
    assert_eq!((a4, b4), (3.0, 4.0));
}
// 0x006b54e0: elapsed=max(timeA,timeB)（タイマ無しは0）。reset時は0にして両タイマを0化。elapsed<duration で比例、以上で最大レート。全エミッタへ現在レートで進める。
#[test]
fn t54e0_particles() {
    let mut s = ParticleState { time_a: 3.0, time_b: 5.0, has_timer: true, reset: false, duration: 10.0, max_rate: 2.0, current_rate: 0.0, emitter_count: 2 };
    let l = log();
    particle_update(&mut s, |e| l.borrow_mut().push(e.to_string()));
    assert_eq!(s.current_rate, 1.0);
    assert_eq!(*l.borrow(), vec!["adv:1", "adv:1"]);
    let mut s2 = ParticleState { time_a: 3.0, time_b: 5.0, has_timer: true, reset: true, duration: 10.0, max_rate: 2.0, current_rate: 9.0, emitter_count: 0 };
    particle_update(&mut s2, |_| {});
    assert_eq!((s2.time_a, s2.time_b, s2.current_rate), (0.0, 0.0, 0.0));
    let mut s3 = ParticleState { time_a: 30.0, time_b: 5.0, has_timer: true, reset: false, duration: 10.0, max_rate: 2.0, current_rate: 0.0, emitter_count: 0 };
    particle_update(&mut s3, |_| {});
    assert_eq!(s3.current_rate, 2.0);
}
// 0x006bc930: override!=-1 ならその値、そうでなければ uses なら item 値、他は -1。duration 設定で unk1c=1。
#[test]
fn tbc930_ctor() {
    let l = log();
    let (v, d) = construct_value_effect(-1, true, 42, true, |e| l.borrow_mut().push(e.to_string()));
    assert_eq!((v, d), (42, 1.0));
    assert_eq!(*l.borrow(), vec!["base", "table"]);
    assert_eq!(construct_value_effect(7, true, 42, false, |_| {}), (7, 0.0));
    assert_eq!(construct_value_effect(-1, false, 42, false, |_| {}), (-1, 0.0));
}
// 0x006a6bb0: アクタ取得メソッドが真のときだけ value=clamp(1-get/100) を適用先へ。メソッドは2回呼ばれる。
#[test]
fn t6bb0_apply() {
    let l = log();
    apply_resistance(0, true, 25.0, |e| l.borrow_mut().push(e.to_string()));
    assert_eq!(*l.borrow(), vec!["base", "apply:0.75"]);
    let l2 = log();
    apply_resistance(0, false, 25.0, |e| l2.borrow_mut().push(e.to_string()));
    assert_eq!(*l2.borrow(), vec!["base"]);
    let l3 = log();
    apply_resistance(0, true, 250.0, |e| l3.borrow_mut().push(e.to_string()));
    assert_eq!(*l3.borrow(), vec!["base", "apply:0"]);
}
// 0x006a6d50: 基底の後に同じクランプ計算。プロセスがあるときだけ適用。
#[test]
fn t6d50_apply() {
    let l = log();
    apply_resistance_typed(true, 50.0, |e| l.borrow_mut().push(e.to_string()));
    assert_eq!(*l.borrow(), vec!["base", "apply:0.5"]);
    let l2 = log();
    apply_resistance_typed(false, 50.0, |e| l2.borrow_mut().push(e.to_string()));
    assert_eq!(*l2.borrow(), vec!["base"]);
}
// 0x006bb140: 条件を満たさなければ0。満たせば気候ブレンドした t で combine を返す。
#[test]
fn tbb140_amount() {
    let sky = SkyInput { unk_ec: 1.0, a: 2.0, b: 3.0, climate_a: Some(255), climate_b: None, unk_f4: 0.0, flag_stat: false };
    let r = sky_amount(true, false, None, &sky, 4.0, |e, a, b, c, _m, t, f| e + a + b + c + t + if f { 100.0 } else { 0.0 });
    assert_eq!(r, 4.0 + 1.0 + 2.0 + 3.0 + 1.0);
    assert_eq!(sky_amount(false, false, None, &sky, 4.0, |e, _, _, _, _, _, _| e), 0.0);
    assert_eq!(sky_amount(true, true, None, &sky, 4.0, |e, _, _, _, _, _, _| e), 0.0);
    assert_eq!(sky_amount(true, true, Some(0x80), &sky, 4.0, |e, _, _, _, _, _, _| e), 4.0);
}
// 0x006b74d0: センチネル（next無し＆item無し）で停止。key 一致で値を設定し適用イベント。走査は next を先に進める。
#[test]
fn t74d0_set_by_key() {
    let nodes = vec![
        ListNode { has_next: true, item: Some((8, 0)) },
        ListNode { has_next: true, item: Some((9, 0)) },
        ListNode { has_next: false, item: None },
    ];
    let l = log();
    let set = set_value_by_key(&nodes, 5, 9, |e| l.borrow_mut().push(e.to_string()));
    assert_eq!(set, vec![1]);
    assert_eq!(*l.borrow(), vec!["apply:1"]);
    let nodes2 = vec![ListNode { has_next: false, item: None }];
    assert!(set_value_by_key(&nodes2, 5, 9, |_| {}).is_empty());
}
// 0x006b7270: 型が 0,2,3,7,8 のいずれかなら適用。それ以外は変換して unk34==0 のとき適用。型取得は短絡評価で複数回呼ばれる。
#[test]
fn t7270_by_type() {
    let nodes = vec![
        ListNode { has_next: true, item: Some(()) },
        ListNode { has_next: true, item: Some(()) },
        ListNode { has_next: false, item: Some(()) },
    ];
    let types = [2, 5, 5];
    let l = log();
    apply_effects_by_type(&nodes, 3, |i| types[i], |i| if i == 1 { Some(0) } else if i == 2 { Some(5) } else { None }, |e| l.borrow_mut().push(e.to_string()));
    assert_eq!(*l.borrow(), vec!["apply:0", "apply:1"]);
}
// 0x006b8990: 第1ループ [0,c4)、第2ループ [b8,c8)、最後にプレイヤー。
#[test]
fn t8990_apply_all() {
    let l = log();
    apply_to_all(2, 3, 5, true, |e| l.borrow_mut().push(e.to_string()));
    assert_eq!(*l.borrow(), vec!["apply:0", "apply:1", "apply:3", "apply:4", "player"]);
}
// 0x006b6f50: 非アクティブなら false。id が -1/0x49 でも false。一致し敵対なら found（ただしチェック＆条件＆敵対の組合せでは found にしない）。
#[test]
fn t6f50_hostile() {
    let eff = vec![EffNode { has_next: false, item: Some(EffectProbe { av_id: 7, unk2c: 1, flag7: false, hostile: true }) }];
    assert!(has_hostile_effect(true, true, 7, &eff, || false));
    assert!(!has_hostile_effect(false, true, 7, &eff, || false));
    assert!(!has_hostile_effect(true, true, -1, &eff, || false));
    assert!(!has_hostile_effect(true, true, 0x49, &eff, || false));
    let eff2 = vec![EffNode { has_next: false, item: Some(EffectProbe { av_id: 7, unk2c: 4, flag7: false, hostile: true }) }];
    assert!(!has_hostile_effect(true, true, 7, &eff2, || true));
    assert!(has_hostile_effect(true, true, 7, &eff2, || false));
}
// 0x006b73b0: 一致（非 inactive・caster 一致・キー相違）で found にし magnitude を加算して走査終了。
#[test]
fn t73b0_accumulate() {
    let nodes = vec![
        QNode2 { has_next: true, item: Some(QEff { item_id: 5, inactive: false, caster: Some(9), key_differs: true, magnitude: 1.0 }) },
        QNode2 { has_next: false, item: Some(QEff { item_id: 5, inactive: false, caster: Some(9), key_differs: true, magnitude: 2.0 }) },
    ];
    let (found, mags) = find_and_accumulate(&nodes, false, None, 5, Some(9), true, 10.0);
    assert!(found);
    assert_eq!(mags, vec![11.0, 2.0]);
    let (found2, _) = find_and_accumulate(&nodes, false, None, 6, Some(9), true, 10.0);
    assert!(!found2);
    // alchemy: item 種別7かつ unkA0==13 のとき match は eff 側でなく a 側の条件で決まる
    let (found3, _) = find_and_accumulate(&nodes, true, Some(13), 6, Some(9), true, 10.0);
    assert!(found3);
}
// 0x006b76e0: カテゴリ一致・非 inactive・Matches のものへ。target がある場合は Same3c と owner 比較を経る。updating で振替、他は直接。
#[test]
fn t76e0_remove() {
    let nodes = vec![
        RemNode { has_next: true, item: Some(RemEff { inactive: false, category: 3, matches: true, same3c: false, owner_differs: false }) },
        RemNode { has_next: false, item: Some(RemEff { inactive: false, category: 3, matches: true, same3c: false, owner_differs: false }) },
    ];
    let l = log();
    remove_matching_effects(&nodes, 3, false, false, |e| l.borrow_mut().push(e.to_string()));
    assert_eq!(*l.borrow(), vec!["direct:0", "direct:1"]);
    let l2 = log();
    remove_matching_effects(&nodes, 3, false, true, |e| l2.borrow_mut().push(e.to_string()));
    assert_eq!(*l2.borrow(), vec!["queue:0", "queue:1"]);
    // target あり・Same3c でない場合は何もしない
    let nodes3 = vec![RemNode { has_next: false, item: Some(RemEff { inactive: false, category: 3, matches: true, same3c: false, owner_differs: true }) }];
    let l3 = log();
    remove_matching_effects(&nodes3, 3, true, false, |e| l3.borrow_mut().push(e.to_string()));
    assert!(l3.borrow().is_empty());
    // target あり・Same3c・owner 相違で発火し break
    let nodes4 = vec![
        RemNode { has_next: true, item: Some(RemEff { inactive: false, category: 3, matches: true, same3c: true, owner_differs: true }) },
        RemNode { has_next: false, item: Some(RemEff { inactive: false, category: 3, matches: true, same3c: true, owner_differs: true }) },
    ];
    let l4 = log();
    remove_matching_effects(&nodes4, 3, true, false, |e| l4.borrow_mut().push(e.to_string()));
    assert_eq!(*l4.borrow(), vec!["direct:0"]);
}
// 0x006a89b0: kind==0xd かつ非 inactive の候補から最大 magnitude を残し、他は解除。最後に勝者を有効化。
#[test]
fn t89b0_best() {
    let nodes = vec![
        CandNode { has_next: true, item: Some(Cand { kind: 0xd, inactive: false, cast_ok: true, magnitude: 2.0 }) },
        CandNode { has_next: true, item: Some(Cand { kind: 0xd, inactive: false, cast_ok: true, magnitude: 5.0 }) },
        CandNode { has_next: false, item: Some(Cand { kind: 0xd, inactive: false, cast_ok: true, magnitude: 3.0 }) },
    ];
    let l = log();
    let best = select_best_effect(true, &nodes, |e| l.borrow_mut().push(e.to_string()));
    assert_eq!(best, Some(1));
    assert_eq!(*l.borrow(), vec!["off:0", "off:2", "on:1"]);
    let l2 = log();
    assert_eq!(select_best_effect(false, &nodes, |e| l2.borrow_mut().push(e.to_string())), None);
    assert!(l2.borrow().is_empty());
}
// 0x006a4960: wanted と form の両方でスロットが真で空きがある最初の位置へ装着して true。
#[test]
fn t4960_attach() {
    let l = log();
    let r = attach_first_free(true, true, &[true, false], &[true, true], &[false, true], |e| l.borrow_mut().push(e.to_string()));
    assert!(r);
    assert_eq!(*l.borrow(), vec!["attach:0:0"]);
    assert!(!attach_first_free(true, false, &[true], &[true], &[false], |_| {}));
    assert!(!attach_first_free(false, true, &[true], &[true], &[false], |_| {}));
}
// 0x006a2630: フラグ bit10 で cleanup。各 ref へ update と登録。
#[test]
fn t2630_update_refs() {
    let l = log();
    update_cell_refs(0x400, &[Some(1), None, Some(3)], 7, |e| l.borrow_mut().push(e.to_string()));
    assert_eq!(*l.borrow(), vec!["cleanup", "upd:1:7", "reg:1", "upd:3:7", "reg:3"]);
    let l2 = log();
    update_cell_refs(0, &[Some(1)], 7, |e| l2.borrow_mut().push(e.to_string()));
    assert_eq!(*l2.borrow(), vec!["upd:1:7", "reg:1"]);
}
// 0x006ba2e0: 変換できなければ基底のみ。できれば script を写し、eventList があれば複製して変数を写す。
#[test]
fn tba2e0_clone_script() {
    let l = log();
    clone_script_effect(false, true, true, &[(1, 2.0), (3, 4.0)], false, |e| l.borrow_mut().push(e.to_string()));
    assert_eq!(*l.borrow(), vec!["base"]);
    let l2 = log();
    clone_script_effect(true, true, true, &[(1, 2.0), (3, 4.0)], true, |e| l2.borrow_mut().push(e.to_string()));
    assert_eq!(*l2.borrow(), vec!["base", "script", "newlist", "copy", "var:1:2", "var:3:4", "extra"]);
}
// 0x006a2240: フィールド群を順に書き、ノード毎に型1バイト＋保存、件数を後で埋める。
#[test]
fn t2240_save_hit() {
    let l = log();
    let n = save_hit_effect(&[Some(65), None, Some(66)], |e| l.borrow_mut().push(e.to_string()));
    assert_eq!(n, 2);
    assert_eq!(*l.borrow(), vec!["w:mag:4", "w:active:1", "w:flag:1", "w:playing:1", "w:pick:1", "w:state:1", "w:elapsed:4", "w:duration:4", "w:iflags:4", "ref:inst", "ref:target", "ref:item", "src", "hit:65", "hit:66", "patch:2"]);
}
// 0x006ab560: version>=0x30 で位置/回転/スケール、ノード id 列挙と件数埋め、>=0x71 で追加フィールド。
#[test]
fn tab560_save() {
    let l = log();
    save_owner_form(0x2f, Some(9), &[Some(5), None], |e| l.borrow_mut().push(e.to_string()));
    assert_eq!(*l.borrow(), vec!["base", "w:a4:4", "w:80:4", "wid:9", "count:0", "id:5", "id:0", "patch:2"]);
    let l2 = log();
    save_owner_form(0x71, None, &[], |e| l2.borrow_mut().push(e.to_string()));
    assert_eq!(*l2.borrow(), vec!["base", "w:a4:4", "w:80:4", "pos", "rot", "w:scale:4", "wid:0", "count:0", "patch:0", "w:cc:4"]);
}
// 0x006b0670: mac==1 で値（無ければ0）を書く。version>=0x71 でノード列挙。
#[test]
fn t0670_save() {
    let l = log();
    save_owner_form2(0x70, 1, Some(2.5), &[(Some(4), true)], |e| l.borrow_mut().push(e.to_string()));
    assert_eq!(*l.borrow(), vec!["base", "w:a0:4", "w:80:4", "w:a4:4", "w:ac:4", "w:b0:4", "w:val:2.5"]);
    let l2 = log();
    save_owner_form2(0x71, 2, None, &[(Some(4), true), (None, false)], |e| l2.borrow_mut().push(e.to_string()));
    assert_eq!(*l2.borrow(), vec!["base", "w:a0:4", "w:80:4", "w:a4:4", "w:ac:4", "w:b0:4", "w:a8:4", "count:0", "id:4", "b:1", "id:0", "b:0", "patch:2"]);
}
// 0x006a2040: ストリーム有効時に BLOK タグとサイズ予約。ノードを列挙し件数を埋め、デバッグ条件で記録、最後にサイズを埋める。
#[test]
fn t2040_save_block() {
    let l = log();
    save_node_block(true, true, true, &[Some(1), Some(2)], |e| l.borrow_mut().push(e.to_string()));
    assert_eq!(*l.borrow(), vec!["tag", "size:rsv", "count:rsv", "save:1", "save:2", "patch:count:2", "debug", "patch:size"]);
    let l2 = log();
    save_node_block(false, false, false, &[Some(1)], |e| l2.borrow_mut().push(e.to_string()));
    assert_eq!(*l2.borrow(), vec!["count:rsv", "save:1", "patch:count:1"]);
}
// 0x006a1110: version>=0x2a で値を書く。formID、contains、最後に v18。
#[test]
fn t1110_save() {
    let l = log();
    save_saver_entry(0x29, 10, 77, true, 5, |e| l.borrow_mut().push(e.to_string()));
    assert_eq!(*l.borrow(), vec!["wid:77", "w:contains:1", "v18:5"]);
    let l2 = log();
    save_saver_entry(0x2a, 10, 77, false, 5, |e| l2.borrow_mut().push(e.to_string()));
    assert_eq!(*l2.borrow(), vec!["w:val:10", "wid:77", "w:contains:0", "v18:5"]);
}
// 0x006b4920: first id、second id、save(0,first) の順。
#[test]
fn t4920_save_pair() {
    let l = log();
    save_ref_pair(11, 22, |e| l.borrow_mut().push(e.to_string()));
    assert_eq!(*l.borrow(), vec!["wid:11", "wid:22", "save:0"]);
}
// 0x006b2520: スロット条件がそろえば登録。count を読み、>0 で確保して先頭に count を置き本体を読む。
#[test]
fn t2520_load_payload() {
    let l = log();
    let r = load_payload(true, true, 3, |e| l.borrow_mut().push(e.to_string()));
    assert_eq!(r, Some(3));
    assert_eq!(*l.borrow(), vec!["base", "slot", "reg", "r:count:2", "alloc:5", "r:body:3"]);
    let l2 = log();
    assert_eq!(load_payload(false, false, 0, |e| l2.borrow_mut().push(e.to_string())), None);
    assert_eq!(*l2.borrow(), vec!["base", "r:count:2"]);
}
// 0x006b26a0: id を読み参照を解決。種別6でなければ無効。文字列を読み、loaded を立て、参照設定。 有効時のみ prepare/set_text。
#[test]
fn t26a0_load_text() {
    let l = log();
    let ok = load_reference_text(true, Some(6), 3, |e| l.borrow_mut().push(e.to_string()));
    assert!(ok);
    assert_eq!(*l.borrow(), vec!["rid", "r:len:1", "r:text:3", "setref", "prepare", "settext"]);
    let l2 = log();
    assert!(!load_reference_text(true, Some(5), 3, |e| l2.borrow_mut().push(e.to_string())));
    assert_eq!(*l2.borrow(), vec!["rid", "r:len:1", "r:text:3", "setref"]);
    let l3 = log();
    assert!(!load_reference_text(false, None, 0, |e| l3.borrow_mut().push(e.to_string())));
}
// 0x006ba0b0: version>=0x2a で flag を読む。<0x2a は flag=1。>=0x2a で flag==0 なら早期 return。selected が無ければ生成。あれば実行、無ければ skip(flag)。
#[test]
fn tba0b0_menu() {
    let l = log();
    load_menu_selection(0x29, 0, 0, |e| l.borrow_mut().push(e.to_string()));
    assert_eq!(*l.borrow(), vec!["base", "run"]);
    let l2 = log();
    load_menu_selection(0x2a, 0, 0, |e| l2.borrow_mut().push(e.to_string()));
    assert_eq!(*l2.borrow(), vec!["base", "r:flag:2"]);
    let l3 = log();
    load_menu_selection(0x2a, 5, 2, |e| l3.borrow_mut().push(e.to_string()));
    assert_eq!(*l3.borrow(), vec!["base", "r:flag:2", "create", "skip:5"]);
}
// 0x006b9f30: selector があるときだけ選択して適用。
#[test]
fn t9f30_menu() {
    let l = log();
    menu_select(true, 42, 7, |e| l.borrow_mut().push(e.to_string()));
    assert_eq!(*l.borrow(), vec!["apply:42:7"]);
    let l2 = log();
    menu_select(false, 42, 7, |e| l2.borrow_mut().push(e.to_string()));
    assert!(l2.borrow().is_empty());
}
// 0x006bb530: skip が立っていれば落として return。条件成立で基底処理、他方は amount 判定とプレイヤー適用。
#[test]
fn tbb530_tick() {
    let mut st = ActionTick { skip: true, has_actor: true, in_cell_ok: true, amount: 0.0, is_player: false, timer: 0.0, setting_a: 0.0, setting_b: 0.0 };
    let l = log();
    action_tick(&mut st, 0.5, |e| l.borrow_mut().push(e.to_string()));
    assert!(!st.skip);
    assert_eq!(*l.borrow(), Vec::<String>::new());
    let mut st2 = ActionTick { skip: false, has_actor: true, in_cell_ok: true, amount: 0.0, is_player: false, timer: 0.0, setting_a: 0.0, setting_b: 0.0 };
    let l2 = log();
    action_tick(&mut st2, 0.5, |e| l2.borrow_mut().push(e.to_string()));
    assert_eq!(*l2.borrow(), vec!["set:false"]);
    let mut st3 = ActionTick { skip: false, has_actor: true, in_cell_ok: false, amount: 2.0, is_player: true, timer: -1.0, setting_a: 8.0, setting_b: 9.0 };
    let l3 = log();
    action_tick(&mut st3, 0.5, |e| l3.borrow_mut().push(e.to_string()));
    assert_eq!(*l3.borrow(), vec!["set:true", "apply:1", "notify", "timer:=9"]);
    assert_eq!(st3.timer, 9.0 - 0.5);
    let mut st4 = ActionTick { skip: false, has_actor: true, in_cell_ok: false, amount: 2.0, is_player: true, timer: f32::MAX, setting_a: 8.0, setting_b: 9.0 };
    let l4 = log();
    action_tick(&mut st4, 0.5, |e| l4.borrow_mut().push(e.to_string()));
    assert_eq!(*l4.borrow(), vec!["set:true", "apply:1", "timer:=8"]);
}
// 0x006bb390: model/source/kind!=4 のいずれかで無効。enable で生成・開始・登録、失敗で破棄。disable で全ノードを終了させて解放し除去通知。
#[test]
fn tbb390_enable() {
    let l = log();
    let r = set_effect_model(true, true, true, 4, 0, true, |e| l.borrow_mut().push(e.to_string()));
    assert_eq!(r, ModelOutcome::Created);
    assert_eq!(*l.borrow(), vec!["create", "register"]);
    let l2 = log();
    let r2 = set_effect_model(true, true, true, 4, 0, false, |e| l2.borrow_mut().push(e.to_string()));
    assert_eq!(r2, ModelOutcome::Destroyed);
    assert_eq!(*l2.borrow(), vec!["create", "destroy"]);
    let l3 = log();
    let r3 = set_effect_model(true, true, true, 4, 1, true, |e| l3.borrow_mut().push(e.to_string()));
    assert_eq!(r3, ModelOutcome::Kept);
    assert!(l3.borrow().is_empty());
    let l4 = log();
    let r4 = set_effect_model(false, true, false, 4, 0, true, |e| l4.borrow_mut().push(e.to_string()));
    assert_eq!(r4, ModelOutcome::None);
    let l5 = log();
    set_effect_model(false, true, true, 4, 2, true, |e| l5.borrow_mut().push(e.to_string()));
    assert_eq!(*l5.borrow(), vec!["finish:all", "release", "remove"]);
}
// 0x006bce80: Bit1 のとき回復量 m を計算して適用し、-unk1c で v60。kind 条件で追加処理。Bit2＆kind0x36 でプロセス処理。
#[test]
fn tce80_dispel() {
    let l = log();
    dispel_effect(true, false, true, 10.0, -2.0, 0x10, 5.0, 0x10, 5.0, true, false, false, |e| l.borrow_mut().push(e.to_string()));
    assert_eq!(*l.borrow(), vec!["apply:16:8", "v60:-10", "counter:-5"]);
    let l2 = log();
    dispel_effect(false, true, true, 10.0, 0.0, 0, 0.0, 0x36, 0.0, false, true, true, |e| l2.borrow_mut().push(e.to_string()));
    assert_eq!(*l2.borrow(), vec!["proc:10", "player"]);
}
// 0x006bcda0: blocked で return。条件（f18/time>0/kind 4 or 1）が無ければ return。適用後に kind7＆負値＆ステータス条件で二次適用。
#[test]
fn tbcda0_apply() {
    let l = log();
    apply_amount_gated(true, false, 0.0, 2, 7, 5.0, -2.0, None, Some(0.5), |e| l.borrow_mut().push(e.to_string()));
    assert!(l.borrow().is_empty());
    let l2 = log();
    apply_amount_gated(false, false, 0.0, 2, 7, 5.0, -2.0, None, Some(0.5), |e| l2.borrow_mut().push(e.to_string()));
    assert!(l2.borrow().is_empty());
    let l3 = log();
    apply_amount_gated(false, true, 0.0, 2, 7, 5.0, -2.0, Some(9), Some(0.5), |e| l3.borrow_mut().push(e.to_string()));
    assert_eq!(*l3.borrow(), vec!["vf60:-10", "secondary:9"]);
    let l4 = log();
    apply_amount_gated(false, true, 0.0, 2, 7, 5.0, -2.0, None, Some(2.0), |e| l4.borrow_mut().push(e.to_string()));
    assert_eq!(*l4.borrow(), vec!["vf60:-10"]);
}
// 0x006bcaa0: first&&second で即時確定。どちらか一方なら反転し、kind16＆marker＆actor で再計算。最後は常に確定。
#[test]
fn tcaa0_negate() {
    let l = log();
    let v = negate_value(3.0, true, true, None, |e| l.borrow_mut().push(e.to_string()));
    assert_eq!(v, 3.0);
    assert_eq!(*l.borrow(), vec!["commit"]);
    let l2 = log();
    let v2 = negate_value(3.0, true, false, Some(7.0), |e| l2.borrow_mut().push(e.to_string()));
    assert_eq!(v2, 7.0);
    assert_eq!(*l2.borrow(), vec!["recalc", "commit"]);
    let l3 = log();
    let v3 = negate_value(3.0, false, false, None, |e| l3.borrow_mut().push(e.to_string()));
    assert_eq!(v3, 3.0);
}
// 0x006a58f0: source から actor を得て基底。条件がそろえば補間適用、他は fallback。
#[test]
fn t58f0_apply() {
    let l = log();
    actor_value_apply(true, true, 50.0, 0.25, 0.75, 0.0, 1.0, |e| l.borrow_mut().push(e.to_string()));
    assert_eq!(*l.borrow(), vec!["base", "set:1", "interp:0.5"]);
    let l2 = log();
    actor_value_apply(true, false, 50.0, 0.25, 0.75, 0.0, 1.0, |e| l2.borrow_mut().push(e.to_string()));
    assert_eq!(*l2.borrow(), vec!["base", "fallback"]);
    let l3 = log();
    actor_value_apply(false, true, 50.0, 0.25, 0.75, 0.0, 1.0, |e| l3.borrow_mut().push(e.to_string()));
    assert_eq!(*l3.borrow(), vec!["base"]);
}
// 0x006a9a80: 基底2段の後にリンク通知。unka4!=2 かつサウンドありで差し替え。ノードがあればスケール。ライト生成と条件付きフェード。
#[test]
fn t9a80_init() {
    let l = log();
    init_effect_scene(2, false, false, true, true, 2.0, 3.0, 4.0, |e| l.borrow_mut().push(e.to_string()));
    assert_eq!(*l.borrow(), vec!["base", "ctor", "link", "scale:2", "light:new", "fade:12"]);
    let l2 = log();
    init_effect_scene(2, false, false, false, false, 2.0, 3.0, 4.0, |e| l2.borrow_mut().push(e.to_string()));
    assert_eq!(*l2.borrow(), vec!["base", "ctor", "link"]);
    let l3 = log();
    init_effect_scene(1, true, true, false, false, 2.0, 3.0, 4.0, |e| l3.borrow_mut().push(e.to_string()));
    assert_eq!(*l3.borrow(), vec!["base", "ctor", "link", "sound:stop", "sound:new"]);
}
// 0x006a9100: ノードがあればスケール/位置/回転を設定し、シーケンスがあれば開始して update。
#[test]
fn t9100_node() {
    let l = log();
    setup_node_sequence(true, true, -2.0, 10.0, |e| l.borrow_mut().push(e.to_string()));
    assert_eq!(*l.borrow(), vec!["scale:2", "pos", "rot", "post", "seq:start", "update:9.9"]);
    let l2 = log();
    setup_node_sequence(false, true, -2.0, 10.0, |e| l2.borrow_mut().push(e.to_string()));
    assert!(l2.borrow().is_empty());
    let l3 = log();
    setup_node_sequence(true, false, -2.0, 10.0, |e| l3.borrow_mut().push(e.to_string()));
    assert_eq!(*l3.borrow(), vec!["scale:2", "pos", "rot", "post"]);
}
// 0x006baea0: source/ref が無ければ return。位置と角度を写し、方向ベクトルで生成、時刻取得、未開始ならサウンド開始。
#[test]
fn tbaea0_summon() {
    let l = log();
    let t = summon_effect(true, true, [0.0, 0.0, 1.0], false, true, 7.5, |e| l.borrow_mut().push(e.to_string()));
    assert_eq!(t, Some(7.5));
    assert_eq!(*l.borrow(), vec!["spawn", "name", "sound"]);
    let l2 = log();
    assert_eq!(summon_effect(false, true, [0.0, 0.0, 1.0], false, true, 7.5, |e| l2.borrow_mut().push(e.to_string())), None);
    assert!(l2.borrow().is_empty());
}
// 0x006a4560: unk48 と actor がそろえばシーン処理、他は解除(0)。
#[test]
fn t4560_quest() {
    let l = log();
    quest_effect_update(true, true, true, 5, true, 4, false, |e| l.borrow_mut().push(e.to_string()));
    assert_eq!(*l.borrow(), vec!["zero"]);
    let l2 = log();
    quest_effect_update(true, true, true, 5, true, 3, true, |e| l2.borrow_mut().push(e.to_string()));
    assert_eq!(*l2.borrow(), vec!["time", "unload"]);
    let l3 = log();
    quest_effect_update(false, true, true, 5, true, 4, false, |e| l3.borrow_mut().push(e.to_string()));
    assert_eq!(*l3.borrow(), vec!["off:0"]);
    let l4 = log();
    quest_effect_update(true, true, false, 0, true, 4, false, |e| l4.borrow_mut().push(e.to_string()));
    assert!(l4.borrow().is_empty());
}
// 0x006bcb50: caster がプレイヤーでなければ return。分類A/B・チェック・型4 のゲートを経て、Flag2 のときメッセージ通知。
#[test]
fn tbcb50_notify() {
    let l = log();
    notify_absorb(true, true, true, 3, true, false, false, |e| l.borrow_mut().push(e.to_string()));
    assert_eq!(*l.borrow(), vec!["msg:plain"]);
    let l2 = log();
    notify_absorb(true, true, true, 3, true, true, true, |e| l2.borrow_mut().push(e.to_string()));
    assert_eq!(*l2.borrow(), vec!["msg:drained"]);
    let l3 = log();
    notify_absorb(false, true, true, 3, true, true, false, |e| l3.borrow_mut().push(e.to_string()));
    assert!(l3.borrow().is_empty());
    let l4 = log();
    notify_absorb(true, true, true, 4, true, false, false, |e| l4.borrow_mut().push(e.to_string()));
    assert!(l4.borrow().is_empty());
}
// 0x006b4860: 基底の後に context を設定（object があれば query、無ければ fallback）。elapsed/state を保存してリセットし復元、update(0)。
#[test]
fn t4860_init() {
    let l = log();
    let c = init_effect_context(true, 42, 99, |e| l.borrow_mut().push(e.to_string()));
    assert_eq!(c, 42);
    assert_eq!(*l.borrow(), vec!["base", "query", "reset", "update:0"]);
    let l2 = log();
    assert_eq!(init_effect_context(false, 42, 99, |e| l2.borrow_mut().push(e.to_string())), 99);
}
// 0x006b97f0: 確保できれば構築して結果を返す。できなければ null。
#[test]
fn t97f0_alloc() {
    let l = log();
    assert_eq!(alloc_construct_global(true, |e| l.borrow_mut().push(e.to_string())), Some(7));
    assert_eq!(*l.borrow(), vec!["alloc", "ctor"]);
    let l2 = log();
    assert_eq!(alloc_construct_global(false, |e| l2.borrow_mut().push(e.to_string())), None);
    assert_eq!(*l2.borrow(), vec!["alloc"]);
}
// 0x006b9e30: 0x50 確保し、あれば構築。最後に必ず notify。
#[test]
fn t9e30_dispatch() {
    let l = log();
    assert_eq!(alloc_and_notify(true, |e| l.borrow_mut().push(e.to_string())), Some(7));
    assert_eq!(*l.borrow(), vec!["alloc:80", "ctor", "notify:7"]);
    let l2 = log();
    assert_eq!(alloc_and_notify(false, |e| l2.borrow_mut().push(e.to_string())), None);
    assert_eq!(*l2.borrow(), vec!["alloc:80", "notify:none"]);
}
// 0x006baa20: 基底構築の後にフィールド初期化（値0/ゼロベクトル）して自身を返す。
#[test]
fn tbaa20_ctor() {
    let l = log();
    construct_bound_object(|e| l.borrow_mut().push(e.to_string()));
    assert_eq!(*l.borrow(), vec!["base", "init"]);
}
// 0x006baab0: 複製を構築しフィールドを写す。unk71 かつ複製側が未設定でノードがあれば通知。最後に unk71 を写す。
#[test]
fn tbaab0_clone() {
    let l = log();
    let d71 = clone_object_fields(true, false, true, |e| l.borrow_mut().push(e.to_string()));
    assert!(d71);
    assert_eq!(*l.borrow(), vec!["ctor", "copy", "notify", "set71"]);
    let l2 = log();
    clone_object_fields(true, true, true, |e| l2.borrow_mut().push(e.to_string()));
    assert_eq!(*l2.borrow(), vec!["ctor", "copy", "set71"]);
    let l3 = log();
    clone_object_fields(false, false, true, |e| l3.borrow_mut().push(e.to_string()));
    assert_eq!(*l3.borrow(), vec!["ctor", "copy", "set71"]);
}
// 0x006a4280: 複製構築、参照の深い複製（本体＋20件）、武器/二足の条件処理、最後に unka4。
#[test]
fn t4280_clone() {
    let l = log();
    clone_with_refs(true, &[true, false, true], false, false, false, |e| l.borrow_mut().push(e.to_string()));
    assert_eq!(*l.borrow(), vec!["ctor", "copy", "ref:main", "ref:0", "ref:2", "tail"]);
    let l2 = log();
    clone_with_refs(true, &[true], true, true, true, |e| l2.borrow_mut().push(e.to_string()));
    assert_eq!(*l2.borrow(), vec!["ctor", "copy", "ref:main", "ref:0", "weap", "biped:0", "tail"]);
}
// 0x006a03d0: マップ初期化（count 0x25、buckets 0x94 バイト）とエントリ64件の値0化、unk0000=1。
#[test]
fn t03d0_ctor() {
    let s = construct_bucket_map();
    assert_eq!(s.count, 0x25);
    assert_eq!(s.bucket_bytes, 0x94);
    assert_eq!(s.entries_zeroed, 64);
    assert_eq!(s.head, 1);
}
// 0x006b0580: item/info が無ければ false。id 不一致なら true（挿入なし）。重複があれば false。無ければ先頭へ挿入して true。
#[test]
fn t0580_insert() {
    assert!(!insert_unique(false, true, 1, 1, 5, 6, &[]));
    assert!(insert_unique(true, true, 1, 2, 5, 6, &[]));
    assert!(!insert_unique(true, true, 1, 1, 5, 6, &[(5, 6)]));
    assert!(insert_unique(true, true, 1, 1, 5, 6, &[(5, 7)]));
}
// 0x006a8b30: 基底の後に provider→object とたどり、object があれば処理。
#[test]
fn t8b30_refresh() {
    let l = log();
    refresh_effect(true, true, |e| l.borrow_mut().push(e.to_string()));
    assert_eq!(*l.borrow(), vec!["base", "process"]);
    let l2 = log();
    refresh_effect(false, false, |e| l2.borrow_mut().push(e.to_string()));
    assert_eq!(*l2.borrow(), vec!["base"]);
}
// 0x006a8f30: 参照が異なる場合だけ旧を減算→代入→新を加算。
#[test]
fn t8f30_setref() {
    let l = log();
    let mut cur = Some(1);
    set_ref_counted(&mut cur, Some(2), |e| l.borrow_mut().push(e.to_string()));
    assert_eq!(cur, Some(2));
    assert_eq!(*l.borrow(), vec!["dec:1", "inc:2"]);
    let l2 = log();
    let mut cur2 = Some(2);
    set_ref_counted(&mut cur2, Some(2), |e| l2.borrow_mut().push(e.to_string()));
    assert!(l2.borrow().is_empty());
    let l3 = log();
    let mut cur3: Option<i32> = None;
    set_ref_counted(&mut cur3, Some(5), |e| l3.borrow_mut().push(e.to_string()));
    assert_eq!(*l3.borrow(), vec!["inc:5"]);
}
// 0x006b23e0: enabled のときだけ。参照が異なれば減算/破棄→代入→加算。最後に必ず update(payload,1)。
#[test]
fn t23e0_set_target() {
    let l = log();
    let mut cur = Some(1);
    set_target_ref(&mut cur, Some(2), true, false, |e| l.borrow_mut().push(e.to_string()));
    assert_eq!(cur, Some(2));
    assert_eq!(*l.borrow(), vec!["dec:1", "assign", "inc:2", "update"]);
    let l2 = log();
    let mut cur2 = Some(1);
    set_target_ref(&mut cur2, Some(1), true, false, |e| l2.borrow_mut().push(e.to_string()));
    assert_eq!(*l2.borrow(), vec!["update"]);
    let l3 = log();
    let mut cur3 = Some(1);
    set_target_ref(&mut cur3, Some(2), false, false, |e| l3.borrow_mut().push(e.to_string()));
    assert!(l3.borrow().is_empty());
    // 減算結果が0なら破棄
    let l4 = log();
    let mut cur4 = Some(1);
    set_target_ref(&mut cur4, Some(2), true, true, |e| l4.borrow_mut().push(e.to_string()));
    assert_eq!(*l4.borrow(), vec!["dec:1", "destroy", "assign", "inc:2", "update"]);
}
// 0x006bdab0/0x006bd9c0 共通フラグ計算: 0x40 ビットで (f&~2)|1、無ければ (f&3)==0 のとき (f&~1)|2。bit0 で |0x40、bit0x800 で |0x8000000、最後に変換値を OR。
#[test]
fn tsound_flags() {
    assert_eq!(sound_playback_flags(0, 0x40, 0x10), 1 | 0x10);
    assert_eq!(sound_playback_flags(0, 0, 0), 2);
    assert_eq!(sound_playback_flags(1, 0, 0), 1);
    assert_eq!(sound_playback_flags(0, 0x801, 0), 2 | 0x40 | 0x8000000);
}
// 0x006bdab0: name が無ければ false。sound があり path があれば成功。無ければロード中でなくハンドラがある場合に警告して false。
#[test]
fn tbdab0_lookup() {
    let l = log();
    assert!(!lookup_sound_by_name(false, false, false, false, true, |e| l.borrow_mut().push(e.to_string())));
    let l2 = log();
    assert!(lookup_sound_by_name(true, true, true, false, true, |e| l2.borrow_mut().push(e.to_string())));
    assert_eq!(*l2.borrow(), vec!["copy", "form"]);
    let l3 = log();
    assert!(!lookup_sound_by_name(true, false, false, false, true, |e| l3.borrow_mut().push(e.to_string())));
    assert_eq!(*l3.borrow(), vec!["warn"]);
    let l4 = log();
    assert!(!lookup_sound_by_name(true, false, false, true, true, |e| l4.borrow_mut().push(e.to_string())));
    assert!(l4.borrow().is_empty());
}
// 0x006bd9c0: sound と path がそろえば成功、他は false（警告なし）。
#[test]
fn tbd9c0_lookup() {
    let l = log();
    assert!(lookup_sound_by_id(true, true, |e| l.borrow_mut().push(e.to_string())));
    assert_eq!(*l.borrow(), vec!["copy", "form"]);
    assert!(!lookup_sound_by_id(true, false, |_| {}));
    assert!(!lookup_sound_by_id(false, true, |_| {}));
}
// 0x006bdbd0: 入力が現在のものと異なる場合だけ切替。前段は再生中なら停止、他はフェード。data があれば新規作成とフェードイン。最後に値設定と現在入力の更新。
#[test]
fn tdbd0_switch() {
    let l = log();
    let mut cur = 1;
    switch_sound_input(&mut cur, 2, true, true, 9, |e| l.borrow_mut().push(e.to_string()));
    assert_eq!(cur, 2);
    assert_eq!(*l.borrow(), vec!["stop", "release", "create", "fadein", "set:9"]);
    let l2 = log();
    let mut cur2 = 2;
    switch_sound_input(&mut cur2, 2, true, true, 9, |e| l2.borrow_mut().push(e.to_string()));
    assert!(l2.borrow().is_empty());
    let l3 = log();
    let mut cur3 = 1;
    switch_sound_input(&mut cur3, 3, false, false, 9, |e| l3.borrow_mut().push(e.to_string()));
    assert_eq!(*l3.borrow(), vec!["fadeout", "set:9"]);
}
// 0x006b4110: path が空でなければロード→複製→フラグ/スケール/回転/位置を設定し後処理。
#[test]
fn t4110_load() {
    let l = log();
    assert!(load_model_object(Some("a"), true, true, |e| l.borrow_mut().push(e.to_string())));
    assert_eq!(*l.borrow(), vec!["load", "clone", "flags", "post"]);
    assert!(!load_model_object(Some(""), true, true, |_| {}));
    assert!(!load_model_object(None, true, true, |_| {}));
    assert!(!load_model_object(Some("a"), false, true, |_| {}));
}
// 0x006a0ce0: ガード（参照/対象/出力/対象者/無効フラグ）のいずれかで return。水平距離・pitch・heading を計算し回転と被験者呼び出し。
#[test]
fn t0ce0_aim() {
    let l = log();
    let r = aim_controller(true, [0.0, 0.0, 0.0], [3.0, 4.0, 0.0], 0.5, 2.0, |e| l.borrow_mut().push(e.to_string()));
    assert!(r);
    // horizontal=5, pitch=atan2(0,5)=0, heading=atan2(3,4)
    assert_eq!(l.borrow().len(), 2);
    assert_eq!(l.borrow()[1], "call:0.5:5:2");
    let l2 = log();
    assert!(!aim_controller(false, [0.0, 0.0, 0.0], [3.0, 4.0, 0.0], 0.5, 2.0, |e| l2.borrow_mut().push(e.to_string())));
    assert!(l2.borrow().is_empty());
}
// 0x006ad2b0: strength<=0 で return。上限でクランプし倍率を掛け、z+0.5 して力と衝撃を作り2回適用して v48。
#[test]
fn tad2b0_blast() {
    let l = log();
    apply_blast([2.0, 0.0, 0.0], [0.0, 0.0, 0.0], 1.0, 10.0, 100.0, 2.0, 0.5, |e| l.borrow_mut().push(e.to_string()));
    assert_eq!(*l.borrow(), vec!["wake", "wake", "impulse:20:0:5"]);
    let l2 = log();
    apply_blast([2.0, 0.0, 0.0], [0.0, 0.0, 0.0], 1.0, 0.0, 100.0, 2.0, 0.5, |e| l2.borrow_mut().push(e.to_string()));
    assert!(l2.borrow().is_empty());
    // 上限クランプ: strength 1000 -> 100
    let l3 = log();
    apply_blast([1.0, 0.0, 0.0], [0.0, 0.0, 0.0], 1.0, 1000.0, 100.0, 1.0, 1.0, |e| l3.borrow_mut().push(e.to_string()));
    assert_eq!(*l3.borrow(), vec!["wake", "wake", "impulse:100:0:50"]);
}
// 0x006a3110: owner 無し＆レイヤー!=0x1e で速度/位置を設定。owner あり＆参照==プレイヤー参照で設定して break。
#[test]
fn t3110_contacts() {
    let pts = vec![
        Contact { has_owner: false, layer: 0x1e, reference_is_player: false },
        Contact { has_owner: false, layer: 1, reference_is_player: false },
        Contact { has_owner: true, layer: 1, reference_is_player: true },
        Contact { has_owner: false, layer: 1, reference_is_player: false },
    ];
    let l = log();
    contact_response(&pts, |e| l.borrow_mut().push(e.to_string()));
    assert_eq!(*l.borrow(), vec!["set:1", "set:2"]);
}
// 0x006a3650: フィールド代入順（14=0, 0C=first, 10=entity, 14=third, 18=false）の後に3種の登録（各々 entity と world の二重ガード）。
#[test]
fn t3650_ctor() {
    let l = log();
    construct_listener(1, true, true, 3, |e| l.borrow_mut().push(e.to_string()));
    assert_eq!(*l.borrow(), vec!["reg:collision", "reg:entity", "reg:activation"]);
    let l2 = log();
    construct_listener(1, true, false, 3, |e| l2.borrow_mut().push(e.to_string()));
    assert!(l2.borrow().is_empty());
    let l3 = log();
    construct_listener(1, false, false, 3, |e| l3.borrow_mut().push(e.to_string()));
    assert!(l3.borrow().is_empty());
}
// 0x006b8e40: 変換できなければ return。親が無ければ return。count!=0 かつ level>=required で解除。
#[test]
fn t8e40_open() {
    let l = log();
    open_effect_check(true, &[true, true, true, true], 2, 3.9, 3, |x| x, |e| l.borrow_mut().push(e.to_string()));
    assert_eq!(*l.borrow(), vec!["unlock"]);
    let l2 = log();
    open_effect_check(true, &[true, true, true, true], 0, 3.9, 3, |x| x, |e| l2.borrow_mut().push(e.to_string()));
    assert!(l2.borrow().is_empty());
    let l3 = log();
    open_effect_check(false, &[true], 2, 3.9, 3, |x| x, |e| l3.borrow_mut().push(e.to_string()));
    assert!(l3.borrow().is_empty());
}
// 0x006a8bf0: ロックがあり (flags&2)==0 または flags&1 なら解除(0)して return。無ければ新規ロック（level=(u8)magnitude, key=0, flags=2）を作り2回通知。
#[test]
fn t8bf0_lock() {
    let l = log();
    let r = lock_effect_check(true, Some(1), 5.9, |e| l.borrow_mut().push(e.to_string()));
    assert_eq!(r, LockOutcome::Reset);
    assert_eq!(*l.borrow(), vec!["off"]);
    let l2 = log();
    let r2 = lock_effect_check(true, Some(2), 5.9, |e| l2.borrow_mut().push(e.to_string()));
    assert_eq!(r2, LockOutcome::Created(5));
    assert_eq!(*l2.borrow(), vec!["create:5", "notify:a", "notify:b"]);
    let l3 = log();
    assert_eq!(lock_effect_check(true, None, 5.9, |e| l3.borrow_mut().push(e.to_string())), LockOutcome::Created(5));
    let l4 = log();
    assert_eq!(lock_effect_check(false, None, 5.9, |e| l4.borrow_mut().push(e.to_string())), LockOutcome::None);
}
// 0x006ad450: 呪文が無ければ return。アイテムが無ければ return。source があれば発射して light を消す。
#[test]
fn tad450_cast() {
    let l = log();
    cast_targeting(true, true, true, |e| l.borrow_mut().push(e.to_string()));
    assert_eq!(*l.borrow(), vec!["launch", "clear"]);
    let l2 = log();
    cast_targeting(false, true, true, |e| l2.borrow_mut().push(e.to_string()));
    assert!(l2.borrow().is_empty());
    let l3 = log();
    cast_targeting(true, false, true, |e| l3.borrow_mut().push(e.to_string()));
    assert!(l3.borrow().is_empty());
    let l4 = log();
    cast_targeting(true, true, false, |e| l4.borrow_mut().push(e.to_string()));
    assert!(l4.borrow().is_empty());
}
// 0x006b85b0: 対象が無ければ fallback。v2C 成功で v1C 呼び出し後に false、v28 成功で v20 後に false。どれも無ければ fallback。
#[test]
fn t85b0_gate() {
    let l = log();
    let r = targeting_gate(true, 0, false, false, false, false, true, |e| l.borrow_mut().push(e.to_string()));
    assert!(r);
    assert_eq!(*l.borrow(), vec!["fallback"]);
    let l2 = log();
    let r2 = targeting_gate(true, 0, false, false, true, false, true, |e| l2.borrow_mut().push(e.to_string()));
    assert!(!r2);
    assert_eq!(*l2.borrow(), vec!["call1c"]);
    let l3 = log();
    let r3 = targeting_gate(true, 0, false, false, false, true, true, |e| l3.borrow_mut().push(e.to_string()));
    assert!(!r3);
    assert_eq!(*l3.borrow(), vec!["call20"]);
    let l4 = log();
    let r4 = targeting_gate(false, 0, false, false, false, false, true, |e| l4.borrow_mut().push(e.to_string()));
    assert!(r4);
    assert_eq!(*l4.borrow(), vec!["fallback"]);
    // bit6 が立ち caster v1C が真なら内側を飛ばして fallback
    let l5 = log();
    let r5 = targeting_gate(true, 0x40, true, false, true, false, true, |e| l5.borrow_mut().push(e.to_string()));
    assert!(r5);
    assert_eq!(*l5.borrow(), vec!["fallback"]);
}
// 0x006b22b0: source が無ければ return。duration>0 のとき経過を加算しフェード率を計算（範囲外で duration を0化しクランプ）、色を divisor で割って設定。最後に必ず refresh。
#[test]
fn t22b0_fade() {
    let mut f = FadeState { has_source: true, elapsed: 0.0, duration: 2.0, fade_in: true, color: 0x00010203, divisor: 1.0 };
    let l = log();
    fade_light(&mut f, 1.0, |e| l.borrow_mut().push(e.to_string()));
    assert_eq!(f.elapsed, 1.0);
    assert_eq!(*l.borrow(), vec!["color:1.5:1:0.5", "refresh"]);
    let mut f2 = FadeState { has_source: true, elapsed: 0.0, duration: 2.0, fade_in: true, color: 0, divisor: 1.0 };
    let l2 = log();
    fade_light(&mut f2, 5.0, |e| l2.borrow_mut().push(e.to_string()));
    assert_eq!(f2.duration, 0.0);
    assert_eq!(*l2.borrow(), vec!["color:0:0:0", "refresh"]);
    let mut f3 = FadeState { has_source: false, elapsed: 0.0, duration: 2.0, fade_in: true, color: 0, divisor: 1.0 };
    let l3 = log();
    fade_light(&mut f3, 1.0, |e| l3.borrow_mut().push(e.to_string()));
    assert!(l3.borrow().is_empty());
    // fade out: 1 - dt/duration
    let mut f4 = FadeState { has_source: true, elapsed: 0.0, duration: 4.0, fade_in: false, color: 0x000000ff, divisor: 255.0 };
    let l4 = log();
    fade_light(&mut f4, 1.0, |e| l4.borrow_mut().push(e.to_string()));
    assert_eq!(*l4.borrow(), vec!["color:0.75:0:0", "refresh"]);
}
// 0x006b7a70: ソートキーは 'A'+名前(30字まで)+値2つ(%.1f)。bit7 で第2値、bit8 で第1値が 1000 になる（どちらも a 側の名前フラグで判定する原典の癖を含む）。比較は大文字小文字を区別しない。
#[test]
fn t7a70_compare() {
    let a = SortObj { flags: 0, name: "bravo".to_string(), v1c: 1.0, v20: 2.0 };
    let b = SortObj { flags: 0, name: "alpha".to_string(), v1c: 1.0, v20: 2.0 };
    assert!(compare_by_name(&a, &b) > 0);
    assert!(compare_by_name(&b, &a) < 0);
    let c = SortObj { flags: 0x80, name: "alpha".to_string(), v1c: 1.0, v20: 2.0 };
    let d = SortObj { flags: 0, name: "alpha".to_string(), v1c: 1.0, v20: 999.0 };
    // c の v20 は bit7 により 1000 としてキー化されるが、文字列比較では "1000.0" < "999.0"
    assert!(compare_by_name(&c, &d) < 0);
}
// 0x006a8920: object があるときだけ訪問/ハンドラ/データ通知/参照減算/カウンタ減算（下限0）。
#[test]
fn t8920_release() {
    let l = log();
    let mut st = ReleaseState { has_object: true, counter: 0 };
    release_object(&mut st, true, true, true, |e| l.borrow_mut().push(e.to_string()));
    assert!(!st.has_object);
    assert_eq!(st.counter, 0);
    assert_eq!(*l.borrow(), vec!["visit", "handler", "data:true", "dec"]);
    let l2 = log();
    let mut st2 = ReleaseState { has_object: false, counter: 5 };
    release_object(&mut st2, true, true, true, |e| l2.borrow_mut().push(e.to_string()));
    assert_eq!(st2.counter, 5);
    assert!(l2.borrow().is_empty());
}
// 0x006b1e40: source があれば lookup を差し替える。target と lookup と値があり、holder の値と異なれば適用(1)。
#[test]
fn t1e40_assign() {
    let l = log();
    assign_lookup(true, true, Some(5), Some(6), |e| l.borrow_mut().push(e.to_string()));
    assert_eq!(*l.borrow(), vec!["apply:1"]);
    let l2 = log();
    assign_lookup(true, true, Some(5), Some(5), |e| l2.borrow_mut().push(e.to_string()));
    assert!(l2.borrow().is_empty());
    let l3 = log();
    assign_lookup(false, true, Some(5), Some(6), |e| l3.borrow_mut().push(e.to_string()));
    assert!(l3.borrow().is_empty());
    let l4 = log();
    assign_lookup(true, false, Some(5), Some(6), |e| l4.borrow_mut().push(e.to_string()));
    assert!(l4.borrow().is_empty());
}
// 0x006a7790: 基底の後に version>=0x37 でスロット走査（最初の真の位置、無ければ -1）を書く。
#[test]
fn t7790_armor() {
    let l = log();
    save_armor_slot(0x36, Some(&[false; 20]), |e| l.borrow_mut().push(e.to_string()));
    assert_eq!(*l.borrow(), vec!["base"]);
    let l2 = log();
    let mut slots = [false; 20];
    slots[3] = true;
    save_armor_slot(0x37, Some(&slots), |e| l2.borrow_mut().push(e.to_string()));
    assert_eq!(*l2.borrow(), vec!["base", "w:3"]);
    let l3 = log();
    save_armor_slot(0x37, None, |e| l3.borrow_mut().push(e.to_string()));
    assert_eq!(*l3.borrow(), vec!["base", "w:-1"]);
}
// 0x006b9030: まず値を適用。field があり、その応答があり、仮想クエリ(0)が真のときだけフラグ(1)を設定。
#[test]
fn t9030_gated() {
    let l = log();
    gated_set_flag(1.5, true, true, true, |e| l.borrow_mut().push(e.to_string()));
    assert_eq!(*l.borrow(), vec!["apply:1.5", "set:1"]);
    let l2 = log();
    gated_set_flag(1.5, true, true, false, |e| l2.borrow_mut().push(e.to_string()));
    assert_eq!(*l2.borrow(), vec!["apply:1.5"]);
    let l3 = log();
    gated_set_flag(1.5, false, false, false, |e| l3.borrow_mut().push(e.to_string()));
    assert_eq!(*l3.borrow(), vec!["apply:1.5"]);
}
