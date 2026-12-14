//! # ハッキング画面 (HackingMenu) のビューア側セッション状態
//!
//! 挙動モデル (難易度ティア、単語長・単語数、likeness 制約つき単語選択、
//! 試行回数、ブラケットトリック) は `fo3_ui::hacking` が担う。本構造は
//! 対象ターミナルとセッションを保持し、キー入力をモデルへ駆動して、
//! ログイン成功をスクリプト VM (対象の解錠記録) へ反映する。
//!
//! 操作 (ビューアのキー駆動 UI の流儀に合わせた割り当て):
//! - W/S または ↑/↓: パスワード候補の選択
//! - E / Enter / Space: 選択中の単語で推測する
//! - F: ブラケットトリック (ダッドを 1 つ除去する)
//! - T または Escape: 中止して閉じる
//!
//! シーム (捏造ではなく明示する):
//! - 単語長は端末フラグ bit0 を供給できないため `false` として
//!   `fo3_ui::word_length` を呼ぶ (TERM の DNAM は難易度バイトのみ公開)。
//! - leveled 端末のティア上乗せは供給データが無いため無効 (false)。
//! - ロックアウトは原典では恒久的だが、本セッション内でのみ閉じる
//!   (再作動で新しいセッションが始まる点は原典と異なる)。
//! - 成功時は原典ではそのままログインするが、本ビューアはロックピックと
//!   同じく探索へ戻り、再作動でターミナルが開く。

use fo3_esm::FormId;
use fo3_script::ScriptVm;
use fo3_ui::{
    GuessOutcome, HackingSession, TrickOutcome, UiRng, UiSettings, XorShiftRng,
};

/// exe 内蔵 INI 既定値からハッキングのスキルゲートを構築する。
/// 供給元は原典バイナリの登録済み既定値表 (`fo3_ui::ini::default_value`):
/// Easy=25.0 / Average=50.0 / Hard=75.0 / VeryHard=100.0 (VeryEasy は表に
/// 無く 0.0)。実 INI の [Hacking] 節が優先される環境ではそちらが正だが、
/// ビューアは INI 文書を保持していないため既定値で代用する (ゲートと
/// しての使用自体が `fo3_ui::hacking` 側で seam と明示されている)。
pub fn hacking_gate_from_exe_defaults() -> fo3_ui::HackingSkillGate {
    const NAMES: [&str; 5] = [
        "fHackingMinSkillVeryEasy",
        "fHackingMinSkillEasy",
        "fHackingMinSkillAverage",
        "fHackingMinSkillHard",
        "fHackingMinSkillVeryHard",
    ];
    let mut gate = fo3_ui::HackingSkillGate::default();
    for (i, name) in NAMES.iter().enumerate() {
        gate.min_skill[i] = fo3_ui::ini::default_value("Hacking", name)
            .and_then(|v| v.parse::<f32>().ok())
            .unwrap_or(0.0);
    }
    gate
}

/// 辞書バイト列からハッキングセッションを構築する。手順は原典の
/// ハッキングメニュー生成の層構成どおり: 単語長 (`word_length`) →
/// 単語数 (`word_count`) → 同長の候補抽出 (`candidates_of_length`) →
/// likeness 制約つき選択 (`select_words`)。候補が不足してセッションを
/// 組めない場合は None を返す (単語リストを捏造しない)。
pub fn build_session(
    dictionary_bytes: &[u8],
    tier: u8,
    science: f32,
    tier_min_skill: f32,
    settings: &UiSettings,
    rng: &mut impl UiRng,
) -> Option<HackingSession> {
    let dictionary = fo3_ui::parse_dictionary(dictionary_bytes);
    // シーム: 端末フラグ bit0 は供給できない (モジュール冒頭参照)。
    let word_len = fo3_ui::word_length(tier, false) as usize;
    if word_len == 0 {
        return None;
    }
    let count = fo3_ui::word_count(science, tier_min_skill, settings) as usize;
    if count == 0 {
        return None;
    }
    let candidates = fo3_ui::candidates_of_length(&dictionary, word_len);
    if candidates.len() < 2 {
        return None;
    }
    let mut tick = || {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as u32)
            .unwrap_or(0)
    };
    let selection = fo3_ui::select_words(&candidates, count, word_len, rng, &mut tick);
    if selection.words.is_empty() {
        return None;
    }
    Some(HackingSession::new(
        selection.words,
        selection.password_index,
    ))
}

/// ハッキング画面の実行状態。
#[derive(Clone, Debug)]
pub struct HackingUiState {
    /// 対象ターミナルの配置参照 FormID
    pub target_form_id: u32,
    /// 対象の表示名
    pub target_name: String,
    /// 難易度ティア (0=Very Easy .. 4=Very Hard)
    pub tier: u8,
    /// ハッキング試行セッション
    pub session: HackingSession,
    /// 選択中の単語の添字
    pub selected_index: usize,
    /// 推測結果などの表示ログ (新しいものが末尾)
    pub log: Vec<String>,
    /// 画面が閉じたか (成功・中止・ロックアウトのいずれか)
    pub is_closed: bool,
    /// ログインに成功したか
    pub unlocked: bool,
}

impl HackingUiState {
    /// セッションを開始する。呼び出し側は事前にスキルゲート
    /// (`HackingSkillGate::allows`) を通過していること。
    pub fn new(
        target_form_id: u32,
        target_name: String,
        tier: u8,
        session: HackingSession,
    ) -> Self {
        Self {
            target_form_id,
            target_name,
            tier,
            session,
            selected_index: 0,
            log: Vec::new(),
            is_closed: false,
            unlocked: false,
        }
    }

    /// ログイン成功時の処理: VM に対象の解錠を記録して画面を閉じる。
    fn on_unlocked(&mut self, vm: &mut ScriptVm) {
        vm.unlock(FormId(self.target_form_id));
        self.unlocked = true;
        self.is_closed = true;
        println!("[ハッキング] ログインに成功しました: {}", self.target_name);
    }

    /// 選択添字を単語件数の範囲へ収める (トリックで件数が減るため)。
    fn clamp_selection(&mut self) {
        if self.session.words.is_empty() {
            self.selected_index = 0;
        } else if self.selected_index >= self.session.words.len() {
            self.selected_index = self.session.words.len() - 1;
        }
    }

    /// キー入力を処理する。画面が閉じたら呼び出し側が探索モードへ戻す。
    pub fn handle_key(&mut self, key: winit::keyboard::KeyCode, vm: &mut ScriptVm) {
        use winit::keyboard::KeyCode;
        if self.is_closed {
            return;
        }
        match key {
            KeyCode::KeyW | KeyCode::ArrowUp => {
                self.selected_index = self.selected_index.saturating_sub(1);
            }
            KeyCode::KeyS | KeyCode::ArrowDown => {
                if self.selected_index + 1 < self.session.words.len() {
                    self.selected_index += 1;
                }
            }
            KeyCode::KeyE | KeyCode::Enter | KeyCode::Space => {
                let index = self.selected_index;
                match self.session.guess(index) {
                    GuessOutcome::Correct => {
                        self.on_unlocked(vm);
                    }
                    GuessOutcome::Likeness(n) => {
                        self.log.push(format!("ENTRY DENIED. LIKENESS={}", n));
                    }
                    GuessOutcome::LockedOut => {
                        self.log.push("TERMINAL LOCKED OUT.".to_string());
                        println!("[ハッキング] 試行回数切れでロックアウトしました。");
                        self.is_closed = true;
                    }
                    GuessOutcome::AlreadyFinished => {}
                }
            }
            KeyCode::KeyF => {
                let mut rng = XorShiftRng::new(seed_from_clock());
                match self.session.bracket_trick(&mut rng) {
                    TrickOutcome::DudRemoved(word) => {
                        self.log.push(format!("DUD REMOVED: {}", word));
                        self.clamp_selection();
                    }
                    TrickOutcome::AllowanceReplenished => {
                        self.log.push("ALLOWANCE REPLENISHED.".to_string());
                    }
                    TrickOutcome::NoDuds => {
                        self.log.push("NO DUDS TO REMOVE.".to_string());
                    }
                }
            }
            KeyCode::KeyT | KeyCode::Escape => {
                println!("[ハッキング] 中止しました。");
                self.is_closed = true;
            }
            _ => {}
        }
    }

    /// 画面をテキストバッチへ描画する。
    pub fn render_to_batch(
        &self,
        batch: &mut fo3_render::TextBatch,
        font: &fo3_render::BitmapFont,
        screen_w: f32,
        screen_h: f32,
    ) {
        use fo3_render::ui_colors;

        batch.add_rect(0.0, 0.0, screen_w, screen_h, [0.02, 0.03, 0.02, 0.92]);

        let pad_x = (screen_w * 0.08).max(30.0);
        let top = 60.0;
        batch.add_text(font, "HACKING", pad_x, top, 1.4, ui_colors::TERMINAL_GREEN);
        let target_line = format!("TARGET: {}", self.target_name);
        batch.add_text(font, &target_line, pad_x, top + 35.0, 1.1, ui_colors::TERMINAL_GREEN);
        let tier_label = match self.tier {
            0 => "VERY EASY",
            1 => "EASY",
            2 => "AVERAGE",
            3 => "HARD",
            _ => "VERY HARD",
        };
        let status_line = format!(
            "DIFFICULTY: {}  ATTEMPTS REMAINING: {}",
            tier_label, self.session.attempts_left
        );
        batch.add_text(font, &status_line, pad_x, top + 65.0, 1.1, ui_colors::TERMINAL_GREEN);

        // パスワード候補 (2 列表示)
        let list_top = top + 110.0;
        let row_h = 26.0;
        let col_w = ((screen_w - pad_x * 2.0) / 2.0).max(120.0);
        for (i, word) in self.session.words.iter().enumerate() {
            let col = (i % 2) as f32;
            let row = (i / 2) as f32;
            let x = pad_x + col * col_w;
            let y = list_top + row * row_h;
            let marker = if i == self.selected_index { "> " } else { "  " };
            batch.add_text(
                font,
                &format!("{}{}", marker, word),
                x,
                y,
                1.1,
                ui_colors::TERMINAL_GREEN,
            );
        }

        // 推測ログ (末尾 5 行)
        let log_top = list_top + ((self.session.words.len() + 1) / 2) as f32 * row_h + 20.0;
        let log_start = self.log.len().saturating_sub(5);
        for (i, line) in self.log[log_start..].iter().enumerate() {
            batch.add_text(
                font,
                line,
                pad_x,
                log_top + i as f32 * row_h,
                1.0,
                ui_colors::TERMINAL_GREEN,
            );
        }

        batch.add_text(
            font,
            "W/S: SELECT   E: ENTER PASSWORD   F: BRACKET TRICK   ESC: EXIT",
            pad_x,
            screen_h - 60.0,
            1.0,
            ui_colors::TERMINAL_GREEN,
        );
    }
}

/// セッション乱数の種 (壁時計ナノ秒)。ui::lockpick と同じ流儀。
fn seed_from_clock() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x2545F4914F6CDD1D)
        | 1
}

#[cfg(test)]
mod tests {
    use super::*;

    fn four_letter_session() -> HackingSession {
        // パスワードは添字 1 ("AABA") に固定する。
        let words = vec![
            "AAAB".to_string(),
            "AABA".to_string(),
            "ABAA".to_string(),
            "BAAA".to_string(),
        ];
        HackingSession::new(words, 1)
    }

    #[test]
    fn gate_uses_exe_ini_defaults() {
        let gate = hacking_gate_from_exe_defaults();
        assert_eq!(gate.min_skill, [0.0, 25.0, 50.0, 75.0, 100.0]);
        assert!(gate.allows(0.0, 0));
        assert!(!gate.allows(24.0, 1));
        assert!(gate.allows(25.0, 1));
        assert!(!gate.allows(99.0, 4));
        assert!(gate.allows(100.0, 4));
    }

    #[test]
    fn build_session_from_dictionary() {
        // 4 文字単語を十分な件数用意し、同長候補からセッションを組む。
        // 辞書の区切りは原典どおり空白 (0x20) で、改行は通常バイトとして
        // 数えられる (`fo3_ui::parse_dictionary` 参照)。
        let dict = "AAAA AAAB AABA ABAA BAAA AAAC AACA ACAA CAAA AABB ABAB BABA BBAA BAAB ABBA BBAB ";
        let settings = UiSettings::with_static_defaults();
        let mut rng = XorShiftRng::new(0x1234_5678_9ABC_DEF1);
        let session = build_session(dict.as_bytes(), 0, 50.0, 0.0, &settings, &mut rng)
            .expect("セッションが組めること");
        assert!(!session.words.is_empty());
        assert!(session.words.iter().all(|w| w.len() == 4));
        assert!(session.attempts_total >= 4);
        assert_eq!(session.attempts_left, session.attempts_total);
        assert!(session.words.contains(&session.password().to_string()));
    }

    #[test]
    fn build_session_rejects_thin_dictionary() {
        let settings = UiSettings::with_static_defaults();
        let mut rng = XorShiftRng::new(0x2545_F491_4F6C_DD1D);
        // 候補が 1 件しか無い辞書ではセッションを組まない (捏造しない)。
        assert!(build_session(b"ONLY\n", 0, 50.0, 0.0, &settings, &mut rng).is_none());
        assert!(build_session(b"", 0, 50.0, 0.0, &settings, &mut rng).is_none());
    }

    #[test]
    fn correct_guess_unlocks_target() {
        let mut vm = ScriptVm::new();
        let mut state = HackingUiState::new(0x1000, "Test Terminal".into(), 0, four_letter_session());
        state.selected_index = 1; // パスワード "AABA"
        state.handle_key(winit::keyboard::KeyCode::Enter, &mut vm);
        assert!(state.unlocked);
        assert!(state.is_closed);
        assert!(vm.is_unlocked(FormId(0x1000)));
    }

    #[test]
    fn wrong_guesses_log_likeness_and_lock_out() {
        let mut vm = ScriptVm::new();
        let mut state = HackingUiState::new(0x1000, "Test Terminal".into(), 0, four_letter_session());
        state.session.attempts_left = 2;
        state.selected_index = 0; // "AAAB" (不正解)
        state.handle_key(winit::keyboard::KeyCode::KeyE, &mut vm);
        assert!(!state.is_closed);
        assert_eq!(state.log.len(), 1);
        assert!(state.log[0].starts_with("ENTRY DENIED"));
        state.handle_key(winit::keyboard::KeyCode::KeyE, &mut vm);
        assert!(state.is_closed);
        assert!(!state.unlocked);
        assert!(!vm.is_unlocked(FormId(0x1000)));
    }

    #[test]
    fn exit_closes_without_unlock() {
        let mut vm = ScriptVm::new();
        let mut state = HackingUiState::new(0x1000, "Test Terminal".into(), 0, four_letter_session());
        state.handle_key(winit::keyboard::KeyCode::Escape, &mut vm);
        assert!(state.is_closed);
        assert!(!state.unlocked);
    }

    #[test]
    fn bracket_trick_never_removes_password() {
        let mut vm = ScriptVm::new();
        let mut state = HackingUiState::new(0x1000, "Test Terminal".into(), 0, four_letter_session());
        let password = state.session.password().to_string();
        for _ in 0..3 {
            state.handle_key(winit::keyboard::KeyCode::KeyF, &mut vm);
            assert!(state.session.words.contains(&password));
        }
        assert!(!state.is_closed);
    }
}
