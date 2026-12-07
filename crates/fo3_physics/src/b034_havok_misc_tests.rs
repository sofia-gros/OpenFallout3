//! b034_havok_misc のテスト。

#![cfg(test)]

use crate::b034_havok_misc::*;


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
fn invert_nonsymmetric_block() {
    // 非対称な 3x3 ブロック A（列: (1,0,2), (2,1,0), (0,3,1)、行列式 13）の
    // 逆行列は列 (1,6,-2)/13, (-2,1,4)/13, (6,-3,1)/13。
    // 消去係数を (列, 行) 逆に読むと転置行列の逆行列になり、この期待値とずれる。
    let mut input = Matrix6::identity();
    input.m[0][0] = [[1.0, 0.0, 2.0, 0.0], [2.0, 1.0, 0.0, 0.0], [0.0, 3.0, 1.0, 0.0]];
    let mut m = Matrix6::identity();
    m.invert_from(&input);
    let expected = [
        [1.0 / 13.0, 6.0 / 13.0, -2.0 / 13.0, 0.0],
        [-2.0 / 13.0, 1.0 / 13.0, 4.0 / 13.0, 0.0],
        [6.0 / 13.0, -3.0 / 13.0, 1.0 / 13.0, 0.0],
    ];
    for c in 0..3 {
        for r in 0..4 {
            assert!(
                (m.m[0][0][c][r] - expected[c][r]).abs() < 1e-6,
                "col {c} row {r}: {} vs {}",
                m.m[0][0][c][r],
                expected[c][r]
            );
        }
    }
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
