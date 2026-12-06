//! B070 下書き: 線分と有向ボックスの二乗距離。
//!
//! 台帳要素トレースの計算順序をそのまま写す下書き。検証は後段フェーズ。

use super::b070_boxdist::{
    box_face_dispatch, box_face_process, box_face_reach, clamp_point_to_box,
    sqr_distance_point_oriented_box, OrientedBox, V3,
};

fn sub(a: V3, b: V3) -> V3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
fn add(a: V3, b: V3) -> V3 { [a[0]+b[0], a[1]+b[1], a[2]+b[2]] }
fn dot(a: V3, b: V3) -> f32 { a[0]*b[0] + a[1]*b[1] + a[2]*b[2] }

// ---------------------------------------------------------------------------
// G352:470 線分と有向ボックスの二乗距離
// ---------------------------------------------------------------------------

/// 線分 (始点と方向) と有向ボックスの二乗距離。
///
/// ボックス座標へ移し、方向の符号を反転で正にそろえ、符号パターンで
/// 面処理へ振り分け、パラメータ範囲で結果を選ぶ。下限値 (元の大域定数) は
/// 実値未同定のため引数で受け取る (部分着地)。
pub fn sqr_distance_segment_oriented_box(
    seg_origin: V3,
    seg_dir: V3,
    bx: &OrientedBox,
    lower_bound: f32,
    l_param: &mut f32,
    b_params: &mut [f32; 3],
    edge_seam: &dyn Fn(&mut [f32; 3], &mut f32, &mut f32),
) -> f32 {
    let diff = sub(seg_origin, bx.center);
    let mut point = [
        dot(bx.axis0, diff),
        dot(bx.axis1, diff),
        dot(diff, bx.axis2),
    ];
    let mut dir_local = [
        dot(bx.axis0, seg_dir),
        dot(bx.axis1, seg_dir),
        dot(bx.axis2, seg_dir),
    ];
    let mut reflect = [false; 3];
    for i in 0..3 {
        if dir_local[i] < 0.0 {
            point[i] = -point[i];
            dir_local[i] = -dir_local[i];
            reflect[i] = true;
        }
    }
    let extents = [bx.extent0, bx.extent1, bx.extent2];
    let mut sqr_distance = 0.0f32;
    *l_param = 0.0;
    if dir_local[0] > 0.0 {
        if dir_local[1] > 0.0 {
            if dir_local[2] > 0.0 {
                box_face_dispatch(extents, &mut point, dir_local, l_param, &mut sqr_distance, edge_seam);
            } else {
                box_face_process(extents, 0, 1, 2, &mut point, dir_local, l_param, &mut sqr_distance);
            }
        } else if dir_local[2] > 0.0 {
            box_face_process(extents, 0, 2, 1, &mut point, dir_local, l_param, &mut sqr_distance);
        } else {
            box_face_reach(extents, 0, 1, 2, &mut point, dir_local, l_param, &mut sqr_distance);
        }
    } else if dir_local[1] > 0.0 {
        if dir_local[2] > 0.0 {
            box_face_process(extents, 1, 2, 0, &mut point, dir_local, l_param, &mut sqr_distance);
        } else {
            box_face_reach(extents, 1, 0, 2, &mut point, dir_local, l_param, &mut sqr_distance);
        }
    } else if dir_local[2] > 0.0 {
        box_face_reach(extents, 2, 0, 1, &mut point, dir_local, l_param, &mut sqr_distance);
    } else {
        clamp_point_to_box(extents, &mut point, &mut sqr_distance);
    }
    if *l_param >= lower_bound {
        if *l_param <= 1.0 {
            for i in 0..3 {
                if reflect[i] {
                    point[i] = -point[i];
                }
            }
            *b_params = point;
        } else {
            *l_param = 1.0;
            let end = add(seg_origin, seg_dir);
            sqr_distance = sqr_distance_point_oriented_box(end, bx, b_params);
        }
    } else {
        *l_param = 0.0;
        sqr_distance = sqr_distance_point_oriented_box(seg_origin, bx, b_params);
    }
    sqr_distance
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
    fn segment_box_through() {
        // x=-3 から +x へ貫く線分 (長さ6): ボックス面で止まり距離 0。
        let bx = unit_box();
        let seam = |_p: &mut [f32; 3], _l: &mut f32, _d: &mut f32| {};
        let mut l = 0.0;
        let mut b = [0.0; 3];
        let d = sqr_distance_segment_oriented_box(
            [-3.0, 0.0, 0.0],
            [6.0, 0.0, 0.0],
            &bx,
            0.0,
            &mut l,
            &mut b,
            &seam,
        );
        assert_eq!(d, 0.0);
        // 面到達パラメータはトレース式 (半幅 - 点) / 方向 = (1+3)/6 = 2/3。
        assert!((l - 2.0 / 3.0).abs() < 1e-6, "l={l}");
    }

    #[test]
    fn segment_box_away() {
        // ボックスから遠ざかる線分: 始点距離に帰着する。
        let bx = unit_box();
        let seam = |_p: &mut [f32; 3], _l: &mut f32, _d: &mut f32| {};
        let mut l = 0.0;
        let mut b = [0.0; 3];
        let d = sqr_distance_segment_oriented_box(
            [3.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            &bx,
            0.0,
            &mut l,
            &mut b,
            &seam,
        );
        assert_eq!(d, 4.0);
        assert_eq!(l, 0.0);
    }
}
