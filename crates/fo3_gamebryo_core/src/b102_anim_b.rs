//! B102 中盤その1：曲線評価・TCBタンジェント・キーサンプリング。
use crate::b102_anim_a::{V3, V4};
/// G344:241 三次キー評価（Horner形式）：value + (B + (C + coef*t)*t)*t。
pub fn evaluate_cubic_key(t: f32, value: V3, b: V3, c: V3, coef: V3) -> V3 { value + (b + (c + coef * t) * t) * t }
/// G344:242 TCB方向評価：scaled = c_scale(シーム定数)*t、方向 = extra[3..6]*scaled + extra[0..3]*c_tcb(シーム定数)、結果 = out + t*方向。
pub fn tcb_direction_eval(t: f32, extra: &[f32; 6], out: V3, c_scale: f64, c_tcb: f64) -> V3 {
    let scaled = (c_scale * t as f64) as f32;
    let dir = V3::new(extra[3] * scaled + (c_tcb * extra[0] as f64) as f32, extra[4] * scaled + (c_tcb * extra[1] as f64) as f32, extra[5] * scaled + (c_tcb * extra[2] as f64) as f32);
    V3::new(out.x + t * dir.x, out.y + t * dir.y, out.z + t * dir.z)
}
/// G344:243 角度オフセット評価：radians *= c_deg(シーム)、offset = radians*transform[13..16]、base = transform[10..13]*c_tcb(シーム)、合計を返す。
pub fn angle_offset_eval(radians: f32, tr: &[f32; 16], c_deg: f64, c_tcb: f64) -> V3 {
    let r = (radians as f64 * c_deg) as f32;
    V3::new((tr[10] as f64 * c_tcb) as f32 + r * tr[13], (tr[11] as f64 * c_tcb) as f32 + r * tr[14], (tr[12] as f64 * c_tcb) as f32 + r * tr[15])
}
/// TCBキー（時刻・位置・入出・予備6成分）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TcbKey { pub time: f32, pub pos: V3, pub inn: V3, pub out: V3, pub extra: [f32; 6] }
/// G344:244 TCBタンジェント計算：キー1以降について、次キー入側と現キー出側から2つの結果を導く（定数2つはシーム）。
/// 平坦配列モデル：各キーは16 float（time,pos3,in3,out3,extra6）。トレースのオフセット計算をそのまま再現する。
pub fn compute_tcb_tangents(flat: &mut [f32], count: usize, c_tcb: f64, c_scale: f64) {
    if count < 2 { return; }
    let mut remaining = count - 1;
    let mut base = 16usize; // keys[1] の先頭。p は &keys[1].pos.z = base+3
    loop {
        let p = base + 3;
        let so = [flat[p - 12] * c_tcb as f32, flat[p - 11] * c_tcb as f32, flat[p - 10] * c_tcb as f32];
        let nis = [flat[p + 1] + so[0], flat[p + 2] + so[1], flat[p + 3] + so[2]];
        let d = [flat[p - 2] - flat[p - 18], flat[p - 1] - flat[p - 17], flat[p] - flat[p - 16]];
        let r = [d[0] * c_scale as f32 - nis[0], d[1] * c_scale as f32 - nis[1], d[2] * c_scale as f32 - nis[2]];
        flat[p - 9] = r[0]; flat[p - 8] = r[1]; flat[p - 7] = r[2];
        let sd = [d[0] * c_tcb as f32, d[1] * c_tcb as f32, d[2] * c_tcb as f32];
        let nio = [flat[p + 1] + flat[p - 12], flat[p + 2] + flat[p - 11], flat[p + 3] + flat[p - 10]];
        flat[p - 6] = nio[0] - sd[0]; flat[p - 5] = nio[1] - sd[1]; flat[p - 4] = nio[2] - sd[2];
        base += 16; remaining -= 1; if remaining == 0 { break; }
    }
}
/// G344:245 Bezier位置キー読み込み：各キー 本体→入タンジェント→出タンジェント の順。
pub fn load_bez_pos_keys(count: usize, log: &mut Vec<(usize, u8)>) { for i in 0..count { log.push((i, 0)); log.push((i, 1)); log.push((i, 2)); } }
/// G344:246 キー配列保存：各キー 適用シーム→色0保存→色1保存 の順。
pub fn save_key_array(count: usize, log: &mut Vec<(usize, u8)>) { for i in 0..count { log.push((i, 0)); log.push((i, 1)); log.push((i, 2)); } }
/// G344:247/349 TCB位置キー挿入：分割コピー、位置シームで値取得、入出はゼロ点トークン(シーム)、隣接時タンジェント再計算シーム3成分、最後に全体タンジェント再計算シーム。
pub fn insert_tcb_pos_key(keys: &mut Vec<TcbKey>, time: f32, find: &dyn Fn(f32, &[TcbKey]) -> Option<usize>, pos_at: &dyn Fn(f32, &[TcbKey]) -> V3, zero_tok: [u32; 3], retan: &dyn Fn(&mut TcbKey, &mut TcbKey, &mut TcbKey), recompute: &dyn Fn(&mut [TcbKey])) -> bool {
    let idx = match find(time, keys) { Some(i) => i, None => return false };
    let old = keys.clone(); let v = pos_at(time, &old);
    let mut nk = Vec::with_capacity(old.len() + 1);
    nk.extend_from_slice(&old[..idx]);
    let mut cur = TcbKey { time, pos: v, ..Default::default() };
    cur.inn = V3::new(f32::from_bits(zero_tok[0]), f32::from_bits(zero_tok[1]), f32::from_bits(zero_tok[2]));
    cur.out = cur.inn; nk.push(cur);
    if old.len() > idx { nk.extend_from_slice(&old[idx..]); }
    if idx != 0 && idx != old.len() { let (l, r) = nk.split_at_mut(idx); let (m, rr) = r.split_at_mut(1); retan(&mut l[idx - 1], &mut m[0], &mut rr[0]); }
    recompute(&mut nk); *keys = nk; true
}
/// G344:248 曲線テーブル登録（Bezier用）：7スロットへトークンを書く（順序はトレース通り）。
pub fn register_curve_table_bez(slot: &mut [u64; 7], tokens: [u64; 7]) { *slot = tokens; }
/// G344:250 対象呼び出し：コールバックシーム→(対象+4)のメソッドシームの順。呼び出し順をログで表す。
pub fn call_target_with_callback(log: &mut Vec<&'static str>) { log.push("callback"); log.push("target_method"); }
/// G344:251 Vec4キーサンプリング：空なら既定トークン(シーム)、先頭時刻未満なら先頭値、末尾時刻超過なら末尾値、それ以外は補間シーム。
pub fn sample_keyed_vec4(times: &[f32], vals: &[V4], t: f32, default_tok: V4, interp: &dyn Fn(f32, &[f32], &[V4]) -> V4) -> V4 {
    if !times.is_empty() {
        if t < times[0] { return vals[0]; }
        if times[times.len() - 1] < t { return vals[vals.len() - 1]; }
        return interp(t, times, vals);
    }
    default_tok
}
/// G344:252 回転キーの修正：隣接ペアに Fix シームを順に適用後、全キーの X 成分を [-1,1] にクランプ。
pub fn fix_rotation_keys(xs: &mut [f32], fix_log: &mut Vec<usize>) {
    if xs.len() >= 2 { for i in 0..xs.len() - 1 { fix_log.push(i); } }
    for x in xs.iter_mut() { if *x < -1.0 { *x = -1.0; } else if *x > 1.0 { *x = 1.0; } }
}
/// G344:254 スポーン対象呼び出し：引数は (値, x+4, x+0x14, y+0x14, y+4) のオフセット順。
pub fn spawn_target_offsets() -> [usize; 4] { [4, 0x14, 0x14, 4] }
/// G344:255 回転キー列のタンジェント構築：2未満なら何もしない。先頭・中間・末尾へ補間シーム結果を書く順序を再現。
pub fn build_rotation_tangents(q0: &[V4], seam: &dyn Fn(&V4, &V4, &V4) -> V4) -> Vec<V4> {
    let n = q0.len(); let mut q1 = vec![V4::default(); n];
    if n < 2 { return q1; }
    q1[0] = seam(&q0[0], &q0[0], &q0[1]);
    if n - 1 > 1 { for i in 1..n - 1 { q1[i] = seam(&q0[i - 1], &q0[i], &q0[i + 1]); } }
    q1[n - 1] = seam(&q0[n - 2], &q0[n - 1], &q0[n - 1]); q1
}
/// G344:256 要素列への一括適用：要素ごとに 0x24 進めながら適用シームを呼ぶ（順序のみモデル化）。
pub fn apply_to_elements(count: usize, log: &mut Vec<usize>) { let mut off = 0usize; for _ in 0..count { log.push(off); off += 0x24; } }
/// G344:258 グローバルバイト格納：トークン(シーム)を書き込む。
pub fn store_global_byte(dst: &mut u8, token: u8) { *dst = token; }
/// G344:259 曲線演算登録（別テーブル版）：6スロットへ書き、7番目は 0。
pub fn register_curve_ops(slot: &mut [u64; 7], tokens: [u64; 6]) { for i in 0..6 { slot[i] = tokens[i]; } slot[6] = 0; }
/// G344:260 boolキーサンプリング：空ならトークン(シーム)、範囲外なら端の値、それ以外は補間シーム。
pub fn sample_bool_key(times: &[f32], vals: &[u8], t: f32, token: u8, interp: &dyn Fn(f32, &[f32], &[u8]) -> u8) -> u8 {
    if !times.is_empty() {
        if t < times[0] { return vals[0]; }
        if t > times[times.len() - 1] { return vals[vals.len() - 1]; }
        return interp(t, times, vals);
    }
    token
}
/// G344:261 対象呼び出し2：コールバックシーム→内側メソッドシームの順。
pub fn call_inner_with_callback(log: &mut Vec<&'static str>) { log.push("callback"); log.push("inner_method"); }
/// G344:262 色キーサンプリング：空なら既定色トークン(シーム)、範囲外なら端の色、それ以外は補間シーム。
pub fn sample_color_key(times: &[f32], cols: &[V4], t: f32, token: V4, interp: &dyn Fn(f32, &[f32], &[V4]) -> V4) -> V4 {
    if !times.is_empty() {
        if t < times[0] { return cols[0]; }
        if t > times[times.len() - 1] { return cols[cols.len() - 1]; }
        return interp(t, times, cols);
    }
    token
}
