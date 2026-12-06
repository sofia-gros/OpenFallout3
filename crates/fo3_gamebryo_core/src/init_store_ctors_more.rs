//! 小さな初期化本体のモデル。
//!
//! 各本体は生成されたオブジェクトへ即値を決まった順序で格納し、
//! オブジェクト自身を返す。格納先オフセット・幅・値だけが本体ごとに違う。

/// 初期化対象の状態。証明済みフィールドは初期化本体が書くものだけである。
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Block007e0000O2State {
    /// バイトオフセット 0x0 のフィールド。
    pub field_0x0: u32,
    /// バイトオフセット 0x4 のフィールド。
    pub field_0x4: u32,
}

impl Default for Block007e0000O2State {
    fn default() -> Self {
        // 全フィールドが数値かバイトブロックなので、全ゼロ値が妥当な既定値である。
        unsafe { std::mem::zeroed() }
    }
}

impl Block007e0000O2State {
    /// ゼロ初期化した状態へ本体の格納を順序どおり適用し、状態を返す。
    pub fn create_initialized() -> Self {
        let mut state = Self::default();
        state.field_0x0 = 0xe20034;
        state.field_0x4 = 0;
        state
    }
}

/// 初期化対象の状態。証明済みフィールドは初期化本体が書くものだけである。
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Block00a20000O2State {
    /// バイトオフセット 0x0 のフィールド。
    pub field_0x0: u32,
    _pad_0x4: [u8; 2],
    /// バイトオフセット 0x6 のフィールド。
    pub field_0x6: u16,
    /// バイトオフセット 0x8 のフィールド。
    pub field_0x8: u32,
}

impl Default for Block00a20000O2State {
    fn default() -> Self {
        // 全フィールドが数値かバイトブロックなので、全ゼロ値が妥当な既定値である。
        unsafe { std::mem::zeroed() }
    }
}

impl Block00a20000O2State {
    /// ゼロ初期化した状態へ本体の格納を順序どおり適用し、状態を返す。
    pub fn create_initialized() -> Self {
        let mut state = Self::default();
        state.field_0x6 = 1;
        state.field_0x0 = 0xe85764;
        state.field_0x8 = 0x20000;
        state
    }
}

/// 初期化対象の状態。証明済みフィールドは初期化本体が書くものだけである。
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Block00d60000O2State {
    /// バイトオフセット 0x0 のフィールド。
    pub field_0x0: u32,
    /// バイトオフセット 0x4 のフィールド。
    pub field_0x4: u32,
    /// バイトオフセット 0x8 のフィールド。
    pub field_0x8: u8,
}

impl Default for Block00d60000O2State {
    fn default() -> Self {
        // 全フィールドが数値かバイトブロックなので、全ゼロ値が妥当な既定値である。
        unsafe { std::mem::zeroed() }
    }
}

impl Block00d60000O2State {
    /// ゼロ初期化した状態へ本体の格納を順序どおり適用し、状態を返す。
    pub fn create_initialized() -> Self {
        let mut state = Self::default();
        state.field_0x0 = 0;
        state.field_0x4 = 0;
        state.field_0x8 = 1;
        state
    }
}

/// 初期化対象の状態。証明済みフィールドは初期化本体が書くものだけである。
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Block00560000O2State {
    /// バイトオフセット 0x0 のフィールド。
    pub field_0x0: u32,
    /// バイトオフセット 0x4 のフィールド。
    pub field_0x4: u32,
}

impl Default for Block00560000O2State {
    fn default() -> Self {
        // 全フィールドが数値かバイトブロックなので、全ゼロ値が妥当な既定値である。
        unsafe { std::mem::zeroed() }
    }
}

impl Block00560000O2State {
    /// ゼロ初期化した状態へ本体の格納を順序どおり適用し、状態を返す。
    pub fn create_initialized() -> Self {
        let mut state = Self::default();
        state.field_0x0 = 0xde6e28;
        state.field_0x4 = 0;
        state
    }
}

/// 初期化対象の状態。証明済みフィールドは初期化本体が書くものだけである。
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct TESEscortPackageData {
    /// バイトオフセット 0x0 のフィールド。
    pub field_0x0: u32,
    /// バイトオフセット 0x4 のフィールド。
    pub field_0x4: u32,
    /// バイトオフセット 0x8 のフィールド。
    pub field_0x8: u32,
}

impl Default for TESEscortPackageData {
    fn default() -> Self {
        // 全フィールドが数値かバイトブロックなので、全ゼロ値が妥当な既定値である。
        unsafe { std::mem::zeroed() }
    }
}

impl TESEscortPackageData {
    /// ゼロ初期化した状態へ本体の格納を順序どおり適用し、状態を返す。
    pub fn create_initialized() -> Self {
        let mut state = Self::default();
        state.field_0x0 = 0xdfea30;
        state.field_0x4 = 0;
        state.field_0x8 = 0xc8;
        state
    }
}

#[cfg(test)]
#[allow(dead_code)]
mod tests {
    use super::*;
    #[test]
    fn block007e0000o2state_init() {
        let s = Block007e0000O2State::create_initialized();
        assert_eq!(s.field_0x0, 0xe20034);
        assert_eq!(std::mem::offset_of!(Block007e0000O2State, field_0x0), 0x0);
        assert_eq!(s.field_0x4, 0);
        assert_eq!(std::mem::offset_of!(Block007e0000O2State, field_0x4), 0x4);
    }
    #[test]
    fn block00a20000o2state_init() {
        let s = Block00a20000O2State::create_initialized();
        assert_eq!(s.field_0x6, 1);
        assert_eq!(std::mem::offset_of!(Block00a20000O2State, field_0x6), 0x6);
        assert_eq!(s.field_0x0, 0xe85764);
        assert_eq!(std::mem::offset_of!(Block00a20000O2State, field_0x0), 0x0);
        assert_eq!(s.field_0x8, 0x20000);
        assert_eq!(std::mem::offset_of!(Block00a20000O2State, field_0x8), 0x8);
    }
    #[test]
    fn block00d60000o2state_init() {
        let s = Block00d60000O2State::create_initialized();
        assert_eq!(s.field_0x0, 0);
        assert_eq!(std::mem::offset_of!(Block00d60000O2State, field_0x0), 0x0);
        assert_eq!(s.field_0x4, 0);
        assert_eq!(std::mem::offset_of!(Block00d60000O2State, field_0x4), 0x4);
        assert_eq!(s.field_0x8, 1);
        assert_eq!(std::mem::offset_of!(Block00d60000O2State, field_0x8), 0x8);
    }
    #[test]
    fn block00560000o2state_init() {
        let s = Block00560000O2State::create_initialized();
        assert_eq!(s.field_0x0, 0xde6e28);
        assert_eq!(std::mem::offset_of!(Block00560000O2State, field_0x0), 0x0);
        assert_eq!(s.field_0x4, 0);
        assert_eq!(std::mem::offset_of!(Block00560000O2State, field_0x4), 0x4);
    }
    #[test]
    fn tesescortpackagedata_init() {
        let s = TESEscortPackageData::create_initialized();
        assert_eq!(s.field_0x0, 0xdfea30);
        assert_eq!(std::mem::offset_of!(TESEscortPackageData, field_0x0), 0x0);
        assert_eq!(s.field_0x4, 0);
        assert_eq!(std::mem::offset_of!(TESEscortPackageData, field_0x4), 0x4);
        assert_eq!(s.field_0x8, 0xc8);
        assert_eq!(std::mem::offset_of!(TESEscortPackageData, field_0x8), 0x8);
    }
}
