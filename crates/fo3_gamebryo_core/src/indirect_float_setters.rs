//! 間接先浮動小数フィールドへの設定群のモデル。
//!
//! 各本体は所有者のポインタフィールドが指す対象オブジェクトの
//! 浮動小数フィールドへ引数をそのまま格納する。ポインタは無条件に
//! 参照される。対象側のオフセットだけが本体ごとに違う。

/// 間接設定の対象オブジェクト。証明済みフィールドはオフセット 0x1c のものだけである。
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct NipsysfieldmagnitudectlrStateTarget {
    _pad_0x0: [u8; 28],
    /// バイトオフセット 0x1c の浮動小数フィールド。
    pub field_0x1c: f32,
}

impl Default for NipsysfieldmagnitudectlrStateTarget {
    fn default() -> Self {
        // 全フィールドが数値かバイトブロックなので、全ゼロ値が妥当な既定値である。
        unsafe { std::mem::zeroed() }
    }
}

/// 間接設定の所有者。証明済みフィールドはオフセット 0x3c の対象ポインタだけである。
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct NipsysfieldmagnitudectlrState {
    _pad_0x0: [u8; 60],
    /// バイトオフセット 0x3c の対象ポインタ。
    pub target_object: *mut u8,
}

impl Default for NipsysfieldmagnitudectlrState {
    fn default() -> Self {
        // 全フィールドが数値かバイトブロックなので、全ゼロ値が妥当な既定値である。
        unsafe { std::mem::zeroed() }
    }
}

impl NipsysfieldmagnitudectlrState {
    /// 対象オブジェクトの浮動小数フィールドへ引数を格納する。
    pub fn set_target_value(&mut self, value: f32) {
        // 対象ポインタは原典でも無条件に参照される。
        unsafe { (*(self.target_object as *mut NipsysfieldmagnitudectlrStateTarget)).field_0x1c = value; }
    }
}

/// 間接設定の対象オブジェクト。証明済みフィールドはオフセット 0x18 のものだけである。
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct NipsysemitterspeedctlrStateTarget {
    _pad_0x0: [u8; 24],
    /// バイトオフセット 0x18 の浮動小数フィールド。
    pub field_0x18: f32,
}

impl Default for NipsysemitterspeedctlrStateTarget {
    fn default() -> Self {
        // 全フィールドが数値かバイトブロックなので、全ゼロ値が妥当な既定値である。
        unsafe { std::mem::zeroed() }
    }
}

/// 間接設定の所有者。証明済みフィールドはオフセット 0x3c の対象ポインタだけである。
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct NipsysemitterspeedctlrState {
    _pad_0x0: [u8; 60],
    /// バイトオフセット 0x3c の対象ポインタ。
    pub target_object: *mut u8,
}

impl Default for NipsysemitterspeedctlrState {
    fn default() -> Self {
        // 全フィールドが数値かバイトブロックなので、全ゼロ値が妥当な既定値である。
        unsafe { std::mem::zeroed() }
    }
}

impl NipsysemitterspeedctlrState {
    /// 対象オブジェクトの浮動小数フィールドへ引数を格納する。
    pub fn set_target_value(&mut self, value: f32) {
        // 対象ポインタは原典でも無条件に参照される。
        unsafe { (*(self.target_object as *mut NipsysemitterspeedctlrStateTarget)).field_0x18 = value; }
    }
}

/// 間接設定の対象オブジェクト。証明済みフィールドはオフセット 0x24 のものだけである。
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct NipsysemitterdeclinationvarctlrStateTarget {
    _pad_0x0: [u8; 36],
    /// バイトオフセット 0x24 の浮動小数フィールド。
    pub field_0x24: f32,
}

impl Default for NipsysemitterdeclinationvarctlrStateTarget {
    fn default() -> Self {
        // 全フィールドが数値かバイトブロックなので、全ゼロ値が妥当な既定値である。
        unsafe { std::mem::zeroed() }
    }
}

/// 間接設定の所有者。証明済みフィールドはオフセット 0x3c の対象ポインタだけである。
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct NipsysemitterdeclinationvarctlrState {
    _pad_0x0: [u8; 60],
    /// バイトオフセット 0x3c の対象ポインタ。
    pub target_object: *mut u8,
}

impl Default for NipsysemitterdeclinationvarctlrState {
    fn default() -> Self {
        // 全フィールドが数値かバイトブロックなので、全ゼロ値が妥当な既定値である。
        unsafe { std::mem::zeroed() }
    }
}

impl NipsysemitterdeclinationvarctlrState {
    /// 対象オブジェクトの浮動小数フィールドへ引数を格納する。
    pub fn set_target_value(&mut self, value: f32) {
        // 対象ポインタは原典でも無条件に参照される。
        unsafe { (*(self.target_object as *mut NipsysemitterdeclinationvarctlrStateTarget)).field_0x24 = value; }
    }
}

/// 間接設定の対象オブジェクト。証明済みフィールドはオフセット 0x28 のものだけである。
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct NipsysemitterplanaranglectlrStateTarget {
    _pad_0x0: [u8; 40],
    /// バイトオフセット 0x28 の浮動小数フィールド。
    pub field_0x28: f32,
}

impl Default for NipsysemitterplanaranglectlrStateTarget {
    fn default() -> Self {
        // 全フィールドが数値かバイトブロックなので、全ゼロ値が妥当な既定値である。
        unsafe { std::mem::zeroed() }
    }
}

/// 間接設定の所有者。証明済みフィールドはオフセット 0x3c の対象ポインタだけである。
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct NipsysemitterplanaranglectlrState {
    _pad_0x0: [u8; 60],
    /// バイトオフセット 0x3c の対象ポインタ。
    pub target_object: *mut u8,
}

impl Default for NipsysemitterplanaranglectlrState {
    fn default() -> Self {
        // 全フィールドが数値かバイトブロックなので、全ゼロ値が妥当な既定値である。
        unsafe { std::mem::zeroed() }
    }
}

impl NipsysemitterplanaranglectlrState {
    /// 対象オブジェクトの浮動小数フィールドへ引数を格納する。
    pub fn set_target_value(&mut self, value: f32) {
        // 対象ポインタは原典でも無条件に参照される。
        unsafe { (*(self.target_object as *mut NipsysemitterplanaranglectlrStateTarget)).field_0x28 = value; }
    }
}

#[cfg(test)]
#[allow(dead_code)]
mod tests {
    use super::*;
    #[test]
    fn nipsysfieldmagnitudectlrstate_indirect_set() {
        let mut target = NipsysfieldmagnitudectlrStateTarget::default();
        let mut s = NipsysfieldmagnitudectlrState::default();
        s.target_object = &mut target as *mut _ as *mut u8;
        s.set_target_value(-5.25);
        assert_eq!(target.field_0x1c.to_bits(), 0xc0a8_0000);
        assert_eq!(std::mem::offset_of!(NipsysfieldmagnitudectlrStateTarget, field_0x1c), 0x1c);
    }
    #[test]
    fn nipsysemitterspeedctlrstate_indirect_set() {
        let mut target = NipsysemitterspeedctlrStateTarget::default();
        let mut s = NipsysemitterspeedctlrState::default();
        s.target_object = &mut target as *mut _ as *mut u8;
        s.set_target_value(-5.25);
        assert_eq!(target.field_0x18.to_bits(), 0xc0a8_0000);
        assert_eq!(std::mem::offset_of!(NipsysemitterspeedctlrStateTarget, field_0x18), 0x18);
    }
    #[test]
    fn nipsysemitterdeclinationvarctlrstate_indirect_set() {
        let mut target = NipsysemitterdeclinationvarctlrStateTarget::default();
        let mut s = NipsysemitterdeclinationvarctlrState::default();
        s.target_object = &mut target as *mut _ as *mut u8;
        s.set_target_value(-5.25);
        assert_eq!(target.field_0x24.to_bits(), 0xc0a8_0000);
        assert_eq!(std::mem::offset_of!(NipsysemitterdeclinationvarctlrStateTarget, field_0x24), 0x24);
    }
    #[test]
    fn nipsysemitterplanaranglectlrstate_indirect_set() {
        let mut target = NipsysemitterplanaranglectlrStateTarget::default();
        let mut s = NipsysemitterplanaranglectlrState::default();
        s.target_object = &mut target as *mut _ as *mut u8;
        s.set_target_value(-5.25);
        assert_eq!(target.field_0x28.to_bits(), 0xc0a8_0000);
        assert_eq!(std::mem::offset_of!(NipsysemitterplanaranglectlrStateTarget, field_0x28), 0x28);
    }
}
