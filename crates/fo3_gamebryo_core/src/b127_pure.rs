//! 純粋計算の下書き（トレース順どおり）。

/// 空間が異なれば最大値、同じなら差ベクトルの二乗長を返す。
pub fn va004c0dc0(space: i32, pos: [f32; 3], other_space: i32, other_pos: [f32; 3]) -> f32 {
    if space != other_space {
        return 3.402823466e+38_f32;
    }
    let d = [other_pos[0] - pos[0], other_pos[1] - pos[1], other_pos[2] - pos[2]];
    d[0] * d[0] + d[1] * d[1] + d[2] * d[2]
}

/// セルが異なれば番兵定数（シーム）、同じなら差ベクトルの長さを返す。
pub fn va004c0e20(cell: i32, pos: [f32; 3], other_cell: i32, other_pos: [f32; 3], sentinel: f32) -> f32 {
    if cell != other_cell {
        return sentinel;
    }
    let d = [other_pos[0] - pos[0], other_pos[1] - pos[1], other_pos[2] - pos[2]];
    (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
}

/// グループが異なれば最大値、同じならスケール済み差の二乗和を返す。
pub fn va004c0e90(group: i32, pos: [f32; 3], other_group: i32, other_pos: [f32; 3], scale: [f32; 3]) -> f32 {
    if group != other_group {
        return 3.402823466e+38_f32;
    }
    let mut d = [other_pos[0] - pos[0], other_pos[1] - pos[1], other_pos[2] - pos[2]];
    d[0] = scale[0] * d[0];
    d[1] = scale[1] * d[1];
    d[2] = scale[2] * d[2];
    d[0] * d[0] + d[1] * d[1] + d[2] * d[2]
}

/// 色同士の加算（自分に相手を加えた副本を返す）。
pub fn va004c3790(this: [f32; 4], c: [f32; 4]) -> [f32; 4] {
    let mut result = this;
    for i in 0..4 {
        result[i] += c[i];
    }
    result
}

/// ベクトルにスカラーを掛けた副本を返す。
pub fn va004c3830(s: f32, v: [f32; 4]) -> [f32; 4] {
    let mut r = v;
    for x in &mut r {
        *x *= s;
    }
    r
}

/// 2成分の拡縮（x は scale*x、y は scale*y の順で代入）。
pub fn va004c3880(scale: f32, v: [f32; 2]) -> [f32; 2] {
    let mut r = v;
    r[0] = r[0] * scale;
    r[1] = scale * r[1];
    r
}

/// 4成分の拡縮。
pub fn va004c37e0(v: [f32; 4], scale: f32) -> [f32; 4] {
    let mut result = v;
    result[0] = scale * result[0];
    result[1] = scale * result[1];
    result[2] = result[2] * scale;
    result[3] = scale * result[3];
    result
}

/// 値を [minimum, maximum] へクランプする（上限判定が先）。
pub fn va004c4bd0(value: &mut f32, minimum: f32, maximum: f32) {
    if *value > maximum {
        *value = maximum;
    } else if *value < minimum {
        *value = minimum;
    }
}

/// スカラーの逆数を各成分へ掛ける。
pub fn va004c8dc0(p: [f32; 3], scalar: f32) -> [f32; 3] {
    let inverse = 1.0f32 / scalar;
    [p[0] * inverse, p[1] * inverse, p[2] * inverse]
}

/// 外積を正規化する。長さが 1e-6 以下なら零ベクトル。
pub fn va004c8df0(p: [f32; 3], pt: [f32; 3]) -> [f32; 3] {
    let cross = [
        p[1] * pt[2] - p[2] * pt[1],
        p[2] * pt[0] - p[0] * pt[2],
        p[0] * pt[1] - p[1] * pt[0],
    ];
    let length = (cross[0] * cross[0] + cross[1] * cross[1] + cross[2] * cross[2]).sqrt();
    if length > 1e-06f32 {
        [cross[0] / length, cross[1] / length, cross[2] / length]
    } else {
        [0.0, 0.0, 0.0]
    }
}

/// 2点間の距離。
pub fn va004d3800(first_x: f32, first_y: f32, second_x: f32, second_y: f32) -> f32 {
    let mut delta_x = first_x - second_x;
    let mut delta_y = first_y - second_y;
    delta_x *= delta_x;
    delta_y *= delta_y;
    (delta_x + delta_y).sqrt()
}

/// 区切り文字述語（0x3a-0x40、0x42、0x43 のみ真）。
pub fn va004d3c60(c: u8) -> bool {
    matches!(c, 0x3a..=0x40 | 0x42 | 0x43)
}

/// 同一述語の別所有者版。
pub fn va004d7420(c: u8) -> bool {
    matches!(c, 0x3a..=0x40 | 0x42 | 0x43)
}

/// 乱数シーム: 下限 + 乱数(上限-下限)。
pub fn va004d32a0(lower: i32, upper: i32, random: impl Fn(i32) -> i32) -> i32 {
    random(upper - lower) + lower
}

/// グリッドハッシュシームへ (x>>5, y>>5) を渡す。
pub fn va004d32e0(x: i32, y: i32, hash: impl Fn(i32, i32) -> i32) -> i32 {
    hash(x >> 5, y >> 5)
}

/// グリッドハッシュシームへ (x>>3, y>>3) を渡す。
pub fn va004d3300(x: i32, y: i32, hash: impl Fn(i32, i32) -> i32) -> i32 {
    hash(x >> 3, y >> 3)
}
