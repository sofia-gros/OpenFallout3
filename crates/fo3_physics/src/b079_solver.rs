//! B079 ソルバ系: 3平面シンプレックス解法・速度アキュムレータ構築・最近傍ピッカー・ヒンジ作用。
//!
//! 外部依存 (2平面解法へのフォールバック、重心計算、補正インパルス生成) は名前つきシームとする。

use crate::b079_core::Vec4;

/// 表面拘束情報 (平面 + 速度)。
#[derive(Clone, Copy, Debug, Default)]
pub struct SurfaceConstraintInfo {
    /// 平面 (法線 xyz + オフセット w 相当)。
    pub plane: Vec4,
    /// 速度。
    pub velocity: Vec4,
}

/// 平面相互作用の出力 (触れたか)。
#[derive(Clone, Copy, Debug, Default)]
pub struct PlaneInteraction {
    /// 触れたフラグ。
    pub touched: u8,
}

/// シンプレックスソルバ情報 (シーム込み)。
pub struct SimplexSolverInfo {
    /// 最大表面速度。
    pub max_surface_velocity: Vec4,
    /// 拘束配列 (インデクス計算の基底)。
    pub constraints_len: usize,
    /// 平面相互作用の出力列 (拘束インデクスで引く)。
    pub plane_interactions: Vec<PlaneInteraction>,
    /// サポート平面の拘束インデクス (再ソート後に差し替えられる)。
    pub support_planes: [usize; 3],
    /// サポート平面数。
    pub num_support_planes: i32,
}

/// 3平面の同時解法 (ledger-G029:31)。
///
/// 行列式が有効で解が最大表面速度以内なら解を velocity_out へ書く。
/// それ以外は再ソート (シーム) 後、3組の2平面解法 (シーム) へ段階的にフォールバックする。
/// 引数の sci0..2 は拘束配列へのインデクス。
pub fn simplex_solve_three_planes(
    info: &mut SimplexSolverInfo,
    constraints: &[SurfaceConstraintInfo],
    mut sci0: usize,
    mut sci1: usize,
    mut sci2: usize,
    allow_resort: bool,
    velocity_in: &Vec4,
    velocity_out: &mut Vec4,
    resort: &mut dyn FnMut(&mut SimplexSolverInfo),
    solve_two: &mut dyn FnMut(&mut SimplexSolverInfo, usize, usize, &Vec4, &mut Vec4),
) {
    let p0 = constraints[sci0].plane;
    let p1 = constraints[sci1].plane;
    let p2 = constraints[sci2].plane;
    let eps = 1.1920928955078125e-07_f32;
    let mut point_dir = Vec4::zero();
    let mut solved = false;
    // 列 = 他2平面の外積
    let col0 = constraints[sci1].plane.cross(&constraints[sci2].plane);
    let col1 = constraints[sci2].plane.cross(&constraints[sci0].plane);
    let col2 = constraints[sci0].plane.cross(&constraints[sci1].plane);
    let det = p0.x() * col0.x() + p0.y() * col0.y() + p0.z() * col0.z();
    let tst = det.abs();
    if !(tst < eps) {
        let t = Vec4::new(
            p0.dot3(&constraints[sci0].velocity),
            p1.dot3(&constraints[sci1].velocity),
            p2.dot3(&constraints[sci2].velocity),
            0.0,
        );
        // point_dir = M * t (列の線形結合、3成分)
        point_dir = Vec4::new(
            col0.x() * t.x() + col1.x() * t.y() + col2.x() * t.z(),
            col0.y() * t.x() + col1.y() * t.y() + col2.y() * t.z(),
            col0.z() * t.x() + col1.z() * t.y() + col2.z() * t.z(),
            0.0,
        );
        point_dir = point_dir.mul_scalar(1.0 / det);
        let abs_point_dir = point_dir.abs4();
        let mut mask: u32 = 0;
        for i in 0..4 {
            if info.max_surface_velocity.comp(i) < abs_point_dir.comp(i) {
                mask |= 1 << i;
            }
        }
        if mask & 0xe == 0 {
            solved = true;
        }
    }
    if !solved {
        if allow_resort {
            resort(info);
            sci0 = info.support_planes[0];
            sci1 = info.support_planes[1];
            sci2 = info.support_planes[2];
        }
        info.plane_interactions[sci0].touched = 1;
        info.plane_interactions[sci1].touched = 1;
        info.plane_interactions[sci2].touched = 1;
        let old_num = info.num_support_planes;
        solve_two(info, sci0, sci1, velocity_in, velocity_out);
        if old_num == info.num_support_planes {
            let vin = *velocity_out;
            solve_two(info, sci0, sci2, &vin, velocity_out);
        }
        if old_num == info.num_support_planes {
            let vin = *velocity_out;
            solve_two(info, sci1, sci2, &vin, velocity_out);
        }
    } else {
        *velocity_out = point_dir;
    }
    let _ = info.constraints_len;
}
