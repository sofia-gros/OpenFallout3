//! CG00 (ニューゲーム出産シーン) のクエスト進行回帰テスト。
//!
//! オーナー実機で確認された「出産シーンが暗転ループして進まない」不具合の
//! 回帰防止。原因は 2 つのストア断絶だった:
//! 1. ステージ Result Script (テキスト経路) が書くクエストスクリプト変数
//!    (`set CG00.timer to ...`) が名前キーストアにしか入らず、SCDA で動く
//!    クエストスクリプト本体が読むインスタンスストアへ届かなかった。
//! 2. SCDA 経由の SetStage が積む Result Script の遅延キュー
//!    (`pending_stage_scripts`) を誰も消化しておらず、ステージ 6 以降の
//!    Result Script (タイマー再装填) が実行されなかった。
//!
//! 正典: Fallout3.esm の CG00 クエスト定義および CG00SCRIPT 実物。
//! - ステージ 5 Result: `set CG00.timer to .01 / set CG00.runTimer to 1`
//! - クエストスクリプト GameMode: runTimer 中は timer を減算し、尽きたら
//!   ステージ番号に応じて setstage する (5→6, 6→8, 8→9, 9→10, ...)。
//! - ステージ 6/8/9 の Result が次の timer を再装填する (10 秒 / 2 秒 / 7.5 秒)。
//!
//! 実 ESM が無い環境ではスキップする (real_esm_test.rs と同じ方式)。

use fo3_esm::records::scpt::{ScriptHeader, ScriptLocalVar, ScriptType};
use fo3_esm::{EsmMasterContext, EsmReader, FormId, QuestRecord, ScptRecord};
use fo3_script::{EventDispatcher, GameEvent, ScriptVm};
use std::path::Path;

const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";

#[test]
fn cg00_birth_scene_progresses_through_timer_chain() {
    let path = Path::new(ESM_PATH);
    if !path.exists() {
        eprintln!("Fallout3.esm が無いためスキップ: {:?}", path);
        return;
    }
    let mut reader = EsmReader::open(path).expect("open esm");
    let master = EsmMasterContext::load_from_reader(&mut reader).expect("load master");

    let mut vm = ScriptVm::new();
    vm.initialize_from_master(&master);
    // ビューアの setup_scripts_for_cell と同じく PACK の EDID を解決可能にする
    // (ステージ Result Script の player.addscriptpackage が対象)。
    for (form_id, pack) in &master.pack_map {
        if let Some(edid) = &pack.editor_id {
            vm.edid_map.insert(edid.to_ascii_uppercase(), *form_id);
        }
    }
    let mut dispatcher = EventDispatcher::new();
    dispatcher.register_all_scripts(&master.script_map);

    let cg00 = FormId(0x0001F388);
    let cg00_script = FormId(0x0003A17C);

    // ビューア初期化と同じ経路 (init.rs: vm.set_stage(quest, 0))
    vm.set_stage(cg00, 0);
    assert_eq!(vm.get_stage(cg00), 5, "初期化でステージ 5 へ進むこと");

    // 修正 1 の検証: ステージ 5 Result の `set CG00.timer/runTimer` が
    // SCDA インスタンス (クエストスクリプトが読む実ストア) へ届くこと。
    // SLSD: timer = index 1, runTimer = index 2 (CG00SCRIPT 実物)。
    let inst = vm
        .scda_instances
        .get(&(cg00_script, cg00))
        .expect("ブリッジが SCDA インスタンスを生成すること");
    assert!(
        (inst.get(1).as_num() - 0.01).abs() < 0.001,
        "timer が SCDA 側へ同期されること: {:?}",
        inst.vars
    );
    assert_eq!(
        inst.get(2).as_num(),
        1.0,
        "runTimer が SCDA 側へ同期されること: {:?}",
        inst.vars
    );

    // GameMode を dt=0.1 で駆動し、タイマー連鎖でステージが進むことを見る。
    // 正典の所要時間: 5→6 は 0.01 秒、6→8 は 10 秒、8→9 は 2 秒、9→10 は 7.5 秒。
    let mut transitions: Vec<(u32, u32)> = Vec::new(); // (frame, stage)
    let mut last = vm.get_stage(cg00);
    let mut reached_10_at = None;
    for frame in 0..400u32 {
        vm.delta_time = 0.1;
        dispatcher.push_event(GameEvent::GameMode);
        dispatcher.process_queue(&mut vm).expect("process");
        let s = vm.get_stage(cg00);
        if s != last {
            transitions.push((frame, s));
            last = s;
            if s == 10 {
                reached_10_at = Some(frame);
                break;
            }
        }
    }

    let stages: Vec<u32> = transitions.iter().map(|&(_, s)| s).collect();
    assert_eq!(
        stages,
        vec![6, 8, 9, 10],
        "ステージは正典の順序で進むこと (遷移: {:?})",
        transitions
    );

    // 各区間がタイマー満了まで待つこと (Result Script の再装填が効いている)。
    let frame_of = |stage: u32| transitions.iter().find(|&&(_, s)| s == stage).unwrap().0;
    assert!(
        frame_of(8) - frame_of(6) >= 80,
        "6→8 は 10 秒タイマーを待つこと (遷移: {:?})",
        transitions
    );
    assert!(
        frame_of(9) - frame_of(8) >= 10,
        "8→9 は 2 秒タイマーを待つこと (遷移: {:?})",
        transitions
    );
    assert!(
        frame_of(10) - frame_of(9) >= 60,
        "9→10 は 7.5 秒タイマーを待つこと (遷移: {:?})",
        transitions
    );
    assert!(reached_10_at.is_some(), "ステージ 10 へ到達すること");

    let history = vm.quest_manager.stage_history.get(&cg00).unwrap();
    for st in [0u16, 5, 6, 8, 9, 10] {
        assert!(history.contains(&st), "ステージ {} が履歴にあること", st);
    }
}

/// 修正 1 の単体検証 (実 ESM 不要): テキスト経路の `set <Quest>.<Var>` が
/// クエスト付属スクリプトの SCDA インスタンスへ同期されること。
#[test]
fn text_set_quest_variable_bridges_to_scda_instance() {
    let quest_id = FormId(0x1111);
    let script_id = FormId(0x2222);

    let mut vm = ScriptVm::new();
    let mut quest = QuestRecord {
        form_id: quest_id,
        editor_id: "TQ".to_string(),
        ..Default::default()
    };
    quest.script_form_id = Some(script_id);
    vm.quest_manager.register_quest(quest);
    vm.scripts.insert(
        script_id,
        ScptRecord {
            form_id: script_id,
            edid: "TQSCRIPT".to_string(),
            header: ScriptHeader {
                ref_count: 0,
                compiled_size: 0,
                variable_count: 2,
                script_type: ScriptType::Quest,
                flags: 0,
            },
            bytecode: Vec::new(),
            source_text: None,
            local_vars: vec![
                ScriptLocalVar {
                    index: 1,
                    var_type: 1,
                    name: "timer".to_string(),
                },
                ScriptLocalVar {
                    index: 2,
                    var_type: 0,
                    name: "runTimer".to_string(),
                },
            ],
            ref_objects: Vec::new(),
            ref_vars: Vec::new(),
        },
    );

    vm.execute_block(
        &[
            "set TQ.timer to 0.25".to_string(),
            "set TQ.runTimer to 1".to_string(),
        ],
        None,
    )
    .expect("execute result script fragment");

    // 名前キーストア (従来経路) にも書かれる
    assert_eq!(
        vm.quest_manager.get_quest_variable(quest_id, "timer"),
        Some(0.25)
    );
    // SCDA インスタンスへ同期される (本修正の要)
    let inst = vm
        .scda_instances
        .get(&(script_id, quest_id))
        .expect("ブリッジが SCDA インスタンスを生成すること");
    assert_eq!(inst.get(1).as_num(), 0.25);
    assert_eq!(inst.get(2).as_num(), 1.0);

    // 読み出しは SCDA インスタンス優先: SCDA 側で進んだ値をテキスト側が読める
    vm.scda_instances
        .get_mut(&(script_id, quest_id))
        .unwrap()
        .set(1, fo3_script::scda::Value::Num(9.0));
    assert_eq!(vm.get_quest_script_variable(quest_id, "timer"), Some(9.0));
}

/// 修正 2 の単体検証 (実 ESM 不要): 遅延キューは GameMode 1 回につき
/// 1 件だけ消化されること。
#[test]
fn pending_stage_scripts_drain_one_per_gamemode() {
    let quest_id = FormId(0x3333);

    let mut vm = ScriptVm::new();
    vm.quest_manager.register_quest(QuestRecord {
        form_id: quest_id,
        editor_id: "DQ".to_string(),
        ..Default::default()
    });
    vm.pending_stage_scripts
        .push_back((quest_id, 10, "set DQ.marker to 1".to_string()));
    vm.pending_stage_scripts
        .push_back((quest_id, 20, "set DQ.marker to 2".to_string()));

    let mut dispatcher = EventDispatcher::new();

    dispatcher.push_event(GameEvent::GameMode);
    dispatcher.process_queue(&mut vm).expect("process");
    assert_eq!(
        vm.quest_manager.get_quest_variable(quest_id, "marker"),
        Some(1.0),
        "1 回目の GameMode で先頭の 1 件だけ実行されること"
    );
    assert_eq!(vm.pending_stage_scripts.len(), 1);

    dispatcher.push_event(GameEvent::GameMode);
    dispatcher.process_queue(&mut vm).expect("process");
    assert_eq!(
        vm.quest_manager.get_quest_variable(quest_id, "marker"),
        Some(2.0),
        "2 回目の GameMode で次の 1 件が実行されること"
    );
    assert!(vm.pending_stage_scripts.is_empty());
}
