//! 小規模な物理・状態関数群（台帳 G023 トレース準拠）。
use crate::b095_common::*;

/// キーフレームチャンネル（VA 008c80d0 の配置）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ChanA {
    pub w0a: u16,
    pub f14: i32,
    pub f24: i32,
    pub b1d: u8,
}

/// VA 008c80d0: a と b が両方非零なら (b, a, c, table[c]) を格納、さもなくば全て 0。
/// table は原典の型バイト表（アドレス束縛のため seam 引数）。
pub fn f_008c80d0(s: &mut ChanA, a: i32, b: i32, c: i32, table: &[u8]) {
    if a != 0 && b != 0 {
        s.w0a = b as u16;
        s.f24 = a;
        s.f14 = c;
        s.b1d = table[c as usize];
    } else {
        s.w0a = 0;
        s.f24 = 0;
        s.f14 = 0;
        s.b1d = 0;
    }
}

/// キーフレームチャンネル（VA 008c8110 の配置。代入順が 80d0 と違う点に注意）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ChanB {
    pub w0c: u16,
    pub f18: i32,
    pub f28: i32,
    pub b1e: u8,
}

/// VA 008c8110: 同形だが代入順は w0c, f28, b1e, f18（else 側も順序が違う）。
pub fn f_008c8110(s: &mut ChanB, a: i32, b: i32, c: i32, table: &[u8]) {
    if a != 0 && b != 0 {
        s.w0c = b as u16;
        s.f28 = a;
        s.b1e = table[c as usize];
        s.f18 = c;
    } else {
        s.w0c = 0;
        s.f28 = 0;
        s.b1e = 0;
        s.f18 = 0;
    }
}

/// VA 008d3eb0: 格納ベクトルに定数 6.999040126800537 を掛けて返す（x=a*s, y=b*s, z=s*c の順）。
pub fn f_008d3eb0(a: f64, b: f64, c: f64) -> [f64; 3] {
    let scale: f64 = 6.999040126800537;
    [a * scale, b * scale, scale * c]
}

/// VA 008d9060: 入力ベクトルに 0.1428767293691635 を掛け、位置差分適用 seam へ渡す。
pub fn f_008d9060(input: &V4, apply: &mut dyn FnMut(&V4)) {
    let k: f64 = 0.1428767293691635;
    let value = V4::new(
        (input.x as f64 * k) as f32,
        (input.y as f64 * k) as f32,
        (input.z as f64 * k) as f32,
        input.w,
    );
    apply(&value);
}

/// 剛体（速度読み出し seam 用）。
pub struct BodyVel {
    pub lin: V4,
    pub ang: V4,
    pub present: bool,
    pub inner_present: bool,
    pub set_lin_calls: Vec<V4>,
    pub set_ang_calls: Vec<V4>,
}

/// VA 008d2480: 線形・角速度が零ベクトルから 0.001f 以内でなければ零ベクトル setter を呼ぶ。
pub fn f_008d2480(body: &mut Option<BodyVel>) {
    if let Some(b) = body.as_mut() {
        if b.present {
            let eps = V4::new(0.001, 0.001, 0.001, 0.001);
            let lin = if b.inner_present { b.lin } else { ZERO4 };
            if !all_near3(&lin, &ZERO4, &eps) {
                b.set_lin_calls.push(ZERO4);
            }
            let ang = if b.inner_present { b.ang } else { ZERO4 };
            if !all_near3(&ang, &ZERO4, &eps) {
                b.set_ang_calls.push(ZERO4);
            }
        }
    }
}

/// VA 008d3f20: ガードが非零のとき、存在する要素へだけ、非零の値を vtable スロット seam へ送る。
pub fn f_008d3f20(guard: bool, present: &[bool], value: f32, call: &mut dyn FnMut(usize, f32)) {
    if !guard {
        return;
    }
    for (i, p) in present.iter().enumerate() {
        if *p && value != 0.0 {
            call(i, value);
        }
    }
}

/// VA 008da580: サブオブジェクトの種別が 6 か 7 か（不在なら true）。
pub fn f_008da580(sub_kind: Option<i32>) -> bool {
    let mut result = true;
    if let Some(kind) = sub_kind {
        result = kind == 6 || kind == 7;
    }
    result
}

/// VA 008dd0c0: 種別フィールドが 7 か 6 なら true を out に書く。
pub fn f_008dd0c0<'a>(unk_d8: i32, out: &'a mut bool) -> &'a mut bool {
    *out = unk_d8 == 7 || unk_d8 == 6;
    out
}

/// VA 008db440: アクティブ状態セッター。frozen なら前値を維持し、
/// 立ち下がり (前=1, 後=0) で dirty=1。
#[derive(Clone, Copy, Debug, Default)]
pub struct ActiveState {
    pub active: u8,
    pub enabled: bool,
    pub frozen: bool,
    pub dirty: u8,
}

/// VA 008db440 本体。
pub fn f_008db440(s: &mut ActiveState, requested: bool) {
    let previous = s.active;
    let state: u8 = if !s.frozen {
        if s.enabled && requested { 1 } else { 0 }
    } else {
        previous
    };
    s.active = state;
    if previous != 0 && s.active == 0 {
        s.dirty = 1;
    }
}

/// VA 008dafb0: イベント種別 30 で count++ し、enabled なら零ベクトルを seam へ送る。
#[derive(Clone, Copy, Debug, Default)]
pub struct C8Receiver {
    pub count: i32,
    pub enabled: bool,
}

/// VA 008dafb0 本体。event_flags は info->flags。
pub fn f_008dafb0(r: &mut C8Receiver, event_flags: u32, push_zero: &mut dyn FnMut(V4)) {
    if (event_flags & 0x7f) == 30 {
        r.count += 1;
        if r.enabled {
            push_zero(ZERO4);
        }
    }
}

/// VA 008daff0: イベント種別 30 で count を 0 未満にならないよう減らす。
pub fn f_008daff0(r: &mut C8Receiver, event_flags: u32) {
    if (event_flags & 0x7f) == 30 {
        if r.count > 0 {
            r.count -= 1;
        }
    }
}

/// VA 008db020 の平均更新: センチネル 1.175494351e-38F なら置換、さもなくば (f+t)*0.5。
pub fn avg_update(f: &mut f32, t: f32) {
    if *f == 1.175494351e-38_f32 {
        *f = t;
    } else {
        let s = *f + t;
        *f = s * 0.5;
    }
}

/// VA 008db020: 4 アンカーへの平面二乗距離で近い方（0/1 組と 2/3 組）の m50 を b[2] で平均更新。
pub fn f_008db020(anchors: &[V4; 4], b: &[f32; 3], m50: &mut [f32; 4]) {
    let mut d = [V4::default(); 4];
    for k in 0..4 {
        d[k].x = b[0] - anchors[k].x;
        d[k].y = b[1] - anchors[k].y;
        d[k].z = 0.0;
    }
    let l0 = d[0].length_squared3();
    let l1 = d[1].length_squared3();
    let i = if l0 < l1 { 0 } else { 1 };
    avg_update(&mut m50[i], b[2]);
    let l2 = d[2].x * d[2].x + d[2].y * d[2].y + d[2].z * d[2].z;
    let l3 = d[3].length_squared3();
    let i = if l2 < l3 { 2 } else { 3 };
    avg_update(&mut m50[i], b[2]);
}

/// VA 008db1a0: a1 のベクトルが零に近ければ何もしない。そうでなければ
/// 水平単位方向×a1 ベクトル（成分ごと）を a2 のベクトルへ加算する。
/// get/set は seam。
pub fn f_008db1a0(a1_vec: V4, dir_in: V4, a2_vec: V4) -> Option<V4> {
    let mut d = V4::new(
        (a1_vec.x - ZERO4.x).abs(),
        (a1_vec.y - ZERO4.y).abs(),
        (a1_vec.z - ZERO4.z).abs(),
        (a1_vec.w - ZERO4.w).abs(),
    );
    let _ = &mut d;
    let m: u32 = (if d.x <= 0.01 { 8 } else { 0 })
        | (if d.y <= 0.01 { 4 } else { 0 })
        | (if d.z <= 0.01 { 2 } else { 0 })
        | (if d.w <= 0.01 { 1 } else { 0 });
    if (m & 0xe) == 0xe {
        return None;
    }
    let mut n = dir_in;
    n.z = 0.0;
    let l2 = n.length_squared3();
    let inv = if l2 != 0.0 { 1.0 / l2.sqrt() } else { 0.0 };
    n.x *= inv;
    n.y *= inv;
    n.z *= inv;
    n.w *= inv;
    let mut v = a1_vec;
    v.z = 0.0;
    n.x *= v.x;
    n.y *= v.y;
    n.z *= v.z;
    n.w *= v.w;
    let mut out = a2_vec;
    out.x += n.x;
    out.y += n.y;
    out.z += n.z;
    out.w += n.w;
    Some(out)
}

/// VA 008d3ee0: 有効化トグル。node の owner を enabled なら自己、さもなくば 0 にし、状態 seam を呼ぶ。
pub fn f_008d3ee0(self_present: bool, node_owner: &mut Option<bool>, enabled: bool, forward: &mut dyn FnMut(bool)) {
    if self_present {
        if node_owner.is_some() {
            *node_owner = Some(enabled);
        }
    }
    forward(enabled);
}

/// VA 008d5ac0: 状態クエリ。link の state が active なら count++、result.active は常に false。
#[derive(Clone, Copy, Debug, Default)]
pub struct QueryResult {
    pub count: u32,
    pub active: bool,
}

/// VA 008d5ac0 本体。state_active は (object, link) 解決後の seam 結果。
pub fn f_008d5ac0(has_object: bool, has_link: bool, state_active: Option<bool>, result: &mut QueryResult) {
    if has_object && has_link {
        let active = state_active.unwrap_or(false);
        if active {
            result.count += 1;
        }
        result.active = false;
    }
}

/// VA 008d5b00: メッセージ駆動の状態フィールド更新。下位7ビットを kind に置換する条件分岐。
/// 戻り値: (新しい data word を書くか, notify を呼ぶか, 書く値)。
pub fn f_008d5b00(flags: u32, kind: u32, expected: u32, has_data: bool) -> (bool, bool, u32) {
    let cur = flags & 0x7f;
    if kind == cur {
        return (false, false, flags);
    }
    if expected != 0 && expected != cur {
        return (false, false, flags);
    }
    let merged = ((flags ^ kind) & 0x7f) ^ flags;
    (has_data, true, merged)
}

/// VA 008d5b70: 状態バイトが不在か 7 なら action 6 を実行する。
pub fn f_008d5b70(a_present: bool, b_present: bool, c_present: bool, state_byte: u8, run: &mut dyn FnMut(i32)) {
    if a_present && b_present {
        let flag: i32 = if c_present { state_byte as i32 } else { 0 };
        if !c_present || flag == 7 {
            run(6);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chan_setters() {
        let table: [u8; 8] = [10, 11, 12, 13, 14, 15, 16, 17];
        let mut a = ChanA::default();
        f_008c80d0(&mut a, 5, 7, 2, &table);
        assert_eq!(a, ChanA { w0a: 7, f14: 2, f24: 5, b1d: 12 });
        f_008c80d0(&mut a, 0, 7, 2, &table);
        assert_eq!(a, ChanA::default());
        let mut b = ChanB::default();
        f_008c8110(&mut b, 5, 7, 3, &table);
        assert_eq!(b, ChanB { w0c: 7, f18: 3, f28: 5, b1e: 13 });
        f_008c8110(&mut b, 5, 0, 3, &table);
        assert_eq!(b, ChanB::default());
    }
    #[test]
    fn scale_getter() {
        let r = f_008d3eb0(1.0, 2.0, 3.0);
        assert!((r[0] - 6.999040126800537).abs() < 1e-12);
        assert!((r[1] - 13.998080253601074).abs() < 1e-12);
        assert!((r[2] - 20.99712038040161).abs() < 1e-12);
    }
    #[test]
    fn scale_feed() {
        let mut got = None;
        f_008d9060(&V4::new(6.999040126800537_f32, 0.0, 0.0, 0.0), &mut |v| got = Some(*v));
        let g = got.unwrap();
        assert!((g.x - 1.0).abs() < 1e-5);
    }
    #[test]
    fn vel_snap() {
        let mut b = Some(BodyVel { lin: V4::new(1.0, 0.0, 0.0, 0.0), ang: ZERO4, present: true, inner_present: true, set_lin_calls: vec![], set_ang_calls: vec![] });
        f_008d2480(&mut b);
        let b = b.unwrap();
        assert_eq!(b.set_lin_calls.len(), 1);
        assert_eq!(b.set_ang_calls.len(), 0);
        let mut none: Option<BodyVel> = None;
        f_008d2480(&mut none);
    }
    #[test]
    fn kind_preds() {
        assert!(f_008da580(Some(6)));
        assert!(f_008da580(Some(7)));
        assert!(!f_008da580(Some(5)));
        assert!(f_008da580(None));
        let mut o = false;
        f_008dd0c0(6, &mut o);
        assert!(o);
        f_008dd0c0(1, &mut o);
        assert!(!o);
    }
    #[test]
    fn active_setter() {
        let mut s = ActiveState { active: 1, enabled: true, frozen: false, dirty: 0 };
        f_008db440(&mut s, false);
        assert_eq!(s.active, 0);
        assert_eq!(s.dirty, 1);
        let mut s2 = ActiveState { active: 1, enabled: true, frozen: true, dirty: 0 };
        f_008db440(&mut s2, false);
        assert_eq!(s2.active, 1);
        assert_eq!(s2.dirty, 0);
    }
    #[test]
    fn c8_pair() {
        let mut r = C8Receiver::default();
        let mut pushes = 0;
        f_008dafb0(&mut r, 30, &mut |_| pushes += 1);
        assert_eq!(r.count, 1);
        assert_eq!(pushes, 0);
        r.enabled = true;
        f_008dafb0(&mut r, 30 | 0x80, &mut |_| pushes += 1);
        assert_eq!(r.count, 2);
        assert_eq!(pushes, 1);
        f_008daff0(&mut r, 30);
        f_008daff0(&mut r, 30);
        f_008daff0(&mut r, 30);
        assert_eq!(r.count, 0);
    }
    #[test]
    fn avg_pair() {
        let anchors = [V4::new(0.0, 0.0, 0.0, 0.0), V4::new(10.0, 0.0, 0.0, 0.0), V4::new(0.0, 10.0, 0.0, 0.0), V4::new(10.0, 10.0, 0.0, 0.0)];
        let mut m = [1.175494351e-38_f32; 4];
        f_008db020(&anchors, &[1.0, 0.0, 42.0], &mut m);
        assert_eq!(m[0], 42.0);
        assert_eq!(m[2], 42.0);
        f_008db020(&anchors, &[1.0, 0.0, 10.0], &mut m);
        assert_eq!(m[0], 26.0);
    }
    #[test]
    fn dir_accum() {
        assert!(f_008db1a0(V4::new(0.001, 0.0, 0.0, 0.0), V4::new(1.0, 0.0, 0.0, 0.0), ZERO4).is_none());
        let r = f_008db1a0(V4::new(2.0, 0.0, 0.0, 0.0), V4::new(1.0, 0.0, 0.0, 0.0), ZERO4).unwrap();
        assert_eq!(r, V4::new(2.0, 0.0, 0.0, 0.0));
    }
    #[test]
    fn msg_update() {
        let (w, n, v) = f_008d5b00(0x100, 5, 0, true);
        assert!(w && n && v == 0x105);
        let (w2, n2, _) = f_008d5b00(0x105, 5, 0, true);
        assert!(!w2 && !n2);
        let (w3, n3, _) = f_008d5b00(0x100, 5, 3, true);
        assert!(!w3 && !n3);
    }
    #[test]
    fn state_trigger() {
        let mut runs = vec![];
        f_008d5b70(true, true, true, 7, &mut |a| runs.push(a));
        f_008d5b70(true, true, true, 3, &mut |a| runs.push(a));
        f_008d5b70(true, true, false, 0, &mut |a| runs.push(a));
        assert_eq!(runs, vec![6, 6]);
    }
}
