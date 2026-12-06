//! Havok 補助群（平面デバッグ描画、頂点ブロック転置、6x6 行列反転、
//! 支持頂点サンプル）の下書き。
//!
//! 定数テーブルや外部描画・後段の仮想機械呼び出しは名前つきシームで表し、
//! 計算順序はトレースどおりに再現する。

/// 4成分ベクトル。
pub type Vec4 = [f32; 4];

fn quat_rotate(q: Vec4, v: Vec4) -> Vec4 {
    // q = (x, y, z, w) として v の xyz を回転させる。
    let (qx, qy, qz, qw) = (q[0], q[1], q[2], q[3]);
    let (x, y, z) = (v[0], v[1], v[2]);
    let tx = 2.0 * (qy * z - qz * y);
    let ty = 2.0 * (qz * x - qx * z);
    let tz = 2.0 * (qx * y - qy * x);
    [
        x + qw * tx + (qy * tz - qz * ty),
        y + qw * ty + (qz * tx - qx * tz),
        z + qw * tz + (qx * ty - qy * tx),
        v[3],
    ]
}

fn add4(a: Vec4, b: Vec4) -> Vec4 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
}

fn scale4(a: Vec4, s: f32) -> Vec4 {
    [a[0] * s, a[1] * s, a[2] * s, a[3] * s]
}

/// 平面のデバッグ描画。辺ベクトルを尺度定数つきで作り、1/8 回転→
/// 4隅の生成（各隅で 1/4 回転を進める）→6本の線描画→正規化した辺で
/// 後段ヘルパを呼ぶ、という順序を再現する。
/// 回転クォータニオンと尺度定数は名前つきシーム（引数）で受ける。
#[allow(clippy::too_many_arguments)]
pub fn draw_plane_debug(
    origin: Vec4,
    kind: i32,
    direction: Vec4,
    color: i32,
    size: f32,
    flags: i32,
    edge_scale_const: f32,
    quarter_turn: Vec4,
    eighth_turn: Vec4,
    display_line: &mut impl FnMut(Vec4, Vec4, i32, i32),
    draw_axis: &mut impl FnMut(Vec4, i32, Vec4, i32, f32, i32),
) {
    let mut edge = scale4(direction, size * edge_scale_const);
    edge = quat_rotate(eighth_turn, edge);
    let mut corners = [[0.0; 4]; 4];
    for i in 0..4 {
        corners[i] = add4(origin, edge);
        edge = quat_rotate(quarter_turn, edge);
    }
    display_line(corners[0], corners[1], color, flags);
    display_line(corners[1], corners[2], color, flags);
    display_line(corners[2], corners[3], color, flags);
    display_line(corners[3], corners[0], color, flags);
    display_line(corners[0], corners[2], color, flags);
    display_line(corners[1], corners[3], color, flags);
    let len = (edge[0] * edge[0] + edge[1] * edge[1] + edge[2] * edge[2]).sqrt();
    if len != 0.0 {
        edge = scale4(edge, 1.0 / len);
    }
    draw_axis(origin, kind, edge, color, size, flags);
}

/// 転置済み頂点ブロック（x/y/z/w の各成分列）。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct TransposedBlock {
    /// x 成分列。
    pub x: Vec4,
    /// y 成分列。
    pub y: Vec4,
    /// z 成分列。
    pub z: Vec4,
    /// w 成分列（調整つき）。
    pub w: Vec4,
}

fn transpose4(v: [Vec4; 4]) -> TransposedBlock {
    TransposedBlock {
        x: [v[0][0], v[1][0], v[2][0], v[3][0]],
        y: [v[0][1], v[1][1], v[2][1], v[3][1]],
        z: [v[0][2], v[1][2], v[2][2], v[3][2]],
        w: [v[0][3], v[1][3], v[2][3], v[3][3]],
    }
}

/// 頂点ブロック転置の結果。
#[derive(Debug, Clone, PartialEq)]
pub struct TransposeOutcome {
    /// 転置ブロック列。
    pub blocks: Vec<TransposedBlock>,
    /// 絶対値ブロック列（末尾から詰める）。
    pub absolute: Vec<TransposedBlock>,
    /// 境界（中心 0、半径は尺度の逆数×定数）。
    pub bounds_radius: f32,
}

/// 頂点列を4件ずつ転置し、末尾から絶対値化と w 調整を行う。
/// 調整計算と後段プログラム実行は名前つきシーム。
/// 端数ブロックはトレースの切替に従い、不足分は先頭頂点で置き換える
/// （範囲外読みは呼び出し側の詰め物に委ね、ここでは 0 埋めで受ける）。
pub fn transpose_vertices(
    vertices: &[Vec4],
    context_w: f32,
    context_vec: Vec4,
    radius_const: f32,
    adjustment: &mut impl FnMut(&TransposedBlock, Vec4) -> Vec4,
    run_program: &mut impl FnMut(&TransposeOutcome),
) -> TransposeOutcome {
    let recip = 1.0 / context_w;
    let n = vertices.len();
    let mut blocks: Vec<TransposedBlock> = Vec::new();
    let bulk = n & !3;
    let mut i = 0;
    while i < bulk {
        blocks.push(transpose4([
            vertices[i],
            vertices[i + 1],
            vertices[i + 2],
            vertices[i + 3],
        ]));
        i += 4;
    }
    if n - i > 0 {
        let mut idx = [i, i + 1, i + 2, i + 3];
        match n - i {
            1 => idx[1] = i,
            2 => idx[2] = i,
            3 => idx[3] = i,
            _ => {}
        }
        let get = |k: usize| vertices.get(k).copied().unwrap_or([0.0; 4]);
        blocks.push(transpose4([get(idx[0]), get(idx[1]), get(idx[2]), get(idx[3])]));
    }
    let count = blocks.len();
    let mut absolute = vec![TransposedBlock::default(); count];
    for d in (0..count).rev() {
        let dst = blocks[d];
        let a = &mut absolute[d];
        a.x = dst.x.map(f32::abs);
        a.y = dst.y.map(f32::abs);
        a.z = dst.z.map(f32::abs);
        a.w = [0.0; 4];
        let adj = adjustment(&dst, context_vec);
        let mut w = add4(dst.w, adj);
        w = add4(w, w);
        blocks[d].w = w;
    }
    let outcome = TransposeOutcome {
        blocks,
        absolute,
        bounds_radius: recip * radius_const,
    };
    run_program(&outcome);
    outcome
}

/// 3列×4成分のブロック。
pub type Block3 = [Vec4; 3];

/// 2x2 ブロックで表す 6x6 行列。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Matrix6 {
    /// ブロック行列 [行ブロック][列ブロック]。
    pub m: [[Block3; 2]; 2],
}

fn block_identity() -> Block3 {
    let mut b = [[0.0; 4]; 3];
    for j in 0..3 {
        b[j][j] = 1.0;
    }
    b
}

fn block_zero() -> Block3 {
    [[0.0; 4]; 3]
}

fn col_mul(col: &mut Vec4, s: f32) {
    for c in col.iter_mut() {
        *c *= s;
    }
}

fn col_add_mul(col: &mut Vec4, f: f32, src: Vec4) {
    for i in 0..4 {
        col[i] += f * src[i];
    }
}

impl Matrix6 {
    /// 単位行列。
    pub fn identity() -> Self {
        Self {
            m: [
                [block_identity(), block_zero()],
                [block_zero(), block_identity()],
            ],
        }
    }

    /// 逆行列の計算（部分着地）。入力を作業コピーへ取り、自身を単位行列に
    /// 初期化してから、ブロック対角ピボットでの消去をトレースの順序で回す。
    /// 要素 (j, c) は列 j の成分 c を指す。
    pub fn invert_from(&mut self, input: &Matrix6) {
        let mut tmp = *input;
        *self = Matrix6::identity();
        for i in 0..2 {
            for j in 0..3 {
                let inv = 1.0 / tmp.m[i][i][j][j];
                col_mul(&mut tmp.m[0][i][j], inv);
                col_mul(&mut tmp.m[1][i][j], inv);
                col_mul(&mut self.m[0][i][j], inv);
                col_mul(&mut self.m[1][i][j], inv);
                for k in 0..2 {
                    for c in 0..3 {
                        if k != i || j != c {
                            let f = -tmp.m[i][k][j][c];
                            let src_t0 = tmp.m[0][i][j];
                            let src_t1 = tmp.m[1][i][j];
                            let src_s0 = self.m[0][i][j];
                            let src_s1 = self.m[1][i][j];
                            col_add_mul(&mut tmp.m[0][k][c], f, src_t0);
                            col_add_mul(&mut tmp.m[1][k][c], f, src_t1);
                            col_add_mul(&mut self.m[0][k][c], f, src_s0);
                            col_add_mul(&mut self.m[1][k][c], f, src_s1);
                        }
                    }
                }
            }
        }
    }
}

/// 支持頂点サンプルの状態。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SupportSample {
    /// 分離法線（w 成分に距離を格納）。
    pub separating_normal: Vec4,
    /// 形状A上の支持頂点（A座標系）。
    pub vertex_a_in_a: Vec4,
    /// 形状B上の支持頂点（B座標系）。
    pub vertex_b_in_b: Vec4,
}

/// 3x3 回転行列（行優先）。
pub type Mat3 = [f32; 9];

fn rotate(mat: &Mat3, v: Vec4) -> Vec4 {
    [
        mat[0] * v[0] + mat[1] * v[1] + mat[2] * v[2],
        mat[3] * v[0] + mat[4] * v[1] + mat[5] * v[2],
        mat[6] * v[0] + mat[7] * v[1] + mat[8] * v[2],
        v[3],
    ]
}

fn rotate_inverse(mat: &Mat3, v: Vec4) -> Vec4 {
    [
        mat[0] * v[0] + mat[3] * v[1] + mat[6] * v[2],
        mat[1] * v[0] + mat[4] * v[1] + mat[7] * v[2],
        mat[2] * v[0] + mat[5] * v[1] + mat[8] * v[2],
        v[3],
    ]
}

/// 支持頂点ヒューリスティクスサンプル。方向の逆向きで A の支持頂点を取り、
/// 回転の逆向きで B の支持頂点を取り、A 座標系での差の射影が現在の
/// 距離より大きい場合だけサンプルを更新する。
pub fn sample_support_vertex(
    support_a: &mut impl FnMut(Vec4) -> Vec4,
    support_b: &mut impl FnMut(Vec4) -> Vec4,
    rotation: &Mat3,
    translation: Vec4,
    direction: Vec4,
    sample: &mut SupportSample,
) {
    let neg_dir = scale4(direction, -1.0);
    let vertex_a = support_a(neg_dir);
    let dir_b = rotate_inverse(rotation, direction);
    let vertex_b = support_b(dir_b);
    let mut vertex_b_in_a = rotate(rotation, vertex_b);
    vertex_b_in_a = add4(vertex_b_in_a, translation);
    let diff = [
        vertex_a[0] - vertex_b_in_a[0],
        vertex_a[1] - vertex_b_in_a[1],
        vertex_a[2] - vertex_b_in_a[2],
        vertex_a[3] - vertex_b_in_a[3],
    ];
    let dist = diff[0] * direction[0] + diff[1] * direction[1] + diff[2] * direction[2];
    if dist > sample.separating_normal[3] {
        sample.separating_normal = direction;
        sample.vertex_a_in_a = vertex_a;
        sample.vertex_b_in_b = vertex_b;
        sample.separating_normal[3] = dist;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plane_draw_corners() {
        let mut lines = Vec::new();
        let mut axis = Vec::new();
        draw_plane_debug(
            [0.0, 0.0, 0.0, 0.0],
            1,
            [1.0, 0.0, 0.0, 0.0],
            7,
            2.0,
            3,
            0.5,
            [0.0, 0.0, 0.0, 1.0],
            [0.0, 0.0, 0.0, 1.0],
            &mut |a, b, c, f| lines.push((a, b, c, f)),
            &mut |o, k, e, c, s, f| axis.push((o, k, e, c, s, f)),
        );
        assert_eq!(lines.len(), 6);
        // 単位クォータニオンでは辺は不変で、隅は全て (1,0,0,0)。
        assert_eq!(lines[0].0, [1.0, 0.0, 0.0, 0.0]);
        assert_eq!(axis[0].2, [1.0, 0.0, 0.0, 0.0]);
    }

    #[test]
    fn transpose_five_vertices() {
        let verts: Vec<Vec4> = (0..5)
            .map(|i| [i as f32, (i + 10) as f32, (i + 20) as f32, 1.0])
            .collect();
        let out = transpose_vertices(
            &verts,
            2.0,
            [0.0; 4],
            4.0,
            &mut |_, _| [0.0; 4],
            &mut |_| {},
        );
        assert_eq!(out.blocks.len(), 2);
        assert_eq!(out.blocks[0].x, [0.0, 1.0, 2.0, 3.0]);
        // 端数1件: 第2要素は先頭頂点で置き換え。
        assert_eq!(out.blocks[1].x, [4.0, 4.0, 0.0, 0.0]);
        assert_eq!(out.bounds_radius, 2.0);
        assert_eq!(out.blocks[0].w, [2.0, 2.0, 2.0, 2.0]);
    }

    #[test]
    fn invert_identity() {
        let mut m = Matrix6::identity();
        let id = Matrix6::identity();
        m.invert_from(&id);
        assert_eq!(m, id);
    }

    #[test]
    fn support_sample_updates_only_when_farther() {
        let rot: Mat3 = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        let mut sample = SupportSample::default();
        sample_support_vertex(
            &mut |_| [3.0, 0.0, 0.0, 0.0],
            &mut |_| [1.0, 0.0, 0.0, 0.0],
            &rot,
            [0.0; 4],
            [1.0, 0.0, 0.0, 0.0],
            &mut sample,
        );
        assert_eq!(sample.separating_normal[3], 2.0);
        // 2回目は距離が小さいので更新されない。
        sample_support_vertex(
            &mut |_| [1.5, 0.0, 0.0, 0.0],
            &mut |_| [1.0, 0.0, 0.0, 0.0],
            &rot,
            [0.0; 4],
            [1.0, 0.0, 0.0, 0.0],
            &mut sample,
        );
        assert_eq!(sample.separating_normal[3], 2.0);
    }
}
