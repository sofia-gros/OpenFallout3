//! 純粋計算の下書き群。期待値は原典トレースからのみ導出（テスト側参照）。

/// 00571be0: value>0 なら 1.0、value<0 なら -1.0、それ以外（0 と NaN）は 0.0。
pub fn sign_f32(value: f32) -> f32 {
    if value > 0.0 {
        1.0
    } else if value < 0.0 {
        -1.0
    } else {
        0.0
    }
}

/// 0056fab0: value < 6 または value == 8 なら 1、それ以外は 0。
pub fn kind_pred_fab0(value: i32) -> i32 {
    if value < 6 || value == 8 {
        1
    } else {
        0
    }
}

/// 0056a330: flags & 127 が 8 または 29 なら 1、それ以外は 0。
pub fn type_flags_a330(flags: u32) -> i32 {
    let t = flags & 127;
    if t == 8 || t == 29 {
        1
    } else {
        0
    }
}

/// 00568660: this が非 null のとき 3 番目のフィールドを返し、null のとき 0。
pub struct Holder68660 {
    pub f0: i32,
    pub f4: i32,
    pub f8: i32,
}
pub fn holder_f8(h: Option<&Holder68660>) -> i32 {
    match h {
        Some(h) => h.f8,
        None => 0,
    }
}

/// 00575500: ベクトルの各成分に scalar を掛けたコピーを返す（元の順序 x,y,z）。
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
pub fn vec_scaled(v: Vec3, scalar: f32) -> Vec3 {
    Vec3 { x: v.x * scalar, y: v.y * scalar, z: v.z * scalar }
}

/// 00574060: minimum=-range とし、random（シーム供給の u32）に 2^-32 近似定数を掛けて
/// minimum + (range-minimum)*random*定数 を返す。定数 2.3283064365386963e-10 は原典の大域値。
pub const RAND_SCALE_4060: f64 = 2.3283064365386963e-10;
pub fn rand_range_4060(range: f32, next_random: &mut dyn FnMut() -> u32) -> f32 {
    let minimum = -range;
    let random = next_random();
    minimum + (range - minimum) * (random as f32) * (RAND_SCALE_4060 as f32)
}

/// 00577f40: (rand()*2.0)/denominator - subtrahend。大域定数 2 件は同定不能のためシーム引数。
pub fn rand_unit_7f40(rand_value: i32, denominator: f64, subtrahend: f64) -> f32 {
    ((rand_value as f64 * 2.0) / denominator - subtrahend) as f32
}

/// 0056fd20 の大域定数 9 件は同定不能のためシーム構造体で受ける。
pub struct PiecewiseConsts {
    pub c_aec: f32,
    pub c_af8: f32,
    pub c_b04: f32,
    pub c_b10: f32,
    pub c_b1c: f32,
    pub c_b28: f32,
    pub c_b34: f32,
    pub c_b40: f32,
    pub c_b4c: f32,
}
/// 0056fd20: a を 3 段のしきい値で置換し、b が上限超なら b*c_b40+c_b34、以下なら 0。
/// 最後に a*b を返す。評価順は原典どおり a の置換→b の置換→積。
pub fn piecewise_fd20(a_in: f32, b_in: f32, k: &PiecewiseConsts) -> f32 {
    let a = if a_in < k.c_aec {
        0.0
    } else if a_in < k.c_af8 {
        k.c_b10
    } else if a_in < k.c_b04 {
        k.c_b1c
    } else {
        k.c_b28
    };
    let b = if b_in > k.c_b4c { b_in * k.c_b40 + k.c_b34 } else { 0.0 };
    a * b
}

/// 00570a30 / 00570a80 共通の倍率（原典リテラル）。
pub const SCALE_0A30: f64 = 0.1428767293691635;
/// 00570a30: 入力 3 成分を倍率で拡縮した一時ベクトルを作り、シーム呼び先へ (a, vec, c) で渡す。
pub fn scaled_forward_0a30(a: i32, v: &[f32; 3], c: i32, sink: &mut dyn FnMut(i32, [f32; 3], i32)) {
    let t = [
        (v[0] as f64 * SCALE_0A30) as f32,
        (v[1] as f64 * SCALE_0A30) as f32,
        (v[2] as f64 * SCALE_0A30) as f32,
    ];
    sink(a, t, c);
}
