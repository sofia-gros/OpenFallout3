//! XInput ゲームパッドのマッピング層 (純粋ロジック)。
//!
//! 原典は XINPUT1_3.DLL の `XInputGetState` / `XInputSetState` を使い、
//! FalloutPrefs.ini [Controls] の 4 バイト目にあるコントロールコードで
//! アクションを引く (入力マネージャの制御状態配列はコードで引かれる)。
//!
//! コード -> 物理入力の対応表は原典のマッピング関数を分離できなかった
//! ため、オーナーの実 FalloutPrefs.ini の割当て全件と FO3 の 360
//! レイアウト (LB = 視点切替、RB = V.A.T.S.) から再構成した (seam S8)。

/// XINPUT_GAMEPAD のボタン ビット (XInput の公開定数)。
pub mod buttons {
    pub const DPAD_UP: u16 = 0x0001;
    pub const DPAD_DOWN: u16 = 0x0002;
    pub const DPAD_LEFT: u16 = 0x0004;
    pub const DPAD_RIGHT: u16 = 0x0008;
    pub const START: u16 = 0x0010;
    pub const BACK: u16 = 0x0020;
    pub const LEFT_THUMB: u16 = 0x0040;
    pub const RIGHT_THUMB: u16 = 0x0080;
    pub const LEFT_SHOULDER: u16 = 0x0100;
    pub const RIGHT_SHOULDER: u16 = 0x0200;
    pub const A: u16 = 0x1000;
    pub const B: u16 = 0x2000;
    pub const X: u16 = 0x4000;
    pub const Y: u16 = 0x8000;
}

/// スティックのデッドゾーン。原典 `FUN_0065c280` が軸値の絶対値と
/// 比較する定数 (`_DAT_00e067fc` = 8689.0) を採用する。
pub const STICK_DEADZONE: f32 = 8689.0;

/// トリガーを押下とみなす閾値 (XInput の慣例値)。
pub const TRIGGER_THRESHOLD: u8 = 30;

/// パッドのコントロールコード (FalloutPrefs.ini [Controls] の 4 バイト目)。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PadSource {
    /// 0x07: Back (Rest/待機)。
    Back,
    /// 0x08: 左スティック押し込み (Crouch/Sneak)。
    LeftThumb,
    /// 0x09: 右スティック押し込み (Grab)。
    RightThumb,
    /// 0x0A: A (Activate)。
    A,
    /// 0x0B: B (Menu Mode)。
    B,
    /// 0x0C: X (Ready Item)。
    X,
    /// 0x0D: Y (Jump)。
    Y,
    /// 0x0E: RB (V.A.T.S.)。
    RightShoulder,
    /// 0x0F: LB (Toggle POV)。
    LeftShoulder,
    /// 0x10: LT (Block)。
    LeftTrigger,
    /// 0x11: RT (Use/攻撃)。
    RightTrigger,
    /// 0x12: 未割当 (予備)。
    Reserved12,
    /// 0x13: 左スティック上 (Forward)。
    LeftStickUp,
    /// 0x14: 左スティック下 (Back)。
    LeftStickDown,
    /// 0x15: 未割当 (予備)。
    Reserved15,
    /// 0x16: 左スティック右 (Slide Right)。
    LeftStickRight,
    /// 0x17: 左スティック左 (Slide Left)。
    LeftStickLeft,
    /// 0x04: Start (メニュー系。prefs の既定割当には現れない)。
    Start,
    /// DPad 上。
    DpadUp,
    /// DPad 下。
    DpadDown,
    /// DPad 左。
    DpadLeft,
    /// DPad 右。
    DpadRight,
    /// 未知のコード。
    Unknown(u8),
}

impl PadSource {
    /// prefs のコードから引く。
    pub fn from_code(code: u8) -> PadSource {
        match code {
            0x07 => PadSource::Back,
            0x08 => PadSource::LeftThumb,
            0x09 => PadSource::RightThumb,
            0x0A => PadSource::A,
            0x0B => PadSource::B,
            0x0C => PadSource::X,
            0x0D => PadSource::Y,
            0x0E => PadSource::RightShoulder,
            0x0F => PadSource::LeftShoulder,
            0x10 => PadSource::LeftTrigger,
            0x11 => PadSource::RightTrigger,
            0x12 => PadSource::Reserved12,
            0x13 => PadSource::LeftStickUp,
            0x14 => PadSource::LeftStickDown,
            0x15 => PadSource::Reserved15,
            0x16 => PadSource::LeftStickRight,
            0x17 => PadSource::LeftStickLeft,
            other => PadSource::Unknown(other),
        }
    }

    /// コードに戻す。
    pub fn code(self) -> u8 {
        match self {
            PadSource::Back => 0x07,
            PadSource::LeftThumb => 0x08,
            PadSource::RightThumb => 0x09,
            PadSource::A => 0x0A,
            PadSource::B => 0x0B,
            PadSource::X => 0x0C,
            PadSource::Y => 0x0D,
            PadSource::RightShoulder => 0x0E,
            PadSource::LeftShoulder => 0x0F,
            PadSource::LeftTrigger => 0x10,
            PadSource::RightTrigger => 0x11,
            PadSource::Reserved12 => 0x12,
            PadSource::LeftStickUp => 0x13,
            PadSource::LeftStickDown => 0x14,
            PadSource::Reserved15 => 0x15,
            PadSource::LeftStickRight => 0x16,
            PadSource::LeftStickLeft => 0x17,
            PadSource::Start => 0x04,
            PadSource::DpadUp => 0x00,
            PadSource::DpadDown => 0x01,
            PadSource::DpadLeft => 0x02,
            PadSource::DpadRight => 0x03,
            PadSource::Unknown(c) => c,
        }
    }
}

/// XINPUT_GAMEPAD に対応する生状態。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct XInputStateRaw {
    pub buttons: u16,
    pub left_trigger: u8,
    pub right_trigger: u8,
    pub thumb_lx: i16,
    pub thumb_ly: i16,
    pub thumb_rx: i16,
    pub thumb_ry: i16,
}

impl XInputStateRaw {
    /// そのソースが押下状態か。
    pub fn is_active(&self, source: PadSource) -> bool {
        let b = self.buttons;
        match source {
            PadSource::Back => b & buttons::BACK != 0,
            PadSource::Start => b & buttons::START != 0,
            PadSource::LeftThumb => b & buttons::LEFT_THUMB != 0,
            PadSource::RightThumb => b & buttons::RIGHT_THUMB != 0,
            PadSource::A => b & buttons::A != 0,
            PadSource::B => b & buttons::B != 0,
            PadSource::X => b & buttons::X != 0,
            PadSource::Y => b & buttons::Y != 0,
            PadSource::RightShoulder => b & buttons::RIGHT_SHOULDER != 0,
            PadSource::LeftShoulder => b & buttons::LEFT_SHOULDER != 0,
            PadSource::LeftTrigger => self.left_trigger > TRIGGER_THRESHOLD,
            PadSource::RightTrigger => self.right_trigger > TRIGGER_THRESHOLD,
            PadSource::LeftStickUp => self.thumb_ly as f32 > STICK_DEADZONE,
            PadSource::LeftStickDown => (self.thumb_ly as f32) < -STICK_DEADZONE,
            PadSource::LeftStickRight => self.thumb_lx as f32 > STICK_DEADZONE,
            PadSource::LeftStickLeft => (self.thumb_lx as f32) < -STICK_DEADZONE,
            PadSource::DpadUp => b & buttons::DPAD_UP != 0,
            PadSource::DpadDown => b & buttons::DPAD_DOWN != 0,
            PadSource::DpadLeft => b & buttons::DPAD_LEFT != 0,
            PadSource::DpadRight => b & buttons::DPAD_RIGHT != 0,
            PadSource::Reserved12 | PadSource::Reserved15 | PadSource::Unknown(_) => false,
        }
    }

    /// デッドゾーン処理済みの軸 (x, y)。範囲は [-1, 1]。
    fn axis(x: i16, y: i16) -> (f32, f32) {
        let (fx, fy) = (x as f32, y as f32);
        let mag = (fx * fx + fy * fy).sqrt();
        if mag <= STICK_DEADZONE {
            return (0.0, 0.0);
        }
        let scaled = ((mag - STICK_DEADZONE) / (32767.0 - STICK_DEADZONE)).min(1.0);
        let inv = scaled / mag;
        (fx * inv, fy * inv)
    }

    /// 移動軸 (左スティック)。y は前方向が正。
    pub fn move_axes(&self) -> (f32, f32) {
        Self::axis(self.thumb_lx, self.thumb_ly)
    }

    /// 視点軸 (右スティック)。
    pub fn look_axes(&self) -> (f32, f32) {
        Self::axis(self.thumb_rx, self.thumb_ry)
    }
}

/// ランブル (XInputSetState) の強さ。prefs の bGamePadRumble が
/// 有効なときだけ送る (判定は呼び出し側)。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rumble {
    pub left_motor: u16,
    pub right_motor: u16,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefs_codes_round_trip() {
        // オーナーの実 FalloutPrefs.ini に現れる全コード
        for code in [
            0x07u8, 0x08, 0x09, 0x0A, 0x0B, 0x0C, 0x0D, 0x0E, 0x0F, 0x10, 0x11, 0x13, 0x14, 0x16,
            0x17,
        ] {
            assert_eq!(PadSource::from_code(code).code(), code);
        }
    }

    #[test]
    fn buttons_and_sticks() {
        let mut st = XInputStateRaw::default();
        assert!(!st.is_active(PadSource::A));
        st.buttons = buttons::A | buttons::RIGHT_SHOULDER;
        assert!(st.is_active(PadSource::A));
        assert!(st.is_active(PadSource::RightShoulder));
        st.thumb_ly = 30000;
        assert!(st.is_active(PadSource::LeftStickUp));
        let (mx, my) = st.move_axes();
        assert!(my > 0.5 && mx.abs() < 0.01);
        st.thumb_ly = 100; // デッドゾーン内
        assert!(!st.is_active(PadSource::LeftStickUp));
        assert_eq!(st.move_axes(), (0.0, 0.0));
    }

    #[test]
    fn triggers() {
        let mut st = XInputStateRaw::default();
        st.left_trigger = 200;
        assert!(st.is_active(PadSource::LeftTrigger));
        assert!(!st.is_active(PadSource::RightTrigger));
    }
}
