//! クエスト状態管理およびステージ進行エンジン。
//!
//! 参照元: Gamebryo 2.6 / GECK クエストシステム (`SetStage`, `GetStage`, `GetStageDone`, `SetObjectiveDisplayed`)
//! 参照元: `knowledge/phase10_script_and_event_system.md:Phase 10-C/D`

use fo3_esm::{FormId, QuestRecord};
use std::collections::{HashMap, HashSet};

/// クエスト進行状態マネージャー。
#[derive(Debug, Clone, Default)]
pub struct QuestManager {
    /// 各クエストの現在アクティブなステージ番号 (未開始は 0)
    pub current_stages: HashMap<FormId, u16>,
    /// 到達済みのステージ履歴 (GetStageDone 用)
    pub stage_history: HashMap<FormId, HashSet<u16>>,
    /// 各クエストの目標表示状態 ((QuestFormId, ObjectiveIndex) -> Displayed)
    pub objectives_displayed: HashMap<(FormId, u32), bool>,
    /// 各クエストの目標完了状態 ((QuestFormId, ObjectiveIndex) -> Completed)
    pub objectives_completed: HashMap<(FormId, u32), bool>,
    /// 完了済みクエスト FormID 群
    pub completed_quests: HashSet<FormId>,
    /// クエストに紐づくローカル変数 (QuestFormId -> VarName -> Value)
    pub quest_variables: HashMap<FormId, HashMap<String, f64>>,
    /// 実機 ESM からロードされたクエスト定義レコード群 (FormId -> QuestRecord)
    pub quests: HashMap<FormId, QuestRecord>,
    /// EditorID (大文字) -> Quest FormID 逆引きマップ
    pub edid_map: HashMap<String, FormId>,
    /// HUD / UI 表示用通知キュー
    pub notifications: Vec<String>,
    /// 現在追跡中のアクティブクエスト (SetCurrentQuest / GetCurrentQuest)
    pub current_quest: Option<FormId>,
    /// 各クエストの目標失敗状態 ((QuestFormId, ObjectiveIndex) -> Failed)
    pub objectives_failed: HashMap<(FormId, u32), bool>,
    /// クエストスクリプトの更新インターバル秒数 (QuestFormId -> Seconds)
    pub quest_delays: HashMap<FormId, f32>,
    /// クエストアイテムフラグを持つ FormID 群
    pub quest_items: HashSet<FormId>,
    /// クエストのランタイムフラグバイト (原典 TESQuest オブジェクト +0x3C 相当)。
    /// bit0 (0x01) = 有効 (実行中)、bit1 (0x02) = 完了、bit3 (0x08) = ステージ反復許可。
    /// 参照元: 原典 `TESQuest::SetEnabled` (FUN_0055c690)、完了設定 (FUN_0055c6b0)、
    /// `GetQuestRunning` (FUN_0050fbe0)、`GetQuestCompleted` (FUN_0050fc30)。
    pub quest_flags: HashMap<FormId, u8>,
    /// プレイヤーに解放された会話トピック ID/文字列一覧
    pub topics: HashSet<String>,
}

impl QuestManager {
    /// 新しい QuestManager を生成する。
    pub fn new() -> Self {
        Self::default()
    }

    /// マスター ESM からロードされた全クエスト定義を一括登録する。
    pub fn register_all_quests(
        &mut self,
        quests: HashMap<FormId, QuestRecord>,
        edid_map: HashMap<String, FormId>,
    ) {
        self.quests = quests;
        self.edid_map = edid_map;
        // ランタイムフラグの初期値: QUST DATA 先頭バイト bit0 は
        // 「Start Game Enabled」、bit3 (0x08) は「Allow Repeated Stages」
        // (01節 M-9 是正)。完了ビットはランタイム専用で初期値 0。
        let init_mask = Self::QUEST_FLAG_ENABLED | Self::QUEST_FLAG_ALLOW_REPEATED;
        for (form_id, record) in &self.quests {
            self.quest_flags
                .entry(*form_id)
                .or_insert(record.flags & init_mask);
        }
    }

    /// 単一のクエスト定義レコードを登録する。
    pub fn register_quest(&mut self, record: QuestRecord) {
        if !record.editor_id.is_empty() {
            self.edid_map
                .insert(record.editor_id.to_ascii_uppercase(), record.form_id);
        }
        self.quest_flags.entry(record.form_id).or_insert(
            record.flags & (Self::QUEST_FLAG_ENABLED | Self::QUEST_FLAG_ALLOW_REPEATED),
        );
        self.quests.insert(record.form_id, record);
    }

    /// ランタイムフラグ: 有効 (実行中) ビット。原典 TESQuest +0x3C bit0。
    pub const QUEST_FLAG_ENABLED: u8 = 0x01;
    /// ランタイムフラグ: 完了ビット。原典 TESQuest +0x3C bit1。
    pub const QUEST_FLAG_COMPLETED: u8 = 0x02;
    /// ランタイムフラグ: ステージ反復許可ビット。原典 TESQuest +0x3C bit3。
    /// QUST DATA からこのビットへの初期化対応は原典ローダーで未確認のため
    /// 現状は常に 0 で開始する (SEAMS.md の Step 12 シーム参照)。
    pub const QUEST_FLAG_ALLOW_REPEATED: u8 = 0x08;

    /// クエストのランタイムフラグバイトを取得する (未登録は 0)。
    pub fn quest_flags(&self, quest: FormId) -> u8 {
        self.quest_flags.get(&quest).copied().unwrap_or(0)
    }

    /// クエストの有効/無効を設定する。ステージには一切触れない。
    /// 参照元: 原典 `TESQuest::SetEnabled` (FUN_0055c690) — +0x3C の bit0 を
    /// 設定/解除するのみ。`StartQuest` (FUN_00525000) は引数 1 で、
    /// `StopQuest` (FUN_00525050) は引数 0 でこれを呼ぶ。
    pub fn set_quest_enabled(&mut self, quest: FormId, enabled: bool) {
        let flags = self.quest_flags.entry(quest).or_insert(0);
        if enabled {
            *flags |= Self::QUEST_FLAG_ENABLED;
        } else {
            *flags &= !Self::QUEST_FLAG_ENABLED;
        }
    }

    /// クエストが有効 (実行中) かどうか。
    /// 参照元: 原典 `GetQuestRunning` (FUN_0050fbe0) — +0x3C bit0 をそのまま返す。
    pub fn is_quest_running(&self, quest: FormId) -> bool {
        self.quest_flags(quest) & Self::QUEST_FLAG_ENABLED != 0
    }

    /// ステージ反復が許可されているかどうか (原典 +0x3C bit3)。
    pub fn quest_allows_repeated_stages(&self, quest: FormId) -> bool {
        self.quest_flags(quest) & Self::QUEST_FLAG_ALLOW_REPEATED != 0
    }

    /// クエスト FormID または EditorID から FormId を解決する。
    pub fn resolve_quest_id(&self, identifier: &str) -> Option<FormId> {
        let trimmed = identifier.trim();
        if let Some(stripped) = trimmed
            .strip_prefix("0x")
            .or_else(|| trimmed.strip_prefix("0X"))
        {
            if let Ok(val) = u32::from_str_radix(stripped, 16) {
                return Some(FormId(val));
            }
        }
        if let Ok(val) = trimmed.parse::<u32>() {
            return Some(FormId(val));
        }
        self.edid_map.get(&trimmed.to_ascii_uppercase()).copied()
    }

    /// クエスト定義レコードを取得する。
    pub fn get_quest(&self, quest: FormId) -> Option<&QuestRecord> {
        self.quests.get(&quest)
    }

    /// 指定クエストの目標テキスト (NNAM) を取得する。
    pub fn get_objective_text(&self, quest: FormId, objective: u32) -> Option<&str> {
        self.quests.get(&quest).and_then(|q| {
            q.objectives
                .iter()
                .find(|o| o.index == objective)
                .map(|o| o.text.as_str())
        })
    }

    /// クエストの現在ステージ番号を取得する。未開始の場合は 0 を返す。
    /// 参照元: GECK `GetStage <QuestID>`
    pub fn get_stage(&self, quest: FormId) -> u16 {
        self.current_stages.get(&quest).copied().unwrap_or(0)
    }

    /// クエストの指定ステージに到達済みかどうかを判定する。
    /// 参照元: GECK `GetStageDone <QuestID> <Stage>`
    pub fn get_stage_done(&self, quest: FormId, stage: u16) -> bool {
        self.stage_history
            .get(&quest)
            .map(|history| history.contains(&stage))
            .unwrap_or(false)
    }

    /// 全クエストの到達ステージ履歴 (FormId -> Set<u32>) を取得する。
    pub fn get_stage_history_u32(&self) -> HashMap<FormId, HashSet<u32>> {
        self.stage_history
            .iter()
            .map(|(k, v)| (*k, v.iter().map(|&s| s as u32).collect()))
            .collect()
    }

    /// クエストのステージを設定し、ステージ項目 (Result Script) が実際に
    /// 実行される場合のみそのソースを返す。
    /// 参照元: 原典 TESQuest のステージ設定 (FUN_0055c9c0) とステージ項目
    /// 実行 (FUN_0055e8a0):
    /// 1. クエストのステージ一覧に無い番号は無効で、何も起きない。
    /// 2. 未完了 (またはステージ反復許可) なら有効ビット (+0x3C bit0) を立てる。
    /// 3. 現在ステージ (+0x60) は max(現在, 指定) で、下がることはない。
    ///    `GetStage` (FUN_0055c780) はこの値を返す。
    /// 4. ステージ項目は項目ごとの visited フラグで初回のみ実行される。
    ///    反復許可ビット (+0x3C bit3) がある場合のみ再実行される。
    ///    `GetStageDone` (FUN_0055ca40) はこの visited を返す。
    /// 5. ステージ項目はログエントリの列を持ち、FUN_0055e8a0 は
    ///    全エントリの結果スクリプト (FUN_0055e690) をファイル順に
    ///    実行する。戻り値はその全エントリ分 (実行されない場合は空)。
    ///    実測: CG03 ステージ 5 は 2 エントリで、第 1 エントリの
    ///    `CG03DadRef.enable` が落ちると章全体が進まない (F-15)。
    pub fn set_stage(
        &mut self,
        quest: FormId,
        stage: u16,
        record: Option<&QuestRecord>,
    ) -> Vec<String> {
        self.set_stage_entries(quest, stage, record)
            .into_iter()
            .filter_map(|e| e.script_source)
            .collect()
    }

    /// クエストのステージを設定し、実行対象となるログエントリ列 (CTDA 条件 + SCTX) を返す。
    /// 原典 `FUN_0055e8a0` は各ログエントリの CTDA 条件を評価し、真のもののみ実行する。
    pub fn set_stage_entries(
        &mut self,
        quest: FormId,
        stage: u16,
        record: Option<&QuestRecord>,
    ) -> Vec<fo3_esm::records::QuestStageEntry> {
        // 引数 record が None の場合、内部保持している実機 QuestRecord から自動解決。
        // 借用を先に所有データへ変換しておく (以降は self を変更するため)。
        let effective_record = record.or_else(|| self.quests.get(&quest));
        let quest_name: String = effective_record
            .map(|r| {
                if !r.name.is_empty() {
                    r.name.clone()
                } else {
                    r.editor_id.clone()
                }
            })
            .unwrap_or_else(|| "Unknown Quest".to_string());
        let stage_exists: Option<bool> =
            effective_record.map(|r| r.stages.iter().any(|s| s.index == stage));
        let entries: Vec<fo3_esm::records::QuestStageEntry> = effective_record
            .and_then(|r| r.stages.iter().find(|s| s.index == stage))
            .map(|s| {
                if !s.entries.is_empty() {
                    s.entries.clone()
                } else {
                    s.script_sources
                        .iter()
                        .map(|src| fo3_esm::records::QuestStageEntry {
                            flags: s.flags,
                            conditions: Vec::new(),
                            script_source: Some(src.clone()),
                        })
                        .collect()
                }
            })
            .unwrap_or_default();

        // 1. 存在チェック: レコードで確認できる場合、一覧に無いステージは無効。
        //    レコード自体が無い場合は存在を否定できないため従来どおり進める。
        if stage_exists == Some(false) {
            println!(
                "[QuestManager] クエスト \"{}\" (0x{:08X}) にステージ {} は存在しない — スキップ",
                quest_name, quest.0, stage
            );
            return Vec::new();
        }

        // 2. 有効化の副作用 (未完了、または反復許可がある場合)
        if !self.is_quest_completed(quest) || self.quest_allows_repeated_stages(quest) {
            self.set_quest_enabled(quest, true);
        }

        // 3. 現在ステージは単調増加
        let prev_stage = self.get_stage(quest);
        let new_stage = prev_stage.max(stage);
        self.current_stages.insert(quest, new_stage);

        println!(
            "[QuestManager] クエスト \"{}\" (0x{:08X}) ステージ更新: {} -> {}",
            quest_name, quest.0, prev_stage, new_stage
        );

        // クエスト新規開始時の通知
        if prev_stage == 0 && new_stage > 0 {
            let notif = format!("[Quest Started] {}", quest_name);
            self.notifications.push(notif);
        }

        // 4. visited ゲート: 実行済みステージ項目は再実行しない
        //    (反復許可ビットがある場合を除く)
        let already_done = self
            .stage_history
            .get(&quest)
            .map(|h| h.contains(&stage))
            .unwrap_or(false);
        if already_done && !self.quest_allows_repeated_stages(quest) {
            println!(
                "[QuestManager] クエスト \"{}\" (0x{:08X}) ステージ {} は既に実行済み — スキップ",
                quest_name, quest.0, stage
            );
            return Vec::new();
        }
        self.stage_history.entry(quest).or_default().insert(stage);

        entries
    }

    /// クエスト目標の表示状態を設定する。
    /// 参照元: GECK `SetObjectiveDisplayed <QuestID> <ObjectiveIndex> <Flag>`
    pub fn set_objective_displayed(&mut self, quest: FormId, objective: u32, displayed: bool) {
        self.objectives_displayed
            .insert((quest, objective), displayed);
        let obj_text = self.get_objective_text(quest, objective).unwrap_or("");
        println!(
            "[QuestManager] クエスト 0x{:08X} 目標 {} (\"{}\") 表示設定: {}",
            quest.0, objective, obj_text, displayed
        );

        if displayed && !obj_text.is_empty() {
            let notif = format!("[Objective Added] {}", obj_text);
            self.notifications.push(notif);
        }
    }

    /// クエスト目標が表示中かどうかを取得する。
    pub fn is_objective_displayed(&self, quest: FormId, objective: u32) -> bool {
        self.objectives_displayed
            .get(&(quest, objective))
            .copied()
            .unwrap_or(false)
    }

    /// クエスト目標の完了状態を設定する。
    /// 参照元: GECK `SetObjectiveCompleted <QuestID> <ObjectiveIndex> <Flag>`
    pub fn set_objective_completed(&mut self, quest: FormId, objective: u32, completed: bool) {
        self.objectives_completed
            .insert((quest, objective), completed);
        let obj_text = self.get_objective_text(quest, objective).unwrap_or("");
        println!(
            "[QuestManager] クエスト 0x{:08X} 目標 {} (\"{}\") 完了設定: {}",
            quest.0, objective, obj_text, completed
        );

        if completed && !obj_text.is_empty() {
            let notif = format!("[Objective Completed] {}", obj_text);
            self.notifications.push(notif);
        }
    }

    /// クエスト目標が完了しているかどうかを取得する。
    /// 参照元: GECK `GetObjectiveCompleted <QuestID> <ObjectiveIndex>`
    pub fn is_objective_completed(&self, quest: FormId, objective: u32) -> bool {
        self.objectives_completed
            .get(&(quest, objective))
            .copied()
            .unwrap_or(false)
    }

    /// クエストを完了状態にする。有効ビットには触れない。
    /// 参照元: 原典 `CompleteQuest` (FUN_005250a0) → FUN_0055c6b0 —
    /// +0x3C bit1 を立てるのみで、bit0 (有効) は変更しない。
    pub fn complete_quest(&mut self, quest: FormId) {
        let flags = self.quest_flags.entry(quest).or_insert(0);
        *flags |= Self::QUEST_FLAG_COMPLETED;
        self.completed_quests.insert(quest);
        let quest_name = self
            .quests
            .get(&quest)
            .map(|r| {
                if !r.name.is_empty() {
                    r.name.as_str()
                } else {
                    r.editor_id.as_str()
                }
            })
            .unwrap_or("Unknown Quest");
        println!(
            "[QuestManager] クエスト \"{}\" (0x{:08X}) 完了",
            quest_name, quest.0
        );
        let notif = format!("[Quest Completed] {}", quest_name);
        self.notifications.push(notif);
    }

    /// クエストが完了しているかどうかを判定する。
    /// 参照元: 原典 `GetQuestCompleted` (FUN_0050fc30) — +0x3C bit1 をそのまま返す。
    pub fn is_quest_completed(&self, quest: FormId) -> bool {
        self.quest_flags(quest) & Self::QUEST_FLAG_COMPLETED != 0
            || self.completed_quests.contains(&quest)
    }

    /// クエスト変数を設定する。
    /// クエスト変数を取得する。
    pub fn get_quest_variable(&self, quest: FormId, name: &str) -> Option<f64> {
        self.quest_variables
            .get(&quest)
            .and_then(|vars| vars.get(&name.to_ascii_lowercase()).copied())
    }

    /// クエスト変数を設定
    pub fn set_quest_variable(&mut self, quest: FormId, name: &str, value: f64) {
        self.quest_variables
            .entry(quest)
            .or_default()
            .insert(name.to_ascii_lowercase(), value);
    }

    /// クエストの進行状態、目標、履歴、変数をリセットする。
    /// 原典 `TESQuest::FUN_0055cac0` (`decomp/src/f3staging/f3blk_00540000_o2.cpp:31912-32010`) 準拠:
    /// - 現在ステージ (`current_stages`) は保持する。
    /// - フラグは bit1 (COMPLETED 0x02) と bit6 (0x40) を落とし、bit4 (0x10) が
    ///   立っていれば有効 bit0 (0x01) を立て直す。
    pub fn reset_quest(&mut self, quest: FormId) {
        self.stage_history.remove(&quest);
        self.objectives_displayed.retain(|(q, _), _| *q != quest);
        self.objectives_completed.retain(|(q, _), _| *q != quest);
        self.objectives_failed.retain(|(q, _), _| *q != quest);
        self.completed_quests.remove(&quest);
        if let Some(flags) = self.quest_flags.get_mut(&quest) {
            *flags &= !(0x02 | 0x40);
            if (*flags & 0x10) != 0 {
                *flags |= 0x01;
            }
        }
        self.quest_variables.remove(&quest);
        if self.current_quest == Some(quest) {
            self.current_quest = None;
        }
    }

    /// 目標の失敗状態を設定する。
    /// 参照元: GECK: SetObjectiveFailed <QuestID> <ObjectiveIndex> <Failed>
    pub fn set_objective_failed(&mut self, quest: FormId, objective: u32, failed: bool) {
        if failed {
            self.objectives_failed.insert((quest, objective), true);
            // 失敗時は完了フラグを落とす
            self.objectives_completed.remove(&(quest, objective));
        } else {
            self.objectives_failed.remove(&(quest, objective));
        }
    }

    /// 目標が失敗しているかどうか判定する。
    /// 参照元: GECK: GetObjectiveFailed <QuestID> <ObjectiveIndex>
    pub fn is_objective_failed(&self, quest: FormId, objective: u32) -> bool {
        self.objectives_failed
            .get(&(quest, objective))
            .copied()
            .unwrap_or(false)
    }

    /// クエストに定義されているすべての目標を完了済みにする。
    /// 参照元: GECK: CompleteAllObjectives <QuestID>
    pub fn complete_all_objectives(&mut self, quest: FormId) {
        if let Some(record) = self.quests.get(&quest) {
            for obj in &record.objectives {
                self.objectives_completed
                    .insert((quest, obj.index as u32), true);
                self.objectives_failed.remove(&(quest, obj.index as u32));
            }
        }
    }

    /// クエストに定義されているすべての目標を失敗状態にする。
    /// 参照元: GECK: FailAllObjectives <QuestID>
    pub fn fail_all_objectives(&mut self, quest: FormId) {
        if let Some(record) = self.quests.get(&quest) {
            for obj in &record.objectives {
                self.objectives_failed
                    .insert((quest, obj.index as u32), true);
                self.objectives_completed.remove(&(quest, obj.index as u32));
            }
        }
    }

    /// 現在追跡中のアクティブクエストを設定する。
    /// 参照元: GECK: SetCurrentQuest <QuestID>
    pub fn set_current_quest(&mut self, quest: FormId) {
        self.current_quest = Some(quest);
    }

    /// 現在追跡中のアクティブクエストを取得する。
    /// 参照元: GECK: GetCurrentQuest
    pub fn get_current_quest(&self) -> Option<FormId> {
        self.current_quest
    }

    /// クエストスクリプトの更新遅延時間（秒）を設定する。
    /// 参照元: GECK: SetQuestDelay <QuestID> <DelayFloat>
    pub fn set_quest_delay(&mut self, quest: FormId, delay: f32) {
        self.quest_delays.insert(quest, delay);
    }

    /// クエストスクリプトの更新遅延時間（秒）を取得する（デフォルト 5.0 秒）。
    /// 参照元: GECK: GetQuestDelay <QuestID>
    pub fn get_quest_delay(&self, quest: FormId) -> f32 {
        self.quest_delays.get(&quest).copied().unwrap_or(5.0)
    }

    /// クエストアイテム属性を設定する。
    /// 参照元: GECK: SetQuestObject <FormID> <1/0>
    pub fn set_quest_item(&mut self, item: FormId, is_quest: bool) {
        if is_quest {
            self.quest_items.insert(item);
        } else {
            self.quest_items.remove(&item);
        }
    }

    /// クエストアイテムかどうかを判定する。
    /// 参照元: GECK: IsQuestObject <FormID>
    pub fn is_quest_item(&self, item: FormId) -> bool {
        self.quest_items.contains(&item)
    }

    /// 会話トピックを追加する。
    /// 参照元: GECK: AddTopic <TopicID>
    pub fn add_topic(&mut self, topic: &str) {
        self.topics.insert(topic.to_ascii_lowercase());
    }

    /// 会話トピックを削除する。
    /// 参照元: GECK: RemoveTopic <TopicID>
    pub fn remove_topic(&mut self, topic: &str) {
        self.topics.remove(&topic.to_ascii_lowercase());
    }

    /// 会話トピックを所持しているか判定する。
    pub fn has_topic(&self, topic: &str) -> bool {
        self.topics.contains(&topic.to_ascii_lowercase())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fo3_esm::QuestStage;

    #[test]
    fn test_quest_manager_stages_and_objectives() {
        let mut qm = QuestManager::new();
        let q_id = FormId(0x00014E87); // MQ01

        let mut record = QuestRecord {
            form_id: q_id,
            editor_id: "MQ01".to_string(),
            name: "Following in His Footsteps".to_string(),
            ..Default::default()
        };
        record.stages.push(QuestStage {
            index: 10,
            flags: 0,
            script_sources: vec!["SetObjectiveDisplayed MQ01 10 1".to_string()],
            entries: Vec::new(),
        });
        record.stages.push(QuestStage {
            index: 20,
            flags: 0,
            script_sources: Vec::new(),
            entries: Vec::new(),
        });

        assert_eq!(qm.get_stage(q_id), 0);
        assert!(!qm.get_stage_done(q_id, 10));

        let script = qm.set_stage(q_id, 10, Some(&record));
        assert_eq!(script, vec!["SetObjectiveDisplayed MQ01 10 1".to_string()]);
        assert_eq!(qm.get_stage(q_id), 10);
        assert!(qm.get_stage_done(q_id, 10));

        // クエスト事前登録による record=None 時の自動解決テスト
        qm.register_quest(record);
        let script20 = qm.set_stage(q_id, 20, None);
        assert!(script20.is_empty());
        assert_eq!(qm.get_stage(q_id), 20);
        assert!(qm.get_stage_done(q_id, 10));
        assert!(qm.get_stage_done(q_id, 20));

        // 通知キューの検証 ([Quest Started] Following in His Footsteps)
        assert_eq!(qm.notifications.len(), 1);
        assert_eq!(
            qm.notifications[0],
            "[Quest Started] Following in His Footsteps"
        );

        // 目標テスト
        qm.set_objective_displayed(q_id, 10, true);
        assert!(qm.is_objective_displayed(q_id, 10));
        assert!(!qm.is_objective_displayed(q_id, 20));
    }

    fn record_with_stages(q_id: FormId, flags: u8, stages: &[u16]) -> QuestRecord {
        let mut record = QuestRecord {
            form_id: q_id,
            editor_id: "TQ".to_string(),
            flags,
            ..Default::default()
        };
        for &index in stages {
            record.stages.push(QuestStage {
                index,
                flags: 0,
                script_sources: vec![format!("; stage {index}")],
                entries: Vec::new(),
            });
        }
        record
    }

    #[test]
    fn quest_running_model_follows_canon_flags() {
        // 参照元: 原典 TESQuest +0x3C — StartQuest (FUN_00525000) /
        // StopQuest (FUN_00525050) は SetEnabled (FUN_0055c690) 経由で
        // bit0 のみを操作し、CompleteQuest (FUN_005250a0 → FUN_0055c6b0) は
        // bit1 のみを立てる。GetQuestRunning (FUN_0050fbe0) は bit0、
        // GetQuestCompleted (FUN_0050fc30) は bit1 を返す。
        let mut qm = QuestManager::new();
        let q_id = FormId(0x0000F001);
        qm.register_quest(record_with_stages(q_id, 0, &[10]));

        assert!(!qm.is_quest_running(q_id));
        assert!(!qm.is_quest_completed(q_id));

        // StartQuest: 有効化のみ。ステージは動かない。
        qm.set_quest_enabled(q_id, true);
        assert!(qm.is_quest_running(q_id));
        assert_eq!(qm.get_stage(q_id), 0);
        assert!(!qm.is_quest_completed(q_id));

        // StopQuest: 無効化のみ。完了にはならない。
        qm.set_quest_enabled(q_id, false);
        assert!(!qm.is_quest_running(q_id));
        assert!(!qm.is_quest_completed(q_id));

        // CompleteQuest: 完了ビットのみ。有効ビットは元のまま (ここでは無効)。
        qm.complete_quest(q_id);
        assert!(qm.is_quest_completed(q_id));
        assert!(!qm.is_quest_running(q_id));

        // Start Game Enabled (QUST DATA bit0) のクエストは登録時点で実行中。
        let q2 = FormId(0x0000F002);
        qm.register_quest(record_with_stages(q2, 0x01, &[10]));
        assert!(qm.is_quest_running(q2));
    }

    #[test]
    fn set_stage_follows_canon_semantics() {
        // 参照元: 原典 FUN_0055c9c0 (SetStage 本体) と FUN_0055e8a0
        // (ステージ項目実行)。期待値は原典の処理順序から導いた。
        let mut qm = QuestManager::new();
        let q_id = FormId(0x0000F003);
        qm.register_quest(record_with_stages(q_id, 0, &[0, 5, 10, 20]));

        // 一覧に無いステージは無効: 状態は一切変わらない。
        assert!(qm.set_stage(q_id, 99, None).is_empty());
        assert_eq!(qm.get_stage(q_id), 0);
        assert!(!qm.is_quest_running(q_id));

        // 正常な SetStage: Result Script が返り、有効化の副作用がある。
        assert_eq!(qm.set_stage(q_id, 5, None), vec!["; stage 5".to_string()]);
        assert_eq!(qm.get_stage(q_id), 5);
        assert!(qm.is_quest_running(q_id));
        assert!(qm.get_stage_done(q_id, 5));

        // 同じステージの再設定: 項目は再実行されない (visited ゲート)。
        assert!(qm.set_stage(q_id, 5, None).is_empty());
        assert_eq!(qm.get_stage(q_id), 5);

        // 大きいステージへ進めた後、小さい未実行ステージを設定すると
        // 項目は実行されるが現在ステージは下がらない (max 規則)。
        assert!(!qm.set_stage(q_id, 20, None).is_empty());
        assert_eq!(qm.get_stage(q_id), 20);
        assert_eq!(
            qm.set_stage(q_id, 10, None),
            vec!["; stage 10".to_string()]
        );
        assert_eq!(qm.get_stage(q_id), 20);
        assert!(qm.get_stage_done(q_id, 10));
    }

    #[test]
    fn set_stage_executes_all_log_entries() {
        // F-15 回帰: 1 ステージに複数のログエントリがある場合、
        // 原典 FUN_0055e8a0 は全エントリを実行する。実データ例:
        // CG03 ステージ 5 (第 1 エントリ = CG03DadRef.enable、
        // 第 2 エントリ = AddToFaction 群)。
        let mut qm = QuestManager::new();
        let q_id = FormId(0x0000F004);
        let mut record = QuestRecord {
            form_id: q_id,
            editor_id: "TQ2".to_string(),
            ..Default::default()
        };
        record.stages.push(QuestStage {
            index: 5,
            flags: 0,
            script_sources: vec![
                "CG03DadRef.enable".to_string(),
                "CG03ButchREF.addToFaction playerFaction 0".to_string(),
            ],
            entries: Vec::new(),
        });
        qm.register_quest(record);
        assert_eq!(
            qm.set_stage(q_id, 5, None),
            vec![
                "CG03DadRef.enable".to_string(),
                "CG03ButchREF.addToFaction playerFaction 0".to_string(),
            ]
        );
        // visited ゲートはステージ項目単位: 再設定では全エントリ
        // とも再実行されない。
        assert!(qm.set_stage(q_id, 5, None).is_empty());
    }
}
