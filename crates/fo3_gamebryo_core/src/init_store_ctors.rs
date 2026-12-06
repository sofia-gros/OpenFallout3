//! 小さな初期化本体のモデル。
//!
//! 各本体は生成されたオブジェクトへ即値を決まった順序で格納し、
//! オブジェクト自身を返す。格納先オフセット・幅・値だけが本体ごとに違う。

/// 初期化対象の状態。証明済みフィールドは初期化本体が書くものだけである。
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Block00460000O2State {
    /// バイトオフセット 0x0 のフィールド。
    pub field_0x0: u16,
    /// バイトオフセット 0x2 のフィールド。
    pub field_0x2: u16,
}

impl Default for Block00460000O2State {
    fn default() -> Self {
        // 全フィールドが数値かバイトブロックなので、全ゼロ値が妥当な既定値である。
        unsafe { std::mem::zeroed() }
    }
}

impl Block00460000O2State {
    /// ゼロ初期化した状態へ本体の格納を順序どおり適用し、状態を返す。
    pub fn create_initialized() -> Self {
        let mut state = Self::default();
        state.field_0x0 = 0;
        state.field_0x2 = 0;
        state
    }
}

/// 初期化対象の状態。証明済みフィールドは初期化本体が書くものだけである。
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Block007e0000O2State_0_e200a8 {
    /// バイトオフセット 0x0 のフィールド。
    pub field_0x0: u32,
    /// バイトオフセット 0x4 のフィールド。
    pub field_0x4: u32,
}

impl Default for Block007e0000O2State_0_e200a8 {
    fn default() -> Self {
        // 全フィールドが数値かバイトブロックなので、全ゼロ値が妥当な既定値である。
        unsafe { std::mem::zeroed() }
    }
}

impl Block007e0000O2State_0_e200a8 {
    /// ゼロ初期化した状態へ本体の格納を順序どおり適用し、状態を返す。
    pub fn create_initialized() -> Self {
        let mut state = Self::default();
        state.field_0x0 = 0xe200a8;
        state.field_0x4 = 0x10;
        state
    }
}

/// 初期化対象の状態。証明済みフィールドは初期化本体が書くものだけである。
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct NitrishapedataState {
    /// バイトオフセット 0x0 のフィールド。
    pub field_0x0: u16,
    _pad_0x2: [u8; 2],
    /// バイトオフセット 0x4 のフィールド。
    pub field_0x4: u32,
}

impl Default for NitrishapedataState {
    fn default() -> Self {
        // 全フィールドが数値かバイトブロックなので、全ゼロ値が妥当な既定値である。
        unsafe { std::mem::zeroed() }
    }
}

impl NitrishapedataState {
    /// ゼロ初期化した状態へ本体の格納を順序どおり適用し、状態を返す。
    pub fn create_initialized() -> Self {
        let mut state = Self::default();
        state.field_0x0 = 0;
        state.field_0x4 = 0;
        state
    }
}

/// 初期化対象の状態。証明済みフィールドは初期化本体が書くものだけである。
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Block00dc0000O2State {
    /// バイトオフセット 0x0 のフィールド。
    pub field_0x0: u32,
    /// バイトオフセット 0x4 のフィールド。
    pub field_0x4: u32,
}

impl Default for Block00dc0000O2State {
    fn default() -> Self {
        // 全フィールドが数値かバイトブロックなので、全ゼロ値が妥当な既定値である。
        unsafe { std::mem::zeroed() }
    }
}

impl Block00dc0000O2State {
    /// ゼロ初期化した状態へ本体の格納を順序どおり適用し、状態を返す。
    pub fn create_initialized() -> Self {
        let mut state = Self::default();
        state.field_0x0 = 8;
        state.field_0x4 = 8;
        state
    }
}

/// 初期化対象の状態。証明済みフィールドは初期化本体が書くものだけである。
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Block00560000O2State_4_dcd094 {
    /// バイトオフセット 0x0 のフィールド。
    pub field_0x0: u32,
    /// バイトオフセット 0x4 のフィールド。
    pub field_0x4: u32,
}

impl Default for Block00560000O2State_4_dcd094 {
    fn default() -> Self {
        // 全フィールドが数値かバイトブロックなので、全ゼロ値が妥当な既定値である。
        unsafe { std::mem::zeroed() }
    }
}

impl Block00560000O2State_4_dcd094 {
    /// ゼロ初期化した状態へ本体の格納を順序どおり適用し、状態を返す。
    pub fn create_initialized() -> Self {
        let mut state = Self::default();
        state.field_0x4 = 0xdcd094;
        state.field_0x0 = 0xde7160;
        state.field_0x4 = 0xde7148;
        state
    }
}

/// 初期化対象の状態。証明済みフィールドは初期化本体が書くものだけである。
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Block005a0000O2State {
    /// バイトオフセット 0x0 のフィールド。
    pub field_0x0: u32,
    /// バイトオフセット 0x4 のフィールド。
    pub field_0x4: u8,
    /// バイトオフセット 0x5 のフィールド。
    pub field_0x5: u8,
}

impl Default for Block005a0000O2State {
    fn default() -> Self {
        // 全フィールドが数値かバイトブロックなので、全ゼロ値が妥当な既定値である。
        unsafe { std::mem::zeroed() }
    }
}

impl Block005a0000O2State {
    /// ゼロ初期化した状態へ本体の格納を順序どおり適用し、状態を返す。
    pub fn create_initialized() -> Self {
        let mut state = Self::default();
        state.field_0x0 = 0xdfea88;
        state.field_0x4 = 1;
        state.field_0x5 = 0;
        state
    }
}

#[cfg(test)]
#[allow(dead_code)]
mod tests {
    use super::*;
    #[test]
    fn block00460000o2state_init() {
        let s = Block00460000O2State::create_initialized();
        assert_eq!(s.field_0x0, 0);
        assert_eq!(std::mem::offset_of!(Block00460000O2State, field_0x0), 0x0);
        assert_eq!(s.field_0x2, 0);
        assert_eq!(std::mem::offset_of!(Block00460000O2State, field_0x2), 0x2);
    }
    #[test]
    fn block007e0000o2state_0_e200a8_init() {
        let s = Block007e0000O2State_0_e200a8::create_initialized();
        assert_eq!(s.field_0x0, 0xe200a8);
        assert_eq!(std::mem::offset_of!(Block007e0000O2State_0_e200a8, field_0x0), 0x0);
        assert_eq!(s.field_0x4, 0x10);
        assert_eq!(std::mem::offset_of!(Block007e0000O2State_0_e200a8, field_0x4), 0x4);
    }
    #[test]
    fn nitrishapedatastate_init() {
        let s = NitrishapedataState::create_initialized();
        assert_eq!(s.field_0x0, 0);
        assert_eq!(std::mem::offset_of!(NitrishapedataState, field_0x0), 0x0);
        assert_eq!(s.field_0x4, 0);
        assert_eq!(std::mem::offset_of!(NitrishapedataState, field_0x4), 0x4);
    }
    #[test]
    fn block00dc0000o2state_init() {
        let s = Block00dc0000O2State::create_initialized();
        assert_eq!(s.field_0x0, 8);
        assert_eq!(std::mem::offset_of!(Block00dc0000O2State, field_0x0), 0x0);
        assert_eq!(s.field_0x4, 8);
        assert_eq!(std::mem::offset_of!(Block00dc0000O2State, field_0x4), 0x4);
    }
    #[test]
    fn block00560000o2state_4_dcd094_init() {
        let s = Block00560000O2State_4_dcd094::create_initialized();
        assert_eq!(s.field_0x4, 0xde7148);
        assert_eq!(std::mem::offset_of!(Block00560000O2State_4_dcd094, field_0x4), 0x4);
        assert_eq!(s.field_0x0, 0xde7160);
        assert_eq!(std::mem::offset_of!(Block00560000O2State_4_dcd094, field_0x0), 0x0);
    }
    #[test]
    fn block005a0000o2state_init() {
        let s = Block005a0000O2State::create_initialized();
        assert_eq!(s.field_0x0, 0xdfea88);
        assert_eq!(std::mem::offset_of!(Block005a0000O2State, field_0x0), 0x0);
        assert_eq!(s.field_0x4, 1);
        assert_eq!(std::mem::offset_of!(Block005a0000O2State, field_0x4), 0x4);
        assert_eq!(s.field_0x5, 0);
        assert_eq!(std::mem::offset_of!(Block005a0000O2State, field_0x5), 0x5);
    }
}
