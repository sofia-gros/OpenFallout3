//! # キャラクター作成メニュー (Chargen & Message UI) の状態遷移
//!
//! 状態 (モード・カーソル・確定済みプレイヤー名) とその遷移だけを
//! 担う。物理キーから意味操作への変換と描画は提示側 (`fo3_game` の
//! `chargen_menu`) が担う (Phase 3 Step 8 S8-7 で `fo3_viewer`
//! から状態遷移側を移送)。
//!
//! 参照元:
//! - Fallout 3 実機メニュー (出荷データ Fallout - Misc.bsa 内):
//!   `menus\chargen\race_sex_menu.xml`,
//!   `menus\dialog\texteditmenu.xml` (名前入力 TextEditMenu)、
//!   `menus\message_menu.xml`
//! - GECK スクリプトコマンド: `ShowRaceMenu`, `GetPlayerName`, `ShowMessage`
//! - 人種仕様: Caucasian, African American, Asian, Hispanic

use fo3_script::ScriptVm;

/// 人種の表示名一覧 (RaceSex 画面の選択肢)。
pub const RACES: &[&str] = &["Caucasian", "African American", "Asian", "Hispanic"];
/// 髪型の表示名一覧 (RaceSex 画面の選択肢)。
pub const HAIRS: &[&str] = &["Default", "Wasteland", "Clean Cut", "Rough", "Ponytail"];

/// キャラクター作成メニューの状態
#[derive(Clone, Debug, PartialEq)]
pub enum ChargenMode {
    /// メニュー非表示
    None,
    /// 名前入力ダイアログ (`GetPlayerName`)
    NameInput { name: String },
    /// 人種・性別・容姿カスタマイズ (`ShowRaceMenu`)
    RaceSex {
        /// 現在選択中の項目インデックス (0: Sex, 1: Race, 2: Hair, 3: [DONE])
        cursor: usize,
        is_female: bool,
        race_index: usize,
        hair_index: usize,
    },
}

pub struct ChargenMenu {
    pub mode: ChargenMode,
    pub selected_button: usize,
    /// 確定済みプレイヤー名 (名前入力で Enter 確定した時点で保持する)。
    /// セーブヘッダのプレイヤー名の供給元。未確定の間は空文字列。
    pub player_name: String,
}

impl Default for ChargenMenu {
    fn default() -> Self {
        Self {
            mode: ChargenMode::None,
            selected_button: 0,
            player_name: String::new(),
        }
    }
}

impl ChargenMenu {
    pub fn new() -> Self {
        Self::default()
    }

    /// メニューが開いているか判定。
    pub fn is_active(&self) -> bool {
        self.mode != ChargenMode::None
    }

    /// スクリプトイベントキュー (`chargen_events`) をポーリングしてメニューを開始する。
    pub fn poll_events(&mut self, vm: &mut ScriptVm) {
        while !vm.chargen_events.is_empty() {
            let evt = vm.chargen_events.remove(0);
            match evt.as_str() {
                "GetPlayerName" => {
                    // 初期文字列は空。根拠: 出荷データの TextEditMenu
                    // 定義 (menus\dialog\texteditmenu.xml) で入力欄
                    // textedit_text (id 0) の <string> は空であり、
                    // プロンプト textedit_prompt (id 2) は
                    // &-sEnterName; を指す。以前の "James" /
                    // "Catherine" (両親の名前) の初期値は根拠のない
                    // 発明だったため撤去した (2026-12-16 GUI レーン)。
                    self.mode = ChargenMode::NameInput {
                        name: String::new(),
                    };
                    println!("[ChargenMenu] 名前入力ダイアログ開始: 初期文字列は空");
                }
                "ShowRaceMenu" => {
                    self.mode = ChargenMode::RaceSex {
                        cursor: 0,
                        is_female: vm.player_is_female,
                        race_index: 0,
                        hair_index: 0,
                    };
                    println!("[ChargenMenu] キャラメイク画面 (RaceSexMenu) 開始");
                }
                // 状態モデルが無いメニュー要求は黙って捨てない。
                // テキスト経路 (fo3_script functions/control.rs) が積む
                // shownamemenu / showclassmenu / showspecialbookmenu は
                // シーム S-GUI-1 (SEAMS.md)。黙殺すると「メニューが
                // 開かず連鎖が止まる」症状の切り分けができないため、
                // ログに残して落とす。
                other => {
                    println!(
                        "[ChargenMenu] 未対応の chargen イベント (状態モデルなし、シーム S-GUI-1): {}",
                        other
                    );
                }
            }
        }
    }

    /// 名前入力: 末尾の 1 文字を削除する (Backspace)。
    pub fn input_backspace(&mut self) {
        if let ChargenMode::NameInput { name } = &mut self.mode {
            name.pop();
        }
    }

    /// 名前入力: 入力を確定し、プレイヤー名として保持して閉じる (Enter)。
    pub fn input_confirm_name(&mut self) {
        if let ChargenMode::NameInput { name } = &self.mode {
            let name = name.clone();
            self.player_name = name.clone();
            println!("[ChargenMenu] プレイヤー名決定: \"{}\"", name);
            self.mode = ChargenMode::None;
        }
    }

    /// 文字入力を処理する (テキストフィールド用)。取り込んだら true。
    /// 上限 24 文字は原典根拠が未確認のシーム (S-GUI-3、SEAMS.md)。
    /// 出荷データの textedit_text は wrapwidth 250 を持つだけで、
    /// 文字数上限の定義はメニュー XML には無い。
    pub fn push_input_char(&mut self, c: char) -> bool {
        if let ChargenMode::NameInput { name } = &mut self.mode {
            if !c.is_control() && name.len() < 24 {
                name.push(c);
                return true;
            }
        }
        false
    }

    /// RaceSex: カーソルを上へ移動する (W キーまたは上矢印)。
    pub fn cursor_up(&mut self) {
        if let ChargenMode::RaceSex { cursor, .. } = &mut self.mode {
            if *cursor > 0 {
                *cursor -= 1;
            } else {
                *cursor = 3;
            }
        }
    }

    /// RaceSex: カーソルを下へ移動する (S キーまたは下矢印)。
    pub fn cursor_down(&mut self) {
        if let ChargenMode::RaceSex { cursor, .. } = &mut self.mode {
            if *cursor < 3 {
                *cursor += 1;
            } else {
                *cursor = 0;
            }
        }
    }

    /// RaceSex: カーソル項目の値を左方向へ変更する (A キーまたは左矢印)。
    pub fn value_left(&mut self) {
        if let ChargenMode::RaceSex {
            cursor,
            is_female,
            race_index,
            hair_index,
        } = &mut self.mode
        {
            match *cursor {
                0 => *is_female = !*is_female,
                1 => {
                    if *race_index > 0 {
                        *race_index -= 1;
                    } else {
                        *race_index = RACES.len() - 1;
                    }
                }
                2 => {
                    if *hair_index > 0 {
                        *hair_index -= 1;
                    } else {
                        *hair_index = HAIRS.len() - 1;
                    }
                }
                _ => {}
            }
        }
    }

    /// RaceSex: カーソル項目の値を右方向へ変更する (D キーまたは右矢印)。
    pub fn value_right(&mut self) {
        if let ChargenMode::RaceSex {
            cursor,
            is_female,
            race_index,
            hair_index,
        } = &mut self.mode
        {
            match *cursor {
                0 => *is_female = !*is_female,
                1 => {
                    *race_index = (*race_index + 1) % RACES.len();
                }
                2 => {
                    *hair_index = (*hair_index + 1) % HAIRS.len();
                }
                _ => {}
            }
        }
    }

    /// RaceSex: 項目を決定する (Enter / NumpadEnter / Space キー)。
    /// [DONE] 項目では性別を VM へ反映して閉じ、それ以外では項目送り
    /// (値の右方向変更と同じ) を行う。
    pub fn activate(&mut self, vm: &mut ScriptVm) {
        let cursor = match &self.mode {
            ChargenMode::RaceSex { cursor, .. } => *cursor,
            _ => return,
        };
        if cursor == 3 {
            if let ChargenMode::RaceSex {
                is_female,
                race_index,
                hair_index,
                ..
            } = &self.mode
            {
                println!(
                    "[ChargenMenu] キャラメイク完了: sex={}, race={}, hair={}",
                    if *is_female { "Female" } else { "Male" },
                    RACES[*race_index],
                    HAIRS[*hair_index],
                );
                vm.player_is_female = *is_female;
            }
            self.mode = ChargenMode::None;
        } else {
            // 項目送り
            self.value_right();
        }
    }
}
