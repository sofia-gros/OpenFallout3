//! B102 後半その1：参照解放・マップクリア・変換の逆転・初期化。
use crate::b102_anim_a::V3;
/// 参照減算シーム：減算結果が 0 なら真（削除すべき）。
pub type DecFn = dyn Fn(u64) -> bool;
/// G344:334 保持オブジェクトの解放：保持中なら減算シーム→0で削除シーム、保持を 0 に。テキストが番兵トークンと異なれば (テキスト-8) を減算。最後にもう一度保持分を同じ手順で処理（トレースの二重処理をそのまま再現）。
pub fn release_holder(held: &mut Option<u64>, text: u64, text_sentinel: u64, dec: &DecFn, delete: &mut dyn FnMut(u64), log: &mut Vec<u64>) {
    if let Some(h) = *held { if dec(h) { delete(h); } *held = None; }
    if text != text_sentinel { log.push(text - 8); let _ = dec(text - 8); }
    if let Some(h) = *held { if dec(h) { delete(h); } }
}
/// G344:336 フェード転送：引数をそのまま転送する（順序保存の確認用にタプルで返す）。
pub fn cross_fade_forward(a1: i32, a2: f32, a3: i32, a4: f32, a5: f32) -> (i32, f32, i32, f32, f32) { (a1, a2, a3, a4, a5) }
/// G344:337 マップエントリのクリア：各エントリ、非ゼロなら解放シーム＋末尾フィールド 0 化。その後ホルダ基本クリアシーム→全削除シームの順。
pub fn clear_map_entries(entries: &[u64], log: &mut Vec<&'static str>) { for &e in entries { if e != 0 { log.push("release"); log.push("zero_tail"); } } log.push("holder_clear"); log.push("remove_all"); }
/// G344:338 エントリ走査：対象が非ゼロのエントリだけ、フィルタ値で呼び出しシームを実行。
pub fn scan_entries(targets: &[u64], filters: &[u32], log: &mut Vec<u32>) { for (i, &t) in targets.iter().enumerate() { if t != 0 { log.push(filters[i]); } } }
/// G344:339 参照解放ペア：p1→p0 の順に、非ゼロなら減算シーム→0で仮想削除シーム。
pub fn release_refs_pair(p1: Option<u64>, p0: Option<u64>, dec: &DecFn, log: &mut Vec<u64>) {
    if let Some(p) = p1 { if dec(p) { log.push(p); } }
    if let Some(p) = p0 { if dec(p) { log.push(p); } }
}
/// G344:340 参照解放と状態リセット：p0 を処理して 0 に、p1 を処理して 0 に、p2=0、b3=トークン(シーム)、b4=0xff の順。
pub fn release_and_reset(p0: &mut Option<u64>, p1: &mut Option<u64>, p2: &mut u64, b3: &mut u32, b4: &mut u8, token: u32, dec: &DecFn, log: &mut Vec<u64>) {
    if let Some(p) = *p0 { if dec(p) { log.push(p); } *p0 = None; }
    if let Some(p) = *p1 { if dec(p) { log.push(p); } *p1 = None; }
    *p2 = 0; *b3 = token; *b4 = 0xff;
}
/// G344:341 全同一対象の初期化呼び出し：同じトークンを5引数に渡す転送（値を返す）。
pub fn init_with_same_token<T: Copy>(token: T) -> [T; 5] { [token; 5] }
/// G344:342 変換の逆転：scale/rot.b/pos.x が番兵トークン(シーム)と等しければ既定トークン(シーム)、そうでなければ scale は逆数、rot は共役シーム、pos は符号反転。ただし pos の判定が x のみで代入は全体（トレース通り）。
pub fn invert_transform(scale: f32, rot_b: f32, pos: V3, sentinel: f32, default_tok: f32, conj: &dyn Fn() -> V3) -> (f32, V3, V3) {
    let s = if scale == sentinel { default_tok } else { 1.0 / scale };
    let r = if rot_b == sentinel { V3::new(default_tok, 0.0, 0.0) } else { conj() };
    let p = if pos.x == sentinel { V3::new(default_tok, pos.y, pos.z) } else { V3::new(-pos.x, -pos.y, -pos.z) };
    (s, r, p)
}
/// G344:343 オブジェクト初期化：基本初期化シーム後、定数トークン群(シーム引数)をフィールドへ書く順序、個数>0 なら要素配列を確保する分岐。
pub fn init_object(tokens: [u32; 8], item_count: u8) -> ([u32; 8], usize) { (tokens, if item_count > 0 { item_count as usize } else { 0 }) }
/// G344:344 スケール適用：4成分全てに係数を掛けて返す。
pub fn scale_vec4(v: crate::b102_anim_a::V4, s: f32) -> crate::b102_anim_a::V4 { v * s }
/// G344:345 コントローラ生成：生成シーム結果をそのまま返す（失敗時は None）。
pub fn create_controller(create: &dyn Fn() -> Option<u64>) -> Option<u64> { create() }
/// G344:346 仮想呼び出し転送：(0, a1, a2, 1) の順で渡す。
pub fn forward_v40(a1: i32, a2: i32) -> (i32, i32, i32, i32) { (0, a1, a2, 1) }
/// G344:347 補間器の生成：確保シームが成功したら構築して返し、失敗時は None。
pub fn create_float_interpolator(alloc: &dyn Fn() -> Option<u64>) -> Option<u64> { alloc() }
/// G344:350 アニメーションシンク蓄積：シンクの関数シームを (sink, self, 4, &mut 4, 1) で呼び、戻りをシンク累積値へ加算。引数 a1 は 4 に上書きされる順序を再現。
pub fn accumulate_anim_sink(sink_acc: &mut i32, call: &dyn Fn(i32) -> i32) -> i32 { let a1 = 4; let r = call(a1); *sink_acc += r; r }
/// G344:351 アニメーションコールバック：out=4 で関数シームを呼び、戻りを配列長へ加算して返す。
pub fn call_anim_callback(array_len: &mut i32, call: &dyn Fn(i32) -> i32, index: i32) -> i32 { let r = call(index); *array_len += r; r }
/// G344:353 テクスチャ長サンプリング：コーデックがあれば (種別, 要素バイト数, オフセット) を、無ければ (0,0,0) を使い、変換シームで3成分を得て二乗和の平方根を返す。
pub fn sample_length(x: u32, y: u32, value: f32, codec: Option<(u32, u8, u32)>, convert: &dyn Fn(f32, u32, u32) -> [f32; 3]) -> f32 {
    let (_ty, base, rgb) = codec.unwrap_or((0, 0, 0));
    let c = convert(value, base as u32 * x + rgb, base as u32 * y + rgb);
    (c[0] * c[0] + c[1] * c[1] + c[2] * c[2]).sqrt()
}
/// G344:354 フラグ付き更新：フラグ bit0 が立っていれば蓄積値シームを書き込み、フラグをクリアする。
pub fn update_if_flagged(flags: &mut u16, value: &mut f32, get: &dyn Fn() -> f32) {
    if *flags & 1 != 0 { *value = get(); *flags &= 0xfffe; }
}
