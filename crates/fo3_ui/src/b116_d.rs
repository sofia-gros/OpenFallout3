//! B116 下書き D: 減衰・矩形・周期運動 (台帳 G017 トレース準拠)

/// 00699810 の対象
pub struct Decay {
    pub unk50: f32,
    pub unk54: f32,
    pub unk4d: u8,
    pub unk58: f32,
    pub unk5c: f32,
}

// 00699810: value-=unk50; value>unk54 なら unk4d=0 で終了。以外 value=1-value/unk54, unk5c=value*unk58
pub fn decay_update(o: &mut Decay, value: f32) {
    let mut value = value - o.unk50;
    if value > o.unk54 {
        o.unk4d = 0;
        return;
    }
    value = 1.0 - value / o.unk54;
    o.unk5c = value * o.unk58;
}

/// 00697330 の矩形
#[derive(Clone, Copy)]
pub struct RectF {
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub bottom: f32,
}

/// 00697330 の対象
pub struct RectO {
    pub value: RectF,
}

// 00697330: 矩形をそのままコピー代入
pub fn set_rect(o: &mut RectO, value: &RectF) {
    o.value = *value;
}

/// 0069e7d0 の要素
pub struct EntryE {
    pub key: usize,
    pub obj: usize,
}

/// 0069e7d0 の対象
pub struct EntriesO {
    pub count: i32,
    pub current: i32,
    pub entries: Vec<EntryE>,
}

// 0069e7d0: 先頭から count 件の key/obj を 0 にし、count=0, current=-1
pub fn clear_entries(o: &mut EntriesO) {
    let mut i = 0;
    while i < o.count {
        o.entries[i as usize].key = 0;
        o.entries[i as usize].obj = 0;
        i += 1;
    }
    o.count = 0;
    o.current = -1;
}

/// 006997a0 の対象
pub struct Osc {
    pub active: bool,
    pub start: f32,
    pub duration: f32,
    pub amplitude: f32,
    pub frequency: f32,
    pub value: f32,
}

// 006997a0: time-=start; time>duration なら active=false で終了。
// 以外 value = sin(time*frequency) * amplitude * (1 - time/duration)
pub fn oscillate_update(o: &mut Osc, time: f32) {
    let time = time - o.start;
    if time > o.duration {
        o.active = false;
        return;
    }
    let phase = time * o.frequency;
    let wave = phase.sin();
    let fade = 1.0 - time / o.duration;
    o.value = wave * o.amplitude * fade;
}

/// 00697030 の対象
pub struct Shake {
    pub active: bool,
    pub start: f32,
    pub duration_x: f32,
    pub duration_y: f32,
    pub amplitude_x: f32,
    pub amplitude_y: f32,
    pub frequency_x: f32,
    pub frequency_y: f32,
    pub offset_x: f32,
    pub offset_y: f32,
}

/// 00697030 が触るグローバル群
pub struct ShakeGlobals {
    pub flag: bool,
    pub x: f32,
    pub y: f32,
}

// 00697030: t=time-start; 両 duration 超過なら active=false, グローバル flag=true, 両値 0 で終了。
// 以外 offsetX = sin(t*freqX)*ampX*(1-t/durX), offsetY = sin(freqY*t)*ampY*(1-t/durY)
pub fn shake_update(o: &mut Shake, time: f32, g: &mut ShakeGlobals) {
    let t = time - o.start;
    if t > o.duration_x && t > o.duration_y {
        o.active = false;
        g.flag = true;
        g.x = 0.0;
        g.y = 0.0;
        return;
    }
    let fade_x = 1.0 - t / o.duration_x;
    let fade_y = 1.0 - t / o.duration_y;
    let sx = (t * o.frequency_x).sin();
    o.offset_x = sx * o.amplitude_x * fade_x;
    let sy = (o.frequency_y * t).sin();
    o.offset_y = sy * o.amplitude_y * fade_y;
}

/// 00699930 の対象
pub struct Motion {
    pub x: f32,
    pub y: f32,
}

// 00699930: phase = c1*phase; phase = 2*callee(phase); x = c2*phase; y = phase*c3
// 定数 c1/c2/c3 と callee は未特定のためシーム (引数) として分離する
pub fn motion_phase(o: &mut Motion, phase: f32, c1: f32, c2: f32, c3: f32, callee: impl Fn(f32) -> f32) {
    let phase = c1 * phase;
    let phase = 2.0 * callee(phase);
    o.x = c2 * phase;
    o.y = phase * c3;
}
