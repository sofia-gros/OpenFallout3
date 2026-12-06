//! m08 のテスト。期待値は実装前に原典トレースだけから書いた。
use crate::reatk_b1_420000::m08::*;

#[test]
fn fill_slots_trace() {
    let mut slots = [0i32; 20];
    fill_slots(&mut slots, 6, &mut |i| i % 2 == 0, &mut |i| (i as i32) * 10);
    // state が 6 でも走査自体は行われ、代入だけが抑止される原典条件だが
    // ここでは state=6 なので全て 0 のまま
    assert_eq!(slots, [0; 20]);
    let mut slots2 = [0i32; 20];
    fill_slots(&mut slots2, 5, &mut |i| i % 2 == 0, &mut |i| (i as i32) * 10);
    assert_eq!(slots2[0], 0);
    assert_eq!(slots2[2], 20);
    assert_eq!(slots2[3], 0);
    assert_eq!(slots2[18], 180);
}

#[test]
fn forward_pairs_trace() {
    let mut first = [0u32; 20];
    let mut second = [0u32; 20];
    first[1] = 10;
    second[1] = 20;
    second[3] = 40;
    let mut calls: Vec<(u32, u32, i32)> = Vec::new();
    let mut released: Vec<u32> = Vec::new();
    forward_pairs(&first, &second, 99, &mut |a, b, i| calls.push((a, b, i)), &mut |f| released.push(f));
    assert_eq!(calls, vec![(10, 20, 1), (0, 40, 3)]);
    assert_eq!(released, vec![99]);
}

#[test]
fn activate_or_release_trace() {
    // 実行分岐: type!=6, ref あり, scene でない
    let mut o = ActivateObj { kind: 5, refr: 7, item: 11, ref_argument: 3 };
    let mut ev: Vec<(&str, u32)> = Vec::new();
    activate_or_release(&mut o, &mut |kind, v| ev.push((kind, v)), &mut |_| false, &mut |_| 1);
    assert_eq!(ev, vec![("attach", 11), ("dispatch", 3), ("activate", 1)]);
    assert_eq!(o.item, 11);
    // 解放分岐: type==6。参照数が 0 になれば destroy、item は 0 へ
    let mut o2 = ActivateObj { kind: 6, refr: 7, item: 11, ref_argument: 3 };
    let mut ev2: Vec<(&str, u32)> = Vec::new();
    activate_or_release(&mut o2, &mut |kind, v| ev2.push((kind, v)), &mut |_| panic!("no scene"), &mut |_| 0);
    assert_eq!(ev2, vec![("dec", 11), ("destroy", 11)]);
    assert_eq!(o2.item, 0);
    // 参照数が 0 でなければ destroy なし
    let mut o3 = ActivateObj { kind: 6, refr: 0, item: 11, ref_argument: 0 };
    let mut ev3: Vec<(&str, u32)> = Vec::new();
    activate_or_release(&mut o3, &mut |kind, v| ev3.push((kind, v)), &mut |_| panic!("no scene"), &mut |_| 2);
    assert_eq!(ev3, vec![("dec", 11)]);
    assert_eq!(o3.item, 0);
}

#[test]
fn process_actors_trace() {
    let actors = crate::reatk_b1_420000::chain::Chain::from_items(vec![1, 2, 0]);
    let mut ev: Vec<(&str, u32)> = Vec::new();
    let mut o = ProcessObj { field_10: 0x00030000, field_0c: 0, has_unk28: true };
    process_actors(
        &mut o,
        Some(&actors),
        &mut |kind, v| ev.push((kind, v)),
        &mut || true,
        &mut || false,
        &mut |a| if a == 1 { 4 } else { 9 },
    );
    // actor1 の ctrl が 4 なので呼び出し。(0x00030000 >> 16) = 3 が第 1 引数相当として記録される
    assert_eq!(
        ev,
        vec![("guard", 0), ("v030", 0), ("ctrl_call", 3), ("v02c", 0), ("v028", 0)]
    );
    assert_eq!(o.field_0c, 5);
}

#[test]
fn finish_task_trace() {
    let mut counts = vec![Counts { a4: 10, a0: 1 }];
    let mut holder = TaskHolder { counts: 1 };
    let mut o = TaskObj { task: Some(1), refr: 7, holder: 1 };
    let mut tasks = vec![Task { field_c: 0 }];
    let mut ev: Vec<(&str, u32)> = Vec::new();
    finish_task(
        &mut o,
        &mut tasks,
        &mut holder,
        &mut counts,
        100,
        200,
        &mut |kind, v| ev.push((kind, v)),
        &mut |_| 0,
        &mut |c| c.a4 -= 1,
        &mut |_| true,
    );
    assert_eq!(tasks[0].field_c, 6);
    assert_eq!(o.refr, 0);
    assert_eq!(counts[0].a4, 9);
    // a0 は 1 減って 0（負にはならない）
    assert_eq!(counts[0].a0, 0);
    assert_eq!(
        ev,
        vec![("call", 100), ("call_b", 200), ("holder_set", 7), ("dec_ref", 7), ("delete", 7), ("holder_reset", 0), ("notify", 1), ("check_holder", 1)]
    );
}

#[test]
fn ensure_loaded_trace() {
    let mut ev: Vec<&str> = Vec::new();
    let mut o = LoadOwner { resource_form: 55, tag: 9, object: 0 };
    let ok = ensure_loaded(&mut o, &mut |kind, _v| ev.push(kind), &mut |_, _| true, &mut |_| true, &mut |_| false, &mut |_| 88);
    assert!(ok);
    assert_eq!(o.object, 88);
    assert_eq!(ev, vec!["scope", "check_form", "check_res", "loaded", "create", "init_obj"]);
    // フォーム確認が失敗すれば false で、result は立たない
    let mut ev2: Vec<&str> = Vec::new();
    let mut o2 = LoadOwner { resource_form: 55, tag: 9, object: 0 };
    let ok2 = ensure_loaded(&mut o2, &mut |kind, _v| ev2.push(kind), &mut |_, _| false, &mut |_| panic!("no"), &mut |_| panic!("no"), &mut |_| panic!("no"));
    assert!(!ok2);
    assert_eq!(ev2, vec!["scope", "check_form"]);
}

#[test]
fn setup_geometry_trace() {
    let mut datas = vec![GeomData { f38: 0, f39: 0 }];
    let mut ev: Vec<(&str, u32)> = Vec::new();
    setup_geometry(
        1,
        &mut datas,
        &mut |kind, v| ev.push((kind, v)),
        &mut |_| 1,
        &mut |_| 1,
        &mut |_, _| 3,
        &mut |_| 10,
    );
    assert_eq!(datas[0].f38, 0x11);
    assert_eq!(datas[0].f39, 1);
    assert_eq!(
        ev,
        vec![("create", 0), ("data_method", 0x4000), ("finalize", 1), ("get_prop", 3), ("get_prop", 3), ("get_prop", 3), ("set_flag", 0x2000), ("set_flag", 0x400000), ("v34", 1)]
    );
    // プロパティが無ければ set_flag なしで v34
    let mut datas2 = vec![GeomData { f38: 0, f39: 0 }];
    let mut ev2: Vec<(&str, u32)> = Vec::new();
    setup_geometry(1, &mut datas2, &mut |kind, v| ev2.push((kind, v)), &mut |_| 1, &mut |_| 1, &mut |_, _| 0, &mut |_| 0);
    assert_eq!(ev2, vec![("create", 0), ("data_method", 0x4000), ("finalize", 1), ("get_prop", 3), ("v34", 1)]);
    // ref が作れなければ即戻る
    let mut ev3: Vec<(&str, u32)> = Vec::new();
    let mut datas3 = vec![GeomData { f38: 0, f39: 0 }];
    setup_geometry(1, &mut datas3, &mut |kind, v| ev3.push((kind, v)), &mut |_| 0, &mut |_| panic!("no"), &mut |_, _| panic!("no"), &mut |_| panic!("no"));
    assert_eq!(ev3, vec![("create", 0)]);
}

#[test]
fn actor_task_trace() {
    let mut flag = false;
    let mut ev: Vec<&str> = Vec::new();
    actor_task(7, 999, &mut flag, &mut |kind, _a| ev.push(kind), &mut |_| false, &mut |_| true);
    assert_eq!(ev, vec!["vfn", "call_flagged", "process"]);
    assert!(!flag); // 保存された値へ戻る
    // プレイヤーならフラグは立たない（call_flagged は条件確認シームの結果次第）
    let mut ev2: Vec<&str> = Vec::new();
    let mut flag2 = false;
    actor_task(999, 999, &mut flag2, &mut |kind, _a| ev2.push(kind), &mut |_| panic!("no check"), &mut |_| false);
    assert_eq!(ev2, vec!["vfn", "process"]);
    assert!(!flag2);
}

#[test]
fn mode_ctor_trace() {
    let mut ev: Vec<(&str, i32)> = Vec::new();
    let x = ModeCtor::new(500, 600, 2, &mut |kind, v| ev.push((kind, v)));
    assert_eq!(x.base_arg, 600);
    assert_eq!(x.field_34, 2);
    assert_eq!(ev, vec![("set_name", 500), ("set_value", 3)]);
    let y = ModeCtor::new(500, 600, 9, &mut |_, _| {});
    assert_eq!(y.field_34, 9);
    let mut ev3: Vec<(&str, i32)> = Vec::new();
    ModeCtor::new(500, 600, 0, &mut |kind, v| ev3.push((kind, v)));
    assert_eq!(ev3, vec![("set_name", 500), ("set_value", 1)]);
    let mut ev4: Vec<(&str, i32)> = Vec::new();
    ModeCtor::new(500, 600, 1, &mut |kind, v| ev4.push((kind, v)));
    assert_eq!(ev4, vec![("set_name", 500), ("set_value", 0)]);
}

#[test]
fn queued_file_load_trace() {
    // 既に読み込み済みなら即戻る
    let mut o = QueuedFileLoad { name: "a.nif".into(), priority: 3, context: 1, loaded_file: 0 };
    let mut ev: Vec<&str> = Vec::new();
    queued_file_load(&mut o, &mut |kind, _v| ev.push(kind), &mut |_| 55, &mut |_, _| panic!("no open"), &mut |_, _| panic!("no create"));
    assert_eq!(o.loaded_file, 55);
    assert_eq!(ev, vec!["context", "get_loaded"]);
    // ファイルが開ければ登録オブジェクトを作る
    let mut o2 = QueuedFileLoad { name: "a.nif".into(), priority: 3, context: 1, loaded_file: 0 };
    let mut ev2: Vec<&str> = Vec::new();
    queued_file_load(&mut o2, &mut |kind, _v| ev2.push(kind), &mut |_| 0, &mut |_, _| 66, &mut |_, _| 77);
    assert_eq!(o2.loaded_file, 77);
    assert_eq!(ev2, vec!["context", "get_loaded", "open", "create"]);
    // 開けなければエラー
    let mut o3 = QueuedFileLoad { name: "a.nif".into(), priority: 3, context: 1, loaded_file: 0 };
    let mut ev3: Vec<&str> = Vec::new();
    queued_file_load(&mut o3, &mut |kind, _v| ev3.push(kind), &mut |_| 0, &mut |_, _| 0, &mut |_, _| panic!("no create"));
    assert_eq!(ev3, vec!["context", "get_loaded", "open", "error"]);
}

#[test]
fn pair_ref_ctor_trace() {
    let x = PairRefCtor::new(11, 22);
    assert_eq!(x.base_first, 0);
    assert_eq!(x.base_second, 5);
    assert_eq!(x.a, 11);
    assert_eq!(x.b, 22);
}

#[test]
fn release_out_trace() {
    let mut outs = vec![OutObj { f0c: 1, f10: 3 }];
    let mut ev: Vec<(&str, u32)> = Vec::new();
    let mut o = ReleaseOutOwner { unk2c: 0 };
    release_out(&mut o, &mut outs, 1, true, None, &mut |kind, v| ev.push((kind, v)), &mut |_| Some(1u32));
    // f10 が 3→2 へ減り、f0c+f10 = 3 != 0 なので解放しない
    assert_eq!(outs[0].f10, 2);
    assert!(ev.is_empty());
    // 合計が 0 になれば解放する
    let mut outs2 = vec![OutObj { f0c: 0, f10: 1 }];
    let mut ev2: Vec<(&str, u32)> = Vec::new();
    let mut o2 = ReleaseOutOwner { unk2c: 0 };
    release_out(&mut o2, &mut outs2, 1, true, None, &mut |kind, v| ev2.push((kind, v)), &mut |_| Some(1u32));
    assert_eq!(ev2, vec![("v05", 1), ("destroy", 1), ("free", 1)]);
    // 大域フラグが立っていれば unk2c=1 で戻る
    let mut outs3 = vec![OutObj { f0c: 0, f10: 0 }];
    let mut o3 = ReleaseOutOwner { unk2c: 0 };
    let mut ev3: Vec<(&str, u32)> = Vec::new();
    release_out(&mut o3, &mut outs3, 1, true, Some(0b110), &mut |kind, v| ev3.push((kind, v)), &mut |_| Some(1u32));
    assert_eq!(o3.unk2c, 1);
    assert!(ev3.is_empty());
    // v02 が失敗すれば即戻る
    let mut outs4 = vec![OutObj { f0c: 0, f10: 0 }];
    let mut o4 = ReleaseOutOwner { unk2c: 0 };
    release_out(&mut o4, &mut outs4, 1, true, None, &mut |_, _| panic!("no"), &mut |_| None);
    assert_eq!(o4.unk2c, 0);
}
