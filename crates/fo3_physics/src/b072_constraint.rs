//! 拘束・形状・キャラクタまわりの計算の下書き。
//!
//! 中核の条件評価・代入順序は台帳トレース通りに実装し、ワールド本体への
//! 作用や未解決定数は名前つきシームとして分離する。

use crate::b072_math::{perpendicular_basis, Rotation, Transform, Vec4};

/// 拘束データ取り出しの既定出力ブロック。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ConstraintOutput {
    /// 対象識別子その1。
    pub id_a: i32,
    /// 対象識別子その2。
    pub id_b: i32,
    /// ゼロ初期化されるベクトル群（4本）。
    pub vectors: [Vec4; 4],
    /// 上限値 0.5。
    pub limit_a: f32,
    /// 上限値 0.1。
    pub limit_b: f32,
}

/// 拘束データ取り出し：添字が容量を超えるなら拡張シームを呼び、
/// 既定出力ブロックを発行シームへ渡す。
pub fn extract_constraint_output(
    index: u32,
    capacity: u32,
    grow_key: u32,
    mut grow: impl FnMut(u32),
    mut emit: impl FnMut(&ConstraintOutput),
) {
    if index >= capacity {
        grow(grow_key + index);
    }
    let out = ConstraintOutput {
        id_a: 0,
        id_b: 0,
        vectors: [Vec4::default(); 4],
        limit_a: 0.5,
        limit_b: 0.1,
    };
    emit(&out);
}

/// 二つの形状の距離式：位置差の二乗に、向きの内積由来の項と w 差の二乗を加える。
/// 子形状の位置取得は名前つきシーム、係数2つは未解決定数のシーム引数。
#[allow(clippy::too_many_arguments)]
pub fn shape_distance(
    dot: f32,
    spread: f32,
    w_a: f32,
    w_b: f32,
    pos_a: Vec4,
    pos_b: Vec4,
    coef_dist: f32,
    coef_angle: f32,
) -> f32 {
    let t = 1.0 - dot;
    let c = spread * spread * t;
    let mut dw = w_a - w_b;
    dw *= dw;
    let d = pos_a.sub(&pos_b);
    let dist = d.x * d.x + d.y * d.y + d.z * d.z;
    dist * coef_dist + c * coef_angle + dw
}
/// 制御器の設定：値とフラグを原典の順序で書き換える。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ControllerConfig {
    /// 値その1（1.0 にされる）。
    pub value_c: f32,
    /// 値その2（0.0 にされる）。
    pub value_10: f32,
    /// 値その3（0.0 にされる）。
    pub value_14: f32,
    /// 設定値。
    pub value_18: f32,
    /// オプションフラグ。
    pub flags: u16,
    /// 最後に設定される値。
    pub last_set: f32,
}
/// 制御器の設定手順。
pub fn configure_controller(cfg: &mut ControllerConfig, value: f32) {
    let mut options = cfg.flags;
    cfg.value_14 = 0.0;
    cfg.value_18 = value;
    options &= 0xfff5;
    options |= 5;
    cfg.flags = options;
    cfg.value_10 = 0.0;
    cfg.value_c = 1.0;
    cfg.last_set = -3.4028234663852886e38;
}
/// 制限ヒンジの基底構築：軸を正規化し、垂直ベクトルとその外積で基底を作り、
/// 両剛体の回転で写した列と支点から両変換を組み立てる。
/// 回転による写像と支点の写像は名前つきシーム。
pub fn build_limited_hinge_transforms(
    body_a: &Transform,
    body_b: &Transform,
    pivot: Vec4,
    axis_in: Vec4,
    mut rotate_by: impl FnMut(&Rotation, Vec4) -> Vec4,
    mut transform_point: impl FnMut(&Transform, Vec4) -> Vec4,
) -> (Transform, Transform) {
    let mut axis = axis_in;
    axis.normalize3();
    let (perp1_raw, _) = perpendicular_basis([axis.x, axis.y, axis.z]);
    let mut perp1 = perp1_raw;
    perp1.normalize3();
    let perp2 = axis.cross(&perp1);
    let build = |body: &Transform,
                 rotate_by: &mut dyn FnMut(&Rotation, Vec4) -> Vec4,
                 transform_point: &mut dyn FnMut(&Transform, Vec4) -> Vec4|
     -> Transform {
        Transform {
            rotation: Rotation {
                col0: rotate_by(&body.rotation, axis),
                col1: rotate_by(&body.rotation, perp1),
                col2: rotate_by(&body.rotation, perp2),
            },
            translation: transform_point(body, pivot),
        }
    };
    let ta = build(body_a, &mut rotate_by, &mut transform_point);
    let tb = build(body_b, &mut rotate_by, &mut transform_point);
    (ta, tb)
}

/// 5本のベクトルブロックの組み立て：必要なら各ベクトルを入れ替えシームに通し、
/// 第2・第3ベクトルの外積を求めて対象へ写し、汚れフラグを落とす。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BasisBlock {
    /// 先頭ベクトル。
    pub v0: Vec4,
    /// ベクトル a。
    pub a: Vec4,
    /// ベクトル b。
    pub b: Vec4,
    /// ベクトルその3。
    pub v3: Vec4,
    /// ベクトルその4。
    pub v4: Vec4,
    /// 外積の受け先。
    pub cross: Vec4,
    /// 汚れフラグ。
    pub dirty: u8,
}

/// ブロック組み立ての本体。
pub fn assemble_basis_block(block: &mut BasisBlock, native: bool, mut swap: impl FnMut(&mut Vec4)) {
    if !native {
        swap(&mut block.v0);
        swap(&mut block.a);
        swap(&mut block.b);
        swap(&mut block.v3);
        swap(&mut block.v4);
    }
    block.cross = block.a.cross(&block.b);
    block.dirty = 0;
}

/// 基底（支点・ねじり軸・平面軸）から変換を組み立てる：外積を第3列にする。
pub fn transform_from_basis(pivot: Vec4, twist: Vec4, plane: Vec4) -> Transform {
    let cross = twist.cross(&plane);
    Transform {
        rotation: Rotation {
            col0: twist,
            col1: plane,
            col2: cross,
        },
        translation: pivot,
    }
}

/// 高さ場の三角形1枚に対する球の衝突量：分割線のどちら側かで高さ式を切り替える。
/// 戻り値は（法線、距離）。法線は尺度を掛けてから正規化する。
#[allow(clippy::too_many_arguments)]
pub fn heightfield_triangle_hit(
    h00: f32,
    h10: f32,
    h01: f32,
    h11: f32,
    sub_x: f32,
    sub_z: f32,
    scale: Vec4,
) -> (Vec4, f32) {
    let (height, dx, dz);
    if sub_x + sub_z > 1.0 {
        let ddx = h11 - h01;
        let ddz = h11 - h10;
        height = h10 + ddz * sub_z + ddx * (sub_x - 1.0);
        dx = ddx;
        dz = ddz;
    } else {
        let ddx = h10 - h00;
        let ddz = h01 - h00;
        height = h00 + ddz * sub_z + ddx * sub_x;
        dx = ddx;
        dz = ddz;
    }
    let mut normal = Vec4::new(-dx, 1.0, -dz, 0.0);
    normal.x *= scale.x;
    normal.y *= scale.y;
    normal.z *= scale.z;
    normal.w *= scale.w;
    normal.normalize3();
    (normal, height)
}

/// 地面情報の集計：射影速度から支持と滑りを判定し、触れている拘束の
/// 法線平均と速度平均を求める。触れているものが無ければ支持は偽になる。
pub struct GroundSummary {
    /// 支持されているか。
    pub supported: bool,
    /// 滑っているか。
    pub sliding: bool,
    /// 表面法線の平均（正規化済み）。
    pub surface_normal: Vec4,
    /// 表面速度の平均。
    pub surface_velocity: Vec4,
}

/// 地面情報の集計本体。solver 出力速度と拘束列を入力とする。
pub fn summarize_ground(
    output_velocity: Vec4,
    direction: Vec4,
    planes: &[Vec4],
    velocities: &[Vec4],
    touched: &[bool],
) -> GroundSummary {
    let projected = output_velocity.dot3(&direction);
    let mut supported = projected < 0.99;
    let linear = Vec4::new(
        output_velocity.x - projected * direction.x,
        output_velocity.y - projected * direction.y,
        output_velocity.z - projected * direction.z,
        output_velocity.w - projected * direction.w,
    );
    let sliding = linear.length_squared3() > 0.01;
    let mut normal = Vec4::default();
    let mut velocity = Vec4::default();
    let mut num_touching = 0i32;
    for k in 0..planes.len() {
        if touched[k] && planes[k].dot3(&direction) < -0.08 {
            normal.x += planes[k].x;
            normal.y += planes[k].y;
            normal.z += planes[k].z;
            normal.w += planes[k].w;
            velocity.x += velocities[k].x;
            velocity.y += velocities[k].y;
            velocity.z += velocities[k].z;
            velocity.w += velocities[k].w;
            num_touching += 1;
        }
    }
    if num_touching > 0 {
        normal.normalize3();
        let inv = 1.0 / num_touching as f32;
        velocity.x *= inv;
        velocity.y *= inv;
        velocity.z *= inv;
        velocity.w *= inv;
    } else {
        supported = false;
    }
    GroundSummary {
        supported,
        sliding,
        surface_normal: normal,
        surface_velocity: velocity,
    }
}

/// 傾斜上限の平面追加判定：垂直成分が 0.01 超かつ上限未満なら、
/// 上向き成分を取り除いて正規化した平面を追加する。
pub fn max_slope_plane(plane: Vec4, up: Vec4, max_slope_cos: f32) -> Option<Vec4> {
    let vertical = plane.dot3(&up);
    if vertical > 0.01 && vertical < max_slope_cos {
        let mut p = Vec4::new(
            plane.x - vertical * up.x,
            plane.y - vertical * up.y,
            plane.z - vertical * up.z,
            plane.w - vertical * up.w,
        );
        p.normalize3();
        return Some(p);
    }
    None
}

/// マウスばねの初期値：最大相対量 250、名前、配列の写し。
#[derive(Clone, Debug, PartialEq)]
pub struct MouseSpringInit {
    /// 位置。
    pub position: Vec4,
    /// マウス位置。
    pub mouse: Vec4,
    /// 減衰。
    pub damping: f32,
    /// 弾性。
    pub elasticity: f32,
    /// 対象の減衰。
    pub object_damping: f32,
    /// 最大相対量（250）。
    pub max_relative: f32,
    /// 名前。
    pub name: &'static str,
    /// 写された要素列。
    pub copied: Vec<i32>,
    /// 形状キー（初期値は -1）。
    pub shape_key: i32,
}

/// マウスばね初期化の中核。
pub fn init_mouse_spring(
    position: Vec4,
    mouse: Vec4,
    damping: f32,
    elasticity: f32,
    object_damping: f32,
    source_array: Option<&[i32]>,
) -> MouseSpringInit {
    MouseSpringInit {
        position,
        mouse,
        damping,
        elasticity,
        object_damping,
        max_relative: 250.0,
        name: "hkpMouseSpringAction",
        copied: source_array.unwrap_or(&[]).to_vec(),
        shape_key: -1,
    }
}

/// 平行移動の単位換算：各成分へ尺度シーム値を掛ける。
pub fn convert_translation(input: Vec4, scale: f64) -> [f32; 3] {
    [
        (input.x as f64 * scale) as f32,
        (input.y as f64 * scale) as f32,
        (input.z as f64 * scale) as f32,
    ]
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constraint_output_defaults() {
        let mut got = None;
        extract_constraint_output(5, 3, 100, |_| {}, |o| got = Some(*o));
        let o = got.unwrap();
        assert_eq!(o.limit_a, 0.5);
        assert_eq!(o.limit_b, 0.1);
        assert_eq!(o.id_a, 0);
    }

    #[test]
    fn controller_configure_flags() {
        let mut cfg = ControllerConfig {
            flags: 0xffff,
            ..Default::default()
        };
        configure_controller(&mut cfg, 7.0);
        assert_eq!(cfg.flags, (0xffff & 0xfff5) | 5);
        assert_eq!(cfg.value_18, 7.0);
        assert_eq!(cfg.value_c, 1.0);
    }

    #[test]
    fn heightfield_flat_triangle() {
        let (n, h) = heightfield_triangle_hit(2.0, 2.0, 2.0, 2.0, 0.25, 0.25, Vec4::new(1.0, 1.0, 1.0, 1.0));
        assert_eq!(h, 2.0);
        assert_eq!(n, Vec4::new(0.0, 1.0, 0.0, 0.0));
    }

    #[test]
    fn ground_summary_no_touch() {
        let g = summarize_ground(Vec4::new(0.0, -1.0, 0.0, 0.0), Vec4::new(0.0, -1.0, 0.0, 0.0), &[], &[], &[]);
        assert!(!g.supported);
        assert!(!g.sliding);
    }

    #[test]
    fn basis_cross_is_third_column() {
        let t = transform_from_basis(
            Vec4::new(1.0, 2.0, 3.0, 0.0),
            Vec4::new(1.0, 0.0, 0.0, 0.0),
            Vec4::new(0.0, 1.0, 0.0, 0.0),
        );
        assert_eq!(t.rotation.col2, Vec4::new(0.0, 0.0, 1.0, 0.0));
        assert_eq!(t.translation.x, 1.0);
    }

    #[test]
    fn slope_plane_rejects_flat() {
        assert!(max_slope_plane(Vec4::new(0.0, 1.0, 0.0, 0.0), Vec4::new(0.0, 1.0, 0.0, 0.0), 0.5).is_none());
    }
}
