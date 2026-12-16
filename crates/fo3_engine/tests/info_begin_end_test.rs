//! S-PD-1 回帰テスト: INFO の開始/終了スクリプトの分離実行。
//!
//! 欠陥 (PROJECTOR-DESCENT-REPORT §6 / SEAMS.md S-PD-1):
//! 終了時スクリプトの選択が `InfoRecord::result_script_source`
//! (end 優先・begin フォールバック) を使っていたため、begin のみの
//! INFO は begin が発言開始時と終了時の 2 回実行された。原典の
//! INFO は開始 (NEXT 前) / 終了 (NEXT 後) の結果スクリプトを別々に
//! 持ち、各フェーズで片方のみが実行される。
//!
//! 実データセンサス (全 6 マスター merged、2026-12-16 実測):
//! 全 28,516 INFO 中 begin のみ 1,381 件 / end のみ 4,815 件 /
//! 両方 524 件 / どちらも無し 21,796 件。begin のみのうち副作用
//! 命令 (SetStage / RemoveItem / Disable 等) を含むものは 374 件
//! あり、二重実行は実害だった (例: INFO 0x00066E5F の
//! `player.RemoveItem WeapChineseAssaultRifle 10` は 20 個消える)。
//!
//! 本テストは本番経路 (SoundEngine の Say 処理 / DialogState の
//! 選択遷移) で実 INFO を駆動し、各スクリプトが正しいフェーズで
//! ちょうど 1 回だけ実行されることを固定する。
//! 実 ESM が無い環境ではスキップする。

use fo3_engine::sound::{info_begin_script_source, info_end_script_source, SoundEngine, SoundOutput, SharedPlayback};
use fo3_engine::ui::dialog::{DialogChoice, DialogPhase, DialogState};
use fo3_esm::{EsmMasterContext, EsmReader, FormId};
use fo3_script::ScriptVm;
use fo3_vfs::VfsManager;
use std::path::Path;

const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";

const CG00: FormId = FormId(0x0001F388);
const DAD_REF: FormId = FormId(0x000290A7);
const DAD_BASE: FormId = FormId(0x000290A6);
const MOM_REF: FormId = FormId(0x0005EDE0);
const PROJECTOR_REF: FormId = FormId(0x000438EA);
const DAD_SPEECH_HEX: &str = "0001F378";
/// begin のみの INFO (父「You're going to look a lot like your dad.」、
/// begin = `CG00GeneProjectorREF.playgroup backward 0`)
const INFO_RETRACT: FormId = FormId(0x0001F381);
/// end のみの INFO (父の男児セリフ、end が `CG00MomREF.doTalk = 1` を書く)
const INFO_BOY_LINE: FormId = FormId(0x0001F386);
/// begin/end 両持ち INFO (begin = playgroup forward、end = setstage CG00 60)
const INFO_DESCENT: FormId = FormId(0x000202C3);

struct NullOutput;

impl SoundOutput for NullOutput {
    fn play_sound_file(
        &mut self,
        _rel_path: &str,
        _vfs: &mut VfsManager,
        _is_voice: bool,
    ) -> Option<(Option<f32>, SharedPlayback)> {
        None
    }
}

fn load_master() -> Option<EsmMasterContext> {
    let path = Path::new(ESM_PATH);
    if !path.exists() {
        eprintln!("Fallout3.esm が無いためスキップ: {:?}", path);
        return None;
    }
    let mut reader = EsmReader::open(path).expect("open esm");
    Some(EsmMasterContext::load_from_reader(&mut reader).expect("load master"))
}

fn base_vm(master: &EsmMasterContext) -> ScriptVm {
    let mut vm = ScriptVm::new();
    vm.initialize_from_master(master);
    vm.edid_map.insert("CG00DADREF".to_string(), DAD_REF);
    vm.edid_map.insert("CG00MOMREF".to_string(), MOM_REF);
    vm.edid_map
        .insert("CG00GENEPROJECTORREF".to_string(), PROJECTOR_REF);
    // 本番の script_setup と同じ付着登録 (REFR → ベース NPC の SCRI)。
    // テキスト経路の `set <REF>.doTalk to 1` はこの付着が無いと
    // SCDA インスタンスへ届かない。
    const MOM_BASE: FormId = FormId(0x0005EDDF);
    for (ref_id, base_id) in [(DAD_REF, DAD_BASE), (MOM_REF, MOM_BASE)] {
        vm.refr_base_map.insert(ref_id, base_id);
        if let Some(script) = master.npc_map.get(&base_id).and_then(|npc| npc.script) {
            vm.attached_scripts.insert(ref_id, script);
        }
    }
    vm
}

/// begin のみの INFO が、本番の会話ライフサイクル (選択→開始→終了) で
/// begin をちょうど 1 回だけ実行すること (終了時の再実行が無いこと)。
#[test]
fn begin_only_info_executes_begin_exactly_once() {
    let Some(master) = load_master() else { return };
    let info = master.info_map.get(&INFO_RETRACT).expect("INFO 0x0001F381");
    assert!(
        info_begin_script_source(info).is_some() && info_end_script_source(info).is_none(),
        "前提: 0x0001F381 は begin のみの INFO であること"
    );

    let mut vm = base_vm(&master);
    // 実連鎖の到達状態: CG00 ステージ 70。本 INFO の条件は
    // GetIsVoiceType(父) == 1 かつ GetStage CG00 < 80 (実測で
    // 0..=79 が成立帯) で、RaceSex 確定 (ステージ 60 台) の後に
    // SayTo される位置づけ。
    vm.quest_stages.insert(CG00, 70);

    let mut engine = SoundEngine::new();
    // 同トピックの先行 INFO は実連鎖では発言済み (Say Once 除外で
    // 対象 INFO へ到達するのが原典の並び)。
    if let Some((_, infos)) = master.topic_map.get("CG00DADSPEECH") {
        for other in infos {
            if other.form_id != INFO_RETRACT {
                engine.spoken_infos.insert(other.form_id);
            }
        }
    }

    let mut vfs = VfsManager::new();
    let mut output = NullOutput;
    vm.say_queue.push((Some(DAD_REF), DAD_SPEECH_HEX.to_string()));
    engine.update(0.016, &mut vm, &master, &mut vfs, &mut output);

    let selected = engine
        .active_subtitles
        .get(&DAD_REF)
        .map(|(sub, _)| sub.form_id);
    assert_eq!(selected, Some(INFO_RETRACT), "対象 INFO が選択されること");
    assert_eq!(
        vm.playgroup_queue,
        vec![(PROJECTOR_REF, "Backward".to_string())],
        "発言開始時に begin の PlayGroup が 1 回だけ積まれること"
    );

    // 台詞を終了させる: end ブロックは存在しないため何も追加実行されない。
    engine.update(600.0, &mut vm, &master, &mut vfs, &mut output);
    assert!(engine.active_subtitles.is_empty(), "台詞が終了すること");
    assert_eq!(
        vm.playgroup_queue.len(),
        1,
        "終了時に begin が再実行されてはならない (S-PD-1)"
    );
}

/// end のみの INFO は開始時に何も実行されず、終了時に end が実行されること。
#[test]
fn end_only_info_executes_end_at_line_end_only() {
    let Some(master) = load_master() else { return };
    let info = master.info_map.get(&INFO_BOY_LINE).expect("INFO 0x0001F386");
    assert!(
        info_begin_script_source(info).is_none() && info_end_script_source(info).is_some(),
        "前提: 0x0001F386 は end のみの INFO であること"
    );

    let mut vm = base_vm(&master);
    vm.quest_stages.insert(CG00, 22);
    assert!(!vm.player_is_female);

    let mut engine = SoundEngine::new();
    let mut vfs = VfsManager::new();
    let mut output = NullOutput;
    vm.say_queue.push((Some(DAD_REF), DAD_SPEECH_HEX.to_string()));
    engine.update(0.016, &mut vm, &master, &mut vfs, &mut output);

    let selected = engine
        .active_subtitles
        .get(&DAD_REF)
        .map(|(sub, _)| sub.form_id);
    assert_eq!(selected, Some(INFO_BOY_LINE), "男児セリフが選択されること");
    assert_ne!(
        vm.get_attached_script_variable(MOM_REF, "doTalk"),
        Some(1.0),
        "発言開始時に end スクリプト (doTalk 書き込み) が実行されてはならない"
    );

    engine.update(600.0, &mut vm, &master, &mut vfs, &mut output);
    assert_eq!(
        vm.get_attached_script_variable(MOM_REF, "doTalk"),
        Some(1.0),
        "台詞終了時に end スクリプトが実行されること"
    );
}

/// 会話メニュー経路 (DialogState): begin は選択時、end は応答表示の
/// 終了時に、それぞれ 1 回だけ実行されること (実 INFO 0x000202C3)。
#[test]
fn dialog_menu_path_separates_begin_and_end() {
    let Some(master) = load_master() else { return };
    let info = master.info_map.get(&INFO_DESCENT).expect("INFO 0x000202C3");
    let begin = info_begin_script_source(info).expect("begin スクリプト");
    let end = info_end_script_source(info).expect("end スクリプト");
    assert!(begin.to_ascii_lowercase().contains("playgroup forward"));
    assert!(end.to_ascii_lowercase().contains("setstage cg00 60"));

    let mut vm = base_vm(&master);
    let choice = DialogChoice::simple(
        "…".to_string(),
        info.response_text.clone(),
        false,
        Some(begin),
        Some(end),
        Some(INFO_DESCENT),
    );
    let mut dialog = DialogState::new("James", "…", vec![choice]);

    // Greeting 表示 → トピック一覧へ (保留中の end は無い)。
    assert!(!dialog.advance_with_vm(&mut vm));
    assert_eq!(dialog.phase, DialogPhase::ShowingTopics);

    // 選択: begin のみ実行され、ステージはまだ 60 にならない。
    assert!(!dialog.advance_with_vm(&mut vm));
    assert_eq!(dialog.phase, DialogPhase::ShowingSpeech);
    assert_eq!(
        vm.playgroup_queue,
        vec![(PROJECTOR_REF, "Forward".to_string())],
        "選択時に begin の PlayGroup が 1 回だけ積まれること"
    );
    assert_eq!(vm.get_stage(CG00), 0, "end はまだ実行されないこと");

    // 応答表示の終了: end が 1 回実行され、begin は再実行されない。
    assert!(!dialog.advance_with_vm(&mut vm));
    assert_eq!(dialog.phase, DialogPhase::ShowingTopics);
    assert_eq!(vm.get_stage(CG00), 60, "end の setstage が実行されること");
    assert_eq!(vm.playgroup_queue.len(), 1, "begin の再実行が無いこと");
}
