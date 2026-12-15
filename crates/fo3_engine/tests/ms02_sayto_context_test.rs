//! MS02Battle の SayTo 条件コンテキストの回帰テスト。
//!
//! オーナー実機 run3 では、MS02QuestScript が積んだ
//! `AntAgonizerREF.sayto MechanistREF MS02Battle` に対して SoundEngine
//! が毎回「該当 Topic "MS02Battle" に有効な INFO が見つかりません
//! でした」を返していた。DIAL MS02Battle (0x0003731B) の INFO は
//! 全て GetIsID (ベース 0x00036C1B Mechanist / 0x00036C1C
//! AntAgonizer) と GetQuestVariable (MS02 の battleStage, idx 9)
//! でゲートされている。
//!
//! 旧実装の欠陥: SoundEngine が ConditionContext.subject を既定値
//! (base_id / ref_id とも None) のまま渡していたため、
//! subject_base_id が話者の配置参照 (0x00037225) そのものを返し、
//! GetIsID がベースと比較できず全 INFO が不適格になっていた。
//! 原典の Topic::GetResponse (FUN_00564bf0) は話者アクターを
//! Subject として条件評価する。
//!
//! クエスト変数の方は ctx.script_vars が空でも conditions 側の
//! フォールバック (resolve_script_variable) が VM の実ストアから
//! 解決する (本テストの battleStage 読み取りで実証)。
//!
//! 実 ESM が無い環境ではスキップする (他テストと同じ方式)。

use fo3_engine::sound::{SharedPlayback, SoundEngine, SoundOutput};
use fo3_esm::{EsmMasterContext, EsmReader, FormId};
use fo3_script::ScriptVm;
use fo3_vfs::VfsManager;
use std::path::Path;

const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";

const MS02: FormId = FormId(0x00014E95);
const ANT_REF: FormId = FormId(0x00037225);
const ANT_BASE: FormId = FormId(0x00036C1C);
const MS02BATTLE_HEX: &str = "0003731B";
/// battleStage == 4 の AntAgonizer 行 (実データ: GetIsID
/// 0x00036C1C かつ GetQuestVariable MS02.battleStage == 4)。
const ANT_STAGE4_LINE: FormId = FormId(0x0003732D);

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

#[test]
fn ms02battle_info_selected_for_antagonizer_with_matching_battle_stage() {
    let path = Path::new(ESM_PATH);
    if !path.exists() {
        eprintln!("Fallout3.esm が無いためスキップ: {:?}", path);
        return;
    }
    let mut reader = EsmReader::open(path).expect("open esm");
    let master = EsmMasterContext::load_from_reader(&mut reader).expect("load master");

    let mut vm = ScriptVm::new();
    vm.initialize_from_master(&master);
    // 配置参照 → ベースの解決表 (エンジンのローダーが満たすもの)。
    vm.refr_base_map.insert(ANT_REF, ANT_BASE);
    // クエストスクリプト変数 battleStage = 4 (SCDA 実ストア経由)。
    vm.set_quest_script_variable(MS02, "battlestage", 4.0);

    let mut engine = SoundEngine::new();
    let mut vfs = VfsManager::new();
    let mut output = NullOutput;

    vm.say_queue
        .push((Some(ANT_REF), MS02BATTLE_HEX.to_string()));
    engine.update(0.016, &mut vm, &master, &mut vfs, &mut output);
    let selected = engine
        .active_subtitles
        .get(&ANT_REF)
        .map(|(sub, _)| sub.form_id);
    assert_eq!(
        selected,
        Some(ANT_STAGE4_LINE),
        "AntAgonizer の battleStage==4 の行が選択されること"
    );
}

#[test]
fn ms02battle_no_info_when_battle_stage_belongs_to_the_other_speaker() {
    let path = Path::new(ESM_PATH);
    if !path.exists() {
        eprintln!("Fallout3.esm が無いためスキップ: {:?}", path);
        return;
    }
    let mut reader = EsmReader::open(path).expect("open esm");
    let master = EsmMasterContext::load_from_reader(&mut reader).expect("load master");

    let mut vm = ScriptVm::new();
    vm.initialize_from_master(&master);
    vm.refr_base_map.insert(ANT_REF, ANT_BASE);
    // battleStage == 3 は Mechanist の行。AntAgonizer が話者では
    // GetIsID が一致せず、どの INFO も選ばれない (原典どおり)。
    vm.set_quest_script_variable(MS02, "battlestage", 3.0);

    let mut engine = SoundEngine::new();
    let mut vfs = VfsManager::new();
    let mut output = NullOutput;

    vm.say_queue
        .push((Some(ANT_REF), MS02BATTLE_HEX.to_string()));
    engine.update(0.016, &mut vm, &master, &mut vfs, &mut output);
    assert!(
        !engine.active_subtitles.contains_key(&ANT_REF),
        "相手の行の battleStage では AntAgonizer の字幕が始まらないこと"
    );
}
