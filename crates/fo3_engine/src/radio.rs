//! # ラジオ放送マネージャ (DIAL type 7 駆動)
//!
//! 実データ調査 (Phase 11b) に基づく Fallout 3 のラジオモデル:
//! - 放送局 = type 7 (Radio) の DIAL トピック群を `QSTI` で所有する
//!   クエスト (GNR = RadioGalaxyNewsQuest の 79 トピック、Enclave =
//!   RadioEnclaveQuest の 17 トピック、他に Tenpenny / Vault101 PA /
//!   Agatha のバイオリン / 遭難信号など)。QSTI 無しの 12 トピックは
//!   共有プール (曲トピック等) として FormId(0) 局に属する。
//! - シーケンスは原典同様「トピックを巡回し、各トピックの INFO を
//!   CTDA 条件 (`evaluate_conditions`) で評価して選ぶ」。原典は
//!   RadioGNRScript 等のスクリプト変数 (LastSongPlayed 等) で重複を
//!   避けるため、本実装も直近 INFO のリピート回避ウィンドウを持つ。
//! - 台詞 INFO の音声は会話と同じボイス規約 (`_{infoid:08x}_1.ogg/.wav`)
//!   で解決し、字幕は SoundEngine の字幕系に登録する (原典のラジオ字幕は
//!   会話字幕と同じ仕組み)。
//! - 曲トピック (EDID に Song を含む) でボイスが無い場合は、その局の
//!   曲プール (`sound\songs\radio\{licensed,enclave,vault101,violin}`、
//!   実 BSA のフォルダ構成で確認) からシャッフル再生する。
//! - TACT (拡声器) は VNAM 音声タイプで発話する配置物で、本モジュールの
//!   扱う「放送」とは別系統 (アクティベート時の Say) — レコード自体は
//!   fo3_esm 側で完全パース済み。

use fo3_esm::{DialRecord, EsmMasterContext, FormId, InfoRecord};
use fo3_script::conditions::{evaluate_conditions, ConditionContext};
use fo3_script::ScriptVm;
use fo3_vfs::VfsManager;
use std::collections::{HashMap, VecDeque};

use crate::sound::{
    info_begin_script_source, info_end_script_source, SharedPlayback, SoundEngine, SoundOutput,
    Subtitle,
};

/// ラジオ字幕の擬似話者キー (SoundEngine.active_subtitles 用)。
pub const RADIO_SPEAKER: FormId = FormId(0xFF0000AA);

/// 放送局 1 件分。
#[derive(Clone, Debug)]
pub struct RadioStation {
    /// 所有クエスト (共有プールは FormId(0))
    pub quest: FormId,
    /// クエスト EDID (表示名・曲プール判定用)
    pub quest_edid: String,
    /// 曲プールの VFS フォルダ (`sound\songs\radio\...`、無い局は None)
    pub song_folder: Option<String>,
    /// トピック列: (DIAL, その INFO 列)
    pub topics: Vec<(DialRecord, Vec<InfoRecord>)>,
}

/// クエスト EDID から曲プールフォルダを引く (実 BSA 構成に基づく)。
pub fn song_folder_for_quest(quest_edid: &str) -> Option<String> {
    let e = quest_edid.to_ascii_uppercase();
    if e.contains("GALAXYNEWS") {
        Some("sound\\songs\\radio\\licensed".to_string())
    } else if e.contains("ENCLAVE") {
        Some("sound\\songs\\radio\\enclave".to_string())
    } else if e.contains("VAULT101") {
        Some("sound\\songs\\radio\\vault101".to_string())
    } else if e == "MS17RADIO" {
        Some("sound\\songs\\radio\\violin".to_string())
    } else {
        None
    }
}

/// マスターコンテキストから全放送局を発見する (純粋関数・テスト対象)。
pub fn discover_stations(ctx: &EsmMasterContext) -> Vec<RadioStation> {
    let mut by_quest: HashMap<FormId, Vec<(DialRecord, Vec<InfoRecord>)>> = HashMap::new();
    for (dial, infos) in ctx.topic_map.values() {
        if dial.dial_type != 7 {
            continue;
        }
        let owner = dial.quests.first().copied().unwrap_or(FormId(0));
        by_quest
            .entry(owner)
            .or_default()
            .push((dial.clone(), infos.clone()));
    }
    let mut stations: Vec<RadioStation> = by_quest
        .into_iter()
        .map(|(quest, mut topics)| {
            topics.sort_by(|a, b| a.0.edid.cmp(&b.0.edid));
            let quest_edid = ctx
                .quest_map
                .get(&quest)
                .map(|q| q.editor_id.clone())
                .unwrap_or_default();
            let song_folder = song_folder_for_quest(&quest_edid);
            RadioStation {
                quest,
                quest_edid,
                song_folder,
                topics,
            }
        })
        .collect();
    stations.sort_by(|a, b| a.quest_edid.cmp(&b.quest_edid));
    stations
}

/// 再生中の行の種別 (終了判定の方法が異なる)。
#[derive(Clone, Copy, PartialEq)]
enum LineKind {
    /// 台詞: SoundEngine の字幕エントリが消えたら終了
    Subtitle,
    /// 曲: シンクが空になったら終了
    Song,
    /// 無音: タイマーで終了
    Silent,
}

/// 再生中の 1 行 (曲 or 台詞)。
struct ActiveLine {
    kind: LineKind,
    /// 曲再生用ハンドル (台詞は SoundEngine 側が保持)
    song_sink: Option<SharedPlayback>,
    /// 残り秒数 (無音行のフォールバック用)
    remaining: f32,
    /// 無音行の終了時に実行する終了時スクリプト (INFO の end ブロックのみ)。
    /// ボイス行は字幕側の `Subtitle::on_complete_script` が担うため None。
    on_complete_script: Option<String>,
}

/// ラジオマネージャ。
pub struct RadioManager {
    /// 発見済み放送局
    pub stations: Vec<RadioStation>,
    /// 選局中の放送局インデックス
    tuned: Option<usize>,
    /// トピック巡回カーソル
    topic_cursor: usize,
    /// 直近に再生した INFO (リピート回避)
    recent: VecDeque<FormId>,
    /// 再生中の行
    active: Option<ActiveLine>,
    /// 曲プールのシャッフルバッグ
    song_bag: Vec<String>,
    /// バッグの対象フォルダ
    song_bag_folder: Option<String>,
    rng_state: u64,
}

impl RadioManager {
    pub fn new(ctx: &EsmMasterContext) -> Self {
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x2545F4914F6CDD1D)
            | 1;
        Self {
            stations: discover_stations(ctx),
            tuned: None,
            topic_cursor: 0,
            recent: VecDeque::new(),
            active: None,
            song_bag: Vec::new(),
            song_bag_folder: None,
            rng_state: seed,
        }
    }

    /// ラジオが再生中か (BGM 抑制の判定に使う)。
    pub fn is_playing(&self) -> bool {
        self.tuned.is_some()
    }

    /// 選局する (None で停止)。Pip-Boy ラジオの ON/OFF に対応する。
    pub fn tune(&mut self, station: Option<usize>, engine: &mut SoundEngine) {
        self.stop_line(engine);
        self.tuned = station;
        self.topic_cursor = 0;
        self.recent.clear();
    }

    /// 選局中の放送局名。
    pub fn current_station_name(&self) -> Option<&str> {
        self.tuned
            .and_then(|i| self.stations.get(i))
            .map(|s| s.quest_edid.as_str())
    }

    fn stop_line(&mut self, engine: &mut SoundEngine) {
        if let Some(line) = self.active.take() {
            if let Some(s) = line.song_sink {
                s.stop();
            }
        }
        engine.active_subtitles.remove(&RADIO_SPEAKER);
    }

    fn next_rand(&mut self, n: usize) -> usize {
        let mut x = self.rng_state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng_state = x;
        (x % (n.max(1) as u64)) as usize
    }

    /// 曲プールから次の 1 曲を引く。
    fn next_song(&mut self, folder: &str, vfs: &VfsManager) -> Option<String> {
        if self.song_bag_folder.as_deref() != Some(folder) || self.song_bag.is_empty() {
            let prefix = format!("{}\\", folder.to_lowercase());
            let mut tracks: Vec<String> = vfs
                .all_file_paths()
                .into_iter()
                .filter(|p| {
                    let lp = p.to_lowercase();
                    lp.starts_with(&prefix)
                        && (lp.ends_with(".mp3") || lp.ends_with(".wav") || lp.ends_with(".ogg"))
                })
                .collect();
            tracks.sort();
            let n = tracks.len();
            for i in (1..n).rev() {
                let j = self.next_rand(i + 1);
                tracks.swap(i, j);
            }
            self.song_bag = tracks;
            self.song_bag_folder = Some(folder.to_string());
        }
        self.song_bag.pop()
    }

    /// 次の行を開始する。
    fn start_next_line(
        &mut self,
        ctx: &EsmMasterContext,
        engine: &mut SoundEngine,
        vm: &mut ScriptVm,
        vfs: &mut VfsManager,
        output: &mut dyn SoundOutput,
    ) {
        let Some(st_idx) = self.tuned else { return };
        let Some(station) = self.stations.get(st_idx).cloned() else {
            return;
        };
        if station.topics.is_empty() {
            return;
        }

        // トピックを 1 周まで巡回し、条件に合う INFO を持つ最初のトピックを使う
        let cond_ctx = ConditionContext {
            speaker: None,
            target: Some(FormId(0x00000014)), // Player
            speaker_pos: glam::Vec3::ZERO,
            player_pos: glam::Vec3::ZERO,
            quest_stages: vm.quest_stages.clone(),
            dead_counts: vm.dead_counts.clone(),
            quest_stage_history: vm.quest_manager.get_stage_history_u32(),
            inventory: vm.inventory.clone(),
            is_female: vm.player_is_female,
            speaker_voice_type: None,
            script_vars: Default::default(),
            ..Default::default()
        };

        let n = station.topics.len();
        for step in 0..n {
            let idx = (self.topic_cursor + step) % n;
            let (dial, infos) = &station.topics[idx];
            let matched = infos
                .iter()
                .filter(|info| {
                    let say_once = (info.flags & 0x0004) != 0;
                    if say_once && self.recent.contains(&info.form_id) {
                        return false;
                    }
                    info.conditions.is_empty()
                        || evaluate_conditions(&info.conditions, &cond_ctx, vm)
                })
                .min_by_key(|info| self.recent.iter().position(|r| *r == info.form_id).map(|p| p as i32).unwrap_or(-1));
            let Some(info) = matched else { continue };
            let info = info.clone();
            self.topic_cursor = (idx + 1) % n;
            self.recent.push_back(info.form_id);
            while self.recent.len() > 8 {
                self.recent.pop_front();
            }

            // 行開始時スクリプト (INFO の begin ブロックのみ、S-PD-1)。
            // 会話の Say 経路 (sound.rs) と同じく、行の開始時点で
            // begin のみを実行する (従来はラジオ経路に begin 実行が
            // 無く、end 側のフォールバックで begin が終了時に
            // 流れるだけだった)。
            if let Some(src) = info_begin_script_source(&info) {
                let _ = vm.execute_result_script(&src, None);
            }

            // 1) ボイス規約で音声解決 (台詞行)
            let suffix = format!("_{:08x}_1.ogg", info.form_id.0);
            let voice_path = vfs.find_path_by_suffix(&suffix).or_else(|| {
                let wav = format!("_{:08x}_1.wav", info.form_id.0);
                vfs.find_path_by_suffix(&wav)
            });
            if let Some(path) = voice_path {
                let mut sink_opt = None;
                if let Some((_, s)) = output.play_sound_file(&path, vfs, true) {
                    sink_opt = Some(s);
                }
                // ボイスが鳴る間は字幕を出し続ける (SoundEngine の Say と同じ
                // INFINITY 方式)。シンクが作れなかった場合はテキスト長で代用し、
                // 行が永遠に終わらない事態を避ける。
                let remaining = if sink_opt.is_some() {
                    f32::INFINITY
                } else {
                    (info.response_text.chars().count() as f32 * 0.15).max(3.0)
                };
                engine.active_subtitles.insert(
                    RADIO_SPEAKER,
                    (
                        Subtitle {
                            form_id: info.form_id,
                            speaker: station.quest_edid.clone(),
                            text: info.response_text.clone(),
                            remaining,
                            // 終了時スクリプトは end ブロックのみ (S-PD-1)
                            on_complete_script: info_end_script_source(&info),
                            topic: Some(dial.edid.clone()),
                            lip: None,
                            elapsed: 0.0,
                        },
                        sink_opt,
                    ),
                );
                self.active = Some(ActiveLine {
                    kind: LineKind::Subtitle,
                    song_sink: None,
                    remaining: 0.0,
                    on_complete_script: None,
                });
                return;
            }

            // 2) 曲トピック: 局の曲プールから再生
            let is_song_topic = dial.edid.to_ascii_uppercase().contains("SONG");
            if is_song_topic {
                if let Some(folder) = &station.song_folder {
                    if let Some(song) = self.next_song(folder, vfs) {
                        if let Some((_, sink)) = output.play_sound_file(&song, vfs, false) {
                            self.active = Some(ActiveLine {
                                kind: LineKind::Song,
                                song_sink: Some(sink),
                                remaining: 0.0,
                                on_complete_script: None,
                            });
                            return;
                        }
                    }
                }
            }

            // 3) 音声なし: テキスト長ぶんだけ間を空けて次へ。
            // 終了時スクリプト (end ブロックのみ) は行の終了時に実行する
            // (従来は無音行では結果スクリプトが一切実行されなかった)。
            let dur = (info.response_text.chars().count() as f32 * 0.15).max(2.0);
            self.active = Some(ActiveLine {
                kind: LineKind::Silent,
                song_sink: None,
                remaining: dur,
                on_complete_script: info_end_script_source(&info),
            });
            return;
        }
    }

    /// 毎フレーム更新。
    pub fn update(
        &mut self,
        dt: f32,
        ctx: &EsmMasterContext,
        engine: &mut SoundEngine,
        vm: &mut ScriptVm,
        vfs: &mut VfsManager,
        output: &mut dyn SoundOutput,
    ) {
        if self.tuned.is_none() {
            return;
        }
        // 現在行の終了判定
        if let Some(line) = &mut self.active {
            line.remaining -= dt;
            let finished = match line.kind {
                LineKind::Subtitle => {
                    !engine.active_subtitles.contains_key(&RADIO_SPEAKER)
                }
                LineKind::Song => line
                    .song_sink
                    .as_ref()
                    .map(|s| s.is_empty())
                    .unwrap_or(true),
                LineKind::Silent => line.remaining <= 0.0,
            };
            if finished {
                // 無音行の終了時スクリプトを実行する (ボイス行は
                // SoundEngine の字幕完了側で実行される)。
                if let Some(script) = line.on_complete_script.take() {
                    let _ = vm.execute_result_script(&script, None);
                }
                self.active = None;
            }
        }
        if self.active.is_none() {
            self.start_next_line(ctx, engine, vm, vfs, output);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fo3_esm::records::DialRecord;

    fn dial(id: u32, edid: &str, ty: u8, quest: Option<u32>) -> DialRecord {
        DialRecord {
            form_id: FormId(id),
            edid: edid.to_string(),
            prompt: None,
            dial_type: ty,
            dial_flags: 0,
            priority: 0.0,
            quests: quest.map(FormId).into_iter().collect(),
            info_ids: Vec::new(),
            script_id: None,
            unknown_subrecords: Vec::new(),
        }
    }

    #[test]
    fn discover_groups_radio_topics_by_quest() {
        let mut ctx = EsmMasterContext::default();
        ctx.topic_map.insert(
            "RADIOGNRA".into(),
            (dial(0x10, "RadioGNRA", 7, Some(0x99)), Vec::new()),
        );
        ctx.topic_map.insert(
            "RADIOGNRB".into(),
            (dial(0x11, "RadioGNRB", 7, Some(0x99)), Vec::new()),
        );
        ctx.topic_map.insert(
            "GREETING".into(),
            (dial(0x12, "GREETING", 0, Some(0x99)), Vec::new()),
        );
        ctx.topic_map.insert(
            "RADIOSHARED".into(),
            (dial(0x13, "RadioShared", 7, None), Vec::new()),
        );
        let stations = discover_stations(&ctx);
        // type 7 のみ、クエスト単位で 2 局 (所有あり + 共有プール)
        assert_eq!(stations.len(), 2);
        let gnr = stations.iter().find(|s| s.quest == FormId(0x99)).unwrap();
        assert_eq!(gnr.topics.len(), 2);
        let pool = stations.iter().find(|s| s.quest == FormId(0)).unwrap();
        assert_eq!(pool.topics.len(), 1);
    }

    #[test]
    fn song_folder_mapping() {
        assert_eq!(
            song_folder_for_quest("RadioGalaxyNewsQuest").as_deref(),
            Some("sound\\songs\\radio\\licensed")
        );
        assert_eq!(
            song_folder_for_quest("RadioEnclaveQuest").as_deref(),
            Some("sound\\songs\\radio\\enclave")
        );
        assert_eq!(
            song_folder_for_quest("MS17Radio").as_deref(),
            Some("sound\\songs\\radio\\violin")
        );
        assert_eq!(song_folder_for_quest("FFRadioSignals01"), None);
    }
}
