//! REATK-R5: 原典ファイル f3blk_00660000 系のうちスライダ同期 9 行の下書き。
//! 根拠: f3_decomp の各本体。大域値は GLOBALS-SPEC の表現形 (ゼロ初期化状態は
//! 所有構造体のフィールド) で着地させた。丸め変換の呼び先は named seam。

/// メニュー状態 (大域ポインタ origin 0x010770ac のモデル)。
#[derive(Clone, Copy)]
pub struct MenuState {
    /// ポインタが非ヌルか
    pub present: bool,
    /// オフセット 0x1a0 のフラグ
    pub flags: u32,
}
impl MenuState {
    /// ビット5が有効か
    pub fn active(&self) -> bool { self.present && ((self.flags >> 5) & 1) == 1 }
}

/// スライダ系レコード共通形 (オフセット 0x14/0x18 の値と 0x20 の件数)。
#[derive(Clone, Copy, Default)]
pub struct SliderRec {
    /// オフセット 0x14 の値 (現在位置)
    pub v14: i32,
    /// オフセット 0x18 の値 (副位置)
    pub v18: i32,
    /// オフセット 0x20 の件数
    pub count: u32,
}

fn frac(v: i32, count: u32) -> f32 { v as f32 / count.wrapping_sub(1) as f32 }
fn last(count: u32) -> f32 { count.wrapping_sub(1) as f32 }
fn scaled(clamp: &mut dyn FnMut(f32, f32) -> f32, cur: f32, lo: f32, range: f64, n: f32) -> i32 {
    clamp((((cur - lo) as f64 / range) * n as f64) as f32, 1.0) as i32
}

/// 00679cb0 の大域群。
#[derive(Clone, Copy, Default)]
pub struct G79cb0 {
    /// origin 0x010717d4
    pub lo: f32,
    /// origin 0x010717fc
    pub hi: f32,
    /// origin 0x01071780
    pub current: f32,
    /// origin 0x010717f0
    pub secondary: f32,
}
/// 同期 00679cb0: 有効時は比から大域 current を書く。無効時は逆変換で
/// v14/v18 を書く。
pub fn sync_79cb0(menu: &MenuState, g: &mut G79cb0, d: &mut SliderRec, clamp: &mut dyn FnMut(f32, f32) -> f32) {
    let (lo, hi) = (g.lo, g.hi);
    if menu.active() {
        let ratio = d.v14 as f32 / (d.count.wrapping_sub(1) as u32) as f32;
        g.current = lo + (hi - lo) * ratio;
    } else {
        let range = hi as f64 - lo as f64;
        let n = last(d.count);
        d.v14 = scaled(clamp, g.current, lo, range, n);
        d.v18 = scaled(clamp, g.secondary, lo, range, n);
    }
}

/// 00679dd0 の大域群。
#[derive(Clone, Copy, Default)]
pub struct G79dd0 {
    /// origin 0x0106f7bc
    pub lo: f32,
    /// origin 0x0106f6e0
    pub hi: f32,
    /// origin 0x0106fa88
    pub value: f32,
    /// origin 0x0116f23c
    pub out2: f32,
    /// origin 0x0116f240
    pub out3: f32,
    /// origin 0x0106f928 (out3 への加算分)
    pub add: f32,
    /// origin 0x0106f7a0
    pub other: f32,
}
/// 同期 00679dd0。
pub fn sync_79dd0(menu: &MenuState, g: &mut G79dd0, d: &mut SliderRec, clamp: &mut dyn FnMut(f32, f32) -> f32) {
    let (lo, hi) = (g.lo, g.hi);
    if menu.active() {
        let t = frac(d.v14, d.count);
        let v = (hi - lo) * t + lo;
        g.value = v;
        g.out2 = v;
        g.out3 = v + g.add;
        return;
    }
    let range = hi as f64 - lo as f64;
    let n = last(d.count);
    d.v14 = scaled(clamp, g.value, lo, range, n);
    d.v18 = scaled(clamp, g.other, lo, range, n);
}

/// 00679f10 の大域群。
#[derive(Clone, Copy, Default)]
pub struct G79f10 {
    /// origin 0x0106f7d4
    pub min: f32,
    /// origin 0x0106fa10
    pub max: f32,
    /// origin 0x0106fc50
    pub value: f32,
    /// origin 0x0116f234
    pub out2: f32,
    /// origin 0x0116f238
    pub out3: f32,
    /// origin 0x0106fbd0
    pub add: f32,
    /// origin 0x0106f970
    pub other: f32,
}
/// 同期 00679f10。
pub fn sync_79f10(menu: &MenuState, g: &mut G79f10, d: &mut SliderRec, clamp: &mut dyn FnMut(f32, f32) -> f32) {
    let (min, max) = (g.min, g.max);
    if menu.active() {
        let v = (max - min) * frac(d.v14, d.count) + min;
        g.value = v;
        g.out2 = v;
        g.out3 = v + g.add;
        return;
    }
    let range = max as f64 - min as f64;
    let n = last(d.count);
    d.v14 = scaled(clamp, g.value, min, range, n);
    d.v18 = scaled(clamp, g.other, min, range, n);
}

/// 0067a050 の大域群。
#[derive(Clone, Copy, Default)]
pub struct GA050 {
    /// origin 0x0106f964
    pub low: f32,
    /// origin 0x0106f6f8
    pub high: f32,
    /// origin 0x0106fab8
    pub value: f32,
    /// origin 0x0116f244
    pub out2: f32,
    /// origin 0x0116f248
    pub out3: f32,
    /// origin 0x0106fb54
    pub add: f32,
    /// origin 0x0106f9b8
    pub other: f32,
}
/// 同期 0067a050。無効時の丸め+変換は対の呼び先のため seam は
/// (値, 上限) -> i32 の形で受ける (named seam: clamp-convert-pair)。
pub fn sync_a050(menu: &MenuState, g: &mut GA050, d: &mut SliderRec, clamp_convert: &mut dyn FnMut(f32, f32) -> i32) {
    let (low, high) = (g.low, g.high);
    if menu.active() {
        let value = low + (high - low) * frac(d.v14, d.count);
        g.value = value;
        g.out2 = value;
        g.out3 = value + g.add;
        return;
    }
    let range = high as f64 - low as f64;
    let n = last(d.count);
    d.v14 = clamp_convert((((g.value - low) as f64 / range) * n as f64) as f32, 1.0);
    d.v18 = clamp_convert((((g.other - low) as f64 / range) * n as f64) as f32, 1.0);
}

/// 0067a190 の大域群。
#[derive(Clone, Copy, Default)]
pub struct GA190 {
    /// origin 0x0107588c
    pub a: f32,
    /// origin 0x010758b0
    pub b: f32,
    /// origin 0x010758e4
    pub current: f32,
    /// origin 0x010758cc
    pub other: f32,
}
/// 同期 0067a190。無効時は丸め結果を変換 seam で読み戻す (a050 と同じ対)。
pub fn sync_a190(menu: &MenuState, g: &mut GA190, d: &mut SliderRec, clamp_convert: &mut dyn FnMut(f32, f32) -> i32) {
    let (a, b) = (g.a, g.b);
    if menu.active() {
        g.current = a + (b - a) * frac(d.v14, d.count);
        return;
    }
    let diff = b as f64 - a as f64;
    let n = last(d.count);
    d.v14 = clamp_convert((((g.current - a) as f64 / diff) * n as f64) as f32, 1.0);
    d.v18 = clamp_convert((((g.other - a) as f64 / diff) * n as f64) as f32, 1.0);
}

/// 0067a2b0 の大域群。
#[derive(Clone, Copy, Default)]
pub struct GA2b0 {
    /// origin 0x010758f0
    pub lo: f32,
    /// origin 0x010758d8
    pub hi: f32,
    /// origin 0x0107593c
    pub current: f32,
    /// origin 0x01075924
    pub step_src: f32,
}
/// 同期 0067a2b0。
pub fn sync_a2b0(menu: &MenuState, g: &mut GA2b0, d: &mut SliderRec, clamp: &mut dyn FnMut(f32, f32) -> f32) {
    let (lo, hi) = (g.lo, g.hi);
    if menu.active() {
        g.current = lo + (hi - lo) * frac(d.v14, d.count);
    } else {
        let range = hi as f64 - lo as f64;
        let n = last(d.count);
        d.v14 = scaled(clamp, g.current, lo, range, n);
        d.v18 = scaled(clamp, g.step_src, lo, range, n);
    }
}

/// 0067a3d0 の大域群。
#[derive(Clone, Copy, Default)]
pub struct GA3d0 {
    /// origin 0x0107bce0
    pub value: f32,
}
/// 同期 0067a3d0。尺度 0.0095 / 偏り 0.0005 は本体の定数。
pub fn sync_a3d0(menu: &MenuState, g: &mut GA3d0, d: &mut SliderRec, clamp: &mut dyn FnMut(f32, f32) -> f32) {
    let scale = 0.0095f32 as f64;
    let bias = 0.0005f32 as f64;
    if menu.active() {
        let fraction = d.v14 as f32 / d.count.wrapping_sub(1) as f32;
        g.value = (fraction as f64 * scale + bias) as f32;
        return;
    }
    let range = last(d.count);
    d.v14 = clamp(((g.value as f64 - bias) / scale) as f32 * range, 1.0) as i32;
    let increment = range as f64 * 0.15789475f32 as f64;
    d.v18 = clamp(increment as f32, 1.0) as i32;
}

/// 0067b2e0 の大域群。
#[derive(Clone, Copy, Default)]
pub struct GB2e0 {
    /// origin 0x01076358
    pub value: f32,
}
/// オプション用レコード。
#[derive(Clone, Copy, Default)]
pub struct OptionRec {
    /// 現在値
    pub current_value: i32,
    /// 保留値
    pub pending_value: i32,
    /// 件数
    pub count: u32,
}
/// 同期 0067b2e0。有効時は大域へ書き、メニューフラグに 0x40 を立てる。
pub fn sync_b2e0(menu: &mut MenuState, g: &mut GB2e0, o: &mut OptionRec, clamp: &mut dyn FnMut(f32, f32) -> f32) {
    if menu.active() {
        g.value = o.current_value as f32 / o.count.wrapping_sub(1) as f32;
        menu.flags |= 0x40;
        return;
    }
    let n = last(o.count);
    o.current_value = clamp(n * g.value, 1.0) as i32;
    o.pending_value = clamp(n, 1.0) as i32;
}

/// 0067b400 の大域群。
#[derive(Clone, Copy, Default)]
pub struct GB400 {
    /// origin 0x010770e8
    pub min: f32,
    /// origin 0x010770cc
    pub max: f32,
    /// origin 0x01067b00
    pub value: f32,
    /// origin 0x0106cd4c
    pub out2: f32,
    /// origin 0x010771b8
    pub other: f32,
}
/// 同期 0067b400。
pub fn sync_b400(menu: &MenuState, g: &mut GB400, d: &mut SliderRec, clamp: &mut dyn FnMut(f32, f32) -> f32) {
    let (min, max) = (g.min, g.max);
    if menu.active() {
        let v = (max - min) * frac(d.v14, d.count) + min;
        g.value = v;
        g.out2 = v;
        return;
    }
    let range = max as f64 - min as f64;
    let n = last(d.count);
    d.v14 = scaled(clamp, g.value, min, range, n);
    d.v18 = scaled(clamp, g.other, min, range, n);
}

/// 0067b530 の大域群。
#[derive(Clone, Copy, Default)]
pub struct GB530 {
    /// origin 0x0107717c
    pub lo: f32,
    /// origin 0x010771a4
    pub hi: f32,
    /// origin 0x01067afc
    pub value: f32,
    /// origin 0x0106cbe0
    pub out2: f32,
    /// origin 0x01077150
    pub other: f32,
}
/// 同期 0067b530。
pub fn sync_b530(menu: &MenuState, g: &mut GB530, d: &mut SliderRec, clamp: &mut dyn FnMut(f32, f32) -> f32) {
    let (lo, hi) = (g.lo, g.hi);
    if menu.active() {
        let v = lo + (hi - lo) * frac(d.v14, d.count);
        g.value = v;
        g.out2 = v;
    } else {
        let range = hi as f64 - lo as f64;
        let n = last(d.count);
        d.v14 = scaled(clamp, g.value, lo, range, n);
        d.v18 = scaled(clamp, g.other, lo, range, n);
    }
}

/// 0067b660 の大域群。
#[derive(Clone, Copy, Default)]
pub struct GB660 {
    /// origin 0x010770f4
    pub min: f32,
    /// origin 0x01077124
    pub max: f32,
    /// origin 0x01067af8
    pub value: f32,
    /// origin 0x0106cc38
    pub out2: f32,
    /// origin 0x01077118
    pub other: f32,
}
/// 同期 0067b660。
pub fn sync_b660(menu: &MenuState, g: &mut GB660, d: &mut SliderRec, clamp: &mut dyn FnMut(f32, f32) -> f32) {
    let (min, max) = (g.min, g.max);
    if menu.active() {
        let v = (max - min) * frac(d.v14, d.count) + min;
        g.value = v;
        g.out2 = v;
        return;
    }
    let range = max as f64 - min as f64;
    let n = last(d.count);
    d.v14 = scaled(clamp, g.value, min, range, n);
    d.v18 = scaled(clamp, g.other, min, range, n);
}
