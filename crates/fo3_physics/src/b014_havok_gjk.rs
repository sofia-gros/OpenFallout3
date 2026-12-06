//! B014 下書き: GJK 系（シンプレックス削減・衝突行列演算・平面掃引・格子量子化）。
//!
//! 行列の回転／平行移動の成分式と掃引・量子化のループは台帳トレースの
//! 演算順序どおりに写し、形状問い合わせは名前つきシームにする。

use crate::b014_havok_math::Vec4;

/// 3 成分ベクトル。
pub type Vec3 = [f32; 3];

fn sub3(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// 衝突行列ビュー（4 行 × 4 成分）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CollisionMatrixView {
    /// 行 0。
    pub row0: Vec4,
    /// 行 1。
    pub row1: Vec4,
    /// 行 2。
    pub row2: Vec4,
    /// 行 3（平行移動）。
    pub row3: Vec4,
}

impl CollisionMatrixView {
    /// 回転のみ適用: dst = row2*z + (row0*x + row1*y)（成分ごと）、第 4 成分は 0。
    pub fn rotate3(&self, v: Vec4) -> Vec4 {
        let mut dst = [0.0f32; 4];
        for i in 0..3 {
            dst[i] = self.row2[i] * v[2] + (self.row0[i] * v[0] + self.row1[i] * v[1]);
        }
        dst[3] = 0.0;
        dst
    }

    /// 回転＋平行移動: dst = 回転結果 + row3（成分ごと）、第 4 成分は 0。
    pub fn transform_position3(&self, v: Vec4) -> Vec4 {
        let mut dst = [0.0f32; 4];
        for i in 0..3 {
            dst[i] = (self.row2[i] * v[2] + (self.row0[i] * v[0] + self.row1[i] * v[1])) + self.row3[i];
        }
        dst[3] = 0.0;
        dst
    }
}

/// シンプレックス削減の作業領域。
#[derive(Debug, Clone, PartialEq)]
pub struct Simplex {
    /// 頂点列 A。
    pub vertices_a: [Vec3; 4],
    /// 頂点列 B。
    pub vertices_b: [Vec3; 4],
    /// サポート点列 B。
    pub support_b: [Vec3; 4],
    /// A の有効数。
    pub count_a: usize,
    /// B の有効数。
    pub count_b: usize,
}

/// シンプレックス削減の判定シーム。
pub trait SimplexSeam {
    /// 点が相手シンプレックス内にあるかの判定（戻り値 14 が「内」）。
    fn point_test(&mut self, point: &Vec3, simplex: &[Vec3], count: usize) -> i32;
    /// 2 線分の最近接距離の二乗。
    fn segment_pair_distance_sq(&mut self, p_a: &Vec3, dir_a: &Vec3, p_b: &Vec3, dir_b: &Vec3) -> f32;
}

/// シンプレックスの辺削減。
///
/// B が 3 点なら A の各点を B に対して判定し、当たれば A を 1 点へ潰す（対称も同様）。
/// その後、辺の全組合せで最近接ペアを探し、3 点側の不要な頂点を末尾と入れ替えて減らす。
/// `edge_next` は辺の終端添字表（元の添字表相当、呼び出し側が与える）。
pub fn simplex_reduce<S: SimplexSeam>(sx: &mut Simplex, seam: &mut S, edge_next: &[usize]) {
    if sx.count_b == 3 {
        for i in 0..sx.count_a {
            let p = sx.vertices_a[i];
            if seam.point_test(&p, &sx.vertices_b, sx.count_b) == 14 {
                sx.vertices_a[0] = sx.vertices_a[i];
                sx.count_a = 1;
                return;
            }
        }
    }
    if sx.count_a == 3 {
        for j in 0..sx.count_b {
            let p = sx.vertices_b[j];
            if seam.point_test(&p, &sx.vertices_a, sx.count_a) == 14 {
                sx.support_b[0] = sx.support_b[j];
                sx.vertices_b[0] = sx.vertices_b[j];
                sx.count_b = 1;
                return;
            }
        }
    }
    let mut best_distance = f32::MAX;
    let edges_a = 1 + 2 * usize::from(sx.count_a == 3);
    let edges_b = 1 + 2 * usize::from(sx.count_b == 3);
    let mut best_a = 0usize;
    let mut best_b = 0usize;
    for i in 0..edges_a {
        for j in 0..edges_b {
            let dir_a = sub3(sx.vertices_a[edge_next[i + 2]], sx.vertices_a[i]);
            let dir_b = sub3(sx.vertices_b[edge_next[j + 2]], sx.vertices_b[j]);
            let d = seam.segment_pair_distance_sq(&sx.vertices_a[i], &dir_a, &sx.vertices_b[j], &dir_b);
            if d < best_distance {
                best_distance = d;
                best_a = i;
                best_b = j;
            }
        }
    }
    if edges_a == 3 {
        sx.count_a -= 1;
        let na = sx.count_a;
        sx.vertices_a[edge_next[best_a]] = sx.vertices_a[na];
    }
    if edges_b == 3 {
        sx.count_b -= 1;
        let destination = edge_next[best_b];
        let nb = sx.count_b;
        sx.support_b[destination] = sx.support_b[nb];
        sx.vertices_b[destination] = sx.vertices_b[nb];
    }
}

/// 衝突スクラッチ（形状頂点と解法結果の置き場）。
#[derive(Debug, Clone, PartialEq)]
pub struct CollisionScratch {
    /// A の頂点列（先頭が代表サポート点）。
    pub vertices_a: [Vec4; 4],
    /// B のサポート点列。
    pub support_b: [Vec4; 4],
    /// B の頂点列（先頭が代表点）。
    pub vertices_b: [Vec4; 4],
    /// 解法が入力を作り替えたか。
    pub changed: bool,
}

/// 衝突エントリの解法シーム。
pub trait CollisionEntrySeam {
    /// スクラッチ解法を実行し、法線（第 4 成分 = 距離）を返す。
    fn solve(&mut self, scratch: &mut CollisionScratch) -> Vec4;
    /// 作り替えられた入力を書き戻す。
    fn write_back_input(&mut self);
}

/// 衝突エントリ本体: 解法 → 距離 d の算出 → 法線の回転出力 →
/// 閾値内なら サポート点で法線を押し出して位置出力し 0、そうでなければ 1。
#[allow(clippy::too_many_arguments)]
pub fn collision_entry(
    seam: &mut dyn CollisionEntrySeam,
    matrix: &CollisionMatrixView,
    radius_a: f32,
    radius_b: f32,
    threshold: f32,
    count_a: usize,
    count_b: usize,
    scratch: &mut CollisionScratch,
    out: &mut Vec4,
    out2: &mut Vec4,
) -> i32 {
    let mut normal = seam.solve(scratch);
    if scratch.changed {
        seam.write_back_input();
    }
    let w = normal[3];
    let d = (w - radius_a) - radius_b;
    *out = matrix.rotate3(normal);
    out[3] = d;
    if threshold > d {
        let (bb, support) = if count_a == 1 {
            (radius_b - w, scratch.vertices_a[0])
        } else if count_b == 1 {
            (radius_b, scratch.support_b[0])
        } else {
            (radius_b - w, scratch.vertices_b[0])
        };
        for i in 0..3 {
            normal[i] = normal[i] * bb + support[i];
        }
        *out2 = matrix.transform_position3(normal);
        return 0;
    }
    1
}

/// 平面集合に対する凸掃引の接触探索シーム（戻り値 Some = 接触が得られた）。
pub trait PlaneSweepSeam<C> {
    /// 指定平面と他平面群から接触点を構成する。
    fn find_contact(&mut self, planes: &[Vec4], skip1: i32, skip2: i32, index: usize) -> Option<C>;
}

fn dot3(a: Vec4, b: Vec4) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn dot4(a: Vec4, b: Vec4) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3]
}

/// 平面集合を方向へ掃引し、最も近い接触距離と接触列を求める。
///
/// skip1/skip2 の平面は飛ばす。分母（平面と方向の内積）が 1e-8 超の平面だけが対象。
/// 距離が最良より誤差範囲内なら接触を追加し、明確に近ければ接触列を作り替える。
/// `initial_best` と `epsilon` は元の大域定数に対応する入力。
pub fn convex_plane_sweep<C: Clone>(
    seam: &mut dyn PlaneSweepSeam<C>,
    direction: Vec4,
    planes: &[Vec4],
    skip1: i32,
    skip2: i32,
    position: &mut Vec4,
    contacts: &mut Vec<C>,
    initial_best: f32,
    epsilon: f32,
) -> bool {
    let mut best = initial_best;
    let mut found = false;
    for i in 0..planes.len() {
        if i as i32 == skip1 || i as i32 == skip2 {
            continue;
        }
        let denom = dot3(planes[i], direction);
        if denom > 1e-8 {
            position[3] = 1.0;
            let num = dot4(planes[i], *position);
            let dist = -num / denom.abs();
            if dist < best + epsilon {
                if let Some(contact) = seam.find_contact(planes, skip1, skip2, i) {
                    found = true;
                    let diff = dist - best;
                    if diff.abs() < epsilon {
                        contacts.push(contact);
                    } else {
                        contacts.clear();
                        contacts.push(contact);
                        best = dist;
                    }
                }
            }
        }
    }
    found
}

/// 格子量子化: 頂点群を境界箱内の格子へ吸着させる。
///
/// 境界は全頂点の最小・最大を 0.01 ずつ広げたもの。幅を (解像度−1) で割り
/// ステップとし、各頂点を正規化 → 符号化／復号（シーム）→ [0, 解像度−1] へ
/// 丸め → 戻す、の順で処理する。
pub fn grid_quantize_vertices(
    vertices: &mut [Vec3],
    resolution: i32,
    encode_decode: &mut dyn FnMut(Vec3) -> Vec3,
) {
    let mut lower = [f32::MAX; 3];
    let mut upper = [f32::MIN; 3];
    for v in vertices.iter() {
        for i in 0..3 {
            lower[i] = lower[i].min(v[i]);
            upper[i] = upper[i].max(v[i]);
        }
    }
    let border = 0.01f32;
    for i in 0..3 {
        lower[i] -= border;
        upper[i] += border;
    }
    let width = [upper[0] - lower[0], upper[1] - lower[1], upper[2] - lower[2]];
    let domain_value = (resolution - 1) as f32;
    let domain = [domain_value; 3];
    let step = [width[0] / domain[0], width[1] / domain[1], width[2] / domain[2]];
    let reciprocal = [domain[0] / width[0], domain[1] / width[1], domain[2] / width[2]];
    for v in vertices.iter_mut() {
        let mut value = [v[0] - lower[0], v[1] - lower[1], v[2] - lower[2]];
        for i in 0..3 {
            value[i] *= reciprocal[i];
        }
        value = encode_decode(value);
        for i in 0..3 {
            value[i] = value[i].max(0.0);
            value[i] = value[i].min(domain[i]);
            value[i] *= step[i];
        }
        *v = [value[0] + lower[0], value[1] + lower[1], value[2] + lower[2]];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotate3_formula() {
        let m = CollisionMatrixView {
            row0: [1.0, 0.0, 0.0, 9.0],
            row1: [0.0, 1.0, 0.0, 9.0],
            row2: [0.0, 0.0, 1.0, 9.0],
            row3: [10.0, 20.0, 30.0, 9.0],
        };
        assert_eq!(m.rotate3([2.0, 3.0, 4.0, 7.0]), [2.0, 3.0, 4.0, 0.0]);
        assert_eq!(m.transform_position3([2.0, 3.0, 4.0, 7.0]), [12.0, 23.0, 34.0, 0.0]);
    }

    #[test]
    fn plane_sweep_picks_nearest() {
        struct Seam;
        impl PlaneSweepSeam<i32> for Seam {
            fn find_contact(&mut self, _p: &[Vec4], _s1: i32, _s2: i32, index: usize) -> Option<i32> {
                Some(index as i32)
            }
        }
        // 方向 (1,0,0)。平面 x = -2 → 距離 2、平面 x = -5 → 距離 5。
        let planes = [
            [1.0, 0.0, 0.0, 2.0],
            [1.0, 0.0, 0.0, 5.0],
        ];
        let mut pos = [0.0, 0.0, 0.0, 0.0];
        let mut contacts = Vec::new();
        let found = convex_plane_sweep(
            &mut Seam, [1.0, 0.0, 0.0, 0.0], &planes, -1, -1, &mut pos, &mut contacts, f32::MAX, 1e-6,
        );
        assert!(found);
        // 距離は dist = -num/denom: 平面 0 は -2、平面 1 は -5 で、
        // より小さい平面 1 が最良として残る（接触列は作り替えられる）。
        assert_eq!(contacts, vec![1]);
        assert_eq!(pos[3], 1.0);
    }

    #[test]
    fn grid_quantize_identity_roundtrip() {
        let mut verts = [[0.0, 0.0, 0.0], [1.0, 1.0, 1.0]];
        grid_quantize_vertices(&mut verts, 11, &mut |v| v);
        // 恒等符号化なら端点はほぼ元の位置へ戻る。
        assert!(verts[0][0].abs() < 1e-6);
        assert!((verts[1][0] - 1.0).abs() < 1e-6);
    }

    #[test]
    fn simplex_reduce_inside_case() {
        struct Seam;
        impl SimplexSeam for Seam {
            fn point_test(&mut self, _p: &Vec3, _s: &[Vec3], _c: usize) -> i32 { 14 }
            fn segment_pair_distance_sq(&mut self, _a: &Vec3, _da: &Vec3, _b: &Vec3, _db: &Vec3) -> f32 { 0.0 }
        }
        let mut sx = Simplex {
            vertices_a: [[1.0, 0.0, 0.0], [2.0, 0.0, 0.0], [3.0, 0.0, 0.0], [0.0; 3]],
            vertices_b: [[0.0; 3]; 4],
            support_b: [[0.0; 3]; 4],
            count_a: 2,
            count_b: 3,
        };
        simplex_reduce(&mut sx, &mut Seam, &[0, 1, 2, 0, 1]);
        assert_eq!(sx.count_a, 1);
    }
}
