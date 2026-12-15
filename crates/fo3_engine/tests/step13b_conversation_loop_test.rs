//! Step 13B 回帰テスト: CG00 出産シーンの会話ループ。
//!
//! オーナー実機 (2026-12-15, build 1b9f856) で確認された「Dad の
//! セリフ (INFO 0x0001F386) と Catherine のセリフ (INFO 0x0005EDD7)
//! が交互に無限ループし、名前の場面へ進まない」不具合の回帰防止。
//!
//! 原因: INFO 選択が DATA byte0 (対話タイプ) をフラグとして読んで
//! いたため Say Once (DATA byte2 の bit2) が一切効かず、発言済み
//! INFO が再選択され続けた。正典:
//! - TESInfo flags1 は DATA byte2 (FUN_006c8990 の TopicInfo:
//!   +0x25 flags1, IsSayOnce = &0x04, IsSpeechChallenge = &0x80。
//!   実データでは byte2 bit7 ⟺ DNAM が全件一致する)。
//! - 適格判定 FUN_00565c90: Say Once かつ既発言カウンタ != 0 で除外。
//! - CG00DadSpeech / CG00MomSpeech の全 INFO は DATA byte2 = 0x04
//!   (Say Once) で、ステージ 22・男性の交換は
//!   Dad 0x0001F386 → Mom 0x0005EDD7 → Dad 0x0001F37E と進むのが
//!   原典の並び (0x0001F386 は 2 回目の Dad 選択で除外される)。
//!
//! 実 ESM が無い環境ではスキップする (既存テストと同じ方式)。

use fo3_engine::sound::{SharedPlayback, SoundEngine, SoundOutput};
use fo3_esm::{EsmMasterContext, EsmReader, FormId};
use fo3_script::ScriptVm;
use fo3_vfs::VfsManager;
use std::path::Path;

const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";

const CG00: FormId = FormId(0x0001F388);
const DAD_REF: FormId = FormId(0x000290A7);
const DAD_BASE: FormId = FormId(0x000290A6);
const MOM_REF: FormId = FormId(0x0005EDE0);
const MOM_BASE: FormId = FormId(0x0005EDDF);
const DAD_SPEECH_HEX: &str = "0001F378";
const MOM_SPEECH_HEX: &str = "0002CB97";
const DAD_BOY_LINE: FormId = FormId(0x0001F386);
const MOM_SON_LINE: FormId = FormId(0x0005EDD7);
const DAD_NEXT_LINE: FormId = FormId(0x0001F37E);

/// 音声ファイルを一切再生しないテスト用出力 (字幕のみで進行する)。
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

/// SayTo を 1 回発行し、選択された INFO の FormID を返す。
fn say_once(
    engine: &mut SoundEngine,
    vm: &mut ScriptVm,
    master: &EsmMasterContext,
    vfs: &mut VfsManager,
    output: &mut NullOutput,
    speaker: FormId,
    topic_hex: &str,
) -> FormId {
    vm.say_queue.push((Some(speaker), topic_hex.to_string()));
    engine.update(0.016, vm, master, vfs, output);
    engine
        .active_subtitles
        .get(&speaker)
        .map(|(sub, _)| sub.form_id)
        .unwrap_or_else(|| panic!("話者 {:?} の字幕が開始されること", speaker))
}

/// 再生中の字幕を全て終了させる (Result Script が実行される)。
fn finish_lines(
    engine: &mut SoundEngine,
    vm: &mut ScriptVm,
    master: &EsmMasterContext,
    vfs: &mut VfsManager,
    output: &mut NullOutput,
) {
    engine.update(600.0, vm, master, vfs, output);
    assert!(
        engine.active_subtitles.is_empty(),
        "大きな dt で全字幕が終了すること"
    );
}

#[test]
fn cg00_exchange_does_not_repeat_the_boy_line() {
    let path = Path::new(ESM_PATH);
    if !path.exists() {
        eprintln!("Fallout3.esm が無いためスキップ: {:?}", path);
        return;
    }
    let mut reader = EsmReader::open(path).expect("open esm");
    let master = EsmMasterContext::load_from_reader(&mut reader).expect("load master");

    let mut vm = ScriptVm::new();
    vm.initialize_from_master(&master);
    vm.edid_map.insert("CG00DADREF".to_string(), DAD_REF);
    vm.edid_map.insert("CG00MOMREF".to_string(), MOM_REF);
    vm.refr_base_map.insert(DAD_REF, DAD_BASE);
    vm.refr_base_map.insert(MOM_REF, MOM_BASE);
    // 記録された交換の前提: クエストステージ 22、プレイヤーは男性
    // (性別選択が自動で男性に倒れた状態を含む再現)。
    vm.quest_stages.insert(CG00, 22);
    assert!(!vm.player_is_female);

    let mut engine = SoundEngine::new();
    let mut vfs = VfsManager::new();
    let mut output = NullOutput;

    // 1 回目: Dad はステージ 22 で男児のセリフを選ぶ (実機ログと一致)。
    let first = say_once(&mut engine, &mut vm, &master, &mut vfs, &mut output, DAD_REF, DAD_SPEECH_HEX);
    assert_eq!(first, DAD_BOY_LINE, "1 回目の Dad 選択は 0x0001F386");
    finish_lines(&mut engine, &mut vm, &master, &mut vfs, &mut output);

    // 2 回目: Mom は息子のセリフを選ぶ (実機ログと一致)。
    let second = say_once(&mut engine, &mut vm, &master, &mut vfs, &mut output, MOM_REF, MOM_SPEECH_HEX);
    assert_eq!(second, MOM_SON_LINE, "Mom の選択は 0x0005EDD7");
    finish_lines(&mut engine, &mut vm, &master, &mut vfs, &mut output);

    // 3 回目: Dad の次の選択は 0x0001F386 を繰り返してはならず、
    // Say Once 除外により次の男児セリフ 0x0001F37E へ進む。
    let third = say_once(&mut engine, &mut vm, &master, &mut vfs, &mut output, DAD_REF, DAD_SPEECH_HEX);
    assert_ne!(
        third, DAD_BOY_LINE,
        "発言済みの Say Once INFO が再選択されてはならない (会話ループ)"
    );
    assert_eq!(
        third, DAD_NEXT_LINE,
        "交換の次は 0x0001F37E (bright future) へ進むこと"
    );
}
