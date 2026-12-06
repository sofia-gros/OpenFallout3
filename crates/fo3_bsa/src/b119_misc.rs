//! Numeric / object miscellany (B119).
use crate::b119_core::Vec3;

/// VA 00ba95b0: in-place normalise
pub fn normalize_95b0(v: &mut Vec3) {
    let mut len = v.x * v.x + v.y * v.y + v.z * v.z;
    len = len.sqrt();
    let inv = 1.0f32 / len;
    v.x *= inv; v.y *= inv; v.z *= inv;
}
/// VA 00baa4e0: dot, clamp to [-1,1], acos
pub fn point_angle_a4e0(p: &Vec3, q: &Vec3) -> f32 {
    let mut value = p.x * q.x + p.y * q.y + p.z * q.z;
    if value < -1.0 { value = -1.0; }
    if value > 1.0 { value = 1.0; }
    value.acos()
}
/// VA 00baeba0: colour pack with wrapping unsigned arithmetic
pub struct ColorF { pub r: f32, pub g: f32, pub b: f32 }
pub fn pack_color_eba0(c: &ColorF) -> u32 {
    ((c.r * 255.0) as u32)
        .wrapping_add(((c.g * 255.0) as u32) << 8)
        .wrapping_add(((c.b * 255.0) as u32) << 16)
        .wrapping_sub(0x1000000)
}
/// VA 00bae370
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ObjE370 { pub f18: f32, pub f1c: f32, pub f20: f32, pub f24: f32, pub f04: f32 }
pub fn set_from_params_e370(o: &mut ObjE370, p: &[f32; 7]) {
    o.f18 = p[0]; o.f1c = p[1]; o.f20 = 8.0 * p[6] * o.f1c; o.f24 = 180.0 * p[6] * o.f18; o.f04 = p[6];
}
/// VA 00bae3b0
pub fn set_pair_e3b0(first: &mut u32, second: &mut u32, a: u32, b: u32) { *first = a; *second = b; }
/// VA 00bbd270 (volatile assignment order as in trace)
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ObjD270 { pub f10: f32, pub f14: i32, pub f0c: f32, pub f08: f32, pub f04: f32, pub f00: f32 }
pub fn ctor_d270(o: &mut ObjD270) { o.f10 = 0.0; o.f14 = 3; o.f0c = 0.0; o.f08 = 0.0; o.f04 = 0.0; o.f00 = 0.0; }
/// VA 00bbd290
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ObjD290 { pub f10: f32, pub f0c: f32, pub f08: f32, pub f04: f32, pub f00: f32, pub unk14: i32 }
pub fn ctor_d290(o: &mut ObjD290, mut n: i32) {
    let z = 0.0f32; o.f10 = z; o.f0c = z; o.f08 = z; o.f04 = z; o.f00 = z;
    if n > 5 { n = 5; }
    o.unk14 = n;
}
/// VA 00bbd2c0
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ObjD2c0 { pub a: f32, pub mode: i32, pub b: f32, pub c: f32, pub d: f32, pub e: f32 }
pub fn ctor_d2c0(o: &mut ObjD2c0, x: f32, y: f32) { o.a = x; o.mode = 2; o.b = y; o.c = 0.0; o.d = 0.0; o.e = 0.0; }
/// VA 00bbd2f0
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ValuesD2f0 { pub first: f32, pub count: i32, pub second: f32, pub third: f32, pub fourth: f32, pub fifth: f32 }
pub fn ctor_d2f0(a: f32, b: f32, c: f32, d: f32, e: f32) -> ValuesD2f0 {
    ValuesD2f0 { first: a, count: 5, second: b, third: c, fourth: d, fifth: e }
}
/// VA 00bbd3c0
pub fn normalize_by_d3c0<F: FnMut() -> f32>(data: &mut [f32], divisor_of: &mut F) {
    let divisor = divisor_of();
    if divisor != 0.0 { for i in 0..data.len() { data[i] = data[i] / divisor; } }
}
/// VA 00bbd400
pub fn vec_add_d400(data: &[f32], rhs: &[f32]) -> Vec<f32> {
    let mut result = vec![0.0f32; if data.len() < rhs.len() { data.len() } else { rhs.len() }];
    for i in 0..data.len() { result[i] = rhs[i] + data[i]; }
    result
}
/// VA 00bbd4e0
pub fn vec_sub_d4e0(data: &[f32], rhs: &[f32]) -> Vec<f32> {
    let mut result = vec![0.0f32; if data.len() < rhs.len() { data.len() } else { rhs.len() }];
    for i in 0..data.len() { result[i] = data[i] - rhs[i]; }
    result
}
/// VA 00bbd5c0
pub fn vec_scale_d5c0(v: &[f32], scale: f32) -> Vec<f32> {
    let mut result = vec![0.0f32; v.len()];
    for i in 0..v.len() { result[i] = v[i] * scale; }
    result
}
/// VA 00bbd670
pub fn state_value_d670(state: i32, value: i32) -> i32 { if state != 0 { value } else { 0 } }
/// VA 00bbda20
pub fn get_pair_da20(unk4c: f32, unk50: f32) -> (f32, f32) { (unk4c, unk50) }
/// VA 00bbda40
pub fn set_pair_da40(unk4c: &mut f32, unk50: &mut f32, a: f32, b: f32) { *unk4c = a; *unk50 = b; }
/// VA 00bbdaf0 (note reversed field order in trace)
pub fn set_pair_daf0(unk44: &mut f32, unk40: &mut f32, a: f32, b: f32) { *unk44 = a; *unk40 = b; }
/// VA 00bbdb60
pub fn receive_db60<F: FnMut() -> u32>(read: &mut F) -> u32 { read() }
/// VA 00bbd190: refcount decrement; returns Some(self-id) iff it reaches zero inside the guarded range
pub fn decref_d190(refs: &mut u32) -> bool {
    if *refs > 0 && *refs < u32::MAX { *refs -= 1; return *refs == 0; }
    false
}
/// VA 00bbd230: return *locale (value supplied)
pub fn locale_value_d230<T: Clone>(locale: &T) -> T { locale.clone() }
/// VA 00ba1c50: constructor setting two fields to -1.0 (per trace comment/header in ledger)
pub fn ctor_1c50(m38: &mut f32, m74: &mut f32) { *m38 = -1.0; *m74 = -1.0; }
