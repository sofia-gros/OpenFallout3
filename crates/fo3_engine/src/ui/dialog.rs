//! 会話ダイアログの状態モデルおよび選択・遷移管理。
//!
//! 描画 (テキストバッチ生成) は提示側 (`fo3_game` の
//! `ui::dialog::render`) に残り、本モジュールは状態と遷移だけを
//! 担う (Phase 3 Step 8 S8-7 で `fo3_viewer` から移送)。
//!
//! 参照元:
//! - `menus/dialog/dialog_menu.xml`
//! - `references/openmw/components/esm4/loaddial.hpp`, `loadinfo.hpp`

use fo3_esm::FormId;
use fo3_script::ScriptVm;
/// 実機 `menus/dialog/dialog_menu.xml` の `_ShowingText` に対応する画面表示フェーズ。
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum DialogPhase {
    /// NPC のセリフ発言表示フェーズ (`_ShowingText = true`)
    ShowingSpeech,
    /// プレイヤーのトピック選択肢一覧フェーズ (`_ShowingText = false`)
    ShowingTopics,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DialogChoice {
    /// 選択肢プロンプト表示テキスト (例: "あなたの父について教えてくれ")
    pub prompt: String,
    /// 選択時に NPC が返す応答セリフテキスト
    pub response: String,
    /// 会話を終了する選択肢か (Goodbye フラグ)
    pub is_goodbye: bool,
    /// 選択時に応答の開始で実行される INFO の開始時スクリプト (begin ブロックのみ、S-PD-1)
    pub begin_script: Option<String>,
    /// 応答の表示終了時に実行される INFO の終了時スクリプト (end ブロックのみ、S-PD-1)
    pub end_script: Option<String>,
    /// この選択肢が属する INFO レコードの FormID
    pub info_form_id: Option<FormId>,
    /// 一度だけ発言 (SayOnce) — 選択後に選択肢一覧から除去される
    pub say_once: bool,
    /// スピーチチャレンジの成功率 (%)。`Some` の場合、選択時にロールする。
    /// 構築側 (interact) が原典 `FUN_00585330` の式で算出する。
    pub challenge_chance: Option<f32>,
    /// チャレンジ失敗時に話者へ適用する好感度変化 (原典 `FUN_005853d0`)。
    /// 構築側 (interact) が成功率と同時に算出する。
    pub challenge_failure_disposition: Option<f32>,
    /// チャレンジ失敗時に表示する NPC セリフ (構築側が用意)
    pub failure_response: Option<String>,
    /// 選択成功時に会話へ追加される選択肢 (INFO の `TCLT` 由来)
    pub added_choices: Vec<DialogChoice>,
    /// チャレンジ失敗時に会話へ追加される選択肢 (INFO の `TCLF` 由来)
    pub failure_choices: Vec<DialogChoice>,
}

impl DialogChoice {
    /// 特殊動作のない単純な選択肢を構築する。
    pub fn simple(
        prompt: String,
        response: String,
        is_goodbye: bool,
        begin_script: Option<String>,
        end_script: Option<String>,
        info_form_id: Option<FormId>,
    ) -> Self {
        Self {
            prompt,
            response,
            is_goodbye,
            begin_script,
            end_script,
            info_form_id,
            say_once: false,
            challenge_chance: None,
            challenge_failure_disposition: None,
            failure_response: None,
            added_choices: Vec::new(),
            failure_choices: Vec::new(),
        }
    }
}

/// 会話ダイアログの実行状態。
///
/// 実機 `menus/dialog/dialog_menu.xml` の階層構造および `_ShowingText` 状態マシンを完全再現。
#[derive(Clone, Debug)]
pub struct DialogState {
    /// 話しかけている NPC の表示名
    pub npc_name: String,
    /// 現在表示されている NPC の発言セリフ
    pub current_speech: String,
    /// プレイヤーの選択肢一覧
    pub choices: Vec<DialogChoice>,
    /// 現在カーソルが当たっている選択肢インデックス
    pub selected_index: usize,
    /// 現在の表示フェーズ (NPCセリフ表示 ⇔ トピック一覧)
    pub phase: DialogPhase,
    /// 直前の選択肢が Goodbye だったか (セリフ表示後に会話終了するためのフラグ)
    pub is_goodbye_pending: bool,
    /// 会話が終了状態（閉じるべき状態）か
    pub is_closed: bool,
    /// 会話相手 (話者) のベース FormID。チャレンジ失敗時の好感度適用先。
    pub speaker: Option<FormId>,
    /// 実機 `menus/dialog/dialog_menu.xml` ランタイム (利用可能な場合)
    pub menu_runtime: Option<fo3_render::MenuRuntime>,
    /// 表示中の応答の終了時スクリプト (セリフ表示フェーズの終了時に
    /// 1 回だけ実行される。S-PD-1 の begin/end 分離に伴い新設)。
    /// (スクリプトソース, 対象 INFO の FormID)
    pending_end_script: Option<(String, Option<FormId>)>,
    /// 挨拶 INFO の開始時スクリプト (会話開始時に 1 回だけ実行される)。
    /// 原典では挨拶も通常の応答と同じく INFO の result script を
    /// begin/end で実行する (例: CG04Amata の挨拶 INFO 0x0002574D の
    /// begin が `setstage CG04 4` を担う)。
    /// (スクリプトソース, 対象 INFO の FormID)
    greeting_begin_script: Option<(String, Option<FormId>)>,
    /// 原典 `MenuTopicManager::FUN_006c93d0` (f3blk_006c0000_o2.cpp:3485-3514) 準拠:
    /// 話者の通常 TopLevel トピック一覧 (TCLT を持たない応答の終了後に復帰する先)。
    top_level_choices: Vec<DialogChoice>,
    /// 直前に選択した応答の終了後に現在リストを置換する TCLT 選択肢 (`Some([])` なら
    /// `top_level_choices` へ復帰、`Some(non_empty)` ならその TCLT のみを提示)。
    pending_next_choices: Option<Vec<DialogChoice>>,
    /// SayOnce で消費済みの INFO FormID 集合 (TopLevel 復帰時に再表示させない)。
    consumed_say_once: std::collections::HashSet<FormId>,
    /// チャレンジロール用の軽量 RNG 状態 (xorshift64)
    rng_state: u64,
}

impl DialogState {
    /// 新しい会話ダイアログ状態を生成する。
    /// 初期状態は NPC の Greeting セリフ表示フェーズ (`DialogPhase::ShowingSpeech`)。
    ///
    /// 原典 `DialogMenu` / `MenuTopicManager` (`f3blk_00620000_o2.cpp:34028`) 準拠:
    /// 偽の「さようなら。」モック選択肢は一切追加しない。会話終了は GOODBYE フラグ
    /// (`0x0001`) または有効トピック 0 件 (`!controller->FUN_006c83c0(1)`) でのみ起こる。
    pub fn new(npc_name: &str, initial_greeting: &str, raw_choices: Vec<DialogChoice>) -> Self {
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9E3779B97F4A7C15);

        Self {
            npc_name: npc_name.to_string(),
            current_speech: initial_greeting.to_string(),
            top_level_choices: raw_choices.clone(),
            choices: raw_choices,
            selected_index: 0,
            phase: DialogPhase::ShowingSpeech,
            is_goodbye_pending: false,
            is_closed: false,
            speaker: None,
            menu_runtime: None,
            pending_end_script: None,
            greeting_begin_script: None,
            pending_next_choices: None,
            consumed_say_once: std::collections::HashSet::new(),
            rng_state: seed | 1,
        }
    }

    /// 話者の通常 TopLevel トピック一覧を設定する (`FUN_006c93d0` の非 TCLT 復帰先)。
    pub fn set_top_level_choices(&mut self, top_level: Vec<DialogChoice>) {
        self.top_level_choices = top_level;
    }

    /// 会話開始時に挨拶の begin スクリプトを即時実行する (原典 `FUN_0063e730` 準拠)。
    pub fn start_with_vm(&mut self, vm: &mut ScriptVm) {
        if let Some((script, info_id)) = self.greeting_begin_script.take() {
            let _ = vm.execute_result_script(&script, info_id);
        }
    }

    /// 挨拶 INFO の begin / end スクリプトを登録する (構築側が
    /// 選択した挨拶 INFO から供給する)。begin は最初の前進時に
    /// 1 回だけ、end は挨拶の表示終了時に pending_end_script として
    /// 実行される (応答 INFO と同じ begin → end の順序)。
    pub fn set_greeting_scripts(
        &mut self,
        begin: Option<String>,
        end: Option<String>,
        info_id: Option<FormId>,
    ) {
        self.greeting_begin_script = begin.map(|s| (s, info_id));
        self.pending_end_script = end.map(|s| (s, info_id));
    }

    /// 未実行の挨拶 begin / end スクリプトをすべて消化する（Escape 強制離脱時用）。
    pub fn flush_pending_scripts(&mut self, vm: &mut ScriptVm) {
        if let Some((script, info_id)) = self.greeting_begin_script.take() {
            let _ = vm.execute_result_script(&script, info_id);
        }
        if let Some((script, info_id)) = self.pending_end_script.take() {
            let _ = vm.execute_result_script(&script, info_id);
        }
    }

    /// 0.0 〜 100.0 のチャレンジロール値を生成する (xorshift64)。
    fn roll_percent(&mut self) -> f32 {
        let mut x = self.rng_state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng_state = x;
        (x % 100_000) as f32 / 1000.0
    }

    /// 選択肢を追加する (同一 INFO の重複は避ける)。
    fn push_new_choices(&mut self, new_choices: Vec<DialogChoice>) {
        for c in new_choices {
            let dup = c.info_form_id.is_some()
                && self
                    .choices
                    .iter()
                    .any(|x| x.info_form_id == c.info_form_id);
            if !dup {
                self.choices.push(c);
            }
        }
    }

    /// カーソルを上に移動 (W キーまたは上矢印)
    pub fn select_up(&mut self) {
        if self.phase == DialogPhase::ShowingTopics && self.selected_index > 0 {
            self.selected_index -= 1;
        } else if self.phase == DialogPhase::ShowingTopics && !self.choices.is_empty() {
            self.selected_index = self.choices.len() - 1;
        }
    }

    /// カーソルを下に移動 (S キーまたは下矢印)
    pub fn select_down(&mut self) {
        if self.phase == DialogPhase::ShowingTopics && !self.choices.is_empty() {
            if self.selected_index + 1 < self.choices.len() {
                self.selected_index += 1;
            } else {
                self.selected_index = 0;
            }
        }
    }

    /// スクリプト VM と連携して次へ進める。
    /// 原典 `DialogMenu::FUN_0063e730` (`f3blk_00620000_o2.cpp:34028`) と
    /// `MenuTopicManager::FUN_006c93d0` (`f3blk_006c0000_o2.cpp:3485`) に準拠:
    /// - セリフ終了時に end スクリプトを実行。
    /// - GOODBYE 保留中、または `FUN_006c93d0` 後のトピック一覧が空なら会話終了。
    /// - 応答に TCLT があれば現在リストを TCLT で置換 (追記しない)、無ければ
    ///   TopLevel トピック一覧 (SayOnce 消費済み除外) へ復帰する。
    pub fn advance_with_vm(&mut self, vm: &mut ScriptVm) -> bool {
        match self.phase {
            DialogPhase::ShowingSpeech => {
                // 未実行の挨拶 begin スクリプトがあれば先に消化 (start_with_vm 未呼出時の保護)。
                if let Some((script, info_id)) = self.greeting_begin_script.take() {
                    let _ = vm.execute_result_script(&script, info_id);
                }
                // 応答の表示終了: 終了時スクリプト (end ブロックのみ) を 1 回だけ実行。
                if let Some((script, info_id)) = self.pending_end_script.take() {
                    let _ = vm.execute_result_script(&script, info_id);
                }
                if self.is_goodbye_pending {
                    self.is_closed = true;
                    return true;
                }
                // 原典 MenuTopicManager::FUN_006c93d0: 応答完了後にトピック一覧を再構築。
                if let Some(next_tclt) = self.pending_next_choices.take() {
                    if !next_tclt.is_empty() {
                        self.choices = next_tclt;
                    } else {
                        self.choices = self
                            .top_level_choices
                            .iter()
                            .filter(|c| {
                                c.info_form_id
                                    .map(|id| !self.consumed_say_once.contains(&id))
                                    .unwrap_or(true)
                            })
                            .cloned()
                            .collect();
                    }
                    self.selected_index = 0;
                }
                if self.choices.is_empty() {
                    // 原典 FUN_0063e730: `!controller->FUN_006c83c0(1)` -> transition = 3 -> FUN_0063d0a0()
                    self.is_closed = true;
                    true
                } else {
                    self.phase = DialogPhase::ShowingTopics;
                    false
                }
            }
            DialogPhase::ShowingTopics => {
                if let Some(choice) = self.choices.get(self.selected_index).cloned() {
                    // スピーチチャレンジ: 選択時にロールする (Phase 11a)
                    let failed = match choice.challenge_chance {
                        Some(chance) => self.roll_percent() >= chance,
                        None => false,
                    };
                    if failed {
                        if let (Some(delta), Some(sp)) =
                            (choice.challenge_failure_disposition, self.speaker)
                        {
                            let key = format!("{:08X}.disposition", sp.0);
                            let cur = vm.locals.get(&key).copied().unwrap_or(50.0);
                            vm.locals.insert(key, cur + delta);
                        }
                        self.current_speech = choice
                            .failure_response
                            .clone()
                            .unwrap_or_else(|| "...".to_string());
                        if let Some(id) = choice.info_form_id {
                            self.consumed_say_once.insert(id);
                        }
                        self.pending_next_choices = Some(choice.failure_choices.clone());
                    } else {
                        self.current_speech = choice.response.clone();
                        if let Some(script) = &choice.begin_script {
                            let _ = vm.execute_result_script(script, choice.info_form_id);
                        }
                        self.pending_end_script = choice
                            .end_script
                            .clone()
                            .map(|s| (s, choice.info_form_id));
                        if choice.is_goodbye {
                            self.is_goodbye_pending = true;
                        }
                        if choice.say_once {
                            if let Some(id) = choice.info_form_id {
                                self.consumed_say_once.insert(id);
                            }
                        }
                        // TCLT による置換候補を応答終了後 (FUN_006c93d0) まで保持する。
                        self.pending_next_choices = Some(choice.added_choices.clone());
                    }
                    // NPC の応答セリフを表示するフェーズへ遷移
                    self.phase = DialogPhase::ShowingSpeech;
                }
                false
            }
        }
    }

    /// 従来の confirm_selection_with_vm との後方互換インターフェース。
    #[allow(dead_code)]
    pub fn confirm_selection_with_vm(&mut self, vm: &mut ScriptVm) -> bool {
        self.advance_with_vm(vm)
    }

}

#[cfg(test)]
mod tests {
    use super::*;
    use fo3_esm::FormId;
    use fo3_script::ScriptVm;

    #[test]
    fn test_dialog_two_phase_navigation_and_selection() {
        let choices = vec![
            DialogChoice::simple(
                "父親を探している。".to_string(),
                "ジェームズのことか？".to_string(),
                false,
                Some("player.additem 0x0000000F 5".to_string()),
                Some("player.additem 0x0000000F 10".to_string()),
                Some(FormId(0x00012345)),
            ),
            DialogChoice::simple(
                "メガトンについて教えてくれ。".to_string(),
                "不発弾の周りにできた街さ。".to_string(),
                false,
                None,
                None,
                None,
            ),
            DialogChoice::simple(
                "また後でな。".to_string(),
                "またな。".to_string(),
                true,
                None,
                None,
                None,
            ),
        ];

        let mut dialog = DialogState::new("Colin Moriarty", "何か用か？", choices.clone());
        // 初期状態はセリフ表示フェーズ
        assert_eq!(dialog.phase, DialogPhase::ShowingSpeech);
        assert_eq!(dialog.choices.len(), 3);
        assert_eq!(dialog.selected_index, 0);

        // 1回目の advance_with_vm でトピック一覧へ遷移
        let mut vm = ScriptVm::new();
        let closed = dialog.advance_with_vm(&mut vm);
        assert!(!closed);
        assert_eq!(dialog.phase, DialogPhase::ShowingTopics);

        // トピック選択: 下移動
        dialog.select_down();
        assert_eq!(dialog.selected_index, 1);
        dialog.select_down();
        assert_eq!(dialog.selected_index, 2); // Goodbye
        dialog.select_down();
        assert_eq!(dialog.selected_index, 0); // ループ

        // トピック決定: advance_with_vm でセリフ表示へ遷移。
        // S-PD-1: 選択時は begin のみが実行され、end はまだ実行されない。
        let closed = dialog.advance_with_vm(&mut vm);
        assert!(!closed);
        assert_eq!(dialog.phase, DialogPhase::ShowingSpeech);
        assert_eq!(dialog.current_speech, "ジェームズのことか？");
        assert_eq!(
            vm.inventory.get(&FormId(0x0000000F)).copied(),
            Some(5),
            "選択直後は begin の additem 5 のみ"
        );

        // もう一度 advance でトピック一覧へ戻る: ここで end が 1 回実行される
        let closed = dialog.advance_with_vm(&mut vm);
        assert!(!closed);
        assert_eq!(dialog.phase, DialogPhase::ShowingTopics);
        assert_eq!(
            vm.inventory.get(&FormId(0x0000000F)).copied(),
            Some(15),
            "セリフ表示終了で end の additem 10 が加算される"
        );

        // Goodbye 選択肢 (index 2) を選ぶ
        dialog.selected_index = 2;
        let closed = dialog.advance_with_vm(&mut vm);
        assert!(!closed);
        assert_eq!(dialog.phase, DialogPhase::ShowingSpeech);
        assert_eq!(dialog.current_speech, "またな。");
        assert!(dialog.is_goodbye_pending);

        // Goodbye セリフ表示後に advance_with_vm を呼ぶと終了
        let closed = dialog.advance_with_vm(&mut vm);
        assert!(closed);
        assert!(dialog.is_closed);
    }
}
