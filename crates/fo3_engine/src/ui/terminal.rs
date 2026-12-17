//! # ターミナル画面 (Terminal UI) 状態管理モジュール
//!
//! Fallout 3 のレトロコンピュータ・ターミナル画面状態マシン。
//! タイトル表示、ウェルカムメッセージ、階層メニュー選択、ログ閲覧、およびログアウトを管理する。
//!
//! 描画 (テキストバッチ生成) は提示側 (`fo3_game` の `ui::terminal`)
//! に残り、本モジュールは状態と遷移だけを担う (Phase 3 Step 8
//! S8-7 で `fo3_viewer` から移送)。
//!
//! 参照元:
//! - `menus/computers_menu.xml`
//! - `references/openmw/components/esm4/loadterm.hpp`, `loadterm.cpp`

use fo3_esm::{TermMenuItem, TermRecord};

/// ターミナルの表示画面モード。
#[derive(Clone, Debug, PartialEq)]
pub enum TerminalScreen {
    /// メインメニューまたはサブメニュー一覧
    Menu,
    /// ログまたは記事の本文閲覧画面
    TextView { title: String, body: String },
}

/// ターミナル画面の実行状態。
#[derive(Clone, Debug)]
pub struct TerminalState {
    /// ターミナル表示名
    pub title: String,
    /// ターミナル起動時の歓迎メッセージ
    #[allow(dead_code)]
    pub welcome_text: String,
    /// 現在表示中のメニュー項目一覧
    pub menu_items: Vec<TermMenuItem>,
    /// 現在の選択インデックス
    pub selected_index: usize,
    /// 現在の表示画面
    pub screen: TerminalScreen,
    /// ターミナルが終了（ログアウト）したか
    pub is_closed: bool,
    /// サーバー番号 (TERM の DNAM 第 3 バイト、0 起点)。
    /// ComputersMenu のサーバー行表示に使う。
    pub server: u8,
}

impl TerminalState {
    /// TermRecord からターミナル状態を初期化する。
    pub fn from_record(record: &TermRecord) -> Self {
        let title = record
            .full_name
            .clone()
            .unwrap_or_else(|| "ROBCO INDUSTRIES UNIFIED OPERATING SYSTEM".to_string());
        let welcome_text = record.description.clone().unwrap_or_else(|| {
            "ROBCO INDUSTRIES (TM) TERMLINK PROTOCOL\nENTER PASSWORD NOW".to_string()
        });

        let mut items = record.menu_items.clone();
        // ログアウト項目がなければ追加
        if !items
            .iter()
            .any(|it| it.item_text.contains("LOGOUT") || it.item_text.contains("ログアウト"))
        {
            items.push(TermMenuItem {
                item_text: "ログアウト".to_string(),
                target_form_id: None,
                result_text: None,
                result_script_bytecode: None,
                result_script_source: None,
            });
        }

        Self {
            title,
            welcome_text,
            menu_items: items,
            selected_index: 0,
            screen: TerminalScreen::Menu,
            is_closed: false,
            server: record.server,
        }
    }

    /// カーソルを上に移動 (W キーまたは上矢印)
    pub fn select_up(&mut self) {
        if matches!(self.screen, TerminalScreen::Menu) {
            if self.selected_index > 0 {
                self.selected_index -= 1;
            } else if !self.menu_items.is_empty() {
                self.selected_index = self.menu_items.len() - 1;
            }
        }
    }

    /// カーソルを下に移動 (S キーまたは下矢印)
    pub fn select_down(&mut self) {
        if matches!(self.screen, TerminalScreen::Menu) {
            if !self.menu_items.is_empty() {
                if self.selected_index + 1 < self.menu_items.len() {
                    self.selected_index += 1;
                } else {
                    self.selected_index = 0;
                }
            }
        }
    }

    /// 現在の項目を決定 (Enter または E キー)
    #[allow(dead_code)]
    pub fn confirm_selection(&mut self) {
        match &self.screen {
            TerminalScreen::Menu => {
                if let Some(item) = self.menu_items.get(self.selected_index) {
                    if item.item_text.contains("ログアウト") || item.item_text.contains("LOGOUT")
                    {
                        self.is_closed = true;
                    } else if let Some(ref res) = item.result_text {
                        self.screen = TerminalScreen::TextView {
                            title: item.item_text.clone(),
                            body: res.clone(),
                        };
                    } else {
                        // 結果テキストが未定義の場合でも本文閲覧として開く
                        self.screen = TerminalScreen::TextView {
                            title: item.item_text.clone(),
                            body: "[データなし - アクセス権限承認済]".to_string(),
                        };
                    }
                }
            }
            TerminalScreen::TextView { .. } => {
                // 本文表示画面から決定キーでメニューに戻る
                self.screen = TerminalScreen::Menu;
            }
        }
    }

    /// スクリプト VM と連携して項目を決定。
    ///
    /// ForceTerminalBack (ScriptFunction テーブル idx 547, S-TP-2):
    /// 項目スクリプトが実行中に ForceTerminalBack を呼んだ場合、原典では
    /// 結果テキスト表示へ進まず前の画面へ戻る (プレイヤーの「戻る」と
    /// 同じ遷移)。本ポートのターミナルはサブメニュー (INAM) 遷移を
    /// まだ持たないフラットなモデルなので、観測可能な等価結果は
    /// 「テキスト表示へ進まずメニュー画面に留まる」ことになる
    /// (番号錠・座標復号など直接起動されるターミナルの項目が
    /// 出荷データの実使用の中心: TERM 項目 90 件)。
    /// 消費点はここ 1 点だけ: 実行前のカウンタとの差分で判定し、
    /// 過去のセッションの要求が後続の選択へ漏れることはない。
    pub fn confirm_selection_with_vm(&mut self, vm: &mut fo3_script::ScriptVm) {
        match &self.screen {
            TerminalScreen::Menu => {
                if let Some(item) = self.menu_items.get(self.selected_index) {
                    let backs_before = vm.terminal_back_requests;
                    if let Some(script) = &item.result_script_source {
                        let _ = vm.execute_result_script(script, item.target_form_id);
                    }
                    let forced_back = vm.terminal_back_requests > backs_before;
                    if item.item_text.contains("ログアウト") || item.item_text.contains("LOGOUT")
                    {
                        self.is_closed = true;
                    } else if forced_back {
                        // ForceTerminalBack: テキスト表示へ進まず
                        // メニュー画面に留まる (「戻る」遷移の等価結果)。
                        self.screen = TerminalScreen::Menu;
                    } else if let Some(ref res) = item.result_text {
                        self.screen = TerminalScreen::TextView {
                            title: item.item_text.clone(),
                            body: res.clone(),
                        };
                    } else {
                        self.screen = TerminalScreen::TextView {
                            title: item.item_text.clone(),
                            body: "[データなし - アクセス権限承認済]".to_string(),
                        };
                    }
                }
            }
            TerminalScreen::TextView { .. } => {
                self.screen = TerminalScreen::Menu;
            }
        }
    }

    /// 前の画面に戻る、またはログアウト (T キーまたは Esc キー)
    pub fn back(&mut self) {
        match self.screen {
            TerminalScreen::TextView { .. } => {
                self.screen = TerminalScreen::Menu;
            }
            TerminalScreen::Menu => {
                self.is_closed = true;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_state() -> TerminalState {
        let items = vec![
            TermMenuItem {
                item_text: "酒場の売上記録".to_string(),
                result_text: Some("今週の売上: 450 キャップ".to_string()),
                target_form_id: None,
                result_script_source: Some("player.additem 0x0000000F 25".to_string()),
                result_script_bytecode: None,
            },
            TermMenuItem {
                item_text: "ログアウト".to_string(),
                result_text: None,
                target_form_id: None,
                result_script_source: None,
                result_script_bytecode: None,
            },
        ];

        TerminalState {
            title: "Moriarty's Saloon Terminal".to_string(),
            welcome_text: "ROBCO INDUSTRIES UNIFIED OPERATING SYSTEM".to_string(),
            menu_items: items,
            selected_index: 0,
            screen: TerminalScreen::Menu,
            is_closed: false,
            server: 0,
        }
    }

    #[test]
    fn test_terminal_navigation_and_subscreen() {
        let mut term = test_state();

        assert_eq!(term.selected_index, 0);

        // VM 連携と Result Script 実行
        let mut vm = fo3_script::ScriptVm::new();
        term.confirm_selection_with_vm(&mut vm);
        assert_eq!(vm.get_item_count(fo3_esm::FormId(0x0000000F)), 25);

        match &term.screen {
            TerminalScreen::TextView { title, body } => {
                assert_eq!(title, "酒場の売上記録");
                assert_eq!(body, "今週の売上: 450 キャップ");
            }
            _ => panic!("Expected TextView screen"),
        }

        // 戻る (T キーまたは Esc) -> Menu 画面へ復帰
        term.back();
        assert!(matches!(term.screen, TerminalScreen::Menu));
        assert!(!term.is_closed);

        // ログアウト決定
        term.selected_index = 1;
        term.confirm_selection();
        assert!(term.is_closed);
    }

    #[test]
    fn test_force_terminal_back_stays_on_menu() {
        // ForceTerminalBack を含む項目スクリプト: 結果テキストが
        // あっても TextView へ進まず、メニューに留まる (S-TP-2)。
        let mut term = test_state();
        term.menu_items[0].result_script_source = Some("forceterminalback".to_string());
        let mut vm = fo3_script::ScriptVm::new();
        term.confirm_selection_with_vm(&mut vm);
        assert_eq!(vm.terminal_back_requests, 1);
        assert!(matches!(term.screen, TerminalScreen::Menu));
        assert!(!term.is_closed);

        // 対照: 次の通常項目は従来どおり TextView へ進む
        // (過去の要求が漏れて閉じたり留まったりしない)。
        term.menu_items[0].result_script_source =
            Some("player.additem 0x0000000F 1".to_string());
        term.confirm_selection_with_vm(&mut vm);
        assert!(matches!(term.screen, TerminalScreen::TextView { .. }));
    }
}
