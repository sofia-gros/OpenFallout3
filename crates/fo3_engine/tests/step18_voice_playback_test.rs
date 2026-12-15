//! Step 18 回帰テスト: ボイス付き台詞の再生寿命 (音声が途中で止まる件)。
//!
//! オーナー実機で確認された「NPC の台詞が始まっても途中で切れる」
//! 不具合への回帰防止。台詞の寿命は 2 層で決まる:
//! - デコード層 (fo3_game `audio.rs`): ファイルの全長が再生される
//!   ことはパケット収集ポリシーの単体テストで担保する。
//! - 進行層 (本テスト): ボイスがある台詞は、再生ハンドルが生きている
//!   間はテキスト見積もりタイマーで終了せず、ハンドルの終了で初めて
//!   終了処理 (Result Script / SayToDone) が走ること。次の台詞の開始は
//!   正当な割り込みとして前の再生を打ち切ること。
//!
//! 原典では Actor::Say (FUN_004f5b60 / FUN_006fdb80) が SoundHandle を
//! 返し、応答の進行はハンドルの状態 (BSSoundHandle の eState) に連動
//! する。テキスト長由来のタイマーでボイス付き台詞は終わらない。
//!
//! 再生ハンドルは「既知長 L 秒のストリーム」を模したフェイクで、
//! テスト側時計が L に達した時点で初めて empty を返す。実 ESM が無い
//! 環境ではスキップする (既存テストと同じ方式)。

use fo3_engine::sound::{PlaybackHandle, SharedPlayback, SoundEngine, SoundOutput};
use fo3_esm::{EsmMasterContext, EsmReader, FormId};
use fo3_script::event::GameEvent;
use fo3_script::ScriptVm;
use fo3_vfs::VfsManager;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";

const CG00: FormId = FormId(0x0001F388);
const DAD_REF: FormId = FormId(0x000290A7);
const DAD_BASE: FormId = FormId(0x000290A6);
const DAD_SPEECH_HEX: &str = "0001F378";
const DAD_BOY_LINE: FormId = FormId(0x0001F386);
const DAD_NEXT_LINE: FormId = FormId(0x0001F37E);

/// 既知長のストリームを模す再生ハンドル。テスト時計が `length` に
/// 達するまで empty を返さない。破棄されたらフラグを立てる
/// (割り込みで前の再生が止められたことの観測用)。
struct TimedHandle {
    clock: Arc<Mutex<f32>>,
    length: f32,
    dropped: Arc<AtomicBool>,
}

impl PlaybackHandle for TimedHandle {
    fn is_empty(&self) -> bool {
        *self.clock.lock().unwrap() >= self.length
    }
    fn stop(&self) {}
    fn set_volume(&self, _volume: f32) {}
}

impl Drop for TimedHandle {
    fn drop(&mut self) {
        self.dropped.store(true, Ordering::SeqCst);
    }
}

/// 全ての再生要求に既知長のハンドルを返すテスト用出力。
struct TimedOutput {
    clock: Arc<Mutex<f32>>,
    length: f32,
    dropped_flags: Arc<Mutex<Vec<Arc<AtomicBool>>>>,
}

impl SoundOutput for TimedOutput {
    fn play_sound_file(
        &mut self,
        _rel_path: &str,
        _vfs: &mut VfsManager,
        _is_voice: bool,
    ) -> Option<(Option<f32>, SharedPlayback)> {
        let dropped = Arc::new(AtomicBool::new(false));
        self.dropped_flags.lock().unwrap().push(dropped.clone());
        Some((
            Some(self.length),
            Arc::new(TimedHandle {
                clock: self.clock.clone(),
                length: self.length,
                dropped,
            }),
        ))
    }
}

/// ダミーのボイスファイル 2 件だけを含む最小 BSA (v104) を書く。
/// VFS のサフィックス探索が実経路でヒットすることだけが目的で、
/// 中身はフェイク出力が読まないため空でよい。
fn write_test_bsa(path: &Path) {
    let folder = b"sound\\voice\\fallout3.esm\\maleuniquedad";
    let files: [&[u8]; 2] = [
        b"cg00_cg00dadspeech_0001f386_1.ogg",
        b"cg00_cg00dadspeech_0001f37e_1.ogg",
    ];
    let mut out: Vec<u8> = Vec::new();
    // ヘッダー (36 バイト)
    out.extend_from_slice(b"BSA\0");
    out.extend_from_slice(&104u32.to_le_bytes()); // version
    out.extend_from_slice(&36u32.to_le_bytes()); // folders_offset
    out.extend_from_slice(&3u32.to_le_bytes()); // flags: FOLDER_NAMES | FILE_NAMES
    out.extend_from_slice(&1u32.to_le_bytes()); // folder_count
    out.extend_from_slice(&(files.len() as u32).to_le_bytes()); // file_count
    out.extend_from_slice(&((folder.len() + 1) as u32).to_le_bytes());
    let file_names_len: usize = files.iter().map(|f| f.len() + 1).sum();
    out.extend_from_slice(&(file_names_len as u32).to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes()); // file_flags
    // フォルダレコード (hash は一覧用途では検証されないため 0)
    out.extend_from_slice(&0u64.to_le_bytes());
    out.extend_from_slice(&(files.len() as u32).to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    // フォルダ名 (長さプレフィクス + NUL 終端)
    out.push((folder.len() + 1) as u8);
    out.extend_from_slice(folder);
    out.push(0);
    // ファイルレコード群
    for _ in &files {
        out.extend_from_slice(&0u64.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
    }
    // ファイル名テーブル
    for f in &files {
        out.extend_from_slice(f);
        out.push(0);
    }
    let mut file = std::fs::File::create(path).expect("create test bsa");
    file.write_all(&out).expect("write test bsa");
}

/// テスト共通の実 ESM セットアップ (Step 13B テストと同じ前提)。
/// 実 ESM が無ければ None を返してスキップする。
fn setup() -> Option<(EsmMasterContext, ScriptVm, VfsManager, PathBuf)> {
    let path = Path::new(ESM_PATH);
    if !path.exists() {
        eprintln!("Fallout3.esm が無いためスキップ: {:?}", path);
        return None;
    }
    let mut reader = EsmReader::open(path).expect("open esm");
    let master = EsmMasterContext::load_from_reader(&mut reader).expect("load master");

    let mut vm = ScriptVm::new();
    vm.initialize_from_master(&master);
    vm.edid_map.insert("CG00DADREF".to_string(), DAD_REF);
    vm.refr_base_map.insert(DAD_REF, DAD_BASE);
    vm.quest_stages.insert(CG00, 22);

    let dir = std::env::temp_dir().join(format!("fo3_step18_bsa_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("create temp dir");
    let bsa_path = dir.join("voice_test.bsa");
    write_test_bsa(&bsa_path);
    let archive = fo3_bsa::BsaArchive::open(&bsa_path).expect("open test bsa");
    let mut vfs = VfsManager::new();
    vfs.add_bsa(archive);

    Some((master, vm, vfs, dir))
}

fn say_dad(
    engine: &mut SoundEngine,
    vm: &mut ScriptVm,
    master: &EsmMasterContext,
    vfs: &mut VfsManager,
    output: &mut TimedOutput,
) {
    vm.say_queue
        .push((Some(DAD_REF), DAD_SPEECH_HEX.to_string()));
    engine.update(0.016, vm, master, vfs, output);
}

#[test]
fn voiced_line_plays_to_full_length_then_finishes() {
    let Some((master, mut vm, mut vfs, dir)) = setup() else {
        return;
    };
    // 既知長 12 秒のボイス。テキスト見積もり (最大でも数秒) を大きく
    // 超えても、ハンドルが生きている間は終了しないこと。
    let clock = Arc::new(Mutex::new(0.0f32));
    let mut output = TimedOutput {
        clock: clock.clone(),
        length: 12.0,
        dropped_flags: Arc::new(Mutex::new(Vec::new())),
    };
    let mut engine = SoundEngine::new();

    say_dad(&mut engine, &mut vm, &master, &mut vfs, &mut output);
    let started = engine
        .active_subtitles
        .get(&DAD_REF)
        .map(|(sub, _)| sub.form_id);
    assert_eq!(started, Some(DAD_BOY_LINE), "Dad の男児セリフが開始すること");

    // 11.75 秒まで進める: まだ再生中であること。
    for _ in 0..47 {
        *clock.lock().unwrap() += 0.25;
        engine.update(0.25, &mut vm, &master, &mut vfs, &mut output);
        assert!(
            engine.active_subtitles.contains_key(&DAD_REF),
            "ボイス再生中 (t={:.2}) に台詞が終了してはならない",
            *clock.lock().unwrap()
        );
    }

    // 12 秒に到達: ハンドルが empty になり、終了処理が走ること。
    *clock.lock().unwrap() += 0.25;
    engine.update(0.25, &mut vm, &master, &mut vfs, &mut output);
    assert!(
        !engine.active_subtitles.contains_key(&DAD_REF),
        "ボイス終了後は字幕が消えること"
    );
    assert!(
        vm.pending_events.iter().any(|e| matches!(
            e,
            GameEvent::Custom(name, _) if name == "SayToDone"
        )),
        "終了時に SayToDone が発行されること"
    );

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn next_line_interrupts_the_current_one() {
    let Some((master, mut vm, mut vfs, dir)) = setup() else {
        return;
    };
    let clock = Arc::new(Mutex::new(0.0f32));
    let dropped_flags = Arc::new(Mutex::new(Vec::new()));
    let mut output = TimedOutput {
        clock: clock.clone(),
        length: 60.0,
        dropped_flags: dropped_flags.clone(),
    };
    let mut engine = SoundEngine::new();

    say_dad(&mut engine, &mut vm, &master, &mut vfs, &mut output);
    assert_eq!(
        engine
            .active_subtitles
            .get(&DAD_REF)
            .map(|(sub, _)| sub.form_id),
        Some(DAD_BOY_LINE)
    );

    // 再生中に次の Say が来たら、前の再生は打ち切られ (ハンドル破棄)、
    // 次の台詞 (Say Once 除外で 0x0001F37E) に切り替わること。
    say_dad(&mut engine, &mut vm, &master, &mut vfs, &mut output);
    assert_eq!(
        engine
            .active_subtitles
            .get(&DAD_REF)
            .map(|(sub, _)| sub.form_id),
        Some(DAD_NEXT_LINE),
        "次の台詞へ切り替わること"
    );
    let flags = dropped_flags.lock().unwrap();
    assert_eq!(flags.len(), 2, "2 本の再生が開始されたこと");
    assert!(flags[0].load(Ordering::SeqCst), "前の再生が打ち切られること");
    assert!(!flags[1].load(Ordering::SeqCst), "次の再生は生きていること");
    drop(flags);

    let _ = std::fs::remove_dir_all(&dir);
}
