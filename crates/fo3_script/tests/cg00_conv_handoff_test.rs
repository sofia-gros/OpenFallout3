//! CG00 ステージ 22 以降の会話受け渡し (Dad → Mom) の回帰テスト。
//!
//! オーナー実機撮影 第3回 (2026-12-16, build 18d8115) で確定した
//! 「性別選択後に会話チェーンが止まり画面が凍結する」不具合の再現。
//! 実機ログ (evidence/2026-12-16/run3/fo3_game.log) の経過:
//! 1. ステージ 20 (CHOOSE SEX) でボタン 0 → ステージ 22。
//!    ステージ 22 Result Script が `CG00DadREF.doTalk` を 1 にする。
//! 2. Dad の INFO 0x0001F386 が選択・再生され、字幕が終了する。
//! 3. その INFO の Result Script が実行される:
//!    `set CG00DadREF.doTalk to 0 / set CG00MomREF.doTalk to 1`。
//! 4. 以後、Mom の INFO 選択が一切起きず約 15,000 フレーム
//!    ハートビートのみ (進行フリーズ)。
//!
//! Dad の doTalk はクエストステージ Result Script (テキスト経路) から
//! 書かれて発火したのに、Mom の doTalk は INFO Result Script
//! (SoundEngine が `execute_result_script` で実行) から書かれて
//! 発火しない、という非対称が切り分けの軸。本テストは実 ESM を使い、
//! 本番と同じ入口 (ステージ Result の遅延消化 → オブジェクト
//! スクリプト GameMode の doTalk ポーリング → SayTo → SoundEngine と
//! 同じ `execute_result_script` での INFO 終了スクリプト実行) で
//! チェーンを通し、Mom の SayTo が say_queue へ積まれることを保証する。
//!
//! 実 ESM が無い環境ではスキップする (cg00_dad_talk_test と同じ方式)。

use fo3_esm::{EsmMasterContext, EsmReader, FormId};
use fo3_script::{EventDispatcher, GameEvent, ScriptVm};
use std::path::Path;

const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";

const CG00: FormId = FormId(0x0001F388);
const DAD_REF: FormId = FormId(0x000290A7);
const DAD_BASE: FormId = FormId(0x000290A6);
const MOM_REF: FormId = FormId(0x0005EDE0);
const MOM_BASE: FormId = FormId(0x0005EDDF);
const DAD_SPEECH_HEX: &str = "0001F378";
const MOM_SPEECH_HEX: &str = "0002CB97";
const DAD_BOY_INFO: FormId = FormId(0x0001F386);

/// 1 フレーム分 (dt 秒) の GameMode 駆動。
fn run_frame(vm: &mut ScriptVm, dispatcher: &mut EventDispatcher, dt: f32) {
    vm.delta_time = dt;
    dispatcher.push_event(GameEvent::GameMode);
    dispatcher.process_queue(vm).expect("process queue");
}

/// say_queue に (話者, トピック) が積まれるまで最大フレーム数だけ回す。
fn wait_for_say(
    vm: &mut ScriptVm,
    dispatcher: &mut EventDispatcher,
    speaker: FormId,
    topic_hex: &str,
    max_frames: u32,
) -> bool {
    for _ in 0..max_frames {
        if vm
            .say_queue
            .iter()
            .any(|(s, t)| *s == Some(speaker) && t == topic_hex)
        {
            return true;
        }
        run_frame(vm, dispatcher, 0.1);
    }
    vm.say_queue
        .iter()
        .any(|(s, t)| *s == Some(speaker) && t == topic_hex)
}

#[test]
fn cg00_stage22_dad_to_mom_handoff_fires() {
    let path = Path::new(ESM_PATH);
    if !path.exists() {
        eprintln!("Fallout3.esm が無いためスキップ: {:?}", path);
        return;
    }
    let mut reader = EsmReader::open(path).expect("open esm");
    let master = EsmMasterContext::load_from_reader(&mut reader).expect("load master");

    let mut vm = ScriptVm::new();
    vm.initialize_from_master(&master);
    for (form_id, pack) in &master.pack_map {
        if let Some(edid) = &pack.editor_id {
            vm.edid_map.insert(edid.to_ascii_uppercase(), *form_id);
        }
    }
    // 本番 setup_scripts_for_cell と同じ REFR EDID 登録
    vm.edid_map.insert("CG00DADREF".to_string(), DAD_REF);
    vm.edid_map.insert("CG00MOMREF".to_string(), MOM_REF);
    vm.refr_base_map.insert(DAD_REF, DAD_BASE);
    vm.refr_base_map.insert(MOM_REF, MOM_BASE);

    // 本番と同じ付着規則: NPC ベースの SCRI を配置参照へ付着する
    let dad_script = master
        .npc_map
        .get(&DAD_BASE)
        .and_then(|npc| npc.script)
        .expect("Dad ベース NPC にスクリプトがあること");
    let mom_script = master
        .npc_map
        .get(&MOM_BASE)
        .and_then(|npc| npc.script)
        .expect("Mom ベース NPC にスクリプトがあること");
    eprintln!("dad_script={:?} mom_script={:?}", dad_script, mom_script);

    let mut dispatcher = EventDispatcher::new();
    dispatcher.register_all_scripts(&master.script_map);
    dispatcher.attach_script(DAD_REF, dad_script);
    dispatcher.attach_script(MOM_REF, mom_script);
    vm.attached_scripts.insert(DAD_REF, dad_script);
    vm.attached_scripts.insert(MOM_REF, mom_script);

    // --- ステージ 20 → ボタン 0 → ステージ 22 ---
    vm.set_stage(CG00, 20);
    // ステージ 20 Result の消化とメッセージ表示側の安定に数フレーム
    for _ in 0..5 {
        run_frame(&mut vm, &mut dispatcher, 0.1);
    }
    vm.set_button_pressed(0);
    let mut reached22 = false;
    for _ in 0..200 {
        run_frame(&mut vm, &mut dispatcher, 0.1);
        if vm.get_stage(CG00) == 22 {
            reached22 = true;
            break;
        }
    }
    assert!(reached22, "ボタン 0 でステージ 22 へ進むこと");

    // --- ステージ 22 Result: Dad の doTalk が立ち、SayTo が積まれる ---
    let dad_say = wait_for_say(&mut vm, &mut dispatcher, DAD_REF, DAD_SPEECH_HEX, 300);
    eprintln!(
        "dad doTalk={:?} say_queue={:?}",
        vm.get_attached_script_variable(DAD_REF, "doTalk"),
        vm.say_queue
    );
    assert!(
        dad_say,
        "ステージ 22 Result の doTalk で Dad の SayTo が積まれること: {:?}",
        vm.say_queue
    );
    vm.say_queue
        .retain(|(s, t)| !(*s == Some(DAD_REF) && t == DAD_SPEECH_HEX));

    // --- Dad の INFO 終了: SoundEngine と同じ入口で Result Script 実行 ---
    let dad_info = master
        .topic_map
        .values()
        .flat_map(|(_, infos)| infos.iter())
        .find(|info| info.form_id == DAD_BOY_INFO)
        .expect("INFO 0x0001F386 が実データにあること");
    let result_src = dad_info
        .result_script_source
        .clone()
        .expect("INFO 0x0001F386 に Result Script があること");
    eprintln!("dad info result script:\n{}", result_src);
    vm.execute_result_script(&result_src, None)
        .expect("INFO Result Script の実行");

    // 書き込みの到達確認 (切り分け): Mom の SCDA インスタンスで
    // doTalk が 1 になっていること
    let mom_dotalk = vm.get_attached_script_variable(MOM_REF, "doTalk");
    eprintln!("mom doTalk after INFO result: {:?}", mom_dotalk);
    assert_eq!(
        mom_dotalk,
        Some(1.0),
        "INFO Result Script の set CG00MomREF.doTalk to 1 が \
         Mom の SCDA インスタンスへ届くこと"
    );

    // --- Mom の GameMode ポーリングで SayTo が積まれること ---
    let mom_say = wait_for_say(&mut vm, &mut dispatcher, MOM_REF, MOM_SPEECH_HEX, 600);
    eprintln!(
        "mom doTalk={:?} say_queue={:?}",
        vm.get_attached_script_variable(MOM_REF, "doTalk"),
        vm.say_queue
    );
    assert!(
        mom_say,
        "Mom の doTalk で CG00MomSpeech の SayTo が say_queue へ積まれること: {:?}",
        vm.say_queue
    );
}
