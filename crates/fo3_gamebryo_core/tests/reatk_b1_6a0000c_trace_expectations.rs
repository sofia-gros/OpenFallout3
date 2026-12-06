//! テスト期待値: 実装を書く前に、各原典本体の計算トレースだけから作成した。
use fo3_gamebryo_core::reatk_b1_6a0000c::c01::*;
use fo3_gamebryo_core::reatk_b1_6a0000c::c02::*;
use fo3_gamebryo_core::reatk_b1_6a0000c::c03::*;
use fo3_gamebryo_core::reatk_b1_6a0000c::c04::*;
use fo3_gamebryo_core::reatk_b1_6a0000c::c05::*;
use fo3_gamebryo_core::reatk_b1_6a0000c::c06::*;
use fo3_gamebryo_core::reatk_b1_6a0000c::c07::*;
use fo3_gamebryo_core::reatk_b1_6a0000c::c08::*;
use fo3_gamebryo_core::reatk_b1_6a0000c::Vec3f;
use fo3_gamebryo_core::reatk_b1_6a0000c::ListEntry;
use std::cell::RefCell;

fn log() -> RefCell<Vec<String>> { RefCell::new(Vec::new()) }

// 0x006a0850: reset を先に呼び、flags bit1 のときだけ対象へ変換値を適用し、
// その後ノード通知、親があれば切り離し、ノード参照を落とす。
#[test]
fn t0850_detach() {
    let lg = log();
    let mut st = DetachState { flag_bit1: true, sub_target: Some(9), value1c: 2.0, node: Some(NodeRef { id: 5, parent: Some(7) }), value58: 33 };
    detach_node(&mut st, |v| v * 3.0, |e| lg.borrow_mut().push(e));
    assert_eq!(*lg.borrow(), vec!["reset".to_string(), "apply:9:6".to_string(), "notify:5:33".to_string(), "detach:7:5".to_string()]);
    assert_eq!(st.node, None);
    let lg2 = log();
    let mut st2 = DetachState { flag_bit1: false, sub_target: None, value1c: 2.0, node: None, value58: 1 };
    detach_node(&mut st2, |v| v, |e| lg2.borrow_mut().push(e));
    assert_eq!(*lg2.borrow(), vec!["reset".to_string(), "notify:-1:1".to_string()]);
}
// 0x006a1310: フォーム読み→解決→フラグ読み→版読みの順。版一致時のみ構築+読込で true。
// それ以外は読み飛ばし量を加算し、読み値でログを残して false。
#[test]
fn t1310_load() {
    let lg = log();
    let ok = load_form_entry(|| Some(42), |_| Some(Some(7)), || true, || 7, |e| lg.borrow_mut().push(e));
    assert!(ok);
    assert_eq!(*lg.borrow(), vec!["construct".to_string(), "load".to_string()]);
    let lg2 = log();
    let ng = load_form_entry(|| Some(42), |_| Some(Some(8)), || false, || 7, |e| lg2.borrow_mut().push(e));
    assert!(!ng);
    assert_eq!(*lg2.borrow(), vec!["skip:7".to_string(), "log:42:false:7".to_string()]);
    let lg3 = log();
    let none = load_form_entry(|| None, |_| None, || false, || 3, |e| lg3.borrow_mut().push(e));
    assert!(!none);
    assert_eq!(*lg3.borrow(), vec!["skip:3".to_string(), "log:0:false:3".to_string()]);
}
// 0x006a1a10: フィールド書出し順は 04,10,11,12,13,14,1c,20、続いて3つの参照ID。
// 版>=0x2a で件数予約→部品列（末尾センチネルで打ち切り）→件数パッチ。
// 版>=0x48 で flags を4バイト、0x41<=版<0x48 では flags&1 を1バイト。
#[test]
fn t1a10_save() {
    let lg = log();
    let st = SaveOwner { field04: 1, bytes10: [2, 3, 4, 5, 6], field1c: 7, field20: 8, first_id: Some(10), second_id: None, third_id: Some(12), parts: vec![PartEntry { has_next: true, data: Some(9) }, PartEntry { has_next: false, data: None }], flags: 0b101 };
    save_owner(&st, 0x48, |e| lg.borrow_mut().push(e));
    assert_eq!(*lg.borrow(), vec!["w4:1".to_string(), "w1:2".to_string(), "w1:3".to_string(), "w1:4".to_string(), "w1:5".to_string(), "w1:6".to_string(), "w4:7".to_string(), "w4:8".to_string(), "wid:10".to_string(), "wid:0".to_string(), "wid:12".to_string(), "w1:0".to_string(), "wtype:9".to_string(), "save_part:9".to_string(), "patch_count:1".to_string(), "w4:5".to_string()]);
    let lg2 = log();
    let st2 = SaveOwner { flags: 0b110, parts: vec![], ..st };
    save_owner(&st2, 0x41, |e| lg2.borrow_mut().push(e));
    let v = lg2.borrow();
    assert_eq!(v[v.len() - 1], "w1:0".to_string());
    assert!(v.iter().any(|s| s == "patch_count:0"));
}
// 0x006a1e60: caster 解決→effect 解決（旧 effect の有無を保持）→旧 effect があれば item を差し替え、
// 版>=42 でコールバック列をセンチネル規則で再開する。
#[test]
fn t1e60_resume() {
    let lg = log();
    let mut st = ResumeState { caster: Some(1), effect: Some(2), item: Some(3), callbacks: vec![CbEntry { has_next: true, data: Some(8) }, CbEntry { has_next: false, data: None }] };
    resume_callbacks(&mut st, |v| Some(v + 100), |v| Some(v + 200), |_| Some(77), 42, |e| lg.borrow_mut().push(e));
    assert_eq!(st.caster, Some(101));
    assert_eq!(st.effect, Some(202));
    assert_eq!(st.item, Some(77));
    assert_eq!(*lg.borrow(), vec!["resume:8".to_string()]);
    let lg2 = log();
    let mut st2 = ResumeState { caster: None, effect: None, item: Some(3), callbacks: vec![CbEntry { has_next: true, data: Some(8) }] };
    resume_callbacks(&mut st2, |v| Some(v), |v| Some(v), |_| Some(77), 41, |e| lg2.borrow_mut().push(e));
    assert_eq!(st2.item, Some(3));
    assert!(lg2.borrow().is_empty());
}
// 0x006a2b50: デバッグ時のみマーカー検査と開始位置・ブロックサイズ読み。
// 旧効果を全件破棄→リスト消去→件数分だけ読み込み挿入。
// 終端デバッグで位置とブロック範囲の過不足を記録する。
#[test]
fn t2b50_load_list() {
    let lg = log();
    let mut dbg = vec![true, true].into_iter();
    let mut sizes = vec![0x4f4bu16, 0x424c, 4, 2].into_iter();
    let mut spawns = vec![Some(11), Some(12)].into_iter();
    load_effect_list(&mut || dbg.next().unwrap(), Some(RecordInfo { id: 5, name: "n".to_string(), byte9: 1, field5: 2 }), &[ListEntry { item: Some(1) }, ListEntry { item: None }], 100, 130, |e| lg.borrow_mut().push(e), &mut || sizes.next().unwrap(), &mut || spawns.next().unwrap());
    assert_eq!(*lg.borrow(), vec!["delete:1".to_string(), "clear_list".to_string(), "insert:11".to_string(), "insert:12".to_string(), "over_rec:26".to_string()]);
    let lg2 = log();
    let mut dbg2 = vec![false].into_iter();
    let mut sizes2 = vec![0u16].into_iter();
    load_effect_list(&mut || dbg2.next().unwrap_or(false), None, &[], 0, 0, |e| lg2.borrow_mut().push(e), &mut || sizes2.next().unwrap(), &mut || None);
    assert_eq!(*lg2.borrow(), vec!["clear_list".to_string()]);
}
// 0x006a3990: 合計 = 基本 + (デバッグ時6) + 1 + 主項目 + 各項目(1+サイズ)。
// 版>=65 で +5、版>=107 で +1。すべて u16 ラップ。
#[test]
fn t3990_total() {
    let mut entries: [Option<u16>; 20] = [None; 20];
    entries[0] = Some(10);
    entries[1] = Some(20);
    let lg = log();
    let total = total_size(0, |_| 100, true, Some(5), entries, None, 107, |e| lg.borrow_mut().push(e));
    assert_eq!(total, 100 + 6 + 1 + 5 + (1 + 10) + (1 + 20) + 18 + 5 + 1);
    let total2 = total_size(0, |_| 65535, false, None, [None; 20], None, 64, |_| {});
    assert_eq!(total2, 65535u16.wrapping_add(1).wrapping_add(20));
}
// 0x006a3a80: 基底保存→デバッグ時タグ+長さ予約→主項目と20項目の有無書出しと保存→
// 版>=65 で data/state、版>=107 で flag→デバッグ記録→デバッグ時長さパッチ。
#[test]
fn t3a80_save() {
    let lg = log();
    let mut dbg = vec![true, true].into_iter();
    let mut items: [Option<i32>; 20] = [None; 20];
    items[0] = Some(4);
    let st = SaveOwnerB { item: Some(3), items, data: 9, state: 8, flag: 7 };
    save_owner_b(&st, &mut || dbg.next().unwrap(), 107, true, Some(RecordInfo { id: 5, name: "nm".to_string(), byte9: 0, field5: 6 }), Positions { begin: 10, patch: 14, end: 30 }, |e| lg.borrow_mut().push(e));
    let v = lg.borrow();
    assert_eq!(v[0], "save_base");
    assert_eq!(v[1], "w_tag");
    assert_eq!(v[2], "w_zero2");
    assert_eq!(v[3], "w1:1");
    assert_eq!(v[4], "save_item:3");
    assert_eq!(v[5], "w1:1");
    assert_eq!(v[6], "save_item:4");
    assert_eq!(v[v.len() - 5], "w4:9");
    assert_eq!(v[v.len() - 4], "w1:8");
    assert_eq!(v[v.len() - 3], "w1:7");
    assert_eq!(v[v.len() - 1], "patch_len:16");
    assert!(v.iter().any(|s| s == "log_rec:20:5:nm:6"));
}
// 0x006a4010: 破棄順は 主スロット武器モデル解放→対象NPC経由の両手モデル解放→
// 主/各スロットの内部消去と破棄→有効フラグ時の形状モデル解放。
#[test]
fn t4010_destroy() {
    let lg = log();
    let mut slots: [Option<SlotEntry>; 20] = Default::default();
    slots[0] = Some(SlotEntry { inner_head: true, form: Some(FormKind::Biped { model: 55 }) });
    let mut st = DestroyState { primary: Some(SlotEntry { inner_head: false, form: Some(FormKind::Weapon { len: 3, model: 44 }) }), slots, flag_a5: true, flag_a6: true, flag_a7: true, npc_index: Some(2), shape: Some(ShapeInfo { len: 1, model: 66, code: 9 }), found_code: Some(9) };
    destroy_owner(&mut st, |e| lg.borrow_mut().push(e));
    assert_eq!(*lg.borrow(), vec!["release_model:44".to_string(), "release_biped:55:2".to_string(), "cleanup_slot:-1".to_string(), "delete_slot:-1".to_string(), "clear_inner".to_string(), "cleanup_slot:0".to_string(), "delete_slot:0".to_string(), "release_model:66".to_string()]);
    assert!(!st.flag_a5);
    assert_eq!(st.primary, None);
}
// 0x006a8660: 既存ライト無し・対象生存・上限内・データ有りのときだけ生成する。
// 色は packed の各バイト、位置は定数 seam と対象スケールの積和、最後にカウンタ+1。
#[test]
fn t8660_spawn() {
    let lg = log();
    let mut counter = 0i32;
    let mut st = LightState { light: None, actor: Some(ActorInfo { id: 1, dead: false, scale: 2.0, y_base: 3.0, z_extra: 4.0, is_player: false, scene: 21 }), data: Some(LightData { color_packed: 0x030201, dimmer: 0.5 }) };
    let consts = LightConsts { time_add: 1.0, time_mul: 2.0, base_value: 10.0, x_mul: 3.0, y_add: 4.0, z_mul: 5.0 };
    spawn_light(&mut st, &mut counter, true, consts, true, 99, |e| lg.borrow_mut().push(e));
    assert_eq!(*lg.borrow(), vec!["create_light".to_string(), "set_color:1:2:3".to_string(), "scale_color".to_string(), "set_offset:22".to_string(), "set_dimmer:0.5".to_string(), "register_light".to_string(), "set_pos:6:14:14".to_string(), "attach_scene:21".to_string(), "attach_actor".to_string()]);
    assert_eq!(counter, 1);
    assert_eq!(st.light, Some(0));
    let lg2 = log();
    let mut c2 = 0i32;
    let mut st2 = LightState { light: Some(1), ..st };
    spawn_light(&mut st2, &mut c2, true, consts, false, 99, |e| lg2.borrow_mut().push(e));
    assert!(lg2.borrow().is_empty());
    assert_eq!(c2, 0);
}
// 0x006a8de0: 基底保存の後に a0,80,(版<100 で 84),type,a8 の順で書出し、
// type==2 のときだけ対象値（無ければ 0.0）を書く。
#[test]
fn t8de0_save() {
    let lg = log();
    let st = SaveFormB { field_a0: 1, field_80: 2, field_84: 3, type_: 2, field_a8: 4, object_value: None };
    save_form_b(&st, 99, |e| lg.borrow_mut().push(e));
    assert_eq!(*lg.borrow(), vec!["save_base".to_string(), "w4:a0:1".to_string(), "w4:80:2".to_string(), "w4:84:3".to_string(), "w4:type:2".to_string(), "w4:a8:4".to_string(), "w4:val:0".to_string()]);
    let lg2 = log();
    let st2 = SaveFormB { type_: 1, object_value: Some(2.5), ..st };
    save_form_b(&st2, 100, |e| lg2.borrow_mut().push(e));
    assert_eq!(lg2.borrow().len(), 5);
}
// 0x006aad90: 参照位置で置換→出力位置→方向で対象を動かし（更新可否は時刻差>閾値）、
// pitch=atan2(z, 水平長)、heading=atan2(x, y)、回転は (heading, 0, -pitch)。
#[test]
fn taad90_track() {
    let lg = log();
    let rec = TrackRecord { reference: Some(Vec3f { x: 1.0, y: 1.0, z: 1.0 }), position: Vec3f { x: 0.0, y: 0.0, z: 0.0 }, target: Vec3f { x: 1.0, y: 2.0, z: 1.0 } };
    let out = update_tracking(&rec, 0.5, 3.0, 10.0, 9.0, 0.25, |e| lg.borrow_mut().push(e));
    assert_eq!(out.position, Vec3f { x: 1.0, y: 1.0, z: 1.0 });
    assert_eq!(*lg.borrow(), vec!["move:0.5:1:3:true".to_string()]);
    assert_eq!(out.rotation.0, 0.0f32.atan2(1.0));
    assert_eq!(out.rotation.2, -(0.0f32.atan2(1.0)));
    let lg2 = log();
    update_tracking(&rec, 0.5, 3.0, 9.2, 9.0, 0.25, |e| lg2.borrow_mut().push(e));
    assert_eq!(*lg2.borrow(), vec!["move:0.5:1:3:false".to_string()]);
}
// 0x006aad90 の方向長: (0,1,0) 方向なら長さ1。
// 0x006ad840: アクター経路があればそのフィールド、無ければ他経路の参照値、どちらも無ければ 0。
#[test]
fn tad840_id() {
    assert_eq!(caster_id(Some(12), Some(34)), 12);
    assert_eq!(caster_id(None, Some(34)), 34);
    assert_eq!(caster_id(None, None), 0);
}
// 0x006ade30: プレイヤー候補を上限距離で先に評価し、続いて各候補を最良距離以下で更新する。
// 射線が無い候補は棄却。キャスター本人が居ない場合は歩哨距離のまま比較される。
#[test]
fn tade30_best() {
    let player = Candidate { id: 100, dead: false, has_3d: true };
    let cands = vec![Candidate { id: 5, dead: false, has_3d: true }, Candidate { id: 6, dead: true, has_3d: true }, Candidate { id: 7, dead: false, has_3d: true }];
    let dist = |_: i32, c: i32| -> f32 { match c { 100 => 10.0, 5 => 8.0, 7 => 20.0, _ => 0.0 } };
    let mut los = |c: i32| -> Option<f32> { match c { 100 => Some(50.0), 5 => Some(30.0), 7 => Some(10.0), _ => None } };
    let best = find_best_target(Some((100.0, 1.0)), 1, 1000.0, 1.0e9, 60.0, player, &cands, &dist, &mut los);
    assert_eq!(best, Some(7));
    let mut los2 = |_: i32| -> Option<f32> { None };
    let best2 = find_best_target(None, 1, 1000.0, 1.0e9, 60.0, player, &cands, &dist, &mut los2);
    assert_eq!(best2, Some(7));
}
// 0x006ae070: 前提チェーンが一つでも欠ければ false。type16・bit2 有り・bit1 無しの項目だけを合算し、
// -変換(-合計) >= 基本値 で true。
#[test]
fn tae070_sum() {
    let mk = |items: Vec<ListEntry<ItemSum>>| ProcInfo { valid: true, ref_present: true, base_value: 3.0, items };
    let it = |flags: u32, v: f32| Some(ItemSum { owner_is_target: true, type_: 16, type_resolved: 0, flags, f1c: v, f20: 0.0 });
    let p = mk(vec![ListEntry { item: it(0b100, 3.0) }, ListEntry { item: it(0b110, 100.0) }, ListEntry { item: it(0b000, 100.0) }, ListEntry { item: None }]);
    assert!(check_effect_sum(Some(&p), Some(true), 0, |_, r| r, |x, _| x));
    let p2 = mk(vec![ListEntry { item: it(0b100, 1.0) }, ListEntry { item: None }]);
    assert!(!check_effect_sum(Some(&p2), Some(true), 0, |_, r| r, |x, _| x));
    assert!(!check_effect_sum(None, Some(true), 0, |_, r| r, |x, _| x));
    assert!(!check_effect_sum(Some(&p), Some(false), 0, |_, r| r, |x, _| x));
    assert!(!check_effect_sum(Some(&p), None, 0, |_, r| r, |x, _| x));
}
// 0x006ae670: 対象リストが無ければ即戻る。最大エリアが 0 なら戻る。
// 半径 = 最大エリア × 倍率。範囲内・有効・本人でない対象だけを追加し、最後にプレイヤーを評価する。
#[test]
fn tae670_area() {
    let spell = vec![ListEntry { item: Some((3, 10)) }, ListEntry { item: Some((3, 30)) }, ListEntry { item: None }];
    let mobs = vec![
        MobEntry { id: 1, valid: true, actor: Some(1), has_node: true, pos: [3.0, 0.0, 0.0], actor_hidden: Some(false) },
        MobEntry { id: 2, valid: true, actor: Some(2), has_node: true, pos: [100.0, 0.0, 0.0], actor_hidden: Some(false) },
        MobEntry { id: 3, valid: false, actor: Some(3), has_node: true, pos: [1.0, 0.0, 0.0], actor_hidden: Some(false) },
    ];
    let player = MobEntry { id: 9, valid: true, actor: Some(9), has_node: true, pos: [0.0, 4.0, 0.0], actor_hidden: Some(false) };
    let out = collect_area_targets(true, &spell, 3, None, 2.0, Some(1), [0.0, 0.0, 0.0], &mobs, player, |_, _| true);
    assert_eq!(out, vec![Some(9)]);
    let out2 = collect_area_targets(false, &spell, 3, None, 2.0, None, [0.0, 0.0, 0.0], &mobs, player, |_, _| true);
    assert!(out2.is_empty());
    let spell0 = vec![ListEntry { item: Some((3, 0)) }, ListEntry { item: None }];
    assert!(collect_area_targets(true, &spell0, 3, None, 2.0, None, [0.0, 0.0, 0.0], &mobs, player, |_, _| true).is_empty());
}
// 0x006b0900: 2つの大域名を差し替え、対象結果がプレイヤーと違えばカウンタから値を引く
// （値は float が double 閾値未満なら 0）。補助が有効なら2段リセット、所有者があれば解放し、最後にガード後始末。
#[test]
fn tb0900_reset() {
    let lg = log();
    let mut counter = 10.0f32;
    let mut st = ResetStateB { field00: 0, field18: 0, owner_present: true };
    reset_state_b(&mut st, 111, 222, Some(5), 6, &mut counter, 3.0, 2.0, true, |e| lg.borrow_mut().push(e));
    assert_eq!(st.field00, 111);
    assert_eq!(st.field18, 222);
    assert_eq!(counter, 7.0);
    assert_eq!(*lg.borrow(), vec!["reset_inner".to_string(), "helper_reset".to_string(), "helper_clear".to_string(), "owner_reset".to_string(), "owner_free".to_string(), "guard_cleanup".to_string()]);
    assert!(!st.owner_present);
    let lg2 = log();
    let mut c2 = 10.0f32;
    let mut st2 = ResetStateB { field00: 0, field18: 0, owner_present: false };
    reset_state_b(&mut st2, 1, 2, Some(5), 6, &mut c2, 3.0, 20.0, false, |e| lg2.borrow_mut().push(e));
    assert_eq!(c2, 10.0);
}
// 0x006b0ef0: 基底更新→登録→モード1以外で音声差し替え→旧ライトのフェードを保持して再生成→
// 版>=0x71 で参照列の解決と写像を行う。
#[test]
fn tb0ef0_refresh() {
    let lg = log();
    let mut st = RefreshState { mode: 0, sound_active: true, light_fade: 0.25, light: Some(1), has_3d: true, refs: vec![RefNodeB { form_id: 42, value: 3, resolved: Some(8), mapped: Some(4) }] };
    refresh_object(&mut st, 1, 2, Some(77), Some(88), 0x71, true, |e| lg.borrow_mut().push(e));
    assert_eq!(*lg.borrow(), vec!["base_update:1:2".to_string(), "refresh_sub".to_string(), "register_callback".to_string(), "sound_stop".to_string(), "sound_create:77".to_string(), "light_create:88".to_string(), "light_init".to_string(), "light_fade:0.25".to_string()]);
    assert_eq!(st.refs[0].form_id, 8);
    assert_eq!(st.refs[0].value, 4);
    let lg2 = log();
    let mut st2 = RefreshState { mode: 1, sound_active: false, light_fade: 0.0, light: None, has_3d: false, refs: vec![] };
    refresh_object(&mut st2, 0, 0, Some(77), None, 0x70, false, |e| lg2.borrow_mut().push(e));
    assert_eq!(*lg2.borrow(), vec!["base_update:0:0".to_string(), "refresh_sub".to_string(), "register_callback".to_string()]);
}
// 0x006b10d0: ノードが無ければ基底呼び出しと末尾加算のみ。
// 上位IDの決定は所有者経路→場面経路→連番カウンタ（0 なら 10 にする）の優先順。
// 合成ID = (hi<<16) | ((b & 0xff80) | 7)。
#[test]
fn tb10d0_assign() {
    let lg = log();
    let mut fc = 0.0f32;
    let mut ctr = 0u32;
    let info = AssignInfo { node_present: true, owner_scene: false, cast_word: None, owner_holder_word: None, self_holder_bits: Some(0x12340000), default_id: 0, target_inner: Some(0) };
    let hi = assign_sound_id(1, 2, 0x1_2345, &info, 999, 1000, &mut fc, 2.5, &mut ctr, |e| lg.borrow_mut().push(e));
    assert_eq!(hi, Some(0x1234_2307));
    assert_eq!(*lg.borrow(), vec!["base:1:2".to_string(), "set_node".to_string(), "write_bits:305406727".to_string(), "target_notify".to_string()]);
    assert_eq!(fc, 2.5);
    let lg2 = log();
    let mut fc2 = 0.0f32;
    let mut ctr2 = 65535u32;
    let info2 = AssignInfo { node_present: true, owner_scene: false, cast_word: None, owner_holder_word: None, self_holder_bits: None, default_id: 0, target_inner: None };
    let hi2 = assign_sound_id(0, 0, 0, &info2, 1000, 1000, &mut fc2, 1.0, &mut ctr2, |e| lg2.borrow_mut().push(e));
    assert_eq!(hi2, Some(10 << 16 | 7));
    assert_eq!(fc2, 0.0);
}
// 0x006b1c50: フラグ12+大域ブロックで即空。A はフラグ2/大域許可で、B はフラグ1で抑制される。
// 準備不足は破棄、準備完了は登録。B が既存リストへ追加されたら即返す。
#[test]
fn tb1c50_build() {
    let lg = log();
    let out = build_effect_list(false, false, false, false, false, true, true, |e| lg.borrow_mut().push(e));
    assert_eq!(out, vec![1, 2]);
    assert_eq!(*lg.borrow(), vec!["create_a".to_string(), "register_a".to_string(), "create_b".to_string(), "register_b".to_string(), "append_b".to_string()]);
    let lg2 = log();
    assert!(build_effect_list(true, true, false, false, false, true, true, |e| lg2.borrow_mut().push(e)).is_empty());
    assert!(lg2.borrow().is_empty());
    let lg3 = log();
    let out3 = build_effect_list(false, false, false, false, true, false, true, |e| lg3.borrow_mut().push(e));
    assert!(out3.is_empty());
    assert_eq!(*lg3.borrow(), vec!["create_a".to_string(), "delete_a".to_string()]);
}
// 0x006b3170: 基底保存→保持対象から追加データの大きさを得て2バイトで書く。
// 大きさが 0 でなければ値（条件を満たさなければ -1.0）を添えて書き出す。
#[test]
fn tb3170_save() {
    let lg = log();
    save_extra(Some(5), |_| Some(9), |_| 300, true, Some(SecondInfo { v100: true, casted: Some(Some(2.5)) }), |e| lg.borrow_mut().push(e));
    assert_eq!(*lg.borrow(), vec!["save_base".to_string(), "write_size:300".to_string(), "write_extra:9:2.5".to_string()]);
    let lg2 = log();
    save_extra(None, |_| None, |_| 0, false, None, |e| lg2.borrow_mut().push(e));
    assert_eq!(*lg2.borrow(), vec!["save_base".to_string(), "write_size:0".to_string()]);
    let lg3 = log();
    save_extra(Some(5), |_| Some(9), |_| 12, false, None, |e| lg3.borrow_mut().push(e));
    assert_eq!(*lg3.borrow(), vec!["save_base".to_string(), "write_size:12".to_string(), "write_extra:9:-1".to_string()]);
}
// 0x006b33c0: 基底読込→値の結び付け→名前解決→現在値読み→名前があれば適用（差分と読み値で調整）。
#[test]
fn tb33c0_load() {
    let lg = log();
    let mut field = 10i32;
    load_target_b(7, Some(3), |_| 55, &mut || 4, true, &mut field, |f| *f += 6, |e| lg.borrow_mut().push(e));
    assert_eq!(*lg.borrow(), vec!["load_base".to_string(), "bind:7".to_string(), "value_notify".to_string(), "apply_name:55".to_string(), "adjust:6:4".to_string()]);
    let lg2 = log();
    let mut field2 = 10i32;
    load_target_b(7, None, |_| 0, &mut || 4, false, &mut field2, |_| {}, |e| lg2.borrow_mut().push(e));
    assert_eq!(*lg2.borrow(), vec!["load_base".to_string(), "bind:7".to_string(), "adjust:0:4".to_string()]);
}
// 0x006b4260: b5/b11 のどちらかがあれば即 null。3D があれば null。
// 対象が得られれば登録・点コピー・時刻・初期化・所有者設定・通知・絶対値スケールの順。
#[test]
fn tb4260_pick() {
    let lg = log();
    let info = HeldInfo { id: 8, flag_b4: true, other: Some(OtherInfo { b4: true }) };
    let out = pick_held(PickState { b5: false, b11: false, b7: false, has_3d: false, mid_value: 3, held: Some(info) }, -2.5, |e| lg.borrow_mut().push(e));
    assert_eq!(out, Some(8));
    assert_eq!(*lg.borrow(), vec!["set_flag1".to_string(), "register_held".to_string(), "copy_point".to_string(), "set_time".to_string(), "init_held".to_string(), "apply_other".to_string(), "set_owner".to_string(), "notify".to_string(), "set_scale:2.5".to_string()]);
    let lg2 = log();
    assert_eq!(pick_held(PickState { b5: true, b11: false, b7: false, has_3d: false, mid_value: 3, held: Some(info) }, 1.0, |e| lg2.borrow_mut().push(e)), None);
    assert!(lg2.borrow().is_empty());
    let lg3 = log();
    assert_eq!(pick_held(PickState { b5: false, b11: false, b7: false, has_3d: true, mid_value: 3, held: Some(info) }, 1.0, |e| lg3.borrow_mut().push(e)), None);
}
// 0x006b5600: 特定IDのシェーダ+対象で音声。ノードがあれば対象種別ごとの場面へ適用。
// プロパティ列を適用→列を消去→プロパティ/ノード/対象を落とす（シェーダは残る）。
#[test]
fn tb5600_shader() {
    let lg = log();
    let mut st = ShaderState { target: Some(ShaderTarget { is_player: true, scene_true: Some(1), scene_false: Some(2), scene3d: None }), shader: Some(0x852fe), node: Some(5), property: Some(6), properties: vec![7, 8] };
    apply_shader_hit(&mut st, |e| lg.borrow_mut().push(e));
    assert_eq!(*lg.borrow(), vec!["sound".to_string(), "apply_shader:1:5".to_string(), "apply_shader:2:5".to_string(), "add_prop:6:7".to_string(), "add_prop:6:8".to_string(), "clear_props".to_string(), "prop_reset".to_string()]);
    assert_eq!(st.shader, Some(0x852fe));
    assert_eq!(st.target, None);
    assert_eq!(st.node, None);
    assert_eq!(st.property, None);
    assert!(st.properties.is_empty());
}
// 0x006b6e50: 空ノードで打ち切り、結果が立ったら打ち切り。
// 値使用・型0x10・フラグ有りの項目でのみ true。
#[test]
fn tb6e50_scan() {
    let e = |u: bool, t: i32, f: bool| ScanEntry { empty: false, entry: Some(ScanItem { uses_value: u, value_type: t, has_flag: f }) };
    assert!(scan_flag(&[e(true, 0x10, true)]));
    assert!(!scan_flag(&[e(true, 0x10, false), e(true, 0x11, true), e(false, 0x10, true)]));
    assert!(!scan_flag(&[ScanEntry { empty: true, entry: Some(ScanItem { uses_value: true, value_type: 0x10, has_flag: true }) }]));
    assert!(!scan_flag(&[]));
}
// 0x006b70e0: 型1では対象アクターの型1効果を繰り返し除去する。
// それ以外では非無効・型一致（または食べ物で型5）の項目を解除する。
#[test]
fn tb70e0_remove() {
    let lg = log();
    let mut fx = vec![FxEntry { item: Some(FxItem { id: 1, type_: 1 }) }, FxEntry { item: Some(FxItem { id: 2, type_: 2 }) }, FxEntry { item: Some(FxItem { id: 3, type_: 1 }) }, FxEntry { item: None }];
    remove_effects_by_type(1, Some(&mut fx), &[], |_| false, |e| lg.borrow_mut().push(e));
    assert_eq!(*lg.borrow(), vec!["remove_effect:1".to_string(), "remove_effect:3".to_string()]);
    let lg2 = log();
    let items = vec![FxEntry { item: Some(FxItem { id: 4, type_: 9 }) }, FxEntry { item: Some(FxItem { id: 5, type_: 5 }) }, FxEntry { item: None }];
    remove_effects_by_type(5, None, &items, |id| id == 4, |e| lg2.borrow_mut().push(e));
    assert_eq!(*lg2.borrow(), vec!["dispel:4".to_string(), "dispel:5".to_string()]);
}
// 0x006b8190: 更新条件（モード/有効/開始/条件）を満たす効果だけを更新し、
// 終了した効果は印を付け、プレイヤー+型7+検査通過で消散メッセージ経路に入り、
// 除去済みの効果はリストから外して破棄または通知する。
#[test]
fn tb8190_update() {
    let lg = log();
    let fx = vec![
        FxState { id: 1, removed: false, removed_after: false, mode: 2, ctx_enabled: false, started: false, has_conditions: false, unk44: false, finished: false, target_is_player: false, item_type: 0, item_name: "a".to_string(), wear_check: false, msg_ok: false, potion_unmask: false, modifier_ok: false },
        FxState { id: 2, removed: false, removed_after: true, mode: 2, ctx_enabled: false, started: false, has_conditions: false, unk44: false, finished: false, target_is_player: false, item_type: 0, item_name: "b".to_string(), wear_check: false, msg_ok: false, potion_unmask: false, modifier_ok: false },
        FxState { id: 3, removed: false, removed_after: false, mode: 1, ctx_enabled: true, started: true, has_conditions: false, unk44: false, finished: false, target_is_player: false, item_type: 0, item_name: "c".to_string(), wear_check: false, msg_ok: false, potion_unmask: false, modifier_ok: false },
    ];
    update_effects(&fx, false, true, true, 0.5, 0, false, 0, |e| lg.borrow_mut().push(e));
    assert_eq!(*lg.borrow(), vec!["updating_on".to_string(), "update_effect:1".to_string(), "update_effect:2".to_string(), "remove_from_list:2".to_string(), "remove_effect:2".to_string(), "destroy:2".to_string(), "updating_off".to_string(), "finalize".to_string()]);
    let lg2 = log();
    update_effects(&fx, true, false, true, 0.5, 0, false, 0, |e| lg2.borrow_mut().push(e));
    assert_eq!(*lg2.borrow(), vec!["pre_call".to_string()]);
}
// 0x006b8470: 要検査時は所有者不在・対象未準備・部品無し・部品検査失敗で即戻る。
// キー一致項目は未開始なら開始し、印があればフラグを立てる。
#[test]
fn tb8470_touch() {
    let lg = log();
    let mut items = vec![
        TouchEntry { item: Some(TouchItem { id: 1, key: 7, started: false, marked: true, flags: 0 }) },
        TouchEntry { item: Some(TouchItem { id: 2, key: 8, started: false, marked: true, flags: 0 }) },
        TouchEntry { item: None },
    ];
    touch_effects_by_key(7, false, TouchGate { owner_present_flag: true, target_ready: true, component: Some(true) }, &mut items, |e| lg.borrow_mut().push(e));
    assert_eq!(*lg.borrow(), vec!["start_item:1".to_string()]);
    assert_eq!(items[0].item.as_ref().unwrap().flags, 0x80000000);
    assert_eq!(items[1].item.as_ref().unwrap().flags, 0);
    let lg2 = log();
    touch_effects_by_key(7, true, TouchGate { owner_present_flag: false, target_ready: true, component: Some(true) }, &mut items, |e| lg2.borrow_mut().push(e));
    assert!(lg2.borrow().is_empty());
}
// 0x006bac10: 型フラグ(0x7c)・有効な項目を数え、スコア最大を保持する。
// 最良があり件数が閾値を超えたときだけ使用する。
#[test]
fn tbac10_best() {
    let lg = log();
    let items = vec![
        BestEntry { item: Some(BestItem { id: 1, type_: 0, enabled: true, score: 5.0 }) },
        BestEntry { item: Some(BestItem { id: 2, type_: 1, enabled: true, score: 9.0 }) },
        BestEntry { item: Some(BestItem { id: 3, type_: 0, enabled: false, score: 99.0 }) },
        BestEntry { item: None },
    ];
    let best = find_best_item(&items, &[0x7c, 0x7c], 1.0, 1.0, |e| lg.borrow_mut().push(e));
    assert_eq!(best, Some(2));
    assert_eq!(*lg.borrow(), vec!["use_item:2".to_string()]);
    let lg2 = log();
    let best2 = find_best_item(&items, &[0x7c, 0x7c], 1.0, 5.0, |e| lg2.borrow_mut().push(e));
    assert_eq!(best2, Some(2));
    assert!(lg2.borrow().is_empty());
}
// 0x006bb970: 保護条件を一つでも満たさなければ失敗経路（各段で同じ失敗呼び出し）。
// 成功時は構築→リスナー→プレイヤー更新→範囲再計算→追加効果の登録/破棄。
#[test]
fn tbb970_activate() {
    let lg = log();
    let mut st = ActivateState { node: Some(NodeB { form_type: 0x1c, scene: Some(4) }), has_unk28: true, value50: 1.0, field5a4: 0.0 };
    let inp = ActivateInput { data_present: true, obj: Some(6), obj_flags: 4, listener: Some(7), player_flag: true, busy: false, pos_a: Vec3f { x: 0.0, y: 0.0, z: 0.0 }, pos_b: Vec3f { x: 1.0, y: 0.0, z: 0.0 }, view: Some(Vec3f { x: 3.0, y: 0.0, z: 0.0 }), data78: Some(8), sub_valid: true };
    activate_object(&mut st, &inp, |e| lg.borrow_mut().push(e));
    assert_eq!(*lg.borrow(), vec!["pre:6".to_string(), "construct_effect:6".to_string(), "listener_set:7".to_string(), "player_update".to_string(), "player_action:3:10000".to_string(), "get_pos".to_string(), "set_range:3".to_string(), "construct_sub:8".to_string(), "register_sub".to_string()]);
    assert_eq!(st.value50, 3.0);
    assert_eq!(st.field5a4, 3.0);
    let lg2 = log();
    let mut st2 = ActivateState { node: None, has_unk28: true, value50: 1.0, field5a4: 0.0 };
    activate_object(&mut st2, &inp, |e| lg2.borrow_mut().push(e));
    assert_eq!(*lg2.borrow(), vec!["fail".to_string()]);
    let lg3 = log();
    let mut st3 = ActivateState { node: Some(NodeB { form_type: 0x1b, scene: Some(4) }), has_unk28: true, value50: 1.0, field5a4: 0.0 };
    activate_object(&mut st3, &inp, |e| lg3.borrow_mut().push(e));
    assert_eq!(*lg3.borrow(), vec!["fail".to_string()]);
}
// 0x006bc360: 有効・対象アクター生存のときだけアクター呼び出しを行い、
// 相手と処理があれば処理呼び出しも行う。
#[test]
fn tbc360_pair() {
    let lg = log();
    apply_pair(true, Some(ActorPair { id: 1, active: true, process: Some(2) }), Some(3), |e| lg.borrow_mut().push(e));
    assert_eq!(*lg.borrow(), vec!["actor_method:1:3".to_string(), "process_method:2:1:3".to_string()]);
    let lg2 = log();
    apply_pair(false, Some(ActorPair { id: 1, active: true, process: Some(2) }), Some(3), |e| lg2.borrow_mut().push(e));
    assert!(lg2.borrow().is_empty());
    let lg3 = log();
    apply_pair(true, Some(ActorPair { id: 1, active: false, process: Some(2) }), Some(3), |e| lg3.borrow_mut().push(e));
    assert!(lg3.borrow().is_empty());
}
// 0x006bd420: フォームが無ければ 0。最小/最大が 0 なら 0xe/0x3c に置換。
// 範囲は min*5 と max*100。データフラグで 0x40 / 0x8000000 / 外部フラグ1 を立て、変換分を加える。
#[test]
fn tbd420_sound() {
    let lg = log();
    let form = SoundForm { static_atten: 1.5, min: 0, max: 0, a: 0, b: 2, shorts: [1, 2, 3, 4, 5], short5a: 6, byte5c: 7, data_flags: 0x1 | 0x800 | 0x1000, atten_byte: 9 };
    let mut out_flags = 0u32;
    let r = configure_sound(Some(&form), Some(&mut out_flags), |f| f & 0xff, |e| lg.borrow_mut().push(e));
    assert_eq!(r, 0x40 | 0x8000000 | 1);
    assert_eq!(out_flags, 1);
    assert_eq!(*lg.borrow(), vec!["set_atten:1.5".to_string(), "set_ab:0:2".to_string(), "set_range:70:6000".to_string(), "set_shorts:1:2:3:4:5".to_string(), "set_5a:6".to_string(), "set_byte:7".to_string(), "set_atten_byte:9".to_string()]);
    let lg2 = log();
    assert_eq!(configure_sound(None, None, |f| f, |e| lg2.borrow_mut().push(e)), 0);
    assert!(lg2.borrow().is_empty());
}
