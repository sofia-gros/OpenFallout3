//! テスト期待値: 実装を書く前に、各原典本体の計算トレースだけから作成した。
use fo3_gamebryo_core::reatk_b1_6a0000e::e01::*;
use fo3_gamebryo_core::reatk_b1_6a0000e::e02::*;
use fo3_gamebryo_core::reatk_b1_6a0000e::e03::*;
use fo3_gamebryo_core::reatk_b1_6a0000e::e04::*;
use fo3_gamebryo_core::reatk_b1_6a0000e::e05::*;
use fo3_gamebryo_core::reatk_b1_6a0000e::e06::*;
use fo3_gamebryo_core::reatk_b1_6a0000e::e07::*;
use fo3_gamebryo_core::reatk_b1_6a0000e::e08::*;
use fo3_gamebryo_core::reatk_b1_6a0000e::e09::*;
use fo3_gamebryo_core::reatk_b1_6a0000e::e10::*;
use fo3_gamebryo_core::reatk_b1_6a0000e::e11::*;
use fo3_gamebryo_core::reatk_b1_6a0000e::e12::*;
use fo3_gamebryo_core::reatk_b1_6a0000e::e13::*;
use std::cell::Cell;

fn collect() -> (std::rc::Rc<std::cell::RefCell<Vec<String>>>, impl FnMut(String)) {
    let log = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let l2 = log.clone();
    (log, move |s: String| l2.borrow_mut().push(s))
}

// 0x006b4080: process が無ければ何もしない。flag 時は slot_cc(0)→detach(node,1)→slot_310 の順。
#[test]
fn t6b4080_flag_path() {
    let (log, ev) = collect();
    toggle_process(true, true, Some(42), ev);
    assert_eq!(*log.borrow(), vec!["proc:slot_cc:0", "detach:42", "owner:slot_310"]);
    let (log, ev) = collect();
    toggle_process(true, true, None, ev);
    assert_eq!(*log.borrow(), vec!["proc:slot_cc:0", "detach:null", "owner:slot_310"]);
    let (log, ev) = collect();
    toggle_process(false, true, None, ev);
    assert_eq!(*log.borrow(), vec!["proc:clear", "owner:helper"]);
    let (log, ev) = collect();
    toggle_process(true, false, Some(1), ev);
    assert!(log.borrow().is_empty());
}

// 0x006a6fd0: 無効なら即return。flag_f8 時は slot428→(相手とリンクがあれば) slot338。
#[test]
fn t6a6fd0_paths() {
    let (log, ev) = collect();
    controller_update(false, Some(Subject { flag_f8: true, link: Some(9), check0: true }), Some(3), ev);
    assert!(log.borrow().is_empty());
    let (log, ev) = collect();
    controller_update(true, Some(Subject { flag_f8: true, link: Some(9), check0: false }), Some(3), ev);
    assert_eq!(*log.borrow(), vec!["slot428:3", "slot338:1,0,0,0,0,0,0,0,0,1,0"]);
    let (log, ev) = collect();
    controller_update(true, Some(Subject { flag_f8: true, link: None, check0: false }), None, ev);
    assert_eq!(*log.borrow(), vec!["slot428:null"]);
    let (log, ev) = collect();
    controller_update(true, Some(Subject { flag_f8: false, link: None, check0: true }), Some(5), ev);
    assert_eq!(*log.borrow(), vec!["apply:5"]);
    let (log, ev) = collect();
    controller_update(true, Some(Subject { flag_f8: false, link: None, check0: false }), Some(5), ev);
    assert!(log.borrow().is_empty());
    let (log, ev) = collect();
    controller_update(true, None, Some(5), ev);
    assert!(log.borrow().is_empty());
}

fn tick_actor(id: i32) -> TickActor {
    TickActor { id, has_node: true, disabled: false, proc_result: None }
}

// 0x006a0ec0: base→(条件内) metric 2回評価・値<=0 で expire・-rate*dt 適用→生存条件→sub の順。
#[test]
fn t6a0ec0_full_path() {
    let (log, ev) = collect();
    let calls = Cell::new(0);
    let target = tick_actor(7);
    let caster = tick_actor(8);
    effect_tick(0.5, 0, false, 2.0, 1.0, Some(target), Some(caster), 100.0,
        || { calls.set(calls.get() + 1); 3 }, |_id| 5, || 10.0, ev);
    assert_eq!(calls.get(), 2);
    assert_eq!(*log.borrow(), vec!["base_tick", "apply:7:-1:-1", "sub_tick"]);
}

#[test]
fn t6a0ec0_expire_by_value_and_flag13() {
    // caster の値が 0 以下 → expire。それでも block2 の生存条件が通れば追加 expire はなし、sub は flag13=false なので呼ばれる。
    let (log, ev) = collect();
    effect_tick(0.5, 0, false, 2.0, 1.0, Some(tick_actor(7)), Some(tick_actor(8)), 100.0,
        || 3, |_id| 0, || 10.0, ev);
    assert_eq!(*log.borrow(), vec!["base_tick", "expire:0", "apply:7:-1:-1", "sub_tick"]);
    // flag13=true: 適用も sub もなく、block2 で即 expire。
    let (log, ev) = collect();
    effect_tick(0.5, 0, true, 2.0, 1.0, Some(tick_actor(7)), Some(tick_actor(8)), 100.0,
        || 3, |_id| 5, || 10.0, ev);
    assert_eq!(*log.borrow(), vec!["base_tick", "expire:0"]);
    // inner_flags の bit1 が立つと block1 全体をスキップ。距離超過で expire。
    let (log, ev) = collect();
    effect_tick(0.5, 2, false, 2.0, 1.0, Some(tick_actor(7)), Some(tick_actor(8)), 100.0,
        || 3, |_id| 5, || 150.0, ev);
    assert_eq!(*log.borrow(), vec!["base_tick", "expire:0", "sub_tick"]);
    // process 結果があり flag1e=false → expire。
    let (log, ev) = collect();
    let mut t = tick_actor(7);
    t.proc_result = Some(Some(false));
    effect_tick(0.5, 2, false, 2.0, 1.0, Some(t), Some(tick_actor(8)), 100.0,
        || 3, |_id| 5, || 10.0, ev);
    assert_eq!(*log.borrow(), vec!["base_tick", "expire:0", "sub_tick"]);
}

// 0x006b4dc0 の行列: Inverse は行列式で割らない随伴行列そのもの。
#[test]
fn t6b4dc0_matrix_math() {
    let m = Mat3 { e: [2.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0] };
    assert_eq!(m.inverse().e, [1.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 2.0]);
    let id = Mat3 { e: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0] };
    assert_eq!(id.mul_mat(&m).e, m.e);
    assert_eq!(m.mul_point([1.0, 2.0, 3.0]), [2.0, 2.0, 3.0]);
}

#[test]
fn t6b4dc0_attach_paths() {
    let id = Mat3 { e: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0] };
    // bA: 大域所有者一致 → 変換コピーは行わず settle:null。
    let (log, ev) = collect();
    let mut node = AttachNode { parent_id: Some(1), parent_rotate: id, parent_translate: [0.0; 3], local_rotate: id, local_translate: [9.0; 3] };
    attach_update(true, true, true, Some(ObjSnap { rotate: id, translate: [1.0, 2.0, 3.0] }), Some(0), None,
        false, Some(&mut node), id, || None, || None, |_| None, ev);
    assert_eq!(node.local_translate, [9.0; 3]);
    assert_eq!(*log.borrow(), vec!["settle:null"]);
    // 通常: 定数行列と対象位置をそのままコピーし settle:node。
    let (log, ev) = collect();
    let mut node = AttachNode { parent_id: Some(1), parent_rotate: id, parent_translate: [0.0; 3], local_rotate: id, local_translate: [9.0; 3] };
    attach_update(false, false, false, None, None, None,
        false, Some(&mut node), id, || Some(ObjSnap { rotate: id, translate: [4.0, 5.0, 6.0] }), || None, |_| None, ev);
    assert_eq!(node.local_translate, [4.0, 5.0, 6.0]);
    assert_eq!(*log.borrow(), vec!["settle:node"]);
    // bB: 子1 が見つかり親と違えば slot55、親逆行列でローカル化、update 発火。
    let (log, ev) = collect();
    let mut node = AttachNode { parent_id: Some(1), parent_rotate: id, parent_translate: [1.0, 0.0, 0.0], local_rotate: id, local_translate: [9.0; 3] };
    attach_update(true, true, false, Some(ObjSnap { rotate: id, translate: [3.0, 0.0, 0.0] }), Some(1), Some(77),
        false, Some(&mut node), id, || None, || None, |_| Some(55), ev);
    assert_eq!(node.local_translate, [2.0, 0.0, 0.0]);
    assert_eq!(*log.borrow(), vec!["slot55:55", "update:0", "settle:null"]);
}

// 0x006b2f80: プレイヤー参照では flag29 を取り込み、settle は位置計算より先。
#[test]
fn t6b2f80_lower_and_bound() {
    let rot = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
    let mut st = AimState { flag29: 0 };
    let (log, ev) = collect();
    let node = NodeView { world_translate: [0.0, 0.0, 100.0], rotate: rot, bound_center: None, descend: None };
    let out = aim_update(&mut st, true, 1, Some(node), None, true, true, false, None, [0.0; 3], true, ev);
    assert_eq!(st.flag29, 1);
    assert_eq!(out.unwrap().0, [0.0, 0.0, 36.0]); // 100 - 64
    assert_eq!(*log.borrow(), vec!["settle"]);
    // 第3階層の translate が大域値と一致 → 下げない。
    let mut st = AimState { flag29: 0 };
    let (_log, ev) = collect();
    let d3 = Descend { is_node: true, child_count: 0, first_child: None, matches_global: true };
    let d2 = Descend { is_node: true, child_count: 1, first_child: Some(Box::new(d3)), matches_global: false };
    let d1 = Descend { is_node: true, child_count: 1, first_child: Some(Box::new(d2)), matches_global: false };
    let node = NodeView { world_translate: [0.0, 0.0, 100.0], rotate: rot, bound_center: None, descend: Some(d1) };
    let out = aim_update(&mut st, false, 0, None, Some(node), true, true, false, None, [0.0; 3], true, ev);
    assert_eq!(out.unwrap().0, [0.0, 0.0, 100.0]);
    // 種別 0x1c: バウンド中心を使うが z はノードの world z。
    let mut st = AimState { flag29: 0 };
    let (_log, ev) = collect();
    let node = NodeView { world_translate: [5.0, 5.0, 50.0], rotate: rot, bound_center: Some([1.0, 2.0, 3.0]), descend: None };
    let out = aim_update(&mut st, false, 0, None, Some(node), false, false, false, Some(0x1c), [9.0, 9.0, 9.0], true, ev);
    assert_eq!(out.unwrap().0, [1.0, 2.0, 50.0]);
    // ノードなし: settle のみで終了。
    let mut st = AimState { flag29: 0 };
    let (log, ev) = collect();
    let out = aim_update(&mut st, false, 0, None, None, false, false, false, None, [0.0; 3], true, ev);
    assert!(out.is_none());
    assert_eq!(*log.borrow(), vec!["settle"]);
}

// 0x006b2bd0: モデル側シーケンス欠落で早期 false。正常時は attach→update→再生→seek。
#[test]
fn t6b2bd0_paths() {
    let mut st = HitState { first_time: 0.0, was_playing: false, third_person: false };
    let (log, ev) = collect();
    let world = HitWorld { model_seq: Some(Some(false)), retained: Some(1), retained_seq: Some(Some(true)) };
    let r = start_hit_effect(&mut st, Some((2.5, 0)), Some(true), false, false, Some("a.nif"), 1500, &world, ev);
    assert!(!r);
    assert_eq!(st.first_time, 2.5);
    assert!(st.was_playing); // flags に 0x400 が無いので true
    assert_eq!(*log.borrow(), vec!["load_model:a.nif"]);
    let mut st = HitState { first_time: 0.0, was_playing: false, third_person: false };
    let (log, ev) = collect();
    let world = HitWorld { model_seq: Some(Some(true)), retained: Some(1), retained_seq: Some(Some(true)) };
    let r = start_hit_effect(&mut st, Some((2.5, 0x400)), Some(true), true, true, Some("a.nif"), 1500, &world, ev);
    assert!(r);
    assert!(!st.was_playing);
    assert!(st.third_person);
    assert_eq!(*log.borrow(), vec!["load_model:a.nif", "retain:a.nif", "release:a.nif", "attach", "post_attach", "update:1.5", "mgr:time0", "mgr:play", "mgr:flags8", "seq:seek:2.5"]);
    // ファイル名が空 → 何もせず false。
    let mut st = HitState { first_time: 0.0, was_playing: false, third_person: false };
    let (log, ev) = collect();
    let r = start_hit_effect(&mut st, None, Some(true), false, false, Some(""), 0, &world, ev);
    assert!(!r);
    assert!(log.borrow().is_empty());
}

// 0x006a5b40: 前処理は常時。大域条件成立時のみ prepare→正規化ブレンド set。
#[test]
fn t6a5b40_blend() {
    let (log, ev) = collect();
    blend_update(2, true, 2, |_m| 50.0, 0.0, 1.0, || 10.0, || 20.0, ev);
    // value=0.5、t=(1-0.5)=0.5、blend=10+(20-10)*0.5=15
    assert_eq!(*log.borrow(), vec!["pre", "prepare:1", "set:1:15"]);
    let (log, ev) = collect();
    blend_update(2, true, 1, |_m| 50.0, 0.0, 1.0, || 10.0, || 20.0, ev);
    assert_eq!(*log.borrow(), vec!["pre", "fallback"]);
    // クランプ: 150/100=1.5 > hi=1.0 → 1.0、t=0 → blend=low
    let (log, ev) = collect();
    blend_update(0, true, 3, |_m| 150.0, 0.0, 1.0, || 7.0, || 9.0, ev);
    assert_eq!(*log.borrow(), vec!["pre", "prepare:1", "set:1:7"]);
}

// 0x006a7f80: base は actor 有無より先。プレイヤー特例は return する。
#[test]
fn t6a7f80_paths() {
    let (log, ev) = collect();
    effect_trigger(false, 0, true, 2, false, 0.25, None, ev);
    assert_eq!(*log.borrow(), vec!["base"]);
    let (log, ev) = collect();
    effect_trigger(true, 1, true, 2, true, 0.25, None, ev);
    assert_eq!(*log.borrow(), vec!["base", "slot260:1", "slot224:1:0.25"]);
    let (log, ev) = collect();
    effect_trigger(true, 1, false, 0, false, 0.25, Some(3), ev);
    assert_eq!(*log.borrow(), vec!["base", "apply_fd70"]);
    let (log, ev) = collect();
    effect_trigger(true, 1, false, 0, false, 0.25, Some(4), ev);
    assert_eq!(*log.borrow(), vec!["base"]);
    let (log, ev) = collect();
    effect_trigger(true, 0, true, 2, true, 0.25, None, ev);
    assert_eq!(*log.borrow(), vec!["base"]);
}

// 0x006bacb0: 対象 actor が無ければ即return。非 actor 配置ではログとフラグ呼び出し。
#[test]
fn tbacb0_paths() {
    let mut saved = None;
    let (log, ev) = collect();
    summon(&mut saved, false, true, Some((1, true)), "n", "a", ev);
    assert!(log.borrow().is_empty());
    let mut saved = None;
    let (log, ev) = collect();
    summon(&mut saved, true, false, None, "itemname", "a", ev);
    assert_eq!(*log.borrow(), vec!["log:badform:itemname"]);
    let mut saved = None;
    let (log, ev) = collect();
    summon(&mut saved, true, true, Some((11, true)), "n", "a", ev);
    assert_eq!(saved, Some(11));
    assert_eq!(*log.borrow(), vec!["place", "set_pos", "set_disabled:0", "update3d", "link", "proc_set:1"]);
    let mut saved = None;
    let (log, ev) = collect();
    summon(&mut saved, true, true, Some((12, false)), "n", "actorname", ev);
    assert_eq!(*log.borrow(), vec!["place", "log:notactor:actorname", "flag68e0:1"]);
}

// 0x006a6120: slot450→slot520→slot39c(1,100,0)→非プレイヤーなら slot278。
#[test]
fn t6a6120_order() {
    let (log, ev) = collect();
    link_refs(false, 0.5, ev);
    assert_eq!(*log.borrow(), vec!["slot450:0.5", "slot520", "slot39c:1:100:0", "slot278"]);
    let (log, ev) = collect();
    link_refs(true, 0.5, ev);
    assert_eq!(*log.borrow(), vec!["slot450:0.5", "slot520", "slot39c:1:100:0"]);
}

fn centry(id: i32, object: i32) -> CEntry {
    CEntry { id, object, extra_head: None, has_list: false, prev_model: None, biped_model: None }
}

// 0x006a4b20 武器経路: 検索 extra→unequip 系→entry 後片付け→notify、最後に controller/active を落とす。
#[test]
fn t6a4b20_weapon() {
    let mut st = Cleanup { active: true, clear5: false, clear6: false, clear7: false, controller: Some(1), entry: Some(centry(10, 20)), entries: Default::default() };
    let (log, ev) = collect();
    let actor = CleanupActor { ready: false, process_field28: None, npc_index: None };
    cleanup_run(&mut st, Some(actor), FormKind::Weapon, Some(30), [false; 20], |_| 1, |_| None, |_| false, None, ev);
    assert_eq!(*log.borrow(), vec!["inv_b9a0:30", "unequip133e0", "equip_virtual", "count198e0:20", "entry_ce10:10", "entry_fd30:10", "free:10", "notify:1"]);
    assert!(st.entry.is_none());
    assert!(!st.active && st.controller.is_none());
    // 非アクティブなら何もしない。
    let mut st = Cleanup { active: false, clear5: false, clear6: false, clear7: false, controller: Some(1), entry: None, entries: Default::default() };
    let (log, ev) = collect();
    cleanup_run(&mut st, Some(actor), FormKind::Weapon, None, [false; 20], |_| 1, |_| None, |_| false, None, ev);
    assert!(log.borrow().is_empty());
}

// 0x006a4b20 防具経路: スロット毎に後片付けし、終了後に clear7 を落とす。
#[test]
fn t6a4b20_armor_and_final() {
    let mut entries: [Option<CEntry>; 20] = Default::default();
    entries[0] = Some(centry(10, 20));
    let mut st = Cleanup { active: true, clear5: true, clear6: false, clear7: false, controller: Some(1), entry: None, entries };
    let mut slots = [false; 20];
    slots[0] = true;
    let (log, ev) = collect();
    let actor = CleanupActor { ready: true, process_field28: Some(false), npc_index: Some(1) };
    let fin = FinalPick { sel_key: 5, selected_key: 5, detail_count: 2, task_valid: true, root_select: 99 };
    cleanup_run(&mut st, Some(actor), FormKind::Armor, None, slots, |_| 0, |_| None, |_| false, Some(fin), ev);
    assert_eq!(*log.borrow(), vec!["unequip133e0", "equip_virtual", "entry_ce10:10", "entry_fd30:10", "free:10", "task_submit", "release_model:99", "sound:ITMBoundDisappear"]);
    assert!(st.entries[0].is_none());
    assert!(!st.clear5);
}

// 0x006a0900: プロパティが無ければ作り、flags|=1。両 actor が揃わなければそこで終了。
#[test]
fn t6a0900_init() {
    let consts = EmitterConsts { f130: 1.0, f134: 2.0, f144: 3.0, f148: 4.0, f150: 5.0, f138: 6.0, f13c: 7.0, i128: 8, c1: [0.1, 0.2, 0.3], c2: [0.4, 0.5, 0.6] };
    let (log, ev) = collect();
    let out = effect_init(false, None, None, &consts, ev);
    assert_eq!(out.property_flags, 1);
    assert!(out.emitter.is_none());
    assert_eq!(*log.borrow(), vec!["node_new", "prop_new"]);
    let (log, ev) = collect();
    let first = ActorIn { skeleton: Some(3), bones: Some(Some(31)), root: 41 };
    let second = ActorIn { skeleton: None, bones: Some(None), root: 42 };
    let out = effect_init(true, Some(first), Some(second), &consts, ev);
    assert_eq!(out.bone50, Some(41)); // second 側に骨が無ければ first の root
    assert_eq!(out.bone54, Some(31));
    let em = out.emitter.unwrap();
    assert_eq!(em.f130, 1.0);
    assert_eq!(em.i128, 8);
    assert_eq!(em.c1, [0.1, 0.2, 0.3, 1.0]);
    assert_eq!(em.b175, 0);
    assert_eq!(em.b177, 1);
    assert_eq!(*log.borrow(), vec!["node_new", "attach:3", "emitter_new", "emitter_init"]);
}

// 0x006adc20: 半径は (大域係数*scale) を int 化して乗算。リストは空要素で停止。
#[test]
fn tadc20_area() {
    let mut done = false;
    let (log, ev) = collect();
    let refs = vec![
        Some(AreaRef { target: 1, actor: Some(100), eligible: 1, distance: 5.0, blocked: false }),
        Some(AreaRef { target: 2, actor: Some(200), eligible: 1, distance: 50.0, blocked: false }),
        None,
        Some(AreaRef { target: 3, actor: Some(300), eligible: 1, distance: 1.0, blocked: false }),
    ];
    area_apply(1, 10, 2.0, 1.0, None, true, Some(100), 0, 77, &refs, &mut done, |_| true, |_| true, ev);
    // radius = 10 * (int)(2.0*1.0) = 20。target1 は source 自身なので除外、target2 は距離超過、None で停止。
    assert!(log.borrow().is_empty());
    assert!(!done);
    let mut done = false;
    let (log, ev) = collect();
    let refs = vec![Some(AreaRef { target: 2, actor: Some(200), eligible: 1, distance: 5.0, blocked: false })];
    area_apply(1, 10, 2.0, 1.0, None, true, Some(100), 5, 77, &refs, &mut done, |_| true, |_| true, ev);
    assert_eq!(*log.borrow(), vec!["applied:2", "notify:77"]);
    assert!(done);
    // enabled=0 は即 return。
    let mut done = false;
    let (log, ev) = collect();
    area_apply(0, 10, 2.0, 1.0, None, false, None, 0, 77, &refs, &mut done, |_| true, |_| true, ev);
    assert!(log.borrow().is_empty());
}

// 0x006ae220: r は cap で頭打ち。閾値超は proc414、中間帯は slot468(r*2)。
#[test]
fn t6ae220_push() {
    let t = PushIn { bound_max_z: 80.0, bound_min_z: 0.0, pos: [0.0, 0.0, 0.0], av10: 1, av11: 2, rate: 3.0, name: "t".to_string() };
    let (log, ev) = collect();
    push_effect(&t, [0.0, 0.0, 0.0], 10, 4.0, 1.0, 100.0, 50.0, None, [0.0; 3], [0.0; 3], false,
        |_a, _b, _d, _x, _y, _r| 60.0, |p| p, ev);
    assert_eq!(*log.borrow(), vec!["proc414:60"]);
    let (log, ev) = collect();
    push_effect(&t, [0.0, 0.0, 0.0], 10, 4.0, 1.0, 100.0, 50.0, Some(false), [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], false,
        |_a, _b, _d, _x, _y, _r| 10.0, |p| p, ev);
    assert_eq!(*log.borrow(), vec!["slot468:20:[0.0, 1.0, 0.0]:[1.0, 0.0, 0.0]"]);
    // r<=0 は何もしない。
    let (log, ev) = collect();
    push_effect(&t, [0.0, 0.0, 0.0], 10, 4.0, 1.0, 100.0, 50.0, None, [0.0; 3], [0.0; 3], false,
        |_a, _b, _d, _x, _y, _r| -1.0, |p| p, ev);
    assert!(log.borrow().is_empty());
}

// 0x006b4c00: actor 対象は actor_found、武器対象は半径再計算、無効時は process refresh。
#[test]
fn t6b4c00_pick() {
    let (log, ev) = collect();
    let t = TargetIn { as_actor: true, is_player: false, scene: Some(SceneIn { id: 5, bound_radius: 1.0, radius_value: 0.0 }), is_actor: true, base_is_weapon: false, has_process: true };
    let out = pick_scene(false, false, Some(t), None, false, false, ev);
    assert!(out.actor_found && !out.weapon_found);
    assert_eq!(out.scene, Some(5));
    assert_eq!(*log.borrow(), vec!["reset_actor"]);
    let (log, ev) = collect();
    let t = TargetIn { as_actor: false, is_player: false, scene: Some(SceneIn { id: 6, bound_radius: 0.0, radius_value: 12.5 }), is_actor: false, base_is_weapon: true, has_process: false };
    let out = pick_scene(false, false, Some(t), None, false, false, ev);
    assert!(out.weapon_found);
    assert_eq!(out.radius, 12.5);
    assert_eq!(*log.borrow(), vec!["scene_update"]);
    let (log, ev) = collect();
    let t = TargetIn { as_actor: false, is_player: false, scene: None, is_actor: true, base_is_weapon: false, has_process: true };
    let out = pick_scene(true, false, Some(t), None, false, false, ev);
    assert_eq!(out.scene, None);
    assert_eq!(*log.borrow(), vec!["proc_refresh"]);
}

// 0x006a5010 のリスト除去: 先頭要素の除去は次ノードの内容を引き継ぐ。
#[test]
fn t6a5010_list_remove() {
    let mut nodes = vec![
        ListNode { first: Some(10), next: Some(1), destroyed: false, freed: false },
        ListNode { first: Some(20), next: Some(2), destroyed: false, freed: false },
        ListNode { first: Some(30), next: None, destroyed: false, freed: false },
    ];
    let (log, ev) = collect();
    list_remove(&mut nodes, 0, 10, ev);
    assert_eq!(nodes[0].first, Some(20));
    assert_eq!(nodes[0].next, Some(2));
    assert!(nodes[1].destroyed && nodes[1].freed);
    assert_eq!(*log.borrow(), vec!["destroy:1", "free:1"]);
    let (log, ev) = collect();
    list_remove(&mut nodes, 0, 30, ev);
    assert_eq!(nodes[0].next, None);
    assert!(nodes[2].destroyed);
    // 存在しない値は無変更。
    let (log, ev) = collect();
    list_remove(&mut nodes, 0, 999, ev);
    assert!(log.borrow().is_empty());
}

// 0x006a5010 武器経路: 装備中 extra の型条件、旧モデル使用、unequip→保存→equip→flag。
#[test]
fn t6a5010_weapon() {
    let mut st = RestoreState::default();
    let (log, ev) = collect();
    let eq = EquippedInfo { form: 50, extra: Some(ExtraInfo { ty: 2, count: 1, field04: 0, id: 60 }), old_model_count: 1, old_model: 70, old_is_weapon: true };
    restore_run(&mut st, true, FormKind::Weapon, 55, Some(eq), None, [false; 20], Default::default(), true, Some(55), true, None, ev);
    assert_eq!(*log.borrow(), vec!["use_model:70", "unequip:50", "save_weapon:50", "extra_new_add:60", "append_saved", "equip", "set_flag", "update:1", "set_weapon"]);
    assert_eq!(st.saved_weapon, Some(50));
    assert!(st.weapon_loaded);
    // extra 型が 2 で count>1 → extra は破棄される。
    let mut st = RestoreState::default();
    let (log, ev) = collect();
    let eq = EquippedInfo { form: 50, extra: Some(ExtraInfo { ty: 2, count: 3, field04: 0, id: 60 }), old_model_count: 0, old_model: 70, old_is_weapon: true };
    restore_run(&mut st, true, FormKind::Weapon, 55, Some(eq), None, [false; 20], Default::default(), true, None, false, None, ev);
    assert_eq!(*log.borrow(), vec!["unequip:50", "save_weapon:50", "equip", "equip_item", "update:1", "set_weapon"]);
    assert!(st.needs_update);
}

// 0x006a5010 防具経路とその他経路。
#[test]
fn t6a5010_armor_other() {
    let mut st = RestoreState::default();
    let mut slots = [false; 20];
    slots[1] = true;
    let mut entries: [Option<ArmorEntryInfo>; 20] = Default::default();
    entries[1] = Some(ArmorEntryInfo { form: Some(80), biped_model: Some(90), selected: Some(ExtraInfo { ty: 0, count: 1, field04: 0, id: 61 }) });
    let (log, ev) = collect();
    restore_run(&mut st, true, FormKind::Armor, 50, None, Some(1), slots, entries, true, None, false, Some(33), ev);
    assert_eq!(*log.borrow(), vec!["use_model:90", "extra_clear_flag:61", "list_remove:61", "save_entry:1", "delete_entry:1", "equip_new_extra", "equip_item", "lookup_set_flag:33"]);
    assert_eq!(st.saved_armor[1], Some(80));
    let mut st = RestoreState::default();
    let (log, ev) = collect();
    restore_run(&mut st, true, FormKind::Other, 0, None, None, [false; 20], Default::default(), true, None, false, None, ev);
    assert_eq!(*log.borrow(), vec!["clear:0"]);
}
