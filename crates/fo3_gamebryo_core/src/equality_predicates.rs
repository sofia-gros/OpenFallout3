//! フィールドと即値の等値述語のモデル。
//!
//! 各本体は結果レジスタをゼロにし、対象フィールドを即値と比べて、
//! 等しい場合だけ結果の下位バイトを 1 にする。他のビットは常に 0 である。

/// 等値述語の対象状態。証明済みフィールドはオフセット 0xfc のものだけである。
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Block00700000O2State {
    _pad_0x0: [u8; 252],
    /// バイトオフセット 0xfc のフィールド。
    pub field_0xfc: i32,
}

impl Default for Block00700000O2State {
    fn default() -> Self {
        // 全フィールドが数値かバイトブロックなので、全ゼロ値が妥当な既定値である。
        unsafe { std::mem::zeroed() }
    }
}

impl Block00700000O2State {
    /// オフセット 0xfc のフィールドが 1 と等しいかを返す。
    pub fn field_0xfc_equals_1(&self) -> bool {
        self.field_0xfc == 1
    }
}

/// 等値述語の対象状態。証明済みフィールドはオフセット 0x6c のものだけである。
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Block007c0000O2State {
    _pad_0x0: [u8; 108],
    /// バイトオフセット 0x6c のフィールド。
    pub field_0x6c: i32,
}

impl Default for Block007c0000O2State {
    fn default() -> Self {
        // 全フィールドが数値かバイトブロックなので、全ゼロ値が妥当な既定値である。
        unsafe { std::mem::zeroed() }
    }
}

impl Block007c0000O2State {
    /// オフセット 0x6c のフィールドが 4 と等しいかを返す。
    pub fn field_0x6c_equals_4(&self) -> bool {
        self.field_0x6c == 4
    }
}

/// 等値述語の対象状態。証明済みフィールドはオフセット 0xd0 のものだけである。
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Block007e0000O2State {
    _pad_0x0: [u8; 208],
    /// バイトオフセット 0xd0 のフィールド。
    pub field_0xd0: i32,
}

impl Default for Block007e0000O2State {
    fn default() -> Self {
        // 全フィールドが数値かバイトブロックなので、全ゼロ値が妥当な既定値である。
        unsafe { std::mem::zeroed() }
    }
}

impl Block007e0000O2State {
    /// オフセット 0xd0 のフィールドが 2 と等しいかを返す。
    pub fn field_0xd0_equals_2(&self) -> bool {
        self.field_0xd0 == 2
    }
}

/// 等値述語の対象状態。証明済みフィールドはオフセット 0x4 のものだけである。
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Block01State {
    _pad_0x0: [u8; 4],
    /// バイトオフセット 0x4 のフィールド。
    pub field_0x4: u8,
}

impl Default for Block01State {
    fn default() -> Self {
        // 全フィールドが数値かバイトブロックなので、全ゼロ値が妥当な既定値である。
        unsafe { std::mem::zeroed() }
    }
}

impl Block01State {
    /// オフセット 0x4 のフィールドが 0 と等しいかを返す。
    pub fn field_0x4_equals_0(&self) -> bool {
        self.field_0x4 == 0
    }
}

/// 等値述語の対象状態。証明済みフィールドはオフセット 0x4c のものだけである。
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Block00600000O2State {
    _pad_0x0: [u8; 76],
    /// バイトオフセット 0x4c のフィールド。
    pub field_0x4c: u8,
}

impl Default for Block00600000O2State {
    fn default() -> Self {
        // 全フィールドが数値かバイトブロックなので、全ゼロ値が妥当な既定値である。
        unsafe { std::mem::zeroed() }
    }
}

impl Block00600000O2State {
    /// オフセット 0x4c のフィールドが 2 と等しいかを返す。
    pub fn field_0x4c_equals_2(&self) -> bool {
        self.field_0x4c == 2
    }
}

#[cfg(test)]
#[allow(dead_code)]
mod tests {
    use super::*;
    #[test]
    fn block00700000o2state_eq() {
        let mut s = Block00700000O2State::default();
        assert!(!s.field_0xfc_equals_1() || 1 == 0);
        s.field_0xfc = 1;
        assert!(s.field_0xfc_equals_1());
        assert_eq!(std::mem::offset_of!(Block00700000O2State, field_0xfc), 0xfc);
    }
    #[test]
    fn block007c0000o2state_eq() {
        let mut s = Block007c0000O2State::default();
        assert!(!s.field_0x6c_equals_4() || 4 == 0);
        s.field_0x6c = 4;
        assert!(s.field_0x6c_equals_4());
        assert_eq!(std::mem::offset_of!(Block007c0000O2State, field_0x6c), 0x6c);
    }
    #[test]
    fn block007e0000o2state_eq() {
        let mut s = Block007e0000O2State::default();
        assert!(!s.field_0xd0_equals_2() || 2 == 0);
        s.field_0xd0 = 2;
        assert!(s.field_0xd0_equals_2());
        assert_eq!(std::mem::offset_of!(Block007e0000O2State, field_0xd0), 0xd0);
    }
    #[test]
    fn block01state_eq() {
        let mut s = Block01State::default();
        assert!(!s.field_0x4_equals_0() || 0 == 0);
        s.field_0x4 = 0;
        assert!(s.field_0x4_equals_0());
        assert_eq!(std::mem::offset_of!(Block01State, field_0x4), 0x4);
    }
    #[test]
    fn block00600000o2state_eq() {
        let mut s = Block00600000O2State::default();
        assert!(!s.field_0x4c_equals_2() || 2 == 0);
        s.field_0x4c = 2;
        assert!(s.field_0x4c_equals_2());
        assert_eq!(std::mem::offset_of!(Block00600000O2State, field_0x4c), 0x4c);
    }
}
