//! B135: フォーム系コンストラクタ初期化と単純コピー/比較群。
//! テーブル実体アドレス等の同定できない定数はシーム定数として分離する。

/// 00551230 Eyes の初期化結果。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct EyesInit {
    pub form_type: u32,
    pub eye_flags: u32,
}

/// 00551230: type = 0x0b、eyeFlags = 0。
pub fn eyes_init() -> EyesInit {
    EyesInit { form_type: 0x0b, eye_flags: 0 }
}

/// 00552630 TESHair の初期化結果。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct HairInit {
    pub form_type: u32,
    pub unk48: u32,
}

/// 00552630: type = 10、unk48 = 0。
pub fn hair_init() -> HairInit {
    HairInit { form_type: 10, unk48: 0 }
}

/// 005476b0 Perk の初期化結果。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct PerkInit {
    pub form_type: u32,
    pub trait_: u32,
    pub min_level: u32,
    pub ranks: u32,
    pub playable: u32,
    pub hidden: u32,
}

/// 005476b0: type=0x56, trait=0, minLevel=0, ranks=1, playable=1, hidden=0。
pub fn perk_init() -> PerkInit {
    PerkInit { form_type: 0x56, trait_: 0, min_level: 0, ranks: 1, playable: 1, hidden: 0 }
}

/// 00546b50: BGSPerk 系の初期値設定。戻りは false 固定。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct PerkFields546b50 {
    pub trait_: u32,
    pub min_level: u32,
    pub num_ranks: u32,
    pub is_playable: u32,
    pub is_hidden: u32,
}

/// 00546b50: trait=0, minLevel=0, numRanks=1, isPlayable=1, isHidden=0 を書き、false を返す。
pub fn perk_fields_546b50() -> (PerkFields546b50, bool) {
    let f = PerkFields546b50 { trait_: 0, min_level: 0, num_ranks: 1, is_playable: 1, is_hidden: 0 };
    (f, false)
}

/// 00547be0 の初期値群。
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Values547be0 {
    pub values: [f32; 13],
    pub unk34: u32,
    pub unk38: u32,
}

/// 00547be0: values に 13 個の定数を順に書き、unk34=10000、unk38=30000。
pub fn values_547be0_init() -> Values547be0 {
    let mut values = [0.0f32; 13];
    values[0] = 0.9;
    values[1] = 0.8;
    values[2] = 0.4;
    values[3] = 0.2;
    values[4] = 0.1;
    values[5] = 0.3;
    values[6] = 0.0;
    values[7] = 50.0;
    values[8] = 50.0;
    values[9] = 25.0;
    values[10] = 25.0;
    values[11] = 50.0;
    values[12] = 50.0;
    Values547be0 { values, unk34: 10000, unk38: 30000 }
}

/// 00544cb0 の初期化結果。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Form544cb0 {
    pub type_id: u32,
}

/// 00544cb0: typeID = 0x30。
pub fn form_544cb0_init() -> Form544cb0 {
    Form544cb0 { type_id: 0x30 }
}

/// 0054a210 の初期化結果。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Form54a210 {
    pub state: bool,
    pub form_type: u32,
}

/// 0054a210: state = false、type = 0x5d。
pub fn form_54a210_init() -> Form54a210 {
    Form54a210 { state: false, form_type: 0x5d }
}

/// 00540020 State540 のゼロ初期化。代入順はトレース通り（全て 0 / false）。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct State540 {
    pub w: [u32; 0x4c / 4 + 1],
    pub flag_a0: bool,
}

/// 00540020: 指定オフセット群を順に 0 にし、unkA0=false、this を返す相当。
pub fn state540_init() -> State540 {
    let mut s = State540::default();
    for off in [
        0x20usize, 0x18, 0x1c, 0x24, 0x28, 0x2c, 0x30, 0x34, 0x38, 0x3c, 0x40, 0x44, 0x48, 0x00,
        0x04, 0x08, 0x10, 0x14,
    ] {
        s.w[off / 4] = 0;
    }
    s.flag_a0 = false;
    s
}

/// 00541650 の初期値群（sound 系パラメータ）。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct SoundParams541650 {
    pub unk44: u32,
    pub unk45: u8,
    pub unk46: u8,
    pub unk47: u8,
    pub unk48: u32,
    pub unk4c: u32,
    pub unk4e: u16,
    pub unk50: u16,
    pub unk52: u16,
    pub unk54: u16,
    pub unk56: u16,
    pub unk58: u16,
    pub unk5a: u16,
    pub unk5c: u16,
    pub unk60: u32,
    pub unk64: u32,
}

/// 00541650: 0 群を書いた後、unk50=100, unk52=50, unk54=20, unk56=5, unk5A=80, unk5C=128。
pub fn sound_params_541650_init() -> SoundParams541650 {
    let mut p = SoundParams541650::default();
    p.unk48 = 0;
    p.unk45 = 0;
    p.unk44 = 0;
    p.unk46 = 0;
    p.unk4c = 0;
    p.unk47 = 0;
    p.unk4e = 0;
    p.unk50 = 100;
    p.unk52 = 50;
    p.unk54 = 20;
    p.unk56 = 5;
    p.unk58 = 0;
    p.unk5a = 80;
    p.unk60 = 0;
    p.unk64 = 0;
    p.unk5c = 128;
    p
}

/// 00541df0 の初期値群。first/second は同定できないグローバル値のシーム。
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Params541df0 {
    pub unk00: f32,
    pub unk06: u8,
    pub unk07: u8,
    pub unk08: u8,
    pub unk09: u8,
    pub unk0a: u8,
    pub unk0c: u32,
    pub unk10: u32,
    pub unk14: f32,
    pub unk18: f32,
    pub unk1c: u32,
    pub unk20: u32,
    pub unk24: u32,
    pub unk28: f32,
    pub unk44: u32,
    pub unk48: u32,
    pub unk4c: u32,
    pub unk4d: u8,
    pub unk50: f32,
    pub first: usize,
    pub second: usize,
}

/// 00541df0: 定数群をトレース順に書く。first/second は同一グローバル（シーム値）。
pub fn params_541df0_init(global_seam: usize) -> Params541df0 {
    let mut p = Params541df0 {
        unk00: 0.0,
        unk06: 0,
        unk07: 0,
        unk08: 0,
        unk09: 0,
        unk0a: 0,
        unk0c: 0,
        unk10: 0,
        unk14: 0.0,
        unk18: 0.0,
        unk1c: 0,
        unk20: 0,
        unk24: 0,
        unk28: 0.0,
        unk44: 0,
        unk48: 0,
        unk4c: 0,
        unk4d: 0,
        unk50: 0.0,
        first: 0,
        second: 0,
    };
    p.unk00 = 1.0;
    p.unk06 = 5;
    p.unk14 = 0.0;
    p.unk07 = 0xff;
    p.unk08 = 100;
    p.unk09 = 0;
    p.unk0a = 0;
    p.unk0c = 0;
    p.unk18 = 1.0;
    p.unk10 = 0;
    p.unk50 = 1.0;
    p.unk1c = 0;
    p.unk28 = 1.0;
    p.unk20 = 0;
    p.unk24 = 0;
    p.first = global_seam;
    p.second = global_seam;
    p.unk44 = 0;
    p.unk48 = 0;
    p.unk4c = 0;
    p.unk4d = 0;
    p
}

/// 00544c00 HeadPart の初期化結果。テーブルはシーム定数（実体は未同定）。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct HeadPartInit {
    pub form_table: usize,
    pub name_table: usize,
    pub model_table: usize,
    pub unk48: u32,
    pub unk4c: u32,
    pub form_type: u32,
    pub flags: u32,
}

/// 00544c00: テーブル 3 本（シーム）を設定し、unk48=unk4C=0、type=9、flags=0。
pub fn headpart_init(form_table: usize, name_table: usize, model_table: usize) -> HeadPartInit {
    HeadPartInit { form_table, name_table, model_table, unk48: 0, unk4c: 0, form_type: 9, flags: 0 }
}

/// 005450a0: 4 フィールドを 0 にする。
pub fn routine_5450a0_zero(v: &mut [u32; 4]) {
    v[0] = 0;
    v[1] = 0;
    v[2] = 0;
    v[3] = 0;
}

/// 005512e0: 3 フィールドを 0 にする。
pub fn routine_5512e0_zero(v: &mut [u32; 3]) {
    v[0] = 0;
    v[1] = 0;
    v[2] = 0;
}

/// 005526f0 のリセット結果。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Reset5526f0 {
    pub unk38: u8,
    pub unk39: u8,
    pub unk3a: u16,
    pub unk3c: u16,
    pub unk3e: u16,
    pub unk44: u32,
    pub unk48: u32,
}

/// 005526f0: unk38=7、他は 0。
pub fn reset_5526f0() -> Reset5526f0 {
    Reset5526f0 { unk38: 7, unk39: 0, unk3a: 0, unk3c: 0, unk3e: 0, unk44: 0, unk48: 0 }
}

/// 00545f80: value04 と value05 を other からコピーする。
pub fn copy_pair_545f80(dst: &mut (u8, u8), other: (u8, u8)) {
    dst.0 = other.0;
    dst.1 = other.1;
}

/// 00545fa0: first か second が違えば true（相違判定）。
pub fn pair_differs_545fa0(first: u32, second: u32, other: (u32, u32)) -> bool {
    if first != other.0 {
        return true;
    }
    if second != other.1 {
        return true;
    }
    false
}

/// 005439a0: 二値データの相違判定。other が二値型でなければ true。
pub fn two_value_differs(value1: f32, value2: f32, other: Option<(f32, f32)>) -> bool {
    let data = match other {
        None => return true,
        Some(d) => d,
    };
    if value1 != data.0 {
        return true;
    }
    if value2 != data.1 {
        return true;
    }
    false
}

/// 00546320: パークエントリの相違判定。型変換できなければ true、
/// type/level は引数 entry 側、unk08 は変換後の other と比較する原典の形を保つ。
pub fn perk_entry_differs(
    self_type: u32,
    self_level: u32,
    self_unk08: u32,
    entry_type: u32,
    entry_level: u32,
    other_unk08: Option<u32>,
) -> bool {
    let other = match other_unk08 {
        None => return true,
        Some(o) => o,
    };
    if self_type != entry_type {
        return true;
    }
    if self_level != entry_level {
        return true;
    }
    if self_unk08 != other {
        return true;
    }
    false
}