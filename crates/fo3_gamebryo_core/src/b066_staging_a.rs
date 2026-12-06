//! ステージング由来の小関数群の下書き（前半）。状態コピー・バイト操作・色蓄積などの中核計算を表す。

/// 8つのバイト相当値を下位から順に2倍積み上げで詰める。
pub fn pack_bits(a: i8, b: i8, c: i8, d: i8, e: i8, f: i8, g: i8, h: i8) -> i32 {
    (((((((h as i32 * 2 | g as i32) * 2 | f as i32) * 2 | e as i32) * 2 | d as i32) * 2 | c as i32) * 2 | b as i32) * 2 | (a as u8) as i32)
}
/// 2つの全体値のどちらかが正なら真。
pub fn any_positive(x: f32, y: f32) -> bool { x > 0.0 || y > 0.0 }
/// バイトフラグを立てて整数値を格納する小オブジェクト。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FlaggedStore { pub flag: u8, pub value: i32, pub byte58: u8 }
impl FlaggedStore {
    /// フラグを1にして値を格納する。
    pub fn set_int(&mut self, v: i32) { self.flag = 1; self.value = v; }
    /// 格納済みバイトをフラグ位置へコピーし、整数値を格納する。
    pub fn copy_byte_and_store(&mut self, v: i32) { self.flag = self.byte58; self.value = v; }
    /// バイト値が変わる場合のみフラグを立て、最後に値を格納する。
    pub fn set_byte(&mut self, v: u8) { if v != self.byte58 { self.flag = 1; } self.byte58 = v; }
    /// 全体条件が無効で内部値が存在すれば1、そうでなければ0。
    pub fn gate_value(&self, global_disabled: bool) -> i32 { if self.byte58 != 0 && !global_disabled { 1 } else { 0 } }
    /// 別ゲート。全体フラグと内部値の両方が必要。
    pub fn gate_value2(&self, global_flag: bool) -> i32 { if global_flag && self.value != 0 { 1 } else { 0 } }
}
/// 色。赤・緑・青を持つ。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Color3 { pub r: f32, pub g: f32, pub b: f32 }
/// 光源色を蓄積する。センチネル色なら何もせず、全体スケール有効時は外部スケール×減光、無効時は減光が1未満の場合のみ減光を使い、色へ掛けて蓄積へ加える。
pub fn accumulate_light_color(ptr_color: Option<Color3>, own: Color3, sentinel: Color3, use_global: bool, global_scale: f32, dimmer: f32, accum: &mut Color3) {
    let mut color = ptr_color.unwrap_or(own);
    if color.r == sentinel.r && color.g == sentinel.g && color.b == sentinel.b { return; }
    let scale = if use_global { global_scale * dimmer } else if dimmer < 1.0 { dimmer } else { return add_color(accum, color) };
    color.r *= scale; color.g *= scale; color.b *= scale; add_color(accum, color);
}
fn add_color(accum: &mut Color3, c: Color3) { accum.r += c.r; accum.g += c.g; accum.b += c.b; }
/// 参照色があればそれを使い、全体有効時は外部スケール×倍率を掛け、アルファ1で出力色を作る。
pub fn apply_source_color(ptr_color: Option<[f32;3]>, fallback: [f32;3], use_global: bool, global_scale: f32, mult: f32) -> [f32;4] {
    let mut c = ptr_color.unwrap_or(fallback);
    if use_global { let s = global_scale * mult; c = [c[0]*s, c[1]*s, c[2]*s]; }
    [c[0], c[1], c[2], 1.0]
}
/// 比率計算。対象から得た数で保持値を割り、浮動小数へ変換する。
pub fn ratio(held: f32, divisor: i32) -> f32 { (held as f64 / divisor as f32 as f64) as f32 }
/// アルファ可視判定。レベルが4を超え全体有効で、保持アルファが正なら真。
pub fn is_alpha_visible(level: i32, enabled: bool, alpha: f32) -> bool { if level > 4 && enabled { alpha > 0.0 } else { false } }
/// 状態出力レコード。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StateOut { pub i00: i32, pub i04: i32, pub f0c: f32, pub i08: i32 }
/// 状態保持。出力先へのコピーを表す。
#[derive(Clone, Debug, Default)]
pub struct StateHolder { pub c8: i32, pub cc: i32, pub d4: f32, pub d0: i32, pub wc4: i32, pub out: StateOut }
impl StateHolder {
    /// フィールドを読み取り順にコピーし、符号付き件数が正なら末尾シームを呼ぶ。
    pub fn copy_to_output(&mut self, arg: u32, mut tail: impl FnMut(u32)) {
        let i00 = self.c8; let f = self.d4;
        self.out.i00 = i00; self.out.i04 = self.cc;
        let i08 = self.d0; self.out.f0c = f; self.out.i08 = i08;
        if self.wc4 > 0 { tail(arg); }
    }
    /// 16ビット値を格納位置へ書き、その値を返す。
    pub fn store_short(slot: &mut u16, v: u16) -> u16 { *slot = v; v }
}
/// フラグビットから0/1の浮動小数を展開して初期化する保持構造。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FlagInit { pub flag5: u8, pub base: i32, pub bits: [f32; 8] }
impl FlagInit {
    /// 基礎値を記録し、各ビットを下位から順に0.0/1.0へ展開する。
    pub fn init(&mut self, a: i32, flags: u32) {
        self.flag5 = 1; self.base = a;
        self.bits = std::array::from_fn(|i| if (flags >> i) & 1 > 0 { 1.0 } else { 0.0 });
    }
}
/// ワールド境界設定。境界をコピーし、内部境界が無ければ新規に中心ゼロ・半径ゼロで作り、最後に境界の中心と半径を設定するシームを呼ぶ。
#[derive(Clone, Debug, Default)]
pub struct WorldBoundHolder { pub world: [f32;4], pub has_inner: bool, pub inner_center: [f32;3], pub inner_radius: f32 }
impl WorldBoundHolder {
    /// 境界設定手順。中心取得はシームとして引数で受ける。
    pub fn set_world_bound(&mut self, bound: [f32;4], center: [f32;3], radius: f32) {
        self.world = bound;
        if !self.has_inner { self.has_inner = true; self.inner_center = [0.0;3]; self.inner_radius = 0.0; }
        self.inner_center = center; self.inner_radius = radius;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn pack() { assert_eq!(pack_bits(1,0,1,0,0,0,0,0), 0b101); assert_eq!(pack_bits(0,0,0,0,0,0,0,1), 128); }
    #[test] fn any_pos() { assert!(!any_positive(0.0,-1.0)); assert!(any_positive(0.5,0.0)); }
    #[test] fn set_byte_flag() { let mut s=FlaggedStore{byte58:3,..Default::default()}; s.set_byte(3); assert_eq!(s.flag,0); s.set_byte(4); assert_eq!(s.flag,1); }
    #[test] fn sentinel() { let mut a=Color3::default(); accumulate_light_color(None, Color3{r:1.0,g:2.0,b:3.0}, Color3{r:1.0,g:2.0,b:3.0}, false, 1.0, 0.5, &mut a); assert_eq!(a, Color3::default()); }
    #[test] fn flag_init() { let mut f=FlagInit::default(); f.init(9, 0b101); assert_eq!(f.bits[0],1.0); assert_eq!(f.bits[1],0.0); assert_eq!(f.bits[2],1.0); }
    #[test] fn alpha() { assert!(is_alpha_visible(5,true,0.1)); assert!(!is_alpha_visible(4,true,0.1)); }
}
