//! 構築時の初期値代入と一括リセット（B136 下書き）。
//! 代入の順序と定数はトレースどおりに保つ。

/// サウンド要素の初期値: 0, 15, 0 の順。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SoundEntry {
    pub field_00: i32,
    pub field_04: i32,
    pub field_08: i32,
}

impl SoundEntry {
    pub fn new() -> Self {
        SoundEntry { field_00: 0, field_04: 15, field_08: 0 }
    }
}

/// 草オブジェクト一覧の初期値: flag は引数、value は 0。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GrassObjectList {
    pub flag: u8,
    pub value: i32,
}

impl GrassObjectList {
    pub fn new(flag: u8) -> Self {
        GrassObjectList { flag, value: 0 }
    }
}

/// volatile な3つの int を 0 にする。代入順序は 0c, 10, 08。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VolatileTriple {
    pub value_0c: i32,
    pub value_10: i32,
    pub value_08: i32,
}

impl VolatileTriple {
    pub fn new() -> Self {
        let mut v = VolatileTriple::default();
        v.value_0c = 0;
        v.value_10 = 0;
        v.value_08 = 0;
        v
    }
}

/// コピー構築: 基底をコピーした後、仮想関数シームの結果が非 null で
/// 現在値と異なるときだけ差し替える。
pub fn copy_with_override<T: Copy + PartialEq>(
    current: &mut T,
    seam_result: Option<T>,
) {
    if let Some(p) = seam_result {
        if p != *current {
            *current = p;
        }
    }
}

/// フォーム種別だけを持つ初期化群。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FormTypeInit {
    pub form_type: u8,
    pub field_38: i32,
}

impl FormTypeInit {
    /// 種別 0x52。
    pub fn debris_form() -> Self {
        let mut f = FormTypeInit::default();
        f.form_type = 0x52;
        f
    }
    /// 種別 0x21。
    pub fn task_form() -> Self {
        let mut f = FormTypeInit::default();
        f.form_type = 0x21;
        f
    }
    /// 種別 0x4D、追加フィールド 0。
    pub fn anm_form() -> Self {
        FormTypeInit { form_type: 0x4d, field_38: 0 }
    }
    /// 種別 0x20。
    pub fn stat_form() -> Self {
        let mut f = FormTypeInit::default();
        f.form_type = 0x20;
        f
    }
}

/// 種別 0x22、真偽フィールド false、追加フィールド 0 の順に代入する。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WaterFormInit {
    pub field_68: bool,
    pub type_id: u8,
    pub field_64: i32,
}

impl WaterFormInit {
    pub fn new() -> Self {
        let mut f = WaterFormInit::default();
        f.field_68 = false;
        f.type_id = 0x22;
        f.field_64 = 0;
        f
    }
}

/// 鎧フォーム: 種別 0x18、鎧データ 0、詠唱種別 3。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ArmorFormInit {
    pub form_type: u8,
    pub armor_data: i32,
    pub casting_type: i32,
}

impl ArmorFormInit {
    pub fn new() -> Self {
        ArmorFormInit { form_type: 0x18, armor_data: 0, casting_type: 3 }
    }
}

/// 衣服フォーム: 種別 0x1a、詠唱種別 3。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ClothingFormInit {
    pub form_type: u8,
    pub casting_type: i32,
}

impl ClothingFormInit {
    pub fn new() -> Self {
        ClothingFormInit { form_type: 0x1a, casting_type: 3 }
    }
}

/// 種別 0x1b、有効フラグ false、2つのフィールド 0。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LeveledFormInit {
    pub form_type: u8,
    pub enabled: bool,
    pub field_8c: i32,
    pub field_90: i32,
}

impl LeveledFormInit {
    pub fn new() -> Self {
        LeveledFormInit { form_type: 0x1b, enabled: false, field_8c: 0, field_90: 0 }
    }
}

/// 種別 0x61 と 6つのゼロフィールド。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BigFormInit {
    pub form_type: u8,
    pub field_18: i32,
    pub field_1c: i32,
    pub field_20: i32,
    pub field_24: i32,
    pub field_28: i32,
    pub field_2c: i32,
}

impl BigFormInit {
    pub fn new() -> Self {
        let mut f = BigFormInit::default();
        f.form_type = 0x61;
        f
    }
}

/// 6フィールドの初期化。代入順序は 00, 04, 0C, 10(-1), 14, 08。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SixFieldInit {
    pub field_00: i32,
    pub field_04: i32,
    pub field_0c: i32,
    pub field_10: i32,
    pub field_14: i32,
    pub field_08: i32,
}

impl SixFieldInit {
    pub fn new() -> Self {
        let mut s = SixFieldInit::default();
        s.field_00 = 0;
        s.field_04 = 0;
        s.field_0c = 0;
        s.field_10 = -1;
        s.field_14 = 0;
        s.field_08 = 0;
        s
    }
}

/// 2値と真偽フラグの初期化: 0, 0, false。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PairInit {
    pub first: i32,
    pub second: i32,
    pub active: bool,
}

impl PairInit {
    pub fn new() -> Self {
        PairInit { first: 0, second: 0, active: false }
    }
    /// 3フィールドをそのままコピーする。
    pub fn copied_from(other: &PairInit) -> Self {
        PairInit { first: other.first, second: other.second, active: other.active }
    }
}

/// 引数を無視して4フィールドを 0 にする構築。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ZeroFourInit {
    pub field_00: i32,
    pub field_04: i32,
    pub field_08: i32,
    pub field_0c: i32,
}

impl ZeroFourInit {
    pub fn new(_unused: u32) -> Self {
        ZeroFourInit::default()
    }
}

/// 基底フィールドに 0x32、2フィールドに 0 を代入する構築。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BaseValueInit {
    pub base_field_04: i32,
    pub field_a8: i32,
    pub field_ac: i32,
}

impl BaseValueInit {
    pub fn new() -> Self {
        BaseValueInit { base_field_04: 0x32, field_a8: 0, field_ac: 0 }
    }
}

