//! 一括リセットと既定値代入（B136 下書き）。
//! 代入の順序と定数はトレースどおりに保つ。

/// 3フィールドを 0 にするリセット。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ZeroFields54 {
    pub field_54: i32,
    pub field_58: i32,
    pub field_5c: i32,
}

impl ZeroFields54 {
    pub fn zero_fields(&mut self) {
        self.field_54 = 0;
        self.field_58 = 0;
        self.field_5c = 0;
    }
}

/// 2フィールドを 0 にするリセット。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ZeroFieldsA8 {
    pub field_a8: i32,
    pub field_ac: i32,
}

impl ZeroFieldsA8 {
    pub fn zero_fields(&mut self) {
        self.field_a8 = 0;
        self.field_ac = 0;
    }
}

/// 4フィールドを 0 にするリセット。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ZeroFields78 {
    pub field_78: i32,
    pub field_7c: i32,
    pub field_80: i32,
    pub field_84: i32,
}

impl ZeroFields78 {
    pub fn zero_fields(&mut self) {
        self.field_78 = 0;
        self.field_7c = 0;
        self.field_80 = 0;
        self.field_84 = 0;
    }
}

/// 尾部4フィールドを 0 にするリセット。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ZeroTail {
    pub value_74: i32,
    pub value_78: i32,
    pub value_7c: i32,
    pub value_80: i32,
}

impl ZeroTail {
    pub fn reset_tail(&mut self) {
        self.value_74 = 0;
        self.value_78 = 0;
        self.value_7c = 0;
        self.value_80 = 0;
    }
}

/// 6フィールドを 0 にするリセット。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ZeroFields18 {
    pub field_18: i32,
    pub field_1c: i32,
    pub field_20: i32,
    pub field_24: i32,
    pub field_28: i32,
    pub field_2c: i32,
}

impl ZeroFields18 {
    pub fn zero_fields(&mut self) {
        self.field_18 = 0;
        self.field_1c = 0;
        self.field_20 = 0;
        self.field_24 = 0;
        self.field_28 = 0;
        self.field_2c = 0;
    }
}

/// 混在型の広域リセット。代入順序と型はトレースどおり:
/// int 0、float 0 の組を順に代入し、最後のフィールドだけ 1。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WideReset {
    pub field_70: i32,
    pub field_74: f32,
    pub field_78: f32,
    pub field_80: i32,
    pub field_7c: f32,
    pub field_84: i32,
    pub field_98: f32,
    pub field_88: i32,
    pub field_9c: f32,
    pub field_90: i32,
    pub field_a0: f32,
    pub field_94: i32,
    pub field_8c: f32,
    pub field_a4: i32,
}

impl WideReset {
    pub fn reset_wide(&mut self) {
        let zero = 0.0f32;
        self.field_70 = 0;
        self.field_74 = zero;
        self.field_78 = zero;
        self.field_80 = 0;
        self.field_7c = zero;
        self.field_84 = 0;
        self.field_98 = zero;
        self.field_88 = 0;
        self.field_9c = zero;
        self.field_90 = 0;
        self.field_a0 = zero;
        self.field_94 = 0;
        self.field_8c = zero;
        self.field_a4 = 1;
    }
}

/// レベル系の既定値一括代入。順序と定数はトレースどおり。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LevelDefaults {
    pub value_54: f32,
    pub first_48: u8,
    pub flag_49: u8,
    pub value_58: f32,
    pub last_4a: u8,
    pub value_4c: i32,
    pub value_5c: f32,
    pub value_50: i32,
    pub flag_64: i32,
    pub value_60: f32,
}

impl LevelDefaults {
    pub fn apply_defaults(&mut self) {
        self.value_54 = 32.0;
        self.first_48 = 0x1e;
        self.flag_49 = 0;
        self.value_58 = 0.20000000298023224;
        self.last_4a = 0x5a;
        self.value_4c = 0;
        self.value_5c = 0.5;
        self.value_50 = 0;
        self.flag_64 = 0;
        self.value_60 = 10.0;
    }
}

/// パック値のリセット: 全体（u16）を 0 にしてから上位バイト
/// （bits 8..15）を 0xff にし、追加フィールドを 0 にする。
/// 結果は 0xff00（下位バイト 0、上位バイト 0xff）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PackedState {
    pub packed_all: u16,
    pub field_080: i32,
}

/// パック値リセットの保持側マーカー。
pub struct PackedReset;

impl PackedReset {
    pub fn new() -> Self {
        PackedReset
    }
    pub fn reset(&self, state: &mut PackedState) {
        state.packed_all = 0;
        state.packed_all |= 0xff00;
        state.field_080 = 0;
    }
}

impl Default for PackedReset {
    fn default() -> Self {
        Self::new()
    }
}

/// フラグ false と2つのゼロフィールドのリセット。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FlagReset {
    pub flag_094: bool,
    pub field_08c: i32,
    pub field_090: i32,
}

impl FlagReset {
    pub fn reset_flags(&mut self) {
        self.flag_094 = false;
        self.field_08c = 0;
        self.field_090 = 0;
    }
}
