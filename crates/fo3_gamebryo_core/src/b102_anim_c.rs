//! B102 中盤その2：オブジェクト初期化・比較・コピー・コールバックディスパッチ。
use crate::b102_anim_a::{V3, V4};
/// G344:263 オブジェクト初期化：先頭 Vec4 を (0,0,0,0) に設定し、指定オフセット群を 0 クリアする順序を再現（オフセット列を返す）。
pub fn init_object_offsets() -> [usize; 15] { [0x14, 0x18, 0x1c, 0x30, 0x34, 0x38, 0x20, 0x24, 0x28, 0x3c, 0x40, 0x44, 0x2c, 0x2d, 0x2e] }
/// G344:264 オイラー角補間：3チャンネルそれぞれ、キーが無ければ 0、有れば補間シーム。結果はクォータニオン化シームへ渡す順序。
pub fn euler_angles(t: f32, has: [bool; 3], interp: &dyn Fn(usize, f32) -> f32) -> [f32; 3] {
    let mut a = [0.0f32; 3]; for i in 0..3 { if has[i] { a[i] = interp(i, t); } } a
}
/// G344:265 ブロック比較：3グループについて cnt→idx→pointB の順に比較し、cnt>0 なら比較テーブルシームで要素比較。1つでも不一致なら偽。
pub fn compare_blocks(cnt: [u32; 3], idx: [u32; 3], pb: [u32; 3], v: [u32; 3], cnt2: [u32; 3], idx2: [u32; 3], pb2: [u32; 3], v2: [u32; 3], cmp: &dyn Fn(u32, u32, u32) -> bool) -> bool {
    for i in 0..3 {
        if cnt[i] != cnt2[i] { return false; }
        if idx[i] != idx2[i] { return false; }
        if pb[i] != pb2[i] { return false; }
        if cnt[i] > 0 { for j in 0..cnt[i] { if !cmp(idx[i], pb[i] * j + v[i], pb2[i] * j + v2[i]) { return false; } } }
    }
    true
}
/// G344:266 キーデータコピー：3グループについて個数・種別をコピーし、個数>0 なら生成シーム→要素コピーシーム群の順。
pub fn copy_key_data(counts: [u32; 3], log: &mut Vec<(usize, u8, u32)>) { for i in 0..3 { if counts[i] > 0 { log.push((i, 0, counts[i])); for j in 0..counts[i] { log.push((i, 1, j)); } } } }
/// G344:267 エントリコールバック：3件について、対象が非ゼロのときだけ (対象, 値, フラグ) でコールバックシームを呼ぶ。
pub fn dispatch_entry_callbacks(targets: [i32; 3], values: [i32; 3], flags: [u8; 3], log: &mut Vec<(i32, i32, u8)>) { for i in 0..3 { if targets[i] != 0 { log.push((targets[i], values[i], flags[i])); } } }
/// G344:268 配列要素更新：未初期化なら確保シームで初期化してフラグを立てる。各要素、個数が非ゼロなら更新シームを呼び、結果で上書きし末尾フィールドを 0 にする。変更があれば真。
pub fn update_array_elements(flag: &mut bool, counts: &mut [i32; 3], fields: &mut [i32; 3], tail: &mut [i32; 3], upd: &dyn Fn(usize, i32, i32) -> Option<(i32, i32)>) -> bool {
    if !*flag { *flag = true; }
    let mut changed = false;
    for i in 0..3 { if counts[i] != 0 { if let Some((f, n)) = upd(i, fields[i], counts[i]) { changed = true; counts[i] = n; fields[i] = f; } tail[i] = 0; } }
    changed
}
/// G344:269 キーデータ読み込み：版数シームが閾値未満なら未使用値を1つ読み飛ばす。各グループ 個数→(>0なら 種別→サイズ表シーム→生成シーム) の順。
pub fn load_key_data(version: u32, counts: [u32; 3], log: &mut Vec<&'static str>) {
    if version < 0x0A01_0068 { log.push("skip_unused"); }
    for i in 0..3 { let _ = i; log.push("count"); if counts[i] > 0 { log.push("type"); log.push("create"); } }
}
/// G344:270 ブロックエントリ読み込み：3グループについて 個数読み→(>0なら 種別読み→ローダシーム) の順。
pub fn read_block_entries(counts: [u32; 3], log: &mut Vec<(usize, u8)>) { for i in 0..3 { log.push((i, 0)); if counts[i] > 0 { log.push((i, 1)); log.push((i, 2)); } } }
/// G344:271 ブロック列読み込み：0x48 刻みで read_block_entries 相当を繰り返す（件数のみモデル化）。
pub fn read_blocks(count: usize) -> usize { count }
/// G344:272 クォータニオン補間：left*(1-t) + right*t（加算順は right + left）。
pub fn interpolate_quaternion(t: f32, first: V4, second: V4) -> V4 { let inv = 1.0 - t; second * t + first * inv }
/// G344:273 要素列への一括適用2：20バイト刻みで適用シームを count 回呼ぶ。
pub fn apply_to_entries20(count: usize, log: &mut Vec<usize>) { let mut off = 0usize; for _ in 0..count { log.push(off); off += 20; } }
/// G344:275 点の Y 成分補間：シームへ (s, a.y, b.y) の順で渡す。
pub fn interp_point_y(s: f32, a: V3, b: V3, seam: &dyn Fn(f32, f32, f32) -> f32) -> f32 { seam(s, a.y, b.y) }
/// G344:276 要素列の生成と初期化：count 件を生成し、各要素に Init シーム（引数 x）を順に適用。
pub fn create_initialized_elems(x: i32, count: usize, log: &mut Vec<i32>) -> Vec<i32> { let mut v = vec![0; count]; for e in v.iter_mut() { *e = x; log.push(x); } v }
/// G344:277 エントリ書き出し：各エントリに有効フラグ書き出しシームを順に呼ぶ。
pub fn write_entries(count: usize, log: &mut Vec<usize>) { for i in 0..count { log.push(i); } }
/// G344:278 floatキー挿入（8バイト要素版）：分割コピー、値シーム、個数加算。旧配列の解放は呼び出し側シーム。
pub fn insert_float_key(keys: &mut Vec<(f32, f32)>, t: f32, find: &dyn Fn(f32, &[(f32, f32)]) -> Option<usize>, val_at: &dyn Fn(f32, &[(f32, f32)]) -> f32) -> bool {
    let idx = match find(t, keys) { Some(i) => i, None => return false };
    let old = keys.clone(); let v = val_at(t, &old);
    let mut nk = Vec::with_capacity(old.len() + 1);
    nk.extend_from_slice(&old[..idx]); nk.push((t, v));
    if old.len() > idx { nk.extend_from_slice(&old[idx..]); }
    *keys = nk; true
}
/// G344:281 線形補間（V3）：s = 1-t、結果 = to*t + from*s。
pub fn lerp_v3(t: f32, from: V3, to: V3) -> V3 { to * t + from * (1.0 - t) }
/// G344:283 頂点レコード生成：count 件生成し、各要素に初期化シーム（引数 v）を順に適用。
pub fn create_vertex_records(v: i32, count: usize, log: &mut Vec<i32>) -> Vec<i32> { let mut out = vec![0; count]; for e in out.iter_mut() { *e = v; log.push(v); } out }
/// G344:284 エントリ列への適用：各エントリへ適用シームを順に呼ぶ（件数のみ）。
pub fn apply_to_entry_list(count: usize) -> usize { count }
/// G344:285 線形位置キー挿入：分割コピー、位置シーム、個数加算（Vec版モデル。解放は呼び出し側シーム）。
pub fn insert_lin_pos_key(keys: &mut Vec<(f32, V3)>, t: f32, find: &dyn Fn(f32, &[(f32, V3)]) -> Option<usize>, pos_at: &dyn Fn(f32, &[(f32, V3)]) -> V3) -> bool {
    let idx = match find(t, keys) { Some(i) => i, None => return false };
    let old = keys.clone(); let v = pos_at(t, &old);
    let mut nk = Vec::with_capacity(old.len() + 1);
    nk.extend_from_slice(&old[..idx]); nk.push((t, v));
    if old.len() > idx { nk.extend_from_slice(&old[idx..]); }
    *keys = nk; true
}
/// G344:286 線形キー用テーブル登録（別割当版）：7スロット全てへトークンを書く。
pub fn register_key_table_lin(slot: &mut [u64; 7], tokens: [u64; 7]) { *slot = tokens; }
/// G344:287 オフセット転送：結果オブジェクトのメソッドシームへ (値, first+4, second+4) を渡す順序をオフセットで表す。
pub fn forward_offsets() -> [usize; 2] { [4, 4] }
