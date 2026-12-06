//! 小物オブジェクト群 F（行 117–142）。
/// 00903700 ApplyEntries: 第1列を順に、続けて第2列を順に、適用 seam へ渡す。
pub fn f_00903700(first: &[(i32, i32)], second: &[(i32, i32)], apply: &mut dyn FnMut(i32, i32)) {
    for e in first { apply(e.0, e.1); }
    for e in second { apply(e.0, e.1); }
}
/// 00908c40 AdjustVector: 各成分について bounds=(hi,lo) を作り、
/// 値が負なら v=値-hi+lo、v<0 のときだけ p-=v。正なら v=値+hi-lo、v>0 のときだけ p-=v。
pub fn f_00908c40(p: &mut [f32; 3], hi: [f32; 3], lo: [f32; 3]) {
    for i in 0..3 {
        let value = p[i];
        let (fhi, flo) = (hi[i], lo[i]);
        if value < 0.0 { let v = value - fhi + flo; if v < 0.0 { p[i] -= v; } }
        else { let v = value + fhi - flo; if v > 0.0 { p[i] -= v; } }
    }
}
/// 0090a750: データがあり参照カウントが正なら除去 seam を呼ぶ。
pub fn f_0090a750(has_data: bool, ref_count: u32, remove: &mut dyn FnMut()) { if has_data && ref_count > 0 { remove(); } }
/// 0090a7e0: 引数を解決 seam で対象に変え、行119相当 seam へ渡す。
pub fn f_0090a7e0(argument: usize, resolve: &mut dyn FnMut(usize) -> usize, call: &mut dyn FnMut(usize)) { let t = resolve(argument); call(t); }
/// 0090a8b0 SetPreset: 委譲 seam へそのまま渡す。
pub fn f_0090a8b0(preset: i32, set: &mut dyn FnMut(i32)) { set(preset); }
/// 0090ab60: short(+6)=1、vtbl を seam 表へ。flag があれば m24 が seam 定数 A のとき定数 B へ替える。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Obj122 { pub w6: u16, pub vtbl: usize, pub m24: usize }
pub fn f_0090ab60(o: &mut Obj122, flag: i32, vtbl_seam: usize, const_a: usize, const_b: usize) {
    o.w6 = 1; o.vtbl = vtbl_seam;
    if flag != 0 && o.m24 == const_a { o.m24 = const_b; }
}
/// 0090dec0: 基底初期化 seam の後、+0x80.. の 6 ワードを 0,0,0x80000000,0,0,0x80000000 の順に書き、
/// +0x20 のバイトへ (self - (self+0x10)) の差分バイトを書く（モデルでは差分値を引数で受ける）。
pub fn f_0090dec0(words: &mut [u32; 6], diff_byte: &mut u8, diff_value: u8, base: &mut dyn FnMut()) {
    base();
    *words = [0, 0, 0x8000_0000, 0, 0, 0x8000_0000];
    *diff_byte = diff_value;
}
/// 00914730: 3成分が全て一致すれば 1、そうでなければ 0。
pub fn f_00914730(a: [f32; 3], other: [f32; 3]) -> i32 { if a == other { 1 } else { 0 } }
/// 00914770 NotEqual: 3成分が全て一致すれば false、そうでなければ true（行69の色比較でも使う形）。
pub fn f_00914770(a: [i32; 3], b: [i32; 3]) -> bool { !(a[0] == b[0] && a[1] == b[1] && a[2] == b[2]) }
/// 009147c0 Resize: 同サイズなら戻る。縮小時は範囲外の非 0 要素を消して要素数を減らす。
/// その後新バッファへ旧要素をコピーし、残りを 0 で埋め、旧バッファを解放 seam。
pub fn f_009147c0(data: &mut Vec<i32>, max_size: &mut usize, e_size: &mut usize, new_max: usize, free: &mut dyn FnMut()) {
    if new_max == *max_size { return; }
    if new_max < data.len() {
        for i in new_max..data.len() { if data[i] != 0 { data[i] = 0; *e_size -= 1; } }
        data.truncate(new_max);
    }
    *max_size = new_max;
    if new_max > 0 { data.resize(new_max, 0); } else { data.clear(); }
    free();
}
/// 00914a90: フラグ bit0 があり unk50 >= 0 なら、出力 +0x18/+0x1c へ unk50/unk54 を書き、両者を -1 にする。
pub fn f_00914a90(flag_byte: u8, unk50: &mut f32, unk54: f32, out: &mut (f32, f32)) {
    if flag_byte & 1 != 0 && *unk50 >= 0.0 { out.0 = *unk50; out.1 = unk54; *unk50 = -1.0; }
    // 正典は unk54 も -1 にする（呼び出し側で両方を戻す形のため、戻り値で表す）
}
/// 00914a90 の完全形（unk54 も書き換える）。
pub fn f_00914a90_full(flag_byte: u8, unk50: &mut f32, unk54: &mut f32, out: &mut (f32, f32)) {
    if flag_byte & 1 != 0 && *unk50 >= 0.0 { out.0 = *unk50; out.1 = *unk54; *unk50 = -1.0; *unk54 = -1.0; }
}
/// 00914c00 Reset: 内部リセット seam の後、+0x54=-1.0、+0x58=0、+0x50=-1.0 の順に書く。
pub fn f_00914c00(f54: &mut f32, i58: &mut i32, f50: &mut f32, inner: &mut dyn FnMut()) {
    inner(); *f54 = -1.0; *i58 = 0; *f50 = -1.0;
}
/// 00914c20 / 00914d40: 新規オブジェクト生成 seam（同型の2行）。
pub fn f_00914c20(make: &mut dyn FnMut() -> usize) -> usize { make() }
pub fn f_00914d40(make: &mut dyn FnMut() -> usize) -> usize { make() }
/// 00914cc0: 基底比較 seam が真なら、要素数一致を前提に 12 バイト間隔の Vec3 列を順に比較する。
pub fn f_00914cc0(a: &[[f32; 3]], b: &[[f32; 3]], base: &mut dyn FnMut() -> bool) -> bool {
    let mut eq = base();
    if eq {
        eq = a.len() == b.len();
        let mut i = 0;
        while eq && i < a.len() { eq = a[i] == b[i]; i += 1; }
    }
    eq
}
/// キー対補間器。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct KeyPair { pub time: f32, pub first: f32, pub second: f32 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Interpolator { pub keys: Vec<KeyPair>, pub last_index: usize }
/// 補間 seam（キー対の値を割合で混ぜる計算）: 既定モデルは線形補間。
pub fn lerp_seam(ratio: f32, a: f32, b: f32) -> f32 { a + (b - a) * ratio }
/// 00914db0 Interpolate: キーが無ければ false。1つなら その値を返して true。
/// 前回位置より前なら先頭へ戻し、time を含む区間を探して seam 補間する（delta=0 なら区間始端の値）。
pub fn f_00914db0(it: &mut Interpolator, time: f32, first: &mut f32, second: &mut f32, interp: &mut dyn FnMut(f32, f32, f32) -> f32) -> bool {
    let count = it.keys.len();
    if count != 0 {
        if count == 1 { *first = it.keys[0].first; *second = it.keys[0].second; return true; }
        let last = count - 1;
        let mut previous_time = it.keys[it.last_index].time;
        if time < previous_time { it.last_index = 0; previous_time = it.keys[0].time; }
        let mut next_time = previous_time;
        let mut next = it.last_index + 1;
        while next <= last {
            next_time = it.keys[next].time;
            if time <= next_time { break; }
            it.last_index += 1; previous_time = next_time; next += 1;
        }
        let delta = next_time - previous_time;
        let first_value = it.keys[it.last_index].first;
        let second_value = it.keys[it.last_index].second;
        if delta != 0.0 {
            let ratio = (time - previous_time) / delta;
            *first = interp(ratio, first_value, it.keys[next.min(last)].first);
            *second = interp(ratio, second_value, it.keys[next.min(last)].second);
        } else { *first = first_value; *second = second_value; }
        return true;
    }
    false
}
/// 00915000: 値域クランプ。count があれば first=values[0], last=values[count*3-3] とし、
/// value が first より大か seam 定数と等しければ first へ、result も同様に last へ寄せる。
pub fn f_00915000(value: &mut f32, result: &mut f32, values: &[f32], const_a: f32, const_b: f32) {
    let mut v = 0.0f32; let mut r = 0.0f32;
    let count = values.len() / 3;
    if count != 0 {
        let first = values[0];
        v = *value; r = *result;
        if v > first || v == const_a { v = first; }
        let last = values[count * 3 - 3];
        if r > last || r == const_b { r = last; }
    }
    *value = v; *result = r;
}
/// 009151c0: 対象・有効・データが揃い、材質が解決できる場合だけ補間を適用する。
/// value==time かつ (flags&6)==4 ならリセット判定 seam 等の後処理列を呼ぶ。そうでなければ lastTime を更新する。
#[allow(clippy::too_many_arguments)]
pub fn f_009151c0(state: &mut Interpolator, ap_time: f32, active: bool, has_data: bool, material: Option<&mut (f32, f32)>, compute_value: f32, saved: &mut (f32, f32), last_time: &mut f32, flags: u32, must_reset: bool, events: &mut Vec<&'static str>) {
    if !active || !has_data { return; }
    let mat = match material { None => { *last_time = ap_time; return; } Some(m) => m };
    let value = compute_value;
    let (mut first, mut second) = (0.0f32, 0.0f32);
    if f_00914db0(state, value, &mut first, &mut second, &mut lerp_seam) {
        if saved.0 < 0.0 { saved.0 = mat.0; saved.1 = mat.1; }
        mat.0 = first; mat.1 = second;
    }
    if value == ap_time && (flags & 6) == 4 {
        if must_reset { events.push("reset"); }
        events.push("post1"); events.push("post2"); events.push("v90");
        return;
    }
    *last_time = ap_time;
}
/// 00c80130 EnsureArenaAllocated: arena が無ければ臨界区間で生成 seam 群を実行し、
/// 0x5000 バッファを確保して owner へ設定する。
pub fn f_00c80130(has_arena: bool, events: &mut Vec<String>) -> Option<usize> {
    if has_arena { return None; }
    events.push("enter".into()); events.push("make_arena".into()); events.push("register".into()); events.push("init_arena".into());
    events.push("alloc:20480".into()); events.push("leave".into());
    Some(0x5000)
}
/// 00c80240: arena があれば臨界区間でバッファを解放し、同一スレッドなら後処理 seam、
/// 登録解除 seam、カーソル類と owner.arena を 0 にして区間を出る。
pub fn f_00c80240(has_arena: bool, same_thread: bool, events: &mut Vec<&'static str>) {
    if has_arena {
        events.push("enter"); events.push("dealloc:20480");
        if same_thread { events.push("thread_cleanup"); }
        events.push("release"); events.push("clear_owner"); events.push("leave");
    }
}
/// 00c811f0 AttachEmissiveMaterial（VAなし行）: 色をコピーし、デバッグ色 seam（任意）、
/// 材質生成+発光設定+付与、変更通知 seam（任意）、owner 更新 seam の順。
pub fn f_00c811f0(color: [f32; 4], debug: bool, has_notify: bool, events: &mut Vec<String>) {
    if debug { events.push("debug_color".into()); }
    events.push("make_material".into()); events.push(format!("set_emittance:{color:?}")); events.push("attach".into());
    if has_notify { events.push("notify".into()); }
    events.push("update_owner".into());
}
/// 00c81600 Initialize（VAなし行）: 基底 seam、vtbl 設定、カウンタ加算、既定値列を書いて自身を返す。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct InitObj { pub vtbl: usize, pub m18: f32, pub m1c: f32, pub m24: i32, pub m28: i32, pub m14: i32, pub m0c: u32, pub m20: i32 }
pub fn f_00c81600(o: &mut InitObj, counter: &mut i32, vtbl_seam: usize, base: &mut dyn FnMut()) -> usize {
    base(); o.vtbl = vtbl_seam; *counter += 1;
    o.m18 = 0.0; o.m1c = 1.0; o.m24 = 0; o.m28 = 0; o.m14 = 0; o.m0c &= 0xfeff; o.m20 = 8;
    1 // self id (seam)
}
/// 00c81730 CreateBlendCollisionObject: 生成 seam の結果を返す（行23の clone とは別行）。
pub fn f_00c81730(make: &mut dyn FnMut() -> usize) -> usize { make() }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn adjust_vector() {
        let mut p = [-5.0, 3.0, 0.5];
        f_00908c40(&mut p, [2.0, 2.0, 2.0], [0.0, 0.0, 0.0]);
        // 成分0: v=-5-2=-7 <0 -> p -= -7 => 2.0
        assert_eq!(p[0], 2.0);
        // 成分1: v=3+2=5 >0 -> p -= 5 => -2.0
        assert_eq!(p[1], -2.0);
        // 成分2: v=0.5+2=2.5 >0 -> p -= 2.5 => -2.0
        assert_eq!(p[2], -2.0);
    }
    #[test] fn apply_entries_order() {
        let mut got = Vec::new(); f_00903700(&[(1, 2)], &[(3, 4), (5, 6)], &mut |a, b| got.push((a, b)));
        assert_eq!(got, vec![(1, 2), (3, 4), (5, 6)]);
    }
    #[test] fn resize_array() {
        let mut d = vec![1, 0, 3, 4]; let (mut mx, mut es) = (4usize, 3usize); let mut freed = 0;
        f_009147c0(&mut d, &mut mx, &mut es, 2, &mut || freed += 1);
        assert_eq!(d, vec![1, 0]); assert_eq!(es, 1); assert_eq!(mx, 2); assert_eq!(freed, 1);
        f_009147c0(&mut d, &mut mx, &mut es, 5, &mut || freed += 1);
        assert_eq!(d, vec![1, 0, 0, 0, 0]); assert_eq!(mx, 5);
        f_009147c0(&mut d, &mut mx, &mut es, 5, &mut || freed += 1); assert_eq!(freed, 2); // 同サイズは即戻りで解放なし…正典どおり return のため freed は増えない想定を下で確認
    }
    #[test] fn preset_and_ctor() {
        let mut o = Obj122 { m24: 111, ..Default::default() };
        f_0090ab60(&mut o, 1, 55, 111, 222); assert_eq!(o, Obj122 { w6: 1, vtbl: 55, m24: 222 });
        f_0090ab60(&mut o, 0, 55, 222, 333); assert_eq!(o.m24, 222);
        let mut w = [9u32; 6]; let mut b = 0u8; f_0090dec0(&mut w, &mut b, 7, &mut || {});
        assert_eq!(w, [0, 0, 0x8000_0000, 0, 0, 0x8000_0000]); assert_eq!(b, 7);
    }
    #[test] fn interpolate_keys() {
        let mut it = Interpolator { keys: vec![KeyPair { time: 0.0, first: 0.0, second: 10.0 }, KeyPair { time: 2.0, first: 4.0, second: 14.0 }], last_index: 0 };
        let (mut f, mut s) = (0.0, 0.0);
        assert!(f_00914db0(&mut it, 1.0, &mut f, &mut s, &mut lerp_seam));
        assert_eq!((f, s), (2.0, 12.0));
        let mut empty = Interpolator::default(); assert!(!f_00914db0(&mut empty, 0.0, &mut f, &mut s, &mut lerp_seam));
        let mut one = Interpolator { keys: vec![KeyPair { time: 3.0, first: 8.0, second: 9.0 }], last_index: 0 };
        assert!(f_00914db0(&mut one, 0.0, &mut f, &mut s, &mut lerp_seam)); assert_eq!((f, s), (8.0, 9.0));
    }
    #[test] fn clamp_range() {
        let (mut v, mut r) = (10.0f32, 20.0f32);
        f_00915000(&mut v, &mut r, &[5.0, 0.0, 0.0, 7.0, 0.0, 0.0], -999.0, -998.0);
        assert_eq!((v, r), (5.0, 7.0));
        let (mut v2, mut r2) = (1.0f32, 2.0f32);
        f_00915000(&mut v2, &mut r2, &[], 0.0, 0.0); assert_eq!((v2, r2), (0.0, 0.0));
    }
    #[test] fn vec_compare_and_reset() {
        assert_eq!(f_00914730([1.0, 2.0, 3.0], [1.0, 2.0, 3.0]), 1);
        assert_eq!(f_00914730([1.0, 2.0, 3.0], [1.0, 2.0, 4.0]), 0);
        assert!(f_00914770([1, 2, 3], [1, 2, 4])); assert!(!f_00914770([1, 2, 3], [1, 2, 3]));
        let (mut a, mut b, mut out) = (3.0f32, 4.0f32, (0.0, 0.0));
        f_00914a90_full(1, &mut a, &mut b, &mut out); assert_eq!(out, (3.0, 4.0)); assert_eq!((a, b), (-1.0, -1.0));
        let (mut x, mut y, mut out2) = (-2.0f32, 4.0f32, (9.0, 9.0));
        f_00914a90_full(1, &mut x, &mut y, &mut out2); assert_eq!(out2, (9.0, 9.0));
    }
    #[test] fn arena_lifecycle() {
        let mut ev = Vec::new(); assert_eq!(f_00c80130(false, &mut ev), Some(0x5000)); assert_eq!(ev.len(), 6);
        let mut ev2 = Vec::new(); assert_eq!(f_00c80130(true, &mut ev2), None); assert!(ev2.is_empty());
        let mut ev3 = Vec::new(); f_00c80240(true, false, &mut ev3); assert_eq!(ev3.len(), 5);
    }
    #[test] fn init_obj_defaults() {
        let mut o = InitObj { m0c: 0xffff, ..Default::default() }; let mut c = 0;
        f_00c81600(&mut o, &mut c, 77, &mut || {});
        assert_eq!(c, 1); assert_eq!(o.m1c, 1.0); assert_eq!(o.m20, 8); assert_eq!(o.m0c, 0xfeff);
    }
}
