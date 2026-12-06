//! B102 前半：文字列マップ／参照カウント配列／キー配列の基本操作。
use std::ops::{Add, Mul, Sub};
/// 3成分ベクトル。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V3 { pub x: f32, pub y: f32, pub z: f32 }
impl V3 { pub fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } } }
impl Add for V3 { type Output = Self; fn add(self, o: Self) -> Self { Self::new(self.x + o.x, self.y + o.y, self.z + o.z) } }
impl Sub for V3 { type Output = Self; fn sub(self, o: Self) -> Self { Self::new(self.x - o.x, self.y - o.y, self.z - o.z) } }
impl Mul<f32> for V3 { type Output = Self; fn mul(self, s: f32) -> Self { Self::new(self.x * s, self.y * s, self.z * s) } }
/// 4成分ベクトル／クォータニオン。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V4 { pub x: f32, pub y: f32, pub z: f32, pub w: f32 }
impl V4 { pub fn new(x: f32, y: f32, z: f32, w: f32) -> Self { Self { x, y, z, w } } }
impl Add for V4 { type Output = Self; fn add(self, o: Self) -> Self { Self::new(self.x + o.x, self.y + o.y, self.z + o.z, self.w + o.w) } }
impl Sub for V4 { type Output = Self; fn sub(self, o: Self) -> Self { Self::new(self.x - o.x, self.y - o.y, self.z - o.z, self.w - o.w) } }
impl Mul<f32> for V4 { type Output = Self; fn mul(self, s: f32) -> Self { Self::new(self.x * s, self.y * s, self.z * s, self.w * s) } }
/// G344:220 破棄：vtableトークン差し替えシーム→全削除シーム→バッファ解放シーム→(deleting&1)なら自己解放シーム、の順。戻りは self 相当トークン。
pub fn destroy_fixed_string_map(vtable: &mut u64, vtable_token: u64, remove_all: &mut dyn FnMut(), free_buf: &mut dyn FnMut(), deleting: u8, deallocate_self: &mut dyn FnMut()) -> u64 {
    *vtable = vtable_token; remove_all(); free_buf();
    if deleting & 1 != 0 { deallocate_self(); }
    0
}
/// G344:221 SetAt：番兵の初回初期化（シーム）、最大値・要素数の更新、旧要素の参照減算→0で削除シーム、新要素の参照加算シーム。
pub struct PtrArray { pub data: Vec<Option<u64>>, pub max: u16, pub count: u16, pub sentinel_init_done: bool }
pub fn ptr_array_set_at(a: &mut PtrArray, index: usize, new_obj: Option<u64>, sentinel: Option<u64>, init_sentinel: &mut dyn FnMut(), dec_ref: &mut dyn FnMut(u64) -> bool, delete_this: &mut dyn FnMut(u64), inc_ref: &mut dyn FnMut(u64)) {
    if !a.sentinel_init_done { a.sentinel_init_done = true; init_sentinel(); }
    if index >= a.max as usize { a.max = (index + 1) as u16; if new_obj != sentinel { a.count += 1; } }
    else if new_obj != sentinel { if a.data[index] == sentinel { a.count += 1; } } else if a.data[index] != sentinel { a.count -= 1; }
    if a.data.len() <= index { a.data.resize(index + 1, None); }
    let old = a.data[index];
    if old != new_obj {
        if let Some(o) = old { if dec_ref(o) { delete_this(o); } }
        a.data[index] = new_obj;
        if let Some(n) = new_obj { inc_ref(n); }
    }
}
/// G344:226 文字列等価：ポインタ同一（ここでは同一 ID）なら真、どちらか None なら偽、それ以外はバイト列比較。
pub fn fixed_string_equals(a: Option<&[u8]>, a_id: usize, b: Option<&[u8]>, b_id: usize) -> bool {
    if a_id == b_id { return true; }
    match (a, b) { (Some(x), Some(y)) => x == y, _ => false }
}
/// G344:229 色キー配列の確保：確保シームが成功したら個数を先頭クッキーに書き、要素を構築シームで初期化して返す。失敗時は None。
pub fn alloc_color_key_array(count: u32, allocate: &mut dyn FnMut(u32) -> Option<Vec<[f32; 4]>>, construct: &mut dyn FnMut(&mut [f32; 4])) -> Option<(u32, Vec<[f32; 4]>)> {
    let mut v = allocate(count)?; for e in v.iter_mut() { construct(e); } Some((count, v))
}
/// G344:230/257/348共通の浮動小数レコード等価：浮動小数部等価シームが偽なら偽、最後に m_04 を比較。
pub fn records_equal(floats_eq: bool, a_m04: u32, b_m04: u32) -> bool { if !floats_eq { return false; } a_m04 == b_m04 }
/// G344:231 float4 コピー（要素0→3の順）。
pub fn copy_float4(dst: &mut [f32; 4], src: &[f32; 4]) { dst[0] = src[0]; dst[1] = src[1]; dst[2] = src[2]; dst[3] = src[3]; }
/// G344:232 補間シーム呼び出し：引数順は (a, b[1], b[3], c[1], c[2])。
pub fn interp_from_pairs(a: f32, b: &[f32], c: &[f32], seam: &dyn Fn(f32, f32, f32, f32, f32) -> f32) -> f32 { seam(a, b[1], b[3], c[1], c[2]) }
/// 汎用キー（時刻＋値＋入出タンジェント）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BezFloatKey { pub time: f32, pub value: f32, pub in_tan: f32, pub out_tan: f32 }
/// G344:234 Bezier float キー挿入：探索シーム成功時のみ。旧配列を挿入位置で分割コピーし、補間値で新キーを作り、隣接時のみタンジェント再計算シームを呼ぶ。
pub fn insert_bez_float_key(keys: &mut Vec<BezFloatKey>, time: f32, find: &dyn Fn(f32, &[BezFloatKey]) -> Option<usize>, interp: &dyn Fn(f32, &[BezFloatKey]) -> f32, retan: &dyn Fn(&mut BezFloatKey, &mut BezFloatKey, &mut BezFloatKey)) -> bool {
    let idx = match find(time, keys) { Some(i) => i, None => return false };
    let old: Vec<BezFloatKey> = keys.clone();
    let value = interp(time, &old);
    let mut new_keys = Vec::with_capacity(old.len() + 1);
    new_keys.extend_from_slice(&old[..idx]);
    new_keys.push(BezFloatKey { time, value, in_tan: 0.0, out_tan: 0.0 });
    if old.len() > idx { new_keys.extend_from_slice(&old[idx..]); }
    if idx != 0 && idx != old.len() { let (l, r) = new_keys.split_at_mut(idx); let (mid, rr) = r.split_at_mut(1); retan(&mut l[idx - 1], &mut mid[0], &mut rr[0]); }
    *keys = new_keys; true
}
/// G344:235 float キー群の読み込み：各キーについて 本体→前方タンジェント→後方タンジェント の順に読み込みシームを呼ぶ。
pub fn load_float_keys(count: usize, load_key: &mut dyn FnMut(usize), load_fwd: &mut dyn FnMut(usize), load_bwd: &mut dyn FnMut(usize)) -> Vec<usize> {
    let mut out = Vec::new(); for i in 0..count { load_key(i); load_fwd(i); load_bwd(i); out.push(i); } out
}
/// G344:236 アニメーション適用：コールバックシーム→ノード適用シームの順。
pub fn apply_anim_to_target(a: i32, log: &mut Vec<&'static str>) { log.push("callback"); let _ = a; log.push("apply"); }
/// G344:237 キーテーブル登録（線形キー用スロット集合）：7スロットへトークンを書く。最後のスロットは 0。
pub fn register_key_table_linear(slot: &mut [u64; 7], tokens: [u64; 6]) { for i in 0..6 { slot[i] = tokens[i]; } slot[6] = 0; }
/// G344:238 レコードコピー：先頭13ワード＋末尾3ワード（オフセット 0x34 の tail）をコピー。
pub fn copy_record_16(dst: &mut [u32; 16], src: &[u32; 16]) { for i in 0..13 { dst[i] = src[i]; } for i in 13..16 { dst[i] = src[i]; } }
/// G344:239 Bezier キー等価：基本キー等価シームが偽なら偽。値・入出タンジェント・TCB等価を全て比較。
pub fn bez_key_equal(base_eq: bool, a: &BezFloatKey, b: &BezFloatKey, tcb_eq: bool) -> bool { if !base_eq { return false; } a.value == b.value && a.in_tan == b.in_tan && a.out_tan == b.out_tan && tcb_eq }
/// G344:240 64バイト要素配列の確保（要素数ぶんのゼロ初期化 Vec で表現）。
pub fn allocate_elem64_array(count: usize) -> Vec<[u8; 64]> { vec![[0u8; 64]; count] }
/// G344:249 Vec4 既定値：保持オブジェクトに (1,0,0,0) を設定するシーム結果をそのままコピー。
pub fn default_vec4() -> V4 { V4::new(1.0, 0.0, 0.0, 0.0) }
/// G344:253 36バイトブロックのコピー：m_00, m_04, m_14 のみ。
pub fn copy_blk36(dst: &mut [u32; 9], src: &[u32; 9]) { dst[0] = src[0]; dst[1] = src[1]; dst[5] = src[5]; }
/// G344:274 float2 コピー。
pub fn copy_float2(dst: &mut [f32; 2], src: &[f32; 2]) { dst[0] = src[0]; dst[1] = src[1]; }
/// G344:279 16バイトブロックのコピー：m_00, m_04 のみ。
pub fn copy_blk16(dst: &mut [u32; 4], src: &[u32; 4]) { dst[0] = src[0]; dst[1] = src[1]; }
/// G344:280 ゼロ点トークン：3ワードのトークン列をそのまま書く（値はシーム引数）。
pub fn zero_point_tokens(tokens: [i32; 3]) -> [i32; 3] { tokens }
/// G344:282 キー値の差：kKey1 − kKey0（成分ごと）。
pub fn key_value_diff(a: V3, b: V3) -> V3 { b - a }
/// G344:319 小レコードコピー：f と c をコピー。
pub fn copy_small_record(dst: &mut (f32, u8), src: &(f32, u8)) { dst.0 = src.0; dst.1 = src.1; }
/// G344:321 クォータニオン Clear：w=z=y=x=0 の順に代入し自己を返す。
pub fn clear_quat(q: &mut V4) -> V4 { q.w = 0.0; q.z = 0.0; q.y = 0.0; q.x = 0.0; *q }
/// G344:329 キー値の差（float版と同形、V3）。
pub fn key415_diff(a: V3, b: V3) -> V3 { a - b }
/// G344:331 レコードコピー：f00 と tail をコピー。
pub fn copy_f00_tail(dst: &mut (f32, u64), src: &(f32, u64)) { dst.0 = src.0; dst.1 = src.1; }
