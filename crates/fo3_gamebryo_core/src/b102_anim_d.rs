//! B102 中盤その3：ブロックコピー・ライト等価・多項式・TCBスカラー。
use crate::b102_anim_a::V3;
/// G344:288 floatブロックコピー：先頭5要素＋オフセット5..18 の13要素、計18要素を順にコピーする（ビット複写と値複写の区別は結果に影響しない）。
pub fn copy_float_block(dst: &mut [f32; 18], src: &[f32; 18]) { for i in 0..18 { dst[i] = src[i]; } }
/// G344:289 ライト等価：基本等価シームが偽なら偽。減光・2パラメータ・環境/拡散/鏡面色・ライトベクトルの等価を全て比較（短絡順はトレース通り）。
pub fn is_light_equal(base_eq: bool, a: (f32, f32, f32), b: (f32, f32, f32), cols_eq: [bool; 4]) -> bool {
    if !base_eq { return false; }
    a.0 == b.0 && a.1 == b.1 && a.2 == b.2 && cols_eq[0] && cols_eq[1] && cols_eq[2] && cols_eq[3]
}
/// G344:290 Bezierキー配列の確保。
pub fn allocate_bezier_keys(count: usize) -> Vec<(f32, f32)> { vec![(0.0, 0.0); count] }
/// G344:291 三次多項式（入れ子 Horner）：c1 + (c2 + (c3 + c4*t)*t)*t 相当を Add/Scale の入れ子順で評価。
pub fn cubic_poly(t: f32, c1: V3, c2: V3, c3: V3, c4: V3) -> V3 { c1 + (c2 + (c3 + c4 * t) * t) * t }
/// G344:292 補間位置：pos + (velA*2 + velB*(3t))*t。
pub fn interpolated_position(t: f32, pos: V3, vel_a: V3, vel_b: V3) -> V3 { pos + (vel_a * 2.0 + vel_b * (3.0 * t)) * t }
/// G344:293 変換行列からの合成：amount *= c_deg(シーム)、結果 = start*c_tcb(シーム) + end*amount。start は要素13、end は要素16 起点。
pub fn compose_from_transform(amount: f32, start: V3, end: V3, c_deg: f64, c_tcb: f64) -> V3 {
    let a = (amount as f64 * c_deg) as f32; start * (c_tcb as f32) + end * a
}
/// TCBスカラーキー。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TcbScalarKey { pub value: f32, pub bias: f32, pub tension: f32, pub continuity: f32, pub ds: f32, pub dd: f32 }
/// G344:294/313共通のTCBタンジェント（V3版は 294、スカラー版は 313）。294 は係数 0.5 と調整 2/(before+after)、313 は定数シーム2つを使う。
pub fn tcb_tangents_v3(value: V3, prev: V3, next: V3, bias: f32, tension: f32, continuity: f32, before: f32, after: f32) -> (V3, V3) {
    let dp = value - prev; let dn = next - value;
    let pb = 1.0 + bias; let mb = 1.0 - bias; let ht = (1.0 - tension) * 0.5;
    let a = ht * (1.0 + continuity); let b = ht * (1.0 - continuity);
    let mut inn = dp * (b * pb) + dn * (a * mb);
    let mut out = dp * (a * pb) + dn * (b * mb);
    let adj = 2.0 / (before + after); inn = inn * (before * adj); out = out * (after * adj); (inn, out)
}
/// G344:313 TCBタンジェント（スカラー版）：half定数と adj分子定数はシーム。
pub fn tcb_tangents_scalar(k: &mut TcbScalarKey, prev: f32, next: f32, prev_len: f32, next_len: f32, c_half: f64, c_adj: f64) {
    let dp = k.value - prev; let dn = next - k.value;
    let pb = k.bias + 1.0; let mb = 1.0 - k.bias; let ht = (1.0 - k.tension) * c_half as f32;
    let a = (k.continuity + 1.0) * ht; let b = ht * (1.0 - k.continuity);
    let adj = c_adj as f32 / (prev_len + next_len);
    let ds = b * pb * dp + a * mb * dn; k.ds = prev_len * adj * ds;
    let dd = a * pb * dp + b * mb * dn; k.dd = next_len * adj * dd;
}
/// G344:295 位置スプラインのタンジェント構築：先頭（鏡像点）→中間（Calcシーム）→末尾（鏡像点）の順で 294 を適用後、隣接ペアで出入タンジェントを再計算。
pub fn build_position_spline(keys: &mut [PosSplineKey]) {
    let n = keys.len(); if n < 2 { return; }
    let (i0, o0) = tcb_tangents_v3(keys[0].pos, keys[0].pos * 2.0 - keys[1].pos, keys[1].pos, keys[0].bias, keys[0].tension, keys[0].continuity, 1.0, 1.0);
    keys[0].fwd = i0; keys[0].bwd = o0;
    for i in 1..n - 1 { let (p, v, nx) = (keys[i - 1].pos, keys[i].pos, keys[i + 1].pos); let (a, b) = tcb_tangents_v3(v, p, nx, keys[i].bias, keys[i].tension, keys[i].continuity, 1.0, 1.0); keys[i].fwd = a; keys[i].bwd = b; }
    let l = n - 1; let (il, ol) = tcb_tangents_v3(keys[l].pos, keys[l - 1].pos, keys[l].pos * 2.0 - keys[l - 1].pos, keys[l].bias, keys[l].tension, keys[l].continuity, 1.0, 1.0);
    keys[l].fwd = il; keys[l].bwd = ol;
    for i in 0..n - 1 { let d = keys[i + 1].pos - keys[i].pos; keys[i].out_t = d * 3.0 - (keys[i].bwd * 2.0 + keys[i + 1].fwd); keys[i].in_t = (keys[i].bwd + keys[i + 1].fwd) - d * 2.0; }
}
/// 位置スプラインキー。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PosSplineKey { pub pos: V3, pub bias: f32, pub tension: f32, pub continuity: f32, pub fwd: V3, pub bwd: V3, pub out_t: V3, pub in_t: V3 }
/// G344:296 Bezier位置キー挿入：分割コピー、位置シーム、入タンジェントは (0,0,0) のみ設定（出側はトレースに無い）、個数加算後ソートシーム。
pub fn insert_bez_pos_key(keys: &mut Vec<(f32, V3, V3)>, t: f32, find: &dyn Fn(f32, &[(f32, V3, V3)]) -> Option<usize>, pos_at: &dyn Fn(f32, &[(f32, V3, V3)]) -> V3, sort: &dyn Fn(&mut Vec<(f32, V3, V3)>)) -> bool {
    let idx = match find(t, keys) { Some(i) => i, None => return false };
    let old = keys.clone(); let v = pos_at(t, &old);
    let mut nk = Vec::with_capacity(old.len() + 1);
    nk.extend_from_slice(&old[..idx]); nk.push((t, v, V3::default()));
    if old.len() > idx { nk.extend_from_slice(&old[idx..]); }
    sort(&mut nk); *keys = nk; true
}
/// G344:297 オブジェクト読み込み：基本読み込みシーム→3つの値読み込みシームの順。
pub fn load_object3(log: &mut Vec<&'static str>) { log.push("base"); log.push("a"); log.push("b"); log.push("c"); }
/// G344:298 キー保存：適用シーム→Y→Z→スカラー部の順に保存シーム。
pub fn save_key(log: &mut Vec<&'static str>) { log.push("apply"); log.push("y"); log.push("z"); log.push("scalar"); }
/// G344:299 76バイト要素配列の生成と初期化：0x4c 刻みで Init シームを適用（件数モデル）。
pub fn allocate_element76(x: i32, count: usize, log: &mut Vec<i32>) -> Vec<i32> { let mut v = vec![0; count]; for e in v.iter_mut() { *e = x; log.push(x); } v }
/// G344:300 保存の繰り返し：0x4c 刻みで保存シームを count 回（count=0 なら何もしない）。
pub fn save_repeated(count: usize, log: &mut Vec<usize>) { if count > 0 { let mut off = 0usize; for _ in 0..count { log.push(off); off += 0x4c; } } }
/// G344:301 レコードコピー：時刻・制御点・係数3つ・開始点・終了点をコピー（構造体ごと代入で順序保存）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RecordBbf { pub time: f32, pub ctrl: V3, pub ca: f32, pub fb: f32, pub fc: f32, pub start: V3, pub end: V3 }
pub fn copy_record_bbf(dst: &mut RecordBbf, src: &RecordBbf) { *dst = *src; }
/// G344:302 スポーン対象呼び出し2：オフセットは (4, 0x20, 0x30, 4)。
pub fn spawn_target_offsets2() -> [usize; 4] { [4, 0x20, 0x30, 4] }
/// G344:303 Bezier回転キー等価：基本等価シームが偽なら偽。値3成分と入出クォータニオン等価を比較。
pub fn bez_rot_key_equal(base_eq: bool, a: [f32; 3], b: [f32; 3], q_eq: [bool; 2]) -> bool { if !base_eq { return false; } a == b && q_eq[0] && q_eq[1] }
/// G344:310 float7 コピー。
pub fn copy_float7(dst: &mut [f32; 7], src: &[f32; 7]) { for i in 0..7 { dst[i] = src[i]; } }
/// G344:311 形状値補間：シームへ (input, left.start, left.extent, right.start, right.end) の順。
pub fn interp_shape(input: f32, left: (f32, f32), right: (f32, f32), seam: &dyn Fn(f32, f32, f32, f32, f32) -> f32) -> f32 { seam(input, left.0, left.1, right.0, right.1) }
/// G344:312 28バイト要素配列の確保。
pub fn allocate_elem28_array(count: usize) -> Vec<[u8; 28]> { vec![[0u8; 28]; count] }
/// G344:314 スカラーキー列のタンジェント構築：先頭（鏡像）→中間（時刻差を長さに）→末尾（鏡像）の順で 313 を適用。
pub fn build_scalar_spline(keys: &mut [TcbScalarKey], times: &[f32], c_half: f64, c_adj: f64) {
    let n = keys.len(); if n < 2 { return; }
    let v0 = keys[0].value; let v1 = keys[1].value; let mut k0 = keys[0]; tcb_tangents_scalar(&mut k0, 2.0 * v0 - v1, v1, 1.0, 1.0, c_half, c_adj); keys[0] = k0;
    if n - 1 > 1 { for i in 1..n - 1 { let (p, nx) = (keys[i - 1].value, keys[i + 1].value); let mut k = keys[i]; tcb_tangents_scalar(&mut k, p, nx, times[i] - times[i - 1], times[i + 1] - times[i], c_half, c_adj); keys[i] = k; } }
    let l = n - 1; let mut kl = keys[l]; let pv = keys[l - 1].value; let mirror = 2.0 * kl.value - pv; tcb_tangents_scalar(&mut kl, pv, mirror, 1.0, 1.0, c_half, c_adj); keys[l] = kl;
}
/// G344:315 オブジェクト読み込み2：基本シーム→3つの4バイト読み込みシームの順。
pub fn load_object_fields3(log: &mut Vec<&'static str>) { log.push("base"); log.push("08"); log.push("0c"); log.push("10"); }
/// G344:316 オブジェクト書き出し：基本書き出しシーム→3フィールド書き出しの順。
pub fn save_object_fields3(log: &mut Vec<&'static str>) { log.push("base"); log.push("08"); log.push("0c"); log.push("10"); }
