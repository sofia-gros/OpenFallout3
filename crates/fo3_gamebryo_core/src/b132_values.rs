//! B132 バンドル下書き: 値計算のみで完結する原典本体群（アドレス帯 0x00420000）。
//!
//! 各関数の計算トレース（条件評価順序・代入順序・定数）は原典本体と一致させる。
//! 同定できない大域値・vtable は名前付きシーム引数として分離する。

/// 3成分ベクトル（原典の各 Vec3 形構造体の共通表現）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3F {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

/// 原典アドレス 0x00422970: 成分ごとの加算で新しいベクトルを返す。
pub fn vec3_add(a: Vec3F, b: Vec3F) -> Vec3F {
    Vec3F { x: a.x + b.x, y: a.y + b.y, z: a.z + b.z }
}

/// 原典アドレス 0x004229a0: 成分ごとの減算で新しいベクトルを返す。
pub fn vec3_sub(a: Vec3F, b: Vec3F) -> Vec3F {
    Vec3F { x: a.x - b.x, y: a.y - b.y, z: a.z - b.z }
}

/// 原典アドレス 0x00432b40: 出力先へ scale 倍した成分を書き、出力先を返す。
pub fn vec3_scale_into(v: Vec3F, out: &mut Vec3F, scale: f32) {
    out.x = v.x * scale;
    out.y = v.y * scale;
    out.z = v.z * scale;
}

/// 原典アドレス 0x00432bd0: sqrt(y*y + x*x + z*z)（加算順序は原典どおり）。
pub fn vec3_length(v: Vec3F) -> f32 {
    (v.y * v.y + v.x * v.x + v.z * v.z).sqrt()
}

/// 単位換算定数（原典の倍精度リテラル、そのまま使用）。
pub const SCALE_6_999040126800537: f64 = 6.999040126800537;

/// 原典アドレス 0x00432ce0: 出力先へ定数倍（倍精度演算→単精度格納）した成分を書く。
pub fn vec3_scale_const_into(src: Vec3F, out: &mut Vec3F) {
    out.x = (src.x as f64 * SCALE_6_999040126800537) as f32;
    out.y = (src.y as f64 * SCALE_6_999040126800537) as f32;
    out.z = (src.z as f64 * SCALE_6_999040126800537) as f32;
}

/// 原典アドレス 0x00434400: 定数倍した新しいベクトルを返す。
pub fn vec3_scale_const(v: Vec3F) -> Vec3F {
    let mut out = Vec3F::default();
    vec3_scale_const_into(v, &mut out);
    out
}

/// 原典アドレス 0x00422a10: 大域既定値（シーム）で自分自身を上書きする代入。
pub fn assign_from_global_default(dst: &mut Vec3F, global_default: Vec3F) {
    *dst = global_default;
}

/// u32 3つ組（原典アドレス 0x00422a90 のコピー対象）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WordTriple {
    pub first: u32,
    pub second: u32,
    pub third: u32,
}

/// 原典アドレス 0x00422a90: source が null でなければ 3 フィールドを順にコピーする。
pub fn copy_word_triple(dst: &mut WordTriple, source: Option<&WordTriple>) {
    if let Some(source) = source {
        dst.first = source.first;
        dst.second = source.second;
        dst.third = source.third;
    }
}

/// 原典アドレス 0x00423800: 供給された位置をそのまま代入する。
pub fn assign_position(dst: &mut Vec3F, supplied: &Vec3F) {
    *dst = *supplied;
}

/// 原典アドレス 0x00423890: 7 ワード全てをバイトスワップする。
pub fn byteswap_seven_words(words: &mut [u32; 7]) {
    for w in words.iter_mut() {
        *w = w.swap_bytes();
    }
}

/// 原典アドレス 0x00424300: 2 つの大域フラグ（シーム）の論理和。
pub fn either_flag_set(first: bool, second: bool) -> bool {
    if first || second {
        return true;
    }
    false
}

/// 原典アドレス 0x004333c0: フラグワードの bit5 と bit11 が両方 0 なら 1、でなければ 0。
pub fn flags_bit5_bit11_clear(flags: u32) -> i32 {
    let mut first = flags;
    first >>= 5;
    let mut rest = flags;
    rest >>= 11;
    if (first as u8 & 1) == 0 && (rest as u8 & 1) == 0 {
        return 1;
    }
    0
}

/// 原典アドレス 0x0043be40: 値が 0xff000000 以上かどうか（真なら 1 相当の真値）。
pub fn value_at_least_ff000000(value: u32) -> bool {
    value >= 0xff00_0000
}

/// 原典アドレス 0x00432e10: 2 つのバイトフラグのどちらかが立っていれば 1。
pub fn either_byte_flag(a: u8, b: u8) -> i32 {
    if a != 0 || b != 0 {
        return 1;
    }
    0
}

/// 原典アドレス 0x0042b9f0: 書き込み先へ値をそのまま格納する。
pub fn store_value(value: i32, dst: &mut i32) {
    *dst = value;
}

/// 追加データ基底ノード（原典の vtable/type/next/value/tail レイアウト）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ExtraNode {
    pub vtable: u32,
    pub type_byte: u8,
    pub unk05: u8,
    pub unk06: u16,
    pub next: u32,
    pub value: u32,
    pub tail: u32,
}

/// 原典アドレス 0x00420250: type=0x38 の追加データ生成。
/// 代入順序は原典どおり type → next → vtable → value → tail。
pub fn extra_node_new_38(vtable: u32) -> ExtraNode {
    let mut n = ExtraNode::default();
    n.type_byte = 0x38;
    n.next = 0;
    n.vtable = vtable;
    n.value = 0;
    n.tail = 0;
    n
}

/// 原典アドレス 0x004202e0: type=0x52 の追加データ生成（代入順序は 0x00420250 と同一）。
pub fn extra_node_new_52(vtable: u32) -> ExtraNode {
    let mut n = ExtraNode::default();
    n.type_byte = 0x52;
    n.next = 0;
    n.vtable = vtable;
    n.value = 0;
    n.tail = 0;
    n
}

/// 原典アドレス 0x00420f40: type=0x3a の追加データ生成（代入順序は同一）。
pub fn extra_node_new_3a(vtable: u32) -> ExtraNode {
    let mut n = ExtraNode::default();
    n.type_byte = 0x3a;
    n.next = 0;
    n.vtable = vtable;
    n.value = 0;
    n.tail = 0;
    n
}

/// 原典アドレス 0x00424c80: 一意 ID の組み立て。
/// 2 つの原子加算（シーム）の戻り値と、現値の bit16..23 カテゴリから合成する。
/// 計算順序: low=(u16)inc1、category=(u8)(value>>16)、
/// result=(u64)(u32)inc2 + 0x300000000、result*=256、result+=category、
/// result*=65536、result+=low。
pub fn compose_unique_id(current: u64, inc_first: &mut dyn FnMut() -> i32, inc_second: &mut dyn FnMut() -> i32) -> u64 {
    let low = inc_first() as u16;
    let category = (current >> 16) as u8;
    let mut result = (inc_second() as u32) as u64 + 0x3_0000_0000u64;
    result *= 256;
    result += category as u64;
    result *= 65536;
    result += low as u64;
    result
}

/// 原典アドレス 0x0043c350: TLS フラグワード bit0 の設定/解除。
/// 旧値として「bit0 が立っていなかったか」を返し、flag が偽なら bit0 を立て、
/// 真なら bit0 を落とす。
pub fn tls_flag_toggle(flags: &mut i32, flag: bool) -> bool {
    let old = (!*flags) & 1 != 0;
    if !flag {
        *flags |= 1;
    } else {
        *flags &= !1;
    }
    old
}

/// 原典アドレス 0x00433050: グリッド中心から矩形（4096 単位固定小数）を求める。
/// grid_size は大域値のシーム。W(n) = (n << 12) を float 化したもの。
/// 代入順序は left → bottom → right → top。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IntRect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

pub fn grid_rect(center_x: i32, center_y: i32, grid_size: u32, pad: f32) -> IntRect {
    fn w(n: i32) -> f32 {
        (n << 12) as f32
    }
    let half = (grid_size >> 1) as i32;
    let cy = center_y;
    let cx = center_x;
    let low_x = cx - half;
    let low_y = center_y - half;
    let mut out = IntRect::default();
    out.left = (w(low_x) + pad) as i32;
    out.bottom = (w(low_y) + pad) as i32;
    out.right = (w(half + cx + 1) - pad) as i32;
    out.top = (w(half + cy + 1) - pad) as i32;
    out
}

/// 原典アドレス 0x004330f0: 点がグリッド範囲内かどうか。
/// 浮動→整数変換は原典ヘルパのシーム。bypass が真なら無条件で真。
pub fn grid_contains(
    bypass: u32,
    center_x: i32,
    center_y: i32,
    grid_size: u32,
    point: Vec3F,
    float_to_int: &dyn Fn(f32) -> i32,
) -> bool {
    if bypass != 0 {
        return true;
    }
    let x = float_to_int(point.x) >> 12;
    let y = float_to_int(point.y) >> 12;
    let half = (grid_size >> 1) as i32;
    let low_x = center_x - half;
    let low_y = center_y - half;
    let size = grid_size;
    if x >= low_x && x < size as i32 + low_x && y >= low_y && y < size as i32 + low_y {
        return true;
    }
    false
}

/// 原典アドレス 0x0043eda0: ワールド座標からセル座標へ（変換後 >>12）し、
/// セル取得（シーム）へそのまま渡す。
pub fn cell_from_world<R>(
    x: f32,
    y: f32,
    world: u32,
    create: bool,
    float_to_int: &dyn Fn(f32) -> i32,
    get_cell: &dyn Fn(i32, i32, u32, bool) -> R,
) -> R {
    let cell_x = float_to_int(x);
    let cell_y = float_to_int(y);
    get_cell(cell_x >> 12, cell_y >> 12, world, create)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vec_add_sub_trace() {
        let a = Vec3F { x: 1.5, y: -2.0, z: 0.25 };
        let b = Vec3F { x: 0.5, y: 2.0, z: 0.75 };
        assert_eq!(vec3_add(a, b), Vec3F { x: 2.0, y: 0.0, z: 1.0 });
        assert_eq!(vec3_sub(a, b), Vec3F { x: 1.0, y: -4.0, z: -0.5 });
    }

    #[test]
    fn vec_scale_and_length() {
        let mut out = Vec3F::default();
        vec3_scale_into(Vec3F { x: 2.0, y: -3.0, z: 0.5 }, &mut out, 4.0);
        assert_eq!(out, Vec3F { x: 8.0, y: -12.0, z: 2.0 });
        // length: sqrt(4 + 9 + 0) の成分順序でも値は同じ
        assert_eq!(vec3_length(Vec3F { x: 3.0, y: 2.0, z: 0.0 }), (13.0f32).sqrt());
        let scaled = vec3_scale_const(Vec3F { x: 1.0, y: 0.0, z: -1.0 });
        assert_eq!(scaled.x, 6.999040126800537f32);
        assert_eq!(scaled.z, -6.999040126800537f32);
    }

    #[test]
    fn triple_copy_null_is_noop() {
        let mut d = WordTriple { first: 1, second: 2, third: 3 };
        copy_word_triple(&mut d, None);
        assert_eq!(d, WordTriple { first: 1, second: 2, third: 3 });
        copy_word_triple(&mut d, Some(&WordTriple { first: 9, second: 8, third: 7 }));
        assert_eq!(d, WordTriple { first: 9, second: 8, third: 7 });
    }

    #[test]
    fn byteswap_all_seven() {
        let mut w = [0x01020304, 0, 0xffffffff, 0x80000000, 1, 0x00ff00ff, 0x12345678];
        byteswap_seven_words(&mut w);
        assert_eq!(w, [0x04030201, 0, 0xffffffff, 0x00000080, 0x01000000, 0xff00ff00, 0x78563412]);
    }

    #[test]
    fn flag_predicates() {
        assert!(either_flag_set(false, true));
        assert!(!either_flag_set(false, false));
        assert_eq!(flags_bit5_bit11_clear(0), 1);
        assert_eq!(flags_bit5_bit11_clear(1 << 5), 0);
        assert_eq!(flags_bit5_bit11_clear(1 << 11), 0);
        assert_eq!(flags_bit5_bit11_clear(1 << 6), 1);
        assert!(value_at_least_ff000000(0xff000000));
        assert!(!value_at_least_ff000000(0xfeffffff));
        assert_eq!(either_byte_flag(0, 3), 1);
        assert_eq!(either_byte_flag(0, 0), 0);
    }

    #[test]
    fn extra_node_types() {
        let n = extra_node_new_38(0x1111);
        assert_eq!((n.type_byte, n.vtable, n.next, n.value, n.tail), (0x38, 0x1111, 0, 0, 0));
        assert_eq!(extra_node_new_52(0x2222).type_byte, 0x52);
        assert_eq!(extra_node_new_3a(0x3333).type_byte, 0x3a);
    }

    #[test]
    fn unique_id_composition() {
        // inc1 -> 0x1_2345 (low=u16 0x2345), inc2 -> 7, category = (0xAB0000>>16)=0xAB
        let mut i1 = || 0x12345;
        let mut i2 = || 7;
        let id = compose_unique_id(0x00AB_0000, &mut i1, &mut i2);
        let expected = ((7u64 + 0x3_0000_0000) * 256 + 0xAB) * 65536 + 0x2345;
        assert_eq!(id, expected);
    }

    #[test]
    fn tls_toggle() {
        let mut f = 0i32;
        assert!(tls_flag_toggle(&mut f, false)); // 旧: bit0 無し → true、bit0 を立てる
        assert_eq!(f & 1, 1);
        assert!(!tls_flag_toggle(&mut f, true)); // 旧: bit0 有り → false、bit0 を落とす
        assert_eq!(f & 1, 0);
    }

    #[test]
    fn grid_rect_values() {
        // half=4, low=(6,6)... center (10,10) size 8 → low 6, right/top from half+center+1=15
        let r = grid_rect(10, 10, 8, 0.0);
        assert_eq!(r.left, 6 << 12);
        assert_eq!(r.bottom, 6 << 12);
        assert_eq!(r.right, 15 << 12);
        assert_eq!(r.top, 15 << 12);
    }

    #[test]
    fn grid_contains_bounds() {
        let conv = |v: f32| (v * 4096.0) as i32;
        let p = Vec3F { x: 10.0, y: 10.0, z: 0.0 };
        assert!(grid_contains(0, 10, 10, 8, p, &conv));
        assert!(!grid_contains(0, 10, 10, 8, Vec3F { x: 14.0, y: 10.0, z: 0.0 }, &conv));
        assert!(grid_contains(1, 0, 0, 8, Vec3F { x: 9999.0, y: 0.0, z: 0.0 }, &conv));
    }

    #[test]
    fn cell_shift() {
        let conv = |v: f32| (v * 4096.0) as i32;
        let got = cell_from_world(8192.0, -4096.0, 77, true, &conv, &|x, y, w, c| (x, y, w, c));
        assert_eq!(got, (8192, -4096, 77, true));
    }
}
