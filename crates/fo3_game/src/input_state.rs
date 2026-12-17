//! 殻側の入力状態 (キー・マウスの保持状態)。
//!
//! S8-4 で旧 `Controller` を解体した際に切り出した、入力デバイスの
//! 現在状態を保持する構造体。キー割当の解決は `input::InputManager`
//! が担い、本構造体はその結果として同期される押下状態と、常時走行・
//! 自動移動などのトグル状態、マウスボタンの保持状態を持つ。
//! 中核 (`fo3_engine`) へは毎フレーム [`snapshot`] で
//! `fo3_engine::player::PlayerInput` として渡す。
//!
//! 参照元: Gamebryo 2.6 `NiInputSystem` のデバイス状態保持

use fo3_engine::player::PlayerInput;

/// キー・マウス入力の保持状態 (殻側)。
pub struct InputState {
    // キー入力状態 (InputManager から毎イベント同期される)
    pub key_forward: bool,
    pub key_backward: bool,
    pub key_left: bool,
    pub key_right: bool,
    pub key_jump: bool,
    pub key_run: bool,
    pub key_sneak: bool,
    /// 常時走行 (Always Run) 状態。実機デフォルトは ON
    /// (Fallout_default.ini [Controls] bAlwaysRunByDefault=1)、CapsLock で切替。
    /// 実効走行 = always_run XOR Shift 押下。
    pub always_run: bool,
    /// 自動移動 (Auto Move, Q) 状態。
    pub auto_move: bool,
    /// ブロックキー (LeftAlt) の保持状態。マウス右ボタンと OR で
    /// 中核の block_down になる。
    pub key_block: bool,
    /// 武器構え/リロード (R) の保持状態。
    pub ready_weapon_down: bool,
    // マウス入力状態
    pub left_mouse_down: bool,
    pub right_mouse_down: bool,
    pub last_mouse_pos: Option<(f64, f64)>,
}

impl InputState {
    /// 初期状態を構築する。走行キーは Fallout 3 デフォルト
    /// (常時 Run、Shift で Walk 切替) に合わせて true で始まる。
    pub fn new() -> Self {
        Self {
            key_forward: false,
            key_backward: false,
            key_left: false,
            key_right: false,
            key_jump: false,
            key_run: true, // Fallout 3 デフォルトは常時Run (ShiftでWalk切替)
            key_sneak: false,
            always_run: true,
            auto_move: false,
            key_block: false,
            ready_weapon_down: false,
            left_mouse_down: false,
            right_mouse_down: false,
            last_mouse_pos: None,
        }
    }

    /// 現在の保持状態から、中核へ渡す入力スナップショットを切り取る。
    pub fn snapshot(&self) -> PlayerInput {
        PlayerInput {
            forward: self.key_forward,
            backward: self.key_backward,
            left: self.key_left,
            right: self.key_right,
            jump: self.key_jump,
            run: self.key_run,
            sneak: self.key_sneak,
            auto_move: self.auto_move,
            attack_down: self.left_mouse_down,
            block_down: self.right_mouse_down || self.key_block,
            ready_weapon_down: self.ready_weapon_down,
        }
    }
}

impl Default for InputState {
    fn default() -> Self {
        Self::new()
    }
}
