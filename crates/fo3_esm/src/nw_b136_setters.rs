//! 検証付きセッタと値変換（B136 下書き）。
//! 条件の境界と代入順序はトレースどおりに保つ。

/// パーセント検証付きセッタ: 100 以下なら代入して true。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PercentHolder {
    pub percent_48: u8,
}

impl PercentHolder {
    pub fn set_percent(&mut self, value: u8) -> bool {
        if value <= 100 {
            self.percent_48 = value;
            return true;
        }
        false
    }
}

/// 上限付きバイトセッタ: 0x5a 超、または保持上限超なら 0 を返し、
/// そうでなければ代入して 1 を返す。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CappedByte {
    pub field_49: u8,
    pub field_4a: u8,
}

impl CappedByte {
    pub fn set_capped(&mut self, arg: u8) -> u8 {
        if arg > 0x5a || arg > self.field_4a {
            return 0;
        }
        self.field_49 = arg;
        1
    }
}

/// レベル検証付きセッタ: 90 超、または最小値未満なら false。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LevelHolder {
    pub value: u8,
    pub min_value: u8,
}

impl LevelHolder {
    pub fn set_level(&mut self, new_value: u8) -> bool {
        if new_value > 90 || new_value < self.min_value {
            return false;
        }
        self.value = new_value;
        true
    }
}

/// 0..=512 の検証付き float セッタ。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RangeFloat {
    pub field_54: f32,
}

impl RangeFloat {
    pub fn set_ranged_512(&mut self, val: f32) -> bool {
        if val >= 0.0 && val <= 512.0 {
            self.field_54 = val;
            return true;
        }
        false
    }
}

/// 0..=1 の検証付き float セッタ（フィールド 58）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UnitFloat {
    pub field_58: f32,
}

impl UnitFloat {
    pub fn set_unit(&mut self, val: f32) -> bool {
        if val >= 0.0 && val <= 1.0 {
            self.field_58 = val;
            return true;
        }
        false
    }
}

/// 0..=1 の検証付き float セッタ（フィールド 5c）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UnitFloatAlt {
    pub field_5c: f32,
}

impl UnitFloatAlt {
    pub fn set_unit(&mut self, val: f32) -> bool {
        if val >= 0.0 && val <= 1.0 {
            self.field_5c = val;
            return true;
        }
        false
    }
}

/// (0, 100] の検証付き float セッタ。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HundredFloat {
    pub field_60: f32,
}

impl HundredFloat {
    pub fn set_hundred(&mut self, val: f32) -> bool {
        if val > 0.0 && val <= 100.0 {
            self.field_60 = val;
            return true;
        }
        false
    }
}

/// テキスト取得: null なら空文字列を返す。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextHolder {
    pub text: Option<String>,
}

impl TextHolder {
    pub fn text_or_empty(&self) -> &str {
        match &self.text {
            Some(t) => t,
            None => "",
        }
    }
}

/// 位置のコピーとカウント増加。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PositionCopy {
    pub position: [f32; 3],
    pub count: i32,
}

impl PositionCopy {
    pub fn set_position(&mut self, value: &[f32; 3]) {
        self.position = *value;
        self.count += 1;
    }
}

/// 範囲の3値を相手からコピーする。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BoundsTriple {
    pub first: f32,
    pub second: f32,
    pub third: f32,
}

impl BoundsTriple {
    pub fn copy_bounds_from(&mut self, other: &BoundsTriple) {
        self.first = other.first;
        self.second = other.second;
        self.third = other.third;
    }
}

/// 符号付き 16bit フィールド3つを float 出力へ変換する
/// （正典フィールドは short で、変換は符号拡張）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ShortTriple {
    pub field_24: i16,
    pub field_26: i16,
    pub field_28: i16,
}

impl ShortTriple {
    pub fn write_floats(&self, out: &mut [f32; 3]) {
        out[0] = self.field_24 as f32;
        out[1] = self.field_26 as f32;
        out[2] = self.field_28 as f32;
    }
    /// Vec3 相当を値で返す版。
    pub fn to_vec3(&self) -> [f32; 3] {
        [
            self.field_24 as f32,
            self.field_26 as f32,
            self.field_28 as f32,
        ]
    }
}

/// 別名フィールド群（2A, 2C, 2E）から Vec3 相当を返す。
/// 正典フィールドは符号付き short で、変換は符号拡張。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ShortTripleAlt {
    pub field_2a: i16,
    pub field_2c: i16,
    pub field_2e: i16,
}

impl ShortTripleAlt {
    pub fn to_vec3(&self) -> [f32; 3] {
        [
            self.field_2a as f32,
            self.field_2c as f32,
            self.field_2e as f32,
        ]
    }
}

/// float を int 化して代入するセッタ。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TruncFloat {
    pub field_80: i32,
}

impl TruncFloat {
    pub fn set_truncated(&mut self, val: f32) {
        self.field_80 = val as i32;
    }
}

/// フラグ 0x20 があれば level + 25（上限 31）、なければ -1。
pub fn level_with_bonus(flags: u32, level: i32) -> i32 {
    let mut result = -1;
    if flags & 0x20 != 0 {
        result = level + 25;
        if result >= 32 {
            result = 31;
        }
    }
    result
}

/// フラグ 0x20 があれば保持値を、なければ null を返す。
pub fn flagged_value<T>(flags: u32, value: Option<T>) -> Option<T> {
    if flags & 0x20 != 0 {
        return value;
    }
    None
}

/// 親アクセサ: 保持している親をそのまま返す。
pub fn parent_of<T>(parent: Option<T>) -> Option<T> {
    parent
}

/// 色の設定: 代入してリビジョンを増やす。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AmbientColor {
    pub ambient: [f32; 4],
    pub revision: i32,
}

impl AmbientColor {
    pub fn set_ambient(&mut self, color: [f32; 4]) {
        self.ambient = color;
        self.revision += 1;
    }
}

/// 等価でないことを返す（等価判定はシーム値）。
pub fn not_equal(eq: bool) -> bool {
    !eq
}

/// グローバルスロットの保持オブジェクトに対する delete の副作用シーム。
/// 正典のデストラクタは、名前が空文字列センチネルでなければ
/// （名前ポインタ − 8 バイト位置の）参照数をデクリメントし、
/// 続いてヒープ解放を行う。
pub struct SlotDeleteSeams<'a> {
    /// 参照数デクリメント（名前がセンチネルでない場合のみ呼ばれる）。
    pub decrement_refcount: &'a mut dyn FnMut(),
    /// ヒープ解放（保持オブジェクトがある場合に必ず呼ばれる）。
    pub free_heap: &'a mut dyn FnMut(),
}

/// グローバルスロットを 0 にする。正典はスロット零化の前に
/// 保持オブジェクトを delete する: 参照数デクリメント（条件付き）→
/// ヒープ解放 → スロット零化の順。保持オブジェクトが無ければ
/// delete は無操作で、零化だけが行われる。
/// `slot` の `Some(is_empty_sentinel)` が保持オブジェクトを表し、
/// 真値は名前が空文字列センチネルであることを示す。
pub fn clear_global_slot(slot: &mut Option<bool>, seams: &mut SlotDeleteSeams) {
    if let Some(is_empty_sentinel) = slot.take() {
        if !is_empty_sentinel {
            (seams.decrement_refcount)();
        }
        (seams.free_heap)();
    }
    *slot = None;
}
