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
    /// begin が `setstage CG04 4` を担う)。従来は挨拶のテキストだけが
    /// 使われスクリプトが黙って落ちていた。
    /// (スクリプトソース, 対象 INFO の FormID)
    greeting_begin_script: Option<(String, Option<FormId>)>,
    /// チャレンジロール用の軽量 RNG 状態 (xorshift64)
    rng_state: u64,
}

impl DialogState {
    /// 新しい会話ダイアログ状態を生成する。
    /// 初期状態は NPC の Greeting セリフ表示フェーズ (`DialogPhase::ShowingSpeech`)。
    pub fn new(npc_name: &str, initial_greeting: &str, mut raw_choices: Vec<DialogChoice>) -> Self {
        // 会話終了 ("さようなら" / Goodbye) 選択肢が末尾に無ければ自動付加
        if !raw_choices.iter().any(|c| c.is_goodbye) {
            raw_choices.push(DialogChoice::simple(
                "さようなら。".to_string(),
                "またな。".to_string(),
                true,
                None,
                None,
                None,
            ));
        }

        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9E3779B97F4A7C15);

        Self {
            npc_name: npc_name.to_string(),
            current_speech: initial_greeting.to_string(),
            choices: raw_choices,
            selected_index: 0,
            phase: DialogPhase::ShowingSpeech,
            is_goodbye_pending: false,
            is_closed: false,
            speaker: None,
            menu_runtime: None,
            pending_end_script: None,
            greeting_begin_script: None,
            rng_state: seed | 1,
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

    /// 次のフェーズへ進める、または選択肢を決定する。
    #[allow(dead_code)]
    pub fn advance(&mut self) -> bool {
        let mut dummy_vm = ScriptVm::new();
        self.advance_with_vm(&mut dummy_vm)
    }

    /// スクリプト VM と連携して次へ進める。トピック決定時は INFO の
    /// begin スクリプトを、セリフ表示の終了時は end スクリプトを実行する (S-PD-1)。
    /// 会話が完全に終了した場合は true を返す。
    pub fn advance_with_vm(&mut self, vm: &mut ScriptVm) -> bool {
        match self.phase {
            DialogPhase::ShowingSpeech => {
                // 挨拶の開始時スクリプト: 会話の最初の前進で 1 回だけ
                // 実行する (原典では挨拶の開始時点で実行される。
                // end より先に実行される順序を保つ)。
                if let Some((script, info_id)) = self.greeting_begin_script.take() {
                    let _ = vm.execute_result_script(&script, info_id);
                }
                // 応答の表示終了: 終了時スクリプト (end ブロックのみ) を
                // 1 回だけ実行する (S-PD-1)。
                if let Some((script, info_id)) = self.pending_end_script.take() {
                    let _ = vm.execute_result_script(&script, info_id);
                }
                if self.is_goodbye_pending {
                    self.is_closed = true;
                    true
                } else {
                    // トピック選択一覧フェーズへ移行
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
                        // 失敗時の好感度変化: 原典は話者へ ModDisposition
                        // (FUN_005853d0) を適用する。VM の好感度ストアは
                        // スクリプト層 GetDisposition と同じキーを使う
                        if let (Some(delta), Some(sp)) =
                            (choice.challenge_failure_disposition, self.speaker)
                        {
                            let key = format!("{:08X}.disposition", sp.0);
                            let cur = vm.locals.get(&key).copied().unwrap_or(50.0);
                            vm.locals.insert(key, cur + delta);
                        }
                        // 失敗: 失敗セリフを表示し、TCLF の選択肢を追加。
                        // チャレンジ選択肢自体は消費される (再挑戦不可)。
                        self.current_speech = choice
                            .failure_response
                            .clone()
                            .unwrap_or_else(|| "...".to_string());
                        let idx = self.selected_index;
                        self.choices.remove(idx);
                        if self.selected_index >= self.choices.len()
                            && !self.choices.is_empty()
                        {
                            self.selected_index = self.choices.len() - 1;
                        }
                        self.push_new_choices(choice.failure_choices.clone());
                    } else {
                        self.current_speech = choice.response.clone();
                        // 応答の開始: 開始時スクリプト (begin ブロックのみ) を
                        // 実行し、終了時スクリプトはセリフ表示の終了まで
                        // 保留する (S-PD-1: 従来は end 優先の合体ソースが
                        // 選択時に 1 回だけ実行され、begin のみの INFO は
                        // begin が、end のみの INFO は end が開始時に
                        // 流れる不整合があった)。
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
                        // TCLT: 成功した INFO が開放するトピックを選択肢へ追加
                        self.push_new_choices(choice.added_choices.clone());
                        // SayOnce: 発言済みの選択肢は一覧から除去
                        if choice.say_once {
                            if let Some(pos) = self
                                .choices
                                .iter()
                                .position(|c| c.info_form_id == choice.info_form_id)
                            {
                                self.choices.remove(pos);
                                if self.selected_index >= self.choices.len()
                                    && !self.choices.is_empty()
                                {
                                    self.selected_index = self.choices.len() - 1;
                                }
                            }
                        }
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
        ];

        let mut dialog = DialogState::new("Colin Moriarty", "何か用か？", choices.clone());
        // 初期状態はセリフ表示フェーズ
        assert_eq!(dialog.phase, DialogPhase::ShowingSpeech);
        assert_eq!(dialog.choices.len(), 3); // Goodbye 自動付加で3個
        assert_eq!(dialog.selected_index, 0);

        // 1回目の advance でトピック一覧へ遷移
        let closed = dialog.advance();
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
        let mut vm = ScriptVm::new();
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

        // Goodbye セリフ表示後に advance を呼ぶと終了
        let closed = dialog.advance();
        assert!(closed);
        assert!(dialog.is_closed);
    }
}
