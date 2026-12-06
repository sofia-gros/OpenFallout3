//! アクセサ・単純ストア系の下書き (台帳 G351 の各行トレースに一致する計算順序で記述)。

/// 4 成分の整数ベクトル。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Quad16 {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub w: i32,
}

/// 4 成分の浮動小数ベクトル。
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Vec4f {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

/// オフセット付きフィールドを持つオブジェクトのモデル。
#[derive(Clone, Copy, Default)]
pub struct OffsetObj {
    pub at_60: i32,
    pub at_64: i32,
    pub at_68: i32,
    pub at_6c: i32,
    pub at_70: Vec4f,
    pub at_80: usize,
    pub at_90: f32,
    pub at_94: f32,
    pub at_9c: i32,
    pub field_0c: i32,
    pub value_f: f32,
    pub stats: [i32; 4],
    pub vec80: [i32; 4],
    pub value_vec: Vec4f,
}

// 行7 (HELD): this + 128 を返す。
pub fn va_0078bd80() -> usize { 128 }
// 行109 (HELD): this + 96 を返す。
pub fn va_00a66f40() -> usize { 96 }
// 行110 (HELD): this + 112 を返す。
pub fn va_00a66f50() -> usize { 112 }
// 行121 (HELD): this + 96 を返す。
pub fn va_00a6b1b0() -> usize { 96 }
// 行122 (HELD): self + 0x70 を返す (fastcall、 第2引数は不使用)。
pub fn va_00a6b1c0(self_base: usize) -> usize { self_base + 0x70 }
// 行123 (HELD): this + 0x90 を返す。
pub fn va_00a6b1e0() -> usize { 0x90 }
// 行231 (HELD): this+0x80 のポインタフィールドをそのまま返す。
pub fn va_00ad3d70(o: &OffsetObj) -> usize { o.at_80 }
// 行113 (HELD): m_0c = 0。
pub fn va_00a68e20(o: &mut OffsetObj) { o.field_0c = 0; }
// 行116 (HELD): m_90 を返す。
pub fn va_00a6ab90(o: &OffsetObj) -> f32 { o.at_90 }
// 行117 (HELD): m_94 を返す。
pub fn va_00a6aba0(o: &OffsetObj) -> f32 { o.at_94 }
// 行118 (HELD): value フィールドを返す。
pub fn va_00a6abb0(o: &OffsetObj) -> f32 { o.value_f }
// 行119 (HELD): m_9c を返す。
pub fn va_00a6abc0(o: &OffsetObj) -> i32 { o.at_9c }
// 行524: value フィールドを返す。
pub fn va_00df8920(o: &OffsetObj) -> f32 { o.value_f }

// 行114: Quad16 を m_60..m_6c から組み立てて返す。
pub fn get_quad16(o: &OffsetObj) -> Quad16 {
    Quad16 { x: o.at_60, y: o.at_64, z: o.at_68, w: o.at_6c }
}

// 行115: 統計 4 ワードを順に出力へコピーする。
pub fn copy_stats_to(o: &OffsetObj, out: &mut [i32]) {
    out[0] = o.stats[0];
    out[1] = o.stats[1];
    out[2] = o.stats[2];
    out[3] = o.stats[3];
}

// 行120: vec80 を出力へ。後半 2 ワードは 64 ビット塊として読み直してから分割する。
pub fn copy_vec4_to_buffer(o: &OffsetObj, out: &mut [i32]) {
    out[0] = o.vec80[0];
    out[1] = o.vec80[1];
    let tail: i64 = ((o.vec80[3] as i64) << 32) | (o.vec80[2] as u32 as i64);
    let t: [i32; 2] = [tail as i32, (tail >> 32) as i32];
    out[2] = t[0];
    out[3] = t[1];
}

// 行124: 保持ベクトルを値で返す。
pub fn get_value(o: &OffsetObj) -> Vec4f { o.value_vec }
// 行125: オフセット 0x70 のベクトルを値で返す。
pub fn get_vec4_at70(o: &OffsetObj) -> Vec4f { o.at_70 }

/// float フィールド 04 を持つ対象。
#[derive(Default)]
pub struct Target04 { pub unk00: f32, pub field04: f32 }
/// 2 つの float フィールドを持つ対象。
#[derive(Default)]
pub struct TargetPairF { pub unk00: f32, pub unk04: f32 }

// 行126 (HELD) / 行486: target->field04 = value。
pub fn va_00a77a30(value: f32, t: &mut Target04) { t.field04 = value; }
pub fn va_00def530(value: f32, t: &mut Target04) { t.field04 = value; }
// 行127 / 行487: t->unk00 = a; t->unk04 = b。
pub fn va_00a77a40(a: f32, b: f32, t: &mut TargetPairF) { t.unk00 = a; t.unk04 = b; }
pub fn va_00def540(a: f32, b: f32, t: &mut TargetPairF) { t.unk00 = a; t.unk04 = b; }
// 行128 / 行488: 4 成分を順に格納する。
pub fn set_vec4(x: f32, y: f32, z: f32, w: f32, v: &mut Vec4f) {
    v.x = x; v.y = y; v.z = z; v.w = w;
}
pub fn set_vec4_b(x: f32, y: f32, z: f32, w: f32, v: &mut Vec4f) { set_vec4(x, y, z, w, v) }

// 行495: *target = value。
pub fn va_00df30a0(target: &mut i32, value: i32) { *target = value; }
/// int フィールド 00 を持つ対象。
#[derive(Default)]
pub struct Target00 { pub unk00: i32 }
// 行496 / 行497: target->unk00 = value。
pub fn va_00df30b0(t: &mut Target00, v: i32) { t.unk00 = v; }
pub fn va_00df30c0(t: &mut Target00, v: i32) { t.unk00 = v; }

/// 汎用ペア。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Pair2 { pub a: i32, pub b: i32 }
// 行498: dst[index] = *src。
pub fn copy_pair_at_index(dst: &mut [Pair2], index: usize, src: &Pair2) { dst[index] = *src; }
// 行501: dst[index] = *src (__stdcall 版)。
pub fn copy_pair_to_index(dst: &mut [Pair2], index: usize, src: &Pair2) { dst[index] = *src; }
// 行499: dst[index] = *src (128 ビット塊)。
pub fn va_00df30f0(dst: &mut [[f32; 4]], index: usize, src: &[f32; 4]) { dst[index] = *src; }

// 行500: コンストラクタ。配列長を 0 にする。
#[derive(Default)]
pub struct ArrayObj { pub array_length: i32 }
pub fn va_00df3110_ctor() -> ArrayObj { ArrayObj { array_length: 0 } }

// 行493: グローバルな 128 ビット定数を返す (定数値はシーム引数)。
pub fn va_00df2740(global: [f32; 4]) -> [f32; 4] { global }

// 行413: 2 つのベクトルをゼロ化するコンストラクタ。
#[derive(Default)]
pub struct Obj1210 { pub vec60: Vec4f, pub vec70: Vec4f }
pub fn va_00de1210_ctor() -> Obj1210 {
    let mut o = Obj1210::default();
    o.vec60 = Vec4f::default();
    o.vec70 = Vec4f::default();
    o
}
// 行414: extra を 4 成分ゼロ化するコンストラクタ。
#[derive(Default)]
pub struct Obj1fc0 { pub extra: Vec4f }
pub fn va_00de1fc0_ctor() -> Obj1fc0 { Obj1fc0 { extra: Vec4f::default() } }

// 行418: 値 2 つとベクトル 2 つをゼロ化するコンストラクタ。
#[derive(Default)]
pub struct Obj5450 { pub value_a: f32, pub item_count: u32, pub value_b: f32, pub vec_a: Vec4f, pub vec_b: Vec4f }
pub fn va_00de5450_ctor() -> Obj5450 {
    let mut o = Obj5450::default();
    o.value_a = 0.0; o.item_count = 0; o.value_b = 0.0;
    o.vec_a = Vec4f::default(); o.vec_b = Vec4f::default();
    o
}

// 行417: 大きなコンストラクタ。トレース順に格納する (ブロックゼロ化→成分上書きの順序を含む)。
pub struct Obj4a80 {
    pub field06: u8, pub field50: i32, pub field08: i32,
    pub block10: [f32; 4], pub block20: [f32; 4], pub block30: [f32; 4], pub block40: [f32; 4],
    pub vtable: usize, pub at_90: f32, pub at_9c: i32, pub at_94: f32,
    pub block60: [f32; 4], pub at_98: f32, pub block80: [f32; 4], pub block70: [f32; 4],
}
pub fn va_00de4a80_ctor(vtable_seam: usize) -> Obj4a80 {
    let zero = 0i32;
    let mut o = Obj4a80 { field06: 0, field50: 0, field08: 0, block10: [0.0; 4], block20: [0.0; 4], block30: [0.0; 4], block40: [0.0; 4], vtable: 0, at_90: 0.0, at_9c: 0, at_94: 0.0, block60: [0.0; 4], at_98: 0.0, block80: [0.0; 4], block70: [0.0; 4] };
    o.field06 = 1;
    o.field50 = 5;
    o.field08 = zero;
    o.block10 = [0.0; 4];
    o.block20 = [0.0; 4];
    o.block30 = [0.0; 4];
    o.block10[0] = 1.0; // m_10
    o.block20[1] = 1.0; // m_24
    o.block30[2] = 1.0; // m_38
    o.block40 = [0.0; 4];
    o.vtable = vtable_seam;
    o.at_90 = 0.0;
    o.at_9c = zero;
    o.at_94 = 0.0;
    o.block60 = [0.0; 4];
    o.at_98 = 0.0;
    o.block80 = [0.0; 4];
    o.block70 = [0.0; 4];
    o
}

// 行485: プーリー拘束データのコンストラクタ。
pub struct ObjEfd0 {
    pub vtable: usize, pub translation_type: i32, pub pulley_type: i32,
    pub rope_length: f32, pub leverage: f32,
    pub translation_a: Vec4f, pub translation_b: Vec4f, pub fixed_pivot_a: Vec4f, pub fixed_pivot_b: Vec4f,
}
pub fn va_00deefd0_ctor(vtable_seam: usize) -> ObjEfd0 {
    let mut o = ObjEfd0 { vtable: 0, translation_type: 0, pulley_type: 0, rope_length: 0.0, leverage: 0.0, translation_a: Vec4f::default(), translation_b: Vec4f::default(), fixed_pivot_a: Vec4f::default(), fixed_pivot_b: Vec4f::default() };
    o.vtable = vtable_seam;
    o.translation_type = 3;
    o.pulley_type = 0x14;
    o.rope_length = 0.0;
    o.leverage = 1.0;
    o.translation_a = Vec4f::default();
    o.translation_b = Vec4f::default();
    o.fixed_pivot_a = Vec4f::default();
    o.fixed_pivot_b = Vec4f::default();
    o
}

// 行616: 基底コンストラクタ (シーム) の後に揮発フィールド 3 つを順に格納する。
pub struct ObjC850 { pub at_160: i32, pub at_164: i32, pub at_168: i32 }
pub fn va_00dfc850_ctor(value: i32, base_ctor: &mut dyn FnMut(i32)) -> ObjC850 {
    base_ctor(value);
    let mut o = ObjC850 { at_160: 0, at_164: 0, at_168: 0 };
    o.at_160 = 0;
    o.at_164 = 0;
    o.at_168 = 0x8000_0000u32 as i32;
    o
}

// 行515: *out = (m10->m14 > 0) を書き、out を返す。
pub struct Obj7210 { pub inner14: i32 }
pub fn va_00df7210(o: &Obj7210, out: &mut i8) -> usize {
    *out = (o.inner14 > 0) as i8;
    0 // out ポインタ自体はモデルでは識別子 0 で表す
}
