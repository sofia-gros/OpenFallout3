//! 幾何処理の基礎計算群。
//!
//! 点・線分・三角形の距離、平面構築、重心や平均、支持頂点探索など、
//! 衝突形状の幾何処理で使う純粋計算をまとめる。各関数は条件評価の
//! 順序、反復回数、代入と呼び出しの順序、定数を原典の計算手順に
//! 合わせて記述する。

/// 4 成分ベクトル。演算は原則として先頭 3 成分を使う。
pub type Vec4f = [f32; 4];

/// 浮動小数点の最小正規化数との比較に使う微小量。
pub const FLOAT_EPSILON: f32 = 1.192_092_9e-7;
/// 1/3。3 点の重心や等重み付けに使う。
pub const ONE_THIRD: f32 = 1.0 / 3.0;

/// 先頭 3 成分の内積。加算は y、x、z の順に行う。
pub fn dot3(a: Vec4f, b: Vec4f) -> f32 {
    let p = [a[0] * b[0], a[1] * b[1], a[2] * b[2], a[3] * b[3]];
    (p[1] + p[0]) + p[2]
}

/// 先頭 3 成分の二乗長。
pub fn length_squared3(a: Vec4f) -> f32 {
    dot3(a, a)
}

/// 成分ごとの差。
pub fn sub4(a: Vec4f, b: Vec4f) -> Vec4f {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}

/// 成分ごとの和。
pub fn add4(a: Vec4f, b: Vec4f) -> Vec4f {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
}

/// 外積。原典のシャッフル式（yzx と zxy の積の差）と同じ成分順序で計算する。
pub fn cross(a: Vec4f, b: Vec4f) -> Vec4f {
    let first = [a[1] * b[2], a[2] * b[0], a[0] * b[1], a[3] * b[3]];
    let second = [a[2] * b[1], a[0] * b[2], a[1] * b[0], a[3] * b[3]];
    sub4(first, second)
}

/// 逆数平方根の近似。0 の場合は 0 を返す（原典のマスク処理と同じ）。
fn inverse_magnitude(a: Vec4f) -> f32 {
    let squared = dot3(a, a);
    if squared == 0.0 {
        return 0.0;
    }
    let estimate = 1.0 / squared.sqrt();
    // 原典は rsqrt 近似を 0.5 * e * (3 - sq * e * e) で 1 回補正する。
    0.5 * estimate * (3.0 - (squared * estimate) * estimate)
}

/// 大きさ（先頭 3 成分のユークリッド長）。
pub fn magnitude(a: Vec4f) -> f32 {
    dot3(a, a).sqrt()
}

/// 正規化する。原典の逆数平方根近似によるスケーリングを使う。
pub fn normalize(a: Vec4f) -> Vec4f {
    let s = inverse_magnitude(a);
    [a[0] * s, a[1] * s, a[2] * s, a[3] * s]
}

/// 原点 origin から見た a と b の外積。
pub fn offset_cross(origin: Vec4f, a: Vec4f, b: Vec4f) -> Vec4f {
    cross(sub4(a, origin), sub4(b, origin))
}

/// 3 点を通る平面を作る。第 4 成分は -normal・a。
/// normalized が真なら法線を正規化してから第 4 成分を求める。
pub fn make_plane(a: Vec4f, b: Vec4f, c: Vec4f, normalized: bool) -> Vec4f {
    let mut result = offset_cross(a, b, c);
    if normalized {
        result = normalize(result);
    }
    result[3] = -dot3(result, a);
    result
}

/// origin, a, b が作る三角形の 2 倍の面積。
pub fn double_area(origin: Vec4f, a: Vec4f, b: Vec4f) -> f32 {
    magnitude(offset_cross(origin, a, b))
}

/// 点 a から線分 bc への二乗距離。射影パラメータを [0, 1] に
/// クランプして out_t に格納する。
pub fn point_segment_distance_squared(a: Vec4f, b: Vec4f, c: Vec4f, out_t: &mut f32) -> f32 {
    let d1 = sub4(b, a);
    let segment = sub4(c, b);
    let len_sq = length_squared3(segment);
    let num = 0.0 - dot3(segment, d1);
    let t = num / len_sq;
    *out_t = t;
    if t < 0.0 {
        *out_t = 0.0;
    } else if t > 1.0 {
        *out_t = 1.0;
    }
    let v = [
        d1[0] + *out_t * segment[0],
        d1[1] + *out_t * segment[1],
        d1[2] + *out_t * segment[2],
        d1[3] + *out_t * segment[3],
    ];
    length_squared3(v)
}

/// 点から線分への二乗距離。最近接点への方向を法線として返す。
/// 分数（線分上の位置）は out_fraction に格納する。
pub fn point_segment_closest(
    point: Vec4f,
    a: Vec4f,
    b: Vec4f,
    normal: &mut Vec4f,
    out_fraction: &mut f32,
) -> f32 {
    // 線分 a→b 上の最近接点を求める。パラメータはクランプする。
    let ab = sub4(b, a);
    let len_sq = length_squared3(ab);
    let mut t = if len_sq > 0.0 {
        dot3(sub4(point, a), ab) / len_sq
    } else {
        0.0
    };
    if t < 0.0 {
        t = 0.0;
    } else if t > 1.0 {
        t = 1.0;
    }
    *out_fraction = t;
    let closest = [
        a[0] + t * ab[0],
        a[1] + t * ab[1],
        a[2] + t * ab[2],
        a[3] + t * ab[3],
    ];
    let delta = sub4(closest, point);
    let dist_sq = length_squared3(delta);
    *normal = if dist_sq > 0.0 {
        normalize(delta)
    } else {
        delta
    };
    dist_sq
}

/// 点から三角形への二乗距離。最近接法線と、任意で重心重みを返す。
pub fn point_triangle_distance_squared(
    point: Vec4f,
    a: Vec4f,
    b: Vec4f,
    c: Vec4f,
    normal: &mut Vec4f,
    weights: Option<&mut Vec4f>,
) -> f32 {
    let plane = make_plane(a, b, c, true);
    let distance = dot3(plane, point) + plane[3];
    let projected = [
        point[0] + plane[0] * -distance,
        point[1] + plane[1] * -distance,
        point[2] + plane[2] * -distance,
        point[3] + plane[3] * -distance,
    ];
    if dot3(offset_cross(projected, a, b), plane) > 0.0
        && dot3(offset_cross(projected, b, c), plane) > 0.0
        && dot3(offset_cross(projected, c, a), plane) > 0.0
    {
        *normal = plane;
        if let Some(w) = weights {
            *w = [
                double_area(projected, b, c),
                double_area(projected, c, a),
                double_area(projected, a, b),
                0.0,
            ];
            let sum = (w[1] + w[0]) + w[2];
            if sum > FLOAT_EPSILON {
                let s = 1.0 / sum;
                *w = [w[0] * s, w[1] * s, w[2] * s, w[3] * s];
            } else {
                *w = [ONE_THIRD, ONE_THIRD, ONE_THIRD, 0.0];
            }
        }
        if distance < 0.0 {
            *normal = [
                normal[0] * -1.0,
                normal[1] * -1.0,
                normal[2] * -1.0,
                normal[3] * -1.0,
            ];
        }
        return distance * distance;
    }
    let mut normals = [[0.0; 4]; 3];
    let mut fractions = [0.0f32; 3];
    let mut distances = [0.0f32; 3];
    distances[0] = point_segment_closest(point, a, b, &mut normals[0], &mut fractions[0]);
    distances[1] = point_segment_closest(point, b, c, &mut normals[1], &mut fractions[1]);
    distances[2] = point_segment_closest(point, c, a, &mut normals[2], &mut fractions[2]);
    let edge = if distances[0] < distances[1] {
        if distances[0] < distances[2] { 0 } else { 2 }
    } else if distances[1] < distances[2] {
        1
    } else {
        2
    };
    *normal = normals[edge];
    if let Some(w) = weights {
        match edge {
            0 => *w = [1.0 - fractions[0], fractions[0], 0.0, 0.0],
            1 => *w = [0.0, 1.0 - fractions[1], fractions[1], 0.0],
            _ => *w = [fractions[2], 0.0, 1.0 - fractions[2], 0.0],
        }
    }
    distances[edge]
}

/// 2 線分間の最短距離。クランプ済みパラメータを 2 つの出力に格納する。
/// 方向が平行に近い場合は両パラメータを 0 にし、最大値を返す。
#[allow(clippy::too_many_arguments)]
pub fn segment_segment_distance(
    first_start: Vec4f,
    first_end: Vec4f,
    second_start: Vec4f,
    second_end: Vec4f,
    first_parameter: &mut f32,
    second_parameter: &mut f32,
) -> f32 {
    let first_dir = sub4(first_end, first_start);
    let separation = sub4(second_start, first_start);
    let second_dir = sub4(second_end, second_start);
    let cross_dot = dot3(first_dir, second_dir);
    let first_offset = dot3(separation, first_dir);
    let second_offset = dot3(separation, second_dir);
    let first_square = length_squared3(first_dir);
    let second_square = length_squared3(second_dir);
    let determinant = second_square * first_square - cross_dot * cross_dot;
    if determinant.abs() > FLOAT_EPSILON {
        let numerator = first_square * second_offset - cross_dot * first_offset;
        let parameter = -numerator / determinant;
        let clamped = if parameter < 0.0 {
            0.0
        } else if parameter > 1.0 {
            1.0
        } else {
            parameter
        };
        *second_parameter = clamped;
        let point = [
            second_start[0] + second_dir[0] * *second_parameter,
            second_start[1] + second_dir[1] * *second_parameter,
            second_start[2] + second_dir[2] * *second_parameter,
            second_start[3] + second_dir[3] * *second_parameter,
        ];
        let offset = sub4(first_start, point);
        let squared_length = length_squared3(first_dir);
        let projected = dot3(offset, first_dir);
        let raw_first = 0.0 - projected / squared_length;
        let first_clamped = if raw_first < 0.0 {
            0.0
        } else if raw_first > 1.0 {
            1.0
        } else {
            raw_first
        };
        *first_parameter = first_clamped;
        let difference = [
            (first_start[0] + first_dir[0] * *first_parameter) - point[0],
            (first_start[1] + first_dir[1] * *first_parameter) - point[1],
            (first_start[2] + first_dir[2] * *first_parameter) - point[2],
            (first_start[3] + first_dir[3] * *first_parameter) - point[3],
        ];
        return dot3(difference, difference).sqrt();
    }
    *second_parameter = 0.0;
    *first_parameter = 0.0;
    f32::MAX
}

/// 点が三角形の内側にあるか。各辺の外積と法線の内積が許容値以上か調べる。
pub fn point_inside_triangle(p: Vec4f, a: Vec4f, b: Vec4f, c: Vec4f, tolerance: f32) -> bool {
    let ab = sub4(b, a);
    let ac = sub4(c, a);
    let n = cross(ab, ac);
    let cr = cross(sub4(a, p), sub4(b, p));
    if dot3(cr, n) < tolerance {
        return false;
    }
    let cr = cross(sub4(b, p), sub4(c, p));
    if dot3(cr, n) < tolerance {
        return false;
    }
    let cr = cross(sub4(c, p), sub4(a, p));
    if dot3(cr, n) < tolerance {
        return false;
    }
    true
}

/// 三角形の品質値。sqrt(3) * 2 * 外積の長さ / 辺の二乗長の合計。
/// 分母が微小量以下なら 0 を返す。
pub fn triangle_quality(first: Vec4f, second: Vec4f, third: Vec4f) -> f32 {
    let e_second = sub4(second, first);
    let e_third = sub4(third, first);
    let cr = cross(e_second, e_third);
    let cross_length = length_squared3(cr).sqrt();
    let num = 3.0f32.sqrt() * (cross_length * 2.0);
    let len_third = length_squared3(e_third);
    let len_second_third = length_squared3(sub4(second, third));
    let len_first_second = length_squared3(sub4(first, second));
    let denominator = (len_second_third + len_first_second) + len_third;
    if denominator > f32::EPSILON {
        return num / denominator;
    }
    0.0
}

/// 2 点の中間補間。分数 0.5 で両点の中点を返す。
pub fn median_interpolate(first: Vec4f, second: Vec4f) -> Vec4f {
    let fraction = 0.5f32;
    let complement = 1.0 - fraction;
    [
        complement * first[0] + fraction * second[0],
        complement * first[1] + fraction * second[1],
        complement * first[2] + fraction * second[2],
        complement * first[3] + fraction * second[3],
    ]
}

/// 3 点の重心。(a + b + c) * 1/3 を返す。
pub fn centroid_of_three(a: Vec4f, b: Vec4f, c: Vec4f) -> Vec4f {
    let sum = add4(add4(a, b), c);
    [
        sum[0] * ONE_THIRD,
        sum[1] * ONE_THIRD,
        sum[2] * ONE_THIRD,
        sum[3] * ONE_THIRD,
    ]
}

/// 4 点の平均。((c + d) + (a + b)) * 0.25 の順序で加算する。
pub fn average_of_four(a: Vec4f, b: Vec4f, c: Vec4f, d: Vec4f) -> Vec4f {
    let cd = add4(c, d);
    let ab = add4(a, b);
    let sum = add4(cd, ab);
    [sum[0] * 0.25, sum[1] * 0.25, sum[2] * 0.25, sum[3] * 0.25]
}

