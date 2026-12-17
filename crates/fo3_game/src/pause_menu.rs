//! ポーズメニュー (PauseMenu) の殻側状態と入力処理。
//!
//! 表示状態の正本は本モジュールが持ち、エンジン側は
//! `ScriptVm::pause_open` を写しとして読む (`pipboy_open` と同じ
//! 契約)。開いている間、エンジンは MenuMode をディスパッチし
//! ゲーム時計を止める (原典ではポーズ表示中はゲーム世界が停止
//! する)。
//!
//! 項目と順序の根拠は出荷 `menus/options/pause_menu.xml`
//! (Fallout - Misc.bsa 実測): Continue (id 3) / Save (id 4) /
//! Load (id 5) / Settings (id 7) / Quit (id 8) の 5 ボタンが
//! `_spacing` 60 で並ぶ。有効条件も同 XML の `_enabled` 式に従う:
//! Continue は `_FlagIsPlayerDead` でない間、Save は
//! `_FlagIsSaveAllowed` の間 (XML 既定は真。本ポートでは保存を
//! 禁止する状態が未同定のため開中は真として供給し、根拠は
//! SEAMS.md S-GUI-24 に残す)、他は常時有効。
//!
//! キー割当: 原典 XML はゲームパッドの B ボタンを Continue の
//! clicked へ結ぶ (`<xbuttonb>` が pause_continue_button の
//! clicked を参照)。キーボードでは ESC が開閉 (再開)、上下で
//! 選択、Enter で決定とする (殻側の既存メニュー群と同じ流儀)。

use fo3_engine::GameState;
use winit::keyboard::KeyCode;

/// ポーズメニューの項目 (出荷 pause_menu.xml のボタン順)。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PauseEntry {
    /// ゲームへ戻る (pause_continue_button)。
    Continue,
    /// セーブ (pause_save_button)。
    Save,
    /// ロード (pause_load_button)。
    Load,
    /// 設定 (pause_settings_button)。
    Settings,
    /// 終了 (pause_quit_button)。
    Quit,
}

/// 項目の表示順 (XML の並び順そのまま)。
pub const PAUSE_ENTRIES: [PauseEntry; 5] = [
    PauseEntry::Continue,
    PauseEntry::Save,
    PauseEntry::Load,
    PauseEntry::Settings,
    PauseEntry::Quit,
];

/// 項目の有効判定 (XML の `_enabled` 式)。
/// `player_dead` はプレイヤーの HP が尽きた状態。
pub fn entry_enabled(entry: PauseEntry, player_dead: bool) -> bool {
    match entry {
        // <_enabled> <not src="PauseMenu" trait="_FlagIsPlayerDead"/>
        PauseEntry::Continue => !player_dead,
        // <_enabled> = _FlagIsSaveAllowed (XML 既定は真)。
        PauseEntry::Save => true,
        PauseEntry::Load | PauseEntry::Settings | PauseEntry::Quit => true,
    }
}

/// ポーズメニューの表示状態 (殻側の正本)。
#[derive(Debug, Clone)]
pub struct PauseMenuState {
    /// 開いているか。
    pub open: bool,
    /// 選択中項目の `PAUSE_ENTRIES` 上の位置。
    pub selected: usize,
}

impl Default for PauseMenuState {
    fn default() -> Self {
        Self::new()
    }
}

impl PauseMenuState {
    pub fn new() -> Self {
        Self {
            open: false,
            selected: 0,
        }
    }

    /// 開閉を切り替え、エンジン側の写し (`vm.pause_open`) を同期
    /// する。開くときは選択を先頭の有効項目へ戻す。
    pub fn set_open(&mut self, game: &mut GameState, open: bool) {
        self.open = open;
        game.vm.pause_open = open;
        if open {
            self.selected = 0;
        }
    }

    /// 選択中項目。
    pub fn selected_entry(&self) -> PauseEntry {
        PAUSE_ENTRIES[self.selected]
    }

    /// 選択を上下へ移す。無効な項目は飛ばす (原典のフォーカス
    /// 移動は無効ボタンを対象にしない)。
    pub fn move_selection(&mut self, delta: i32, player_dead: bool) {
        let len = PAUSE_ENTRIES.len() as i32;
        let mut next = self.selected as i32;
        for _ in 0..PAUSE_ENTRIES.len() {
            next = (next + delta).rem_euclid(len);
            if entry_enabled(PAUSE_ENTRIES[next as usize], player_dead) {
                self.selected = next as usize;
                return;
            }
        }
    }
}

/// ポーズメニューのキー処理が殻へ返す実行要求。
///
/// 状態遷移 (開閉・選択移動) は処理側で完結させ、セーブ／ロード／
/// 終了のようなセッション操作だけを呼び出し側 (window_input) が
/// 実行する。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PauseAction {
    /// 実行要求なし (選択移動など)。
    None,
    /// 再開した (Continue 決定または ESC)。状態は閉じ済み。
    Resumed,
    /// セーブ実行要求。原典ではセーブメニューから戻るとポーズへ
    /// 復帰するため、開いたままにする。
    Save,
    /// ロード実行要求。呼び出し側はロード後に閉じる。
    Load,
    /// 設定表示要求。本ポートに設定状態が無いため未接続
    /// (SEAMS.md S-GUI-24)。
    Settings,
    /// 終了要求。原典の Quit はメインメニューへ戻るが、本ポートに
    /// メインメニューは無いため呼び出し側はアプリケーション終了
    /// へ結ぶ (SEAMS.md S-GUI-24)。
    Quit,
}

/// ポーズ表示中のキー 1 件を処理する。表示中でない場合は何も
/// しない (`PauseAction::None`)。
pub fn handle_pause_key(
    state: &mut PauseMenuState,
    game: &mut GameState,
    key: KeyCode,
    player_dead: bool,
) -> PauseAction {
    if !state.open {
        return PauseAction::None;
    }
    match key {
        // ESC は再開 (原典の B ボタン → Continue と同じ役)。
        KeyCode::Escape => {
            state.set_open(game, false);
            println!("[PauseMenu] 閉じました (再開)");
            PauseAction::Resumed
        }
        KeyCode::ArrowUp | KeyCode::KeyW => {
            state.move_selection(-1, player_dead);
            PauseAction::None
        }
        KeyCode::ArrowDown | KeyCode::KeyS => {
            state.move_selection(1, player_dead);
            PauseAction::None
        }
        KeyCode::Enter | KeyCode::NumpadEnter | KeyCode::Space | KeyCode::KeyE => {
            let entry = state.selected_entry();
            if !entry_enabled(entry, player_dead) {
                return PauseAction::None;
            }
            match entry {
                PauseEntry::Continue => {
                    state.set_open(game, false);
                    println!("[PauseMenu] 閉じました (再開)");
                    PauseAction::Resumed
                }
                PauseEntry::Save => PauseAction::Save,
                PauseEntry::Load => PauseAction::Load,
                PauseEntry::Settings => PauseAction::Settings,
                PauseEntry::Quit => PauseAction::Quit,
            }
        }
        _ => PauseAction::None,
    }
}
