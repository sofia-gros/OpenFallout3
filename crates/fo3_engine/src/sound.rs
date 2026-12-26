//! # 実機ダイアログ進行エンジン (音声・字幕の進行管理)
//!
//! 音声の再生進行と字幕の状態遷移を担う中核側モジュール。再生の
//! 出力そのもの (デバイス・デコード) は殻側が [`SoundOutput`] の
//! 実装として担い、本モジュールは開始要求と再生ハンドルの保持だけを
//! 行う (Phase 3 Step 8 S8-7 で `fo3_viewer` から進行側を移送。
//! 出力面は Step 11 で PlatformBackend へ形式化する継ぎ目)。
//!
//! ## Fallout 3 実機の音声・字幕アーキテクチャ
//! 1. **実機ダイアログシステム (`Actor.Say Topic` / `vm.say_queue`)**:
//!    - スクリプトまたは AI パッケージから発言要求が発行される。
//!    - マスター ESM (`EsmMasterContext.topic_map`) から該当トピックの `(DialRecord, Vec<InfoRecord>)` を取得。
//!    - 現在のゲーム状態（クエストステージ、話者、性別等）を `fo3_script::conditions::evaluate_conditions` で評価し、適合する `InfoRecord` を選択。
//!    - **字幕テキスト**: 実機 ESM の `INFO.response_text` (`NAM1`) を 100% 取得・表示。
//!    - **実機ボイス OGG**: `INFO` の FormID 接尾辞 (`format!("{:08x}_1.ogg", info.form_id.0)`) を VFS から検索してデコード再生。
//!    - **Result Script**: INFO は開始時 (NEXT より前のブロック) と終了時
//!      (NEXT より後のブロック) の 2 つの結果スクリプトを持ち、発言開始時に
//!      begin のみ、台詞再生完了時に end のみをスクリプト VM で実行する
//!      (S-PD-1: 相互フォールバック禁止。`info_begin_script_source` /
//!      `info_end_script_source` を参照)。
//! 2. **実機サウンドシステム (`PlaySound SoundEDID` / `vm.sound_queue`)**:
//!    - マスター ESM (`master.soun_edid_map`) から `SounRecord` を取得。
//!    - `soun.sound_file` (`FNAM`) を VFS からロードして再生。
//!
//! 参照元: `references/openmw/components/esm4/loadinfo.cpp`, `Fallout3.esm:DIAL`, `Fallout3.esm:INFO`, `Fallout3.esm:SOUN`

use fo3_esm::{EsmMasterContext, FormId, InfoRecord};
use fo3_render::{LipFrame, LipSync};
use fo3_script::conditions::ConditionContext;
use fo3_script::ScriptVm;
use fo3_vfs::VfsManager;
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;

/// INFO の開始時スクリプト (NEXT より前のブロック) のソースを返す。
///
/// 原典の INFO は開始/終了の結果スクリプトを別ブロックとして持ち
/// (fo3_esm `records/dial.rs` の `begin_script` / `end_script`)、
/// 発言開始時に実行されるのは begin のみである。end への
/// フォールバックはしない (S-PD-1)。
pub fn info_begin_script_source(info: &InfoRecord) -> Option<String> {
    info.begin_script.as_ref().and_then(|s| s.source.clone())
}

/// INFO の終了時スクリプト (NEXT より後のブロック) のソースを返す。
///
/// 発言終了時に実行されるのは end のみであり、begin しか持たない
/// INFO では何も実行されない。`InfoRecord::result_script_source` は
/// end 優先・begin フォールバックの旧来フィールドで、begin のみの
/// INFO の begin を終了時にも再実行してしまう (S-PD-1) ため、
/// 終了時実行の選択には使わない。
pub fn info_end_script_source(info: &InfoRecord) -> Option<String> {
    info.end_script.as_ref().and_then(|s| s.source.clone())
}

/// 現在表示中の字幕情報 (実機 `INFO` レコード由来)。
#[derive(Clone, Debug)]
pub struct Subtitle {
    /// 対応 INFO の FormID
    pub form_id: FormId,
    /// 話者の名前
    pub speaker: String,
    /// 字幕テキスト (通常 `INFO.NAM1`)
    pub text: String,
    /// 残り表示時間(秒)
    pub remaining: f32,
    /// 台詞終了時に実行される終了時スクリプト (INFO の end ブロックのみ、S-PD-1)
    pub on_complete_script: Option<String>,
    /// 発話中の Topic (例: "CG00DadSpeech")
    pub topic: Option<String>,
    /// 対応する `.lip` リップシンクトラック (ボイスファイルと同名で存在する場合)
    pub lip: Option<LipSync>,
    /// 発話開始からの経過時間 (秒)。リップサンプリング用。
    pub elapsed: f32,
}

/// 再生ハンドル (出力側の実再生への参照)。
///
/// 中核は再生の終了判定・停止・音量だけを要求し、デコードとデバイス
/// 出力は殻側 (`SoundOutput` の実装) が担う。ハンドルは所有者が
/// 破棄されると再生も停止するため、フレーム間で保持する必要がある。
pub trait PlaybackHandle: Send + Sync {
    /// 再生キューが空 (再生終了) か。
    fn is_empty(&self) -> bool;
    /// 再生を停止する。
    fn stop(&self);
    /// 音量を設定する (1.0 が原音量)。
    fn set_volume(&self, volume: f32);
}

/// 共有される再生ハンドル。
pub type SharedPlayback = Arc<dyn PlaybackHandle>;

/// 音声出力への要求面。殻側がデバイス・デコードの実体で実装する。
pub trait SoundOutput {
    /// 相対パスに基づいて音声 (WAV / OGG) の再生を開始する。
    /// 戻り値は (再生時間の概算 (秒)、再生ハンドル)。ファイルが
    /// 見つからない・デコードできない場合は None。
    fn play_sound_file(
        &mut self,
        rel_path: &str,
        vfs: &mut VfsManager,
        is_voice: bool,
    ) -> Option<(Option<f32>, SharedPlayback)>;
}

/// 再生中の効果音を保持するエントリ。
struct ActiveSound {
    /// ESM の SOUN EDID または直接指定された相対パス。
    source: String,
    /// 再生を保持するハンドル。
    playback: SharedPlayback,
}

/// 実機ダイアログおよび効果音の進行管理システム。
pub struct SoundEngine {
    /// 現在のボイス再生ハンドル
    /// Active subtitles and their optional voice playbacks per actor
    pub active_subtitles: HashMap<FormId, (Subtitle, Option<SharedPlayback>)>,
    /// 再生中の非台詞効果音。
    active_sounds: Vec<ActiveSound>,
    /// Last processed quest stages (QuestID -> Stage)
    last_processed_stages: HashMap<FormId, u32>,
    /// 発話済み INFO レコードの FormID (実機 Say Once フラグ対応)
    pub spoken_infos: HashSet<FormId>,
    /// 話者別の発話済み INFO レコード (原典 `FUN_00564650` / `FUN_00767530`; 01節 U-6 是正)
    pub spoken_infos_by_speaker: HashMap<FormId, HashSet<FormId>>,
    /// 複数応答 INFO の未再生応答キュー
    /// (話者 → (INFO, 次応答インデックス, 話者名, Topic EDID))
    pending_responses: HashMap<FormId, VecDeque<(InfoRecord, usize, String, Option<String>)>>,
    /// NPC 間会話の次ターン連鎖 (`TCLT`): 話者 → (聞き手, 候補トピック FormID 群, 直前 INFO FormID)
    pending_npc_chains: HashMap<FormId, (FormId, Vec<FormId>, FormId)>,
    /// 直近 NPC 間連鎖で発話済み INFO (同一 INFO の自己ループ防止)
    npc_chain_last_info: HashMap<FormId, FormId>,
}

impl SoundEngine {
    /// 新しい SoundEngine を初期化する。出力デバイスの初期化は
    /// 殻側 (`SoundOutput` の実装) が担う。
    pub fn new() -> Self {
        Self {
            active_subtitles: HashMap::new(),
            active_sounds: Vec::new(),
            last_processed_stages: HashMap::new(),
            spoken_infos: HashSet::new(),
            spoken_infos_by_speaker: HashMap::new(),
            pending_responses: HashMap::new(),
            pending_npc_chains: HashMap::new(),
            npc_chain_last_info: HashMap::new(),
        }
    }

    /// 指定話者が現在発話中 (字幕・音声再生中) か返す。
    /// `.lip` が欠落している台詞や無音区間でも発話中と判定できるよう
    /// `current_lip_frame` ではなく `active_subtitles` を参照する。
    pub fn is_speaking(&self, speaker: FormId) -> bool {
        self.active_subtitles.contains_key(&speaker)
    }

    /// 現在発話中の話者のリップシンクフレーム (音声時刻でサンプル) を返す。
    /// 顔モーフへの適用は Phase 12 の実機照合課題 (seam)。
    pub fn current_lip_frame(&self, speaker: FormId) -> Option<LipFrame> {
        self.active_subtitles.get(&speaker).and_then(|(sub, _)| {
            sub.lip.as_ref().map(|lip| lip.sample(sub.elapsed))
        })
    }

    /// INFO の 1 応答分 (`responses[idx]`) の再生を開始する (Phase 11a)。
    ///
    /// ボイスファイルは応答番号 (TRDT の response_number) に対応する
    /// `_{INFO FormID}_{n}.ogg` を引き、同名の `.lip` があれば読み込んで
    /// 字幕エントリに保持する。終了時スクリプトと Topic 完了通知は
    /// 最終応答にのみ載せる。
    #[allow(clippy::too_many_arguments)]
    fn start_response_line(
        &mut self,
        speaker_key: FormId,
        info: &InfoRecord,
        speaker_name: &str,
        idx: usize,
        topic: Option<String>,
        vfs: &mut VfsManager,
        output: &mut dyn SoundOutput,
    ) {
        let total = info.responses.len().max(1);
        let (text, resp_num) = if info.responses.is_empty() {
            (info.response_text.clone(), 1u8)
        } else {
            let r = &info.responses[idx];
            // TRDT の応答番号 0 は「未指定」で、実ファイルは 1 始まり
            // の位置番号で引く (実測: 全 ESM で先頭応答番号 0 の INFO
            // 1,979 件のうちサンプル 400 件で `_1.ogg` が 265 件に
            // 存在し `_0.ogg` は 0 件。番号 2 の場合は `_2.ogg` のみ
            // 存在し、非ゼロの TRDT 番号が正であることも実測済み。
            // 0 のまま引くと音声が見つからず、推定時間 (実音声の
            // 約 3 倍) で字幕が居座り、時間窓のある会話連鎖
            // (CG01 ステージ 16 の Dad の台詞等) が止まる)。
            let n = if r.data.response_number == 0 {
                (idx + 1) as u8
            } else {
                r.data.response_number
            };
            (r.text.clone(), n)
        };

        // 実機音声ファイルの探索 (接尾辞: _{form_id:08x}_{n}.ogg または .wav)
        let suffix = format!("_{:08x}_{}.ogg", info.form_id.0, resp_num);
        let voice_path_opt = vfs.find_path_by_suffix(&suffix).or_else(|| {
            let wav_suffix = format!("_{:08x}_{}.wav", info.form_id.0, resp_num);
            vfs.find_path_by_suffix(&wav_suffix)
        });

        let mut sink_opt = None;
        let mut duration = (text.chars().count() as f32 * 0.15).max(3.0);
        let mut lip = None;
        if let Some(ref voice_path) = voice_path_opt {
            // 対応する .lip (ボイスと同名・同ディレクトリ) を読み込む
            if let Some((base, _)) = voice_path.rsplit_once('.') {
                let lip_path = format!("{}.lip", base);
                if let Ok(bytes) = vfs.read(&lip_path) {
                    lip = LipSync::parse(&bytes).ok();
                }
            }
            if let Some((_, s)) = output.play_sound_file(voice_path, vfs, true) {
                duration = f32::INFINITY;
                sink_opt = Some(s);
            }
        } else {
            println!(
                "[SoundEngine] Voice file missing (suffix={}): duration={:.1}s",
                suffix, duration
            );
        }

        let is_last = idx + 1 >= total;
        self.active_subtitles.insert(
            speaker_key,
            (
                Subtitle {
                    form_id: info.form_id,
                    speaker: speaker_name.to_string(),
                    text,
                    remaining: duration,
                    // 終了時スクリプトは end ブロックのみ (S-PD-1:
                    // begin へのフォールバックで開始スクリプトが
                    // 終了時に再実行される欠陥の是正)。
                    on_complete_script: if is_last {
                        info_end_script_source(info)
                    } else {
                        None
                    },
                    topic: if is_last { topic } else { None },
                    lip,
                    elapsed: 0.0,
                },
                sink_opt,
            ),
        );
    }

    /// 毎フレームのオーディオ更新、台詞キュー・効果音キューの消費、字幕タイマーの監視を行う。
    pub fn update(
        &mut self,
        dt: f32,
        vm: &mut ScriptVm,
        master: &EsmMasterContext,
        vfs: &mut VfsManager,
        output: &mut dyn SoundOutput,
    ) {
        // 再生完了した効果音だけを回収する。Sink の所有権は完了まで保持する。
        self.active_sounds.retain(|sound| {
            let is_finished = sound.playback.is_empty();
            if is_finished {
                println!("[SoundEngine] 効果音再生完了: \"{}\"", sound.source);
            }
            !is_finished
        });

        // 台詞終了フレーム記録: ResultScript の setstage は遅延キュー (pending_stage_scripts) へ
        // 積まれ次フレームの app.update で適用されるため、終了と同一フレームで doTalk の
        // 再評価・再 push を行うと性別選択前に次の行が再生されてしまう。
        // 終了フレームは section 3 の自律トリガーを 1 フレーム休止させる。
        let mut line_ended_this_frame = false;

        // 1. Process active subtitles (per-actor)
        let mut finished_speakers = Vec::new();
        for (speaker_id, (sub, sink_opt)) in self.active_subtitles.iter_mut() {
            sub.remaining -= dt;
            sub.elapsed += dt;
            let is_voice_finished = sink_opt.as_ref().map(|s| s.is_empty()).unwrap_or(false);

            if sub.remaining <= 0.0 || is_voice_finished {
                println!(
                    "[SoundEngine] Subtitle finished: FormID=0x{:08X}",
                    sub.form_id.0
                );
                if let Some(script_src) = sub.on_complete_script.take() {
                    println!("[SoundEngine] Running ResultScript:\n{}", script_src);
                    let _ = vm.execute_result_script(&script_src, None);
                }
                if let Some(topic) = &sub.topic {
                    vm.pending_events.push(fo3_script::event::GameEvent::Custom(
                        "SayToDone".to_string(),
                        vec![topic.clone()],
                    ));
                }
                finished_speakers.push(*speaker_id);
                line_ended_this_frame = true;
            }
        }
        for speaker_id in &finished_speakers {
            self.active_subtitles.remove(speaker_id);
        }

        // 複数応答 INFO: 前の応答が終わったら次の応答を続けて開始する (Phase 11a)
        let mut to_start: Vec<(FormId, InfoRecord, usize, String, Option<String>)> = Vec::new();
        let mut npc_chains_to_push: Vec<(FormId, FormId, String)> = Vec::new();
        for speaker_id in &finished_speakers {
            if let Some(queue) = self.pending_responses.get_mut(speaker_id) {
                if let Some((info, idx, name, topic)) = queue.pop_front() {
                    to_start.push((*speaker_id, info, idx, name, topic));
                    continue;
                }
            }
            if let Some((listener, choices, prev_info)) = self.pending_npc_chains.remove(speaker_id) {
                self.npc_chain_last_info.insert(listener, prev_info);
                if let Some(next_topic) = choices.iter().find_map(|tid| {
                    master
                        .topic_map
                        .values()
                        .find(|(d, _)| d.form_id == *tid)
                        .map(|(d, _)| d.edid.clone())
                }) {
                    npc_chains_to_push.push((listener, *speaker_id, next_topic));
                }
            }
        }
        for (next_speaker, next_listener, next_topic) in npc_chains_to_push {
            vm.say_queue.push((Some(next_speaker), next_topic));
            vm.say_listeners.push(Some(next_listener));
        }
        for (speaker_id, info, idx, name, topic) in to_start {
            self.start_response_line(speaker_id, &info, &name, idx, topic, vfs, output);
        }

        // 2. PlaySound キューの消費 (実機 `SOUN` レコード連動)
        let sound_requests: Vec<String> = vm.sound_queue.drain(..).collect();
        for sound_id in sound_requests {
            let clean = sound_id.trim();
            // a) EDID から SOUN を逆引き
            let soun_opt = master
                .soun_edid_map
                .get(&clean.to_ascii_uppercase())
                .and_then(|id| master.soun_map.get(id))
                .or_else(|| {
                    // FormID からの直接逆引き
                    let hex_str = clean.trim_start_matches("0x").trim_start_matches("0X");
                    if let Ok(val) = u32::from_str_radix(hex_str, 16) {
                        master.soun_map.get(&FormId(val))
                    } else {
                        None
                    }
                });

            if let Some(soun) = soun_opt {
                println!(
                    "[SoundEngine] PlaySound: EDID=\"{}\" -> File=\"{}\"",
                    soun.edid, soun.sound_file
                );
                if let Some((_, playback)) = output.play_sound_file(&soun.sound_file, vfs, false) {
                    self.active_sounds.push(ActiveSound {
                        source: soun.edid.clone(),
                        playback,
                    });
                }
            } else {
                // 直接ファイルパス指定の場合
                if let Some((_, playback)) = output.play_sound_file(clean, vfs, false) {
                    self.active_sounds.push(ActiveSound {
                        source: clean.to_string(),
                        playback,
                    });
                }
            }
        }

        // 4. Say キューの消費 (実機 `DIAL` & `INFO` レコード連動)
        // 聞き手 (SayTo の相手) は say_listeners に同じ順序で
        // 対になっており、同時 drain で対応を保つ。
        let say_requests: Vec<(Option<FormId>, String)> = vm.say_queue.drain(..).collect();
        let say_listeners: Vec<Option<FormId>> = vm.say_listeners.drain(..).collect();
        for (idx, (speaker_id, topic_name)) in say_requests.into_iter().enumerate() {
            let listener_id = say_listeners.get(idx).copied().flatten();
            let topic_upper = topic_name.to_ascii_uppercase();
            let (dial, infos) = match master.topic_map.get(&topic_upper).or_else(|| {
                // SCDA 経路の Say / SayTo はトピックをフォーム参照そのもの
                // (FormID の 16 進文字列) で積む。EDID で引けない場合は
                // FormID 一致で DIAL を解決する (上の PlaySound の SOUN
                // 解決と同じ EDID → FormID の二段規則)。
                let hex_str = topic_name
                    .trim_start_matches("0x")
                    .trim_start_matches("0X");
                u32::from_str_radix(hex_str, 16).ok().and_then(|raw| {
                    master
                        .topic_map
                        .values()
                        .find(|(dial, _)| dial.form_id == FormId(raw))
                })
            }) {
                Some(d) => d,
                None => {
                    println!("[SoundEngine] トピック未検出: \"{}\"", topic_name);
                    continue;
                }
            };

            let speaker_voice_type = speaker_id.and_then(|sid| {
                let base_id = vm.refr_base_map.get(&sid).copied().unwrap_or(sid);
                master.npc_map.get(&base_id).and_then(|npc| npc.voice_type)
            });

            // 条件式 (CTDA) 評価コンテキストの構築。
            //
            // 主体 (Subject) は話者アクターそのものである: 原典の
            // Topic::GetResponse (FUN_00564bf0) は話者を Subject として
            // 受け取り、適格判定 (FUN_00565c90 → FUN_005ade90) はその
            // アクターに対して条件を評価する。GetIsID (fn 72) は主体の
            // ベース FormID と比較するため、subject を既定値のまま
            // (base_id / ref_id とも None) にすると subject_base_id が
            // 配置参照そのものを返し、GetIsID でゲートされた INFO が
            // 全滅する (MS02Battle の「有効な INFO が見つかりません
            // でした」が毎フレーム出ていた一因)。他の構築箇所
            // (ai.rs のパッケージ評価) と同じく、配置参照を
            // refr_base_map でベースへ解決してから
            // actor_state::subject_for_base で subject を構築し、
            // ref_id には配置参照を残す。
            //
            // クエスト変数条件 (GetQuestVariable fn 79 等) は
            // ctx.script_vars ではなく conditions 側のフォールバック
            // (resolve_script_variable) が VM の実ストア (SCDA
            // インスタンス変数) から解決する (実 ESM + 実 VM で
            // MS02 battleStage の読み取りを確認済み)。そのため
            // script_vars は既定の空のままでよい。
            let speaker_subject = speaker_id
                .map(|sid| {
                    let base = vm.refr_base_map.get(&sid).copied().unwrap_or(sid);
                    let mut s = crate::actor_state::subject_for_base(master, base);
                    s.ref_id = Some(sid);
                    s
                })
                .unwrap_or_default();

            // 聞き手 subject: SayTo の相手が居ればその actor、
            // 無ければプレイヤー (Say の既定の聞き手)。
            // run_on=Target の条件 (GetIsID 等) はこの subject
            // に対して評価される。
            let target_subject = listener_id
                .map(|lid| {
                    let base = vm.refr_base_map.get(&lid).copied().unwrap_or(lid);
                    let mut s = crate::actor_state::subject_for_base(master, base);
                    s.ref_id = Some(lid);
                    s
                })
                .unwrap_or_else(|| {
                    let mut s =
                        crate::actor_state::subject_for_base(master, FormId(0x00000014));
                    s.ref_id = Some(FormId(0x00000014));
                    s
                });

            let cond_ctx = ConditionContext {
                speaker: speaker_id,
                target: listener_id.or(Some(FormId(0x00000014))),
                speaker_pos: glam::Vec3::ZERO,
                player_pos: glam::Vec3::ZERO,
                quest_stages: vm.quest_stages.clone(),
                dead_counts: vm.dead_counts.clone(),
                quest_stage_history: vm.quest_manager.get_stage_history_u32(),
                inventory: vm.inventory.clone(),
                is_female: vm.player_is_female,
                speaker_voice_type,
                script_vars: Default::default(),
                subject: speaker_subject,
                target_subject,
                ..Default::default()
            };

            // INFO 選択 (Step 13 で原典アルゴリズムへ置換、Step 13B で
            // フラグバイトの対応を正典に是正)。
            // 正典: Topic::GetResponse FUN_00564bf0 → 汎用選択 FUN_00564650、
            // 適格判定 FUN_00565c90 (f3blk_00560000_o2.cpp)。
            //
            // フラグバイトの対応 (Step 13B で同定): INFO の DATA 4 バイトの
            // うち選択ロジックが読む flags1 は **byte2** であって byte0 では
            // ない。根拠:
            // - TESInfo のメモリ配置 (f3blk_006c0000_o2.cpp FUN_006c8990 の
            //   TopicInfo): +0x25 = flags1 (IsSayOnce = &0x04、
            //   IsSpeechChallenge = &0x80)、+0x26 = flags2
            //   (IsSayOnceADay = &0x01)。FUN_00565c90 の stopFlag(2) /
            //   FUN_00564650 の flagSet(flags25, bit) はこの flags1 を読む。
            // - 実データ相関 (Fallout3.esm 全 22,327 INFO): byte2 の bit7 が
            //   立つ INFO は 263 件全て DNAM (スピーチチャレンジ) を持ち、
            //   他バイトに bit7 は存在しない → IsSpeechChallenge (&0x80) は
            //   byte2 でしか成立しない。byte1 の bit0 は 199 件のみで
            //   flags2 (Say Once A Day) に対応する。byte0 は対話タイプ
            //   (CG00 系は 1 = Conversation) で、bit3 以上は全件 0。
            // 旧実装は InfoRecord.flags (DATA byte0 由来) を読んでいたため
            // Say Once / Random が一切効かず、発言済み INFO が再選択され
            // 続けた (CG00 の Dad⇔Mom 無限ループの原因)。
            //
            // - リスト順に走査し、条件 (FUN_005ade90) を満たす INFO が候補。
            // - Say Once (flags1 bit2 = 0x04) は発言済みなら不適格
            //   (FUN_00565c90: フラグ bit2 かつ既発言カウンタ != 0 で除外)。
            // - Random (flags1 bit1 = 0x02) の INFO は即決せず候補プールへ
            //   貯める。非 Random の適合 INFO は、プールが空なら即決、
            //   プールが非空なら走査を止めてプールから一様ランダムに
            //   1 件選ぶ (FUN_0086c4b0 共有生成器)。
            // - flags1 bit5 (0x20) の INFO は、その INFO を処理した時点で
            //   走査を打ち切る (FUN_00564650 の stop)。
            // 旧実装の「未発言 INFO を優先する二段探索」は原典に無い
            // (Say Once でない INFO は発言済みでも再選択され得る)。
            let chain_guard = speaker_id.and_then(|s| self.npc_chain_last_info.remove(&s));
            let quest_rank = |info: &InfoRecord| -> (u8, u8, u8) {
                let Some(qid) = info.quest_id else {
                    return (0, 0, 0);
                };
                let prio = master
                    .quest_map
                    .get(&qid)
                    .map(|q| q.priority)
                    .unwrap_or(0);
                let running = if vm.quest_manager.get_stage(qid) > 0
                    || master
                        .quest_map
                        .get(&qid)
                        .map(|q| (q.flags & 0x01) != 0)
                        .unwrap_or(false)
                {
                    1u8
                } else {
                    0u8
                };
                let has_specific_cond = if info.conditions.is_empty() { 0u8 } else { 1u8 };
                (running, prio, has_specific_cond)
            };
            let matched_info: Option<&InfoRecord> = {
                let mut passing_non_random: Vec<&InfoRecord> = Vec::new();
                let mut random_pool: Vec<&InfoRecord> = Vec::new();
                let mut deferred_fallback: Option<&InfoRecord> = None;
                for info in infos.iter() {
                    if chain_guard == Some(info.form_id) {
                        continue;
                    }
                    // 原典 TESTopic::GetDialogResponse 準拠: 所属クエストの QUST.CTDA が
                    // 通らない INFO (WaterBeggars 等の別クエスト誤混入) を除外する。
                    if let Some(qid) = info.quest_id {
                        if let Some(q) = master.quest_map.get(&qid) {
                            if !q.conditions.is_empty() {
                                let q_ok = fo3_script::conditions::evaluate_conditions_deferred(
                                    &q.conditions,
                                    &cond_ctx,
                                    vm,
                                )
                                .map(|o| o.passed)
                                .unwrap_or(false);
                                if !q_ok {
                                    continue;
                                }
                            }
                        }
                    }
                    let info_flags = info.data_raw[2];
                    let is_say_once = (info_flags & 0x04) != 0;
                    if is_say_once && self.spoken_infos.contains(&info.form_id) {
                        continue;
                    }
                    // 01節 U-6 是正: 話者別既発言チェック (DATA bit3 / FUN_00767530 相当)
                    if (info_flags & 0x08) != 0 {
                        if let Some(spk) = speaker_id {
                            if self
                                .spoken_infos_by_speaker
                                .get(&spk)
                                .is_some_and(|set| set.contains(&info.form_id))
                            {
                                continue;
                            }
                        }
                    }
                    // 01節 U-2 是正: 原典 FUN_00564650 に準拠し deferred 候補を退避する
                    let outcome = if info.conditions.is_empty() {
                        fo3_script::conditions::ConditionOutcome {
                            passed: true,
                            deferred: false,
                        }
                    } else {
                        fo3_script::conditions::evaluate_conditions_deferred(
                            &info.conditions,
                            &cond_ctx,
                            vm,
                        )
                        .unwrap_or(fo3_script::conditions::ConditionOutcome {
                            passed: false,
                            deferred: false,
                        })
                    };
                    if !outcome.passed {
                        if outcome.deferred && deferred_fallback.is_none() {
                            deferred_fallback = Some(info);
                        }
                        continue;
                    }
                    if (info_flags & 0x02) != 0 {
                        random_pool.push(info);
                        // FUN_00564650: flags1 bit5 は当該 INFO の処理後に
                        // 走査を打ち切る (stop)。
                        if (info_flags & 0x20) != 0 {
                            break;
                        }
                        continue;
                    }
                    passing_non_random.push(info);
                    if (info_flags & 0x20) != 0 {
                        break;
                    }
                }
                let picked = if !passing_non_random.is_empty() {
                    let best = passing_non_random
                        .iter()
                        .map(|i| quest_rank(i))
                        .max()
                        .unwrap_or((0, 0, 0));
                    passing_non_random
                        .into_iter()
                        .find(|i| quest_rank(i) == best)
                } else {
                    None
                };
                picked
                    .or_else(|| {
                        if random_pool.is_empty() {
                            None
                        } else {
                            let idx =
                                fo3_script::functions::math::canon_random_index(random_pool.len());
                            Some(random_pool[idx])
                        }
                    })
                    .or(deferred_fallback)
            };

            if let Some(info) = matched_info {
                // 発言済み記録: 正典では応答の再生確定時に
                // DialogueResponse 経由で TESInfo の既発言バイトが立つ
                // (FUN_006c6ee0 → FUN_00566d50)。FUN_00566d50 は
                // flags1 bit4 (0x10) が立つ INFO には既発言を記録しない
                // ため、その場合のみ spoken_infos への登録を省く。
                if (info.data_raw[2] & 0x10) == 0 {
                    self.spoken_infos.insert(info.form_id);
                    if let Some(spk) = speaker_id {
                        self.spoken_infos_by_speaker
                            .entry(spk)
                            .or_default()
                            .insert(info.form_id);
                    }
                }

                // 話者名の特定 (NPC レコードの FULL 名、または EDID)
                let speaker_name = speaker_id
                    .and_then(|id| {
                        master
                            .npc_map
                            .get(&id)
                            .map(|npc| npc.full_name.clone().unwrap_or_else(|| npc.edid.clone()))
                    })
                    .unwrap_or_else(|| "NPC".to_string());

                println!(
                    "[SoundEngine] 実機 INFO 選択成功: FormID=0x{:08X}, Speaker=\"{}\"",
                    info.form_id.0, speaker_name
                );

                // 発言開始時スクリプト (NEXT より前の埋め込みブロック) のみを実行
                // (Phase 11a、S-PD-1 で選択を info_begin_script_source へ統一)
                if let Some(src) = info_begin_script_source(info) {
                    println!("[SoundEngine] Running BeginScript:\n{}", src);
                    let _ = vm.execute_result_script(&src, None);
                }

                let speaker_key = speaker_id.unwrap_or(FormId(0));
                // 原典 INFO.SNAM (speaker_idle): 話者アイドル (CG01 Dad の
                // LooseCrouchTalkToBaby / LooseCrouchTalkA / LooseCrouchTalkB 等) を
                // アイドル再生キューへ投入する。
                if let Some(idle_fid) = info.speaker_idle {
                    if let Some(idle_rec) = master.idle_map.get(&idle_fid) {
                        if let Some(edid) = idle_rec.editor_id.as_deref() {
                            if !edid.is_empty() && speaker_key.0 != 0 {
                                vm.request_play_idle(speaker_key, edid);
                            }
                        }
                    }
                }
                // 2 件目以降の応答はキューへ入れ、順次再生する (Phase 11a)。
                // 終了時スクリプト (end ブロック) と SayToDone は最終応答に載る。
                if info.responses.len() > 1 {
                    let queue = self.pending_responses.entry(speaker_key).or_default();
                    for idx in 1..info.responses.len() {
                        queue.push_back((
                            info.clone(),
                            idx,
                            speaker_name.clone(),
                            Some(dial.edid.clone()),
                        ));
                    }
                }
                if let Some(listener) = listener_id {
                    let is_goodbye = (info.data_raw[2] & 0x01) != 0;
                    if listener.0 != 0
                        && listener.0 != 0x0000_0014
                        && !is_goodbye
                        && !info.choices.is_empty()
                    {
                        self.pending_npc_chains
                            .insert(speaker_key, (listener, info.choices.clone(), info.form_id));
                    } else {
                        self.pending_npc_chains.remove(&speaker_key);
                    }
                } else {
                    self.pending_npc_chains.remove(&speaker_key);
                }
                self.start_response_line(
                    speaker_key,
                    info,
                    &speaker_name,
                    0,
                    Some(dial.edid.clone()),
                    vfs,
                    output,
                );
            } else {
                println!(
                    "[SoundEngine] 該当 Topic \"{}\" に有効な INFO が見つかりませんでした",
                    dial.edid
                );
            }
        }
    }
}
