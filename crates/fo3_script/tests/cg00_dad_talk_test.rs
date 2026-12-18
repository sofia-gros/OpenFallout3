//! CG00 ステージ 10 以降の Dad 会話開始チェーンの回帰テスト。
//!
//! オーナー実機 (2026-12-15, build 2f44992) で確認された「ステージ 10 で
//! 進行もアニメーションも止まる」不具合の回帰防止。原因は 3 つの断絶:
//! 1. ステージ 10 Result Script (テキスト経路) の
//!    `set CG00DadREF.doTalk to 1` が互換ストアにしか届かず、SCDA で動く
//!    Dad のオブジェクトスクリプト (SCPT 0x0002C9F6) の GameMode が
//!    読むインスタンスストアへ届かなかった。
//! 2. SCDA ディスパッチに SayTo (idx 52) のアームが無く、doTalk を
//!    読めても seam に落ちて台詞が始まらなかった。
//! 3. AddScriptPackage 要求の解決が EDID 一致のみで、SCDA / 関数経路が
//!    積む FormID 16 進文字列 ("00038EA3") を解決できなかった
//!    (消費側の検証は fo3_engine の package テスト側)。
//!
//! 正典 (すべて Fallout3.esm 実データ):
//! - QUST 0x0001F388 (CG00) ステージ 10 Result Script:
//!   `set CG00DadREF.doTalk to 1 / set CG00DadREF.timer to 0 /
//!    player.addscriptpackage CG00PlayerSection1`
//! - SCPT 0x0002C9F6 (CG00DadSCRIPT, NPC 0x000290A6 の SCRI) GameMode:
//!   doTalk==1 かつ talking==0 で timer 減算、尽きたら
//!   `SayTo player CG00DadSpeech 1` して talking=1。
//! - SCPT 0x000274BE (VProjectorShow01Script, ACTI 0x000274BC の SCRI):
//!   10 秒タイマーで PlayGroup Forward / Backward を交互に繰り返す
//!   (遺伝子プロジェクターのプレート循環そのもの。無限ループではない)。
//!
//! 実 ESM が無い環境では E2E テストはスキップする
//! (cg00_progression_test.rs と同じ方式)。

use fo3_esm::records::scpt::{ScriptHeader, ScriptLocalVar, ScriptType};
use fo3_esm::{EsmMasterContext, EsmReader, FormId, ScptRecord};
use fo3_script::{EventDispatcher, GameEvent, ScriptVm};
use std::path::Path;

const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";

const CG00: FormId = FormId(0x0001F388);
const CG00_SCRIPT: FormId = FormId(0x0003A17C);
const DAD_REF: FormId = FormId(0x000290A7);
const DAD_SCRIPT: FormId = FormId(0x0002C9F6);
const PROJECTOR_REF: FormId = FormId(0x0008F77D);
const PROJECTOR_SCRIPT: FormId = FormId(0x000274BE);

fn slot_of(vm: &ScriptVm, script: FormId, name: &str) -> u16 {
    vm.scripts[&script]
        .local_vars
        .iter()
        .find(|v| v.name.eq_ignore_ascii_case(name))
        .unwrap_or_else(|| panic!("変数 {} がスクリプト {:?} に無い", name, script))
        .index as u16
}

/// 修正 1 の単体検証 (実 ESM 不要): テキスト経路の `set <Ref>.<Var>` が
/// 付着スクリプトの SCDA インスタンスへ同期されること。
#[test]
fn text_set_ref_variable_bridges_to_scda_instance() {
    let dad_ref = FormId(0x290A7);
    let dad_script = FormId(0x2C9F6);

    let mut vm = ScriptVm::new();
    vm.edid_map.insert("CG00DADREF".to_string(), dad_ref);
    vm.scripts.insert(
        dad_script,
        ScptRecord {
            form_id: dad_script,
            edid: "CG00DadSCRIPT".to_string(),
            header: ScriptHeader {
                ref_count: 0,
                compiled_size: 0,
                variable_count: 3,
                script_type: ScriptType::Object,
                flags: 0,
            },
            bytecode: Vec::new(),
            source_text: None,
            local_vars: vec![
                ScriptLocalVar { index: 1, var_type: 0, name: "doTalk".to_string() },
                ScriptLocalVar { index: 2, var_type: 0, name: "talking".to_string() },
                ScriptLocalVar { index: 3, var_type: 1, name: "timer".to_string() },
            ],
            ref_objects: Vec::new(),
            ref_vars: Vec::new(),
        },
    );
    vm.attached_scripts.insert(dad_ref, dad_script);

    vm.execute_block(
        &[
            "set CG00DadREF.doTalk to 1".to_string(),
            "set CG00DadREF.timer to 0".to_string(),
        ],
        None,
    )
    .expect("execute result script fragment");

    // SCDA インスタンス (Dad の GameMode が読む実ストア) へ届くこと
    let inst = vm
        .scda_instances
        .get(&(dad_script, dad_ref))
        .expect("ブリッジが SCDA インスタンスを生成すること");
    assert_eq!(inst.get(1).as_num(), 1.0, "doTalk が同期されること");
    assert_eq!(inst.get(3).as_num(), 0.0, "timer が同期されること");
    assert_eq!(
        vm.get_attached_script_variable(dad_ref, "doTalk"),
        Some(1.0),
        "名前引きでも SCDA インスタンスから読めること"
    );
    // 互換ストア向け pending も従来どおり積まれること
    assert!(
        vm.pending_var_updates
            .iter()
            .any(|(id, name, v)| *id == dad_ref && name == "dotalk" && *v == 1.0),
        "pending_var_updates への記録は維持されること: {:?}",
        vm.pending_var_updates
    );
}

/// E2E (実 ESM): ステージ 10 到達後、Dad の SayTo が say_queue へ積まれ、
/// プロジェクターの PlayGroup 循環が正典どおり回ること。
#[test]
fn cg00_stage10_dad_sayto_fires_and_projector_cycles() {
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
    // REFR EDID の解決 (Result Script の CG00DadREF 参照用)
    vm.edid_map.insert("CG00DADREF".to_string(), DAD_REF);

    let mut dispatcher = EventDispatcher::new();
    dispatcher.register_all_scripts(&master.script_map);
    // 実機の script_setup と同じ付着: Dad は NPC ベースの SCRI、
    // プロジェクターは ACTI ベースの SCRI 経由で付着する。
    dispatcher.attach_script(DAD_REF, DAD_SCRIPT);
    dispatcher.attach_script(PROJECTOR_REF, PROJECTOR_SCRIPT);
    vm.attached_scripts.insert(DAD_REF, DAD_SCRIPT);
    vm.attached_scripts.insert(PROJECTOR_REF, PROJECTOR_SCRIPT);

    let dotalk_slot = slot_of(&vm, DAD_SCRIPT, "doTalk");
    let talking_slot = slot_of(&vm, DAD_SCRIPT, "talking");
    let dad_speech_hex = {
        let (dial, _) = master
            .topic_map
            .values()
            .find(|(d, _)| d.edid.eq_ignore_ascii_case("CG00DadSpeech"))
            .expect("CG00DadSpeech トピックが実データにあること");
        format!("{:08X}", dial.form_id.0)
    };

    vm.set_stage(CG00, 0);
    assert_eq!(vm.get_stage(CG00), 5);

    // dt=0.1 で駆動: 9→10 は 7.5 秒タイマー、ステージ 10 Result の消化に
    // 追加で 1 フレーム、Dad の SayTo は timer=0 のため即時。
    let mut say_seen = false;
    let mut package_seen = false;
    let mut projector_groups: Vec<String> = Vec::new();
    for _frame in 0..600u32 {
        vm.delta_time = 0.1;
        dispatcher.push_event(GameEvent::GameMode);
        dispatcher.process_queue(&mut vm).expect("process");

        if vm
            .script_package_requests
            .iter()
            .any(|(_, name)| name == "00038EA3")
        {
            package_seen = true;
        }
        if vm
            .say_queue
            .iter()
            .any(|(speaker, topic)| *speaker == Some(DAD_REF) && topic == &dad_speech_hex)
        {
            say_seen = true;
        }
        for (subject, name) in vm.playgroup_queue.drain(..) {
            if subject == PROJECTOR_REF {
                projector_groups.push(name);
            }
        }
        if vm.get_stage(CG00) == 10 && say_seen {
            break;
        }
    }

    assert_eq!(vm.get_stage(CG00), 10, "ステージ 10 へ到達すること");
    assert!(
        package_seen,
        "ステージ 10 Result の player.addscriptpackage が \
         CG00PlayerSection1 (00038EA3) を要求すること: {:?}",
        vm.script_package_requests
    );

    // ブリッジ検証: doTalk が Dad の SCDA インスタンスへ届いたこと
    let dad_inst = vm
        .scda_instances
        .get(&(DAD_SCRIPT, DAD_REF))
        .expect("Dad の SCDA インスタンスが存在すること");
    assert_eq!(
        dad_inst.get(dotalk_slot).as_num(),
        1.0,
        "doTalk が SCDA インスタンスへ同期されること"
    );

    // SayTo 検証: Dad の GameMode が CG00DadSpeech を say_queue へ積み、
    // talking が立つこと (修正 1 + 修正 2 の合わせ検証)
    assert!(
        say_seen,
        "Dad の SayTo (CG00DadSpeech={}) が say_queue へ積まれること: {:?}",
        dad_speech_hex, vm.say_queue
    );
    assert_eq!(
        dad_inst.get(talking_slot).as_num(),
        1.0,
        "SayTo 後に talking が立つこと"
    );

    // プロジェクター検証: 10 秒タイマーの Forward/Backward 循環。
    // ステージ 10 到達までに 20 秒超のゲーム内時間が流れるため、
    // 少なくとも Forward → Backward の 1 往復が見えること。
    assert!(
        projector_groups.len() >= 2
            && projector_groups[0] == "Forward"
            && projector_groups[1] == "Backward",
        "プロジェクターは Forward → Backward と循環すること: {:?}",
        projector_groups
    );

    // クエストスクリプトのインスタンスが生きていること (参考確認)
    assert!(vm.scda_instances.contains_key(&(CG00_SCRIPT, CG00)));
}
