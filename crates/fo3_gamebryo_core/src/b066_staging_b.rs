//! ステージング由来の小関数群の下書き（後半）。生成ファクトリとコピー処理を表す。生成は所有オブジェクトを返す形とし、実クラス差し替えはシームとする。

/// 生成されるオブジェクトの共通形。サイズと初期化済みフィールドを持つ。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CreatedObject { pub size: usize, pub fields: std::collections::HashMap<String, f32>, pub ints: std::collections::HashMap<String, i32> }
/// 既定生成。新しいオブジェクトをそのまま返す生成群を表す。
pub fn create_default(size: usize) -> CreatedObject { CreatedObject { size, ..Default::default() } }
/// 初期化付き生成。割り当て成功時に初期化フィールドを設定する生成群の共通形。
pub fn create_with_fields(size: usize, fields: &[(&str, f32)], ints: &[(&str, i32)]) -> CreatedObject {
    let mut o = create_default(size);
    for (k, v) in fields { o.fields.insert(k.to_string(), *v); }
    for (k, v) in ints { o.ints.insert(k.to_string(), *v); }
    o
}
/// ボックス放射体のメンバコピー。基礎コピー後、浮動小数6個と整数4個を順にコピーする。
pub fn copy_box_emitter(src: &[f32; 10], dst: &mut [f32; 10], src_i: &[i32;4], dst_i: &mut [i32;4]) {
    for i in 0..6 { dst[i] = src[i]; }
    *dst_i = *src_i;
}
/// 粒子メンバコピー。基礎コピー後、所属・位置値・寿命・生成世代・質量・ツリーサイズをコピーする。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ParticleState { pub sys: i32, pub x: f32, pub life: f32, pub generation: u8, pub mass: f32, pub tree_size: f32 }
/// 状態全体をコピーする。
pub fn copy_particle_state(src: &ParticleState, dst: &mut ParticleState) { *dst = src.clone(); }
/// 軌跡点追加。寿命超過なら戻り、前点と前々点の循環インデックスを計算してフレームへつなぐ中核部分。
#[derive(Clone, Debug, Default)]
pub struct TrailBuffer { pub capacity: i32, pub next: i32, pub count: i32, pub tangents: Vec<usize> }
/// 循環インデックス。負なら容量を加える。
pub fn wrap_index(v: i32, cap: i32) -> i32 { let mut r = if cap == 0 { v } else { v % cap }; if r < 0 { r += cap; } r }
/// 前点インデックスを求める。
pub fn previous_index(buf: &TrailBuffer) -> i32 { wrap_index(buf.next - 1, buf.capacity) }
/// 寿命判定。年齢が寿命を超えていれば追加しない。
pub fn trail_expired(age: f32, lifetime: f32) -> bool { age > lifetime }
/// 既定値初期化オブジェクト。基礎初期化後に各フィールドへ既定値を入れて自分を返す形を表す。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DefaultsHolder { pub f18: i32, pub f28: f32, pub f2c: f32, pub f30: i32, pub f34: f32, pub f38: f32 }
impl DefaultsHolder { /// 既定値を設定する。
    pub fn init_defaults() -> Self { Self { f18: 0, f28: 0.0, f2c: 1.0, f30: 0, f34: 0.0, f38: 1.0 } } }
/// 位置モディファイア生成の既定形。ゼロ値と既定ベクトル相当のフィールドで初期化する。
pub fn create_position_modifier(size: usize) -> CreatedObject { create_with_fields(size, &[("a",0.0),("b",0.0)], &[("c",0)]) }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn wrap() { assert_eq!(wrap_index(-1, 4), 3); assert_eq!(wrap_index(5,4),1); }
    #[test] fn expired() { assert!(trail_expired(2.0,1.0)); assert!(!trail_expired(1.0,1.0)); }
    #[test] fn defaults() { let d=DefaultsHolder::init_defaults(); assert_eq!(d.f2c,1.0); assert_eq!(d.f38,1.0); }
    #[test] fn copy_box() { let s=[1.0,2.0,3.0,4.0,5.0,6.0,0.0,0.0,0.0,0.0]; let mut d=[0.0;10]; let si=[1,2,3,4]; let mut di=[0;4]; copy_box_emitter(&s,&mut d,&si,&mut di); assert_eq!(d[5],6.0); assert_eq!(di,si); }
}
