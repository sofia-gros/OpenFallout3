//! エンジン状態 (`ScriptVm`) と .fos の間のマッピング。
//!
//! # マッピングされる面 (V4b の対象)
//! - ヘッダ項目 (プレイヤー名/レベル/カルマ称号/現在地名/プレイ時間)
    //!   とプラグイン列
//! - クエストごとの到達ステージ集合 (QUST 変更レコードのステージブロック)
//! - クエストに付属するスクリプト変数 (TESScript ブロック)
//! - プレイヤー／ワールド位置状態 (グローバルデータ タイプ 1、
//!   [`crate::global_data::PlayerWorldState`])。`ScriptVm` の面では
//!   ないため capture/apply の対象外で、呼び出し側が
//!   `EngineSaveState::player_world` を直接出し入れする。プレイヤーの
//!   向き (回転) は原典のタイプ 1 自体に含まれないため対象外
//!   (根拠は `global_data` モジュール冒頭)。
//!
//! # キャプチャされるがファイルへは未出力の面 (後続フェーズの入力)
//! - グローバル変数値: GLOB (タイプ 4) は変更レコード表に無く、原典では
//!   グローバルデータ側に載る。その payload 形式が未解明のため未出力。
//! - クエスト完了フラグ・目標 (objectives) の状態・クエスト遅延:
//!   原典ではステージのログエントリ側に載るが、ログエントリのバイト意味が
//!   未解明のため、到達ステージ集合のみを往復させる。現在ステージは
//!   ロード時に「到達した最大ステージ」として導出される (原典のモデルと
//!   同じく、ステージ状態はステージ単位で保持される)。
//! - インベントリ、オブジェクトの有効/無効/解錠集合、アクター値、
//!   名前キーで保持されるクエスト変数 (`quest_variables`): 原典では
//!   REFR/ACHR レコードや ExtraDataList 側に載る XL 領域。
//!
//! # 原典が保存するが本エンジンがまだ保持していない面
//! - セル/ワールドスペースの変更状態、アクターのプロセス状態、生成・
//!   移動参照の初期データブロック、天気/時間帯などのグローバルデータ
//!   ペイロード (タイプ 0..=11, 1000)、Pip-Boy 状態、実績など。
//!   これらは PLAN の後続フェーズ (7〜12) の入力である。

use std::collections::{HashMap, HashSet};

use fo3_esm::FormId;
use fo3_script::scda::Value as ScdaValue;
use fo3_script::ScriptVm;

use crate::file::{GlobalDataEntry, SaveFile};
use crate::global_data::{PlayerWorldState, GLOBAL_DATA_TYPE_PLAYER_WORLD};
use crate::header::SaveHeader;
use crate::payload::{QuestBlock, QuestStageEntry, ScriptBlock, ScriptVar, ScriptVarValue};
use crate::record::{form_type_for_index, ChangeRecord, FORM_TYPE_QUEST, QUEST_TYPE_INDEX};

/// ヘッダ項目とプラグイン列 (キャプチャ時に呼び出し側が与える)。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SaveMeta {
    pub player_name: String,
    pub player_level: u32,
    /// カルマ称号 (ヘッダのソース A)。
    pub karma_title: String,
    /// 現在地名 (ヘッダのソース B)。
    pub location_name: String,
    /// プレイ時間文字列 (ヘッダのソース D)。
    pub play_time: String,
    pub plugins: Vec<String>,
}

/// クエスト 1 件のセーブ状態。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QuestSaveState {
    pub quest: FormId,
    pub current_stage: u16,
    /// 到達したステージの集合 (昇順)。
    pub reached_stages: Vec<u16>,
    pub completed: bool,
    pub objectives_displayed: Vec<u32>,
    pub objectives_completed: Vec<u32>,
    pub objectives_failed: Vec<u32>,
}

/// エンジン状態のスナップショット。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EngineSaveState {
    pub meta: SaveMeta,
    pub quests: Vec<QuestSaveState>,
    /// (所有フォーム, 変数 index, 値)。所有者がクエストのものは
    /// ファイル往復の対象、それ以外はキャプチャのみ。
    pub script_vars: Vec<(FormId, u16, ScriptVarValue)>,
    /// グローバル変数値 (キャプチャのみ、未出力 — モジュール冒頭参照)。
    pub globals: Vec<(FormId, f64)>,
    /// プレイヤー／ワールド位置状態 (グローバルデータ タイプ 1)。
    /// `ScriptVm` は保持しないため capture では常に `None` で、
    /// 呼び出し側が保存前に設定し、ロード後に読み取る。
    /// ファイル往復の対象 (to_save_file / from_save_file)。
    pub player_world: Option<PlayerWorldState>,
}

impl EngineSaveState {
    /// `ScriptVm` の現在状態をキャプチャする。
    pub fn capture(vm: &ScriptVm, meta: SaveMeta) -> Self {
        let qm = &vm.quest_manager;
        let mut quest_ids: HashSet<FormId> = HashSet::new();
        quest_ids.extend(qm.current_stages.keys().copied());
        quest_ids.extend(qm.stage_history.keys().copied());
        quest_ids.extend(qm.completed_quests.iter().copied());

        let mut quests: Vec<QuestSaveState> = quest_ids
            .into_iter()
            .map(|quest| {
                let mut reached: HashSet<u16> = qm
                    .stage_history
                    .get(&quest)
                    .map(|s| s.iter().copied().collect())
                    .unwrap_or_default();
                if let Some(&cur) = qm.current_stages.get(&quest) {
                    if cur > 0 {
                        reached.insert(cur);
                    }
                }
                let mut reached: Vec<u16> = reached.into_iter().collect();
                reached.sort_unstable();
                let pick = |map: &HashMap<(FormId, u32), bool>| -> Vec<u32> {
                    let mut v: Vec<u32> = map
                        .iter()
                        .filter(|((q, _), on)| *q == quest && **on)
                        .map(|((_, obj), _)| *obj)
                        .collect();
                    v.sort_unstable();
                    v
                };
                QuestSaveState {
                    quest,
                    current_stage: qm.current_stages.get(&quest).copied().unwrap_or(0),
                    reached_stages: reached,
                    completed: qm.completed_quests.contains(&quest),
                    objectives_displayed: pick(&qm.objectives_displayed),
                    objectives_completed: pick(&qm.objectives_completed),
                    objectives_failed: pick(&qm.objectives_failed),
                }
            })
            .collect();
        quests.sort_by_key(|q| q.quest.0);

        // 文字列型の変数 (ScdaValue::Str) は原典の保存形式に文字列
        // エンコーディングが無いため永続化対象外 (キャプチャしない)。
        let mut script_vars: Vec<(FormId, u16, ScriptVarValue)> = vm
            .scda_vars
            .iter()
            .filter_map(|((owner, index), value)| {
                let v = match value {
                    ScdaValue::Ref(f) => ScriptVarValue::Ref(f.0),
                    ScdaValue::Num(n) => ScriptVarValue::Float(*n),
                    ScdaValue::Str(_) => return None,
                };
                Some((*owner, *index, v))
            })
            .collect();
        script_vars.sort_by_key(|(owner, index, _)| (owner.0, *index));

        let mut globals: Vec<(FormId, f64)> =
            vm.globals_by_id.iter().map(|(id, v)| (*id, *v)).collect();
        globals.sort_by_key(|(id, _)| id.0);

        Self {
            meta,
            quests,
            script_vars,
            globals,
            // プレイヤー位置は ScriptVm の面ではない (冒頭参照)。
            player_world: None,
        }
    }

    /// スナップショットを `ScriptVm` へ復元する (キャプチャ面すべて)。
    /// `player_world` は `ScriptVm` の面ではないため、ここでは触らない
    /// (呼び出し側が読み取ってプレイヤーへ適用する)。
    pub fn apply(&self, vm: &mut ScriptVm) {
        vm.globals_by_id = self.globals.iter().copied().collect();
        vm.scda_vars = self
            .script_vars
            .iter()
            .map(|(owner, index, value)| {
                let v = match value {
                    ScriptVarValue::Ref(f) => ScdaValue::Ref(FormId(*f)),
                    ScriptVarValue::Float(n) => ScdaValue::Num(*n),
                };
                ((*owner, *index), v)
            })
            .collect();

        let qm = &mut vm.quest_manager;
        qm.current_stages.clear();
        qm.stage_history.clear();
        qm.completed_quests.clear();
        qm.objectives_displayed.clear();
        qm.objectives_completed.clear();
        qm.objectives_failed.clear();
        for q in &self.quests {
            if q.current_stage > 0 || !q.reached_stages.is_empty() {
                qm.current_stages.insert(q.quest, q.current_stage);
            }
            if !q.reached_stages.is_empty() {
                qm.stage_history
                    .insert(q.quest, q.reached_stages.iter().copied().collect());
            }
            if q.completed {
                qm.completed_quests.insert(q.quest);
            }
            for obj in &q.objectives_displayed {
                qm.objectives_displayed.insert((q.quest, *obj), true);
            }
            for obj in &q.objectives_completed {
                qm.objectives_completed.insert((q.quest, *obj), true);
            }
            for obj in &q.objectives_failed {
                qm.objectives_failed.insert((q.quest, *obj), true);
            }
        }
    }

    /// ファイル化する (マッピングされる面のみ)。
    pub fn to_save_file(&self) -> SaveFile {
        let mut file = SaveFile {
            header: SaveHeader {
                player_name: self.meta.player_name.clone().into_bytes(),
                karma_title: self.meta.karma_title.clone().into_bytes(),
                player_level: self.meta.player_level,
                location_name: self.meta.location_name.clone().into_bytes(),
                play_time: self.meta.play_time.clone().into_bytes(),
                ..SaveHeader::default()
            },
            plugins: self.meta.plugins.clone(),
            ..SaveFile::default()
        };

        for quest in &self.quests {
            let vars: Vec<ScriptVar> = self
                .script_vars
                .iter()
                .filter(|(owner, _, _)| *owner == quest.quest)
                .map(|(_, index, value)| ScriptVar {
                    id: *index as u32,
                    value: *value,
                })
                .collect();
            // 実セーブの文法: payload は spacer フレーミングの
            // セクション列 (クエスト本体 + スクリプトは同一 payload 内)。
            let quest_block = QuestBlock {
                base_data: None,
                quest_flags: None,
                float_field: None,
                stages: if quest.reached_stages.is_empty() {
                    None
                } else {
                    Some(
                        quest
                            .reached_stages
                            .iter()
                            .filter(|s| **s <= u8::MAX as u16)
                            .map(|s| QuestStageEntry {
                                stage_index: *s as u8,
                                byte2: 0,
                                log_entries: Vec::new(),
                            })
                            .collect(),
                    )
                },
                script: if vars.is_empty() {
                    None
                } else {
                    Some(ScriptBlock { vars, tail: None })
                },
                pairs: None,
            };
            let flags = quest_block.change_flags();
            if flags == 0 {
                continue;
            }
            let data = quest_block
                .encode()
                .expect("quest payload counts always fit the u8 count fields");
            file.change_records.push(ChangeRecord {
                ref_id: quest.quest.0,
                change_flags: flags,
                form_type_index: QUEST_TYPE_INDEX,
                version: crate::header::BODY_VERSION,
                data,
            });
        }

        // グローバルデータ タイプ 1 (プレイヤー／ワールド位置状態)。
        // 原典の表 1 はタイプ 0..=11 の列で、本エンジンが書き出す
        // グローバルデータは現状この 1 件のみ。
        if let Some(player_world) = &self.player_world {
            file.global_data.push(GlobalDataEntry {
                type_id: GLOBAL_DATA_TYPE_PLAYER_WORLD,
                data: player_world.encode(),
            });
        }
        file
    }

    /// ファイルから復元する (マッピングされる面のみ)。
    /// QUST レコード以外は対象外で、壊れたブロックはそのレコードを
    /// スキップする (ファイル読み取り自体の厳密さは `SaveFile::read` が担う)。
    pub fn from_save_file(file: &SaveFile) -> Self {
        let meta = SaveMeta {
            player_name: String::from_utf8_lossy(&file.header.player_name).into_owned(),
            player_level: file.header.player_level,
            karma_title: String::from_utf8_lossy(&file.header.karma_title).into_owned(),
            location_name: String::from_utf8_lossy(&file.header.location_name).into_owned(),
            play_time: String::from_utf8_lossy(&file.header.play_time).into_owned(),
            plugins: file.plugins.clone(),
        };
        let mut state = EngineSaveState {
            meta,
            ..Default::default()
        };

        // グローバルデータ タイプ 1 (プレイヤー／ワールド位置状態)。
        // 壊れたエントリはクエストレコードと同様に読み飛ばす
        // (ファイル自体の厳密さは `SaveFile::read` が担う)。
        state.player_world = file
            .global_data
            .iter()
            .find(|e| e.type_id == GLOBAL_DATA_TYPE_PLAYER_WORLD)
            .and_then(|e| PlayerWorldState::decode(&e.data).ok());

        for record in &file.change_records {
            if form_type_for_index(record.form_type_index) != Some(FORM_TYPE_QUEST) {
                continue;
            }
            let Ok(quest_block) =
                QuestBlock::decode(&record.data, record.change_flags)
            else {
                continue;
            };
            let mut reached: Vec<u16> = quest_block
                .stages
                .as_deref()
                .unwrap_or(&[])
                .iter()
                .map(|s| s.stage_index as u16)
                .collect();
            reached.sort_unstable();
            reached.dedup();
            state.quests.push(QuestSaveState {
                quest: FormId(record.ref_id),
                current_stage: reached.last().copied().unwrap_or(0),
                reached_stages: reached,
                ..Default::default()
            });
            if let Some(script) = &quest_block.script {
                for var in &script.vars {
                    state
                        .script_vars
                        .push((FormId(record.ref_id), var.id as u16, var.value));
                }
            }
        }
        state.quests.sort_by_key(|q| q.quest.0);
        state
            .script_vars
            .sort_by_key(|(owner, index, _)| (owner.0, *index));
        state
    }
}
