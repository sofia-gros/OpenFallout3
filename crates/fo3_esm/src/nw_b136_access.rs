//! 小さなアクセサ・検証付きセッタ・モード変換（B136 下書き）。
//! 条件の評価順序と境界はトレースどおりに保つ。

/// 置換ポインタ: 非 null かつ現在値と異なるときだけ差し替えて true。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Replaceable {
    pub value: usize,
}

impl Replaceable {
    pub fn replace_if_different(&mut self, replacement: usize) -> bool {
        if replacement != 0 && replacement != self.value {
            self.value = replacement;
            return true;
        }
        false
    }
}

/// 両フィールドが 0 かどうかの反転を返す。
/// r = (field_0c == 0 && field_08 == 0) として !(r as u8) を返す。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PairZeroCheck {
    pub field_0c: i32,
    pub field_08: i32,
}

impl PairZeroCheck {
    pub fn any_nonzero(&self) -> bool {
        let r: u8 = if self.field_0c == 0 && self.field_08 == 0 { 1 } else { 0 };
        r == 0
    }
}

/// フィールドが 0 でないかを返すアクセサ。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NonzeroFlag {
    pub field_108: i32,
}

impl NonzeroFlag {
    pub fn is_nonzero(&self) -> bool {
        self.field_108 != 0
    }
}

/// マスクのセット／クリア: enable なら OR、でなければ AND NOT。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MaskFlags {
    pub field_48: i32,
}

impl MaskFlags {
    pub fn set_mask(&mut self, mask: i32, enable: bool) {
        if enable {
            self.field_48 |= mask;
        } else {
            self.field_48 &= !mask;
        }
    }
}

/// フラグ初期化: 両フィールドを 0 にしてから、48 側へ
/// 0xA4D を OR、0x9FFFFFFF で AND、0x10000000 を OR、
/// 0x7FFFFFFF で AND の順に適用する。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ActorFlagsInit {
    pub flags_48: u32,
    pub flags_4c: u32,
}

impl ActorFlagsInit {
    pub fn init_flags(&mut self) {
        self.flags_48 = 0;
        self.flags_4c = 0;
        self.flags_48 |= 0xa4d;
        self.flags_48 &= 0x9fff_ffff;
        self.flags_48 |= 0x1000_0000;
        self.flags_48 &= 0x7fff_ffff;
    }
}

/// モードビット (flags & 0xf0000) からコードへの変換。
pub fn mode_code(flags: u32) -> u32 {
    match flags & 0xf0000 {
        0x40000 => 0x3f,
        0x10000 => 0x3d,
        0x20000 => 0x3e,
        0x80000 => 0x40,
        _ => 0,
    }
}

/// 種別スイッチ: 0x5c..0x60 に対応する真偽フィールドを返し、
/// それ以外は false。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct KindFlags {
    pub b98: bool,
    pub b99: bool,
    pub b9a: bool,
    pub b9b: bool,
    pub b9c: bool,
}

impl KindFlags {
    pub fn flag_for_kind(&self, kind: i32) -> bool {
        match kind {
            0x5c => self.b98,
            0x5d => self.b99,
            0x5e => self.b9a,
            0x5f => self.b9b,
            0x60 => self.b9c,
            _ => false,
        }
    }
}

/// フラグとマスクの AND が非ゼロかを返す。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MaskTest {
    pub flag_18: u8,
}

impl MaskTest {
    pub fn test_mask(&self, mask: u8) -> bool {
        if self.flag_18 & mask != 0 {
            return true;
        }
        false
    }
}

/// 2つの真偽フィールドの OR を int で返す。
pub fn either_flag(flag_a: i32, flag_b: i32) -> i32 {
    ((flag_a != 0) || (flag_b != 0)) as i32
}

/// 添字が 0x20 未満で、ビットが立っているかを返す。
pub fn bit_is_set(bits: u32, index: u32) -> bool {
    let mut result = false;
    if index < 0x20 && (bits & (1u32 << index)) != 0 {
        result = true;
    }
    result
}

/// 値が 10 未満かを返す。
pub fn below_10(val: u32) -> bool {
    let mut result = false;
    if val < 10 {
        result = true;
    }
    result
}

/// 値が 10..=20 の範囲かを返す（符号なし減算の回り込み込み）。
pub fn range_10_to_20(value: u32) -> bool {
    let mut result = false;
    if value.wrapping_sub(10) <= 10 {
        result = true;
    }
    result
}

/// 度からラジアンへ: (float)(val * 0.01745329238474369)。
pub fn to_radians(val: f64) -> f32 {
    (val * 0.01745329238474369) as f32
}

/// 度からラジアンへ（別オーナーの同形行）。
pub fn to_radians_alt(val: f64) -> f32 {
    (val * 0.01745329238474369) as f32
}

