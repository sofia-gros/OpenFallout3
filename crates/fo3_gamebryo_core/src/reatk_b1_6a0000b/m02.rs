//! 50–99行帯その2: サイズ計算・純粋な値計算。

/// 0x006b4730: (u16)(基底サイズ+4)。版>=0x37 で +5。
pub fn hit_record_size(base: u16, version: u8) -> u32 {
    let result = base.wrapping_add(4) as u32;
    if version < 0x37 {
        return result;
    }
    result + 5
}

/// 0x006b0620: (u16)(基底サイズ+20)。mode==1 で +4。版>=0x71 で +6 とノード毎 +5。
pub fn owner_record_size(base: u16, mode: u32, version: u8, node_count: usize) -> u32 {
    let mut size = base.wrapping_add(20) as u32;
    if mode == 1 {
        size += 4;
    }
    if version >= 0x71 {
        size += 6;
        for _ in 0..node_count {
            size += 5;
        }
    }
    size
}

/// 0x006b0560: 既定 1。unkAC==1 で 0、そうでなく (unk08>>5)&1 が立てば 0。
pub fn flag_predicate(unk_ac: u32, unk08: i32) -> u32 {
    let mut result: u32 = 1;
    if unk_ac == result {
        result = 0;
    } else {
        let shifted = (unk08 as u32) >> 5;
        if 1 & shifted != 0 {
            result = 0;
        }
    }
    result
}

/// 0x006a1980: サイズは 0x1c から。版>=0x2a で 0x1d にし、各エントリの (amount+1) を
/// u16 ラップで加算。版>=0x48 で +4、そうでなく >=0x41 で +1。
pub fn entries_total_size(version: u8, amounts: &[u16]) -> u16 {
    let mut size: u16 = 0x1c;
    if version >= 0x2a {
        size = 0x1d;
        for amount in amounts {
            size = size.wrapping_add(amount.wrapping_add(1));
        }
    }
    if version >= 0x48 {
        size = size.wrapping_add(4);
    } else if version >= 0x41 {
        size = size.wrapping_add(1);
    }
    size
}

/// 0x006a1730: (flags&0x180)==0x180、または scale==1.0 では何もしない。
/// bit8 が立てば unk20 *= scale、そうでなければ unk1c = max(conv(scale*unk1c), 1.0)。
/// (unk1c, unk20) を返す。
pub fn scale_effect_fields(
    flags: u32, scale: f32, unk1c: f32, unk20: f32, conv: impl Fn(f32) -> f32,
) -> (f32, f32) {
    let (mut a, mut b) = (unk1c, unk20);
    if (flags & 0x180) != 0x180 && scale != 1.0 {
        if (flags >> 8) & 1 != 0 {
            b *= scale;
        } else {
            let v = conv(scale * a);
            a = if v > 1.0 { v } else { 1.0 };
        }
    }
    (a, b)
}

/// 0x006b54e0 の粒子システム状態。
pub struct ParticleState {
    pub time_a: f32,
    pub time_b: f32,
    pub has_timer: bool,
    pub reset: bool,
    pub duration: f32,
    pub max_rate: f32,
    pub current_rate: f32,
    pub emitter_count: usize,
}

/// 0x006b54e0: elapsed は両タイマの大きい方（タイマ無しは0）。reset 時は elapsed=0 にし
/// 両タイマも 0 にする。elapsed<duration で比例レート、以上で最大レート。
/// 全エミッタへ現在レートで進める。
pub fn particle_update(state: &mut ParticleState, mut ev: impl FnMut(&str)) {
    let mut elapsed: f32 = 0.0;
    if state.has_timer {
        let a = state.time_a;
        let b = state.time_b;
        elapsed = if a > b { a } else { b };
    }
    if state.reset {
        elapsed = 0.0;
        state.time_a = 0.0;
        state.time_b = 0.0;
    }
    if elapsed < state.duration {
        state.current_rate = (elapsed / state.duration) * state.max_rate;
    } else {
        state.current_rate = state.max_rate;
    }
    for _ in 0..state.emitter_count {
        ev(&format!("adv:{}", state.current_rate));
    }
}

/// 0x006bc930: 基底構築の後テーブルを設定。value48 は override が -1 でなければその値、
/// -1 ならカテゴリが値を使う場合に item の値、そうでなければ -1。
/// duration 設定があれば unk1c = 1.0。(value48, unk1c) を返す。
pub fn construct_value_effect(
    override_value: i32, uses_value: bool, item_value: i32, sets_duration: bool,
    mut ev: impl FnMut(&str),
) -> (i32, f32) {
    ev("base");
    ev("table");
    let value48 = if override_value != -1 {
        override_value
    } else if uses_value {
        item_value
    } else {
        -1
    };
    let unk1c = if sets_duration { 1.0 } else { 0.0 };
    (value48, unk1c)
}

/// 0x006a6bb0: 基底処理の後、アクタ取得メソッドが真を返すときだけ
/// value = clamp(1 - 取得値/100, 0, 1) をそのメソッドの結果へ適用する。
/// メソッドは原典どおり2回呼ばれる（真偽判定と適用先取得）。
pub fn apply_resistance(
    _value_id: i32, method_ok: bool, get_value: f32, mut ev: impl FnMut(&str),
) {
    ev("base");
    if method_ok {
        let mut value = 1.0 - get_value / 100.0;
        if value < 0.0 {
            value = 0.0;
        } else if value > 1.0 {
            value = 1.0;
        }
        ev(&format!("apply:{}", value));
    }
}

/// 0x006a6d50: 基底処理の後、同じクランプ計算を行い、プロセスがあるときだけ適用する。
pub fn apply_resistance_typed(has_process: bool, get_value: f32, mut ev: impl FnMut(&str)) {
    ev("base");
    let mut value = 1.0 - get_value / 100.0;
    if value < 0.0 {
        value = 0.0;
    } else if value > 1.0 {
        value = 1.0;
    }
    if has_process {
        ev(&format!("apply:{}", value));
    }
}

/// 0x006bb140 の空入力（大域定数は seam として受け取る）。
pub struct SkyInput {
    pub unk_ec: f32,
    pub a: f32,
    pub b: f32,
    pub climate_a: Option<u8>,
    pub climate_b: Option<(u8, f32)>,
    pub unk_f4: f32,
    pub flag_stat: bool,
}

/// 0x006bb140: アクタがいて（セル内チェックが偽、または基底フラグ 0x80）が条件。
/// 気候ブレンド: t は climate_a のバイト補間、climate_b があれば unk_f4 で混合。
/// フラグは基底フラグ bit1 とステータス比較の結果（解決済み真偽値で受領）。
/// 最後に combine seam の結果を返す。条件不成立は 0.0。
pub fn sky_amount(
    has_actor: bool, in_cell: bool, base_flags: Option<u32>, sky: &SkyInput, unk1c: f32,
    combine: impl Fn(f32, f32, f32, f32, i32, f32, bool) -> f32,
) -> f32 {
    if has_actor && (!in_cell || base_flags.map_or(false, |f| f & 0x80 != 0)) {
        let a = sky.unk_ec;
        let b = sky.a;
        let c = sky.b;
        let mut t = match sky.climate_a {
            Some(x) => 0.0 + (1.0 - 0.0) * (x as f32 * (1.0 / 255.0)),
            None => 0.0,
        };
        if let Some((x2, d)) = sky.climate_b {
            let t2 = 0.0 + (1.0 - 0.0) * (x2 as f32 * (1.0 / 255.0));
            let w = d * t;
            t = t2 * (1.0 - d) + w;
        } else if sky.climate_a.is_some() && sky.unk_f4 != 0.0 {
            // climate14 が無い場合は混合しない（原典の分岐どおり）。
        }
        let flag = sky.flag_stat;
        return combine(unk1c, a, b, c, 1, t, flag);
    }
    0.0
}
