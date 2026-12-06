//! B070 下書き: 三角形同士の距離 (6辺の線分-三角形評価の最小)。
//!
//! 台帳要素トレースの計算順序をそのまま写す下書き。検証は後段フェーズ。

use super::b070_geometry::{Segment3, TrianglePointSet, V3};

fn sub(a: V3, b: V3) -> V3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
fn add(a: V3, b: V3) -> V3 { [a[0]+b[0], a[1]+b[1], a[2]+b[2]] }

// ---------------------------------------------------------------------------
// G352:464 三角形同士の距離 (6辺の線分-三角形評価の最小)
// ---------------------------------------------------------------------------

/// 三角形 (始点と2辺)。
pub type Triangle3 = TrianglePointSet;

/// 三角形同士の二乗距離ではなく距離そのもの (元の戻り値) を返す。
///
/// A の3辺を B へ、B の3辺を A へ評価し、最小候補のパラメータ組を残す。
/// 線分-三角形評価は2形式 (seg_tri_a / seg_tri_b) をシームで受ける (部分着地)。
#[allow(clippy::too_many_arguments)]
pub fn triangle_triangle_distance(
    tri_a: &Triangle3,
    tri_b: &Triangle3,
    a_u: &mut f32,
    a_v: &mut f32,
    b_u: &mut f32,
    b_v: &mut f32,
    seg_tri_a: &dyn Fn(&Segment3, &Triangle3, &mut f32, &mut f32, &mut f32) -> f32,
    seg_tri_b: &dyn Fn(&Segment3, &Triangle3, &mut f32, &mut f32, &mut f32) -> f32,
) -> f32 {
    let mut seg = Segment3 {
        origin: tri_a.start,
        direction: tri_a.edge1,
    };
    let mut best = seg_tri_a(&seg, tri_b, a_u, b_u, b_v);
    *a_v = 0.0;
    let mut av = 0.0f32;
    let mut bary_b = (0.0f32, 0.0f32);
    seg.direction = tri_a.edge2;
    let mut candidate = seg_tri_a(&seg, tri_b, &mut av, &mut bary_b.0, &mut bary_b.1);
    let mut au = 0.0f32;
    if candidate < best {
        best = candidate;
        *a_u = au;
        *a_v = av;
        *b_u = bary_b.0;
        *b_v = bary_b.1;
    }
    seg.origin = add(tri_a.edge1, seg.origin);
    seg.direction = sub(seg.direction, tri_a.edge1);
    candidate = seg_tri_a(&seg, tri_b, &mut av, &mut bary_b.0, &mut bary_b.1);
    au = 1.0 - av;
    if candidate < best {
        best = candidate;
        *a_u = au;
        *a_v = av;
        *b_u = bary_b.0;
        *b_v = bary_b.1;
    }
    seg.origin = tri_b.start;
    seg.direction = tri_b.edge1;
    candidate = seg_tri_b(&seg, tri_a, &mut bary_b.0, &mut au, &mut av);
    bary_b.1 = 0.0;
    if candidate < best {
        best = candidate;
        *a_u = au;
        *a_v = av;
        *b_u = bary_b.0;
        *b_v = bary_b.1;
    }
    seg.direction = tri_b.edge2;
    candidate = seg_tri_b(&seg, tri_a, &mut bary_b.1, &mut au, &mut av);
    bary_b.0 = 0.0;
    if candidate < best {
        best = candidate;
        *a_u = au;
        *a_v = av;
        *b_u = bary_b.0;
        *b_v = bary_b.1;
    }
    seg.origin = add(tri_b.edge2, tri_b.start);
    seg.direction = tri_b.edge1;
    candidate = seg_tri_b(&seg, tri_a, &mut bary_b.0, &mut au, &mut av);
    bary_b.1 = 1.0;
    if candidate < best {
        best = candidate;
        *a_u = au;
        *a_v = av;
        *b_u = bary_b.0;
        *b_v = bary_b.1;
    }
    seg.origin = add(tri_b.start, tri_b.edge1);
    seg.direction = tri_b.edge2;
    candidate = seg_tri_b(&seg, tri_a, &mut bary_b.1, &mut au, &mut av);
    if candidate < best {
        best = candidate;
        *a_u = au;
        *a_v = av;
        *b_u = 1.0;
        *b_v = bary_b.1;
    }
    best
}

