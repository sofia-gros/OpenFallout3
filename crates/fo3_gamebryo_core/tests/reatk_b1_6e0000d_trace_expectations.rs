// テスト期待値: 実装前に原典トレースだけから記述した。
use fo3_gamebryo_core::reatk_b1_6e0000d::m01::*;
use fo3_gamebryo_core::reatk_b1_6e0000d::m02::*;
use fo3_gamebryo_core::reatk_b1_6e0000d::m03::*;
use fo3_gamebryo_core::reatk_b1_6e0000d::m04::*;
use fo3_gamebryo_core::reatk_b1_6e0000d::m05::*;
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;
fn log() -> Log { Rc::new(RefCell::new(Vec::new())) }
fn push(l: &Log, s: &str) { l.borrow_mut().push(s.to_string()); }

// 006fef60: enabled && flags&0x800 -> 即return、副作用なし
#[test]
fn toggle_blocked_by_flag_800() {
    let l = log(); let l2 = l.clone();
    apply_enabled_toggle(true, Some(0x800), true, false,
        &mut || { push(&l2, "cur"); false },
        &mut |_| push(&l, "notify"), &mut |_| push(&l, "set"),
        &mut || { push(&l, "status"); false },
        &mut || { push(&l, "fetch"); None },
        &mut |_| { push(&l, "check"); false },
        &mut |_| push(&l, "apply"),
        &mut |a, b, c, d| { push(&l, "key"); (a + b + c + d) as u16 },
        &mut |a, b, c| { push(&l, "handle"); (a + b + c) as u32 },
        &mut |v| { push(&l, "conv"); v });
    assert!(l.borrow().is_empty());
}

// 006fef60: 状態が異なれば notify(13)->set、非大域・非status・enabled で result 経路
#[test]
fn toggle_full_path_order() {
    let l = log();
    let (a, b, c, d, e, f, g) = (l.clone(), l.clone(), l.clone(), l.clone(), l.clone(), l.clone(), l.clone());
    apply_enabled_toggle(true, None, true, false,
        &mut move || { push(&a, "cur"); false },
        &mut move |n| push(&b, &format!("notify{n}")),
        &mut move |v| push(&c, &format!("set{v}")),
        &mut move || { push(&d, "status"); false },
        &mut move || { push(&e, "fetch"); Some(7u32) },
        &mut move |k| { push(&f, &format!("check{k}")); false },
        &mut move |v| push(&g, &format!("apply{v}")),
        &mut |_, _, _, _| 25u16,
        &mut |_, _, _| 2u32,
        &mut |v| v + 100);
    assert_eq!(*l.borrow(), vec!["cur", "notify13", "settrue", "status", "fetch", "check25", "apply102"]);
}

// 006fef60: 状態一致なら何もしない（current は呼ばれる）
#[test]
fn toggle_same_state_noop() {
    let l = log(); let l2 = l.clone();
    apply_enabled_toggle(false, None, true, false,
        &mut move || { push(&l2, "cur"); false },
        &mut |_| push(&l, "notify"), &mut |_| push(&l, "set"),
        &mut || false, &mut || None, &mut |_| false, &mut |_| {},
        &mut |_, _, _, _| 0, &mut |_, _, _| 0, &mut |v| v);
    assert_eq!(*l.borrow(), vec!["cur"]);
}

// 006f8ed0: record(key,1) が先、result+object で flags|=1, use(1,1), submit, true
#[test]
fn select_hit() {
    let l = log();
    let (a, b, c, d) = (l.clone(), l.clone(), l.clone(), l.clone());
    let r = select_by_key(9,
        &mut move |k, m| push(&a, &format!("rec{k},{m}")),
        &mut move |k| { push(&b, &format!("sel{k}")); Some(Selection { result: 3, object: Some((5, 0b10)) }) },
        &mut move |id, f| push(&c, &format!("flags{id}={f}")),
        &mut move |id, x, y| push(&d, &format!("use{id},{x},{y}")),
        &mut |r| push(&l, &format!("submit{r}")));
    assert!(r);
    assert_eq!(*l.borrow(), vec!["rec9,1", "sel9", "flags5=3", "use5,1,1", "submit3"]);
}

#[test]
fn select_miss_returns_false() {
    let l = log();
    let r = select_by_key(1, &mut |_, _| {}, &mut |_| None,
        &mut |_, _| push(&l, "flags"), &mut |_, _, _| push(&l, "use"), &mut |_| push(&l, "submit"));
    assert!(!r); assert!(l.borrow().is_empty());
}

// 006e73f0: scaled 時は clock 取得→present→復元(1.0/0)、最後に color リセットと tls 復元
#[test]
fn frame_scaled_path() {
    let mut st = FrameState { tls_value: 7, scene_active: true, suppressed: false, has_target: true, scale_flag: true, time_scale: 9.0, clock_flag: false, data_id: 0, color: [1.0; 4] };
    let l = log();
    let (a, b, c, d, e, f, g, h) = (l.clone(), l.clone(), l.clone(), l.clone(), l.clone(), l.clone(), l.clone(), l.clone());
    render_frame(&mut st, 42, 42, 3, 4,
        &mut move || push(&a, "active"),
        &mut move || { push(&b, "ca"); false }, &mut move || { push(&c, "cb"); false },
        &mut move || { push(&d, "cc"); false }, &mut move || { push(&e, "b1"); false },
        &mut move || { push(&f, "b2"); false },
        &mut move || push(&g, "warm"),
        &mut move |ctx| push(&h, &format!("draw{ctx}")),
        &mut || true, &mut || 2.5f32,
        &mut |x, ctx, y| push(&l, &format!("present{x},{ctx},{y}")),
        &mut || push(&l, "finish"), &mut || push(&l, "release"), &mut || push(&l, "decref"));
    assert_eq!(st.tls_value, 7);
    assert_eq!(st.time_scale, 1.0); assert!(!st.clock_flag);
    assert_eq!(st.data_id, 42); assert_eq!(st.color, [0.0, 1.0, 1.0, 0.0]);
    assert!(!st.has_target);
    assert_eq!(*l.borrow(), vec!["active", "ca", "cb", "cc", "b1", "b2", "warm", "draw42", "present3,42,4", "finish", "release", "decref"]);
}

// 006e9720: リソース構成と wake 条件
#[test]
fn audio_new_resources_and_wake() {
    struct S { log: Log }
    impl AudioSeams for S {
        fn link_workers(&mut self) { push(&self.log, "link"); }
        fn wake_first(&mut self) { push(&self.log, "w1"); }
        fn wake_second(&mut self) { push(&self.log, "w2"); }
        fn current_thread(&mut self) -> u32 { push(&self.log, "tid"); 77 }
        fn register_thread(&mut self, id: u32) { push(&self.log, &format!("reg{id}")); }
        fn init_in_context(&mut self, ctx: i32, arg: u32) { push(&self.log, &format!("init{ctx},{arg}")); }
        fn startup_service(&mut self) { push(&self.log, "svc"); }
        fn open_menu(&mut self) { push(&self.log, "menu"); }
    }
    let l = log(); let mut s = S { log: l.clone() };
    let sys = audio_system_new(10, 20, 3, &mut s);
    assert_eq!(sys.resources[0], ResourceDesc { kind: 0x63, unit: 1, size: 0x2f7, mode: None, enabled: 0 });
    assert_eq!(sys.resources[1].mode, Some(12)); assert_eq!(sys.resources[1].enabled, 1);
    assert_eq!(sys.resources[3], ResourceDesc { kind: 0x64, unit: 1, size: 4, mode: Some(13), enabled: 0 });
    assert!(sys.secondary_present); assert_eq!(sys.thread_id, 77);
    assert_eq!((sys.argument1, sys.argument2, sys.unk14), (10, 20, 0));
    assert_eq!(sys.context_after, 11);
    assert_eq!(*l.borrow(), vec!["link", "w1", "w2", "tid", "reg77", "init13,20", "svc", "menu"]);
    // thread 数 1 以下では wake しない
    let l2 = log(); let mut s2 = S { log: l2.clone() };
    let _ = audio_system_new(0, 0, 1, &mut s2);
    assert!(!l2.borrow().iter().any(|x| x == "link"));
}

// 006f6f70: child があれば1回だけ呼ぶ
#[test]
fn forward_child_optional() {
    let l = log(); let l2 = l.clone();
    forward_child_call(Some(&mut move || push(&l2, "v475")));
    forward_child_call(None);
    assert_eq!(*l.borrow(), vec!["v475"]);
}

// fb3b0/fb460 共通: 値 -1 のときだけ inventory から補充し、allow=!check を渡す
#[test]
fn cached_value_refresh_only_when_minus_one() {
    let mut calls = 0;
    let mut v = -1.0f32;
    refresh_cached_value(&mut v, &mut || false, &mut || { calls += 1; 4.5 },
        &mut |val, allow, q1, q2| { assert_eq!((val, allow, q1, q2), (4.5, true, 11, true)); },
        &mut || 11u32, &mut || true);
    assert_eq!(calls, 1); assert_eq!(v, 4.5);
    let mut v2 = 2.0f32;
    refresh_cached_value(&mut v2, &mut || true, &mut || panic!("must not fetch"),
        &mut |val, allow, _, _| assert_eq!((val, allow), (2.0, false)),
        &mut || 0, &mut || false);
}

// 006fc9a0: flag bit11 で即return。command type>2 かつ slot 失敗時のみ後段
#[test]
fn notify_command_path() {
    let mut st = NotifyState { flagged: false, cached: None, global_flag: false };
    let l = log();
    let (a, b, c, d, e, f, g) = (l.clone(), l.clone(), l.clone(), l.clone(), l.clone(), l.clone(), l.clone());
    notify_parent_command(&mut st, false, 1.25,
        &mut move || push(&a, "s028"),
        &mut move || { push(&b, "pred"); true },
        &mut move || push(&c, "s014"),
        &mut move || push(&d, "s024"),
        &mut move || { push(&e, "cmd"); Some(CommandInfo { id: 8, ty: 5, param_state: Some(2) }) },
        &mut move |id| { push(&f, &format!("slot{id}")); false },
        &mut move |id| { push(&g, &format!("first{id}")); 1 },
        &mut |id| { push(&l, &format!("second{id}")); 2 },
        &mut |v| push(&l, &format!("timer{v}")),
        &mut |id| { push(&l, &format!("third{id}")); 9u32 },
        &mut |v| push(&l, &format!("slot2a8-{v}")),
        &mut |x, y| push(&l, &format!("apply{x},{y}")),
        &mut || push(&l, "tail"));
    assert_eq!(st.cached.map(|c| c.id), Some(8));
    assert_eq!(*l.borrow(), vec!["s028", "pred", "s014", "s024", "cmd", "slot8", "first8", "second8", "timer1.25", "third8", "slot2a8-9", "apply1,2", "tail"]);
    // flagged の場合は何も呼ばれない
    let mut st2 = NotifyState { flagged: true, cached: None, global_flag: false };
    let l2 = log();
    notify_parent_command(&mut st2, true, 0.0,
        &mut || push(&l2, "x"), &mut || true, &mut || push(&l2, "x"), &mut || push(&l2, "x"),
        &mut || None, &mut |_| false, &mut |_| 0, &mut |_| 0, &mut |_| push(&l2, "x"),
        &mut |_| 0, &mut |_| push(&l2, "x"), &mut |_, _| push(&l2, "x"), &mut || push(&l2, "tail"));
    assert!(l2.borrow().is_empty());
}

// 006f4fb0: bit8 のとき負は0クランプ、上限以上は max-1
#[test]
fn set_value_clamps() {
    let l = log();
    let run = |value: f32| {
        let (l1, l2) = (l.clone(), l.clone());
        set_actor_value_clamped(2, value, true,
            &mut |_| Some(10i32), &mut |_| 3.0f32, true,
            &mut move |av, v| push(&l1, &format!("set{av}={v}")),
            &mut || true, &mut |_| push(&l2, "proc"),
            &mut |av, old, new, flag| push(&l, &format!("notify{av},{old},{new},{flag}")));
    };
    run(-5.0); run(25.0); run(4.0);
    assert_eq!(*l.borrow(), vec![
        "set2=0", "notify2,3,0,0",
        "set2=9", "notify2,3,9,0",
        "set2=4", "notify2,3,4,0"]);
}

// fab20: key22負delta・喪失不可で即return。key16負で damage、dirty 0x100000
#[test]
fn modify_int_damage_path() {
    let l = log();
    let (a, b, c, d, e) = (l.clone(), l.clone(), l.clone(), l.clone(), l.clone());
    modify_actor_value_int(0x10, -3, Some(9), false, 0,
        &mut move |_, delta, _| { push(&a, "adj"); delta },
        &mut move |_| { push(&b, "has"); true },
        &mut move |_| { push(&c, "base"); 7.0 },
        &mut move |av, delta| push(&d, &format!("proc{av},{delta}")),
        &mut move |src, amt| push(&e, &format!("dmg{src:?},{amt}")),
        &mut |bits| push(&l, &format!("dirty{bits:x}")),
        &mut |av, before, delta, src| push(&l, &format!("fin{av},{before},{delta},{src:?}")));
    assert_eq!(*l.borrow(), vec!["adj", "has", "base", "proc16,-3", "dmgSome(9),-3", "dirty100000", "fin16,7,-3,Some(9)"]);
    let l2 = log();
    modify_actor_value_int(0x16, -1, None, false, 0,
        &mut |_, d, _| d, &mut |_| true, &mut |_| 0.0,
        &mut |_, _| push(&l2, "proc"), &mut |_, _| push(&l2, "dmg"),
        &mut |_| push(&l2, "dirty"), &mut |_, _, _, _| push(&l2, "fin"));
    assert!(l2.borrow().is_empty());
}

// f5220: float版。changed 0x800000、proc は mark の後
#[test]
fn modify_float_order() {
    let l = log();
    let (a, b, c) = (l.clone(), l.clone(), l.clone());
    modify_actor_value_float(0x10, -2.0, Some(4), 0,
        &mut || true,
        &mut move |_| { push(&a, "has"); true },
        &mut move |_| { push(&b, "old"); 8.0 },
        &mut move |av, d, mode| push(&c, &format!("mods{av},{d},{mode}")),
        &mut |src, d| push(&l, &format!("dmg{src:?},{d}")),
        &mut |bits| push(&l, &format!("mark{bits:x}")),
        &mut |av| push(&l, &format!("proc{av}")),
        &mut |av, old, d, src| push(&l, &format!("fin{av},{old},{d},{src:?}")));
    assert_eq!(*l.borrow(), vec!["has", "old", "mods16,-2,2", "dmgSome(4),-2", "mark800000", "proc16", "fin16,8,-2,Some(4)"]);
}

// fed80: queue 中は queue へ委譲して即0。node が無ければ 0 のまま終了
#[test]
fn actor_frame_queue_shortcut() {
    let l = log(); let l2 = l.clone();
    let mut st = ActorFrameState { has_process: false, process_flag: false, extra_flag: false, state_code: 0 };
    let r = update_actor_frame(true, 1, false, &mut st,
        &mut move |id, arg| push(&l2, &format!("queue{id},{arg}")),
        &mut || None, &mut |_, _, _| None,
        &mut || false, &mut || false, &mut || false,
        &mut || 0, &mut |_| None, &mut |_, _| None, &mut |_, _, _, _| None,
        &mut |_, _, _, _| push(&l, "call"), &mut |_| push(&l, "stop"));
    assert_eq!(r, 0); assert_eq!(*l.borrow(), vec!["queue1,false"]);
    let l3 = log();
    let mut st2 = ActorFrameState { has_process: true, process_flag: true, extra_flag: false, state_code: 0 };
    let r2 = update_actor_frame(false, 1, false, &mut st2,
        &mut |_, _| push(&l3, "queue"),
        &mut || None, &mut |_, _, _| None,
        &mut || false, &mut || false, &mut || false,
        &mut || 0, &mut |_| None, &mut |_, _| None, &mut |_, _, _, _| None,
        &mut |_, _, _, _| push(&l3, "call"), &mut |_| push(&l3, "stop"));
    assert_eq!(r2, 0); assert!(l3.borrow().is_empty());
}

// fecd0: 呼び出し順 first->middle->(flag時)extra->saved->second->link->finish
#[test]
fn tick_order() {
    let l = log();
    let (a, b, c, d, e, f, g, h) = (l.clone(), l.clone(), l.clone(), l.clone(), l.clone(), l.clone(), l.clone(), l.clone());
    tick_owner(1.5, true, true, true, true,
        &mut move || push(&a, "upd"),
        &mut move || { push(&b, "cache"); Some(3u32) },
        &mut move || push(&c, "res"),
        &mut move |dt| push(&d, &format!("first{dt}")),
        &mut move || push(&e, "middle"),
        &mut move |x| push(&f, &format!("extra{x}")),
        &mut move |id| push(&g, &format!("saved{id}")),
        &mut move |dt| push(&h, &format!("second{dt}")),
        &mut || push(&l, "link"), &mut || push(&l, "finish"));
    assert_eq!(*l.borrow(), vec!["upd", "cache", "res", "first1.5", "middle", "extra0", "saved3", "second1.5", "link", "finish"]);
}

// fb2e0: scale があれば result *= scale_dc。fb200 は first を先に取得し scale_d8
#[test]
fn scaled_compute_variants() {
    let r = compute_value_scaled_a(&mut -1.0f32,
        &mut || false, &mut || 6.0, &mut |v, allow, a, b, c| { assert!((v, allow, a, b, c) == (6.0, true, 1, true, false)); v * 2.0 },
        &mut || 1u32, &mut || true, &mut || false, &mut || Some(3.0));
    assert_eq!(r, 36.0);
    let order = log(); let o2 = order.clone();
    let r2 = compute_value_scaled_b(&mut 5.0f32,
        &mut move || { push(&o2, "first"); true },
        &mut || false, &mut || panic!("no fetch"),
        &mut |v, first, allow, a, b| { assert!((v, first, allow, a, b) == (5.0, true, true, 2, false)); 10.0 },
        &mut || 2u32, &mut || false, &mut || None);
    assert_eq!(r2, 10.0); assert_eq!(*order.borrow(), vec!["first"]);
}

// f39a0: other が None なら自分の input を使う
#[test]
fn member_pointer_default_input() {
    let l = log(); let l2 = l.clone();
    let v = member_value(None, 11,
        &mut move |input, idx| { push(&l2, &format!("get{input},{idx}")); 20 },
        &mut |item| item + 1, &mut |item| (item * 10) as i32);
    assert_eq!(v, 210);
    assert_eq!(*l.borrow(), vec!["get11,0"]);
}

// fad30: modified は 0x200000 で damaged の後
#[test]
fn modify_int_alt_order() {
    let l = log();
    let (a, b, c, d) = (l.clone(), l.clone(), l.clone(), l.clone());
    modify_actor_value_int_alt(16, -1, Some(2), 0,
        &mut move || { push(&a, "allowed"); true },
        &mut move |_, delta, _| { push(&b, "adj"); delta },
        &mut move |_| { push(&c, "has"); false },
        &mut move |_| { push(&d, "val"); 0.0 },
        &mut |av, delta| push(&l, &format!("recv{av},{delta}")),
        &mut |src, amt| push(&l, &format!("dmg{src:?},{amt}")),
        &mut |bits| push(&l, &format!("mod{bits:x}")),
        &mut |av, prev, delta, src| push(&l, &format!("fin{av},{prev},{delta},{src:?}")));
    assert_eq!(*l.borrow(), vec!["adj", "has", "recv16,-1", "dmgSome(2),-1", "mod200000", "fin16,0,-1,Some(2)"]);
}

// f99e0: game なしでも global は 0 に。param2=false で timescale 復元
#[test]
fn end_session_paths() {
    let mut g = GameState { present: true, flag74: false, flag75: true, flag76: false, inner_active: true, has_result: true };
    let l = log();
    let (a, b, c, d) = (l.clone(), l.clone(), l.clone(), l.clone());
    let mut global = Some(());
    let mut ts = 0.0f32;
    end_game_session(1, 0, &mut global, &mut g, &mut ts, 3.25,
        &mut move |v| push(&a, &format!("setres{v}")),
        &mut move |v| push(&b, &format!("seta{v}")),
        &mut move |v| push(&c, &format!("setb{v}")),
        &mut move |p1, p2, p3, p4, p5| push(&d, &format!("notify{p1},{p2},{p3},{p4},{p5}")));
    assert!(global.is_none()); assert_eq!(ts, 3.25);
    assert!(!g.flag75 && g.flag74 && !g.flag76);
}

// f50c0: context の seam 値 * table value * value
#[test]
fn scaled_table_value_test() {
    let v = scaled_table_value(2.0, 999, 55, &mut |id| { assert_eq!(id, 999); 4.0 }, &mut |ctx, kind, tv| { assert_eq!((ctx, kind), (55, 16)); assert_eq!(tv, 4.0); 3.0 });
    assert_eq!(v, 6.0);
}
