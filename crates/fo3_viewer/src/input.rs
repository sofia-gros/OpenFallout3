//! # キーマネージャー & 入力バインディングシステム (`InputManager`)
//!
//! Fallout 3 PC 実機準拠の操作系（`Fallout.ini` `[Controls]`）および
//! F1〜F12 ファンクションキーによるデバッグ機能を統括する。
//! 参照元: Gamebryo 2.6 入力マッピング, Fallout 3 PC Default Keybindings

use std::collections::{HashMap, HashSet};
use winit::keyboard::KeyCode;

/// ゲームプレイアクション (Fallout 3 実機準拠)
///
/// 既定キーは Fallout3.exe 自身が書き出す FalloutPrefs.ini `[Controls]`
/// セクションから復号した実機デフォルト (DIK スキャンコード表記)。
/// マウスボタン割当 (Use=左, Block=右, TogglePOV=中) はキーボード管理外の
/// ため app/handler.rs 側で同じアクションへ接続する。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GameAction {
    /// 前進 (W)
    Forward,
    /// 後退 (S)
    Backward,
    /// 左平行移動 (A)
    StrafeLeft,
    /// 右平行移動 (D)
    StrafeRight,
    /// ジャンプ (Space)
    Jump,
    /// しゃがみ / スニーク (LeftCtrl)
    Sneak,
    /// 走行修飾 (LeftShift)。実機は「常時走行」既定 (INI bAlwaysRunByDefault=1)
    /// のため、既定では Shift を押すと歩行、CapsLock で常時走行自体を切替える。
    Run,
    /// 常時走行トグル (CapsLock)
    AlwaysRun,
    /// 自動移動トグル (Q)
    AutoMove,
    /// アクティベート / 調べる / 話す (E)
    Activate,
    /// 使用 / 攻撃 (マウス左ボタン)
    Use,
    /// ブロック (マウス右ボタン / LeftAlt)
    Block,
    /// 武器構え / リロード (R)
    ReadyWeapon,
    /// 視点切替 (1人称 ⇔ 3人称) (F / マウス中ボタン)
    TogglePOV,
    /// V.A.T.S. (V)
    Vats,
    /// Pip-Boy / メニュー (Tab)
    PipBoy,
    /// 待機メニュー (T)
    Wait,
    /// つかむ (Z)
    Grab,
    /// ホットキー 1 (数字 1)
    Hotkey1,
    /// ホットキー 2 (数字 2)
    Hotkey2,
    /// ホットキー 3 (数字 3)
    Hotkey3,
    /// ホットキー 4 (数字 4)
    Hotkey4,
    /// ホットキー 5 (数字 5)
    Hotkey5,
    /// ホットキー 6 (数字 6)
    Hotkey6,
    /// ホットキー 7 (数字 7)
    Hotkey7,
    /// ホットキー 8 (数字 8)
    Hotkey8,
    /// クイックセーブ (F5) — 実機デフォルト。デバッグ割当より実機が優先。
    QuickSave,
    /// クイックロード (F9) — 実機デフォルト。デバッグ割当より実機が優先。
    QuickLoad,
}

/// 開発・デバッグ用ファンクションアクション (ビューア追加分)
///
/// 実機デフォルトと衝突するキーには置かない。F5/F9 は実機の
/// QuickSave/QuickLoad が優先するためデバッグ側には存在しない。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DebugAction {
    /// F1: 操作キーヘルプ表示
    Help,
    /// F2: Havok コリジョンワイヤーフレーム表示切替
    ToggleCollision,
    /// F3: セル環境フォグ ON/OFF
    ToggleFog,
    /// F4: ビューア補助ヘッドライト ON/OFF
    ToggleHeadlight,
    /// F6: スクリプト / AI パッケージ再評価
    ReloadScripts,
    /// F7: カメラ位置・注視点自動再フォーカス (Reset)
    ResetCamera,
    /// F8: メッシュワイヤーフレーム表示切替
    ToggleWireframe,
    /// F10: HUD / UI 表示切替
    ToggleHud,
    /// F11: フルスクリーン表示切替
    ToggleFullscreen,
    /// F12: 俯瞰フリーオービットカメラ切替 (Orbit ⇔ Standard)
    ToggleFreeOrbit,
}

/// 入力コマンドの分類
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum InputCommand {
    Game(GameAction),
    Debug(DebugAction),
}

/// キー入力とバインドの統合管理マネージャー。
#[derive(Clone, Debug)]
pub struct InputManager {
    /// キーコードから割り当てられたアクションへのマップ
    bindings: HashMap<KeyCode, Vec<InputCommand>>,
    /// 現在押下状態の物理キーセット
    pressed_keys: HashSet<KeyCode>,
    /// 当該フレームで押下されたゲームアクション (立ち上がりエッジ)
    just_pressed_game: HashSet<GameAction>,
    /// 当該フレームで押下されたデバッグアクション (立ち上がりエッジ)
    just_pressed_debug: HashSet<DebugAction>,
    /// 当該フレームで離されたゲームアクション (立ち下がりエッジ)
    just_released_game: HashSet<GameAction>,
    /// 当該フレームで離されたデバッグアクション (立ち下がりエッジ)
    just_released_debug: HashSet<DebugAction>,
}

impl Default for InputManager {
    fn default() -> Self {
        Self::new()
    }
}

impl InputManager {
    /// Fallout 3 PC 実機標準バインディングおよび F1〜F12 デバッグバインディングで初期化する。
    pub fn new() -> Self {
        let mut mgr = Self {
            bindings: HashMap::new(),
            pressed_keys: HashSet::new(),
            just_pressed_game: HashSet::new(),
            just_pressed_debug: HashSet::new(),
            just_released_game: HashSet::new(),
            just_released_debug: HashSet::new(),
        };

        // --- Fallout 3 PC 実機標準コントロール ---
        // 根拠: FalloutPrefs.ini [Controls] (Fallout3.exe が書き出す実機
        // デフォルト)。矢印キーは実機マップに存在しないため割り当てない。
        // 移動
        mgr.bind_game(KeyCode::KeyW, GameAction::Forward);
        mgr.bind_game(KeyCode::KeyS, GameAction::Backward);
        mgr.bind_game(KeyCode::KeyA, GameAction::StrafeLeft);
        mgr.bind_game(KeyCode::KeyD, GameAction::StrafeRight);

        // アクション
        mgr.bind_game(KeyCode::Space, GameAction::Jump);
        mgr.bind_game(KeyCode::ControlLeft, GameAction::Sneak);
        mgr.bind_game(KeyCode::ShiftLeft, GameAction::Run);
        mgr.bind_game(KeyCode::CapsLock, GameAction::AlwaysRun);
        mgr.bind_game(KeyCode::KeyQ, GameAction::AutoMove);
        mgr.bind_game(KeyCode::KeyE, GameAction::Activate);
        mgr.bind_game(KeyCode::AltLeft, GameAction::Block);
        mgr.bind_game(KeyCode::KeyR, GameAction::ReadyWeapon);
        mgr.bind_game(KeyCode::KeyF, GameAction::TogglePOV);
        mgr.bind_game(KeyCode::KeyV, GameAction::Vats);
        mgr.bind_game(KeyCode::Tab, GameAction::PipBoy);
        mgr.bind_game(KeyCode::KeyT, GameAction::Wait);
        mgr.bind_game(KeyCode::KeyZ, GameAction::Grab);
        mgr.bind_game(KeyCode::Digit1, GameAction::Hotkey1);
        mgr.bind_game(KeyCode::Digit2, GameAction::Hotkey2);
        mgr.bind_game(KeyCode::Digit3, GameAction::Hotkey3);
        mgr.bind_game(KeyCode::Digit4, GameAction::Hotkey4);
        mgr.bind_game(KeyCode::Digit5, GameAction::Hotkey5);
        mgr.bind_game(KeyCode::Digit6, GameAction::Hotkey6);
        mgr.bind_game(KeyCode::Digit7, GameAction::Hotkey7);
        mgr.bind_game(KeyCode::Digit8, GameAction::Hotkey8);

        // 実機デフォルト (デバッグ割当より優先)
        mgr.bind_game(KeyCode::F5, GameAction::QuickSave);
        mgr.bind_game(KeyCode::F9, GameAction::QuickLoad);

        // --- デバッグファンクションキー (ビューア追加分) ---
        mgr.bind_debug(KeyCode::F1, DebugAction::Help);
        mgr.bind_debug(KeyCode::F2, DebugAction::ToggleCollision);
        mgr.bind_debug(KeyCode::F3, DebugAction::ToggleFog);
        mgr.bind_debug(KeyCode::F4, DebugAction::ToggleHeadlight);
        mgr.bind_debug(KeyCode::F6, DebugAction::ReloadScripts);
        mgr.bind_debug(KeyCode::F7, DebugAction::ResetCamera);
        mgr.bind_debug(KeyCode::F8, DebugAction::ToggleWireframe);
        mgr.bind_debug(KeyCode::F10, DebugAction::ToggleHud);
        mgr.bind_debug(KeyCode::F11, DebugAction::ToggleFullscreen);
        mgr.bind_debug(KeyCode::F12, DebugAction::ToggleFreeOrbit);

        mgr
    }

    /// ゲームアクションにキーを割り当てる。
    pub fn bind_game(&mut self, key: KeyCode, action: GameAction) {
        let cmd = InputCommand::Game(action);
        let list = self.bindings.entry(key).or_default();
        if !list.contains(&cmd) {
            list.push(cmd);
        }
    }

    /// デバッグアクションにキーを割り当てる。
    pub fn bind_debug(&mut self, key: KeyCode, action: DebugAction) {
        let cmd = InputCommand::Debug(action);
        let list = self.bindings.entry(key).or_default();
        if !list.contains(&cmd) {
            list.push(cmd);
        }
    }

    /// 指定キーの割り当てを解除する。
    pub fn unbind_key(&mut self, key: KeyCode) {
        self.bindings.remove(&key);
    }

    /// 全バインドをクリアする。
    pub fn clear_bindings(&mut self) {
        self.bindings.clear();
    }

    /// 押下キーに対応する主要なアクションを取得する。
    pub fn get_action(&self, key: KeyCode) -> Option<InputCommand> {
        self.bindings
            .get(&key)
            .and_then(|list| list.first().copied())
    }

    /// フレーム開始時の入力エッジ状態リセット。
    pub fn update_frame(&mut self) {
        self.just_pressed_game.clear();
        self.just_pressed_debug.clear();
        self.just_released_game.clear();
        self.just_released_debug.clear();
    }

    /// 物理キーの押下・解放イベントを処理する。
    pub fn handle_key_event(&mut self, key: KeyCode, pressed: bool) {
        let was_pressed = self.pressed_keys.contains(&key);

        if pressed {
            self.pressed_keys.insert(key);
            if !was_pressed {
                if let Some(cmds) = self.bindings.get(&key) {
                    for cmd in cmds {
                        match cmd {
                            InputCommand::Game(action) => {
                                self.just_pressed_game.insert(*action);
                            }
                            InputCommand::Debug(action) => {
                                self.just_pressed_debug.insert(*action);
                            }
                        }
                    }
                }
            }
        } else {
            self.pressed_keys.remove(&key);
            if was_pressed {
                if let Some(cmds) = self.bindings.get(&key) {
                    for cmd in cmds {
                        match cmd {
                            InputCommand::Game(action) => {
                                self.just_released_game.insert(*action);
                            }
                            InputCommand::Debug(action) => {
                                self.just_released_debug.insert(*action);
                            }
                        }
                    }
                }
            }
        }
    }

    /// ゲームアクションが現在押下中（ホールド状態）であるかを判定。
    pub fn is_action_down(&self, action: GameAction) -> bool {
        let target = InputCommand::Game(action);
        self.pressed_keys.iter().any(|k| {
            self.bindings
                .get(k)
                .map(|list| list.contains(&target))
                .unwrap_or(false)
        })
    }

    /// デバッグアクションが現在押下中であるかを判定。
    pub fn is_debug_down(&self, action: DebugAction) -> bool {
        let target = InputCommand::Debug(action);
        self.pressed_keys.iter().any(|k| {
            self.bindings
                .get(k)
                .map(|list| list.contains(&target))
                .unwrap_or(false)
        })
    }

    /// 当該フレームでゲームアクションが新たに押されたか（立ち上がりエッジ）。
    pub fn is_action_just_pressed(&self, action: GameAction) -> bool {
        self.just_pressed_game.contains(&action)
    }

    /// 当該フレームでデバッグアクションが新たに押されたか（立ち上がりエッジ）。
    pub fn is_debug_just_pressed(&self, action: DebugAction) -> bool {
        self.just_pressed_debug.contains(&action)
    }

    /// 操作説明ガイドテキストを生成して返す。
    pub fn get_guide_text(&self) -> String {
        let mut s = String::new();
        s.push_str("\n============================================================\n");
        s.push_str("★ Fallout 3 実機標準操作体系 (InputManager)\n");
        s.push_str("============================================================\n");
        s.push_str("  [ゲーム操作 (Fallout 3 実機準拠)]\n");
        s.push_str("    W, A, S, D        : 移動 (前後・左右平行移動)\n");
        s.push_str("    Space             : ジャンプ\n");
        s.push_str("    左Ctrl            : しゃがみ / スニーク\n");
        s.push_str("    左Shift           : 歩き (常時走行 ON 時) / 走り (OFF 時)\n");
        s.push_str("    CapsLock          : 常時走行トグル (Always Run)\n");
        s.push_str("    Q                 : 自動移動トグル (Auto Move)\n");
        s.push_str("    E                 : 調べる / 話す / 扉を開ける (Activate)\n");
        s.push_str("    左クリック        : 使用 / 攻撃 (Use)\n");
        s.push_str("    右クリック / 左Alt: ブロック (Block)\n");
        s.push_str("    R                 : 武器構え / リロード\n");
        s.push_str("    F / 中クリック    : 1人称 ⇔ 3人称 視点切替 (POV Toggle)\n");
        s.push_str("    V                 : V.A.T.S.\n");
        s.push_str("    Tab               : Pip-Boy / メニュー\n");
        s.push_str("    T                 : 待機 (Wait)\n");
        s.push_str("    Z                 : つかむ (Grab)\n");
        s.push_str("    1 〜 8            : ホットキー 1 〜 8\n");
        s.push_str("    F5 / F9           : クイックセーブ / クイックロード\n");
        s.push_str("    マウス移動        : 視線変更 (Look, ポインタキャプチャ)\n");
        s.push_str("    マウスホイール    : 3人称ズーム (最小まで回すと1人称)\n");
        s.push_str("  [デバッグ・検証操作 (F1 〜 F12)]\n");
        s.push_str("    F1                : この操作ガイドを表示\n");
        s.push_str("    F2                : Havok コリジョンワイヤーフレーム表示切替\n");
        s.push_str("    F3                : セル環境フォグ ON/OFF 切替\n");
        s.push_str("    F4                : ビューア補助ヘッドライト ON/OFF 切替\n");
        s.push_str("    F7                : カメラ・スポーン位置の自動再フォーカス (Reset)\n");
        s.push_str("    F12               : 俯瞰フリーオービットカメラ切替 (Orbit ⇔ Standard)\n");
        s.push_str("    Esc               : 終了\n");
        s.push_str("============================================================\n");
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_input_manager_defaults_and_edges() {
        let mut mgr = InputManager::new();

        // 初期状態
        assert!(!mgr.is_action_down(GameAction::Forward));
        assert!(!mgr.is_action_just_pressed(GameAction::Forward));

        // KeyW 押下
        mgr.handle_key_event(KeyCode::KeyW, true);
        assert!(mgr.is_action_down(GameAction::Forward));
        assert!(mgr.is_action_just_pressed(GameAction::Forward));

        // 次フレーム
        mgr.update_frame();
        assert!(mgr.is_action_down(GameAction::Forward));
        assert!(!mgr.is_action_just_pressed(GameAction::Forward));

        // KeyW 解放
        mgr.handle_key_event(KeyCode::KeyW, false);
        assert!(!mgr.is_action_down(GameAction::Forward));

        // F12 デバッグキー
        mgr.handle_key_event(KeyCode::F12, true);
        assert!(mgr.is_debug_down(DebugAction::ToggleFreeOrbit));
        assert!(mgr.is_debug_just_pressed(DebugAction::ToggleFreeOrbit));
    }

    /// 実機デフォルトマップ (FalloutPrefs.ini [Controls] 復号結果) の回帰テスト。
    #[test]
    fn test_original_default_keymap() {
        let mgr = InputManager::new();
        use crate::input::InputCommand as C;
        // 移動は WASD のみ。矢印は実機マップに無い。
        assert_eq!(mgr.get_action(KeyCode::KeyW), Some(C::Game(GameAction::Forward)));
        assert_eq!(mgr.get_action(KeyCode::KeyS), Some(C::Game(GameAction::Backward)));
        assert_eq!(mgr.get_action(KeyCode::KeyA), Some(C::Game(GameAction::StrafeLeft)));
        assert_eq!(mgr.get_action(KeyCode::KeyD), Some(C::Game(GameAction::StrafeRight)));
        assert_eq!(mgr.get_action(KeyCode::ArrowUp), None);
        assert_eq!(mgr.get_action(KeyCode::ArrowLeft), None);
        // V は V.A.T.S. であって視点切替ではない。視点切替は F のみ。
        assert_eq!(mgr.get_action(KeyCode::KeyV), Some(C::Game(GameAction::Vats)));
        assert_eq!(mgr.get_action(KeyCode::KeyF), Some(C::Game(GameAction::TogglePOV)));
        // F5/F9 は実機のクイックセーブ/ロード (ゲームアクション) であり、
        // デバッグ割当は存在しない。
        assert_eq!(mgr.get_action(KeyCode::F5), Some(C::Game(GameAction::QuickSave)));
        assert_eq!(mgr.get_action(KeyCode::F9), Some(C::Game(GameAction::QuickLoad)));
        assert!(!mgr.is_debug_down(DebugAction::ToggleFreeOrbit));
        // 追加された実機アクション
        assert_eq!(mgr.get_action(KeyCode::CapsLock), Some(C::Game(GameAction::AlwaysRun)));
        assert_eq!(mgr.get_action(KeyCode::KeyQ), Some(C::Game(GameAction::AutoMove)));
        assert_eq!(mgr.get_action(KeyCode::KeyZ), Some(C::Game(GameAction::Grab)));
        assert_eq!(mgr.get_action(KeyCode::Digit1), Some(C::Game(GameAction::Hotkey1)));
        assert_eq!(mgr.get_action(KeyCode::Digit8), Some(C::Game(GameAction::Hotkey8)));
        // 右側の Ctrl/Shift は実機マップに無い (左のみ)
        assert_eq!(mgr.get_action(KeyCode::ControlRight), None);
        assert_eq!(mgr.get_action(KeyCode::ShiftRight), None);
        // デバッグキーは追加として残る
        assert_eq!(
            mgr.get_action(KeyCode::F1),
            Some(C::Debug(DebugAction::Help))
        );
        assert_eq!(
            mgr.get_action(KeyCode::F12),
            Some(C::Debug(DebugAction::ToggleFreeOrbit))
        );
    }

    #[test]
    fn test_input_manager_rebinding() {
        let mut mgr = InputManager::new();
        // KeyW を解除して KeyI に再割り当て
        mgr.unbind_key(KeyCode::KeyW);
        assert!(!mgr.is_action_down(GameAction::Forward));

        mgr.handle_key_event(KeyCode::KeyW, true);
        assert!(!mgr.is_action_down(GameAction::Forward));

        mgr.bind_game(KeyCode::KeyI, GameAction::Forward);
        mgr.handle_key_event(KeyCode::KeyI, true);
        assert!(mgr.is_action_down(GameAction::Forward));
    }
}
