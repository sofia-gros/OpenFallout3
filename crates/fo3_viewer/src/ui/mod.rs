//! # UI (ユーザーインターフェース) サブシステム (殻側)
//!
//! Fallout 3 実機アセットおよび Gamebryo 2.6 アーキテクチャに準拠した UI 状態マシン。
//!
//! - 通常探索 (`Exploring`): カメラ操作、一人称/三人称移動、HUD表示
//! - 会話モード (`Dialog`): NPC 対話画面、トピック選択肢一覧、セリフ応答
//! - ターミナル画面 (`Terminal`): レトロ CRT ディスプレイ、階層メニュー、ログ表示
//! - ハッキング画面 (`Hacking`): 施錠ターミナルのパスワード推測画面
//!
//! 各画面の状態モデルは中核 (`fo3_engine::ui`) が担い、本モジュールは
//! モード保持・物理キーから意味操作への変換・描画ディスパッチだけを
//! 行う (Phase 3 Step 8 S8-7 で分離)。

pub mod dialog;
pub mod hacking;
pub mod lockpick;
pub mod terminal;

pub use dialog::DialogState;
pub use fo3_engine::ui::hacking::HackingUiState;
pub use fo3_engine::ui::lockpick::LockpickUiState;
pub use fo3_engine::ui::terminal::{TerminalScreen, TerminalState};

/// ビューアの実行モード。
#[derive(Clone, Debug)]
pub enum ViewerMode {
    /// 通常探索モード（一人称・三人称歩行、物理コリジョン、自由視点移動）
    Exploring,
    /// NPC 会話ダイアログモード（カメラ固定、UI 表示、トピック選択）
    Dialog(DialogState),
    /// ターミナル画面モード（全画面 CRT UI 表示、階層メニュー操作）
    Terminal(TerminalState),
    /// ロックピック画面モード（施錠されたドア・コンテナの開錠）
    Lockpick(LockpickUiState),
    /// ハッキング画面モード（施錠されたターミナルのパスワード推測）
    Hacking(HackingUiState),
}

impl Default for ViewerMode {
    fn default() -> Self {
        Self::Exploring
    }
}

impl ViewerMode {
    /// 現在のモードが通常探索モード以外（UI表示中）か判定。
    pub fn is_ui_active(&self) -> bool {
        !matches!(self, ViewerMode::Exploring)
    }

    /// UI 表示中のキー入力を処理する。UI によって消費された場合は true を返す。
    /// 参照元: Fallout 3 操作系 (会話終了・ターミナル退出は T キーまたは Escape)
    #[allow(dead_code)]
    pub fn handle_key(&mut self, key: winit::keyboard::KeyCode) -> bool {
        let mut dummy_vm = fo3_script::ScriptVm::new();
        self.handle_key_with_vm(key, &mut dummy_vm)
    }

    /// スクリプト VM と連携して UI 入力を処理する。
    /// 物理キーはここで中核の意味操作へ変換する。
    pub fn handle_key_with_vm(
        &mut self,
        key: winit::keyboard::KeyCode,
        vm: &mut fo3_script::ScriptVm,
    ) -> bool {
        match self {
            ViewerMode::Exploring => false,
            ViewerMode::Dialog(ref mut state) => {
                use winit::keyboard::KeyCode;
                match key {
                    KeyCode::KeyW | KeyCode::ArrowUp => {
                        state.select_up();
                        true
                    }
                    KeyCode::KeyS | KeyCode::ArrowDown => {
                        state.select_down();
                        true
                    }
                    KeyCode::KeyE | KeyCode::Enter | KeyCode::Space => {
                        if state.advance_with_vm(vm) {
                            *self = ViewerMode::Exploring;
                            println!("[会話UI] 会話を終了しました。");
                        }
                        true
                    }
                    KeyCode::KeyT | KeyCode::Escape => {
                        *self = ViewerMode::Exploring;
                        println!("[会話UI] 会話を終了しました。");
                        true
                    }
                    _ => true, // UI 開いている間は他の操作を吸収
                }
            }
            ViewerMode::Terminal(ref mut state) => {
                use winit::keyboard::KeyCode;
                match key {
                    KeyCode::KeyW | KeyCode::ArrowUp => {
                        state.select_up();
                        true
                    }
                    KeyCode::KeyS | KeyCode::ArrowDown => {
                        state.select_down();
                        true
                    }
                    KeyCode::KeyE | KeyCode::Enter => {
                        state.confirm_selection_with_vm(vm);
                        if state.is_closed {
                            *self = ViewerMode::Exploring;
                            println!("[ターミナルUI] ログアウトしました。");
                        }
                        true
                    }
                    KeyCode::KeyT | KeyCode::Escape => {
                        state.back();
                        if state.is_closed {
                            *self = ViewerMode::Exploring;
                            println!("[ターミナルUI] ログアウトしました。");
                        }
                        true
                    }
                    _ => true, // UI 開いている間は他の操作を吸収
                }
            }
            ViewerMode::Lockpick(ref mut state) => {
                use winit::keyboard::KeyCode;
                // 全キー入力でフレーム tick を進める (従来の handle_key の挙動)
                state.note_key_frame();
                match key {
                    KeyCode::KeyA | KeyCode::ArrowLeft => state.move_pick_left(),
                    KeyCode::KeyD | KeyCode::ArrowRight => state.move_pick_right(),
                    KeyCode::KeyE | KeyCode::Space => state.apply_torque(vm),
                    KeyCode::KeyF => state.force_lock(vm),
                    KeyCode::KeyT | KeyCode::Escape => state.abort(),
                    _ => {}
                }
                if state.is_closed {
                    *self = ViewerMode::Exploring;
                }
                true
            }
            ViewerMode::Hacking(ref mut state) => {
                use winit::keyboard::KeyCode;
                match key {
                    KeyCode::KeyW | KeyCode::ArrowUp => state.select_up(),
                    KeyCode::KeyS | KeyCode::ArrowDown => state.select_down(),
                    KeyCode::KeyE | KeyCode::Enter | KeyCode::Space => state.confirm_guess(vm),
                    KeyCode::KeyF => state.bracket_trick(),
                    KeyCode::KeyT | KeyCode::Escape => state.abort(),
                    _ => {}
                }
                if state.is_closed {
                    *self = ViewerMode::Exploring;
                }
                true
            }
        }
    }

    /// 現在のアクティブな UI (会話またはターミナル) を描画バッチへ記録。
    pub fn populate_batch(
        &self,
        batch: &mut fo3_render::TextBatch,
        font: &fo3_render::BitmapFont,
        width: f32,
        height: f32,
    ) {
        match self {
            ViewerMode::Exploring => {}
            ViewerMode::Dialog(ref state) => {
                dialog::render_to_batch(state, batch, font, width, height);
            }
            ViewerMode::Terminal(ref state) => {
                terminal::render_to_batch(state, batch, font, width, height);
            }
            ViewerMode::Lockpick(ref state) => {
                lockpick::render_to_batch(state, batch, font, width, height);
            }
            ViewerMode::Hacking(ref state) => {
                hacking::render_to_batch(state, batch, font, width, height);
            }
        }
    }
}
