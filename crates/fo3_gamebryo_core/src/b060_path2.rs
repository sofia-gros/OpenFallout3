//! パス補間器まわりの下書き（後半: 基底評価・等価比較・キー探索・ストリーム・生成・複製）。
//! 配置先: crates/fo3_gamebryo_core/src/b060_path2.rs

/// 3 次元ベクトル。
pub type Vec3 = [f32; 3];
/// 3x3 行列（列優先で 3 列）。
pub type Mat3 = [Vec3; 3];

fn neg(v: Vec3) -> Vec3 {
    [-v[0], -v[1], -v[2]]
}
fn add(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn scale(s: f32, v: Vec3) -> Vec3 {
    [s * v[0], s * v[1], s * v[2]]
}
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn normalize(v: Vec3) -> Vec3 {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if l == 0.0 {
        return v;
    }
    scale(1.0 / l, v)
}

/// フレネー枠を提供するシーム（基底評価の従属計算）。
pub struct FrenetFrame {
    /// 位置。
    pub position: Vec3,
    /// 接線。
    pub tangent: Vec3,
    /// 法線。
    pub normal: Vec3,
    /// 曲率。
    pub curvature: f32,
}

/// 基底評価の入力。
pub struct BasisInput {
    /// キー総数。
    pub key_count: u32,
    /// 平滑化量。
    pub smoothing: f32,
    /// フラグ群（4=追従、2、8=バンク、64=反転）。
    pub flags: u32,
    /// 追従軸（0/1/2）。
    pub follow_axis: u32,
    /// バンク方向。
    pub bank_direction: i32,
    /// 最大バンク角。
    pub max_bank_angle: f32,
    /// 最大曲率。
    pub max_curvature: f32,
    /// 既定基底ベクトルを提供するシーム（非追従時の第 2 列）。
    pub default_basis: Vec3,
}

/// 基底評価（G061:241、部分着地: 中核計算を着地、フレネー枠計算は名前つきシーム）。
/// キーが 2 未満なら単位行列。追従時は平滑化ブレンド後に列を設定し、反転・軸入替・バンクを適用する。
pub fn evaluate_basis(
    input: &BasisInput,
    first_key: u32,
    second_key: u32,
    time: f32,
    frame: &dyn Fn(f32, u32, u32) -> FrenetFrame,
    bank_factor: f32,
    rotate: &dyn Fn(f32, Vec3, Mat3) -> Mat3,
) -> Mat3 {
    let mut transform: Mat3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    if input.key_count < 2 {
        return transform;
    }
    if input.flags & 4 != 0 {
        let mut fr = frame(time, first_key, second_key);
        if input.smoothing != 0.0 {
            let s = input.smoothing;
            if time >= 1.0 - s {
                let index = if input.flags & 2 == 0 && second_key == input.key_count - 1 {
                    0
                } else {
                    second_key
                };
                if index < input.key_count - 1 {
                    let first_weight = (s + (1.0 - time)) / (2.0 * s);
                    let second_weight = 1.0 - first_weight;
                    let cur = frame(1.0 - s, first_key, second_key);
                    let other = frame(s, index, index + 1);
                    fr.tangent = normalize(add(
                        scale(first_weight, cur.tangent),
                        scale(second_weight, other.tangent),
                    ));
                    fr.curvature = first_weight * cur.curvature + second_weight * other.curvature;
                    fr.normal = cross(fr.position, fr.tangent);
                }
            } else if time <= s {
                let index = if input.flags & 2 == 0 && first_key == 0 {
                    input.key_count - 1
                } else {
                    first_key
                };
                if index >= 1 {
                    let second_weight = (s - time) / (2.0 * s);
                    let first_weight = 1.0 - second_weight;
                    let cur = frame(s, first_key, second_key);
                    let other = frame(1.0 - s, index - 1, index);
                    fr.tangent = normalize(add(
                        scale(first_weight, cur.tangent),
                        scale(second_weight, other.tangent),
                    ));
                    fr.curvature = first_weight * cur.curvature + second_weight * other.curvature;
                    fr.normal = cross(fr.position, fr.tangent);
                }
            }
        }
        transform[0] = fr.position;
        transform[1] = neg(fr.tangent);
        transform[2] = neg(fr.normal);
        apply_basis_post(input, transform, fr, bank_factor, rotate)
    } else {
        let fr = frame(time, first_key, second_key);
        transform[0] = fr.position;
        transform[1] = input.default_basis;
        transform[2] = cross(fr.position, input.default_basis);
        apply_basis_post(input, transform, fr, bank_factor, rotate)
    }
}

fn apply_basis_post(
    input: &BasisInput,
    mut transform: Mat3,
    fr: FrenetFrame,
    bank_factor: f32,
    rotate: &dyn Fn(f32, Vec3, Mat3) -> Mat3,
) -> Mat3 {
    if input.flags & 64 != 0 {
        transform[0] = neg(transform[0]);
        transform[1] = neg(transform[1]);
        match input.follow_axis {
            1 => {
                let old = transform[0];
                transform[0] = neg(transform[1]);
                transform[1] = old;
            }
            2 => {
                let old = transform[0];
                transform[0] = neg(transform[2]);
                transform[2] = old;
            }
            _ => {}
        }
    }
    if input.flags & 8 != 0 {
        let mut bank = input.bank_direction as f32 * input.max_bank_angle;
        if fr.curvature < input.max_curvature {
            let ratio = fr.curvature / input.max_curvature;
            bank *= bank_factor * ratio.atan();
        }
        transform = rotate(bank, fr.position, transform);
    }
    transform
}

/// 等価比較用のスナップショット（G061:244）。
#[derive(Clone, Debug, PartialEq)]
pub struct PathSnapshot {
    /// 基底が等しいか。
    pub base_equal: bool,
    /// パス対象の有無と等価性（None=なし、Some(等しいか)）。
    pub path: Option<bool>,
    /// 割合対象の有無と等価性。
    pub pct: Option<bool>,
    /// 部分長配列。
    pub lengths: Option<Vec<f32>>,
    /// 総長。
    pub total_length: f32,
    /// フラグ群。
    pub flags: u32,
    /// パス点数。
    pub point_count: i32,
    /// 前回時刻。
    pub previous_time: f32,
    /// 前回割合。
    pub last_percent: f32,
    /// 前回添字。
    pub last_index: i16,
}

/// パス補間器同士の等価比較（G061:244）。全項目が一致するときだけ真。
pub fn path_equals(a: &PathSnapshot, b: &PathSnapshot) -> bool {
    if !a.base_equal {
        return false;
    }
    let pair = |x: Option<bool>, y: Option<bool>| match (x, y) {
        (None, None) => true,
        (Some(e), Some(_)) => e,
        _ => false,
    };
    if !pair(a.path, b.path) || !pair(a.pct, b.pct) {
        return false;
    }
    match (&a.lengths, &b.lengths) {
        (None, None) => {}
        (Some(x), Some(y)) => {
            if x != y {
                return false;
            }
        }
        _ => return false,
    }
    a.total_length == b.total_length
        && a.flags == b.flags
        && a.point_count == b.point_count
        && a.previous_time == b.previous_time
        && a.last_percent == b.last_percent
        && a.last_index == b.last_index
}

/// 距離ベースのキーペア探索（G061:245）。 Newton 反復で局所時刻を補正する。
/// `eval` は区間内距離の評価シーム、`sample_len` はサンプル長シーム、`eps` は収束閾値シーム。
pub fn find_key_pair_by_distance(
    time_in: f32,
    lengths: &[f32],
    total_length: f32,
    eval: &dyn Fn(u32, u32, f32) -> f32,
    sample_len: &dyn Fn(u32, u32, f32) -> f32,
    eps: f32,
) -> (u32, u32, f32) {
    let num_keys = lengths.len() as u32;
    let mut time = time_in;
    if time == 0.0 {
        return (0, 1, 0.0);
    }
    if time < 0.0 {
        // 原典は fmod の結果に 1.0 を加える。
        time = time % 1.0 + 1.0;
    }
    if time == 1.0 {
        return (num_keys - 2, num_keys - 1, 1.0);
    }
    if time > 1.0 {
        time = time % 1.0;
    }
    let target = time * total_length;
    let mut accumulated = 0.0f32;
    let mut local = 0.0f32;
    let (mut i1, mut i2) = (0u32, 1u32);
    while i1 < num_keys - 1 {
        if target <= lengths[i2 as usize] {
            accumulated = target - lengths[i1 as usize];
            local = accumulated / (lengths[i2 as usize] - lengths[i1 as usize]);
            break;
        }
        i1 += 1;
        i2 += 1;
    }
    for _ in 0..32 {
        let err = eval(i1, i2, local) - accumulated;
        if err.abs() <= eps {
            break;
        }
        local = local - err / sample_len(i1, i2, local);
    }
    (i1, i2, local)
}

/// キーペア探索（G061:246）。定速フラグ時は距離ベースへ委譲し、そうでなければキー時刻を走査する。
#[allow(clippy::too_many_arguments)]
pub fn find_key_pair(
    time: f32,
    key_times: &[f32],
    cached_index: &mut u32,
    constant_velocity: bool,
    lengths: &[f32],
    total_length: f32,
    eval: &dyn Fn(u32, u32, f32) -> f32,
    sample_len: &dyn Fn(u32, u32, f32) -> f32,
    eps: f32,
) -> (u32, u32, f32) {
    if constant_velocity {
        let r = find_key_pair_by_distance(time, lengths, total_length, eval, sample_len, eps);
        *cached_index = r.0;
        return r;
    }
    let num_keys = key_times.len() as u32;
    if num_keys == 0 {
        return (0, 1, 0.0);
    }
    if time <= key_times[0] {
        return (0, 1, 0.0);
    }
    if time >= key_times[(num_keys - 1) as usize] {
        return (num_keys - 2, num_keys - 1, 1.0);
    }
    let mut key = *cached_index;
    let mut next_key = 0u32;
    let mut is_best = true;
    while key < num_keys - 1 {
        if time == key_times[key as usize] {
            *cached_index = key;
            next_key = key + 1;
            break;
        }
        if key_times[key as usize] < time && key_times[key as usize + 1] > time {
            *cached_index = key;
            next_key = key + 1;
            break;
        }
        if key == num_keys - 2 && is_best {
            key = 0;
            is_best = false;
        } else {
            key += 1;
        }
    }
    let t0 = key_times[key as usize];
    let t1 = key_times[next_key as usize];
    ((key), next_key, (time - t0) / (t1 - t0))
}

