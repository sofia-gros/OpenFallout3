//! キャラクタ文脈・グリッド・回避ボックスの下書き群 (台帳 G025 行
//! 268〜296)。根拠は各行のトレース。表・定数はシーム値、算術と
//! 制御順序はトレースどおりに写す。

/// VA 00919e50: コンストラクタ。m_maxLinearVelocity = 20.0、
/// m_maxLinearAcceleration = 625.0、m_gain = 1.0 を格納し、
/// stateManager の addReference を呼ぶ。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CharacterParams {
    pub max_linear_velocity: f32,
    pub max_linear_acceleration: f32,
    pub gain: f32,
}

/// VA 00919e50 本体。
pub fn va_00919e50_ctor(add_reference: impl Fn()) -> CharacterParams {
    let p = CharacterParams {
        max_linear_velocity: 20.0,
        max_linear_acceleration: 625.0,
        gain: 1.0,
    };
    add_reference();
    p
}

/// VA 00919f90: キャラクタ文脈の速度計算。
/// output = input.velocity のコピー → 状態 Update シーム →
/// state == previous なら Change シーム → previous = state →
/// mode == 1 かつ state == 0 かつ surface が 7 でも 6 でもなければ
/// correction = normal・adjustment * time を normal 方向へ加算 →
/// filter がある場合: length = |output|、length > speed なら
/// output *= speed / length し、delta = output - velocity に
/// gravity を成分乗算し、ratio = |delta| / width を取り、
/// output = velocity へ戻してから、ratio > 1 かつ state != 1 なら
/// output += delta * (time * gain / ratio)、そうでなければ
/// output += delta * (time * gain)。
/// ベクトルは 4 成分だが Dot は xyz のみ (トレースどおり)。
#[derive(Clone, Copy, Debug)]
pub struct CharInput {
    pub velocity: [f32; 4],
    pub normal: [f32; 4],
    pub adjustment: [f32; 4],
    pub time: f32,
    pub surface: i32,
    pub gravity: f32,
    pub speed: f32,
    pub width: f32,
    pub gain: f32,
}

/// Dot 要素 (xyz のみ)。
pub fn dot3(a: [f32; 4], b: [f32; 4]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Length 要素: sqrtf(Dot(self)) — Dot は xyz のみ。
pub fn length3(v: [f32; 4]) -> f32 {
    dot3(v, v).sqrt()
}

/// VA 00919f90 本体。update/change は状態シーム (output を書き換える)。
#[allow(clippy::too_many_arguments)]
pub fn va_00919f90_step(
    input: &CharInput,
    state: i32,
    previous: &mut i32,
    mode: i32,
    has_filter: bool,
    update: impl Fn(&mut [f32; 4]),
    change: impl Fn(&mut [f32; 4]),
    output: &mut [f32; 4],
) {
    *output = input.velocity;
    update(output);
    if state == *previous {
        change(output);
    }
    *previous = state;
    if mode == 1 && state == 0 && input.surface != 7 && input.surface != 6 {
        let mut correction = dot3(input.normal, input.adjustment);
        correction *= input.time;
        for i in 0..4 {
            output[i] += input.normal[i] * correction;
        }
    }
    if has_filter {
        let mut length = length3(*output);
        if length > input.speed {
            length = input.speed / length;
            for i in 0..4 {
                output[i] *= length;
            }
        }
        let mut delta = [
            output[0] - input.velocity[0],
            output[1] - input.velocity[1],
            output[2] - input.velocity[2],
            output[3] - input.velocity[3],
        ];
        for i in 0..4 {
            delta[i] *= input.gravity;
        }
        let ratio = length3(delta) / input.width;
        *output = input.velocity;
        if ratio > 1.0 && state != 1 {
            let s = input.time * input.gain / ratio;
            for i in 0..4 {
                output[i] += delta[i] * s;
            }
        } else {
            let k = input.time * input.gain;
            for i in 0..4 {
                output[i] += delta[i] * k;
            }
        }
    }
}

/// VA 0091a2c0: テーブルのクリア。m_data[0..count) を 0 にし、
/// スロット 0..9 へ value = 0、weight = -2147483648.0 を格納する
/// (トレースに列挙された 9 スロット分)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SlotA2c0 {
    pub value: i32,
    pub weight: f32,
}

/// VA 0091a2c0 本体。
pub fn va_0091a2c0_clear(data: &mut [i32], slots: &mut [SlotA2c0]) {
    for d in data.iter_mut() {
        *d = 0;
    }
    for s in slots.iter_mut().take(9) {
        s.value = 0;
        s.weight = -2_147_483_648.0;
    }
}

/// VA 0091a360: グリッドパッチの補間。
/// idx = pattern、v = pattern_table[3 * (a + 3 * idx) + b]、
/// q = v / 3 (整数除算)、r = v - q * 3 とし、
/// d = to - from (4 成分) へ、d[0] *= (frac[q] + 1/6)、
/// d[1] *= (1/6 + r * (1/3))、d[2] *= 1/2 を適用し (d[3] は不変)、
/// out = from + d を書く。表と定数はデータ側シーム値として受ける
/// (frac は q で引く表、定数は 1/6, 1/3, 1/2 の実数値)。
pub fn va_0091a360_patch(
    pattern: i32,
    pattern_table: &[i32],
    frac_table: &[f32],
    from: [f32; 4],
    to: [f32; 4],
    a: i32,
    b: i32,
    out: &mut [f32; 4],
) {
    let idx = pattern;
    let v = pattern_table[(3 * (a + 3 * idx) + b) as usize];
    let q = v / 3;
    let r = v - q * 3;
    let mut d = [to[0] - from[0], to[1] - from[1], to[2] - from[2], to[3] - from[3]];
    d[0] = (frac_table[q as usize] + 1.0 / 6.0) * d[0];
    d[1] = (1.0 / 6.0 + r as f32 * (1.0 / 3.0)) * d[1];
    d[2] = d[2] * 0.5;
    for i in 0..4 {
        out[i] = from[i] + d[i];
    }
}

/// VA 0091a460: 角度から方向 (0〜7) を決める。
/// period はデータ側シーム定数 (2π 相当)。angle > period なら
/// angle = fmod(angle, period) を float 化したもの、
/// angle < 0 なら angle = fmod(angle, period) + period とする。
/// 続けて angle = (float)(angle + offset) / (float)(angle / divisor)
/// の形ではなく、正典は angle = angle + c1、angle = angle / c2
/// の 2 段 (c1, c2 はデータ側シーム定数)。direction = (u32)angle
/// とし、7 を超えたら 0。
pub fn va_0091a460_direction(
    angle: f32,
    period: f64,
    add_const: f64,
    div_const: f64,
) -> u32 {
    let mut angle = angle;
    if (angle as f64) > period {
        angle = ((angle as f64) % period) as f32;
    } else if angle < 0.0 {
        angle = (((angle as f64) % period) + period) as f32;
    }
    angle = (angle as f64 + add_const) as f32;
    angle = ((angle as f64) / div_const) as f32;
    let mut direction = angle as u32;
    if direction > 7 {
        direction = 0;
    }
    direction
}

/// VA 0091a630 の方向添字要素: dir & 1 なら 3、そうでなく
/// dir & 2 なら 6、そうでなければ 0 から始め、dir & 8 なら +2、
/// そうでなく dir & 4 なら +1 する。
pub fn va_0091a630_index(dir: u8) -> usize {
    let mut index = 0usize;
    if dir & 1 != 0 {
        index = 3;
    } else if dir & 2 != 0 {
        index = 6;
    }
    if dir & 8 != 0 {
        index += 2;
    } else if dir & 4 != 0 {
        index += 1;
    }
    index
}

/// WithinMask 要素 (VA 0091a630 のインライン): 成分ごとに
/// d <= eps ? (8, 4, 2, 1) : 0 の OR。
pub fn within_mask(d: [f32; 4], eps: f32) -> u32 {
    (if d[0] <= eps { 8 } else { 0 })
        | (if d[1] <= eps { 4 } else { 0 })
        | (if d[2] <= eps { 2 } else { 0 })
        | (if d[3] <= eps { 1 } else { 0 })
}

/// VA 0091a980: アイテムの登録判定。
/// found = pending に item があるか。active かつ item の種別
/// (flags & 0x7f) が 30 なら戻る。判定シームが真か found なら戻る。
/// フィルタシームがあり、それが (this, item, 0) で偽なら戻る。
/// そうでなければ pending へ item、results へ 0 を Push する。
pub fn va_0091a980_enqueue(
    active: bool,
    item_type: u32,
    found: bool,
    check: impl Fn() -> bool,
    filter: Option<impl Fn() -> bool>,
    push: impl Fn(),
) -> bool {
    if active && item_type == 30 {
        return false;
    }
    if check() || found {
        return false;
    }
    if let Some(f) = filter {
        if !f() {
            return false;
        }
    }
    push();
    true
}

/// VA 0091aa60: item を検索し、found を作って通知シーム
/// (item, found) を呼ぶ。found ならフィルタシーム (1) を調べ、
/// 偽なら戻り、first から Remove(index) し、second の size が
/// index より大きければ second からも Remove(index) する。
/// Remove 要素は remove_at と同型 (末尾で穴埋め)。
pub fn va_0091aa60_remove(
    first: &mut Vec<u64>,
    second: &mut Vec<u64>,
    item: u64,
    notify: impl Fn(bool),
    filter: impl Fn() -> bool,
) {
    let index = crate::hk_world_ops::index_of(first, &item);
    let found = index >= 0;
    notify(found);
    if found {
        if !filter() {
            return;
        }
        let mut count = first.len();
        crate::hk_world_ops::remove_at(first, &mut count, index as usize);
        first.truncate(count);
        if second.len() > index as usize {
            let mut count2 = second.len();
            crate::hk_world_ops::remove_at(second, &mut count2, index as usize);
            second.truncate(count2);
        }
    }
}

/// VA 0091ab40 の前計算要素:
/// filterInfo = (flags & 0xffffffa6) | 0x26。
/// height = boundMax.z - boundMin.z とし、17.1452084 未満なら
/// その値へ切り上げ、dir = (0, 0, height * -2.0, 0)。
pub fn va_0091ab40_setup(flags: u32, bound_min_z: f32, bound_max_z: f32) -> (u32, [f32; 4]) {
    let filter_info = (flags & 0xffff_fa6) | 0x26;
    let mut height = bound_max_z - bound_min_z;
    if height < 17.145_208_4 {
        height = 17.145_208_4;
    }
    (filter_info, [0.0, 0.0, height * -2.0, 0.0])
}

/// VA 0091ab40 のヒット変換要素: ヒットがあれば
/// (collidable, hitFraction * dir.z + from.z)、無ければ
/// (0, -2147483648.0)。
pub fn va_0091ab40_hit(
    has_hit: bool,
    root_collidable: u64,
    hit_fraction: f32,
    dir_z: f32,
    from_z: f32,
) -> (u64, f32) {
    if has_hit {
        (root_collidable, hit_fraction * dir_z + from_z)
    } else {
        (0, -2_147_483_648.0)
    }
}

/// VA 0091b0d0: 3x3 グリッドのヒットマスク。
/// result = 0 から、index < count の場合のみ items[index] を取り、
/// それがあれば mask = 1 で i (列) 0..3、j (行) 0..3 を走査する。
/// 内側は (!found || j == 1) のときだけ判定シーム (p, i, j) を
/// 呼び、当たれば found = true。found なら result |= mask し、
/// mask <<= 1 する (mask の歩進は i ごとに 1 回)。
/// 最後に results[index] = result として result を返す。
/// index >= count や p が無い場合は result = 0 をそのまま返す
/// (格納もしない: トレースの条件分岐どおり)。
pub fn va_0091b0d0_mask(
    items: &[u64],
    results: &mut [i32],
    index: i32,
    probe: impl Fn(u64, u32, u32) -> bool,
) -> i32 {
    let mut result: i32 = 0;
    if index >= 0 && (index as usize) < items.len() {
        let p = items[index as usize];
        if p != 0 {
            let mut mask: i32 = 1;
            for i in 0..3u32 {
                let mut found = false;
                for j in 0..3u32 {
                    if !found || j == 1 {
                        if probe(p, i, j) {
                            found = true;
                        }
                    }
                }
                if found {
                    result |= mask;
                }
                mask <<= 1;
            }
            results[index as usize] = result;
        }
    }
    result
}

/// VA 0091b1d0 の extents 要素: extents = max - min (Sub4) とし、
/// 成分 0, 1, 3 へ係数シーム値を掛ける (成分 2 は掛けない:
/// トレースの列挙どおり)。
pub fn va_0091b1d0_extents(aabb_min: [f32; 4], aabb_max: [f32; 4], factor: f32) -> [f32; 4] {
    let mut e = [
        aabb_max[0] - aabb_min[0],
        aabb_max[1] - aabb_min[1],
        aabb_max[2] - aabb_min[2],
        aabb_max[3] - aabb_min[3],
    ];
    e[0] *= factor;
    e[1] *= factor;
    e[3] *= factor;
    e
}

/// VA 0091b420: コンストラクタ。reference.count = 0、first = false、
/// second = true を格納し、0091b1d0 シームを呼ぶ。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OwnerB420 {
    pub ref_count: i32,
    pub first: bool,
    pub second: bool,
}

/// VA 0091b420 本体。
pub fn va_0091b420_ctor(build_box: impl Fn()) -> OwnerB420 {
    let o = OwnerB420 { ref_count: 0, first: false, second: true };
    build_box();
    o
}

/// VA 0091b5a0: value64 = 0.0、currentFirst/Second へ既定ベクトル
/// (シーム値) をコピー、flag68 = 0、flag69 = 0、value60 = 0.0 を
/// 格納し、source があれば first/second へ source の値をコピーし、
/// ボックス生成シーム → SetAvoidBox → 初期化シーム →
/// SetSource シームの順に呼ぶ。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AvoidSetup {
    pub value64: f32,
    pub current_first: [f32; 4],
    pub current_second: [f32; 4],
    pub flag68: u8,
    pub flag69: u8,
    pub value60: f32,
    pub first: [f32; 4],
    pub second: [f32; 4],
}

/// VA 0091b5a0 本体。
pub fn va_0091b5a0_setup(
    default_vec: [f32; 4],
    source: Option<([f32; 4], [f32; 4])>,
    events: &mut Vec<&'static str>,
) -> AvoidSetup {
    let mut s = AvoidSetup {
        value64: -1.0,
        current_first: [9.0; 4],
        current_second: [9.0; 4],
        flag68: 1,
        flag69: 1,
        value60: -1.0,
        first: [0.0; 4],
        second: [0.0; 4],
    };
    s.value64 = 0.0;
    s.current_first = default_vec;
    s.current_second = default_vec;
    s.flag68 = 0;
    s.flag69 = 0;
    s.value60 = 0.0;
    if let Some((f, sec)) = source {
        s.first = f;
        s.second = sec;
        events.push("create_box");
        events.push("set_avoid_box");
        events.push("init_box");
        events.push("set_source");
    }
    s
}

/// VA 0091b760: p->u4 < 6 なら 2 つのシームを順に呼び、
/// そうでなければ別のシームを呼ぶ。
pub fn va_0091b760_branch(u4: u32, small: impl Fn(), large: impl Fn()) {
    if u4 < 6 {
        small();
    } else {
        large();
    }
}

/// VA 00919250: 木の再帰走査。object があれば root 解決シーム →
/// root があれば変換シームで c を取り、c が有効なら処理シーム
/// (c, second, third) を呼び、子ノードシームがあれば各子へ
/// 再帰する。再帰はモデルでは子列の平坦化された深さ優先順序で
/// 表し、処理シームの呼び出し列を返す形にしない (呼び出しは
/// 引数のシームで直接行う)。
pub fn va_00919250_walk(
    object: u64,
    children_of: &impl Fn(u64) -> Vec<u64>,
    converted_of: &impl Fn(u64) -> Option<u64>,
    process: &impl Fn(u64),
) {
    fn rec(
        object: u64,
        children_of: &impl Fn(u64) -> Vec<u64>,
        converted_of: &impl Fn(u64) -> Option<u64>,
        process: &impl Fn(u64),
    ) {
        if let Some(c) = converted_of(object) {
            process(c);
        }
        for child in children_of(object) {
            rec(child, children_of, converted_of, process);
        }
    }
    rec(object, children_of, converted_of, process);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn char_step_correction() {
        // filter なし、mode=1, state=0, surface=0:
        // correction = (normal・adjustment) * time = (1*2) * 0.5 = 1。
        let input = CharInput {
            velocity: [0.0; 4],
            normal: [1.0, 0.0, 0.0, 0.0],
            adjustment: [2.0, 0.0, 0.0, 0.0],
            time: 0.5,
            surface: 0,
            gravity: 1.0,
            speed: 100.0,
            width: 1.0,
            gain: 1.0,
        };
        let mut prev = 5;
        let mut out = [9.0; 4];
        va_00919f90_step(&input, 0, &mut prev, 1, false, |_| {}, |_| {}, &mut out);
        assert_eq!(out, [1.0, 0.0, 0.0, 0.0]);
        assert_eq!(prev, 0);
        // surface = 7 なら補正なし。
        let input2 = CharInput { surface: 7, ..input };
        let mut prev2 = 0;
        let mut out2 = [9.0; 4];
        va_00919f90_step(&input2, 0, &mut prev2, 1, false, |_| {}, |_| {}, &mut out2);
        assert_eq!(out2, [0.0; 4]);
    }

    #[test]
    fn char_step_filter_clamp() {
        // update で output = (10,0,0,0) にし、speed=5 でクランプ →
        // (5,0,0,0)。delta = (5,0,0,0) (gravity=1)、ratio = 5/1 = 5 > 1、
        // state=0 != 1 → s = time*gain/ratio = 1*1/5 = 0.2、
        // output = velocity(0) + delta*0.2 = (1,0,0,0)。
        let input = CharInput {
            velocity: [0.0; 4],
            normal: [0.0; 4],
            adjustment: [0.0; 4],
            time: 1.0,
            surface: 7,
            gravity: 1.0,
            speed: 5.0,
            width: 1.0,
            gain: 1.0,
        };
        let mut prev = 9;
        let mut out = [0.0; 4];
        va_00919f90_step(&input, 0, &mut prev, 0, true, |o| *o = [10.0, 0.0, 0.0, 0.0], |_| {}, &mut out);
        assert_eq!(out, [1.0, 0.0, 0.0, 0.0]);
    }

    #[test]
    fn clear_0091a2c0() {
        let mut data = [1, 2, 3];
        let mut slots = [SlotA2c0 { value: 5, weight: 5.0 }; 9];
        va_0091a2c0_clear(&mut data, &mut slots);
        assert_eq!(data, [0, 0, 0]);
        assert!(slots.iter().all(|s| s.value == 0 && s.weight == -2_147_483_648.0));
    }

    #[test]
    fn patch_0091a360() {
        // pattern=0, a=0, b=0 → v = table[0] = 0 → q=0, r=0。
        // d = (6,6,6,6): d0 *= (frac[0] + 1/6) = (0 + 1/6) → 1、
        // d1 *= 1/6 → 1、d2 *= 1/2 → 3、d3 不変 6。
        let mut out = [0.0; 4];
        va_0091a360_patch(0, &[0; 27], &[0.0; 3], [0.0; 4], [6.0; 4], 0, 0, &mut out);
        assert_eq!(out, [1.0, 1.0, 3.0, 6.0]);
    }

    #[test]
    fn direction_0091a460() {
        // period=360, add=0, div=45: angle=90 → 90/45 = 2。
        assert_eq!(va_0091a460_direction(90.0, 360.0, 0.0, 45.0), 2);
        // angle=450 > 360 → fmod = 90 → 2。
        assert_eq!(va_0091a460_direction(450.0, 360.0, 0.0, 45.0), 2);
        // angle=-90 < 0 → -90 + 360 = 270 → 6。
        assert_eq!(va_0091a460_direction(-90.0, 360.0, 0.0, 45.0), 6);
        // 大きすぎる方向は 0。
        assert_eq!(va_0091a460_direction(359.0, 360.0, 0.0, 10.0), 0);
    }

    #[test]
    fn index_and_mask() {
        assert_eq!(va_0091a630_index(0), 0);
        assert_eq!(va_0091a630_index(1), 3);
        assert_eq!(va_0091a630_index(2), 6);
        assert_eq!(va_0091a630_index(1 | 8), 5);
        assert_eq!(va_0091a630_index(2 | 4), 7);
        assert_eq!(va_0091a630_index(8), 2);
        assert_eq!(within_mask([0.0, 0.0, 0.0, 5.0], 0.001), 0xe);
        assert_eq!(within_mask([5.0, 0.0, 0.0, 0.0], 0.001), 0x7);
    }

    #[test]
    fn mask_0091b0d0() {
        // p=42: 列 0 は (0,0) で当たり、列 1 は外れ、列 2 は (2,1) で当たり
        // (j==1 は found 後も呼ばれる) → result = 0b101。
        let items = [42u64];
        let mut results = [0i32; 1];
        let r = va_0091b0d0_mask(&items, &mut results, 0, |_, i, j| (i == 0 && j == 0) || (i == 2 && j == 1));
        assert_eq!(r, 0b101);
        assert_eq!(results[0], 0b101);
        // 範囲外は 0 で格納なし。
        let mut results2 = [77i32; 1];
        assert_eq!(va_0091b0d0_mask(&items, &mut results2, 5, |_, _, _| true), 0);
        assert_eq!(results2[0], 77);
    }

    #[test]
    fn extents_0091b1d0() {
        let e = va_0091b1d0_extents([0.0, 0.0, 0.0, 0.0], [2.0, 3.0, 4.0, 5.0], 10.0);
        assert_eq!(e, [20.0, 30.0, 4.0, 50.0]);
    }

    #[test]
    fn setup_0091ab40() {
        let (fi, dir) = va_0091ab40_setup(0xffff_ffff, 0.0, 10.0);
        assert_eq!(fi, (0xffff_ffff & 0xffff_fa6) | 0x26);
        assert_eq!(dir, [0.0, 0.0, -34.290_416_8, 0.0]);
        let (c, h) = va_0091ab40_hit(true, 99, 0.5, -20.0, 100.0);
        assert_eq!((c, h), (99, 90.0));
        assert_eq!(va_0091ab40_hit(false, 99, 0.5, -20.0, 100.0), (0, -2_147_483_648.0));
    }

    #[test]
    fn enqueue_remove() {
        let log = RefCell::new(0);
        assert!(va_0091a980_enqueue(false, 5, false, || false, None::<fn() -> bool>, || *log.borrow_mut() += 1));
        assert!(!va_0091a980_enqueue(true, 30, false, || false, None::<fn() -> bool>, || {}));
        assert!(!va_0091a980_enqueue(false, 5, true, || false, None::<fn() -> bool>, || {}));
        let mut first = vec![10, 20, 30];
        let mut second = vec![100, 200];
        va_0091aa60_remove(&mut first, &mut second, 20, |_| {}, || true);
        assert_eq!(first, vec![10, 30]);
        assert_eq!(second, vec![100]);
        // フィルタが偽なら除去しない。
        let mut f2 = vec![10, 20];
        let mut s2 = vec![100, 200];
        va_0091aa60_remove(&mut f2, &mut s2, 20, |_| {}, || false);
        assert_eq!(f2, vec![10, 20]);
        assert_eq!(s2, vec![100, 200]);
    }

    #[test]
    fn ctor_and_setup() {
        let p = va_00919e50_ctor(|| {});
        assert_eq!(p.max_linear_velocity, 20.0);
        assert_eq!(p.max_linear_acceleration, 625.0);
        assert_eq!(p.gain, 1.0);
        let o = va_0091b420_ctor(|| {});
        assert_eq!(o, OwnerB420 { ref_count: 0, first: false, second: true });
        let mut ev = Vec::new();
        let s = va_0091b5a0_setup([1.0, 2.0, 3.0, 4.0], Some(([5.0; 4], [6.0; 4])), &mut ev);
        assert_eq!(s.current_first, [1.0, 2.0, 3.0, 4.0]);
        assert_eq!(s.first, [5.0; 4]);
        assert_eq!(ev, vec!["create_box", "set_avoid_box", "init_box", "set_source"]);
        let mut ev2 = Vec::new();
        va_0091b5a0_setup([0.0; 4], None, &mut ev2);
        assert!(ev2.is_empty());
    }
}
