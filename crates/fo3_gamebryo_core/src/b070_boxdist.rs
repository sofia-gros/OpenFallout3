//! B070 下書き: 有向ボックスへの距離 (点のクランプ、面処理、線分-ボックス)。
//!
//! 台帳要素トレースの計算順序をそのまま写す下書き。検証は後段フェーズ。

/// 3成分ベクトル。
pub type V3 = [f32; 3];

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// 有向ボックス (中心・3軸・3つの半幅)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OrientedBox {
    /// 中心。
    pub center: V3,
    /// 軸 0。
    pub axis0: V3,
    /// 軸 1。
    pub axis1: V3,
    /// 軸 2。
    pub axis2: V3,
    /// 半幅 0。
    pub extent0: f32,
    /// 半幅 1。
    pub extent1: f32,
    /// 半幅 2。
    pub extent2: f32,
}

impl OrientedBox {
    /// 軸を添字で得る。
    pub fn axis(&self, i: usize) -> V3 {
        [self.axis0, self.axis1, self.axis2][i]
    }
    /// 半幅を添字で得る。
    pub fn extent(&self, i: usize) -> f32 {
        [self.extent0, self.extent1, self.extent2][i]
    }
}

// ---------------------------------------------------------------------------
// G352:251 / 465 点と有向ボックスの二乗距離
// ---------------------------------------------------------------------------

/// 点と有向ボックスの二乗距離を返し、ボックス座標系での最近点を out へ書く。
pub fn sqr_distance_point_oriented_box(
    point: V3,
    bx: &OrientedBox,
    out: &mut [f32; 3],
) -> f32 {
    let mut sqr_dist = 0.0f32;
    let diff = sub(point, bx.center);
    let mut closest = [0.0f32; 3];
    for i in 0..3 {
        closest[i] = dot(diff, bx.axis(i));
        let e = bx.extent(i);
        if closest[i] < -e {
            let delta = closest[i] + e;
            sqr_dist += delta * delta;
            closest[i] = -e;
        } else if closest[i] > e {
            let delta = closest[i] - e;
            sqr_dist += delta * delta;
            closest[i] = e;
        }
    }
    *out = closest;
    sqr_dist
}

// ---------------------------------------------------------------------------
// G352:252 / 466 ボックス座標の点をボックスへクランプする
// ---------------------------------------------------------------------------

/// 点 (ボックス座標) を各軸でクランプし、はみ出し分の二乗を加算する。
pub fn clamp_point_to_box(extents: [f32; 3], point: &mut [f32; 3], sqr_distance: &mut f32) {
    for i in 0..3 {
        let e = extents[i];
        if point[i] < -e {
            let d = e + point[i];
            *sqr_distance += d * d;
            point[i] = -e;
        } else if point[i] > e {
            let d = point[i] - e;
            *sqr_distance += d * d;
            point[i] = e;
        }
    }
}

// ---------------------------------------------------------------------------
// G352:254 / 468 面処理 (2軸の積比較で面か辺かを決める)
// ---------------------------------------------------------------------------

/// 面処理: 点が面の外にある前提で、軸順 (a0, a1, a2) に沿って処理する。
pub fn box_face_process(
    extents: [f32; 3],
    a0: usize,
    a1: usize,
    a2: usize,
    point: &mut [f32; 3],
    dir: [f32; 3],
    l_param: &mut f32,
    sqr_distance: &mut f32,
) {
    let pm_e0 = point[a0] - extents[a0];
    let pm_e1 = point[a1] - extents[a1];
    let prod0 = dir[a1] * pm_e0;
    let prod1 = dir[a0] * pm_e1;
    if prod0 >= prod1 {
        point[a0] = extents[a0];
        let pp_e1 = point[a1] + extents[a1];
        let t = prod0 - dir[a0] * pp_e1;
        if t >= 0.0 {
            let lsqr = dir[a0] * dir[a0] + dir[a1] * dir[a1];
            let inv_lsqr = 1.0 / lsqr;
            *sqr_distance += t * t * inv_lsqr;
            point[a1] = -extents[a1];
            *l_param = -(dir[a0] * pm_e0 + dir[a1] * pp_e1) * inv_lsqr;
        } else {
            let inv = 1.0 / dir[a0];
            point[a1] -= prod0 * inv;
            *l_param = -pm_e0 * inv;
        }
    } else {
        point[a1] = extents[a1];
        let pp_e0 = point[a0] + extents[a0];
        let t = prod1 - dir[a1] * pp_e0;
        if t >= 0.0 {
            let lsqr = dir[a0] * dir[a0] + dir[a1] * dir[a1];
            let inv_lsqr = 1.0 / lsqr;
            *sqr_distance += t * t * inv_lsqr;
            point[a0] = -extents[a0];
            let projection = dir[a1] * pm_e1 + dir[a0] * pp_e0;
            *l_param = -projection * inv_lsqr;
        } else {
            let inv = 1.0 / dir[a1];
            point[a0] -= prod1 * inv;
            *l_param = -pm_e1 * inv;
        }
    }
    if point[a2] < -extents[a2] {
        let t = point[a2] + extents[a2];
        *sqr_distance += t * t;
        point[a2] = -extents[a2];
    } else if point[a2] > extents[a2] {
        let t = point[a2] - extents[a2];
        *sqr_distance += t * t;
        point[a2] = extents[a2];
    }
}

// ---------------------------------------------------------------------------
// G352:469 面到達処理 (軸0の面へ進み、残り2軸をクランプする)
// ---------------------------------------------------------------------------

/// 面到達処理: 軸 a0 の正の面までのパラメータを求め、a1/a2 をクランプする。
pub fn box_face_reach(
    extents: [f32; 3],
    a0: usize,
    a1: usize,
    a2: usize,
    point: &mut [f32; 3],
    dir: [f32; 3],
    param: &mut f32,
    sqr_distance: &mut f32,
) {
    *param = (extents[a0] - point[a0]) / dir[a0];
    point[a0] = extents[a0];
    for &ai in &[a1, a2] {
        if point[ai] < -extents[ai] {
            let delta = point[ai] + extents[ai];
            *sqr_distance += delta * delta;
            point[ai] = -extents[ai];
        } else if point[ai] > extents[ai] {
            let delta = point[ai] - extents[ai];
            *sqr_distance += delta * delta;
            point[ai] = extents[ai];
        }
    }
}

// ---------------------------------------------------------------------------
// G352:253 面処理その2 (符号つき距離つき) — 中核のみ
// ---------------------------------------------------------------------------

/// 面処理その2: 方向と点の符号つき超過から面内解を1つ求める。
///
/// 最初の面内分岐のみ着地する。辺・角の分岐はシームへ委ねる (部分着地)。
#[allow(clippy::too_many_arguments)]
pub fn box_face_process_signed(
    extents: [f32; 3],
    i0: usize,
    i1: usize,
    i2: usize,
    point: &mut [f32; 3],
    dir: [f32; 3],
    pm_e: [f32; 3],
    l_param: &mut f32,
    sqr_distance: &mut f32,
    edge_seam: &dyn Fn(&mut [f32; 3], &mut f32, &mut f32),
) {
    let f_pm_e0 = pm_e[i0];
    let f_dir0 = dir[i0];
    let mut pp_e = [0.0f32; 3];
    pp_e[i1] = point[i1] + extents[i1];
    pp_e[i2] = point[i2] + extents[i2];
    if dir[i0] * pp_e[i1] >= dir[i1] * f_pm_e0 && dir[i0] * pp_e[i2] >= dir[i2] * f_pm_e0 {
        point[i0] = extents[i0];
        let inv = 1.0 / f_dir0;
        point[i1] -= dir[i1] * f_pm_e0 * inv;
        point[i2] -= dir[i2] * f_pm_e0 * inv;
        *l_param = -f_pm_e0 * inv;
        let _ = sqr_distance;
        return;
    }
    edge_seam(point, l_param, sqr_distance);
}

// ---------------------------------------------------------------------------
// G352:467 面処理の振り分け (積の大小で軸順を決める)
// ---------------------------------------------------------------------------

/// 振り分け: 点と方向から超過ベクトルを作り、積の大小で軸順を決めて
/// 符号つき面処理へ委ねる。
pub fn box_face_dispatch(
    extents: [f32; 3],
    point: &mut [f32; 3],
    dir: [f32; 3],
    l_param: &mut f32,
    sqr_distance: &mut f32,
    edge_seam: &dyn Fn(&mut [f32; 3], &mut f32, &mut f32),
) {
    let pm_e = [
        point[0] - extents[0],
        point[1] - extents[1],
        point[2] - extents[2],
    ];
    let prod_dx_py = dir[0] * pm_e[1];
    let prod_dy_px = dir[1] * pm_e[0];
    if prod_dy_px >= prod_dx_py {
        let prod_dz_px = dir[2] * pm_e[0];
        let prod_dx_pz = dir[0] * pm_e[2];
        if prod_dz_px >= prod_dx_pz {
            box_face_process_signed(extents, 0, 1, 2, point, dir, pm_e, l_param, sqr_distance, edge_seam);
        } else {
            box_face_process_signed(extents, 2, 0, 1, point, dir, pm_e, l_param, sqr_distance, edge_seam);
        }
    } else {
        let prod_dz_py = dir[2] * pm_e[1];
        let prod_dy_pz = dir[1] * pm_e[2];
        if prod_dz_py >= prod_dy_pz {
            box_face_process_signed(extents, 1, 2, 0, point, dir, pm_e, l_param, sqr_distance, edge_seam);
        } else {
            box_face_process_signed(extents, 2, 0, 1, point, dir, pm_e, l_param, sqr_distance, edge_seam);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unit_box() -> OrientedBox {
        OrientedBox {
            center: [0.0; 3],
            axis0: [1.0, 0.0, 0.0],
            axis1: [0.0, 1.0, 0.0],
            axis2: [0.0, 0.0, 1.0],
            extent0: 1.0,
            extent1: 1.0,
            extent2: 1.0,
        }
    }

    #[test]
    fn point_box_outside() {
        let bx = unit_box();
        let mut out = [0.0; 3];
        // 点 (3, 0.5, 0): x が 2 はみ出し → 二乗距離 4、最近点 x=1。
        let d = sqr_distance_point_oriented_box([3.0, 0.5, 0.0], &bx, &mut out);
        assert_eq!(d, 4.0);
        assert_eq!(out, [1.0, 0.5, 0.0]);
    }

    #[test]
    fn point_box_inside_zero() {
        let bx = unit_box();
        let mut out = [0.0; 3];
        assert_eq!(
            sqr_distance_point_oriented_box([0.25, -0.5, 0.75], &bx, &mut out),
            0.0
        );
        assert_eq!(out, [0.25, -0.5, 0.75]);
    }

    #[test]
    fn clamp_accumulates() {
        let mut p = [2.0, -3.0, 0.5];
        let mut d = 0.0;
        clamp_point_to_box([1.0, 1.0, 1.0], &mut p, &mut d);
        assert_eq!(p, [1.0, -1.0, 0.5]);
        assert_eq!(d, 1.0 + 4.0);
    }
}
