//! 凸包の有向境界箱（OBB）体積最適化の下書き（対象クレート: fo3_physics）。
//!
//! 頂点群に対する軸組の体積計算、有限差分による勾配、黄金分割による直線探索、
//! 勾配降下ループを再現する。体積そのものは軸組から範囲を求めるシームに委ねる。

/// 3 成分ベクトル。
pub type Vec3 = [f32; 3];

fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn normalize(v: Vec3) -> Vec3 {
    let len = dot(v, v).sqrt();
    if len == 0.0 {
        return v;
    }
    [v[0] / len, v[1] / len, v[2] / len]
}

/// 値がしきい値未満かどうか（絶対差）。
pub fn value_within_threshold(self_value: f32, other: f32, threshold: f32) -> bool {
    (other - self_value).abs() < threshold
}

/// 4 成分ベクトル列の w 成分から一律に引く。
pub fn subtract_from_w(data: &mut [[f32; 4]], val: f32) {
    for v in data.iter_mut() {
        v[3] -= val;
    }
}

/// 単位長判定: 最大絶対成分と 1 の差が許容未満なら 1。
pub fn is_unit_length(vec: &[f32; 3], tol: f32) -> i32 {
    let a0 = vec[0].abs();
    let a1 = vec[1].abs();
    let a2 = vec[2].abs();
    let mut max_abs = if a0 > a1 { a0 } else { a1 };
    if a2 > max_abs {
        max_abs = a2;
    }
    let deviation = (max_abs - 1.0).abs();
    if deviation < tol {
        1
    } else {
        0
    }
}

/// 軸組に対する体積シーム: (頂点列, 本数, ストライド要素数, 軸組2本) から体積を返す。
pub type VolumeFn<'a> = &'a dyn Fn(&[f32], usize, usize, [Vec3; 2]) -> f32;
/// 方向へ軸組を進めるシーム: (軸組, 方向, ステップ) -> 新しい軸組2本。
pub type StepAxesFn<'a> = &'a dyn Fn([Vec3; 2], [Vec3; 2], f32) -> [Vec3; 2];

/// 直線探索: ステップ方向に体積が減る点を黄金分割で探す。失敗時は -1。
pub fn line_search(
    verts: &[f32],
    count: usize,
    stride: usize,
    axes: [Vec3; 2],
    step: f32,
    direction: [Vec3; 2],
    max_iter: i32,
    volume: VolumeFn,
    step_axes: StepAxesFn,
) -> f32 {
    let mut fb = 0.0f32;
    let mut fc = 0.0f32;
    let a = 0.0f32;
    let fa = volume(verts, count, stride, axes);
    let temp = step_axes(axes, direction, step);
    let temp_vol = volume(verts, count, stride, temp);
    let mut b: f32;
    let mut c: f32;
    if temp_vol < fa {
        b = step;
        fb = temp_vol;
        c = b;
        let mut i = 0;
        loop {
            if i >= max_iter {
                break;
            }
            c *= 1.2f32;
            let t = step_axes(axes, direction, c);
            fc = volume(verts, count, stride, t);
            if fb < fc {
                break;
            } else {
                b = c;
                fb = fc;
            }
            if i == max_iter - 1 {
                return c;
            }
            i += 1;
        }
    } else {
        c = step;
        fc = temp_vol;
        b = c;
        let mut i = 0;
        loop {
            if i >= max_iter {
                break;
            }
            b = (a + b) * 0.5;
            let t = step_axes(axes, direction, b);
            fb = volume(verts, count, stride, t);
            if fb < fa && fb < fc {
                break;
            }
            if i == max_iter - 1 {
                return -1.0;
            }
            i += 1;
        }
    }
    if a > b || b > c || fa < fb || fc < fb {
        return -1.0;
    }
    let golden = (3.0 - 5.0f32.sqrt()) * 0.5;
    let (mut a, mut b, mut c, mut fa, mut fb, mut fc) = (a, b, c, fa, fb, fc);
    for _ in 0..max_iter {
        let len_left = b - a;
        let len_right = c - b;
        if len_left > len_right {
            let x = b - golden * len_left;
            let t = step_axes(axes, direction, x);
            let fx = volume(verts, count, stride, t);
            if fx < fb {
                c = b;
                fc = fb;
                b = x;
                fb = fx;
            } else {
                a = x;
                fa = fx;
            }
        } else {
            let x = b + golden * len_right;
            let t = step_axes(axes, direction, x);
            let fx = volume(verts, count, stride, t);
            if fx < fb {
                a = b;
                fa = fb;
                b = x;
                fb = fx;
            } else {
                c = x;
                fc = fx;
            }
        }
    }
    let _ = (fa, fc);
    b
}

/// 直交化した軸組の体積: 第1軸を正規化し、第2軸から射影を引いて正規化し、
/// 外積で第3軸を作り、範囲シームで得た広がりの積を返す。
pub fn orthonormalized_volume(
    verts: &[f32],
    count: usize,
    stride: usize,
    axes: [Vec3; 2],
    extents_of: &dyn Fn(&[f32], usize, usize, [Vec3; 3]) -> Vec3,
) -> f32 {
    let mut tmp0 = normalize(axes[0]);
    let projection = dot(axes[0], axes[1]);
    let mut tmp1 = [
        axes[1][0] - projection * axes[0][0],
        axes[1][1] - projection * axes[0][1],
        axes[1][2] - projection * axes[0][2],
    ];
    tmp1 = normalize(tmp1);
    let mut tmp2 = cross(axes[0], axes[1]);
    tmp2 = normalize(tmp2);
    tmp0 = normalize(tmp0);
    let extents = extents_of(verts, count, stride, [tmp0, tmp1, tmp2]);
    extents[1] * extents[0] * extents[2]
}

/// 勾配: 各軸成分を delta ずらした体積との有限差分。最後に符号反転し、
/// ノルム二乗が 1 を超えたら逆平方根で割る。
pub fn gradient(
    data: &[f32],
    count: usize,
    stride: usize,
    axes: [Vec3; 2],
    delta: f32,
    volume: VolumeFn,
) -> [Vec3; 2] {
    let mut changed = axes;
    let base = volume(data, count, stride, axes);
    let inv_delta = 1.0 / delta;
    let mut direction = [[0.0; 3]; 2];
    for row in 0..2 {
        for col in 0..3 {
            changed[row][col] += delta;
            let vol = volume(data, count, stride, changed);
            direction[row][col] = (vol - base) * inv_delta;
            changed[row][col] = axes[row][col];
        }
    }
    for row in 0..2 {
        for col in 0..3 {
            direction[row][col] *= -1.0;
        }
    }
    let norm_sq = dot(direction[0], direction[0]) + dot(direction[1], direction[1]);
    if norm_sq > 1.0 {
        let inv_norm = 1.0 / norm_sq.sqrt();
        for row in 0..2 {
            for col in 0..3 {
                direction[row][col] *= inv_norm;
            }
        }
    }
    direction
}

/// 勾配降下による OBB 最適化: 体積が増えたら前ステップへ戻して止める。
/// ステップが float 最小正規化数相当（1.1920928955078125e-06）未満でも止める。
#[allow(clippy::too_many_arguments)]
pub fn optimize_obb(
    data: &[f32],
    count: usize,
    stride: usize,
    initial: [Vec3; 2],
    max_iterations: i32,
    volume: VolumeFn,
    step_axes: StepAxesFn,
) -> ([Vec3; 2], f32) {
    let mut result = initial;
    let mut step = 0.001f32;
    let mut vol = volume(data, count, stride, result);
    for _ in 0..max_iterations {
        let previous = result;
        let direction = gradient(data, count, stride, result, 0.0001, volume);
        step = line_search(data, count, stride, result, step, direction, max_iterations, volume, step_axes);
        if step < 0.0 {
            break;
        }
        // 方向へ進める（軸組ステップシームを流用）。
        result = step_axes(result, direction, step);
        let last_volume = vol;
        vol = volume(data, count, stride, result);
        if last_volume < vol {
            vol = last_volume;
            result = previous;
            break;
        }
        if step < 1.192_092_9e-6 {
            break;
        }
    }
    (result, vol)
}

/// 頂点収集: 要素間隔（4 成分単位）で xyz を抜き出し、計算シームへ渡す。
pub fn gather_and_compute(
    src_data: &[f32],
    item_count: usize,
    element_index: i32,
    scale: f32,
    compute: &dyn Fn(&[[f32; 3]], f32) -> f32,
) -> f32 {
    let quad = element_index / 4;
    let mut gathered = Vec::with_capacity(item_count);
    for i in 0..item_count {
        let base = (i as i32 * quad) as usize;
        gathered.push([src_data[base], src_data[base + 1], src_data[base + 2]]);
    }
    compute(&gathered, scale)
}

/// 形状から幾何を構築する: 頂点があればストライド付き頂点として構築シームへ、
/// 無ければ三角形数と頂点数を 0 にする。
pub fn build_geometry_from_shape(
    shape_vertices: &[[f32; 4]],
    build: &mut dyn FnMut(&[[f32; 4]]),
) -> (i32, i32) {
    if !shape_vertices.is_empty() {
        build(shape_vertices);
        (0, shape_vertices.len() as i32)
    } else {
        (0, 0)
    }
}

/// 混合ポインタ式（1 引数版）: x は 0、y は a.x + t + 第2引数の整数値、
/// w は a.y。z は元の res の値を保持する（代入されない）。
pub fn mix_pointer_1(res: &mut [f32; 4], p0: [f32; 4], p1_as_int: i32, t: f32) {
    res[0] = 0.0;
    let a = p0;
    res[1] = a[0] + t + p1_as_int as f32;
    res[3] = a[1];
}

/// 混合ポインタ式（2 引数版）: y に第2・第3引数の整数値を加える。
pub fn mix_pointer_2(res: &mut [f32; 4], p0: [f32; 4], p1_as_int: i32, p2_as_int: i32, t: f32) {
    res[0] = 0.0;
    let a = p0;
    res[1] = a[0] + t + p1_as_int as f32 + p2_as_int as f32;
    res[3] = a[1];
}

/// 混合ポインタ式（3 引数版）: y に第2〜第4引数の整数値を加える。
pub fn mix_pointer_3(res: &mut [f32; 4], p0: [f32; 4], p1_as_int: i32, p2_as_int: i32, p3_as_int: i32, t: f32) {
    res[0] = 0.0;
    let a = p0;
    res[1] = a[0] + t + p1_as_int as f32 + p2_as_int as f32 + p3_as_int as f32;
    res[3] = a[1];
}

/// 範囲蓄積（部分）: 三角形単位で頂点先頭成分と行列先頭成分の和を蓄積し、
/// 混合シームの結果を加えて extents 先頭へ書き、center 先頭へ stride を書く。
/// 残り成分は名前つきシーム（統合時に接続）として残す。
pub fn accumulate_extents_first_component(
    verts: &[f32],
    matrix_first: &[f32],
    count: usize,
    stride: usize,
    mix: &dyn Fn(i32) -> i32,
) -> (f32, i32) {
    let n = count / 3;
    let mut acc = 0.0f32;
    let mut idx = 0usize;
    let mut nn = n;
    for _ in 0..n {
        acc += verts[idx] + matrix_first[0];
        idx += 4;
        nn = mix(nn as i32) as usize + nn;
    }
    let extents0 = acc + matrix_first[4] + nn as f32;
    (extents0, stride as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn threshold_check() {
        assert!(value_within_threshold(1.0, 1.05, 0.1));
        assert!(!value_within_threshold(1.0, 1.2, 0.1));
    }

    #[test]
    fn subtract_w() {
        let mut d = [[0.0, 0.0, 0.0, 5.0], [1.0, 2.0, 3.0, 4.0]];
        subtract_from_w(&mut d, 1.5);
        assert_eq!(d[0][3], 3.5);
        assert_eq!(d[1][3], 2.5);
    }

    #[test]
    fn unit_length_cases() {
        assert_eq!(is_unit_length(&[1.0, 0.0, 0.0], 0.01), 1);
        assert_eq!(is_unit_length(&[0.5, 0.0, 0.0], 0.01), 0);
        assert_eq!(is_unit_length(&[0.0, -0.99, 0.0], 0.02), 1);
    }

    #[test]
    fn mix_pointer_formulas() {
        let mut r = [9.0, 9.0, 9.0, 9.0];
        mix_pointer_1(&mut r, [2.0, 3.0, 0.0, 0.0], 5, 0.5);
        assert_eq!(r, [0.0, 7.5, 9.0, 3.0]);
        mix_pointer_2(&mut r, [2.0, 3.0, 0.0, 0.0], 5, 7, 0.5);
        assert_eq!(r[1], 14.5);
        mix_pointer_3(&mut r, [2.0, 3.0, 0.0, 0.0], 1, 2, 3, 0.0);
        assert_eq!(r[1], 8.0);
    }

    #[test]
    fn volume_product_order() {
        let v = orthonormalized_volume(&[], 0, 0, [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]], &|_, _, _, _| [2.0, 3.0, 4.0]);
        assert_eq!(v, 24.0);
    }
}
