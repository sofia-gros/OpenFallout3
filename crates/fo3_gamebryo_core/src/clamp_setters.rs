//! 値を 3 か 0 に丸めて格納する設定群のモデル。
//!
//! 各本体は引数を読み、3 との差を取り、符号反転と借り越し伝播で
//! 「引数が 3 でなければ全ビット 1、3 なら 0」のマスクを作り、
//! 3 との論理積を取って対象フィールドへ格納する。結果は、引数が
//! 3 以外なら 3、3 なら 0 である。格納先オフセットだけが本体ごとに違う。

/// 丸め格納の対象状態。証明済みフィールドはオフセット 0x68 のものだけである。
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct BsshaderbloodsplatterState {
    _pad_0x0: [u8; 104],
    /// バイトオフセット 0x68 のフィールド。
    pub field_0x68: i32,
}

impl Default for BsshaderbloodsplatterState {
    fn default() -> Self {
        // 全フィールドが数値かバイトブロックなので、全ゼロ値が妥当な既定値である。
        unsafe { std::mem::zeroed() }
    }
}

impl BsshaderbloodsplatterState {
    /// 引数が 3 以外なら 3 を、3 なら 0 をオフセット 0x68 のフィールドへ格納する。
    pub fn store_clamped_to_three_or_zero(&mut self, value: i32) {
        self.field_0x68 = if value != 3 { 3 } else { 0 };
    }
}

/// 丸め格納の対象状態。証明済みフィールドはオフセット 0xd8 のものだけである。
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct NirotdataState {
    _pad_0x0: [u8; 216],
    /// バイトオフセット 0xd8 のフィールド。
    pub field_0xd8: i32,
}

impl Default for NirotdataState {
    fn default() -> Self {
        // 全フィールドが数値かバイトブロックなので、全ゼロ値が妥当な既定値である。
        unsafe { std::mem::zeroed() }
    }
}

impl NirotdataState {
    /// 引数が 3 以外なら 3 を、3 なら 0 をオフセット 0xd8 のフィールドへ格納する。
    pub fn store_clamped_to_three_or_zero(&mut self, value: i32) {
        self.field_0xd8 = if value != 3 { 3 } else { 0 };
    }
}

/// 丸め格納の対象状態。証明済みフィールドはオフセット 0x84 のものだけである。
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Block00b40000O2State {
    _pad_0x0: [u8; 132],
    /// バイトオフセット 0x84 のフィールド。
    pub field_0x84: i32,
}

impl Default for Block00b40000O2State {
    fn default() -> Self {
        // 全フィールドが数値かバイトブロックなので、全ゼロ値が妥当な既定値である。
        unsafe { std::mem::zeroed() }
    }
}

impl Block00b40000O2State {
    /// 引数が 3 以外なら 3 を、3 なら 0 をオフセット 0x84 のフィールドへ格納する。
    pub fn store_clamped_to_three_or_zero(&mut self, value: i32) {
        self.field_0x84 = if value != 3 { 3 } else { 0 };
    }
}

/// 丸め格納の対象状態。証明済みフィールドはオフセット 0x90 のものだけである。
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Block00b60000O2State {
    _pad_0x0: [u8; 144],
    /// バイトオフセット 0x90 のフィールド。
    pub field_0x90: i32,
}

impl Default for Block00b60000O2State {
    fn default() -> Self {
        // 全フィールドが数値かバイトブロックなので、全ゼロ値が妥当な既定値である。
        unsafe { std::mem::zeroed() }
    }
}

impl Block00b60000O2State {
    /// 引数が 3 以外なら 3 を、3 なら 0 をオフセット 0x90 のフィールドへ格納する。
    pub fn store_clamped_to_three_or_zero(&mut self, value: i32) {
        self.field_0x90 = if value != 3 { 3 } else { 0 };
    }
}

/// 丸め格納の対象状態。証明済みフィールドはオフセット 0x6c のものだけである。
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Block00b60000O2State_6c {
    _pad_0x0: [u8; 108],
    /// バイトオフセット 0x6c のフィールド。
    pub field_0x6c: i32,
}

impl Default for Block00b60000O2State_6c {
    fn default() -> Self {
        // 全フィールドが数値かバイトブロックなので、全ゼロ値が妥当な既定値である。
        unsafe { std::mem::zeroed() }
    }
}

impl Block00b60000O2State_6c {
    /// 引数が 3 以外なら 3 を、3 なら 0 をオフセット 0x6c のフィールドへ格納する。
    pub fn store_clamped_to_three_or_zero(&mut self, value: i32) {
        self.field_0x6c = if value != 3 { 3 } else { 0 };
    }
}

#[cfg(test)]
#[allow(dead_code)]
mod tests {
    use super::*;
    #[test]
    fn bsshaderbloodsplatterstate_clamp() {
        let mut s = BsshaderbloodsplatterState::default();
        s.store_clamped_to_three_or_zero(7);
        assert_eq!(s.field_0x68, 3);
        s.store_clamped_to_three_or_zero(3);
        assert_eq!(s.field_0x68, 0);
        s.store_clamped_to_three_or_zero(-2);
        assert_eq!(s.field_0x68, 3);
        assert_eq!(std::mem::offset_of!(BsshaderbloodsplatterState, field_0x68), 0x68);
    }
    #[test]
    fn nirotdatastate_clamp() {
        let mut s = NirotdataState::default();
        s.store_clamped_to_three_or_zero(7);
        assert_eq!(s.field_0xd8, 3);
        s.store_clamped_to_three_or_zero(3);
        assert_eq!(s.field_0xd8, 0);
        s.store_clamped_to_three_or_zero(-2);
        assert_eq!(s.field_0xd8, 3);
        assert_eq!(std::mem::offset_of!(NirotdataState, field_0xd8), 0xd8);
    }
    #[test]
    fn block00b40000o2state_clamp() {
        let mut s = Block00b40000O2State::default();
        s.store_clamped_to_three_or_zero(7);
        assert_eq!(s.field_0x84, 3);
        s.store_clamped_to_three_or_zero(3);
        assert_eq!(s.field_0x84, 0);
        s.store_clamped_to_three_or_zero(-2);
        assert_eq!(s.field_0x84, 3);
        assert_eq!(std::mem::offset_of!(Block00b40000O2State, field_0x84), 0x84);
    }
    #[test]
    fn block00b60000o2state_clamp() {
        let mut s = Block00b60000O2State::default();
        s.store_clamped_to_three_or_zero(7);
        assert_eq!(s.field_0x90, 3);
        s.store_clamped_to_three_or_zero(3);
        assert_eq!(s.field_0x90, 0);
        s.store_clamped_to_three_or_zero(-2);
        assert_eq!(s.field_0x90, 3);
        assert_eq!(std::mem::offset_of!(Block00b60000O2State, field_0x90), 0x90);
    }
    #[test]
    fn block00b60000o2state_6c_clamp() {
        let mut s = Block00b60000O2State_6c::default();
        s.store_clamped_to_three_or_zero(7);
        assert_eq!(s.field_0x6c, 3);
        s.store_clamped_to_three_or_zero(3);
        assert_eq!(s.field_0x6c, 0);
        s.store_clamped_to_three_or_zero(-2);
        assert_eq!(s.field_0x6c, 3);
        assert_eq!(std::mem::offset_of!(Block00b60000O2State_6c, field_0x6c), 0x6c);
    }
}
