//! B102 中盤その4：回転タンジェント・キー列処理・閾値選択。
use crate::b102_anim_a::V4;
/// クォータニオン演算シーム集合（共役・積・対数・指数は未モデル化のためシーム）。
pub struct QuatSeams { pub conj: fn(V4) -> V4, pub mul: fn(V4, V4) -> V4, pub log: fn(V4) -> V4, pub exp: fn(V4) -> V4 }
/// G344:304 TCB回転タンジェント：対数2つ、逆時間差、係数 f の前後2回評価、出入タンジェントを回転×Exp(0.5*(…)) で作る順序を再現。
pub fn tcb_rot_tangents(rot: V4, prev: (f32, V4), cur_time: f32, next: (f32, V4), vx: f32, vy: f32, vz: f32, s: &QuatSeams) -> (V4, V4) {
    let log_prev = (s.log)((s.conj)(prev.1).mul2(rot, s));
    let log_next = (s.log)((s.conj)(rot).mul2(next.1, s));
    let inv = 1.0 / (next.0 - prev.0);
    let tension = 1.0 - vx; let cm = 1.0 - vy; let cp = 1.0 + vy; let bm = 1.0 - vz; let bp = 1.0 + vz;
    let f1 = (cur_time - prev.0) * inv;
    let out_t = log_next * (f1 * tension * cm * bm) + log_prev * (f1 * tension * cp * bp);
    let outgoing = rot.mul2((s.exp)((out_t - log_next) * 0.5), s);
    let f2 = (next.0 - cur_time) * inv;
    let in_t = log_next * (f2 * tension * cp * bm) + log_prev * (f2 * tension * cm * bp);
    let incoming = rot.mul2((s.exp)((log_prev - in_t) * 0.5), s);
    (outgoing, incoming)
}
trait Mul2 { fn mul2(self, o: V4, s: &QuatSeams) -> V4; }
impl Mul2 for V4 { fn mul2(self, o: V4, s: &QuatSeams) -> V4 { (s.mul)(self, o) } }
/// G344:305 回転キー列処理：2未満なら終了。事前処理シーム→先頭→中間→末尾の順でタンジェント計算シームを呼ぶ（呼び出しインデックス列を返す）。
pub fn process_rot_key_array(count: usize) -> Vec<i32> {
    let mut log = Vec::new(); if count < 2 { return log; }
    log.push(-1); log.push(0);
    let n = count - 1;
    if n > 1 { for i in 1..n { log.push(i as i32); } }
    log.push(n as i32); log
}
/// G344:306 追加フィールド保存：基本保存シーム→3フィールド（各4バイト）保存の順。
pub fn save_extra_fields(log: &mut Vec<&'static str>) { log.push("base"); log.push("14"); log.push("18"); log.push("1c"); }
/// G344:307 オブジェクトフィールド読み込み：適用シーム→3フィールド読み込みの順。
pub fn load_obj_fields(log: &mut Vec<&'static str>) { log.push("apply"); log.push("14"); log.push("18"); log.push("1c"); }
/// G344:308 エントリ列読み込み：64バイト刻みで load_obj_fields 相当を繰り返す（件数モデル）。
pub fn load_entries(count: usize) -> usize { count }
/// G344:309 レコード等価の拡張：レコード等価シームが偽なら偽。値3成分とデータ2つを比較。
pub fn extended_record_equal(rec_eq: bool, a: [f32; 5], b: [f32; 5]) -> bool { if !rec_eq { return false; } a == b }
/// G344:317 キーフレーム要素の確保と初期化：count 件生成し、各要素に初期化シームを順に適用。
pub fn allocate_keyframe_elements(count: usize, log: &mut Vec<usize>) -> Vec<usize> { let mut v = Vec::new(); for i in 0..count { log.push(i); v.push(i); } v }
/// G344:318 オブジェクト列書き出し：0x1c 刻みで書き出しシームを count 回（count=0 なら即終了）。
pub fn write_objects(count: usize, log: &mut Vec<usize>) { let mut off = 0usize; let mut n = count; while n > 0 { log.push(off); off += 0x1c; n -= 1; } }
/// G344:320 閾値によるバイト選択：閾値 < 1.0 なら第一、そうでなければ第二の m_04。
pub fn select_byte_by_threshold(threshold: f32, first: u8, second: u8) -> u8 { if threshold < 1.0 { first } else { second } }
/// G344:323 閾値による float 選択：t < 1.0 なら a の m_04、そうでなければ b の m_04。
pub fn select_float_by_threshold(t: f32, a: f32, b: f32) -> f32 { if t < 1.0 { a } else { b } }
/// G344:324 8バイト配列の確保。
pub fn allocate_arr8_array(count: usize) -> Vec<[u8; 8]> { vec![[0u8; 8]; count] }
/// G344:325 キーペア挿入（8バイト要素版）：分割コピー、値シーム（種別トークン5はシーム側）、個数加算。
pub fn insert_key_pair(keys: &mut Vec<(f32, f32)>, t: f32, find: &dyn Fn(f32, &[(f32, f32)]) -> Option<usize>, val_at: &dyn Fn(f32, &[(f32, f32)]) -> f32) -> bool {
    crate::b102_anim_c::insert_float_key(keys, t, find, val_at)
}
/// G344:327 一時配列の確保。
pub fn allocate_temp_array(count: usize) -> Vec<u64> { vec![0; count] }
/// G344:328 キーベクトル選択：ブレンド重み < 1.0 なら A のベクトル、そうでなければ B のベクトルを成分ごとにコピー。
pub fn select_key_vec(w: f32, a: [i32; 3], b: [i32; 3]) -> [i32; 3] { if w < 1.0 { a } else { b } }
/// G344:330 位置キー挿入（16バイト要素版）：分割コピー、位置シーム、個数加算。
pub fn insert_position_key(keys: &mut Vec<(f32, crate::b102_anim_a::V3)>, t: f32, find: &dyn Fn(f32, &[(f32, crate::b102_anim_a::V3)]) -> Option<usize>, pos_at: &dyn Fn(f32, &[(f32, crate::b102_anim_a::V3)]) -> crate::b102_anim_a::V3) -> bool {
    crate::b102_anim_c::insert_lin_pos_key(keys, t, find, pos_at)
}
/// G344:332 閾値によるペイロード選択：閾値 < 1.0 なら A のペイロード、そうでなければ B のペイロード。
pub fn select_payload_by_threshold<T: Copy>(threshold: f32, a: T, b: T) -> T { if threshold < 1.0 { a } else { b } }
/// G344:333 要素列への一括適用3：0x14 刻みで適用シームを count 回（count=0 なら何もしない）。
pub fn apply_to_entries14(count: usize, log: &mut Vec<usize>) { let mut off = 0usize; for _ in 0..count { log.push(off); off += 0x14; } }
