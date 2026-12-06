//! 有向境界ボックス (OBB) ツリーの構築計算。
//!
//! 三角形群から重み付き共分散・三角形境界・分割・ツリー構築を行い、
//! 葉同士の衝突記録とスワップテストを実装する。
//! ワールド境界の更新や形状文脈の衝突判定はシームに置く。

use std::cell::Cell;

pub use crate::b039_obb_collide::{
    leaf_collide, run_swap_tests, CollideRecord, SwapShape, SwapTarget,
};

/// OBB ノードの状態。葉も同じ構造で表し、端末かどうかはシームで判定する。
#[derive(Debug)]
pub struct ObbNodeState {
    /// 子ノード A（なし = 未構築）
    pub child_a: Option<Box<ObbNodeState>>,
    /// 子ノード B（なし = 未構築）
    pub child_b: Option<Box<ObbNodeState>>,
    /// ワールド境界の世代 ID
    pub bounds_id: Cell<i32>,
    /// 中心座標
    pub center: [f32; 3],
    /// 姿勢行列の 3 行
    pub matrix_rows: [[f32; 3]; 3],
    /// 各軸の広がり（半分）
    pub extent: [f32; 3],
    /// 境界タグ（構築時の引数を保持）
    pub bounds_tag: i32,
    /// 葉の形状値（速度相当、ゼロベクトルは静止を表す）
    pub shape_value: [f32; 3],
    /// 葉の形状トークン（スワップテストのレジストリ添字）
    pub shape_token: usize,
    /// 葉が表す三角形の添字
    pub triangle_index: u16,
}

impl Default for ObbNodeState {
    fn default() -> Self {
        Self {
            child_a: None,
            child_b: None,
            bounds_id: Cell::new(0),
            center: [0.0; 3],
            matrix_rows: [[0.0; 3]; 3],
            extent: [0.0; 3],
            bounds_tag: 0,
            shape_value: [0.0; 3],
            shape_token: 0,
            triangle_index: 0,
        }
    }
}

impl ObbNodeState {
    /// 子ノードをどちらか一方でも持っているか。
    pub fn has_children(&self) -> bool {
        self.child_a.is_some() || self.child_b.is_some()
    }
}

/// 三角形の 3 頂点添字を取り出す。
fn triangle_indices(indices: &[u16], tri: i32) -> (usize, usize, usize) {
    let base = (tri as usize) * 3;
    (
        indices[base] as usize,
        indices[base + 1] as usize,
        indices[base + 2] as usize,
    )
}

/// 重み付き共分散を計算する。
///
/// `tri_list[start..=end]` の各三角形について、重心と頂点の二乗和を
/// 重み付きで累積し、中心と共分散行列（対称 6 成分）を返す。
/// 戻り値は (中心, 行列) の順。
#[allow(clippy::too_many_arguments)]
pub fn compute_weighted_covariance(
    indices: &[u16],
    vertices: &[[f32; 3]],
    weights: &[f32],
    centroids: &[[f32; 3]],
    start: i32,
    end: i32,
    tri_list: &[i32],
) -> ([f32; 3], [[f32; 3]; 3]) {
    let mut sum = [0.0f32; 3];
    let mut total_weight = 0.0f32;
    let mut cov = [0.0f32; 6];
    let mut i = start as u16;
    while (i as i32) <= end {
        let tri = tri_list[i as usize];
        let (i0, i1, i2) = triangle_indices(indices, tri);
        let p0 = vertices[i0];
        let p1 = vertices[i1];
        let p2 = vertices[i2];
        let c = centroids[tri as usize];
        let w = weights[tri as usize];
        total_weight += w;
        for axis in 0..3 {
            sum[axis] += c[axis] * w;
        }
        cov[0] += (c[0] * c[0] + p0[0] * p0[0] + p1[0] * p1[0] + p2[0] * p2[0]) * w;
        cov[1] += (c[0] * c[1] + p0[0] * p0[1] + p1[0] * p1[1] + p2[0] * p2[1]) * w;
        cov[2] += (c[0] * c[2] + p0[0] * p0[2] + p1[0] * p1[2] + p2[0] * p2[2]) * w;
        cov[3] += (c[1] * c[1] + p0[1] * p0[1] + p1[1] * p1[1] + p2[1] * p2[1]) * w;
        cov[4] += (c[1] * c[2] + p0[1] * p0[2] + p1[1] * p1[2] + p2[1] * p2[2]) * w;
        cov[5] += (c[2] * c[2] + p0[2] * p0[2] + p1[2] * p1[2] + p2[2] * p2[2]) * w;
        i = i.wrapping_add(1);
    }
    let inv_weight = 1.0 / total_weight;
    let factor = inv_weight * 0.25;
    let center = [
        sum[0] * inv_weight,
        sum[1] * inv_weight,
        sum[2] * inv_weight,
    ];
    let m01 = factor * cov[1] - center[0] * center[1];
    let m02 = factor * cov[2] - center[0] * center[2];
    let m12 = factor * cov[4] - center[1] * center[2];
    let matrix = [
        [factor * cov[0] - center[0] * center[0], m01, m02],
        [m01, factor * cov[3] - center[1] * center[1], m12],
        [m02, m12, factor * cov[5] - center[2] * center[2]],
    ];
    (center, matrix)
}

impl ObbNodeState {
    /// 三角形境界を計算して中心・姿勢・広がりを更新する。
    ///
    /// 共分散から得た中心と姿勢で全頂点を射影し、最小・最大から
    /// 広がりと中点を求めて中心を補正する。共分散行列から姿勢行列を
    /// 得る固有分解シームは、共分散行列をそのまま姿勢として使う形で
    /// 置く。境界の詳細更新は `on_bounds` シームへ通知する。
    #[allow(clippy::too_many_arguments)]
    pub fn compute_triangle_bounds(
        &mut self,
        tag: i32,
        indices: &[u16],
        vertices: &[[f32; 3]],
        weights: &[f32],
        centroids: &[[f32; 3]],
        start: i32,
        end_tri: i32,
        tri_map: &[i32],
        on_bounds: &mut dyn FnMut(&ObbNodeState),
    ) {
        let (cov_center, cov_matrix) = compute_weighted_covariance(
            indices, vertices, weights, centroids, start, end_tri, tri_map,
        );
        let mut origin = cov_center;
        let mat = cov_matrix;
        self.center = cov_center;
        self.matrix_rows = mat;
        let flat = [
            mat[0][0], mat[0][1], mat[0][2], mat[1][0], mat[1][1], mat[1][2], mat[2][0],
            mat[2][1], mat[2][2],
        ];
        let mut lower = [0.0f32; 3];
        let mut upper = [0.0f32; 3];
        let mut index = start as u16;
        if (index as i32) <= end_tri {
            loop {
                let (i0, i1, i2) = triangle_indices(indices, tri_map[index as usize]);
                for p in [vertices[i0], vertices[i1], vertices[i2]] {
                    let delta = [p[0] - origin[0], p[1] - origin[1], p[2] - origin[2]];
                    let proj = [
                        delta[0] * flat[0] + delta[1] * flat[1] + delta[2] * flat[2],
                        delta[0] * mat[1][0] + delta[1] * mat[1][1] + delta[2] * mat[1][2],
                        delta[0] * flat[6] + delta[1] * flat[7] + delta[2] * flat[8],
                    ];
                    for axis in 0..3 {
                        if proj[axis] < lower[axis] {
                            lower[axis] = proj[axis];
                        } else if proj[axis] > upper[axis] {
                            upper[axis] = proj[axis];
                        }
                    }
                }
                index = index.wrapping_add(1);
                if (index as i32) > end_tri {
                    break;
                }
            }
        }
        self.extent = [
            (upper[0] - lower[0]) * 0.5,
            (upper[1] - lower[1]) * 0.5,
            (upper[2] - lower[2]) * 0.5,
        ];
        let midpoint = [
            (upper[0] + lower[0]) * 0.5,
            (upper[1] + lower[1]) * 0.5,
            (upper[2] + lower[2]) * 0.5,
        ];
        for axis in 0..3 {
            origin[axis] += mat[0][axis] * midpoint[0]
                + mat[1][axis] * midpoint[1]
                + mat[2][axis] * midpoint[2];
        }
        self.center = origin;
        on_bounds(self);
        self.bounds_tag = tag;
    }

    /// 頂点群を姿勢の各軸で左右へ振り分ける分割。
    ///
    /// 軸ごとに中心平面で符号を判定し、正は左詰め、負は右詰め、
    /// ゼロは中点添字との比較で振り分ける。全軸で振り分けが
    /// 完了しなければ中点で二分して入力をそのまま複写する。
    /// 戻り値は (左端, 右端) の順。
    pub fn partition_indices(
        &self,
        vertices: &[[f32; 3]],
        first: i32,
        last: i32,
        src_indices: &[i32],
        dst_indices: &mut [i32],
    ) -> (i32, i32) {
        let middle = (first + last) / 2;
        let mut out_left = first - 1;
        let mut out_right = last + 1;
        let mut axis = 0usize;
        loop {
            if out_left >= first && out_right <= last {
                break;
            }
            out_left = first - 1;
            out_right = last + 1;
            for k in first..=last {
                let idx = src_indices[k as usize];
                let point = vertices[idx as usize];
                let diff = [
                    point[0] - self.center[0],
                    point[1] - self.center[1],
                    point[2] - self.center[2],
                ];
                let normal = self.matrix_rows[axis];
                let proj =
                    diff[0] * normal[0] + diff[1] * normal[1] + diff[2] * normal[2];
                if proj > 0.0 {
                    out_left += 1;
                    dst_indices[out_left as usize] = idx;
                } else if proj < 0.0 {
                    out_right -= 1;
                    dst_indices[out_right as usize] = idx;
                } else if k <= middle {
                    out_left += 1;
                    dst_indices[out_left as usize] = idx;
                } else {
                    out_right -= 1;
                    dst_indices[out_right as usize] = idx;
                }
            }
            axis += 1;
            if axis >= 3 {
                break;
            }
        }
        if axis == 3 && (out_left < first || out_right > last) {
            out_left = middle;
            out_right = middle + 1;
            for k in first..=last {
                dst_indices[k as usize] = src_indices[k as usize];
            }
        }
        (out_left, out_right)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn has_children_reflects_either_child() {
        let mut node = ObbNodeState::default();
        assert!(!node.has_children());
        node.child_b = Some(Box::new(ObbNodeState::default()));
        assert!(node.has_children());
    }

    #[test]
    fn covariance_of_single_triangle() {
        // 重心 (1,1,0)、頂点 (0,0,0) (3,0,0) (0,3,0)、重み 2
        let vertices = [[0.0, 0.0, 0.0], [3.0, 0.0, 0.0], [0.0, 3.0, 0.0]];
        let indices = [0u16, 1, 2];
        let centroids = [[1.0, 1.0, 0.0]];
        let weights = [2.0];
        let tri_list = [0];
        let (center, m) = compute_weighted_covariance(
            &indices, &vertices, &weights, &centroids, 0, 0, &tri_list,
        );
        assert_eq!(center, [1.0, 1.0, 0.0]);
        // cov[0] = (1 + 0 + 9 + 0) * 2 = 20; factor = (1/2)*0.25 = 0.125
        // m00 = 0.125*20 - 1 = 1.5
        assert_eq!(m[0][0], 1.5);
        // cov[1] = (1 + 0 + 0 + 0) * 2 = 2; m01 = 0.25 - 1 = -0.75
        assert_eq!(m[0][1], -0.75);
        assert_eq!(m[1][0], -0.75);
    }

    #[test]
    fn swap_tests_combine_results() {
        fn one(_: &mut CollideRecord) -> i32 {
            1
        }
        fn two(_: &mut CollideRecord) -> i32 {
            2
        }
        let shapes = [
            SwapShape { test_target: Some(0) },
            SwapShape { test_target: Some(1) },
        ];
        let targets = [
            SwapTarget { test_fn: Some(one) },
            SwapTarget { test_fn: Some(two) },
        ];
        let mut record = CollideRecord {
            shape_a: Some(0),
            shape_b: Some(1),
            ..Default::default()
        };
        assert_eq!(run_swap_tests(&mut record, &shapes, &targets), 2);
        // 入れ替えは戻されない
        assert_eq!(record.shape_a, Some(1));
        assert_eq!(record.shape_b, Some(0));
    }

    #[test]
    fn leaf_collide_stationary_midpoint() {
        let mut a = ObbNodeState::default();
        a.center = [0.0, 0.0, 0.0];
        let mut b = ObbNodeState::default();
        b.center = [2.0, 0.0, 0.0];
        let mut ctx = |_: &ObbNodeState, _: &ObbNodeState, _: &mut f32, _: &mut [f32; 3]| 0;
        let mut proj = |_: &ObbNodeState, _: [f32; 3], n: &mut [f32; 3]| *n = [0.0, 1.0, 0.0];
        let shapes = [SwapShape::default(), SwapShape::default()];
        let (result, hit, record) =
            leaf_collide(&a, &b, 1, 2, 3, 4, &mut ctx, &mut proj, &shapes, &[]);
        assert!(hit);
        assert_eq!(record.point, [1.0, 0.0, 0.0]);
        assert_eq!(record.arg_c, 3);
        assert_eq!(result, 0);
    }

    #[test]
    fn partition_splits_by_sign() {
        let mut node = ObbNodeState::default();
        node.center = [0.0, 0.0, 0.0];
        node.matrix_rows = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        let vertices = [[2.0, 0.0, 0.0], [-2.0, 0.0, 0.0]];
        let src = [0, 1];
        let mut dst = [0; 2];
        let (left, right) = node.partition_indices(&vertices, 0, 1, &src, &mut dst);
        assert_eq!(dst[left as usize], 0);
        assert_eq!(dst[right as usize], 1);
    }
}
