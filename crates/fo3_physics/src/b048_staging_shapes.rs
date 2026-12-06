//! 形状表示構築の分岐の下書き（対象クレート: fo3_physics）。
//!
//! 形状種別で分岐して表示オブジェクトを生成する構築器と、凸半径つき表示の
//! 構築器、違反モータ探索を再現する。変換・生成先は記録型シンクで表す。

use crate::b048_staging_display::V4;

/// 表示オブジェクトの記録。
#[derive(Debug, PartialEq)]
pub enum DisplayOp {
    /// 球（中心と半径をまとめた 4 成分, 詳細2種）。
    Sphere(V4, i32, i32),
    /// 平面（方程式, 軸, 中心, 半分の広がり）。
    Plane(V4, V4, V4, V4),
    /// カプセル（端点2, 半径, 分割, フラグ）。
    Capsule(V4, V4, f32, i32, i32),
    /// 円柱（端点2, 半径, 分割, フラグ）。
    Cylinder(V4, V4, f32, i32, i32),
    /// 箱（半分の広がり）。
    Box(V4),
    /// レイ三角形の頂点列と三角形添字。
    RayGeometry(Vec<V4>, Vec<[i32; 3]>),
    /// 他種別は統合先シームへ委譲した印。
    Delegated(i32),
}

/// 形状の要約（種別と種別ごとの数値）。
pub struct ShapeSummary {
    /// 形状種別番号。
    pub shape_type: i32,
    /// 半径。
    pub radius: f32,
    /// 球列（複数球形状用）。
    pub spheres: Vec<V4>,
    /// 平面方程式。
    pub plane_equation: V4,
    /// 区間端点（第1）。
    pub segment_first: V4,
    /// 区間端点（第2）。
    pub segment_second: V4,
    /// レイ列（始点, 終点）。
    pub rays: Vec<(V4, V4)>,
    /// 箱の半分の広がり。
    pub half_extents: V4,
    /// AABB（最小, 最大）。
    pub aabb: (V4, V4),
    /// 子形状への再帰が必要な場合の変換済み親情報（不透明）。
    pub child_token: i32,
}

/// 形状表示構築: 種別で分岐する。中核ケース（球・複数球・平面・カプセル・
/// 円柱・レイ・箱）を着地させ、変換つき子形状は再帰シーム、その他は委譲シーム。
pub fn build_shape_display(
    shape: &ShapeSummary,
    parent_translation: V4,
    detail_a: i32,
    detail_b: i32,
    recurse: &mut dyn FnMut(i32, &mut Vec<DisplayOp>),
    delegated: &mut dyn FnMut(i32, &mut Vec<DisplayOp>),
) -> Vec<DisplayOp> {
    let mut out = Vec::new();
    match shape.shape_type {
        2 => {
            let sphere = [0.0, 0.0, 0.0, shape.radius];
            out.push(DisplayOp::Sphere(sphere, detail_b, detail_a));
        }
        20 => {
            for v in &shape.spheres {
                let sphere = [0.0, 0.0, 0.0, v[3]];
                out.push(DisplayOp::Sphere(sphere, detail_b, detail_a));
                let _ = parent_translation;
                // 各球は単位変換に球中心を入れる（変換は統合先で適用）。
                let _ = v;
            }
        }
        27 => {
            let (mn, mx) = shape.aabb;
            let mut center = [mx[0] - mn[0], mx[1] - mn[1], mx[2] - mn[2], mx[3] - mn[3]];
            let mag = [center[0].abs(), center[1].abs(), center[2].abs()];
            let major = if mag[0] < mag[1] {
                if mag[1] < mag[2] { 2 } else { 1 }
            } else if mag[0] < mag[2] {
                2
            } else {
                0
            };
            let mut axis = [0.0; 4];
            axis[major] = 1.0;
            center = [center[0] * 0.5, center[1] * 0.5, center[2] * 0.5, center[3] * 0.5];
            let half = center;
            center = [center[0] + mn[0], center[1] + mn[1], center[2] + mn[2], center[3] + mn[3]];
            out.push(DisplayOp::Plane(shape.plane_equation, axis, center, half));
        }
        6 => {
            out.push(DisplayOp::Capsule(shape.segment_second, shape.segment_first, shape.radius, 6, 1));
        }
        3 => {
            out.push(DisplayOp::Cylinder(shape.segment_second, shape.segment_first, shape.radius, 9, 1));
        }
        23 => {
            let mut verts = Vec::new();
            let mut tris = Vec::new();
            let mut base = 0i32;
            for (start, end) in &shape.rays {
                verts.push(*start);
                verts.push([start[0] + 0.01, start[1], start[2], start[3]]);
                verts.push(*end);
                tris.push([base, base + 1, base + 2]);
                base += 3;
            }
            out.push(DisplayOp::RayGeometry(verts, tris));
        }
        5 => {
            out.push(DisplayOp::Box(shape.half_extents));
        }
        12 | 13 | 28 => {
            recurse(shape.child_token, &mut out);
        }
        other => {
            delegated(other, &mut out);
        }
    }
    out
}

/// 凸半径表示の判定（部分）: 球・複数球・平面・カプセル・複数レイ・
/// サンプル高さ場はそのまま素通り（何も作らない）。円柱と箱は最小可視半径を
/// 超えた場合のみ表示を作る。その他種別は再帰・委譲シーム。
pub fn convex_radius_case(
    shape_type: i32,
    radius: f32,
    min_visible_radius: f32,
    cyl_radius: f32,
    half_extents: V4,
) -> Option<DisplayOp> {
    match shape_type {
        // 素通りケース群。
        0 | 1 | 2 | 3 | 4 | 5 => None,
        6 => {
            // 円柱ケースとして扱う種別番号は統合先の列挙に合わせる。
            if radius > min_visible_radius {
                let total = cyl_radius + radius;
                Some(DisplayOp::Cylinder([0.0; 4], [0.0; 4], total, 0, 0))
            } else {
                None
            }
        }
        7 => {
            if radius > min_visible_radius {
                let ext = [
                    half_extents[0] + radius,
                    half_extents[1] + radius,
                    half_extents[2] + radius,
                    half_extents[3] + radius,
                ];
                Some(DisplayOp::Box(ext))
            } else {
                None
            }
        }
        _ => None,
    }
}

/// 違反モータ探索: 状態が最小/最大違反のモータについて、結果速度と目標速度の
/// 差が最大のものを探し、見つかればその状態を「未違反」へ戻す対象として返す。
pub fn find_most_breaching_motor(
    states: &[[i32; 3]],
    result_velocity: &dyn Fn(usize, usize) -> f32,
    target_velocity: &dyn Fn(usize, usize) -> f32,
) -> (f32, i32, i32) {
    // 状態値: 最小違反 = 1, 最大違反 = 2 とする（統合先列挙に合わせる）。
    let mut max_breaching = 0.0f32;
    let mut constraint_index = -1i32;
    let mut coordinate = -1i32;
    for (i, row) in states.iter().enumerate() {
        for c in 0..3 {
            let state = row[c];
            if state == 1 || state == 2 {
                let target = target_velocity(i, c);
                let result = result_velocity(i, c);
                if (state == 1 && result <= target) || (state == 2 && result >= target) {
                    let breach = (result - target).abs();
                    if breach > max_breaching {
                        max_breaching = breach;
                        constraint_index = i as i32;
                        coordinate = c as i32;
                    }
                }
            }
        }
    }
    (max_breaching, constraint_index, coordinate)
}

/// 制約描画の描画順（部分）: 3 つのベクトル列を黄・赤・マゼンタの順に描く。
/// 列の確保・解放は統合先に委ね、ここでは順序と色だけを確定させる。
pub fn ragdoll_draw_order(magenta_packed: u32) -> [(u32, i32); 3] {
    [(0xffff_ff00, 1), (0xffff_0000, 2), (magenta_packed, 1)]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn summary(t: i32) -> ShapeSummary {
        ShapeSummary {
            shape_type: t,
            radius: 2.0,
            spheres: vec![],
            plane_equation: [0.0, 1.0, 0.0, 0.0],
            segment_first: [0.0; 4],
            segment_second: [1.0, 0.0, 0.0, 0.0],
            rays: vec![],
            half_extents: [1.0; 4],
            aabb: ([0.0; 4], [2.0, 4.0, 6.0, 0.0]),
            child_token: 0,
        }
    }

    #[test]
    fn sphere_case() {
        let ops = build_shape_display(&summary(2), [0.0; 4], 1, 2, &mut |_, _| {}, &mut |_, _| {});
        assert_eq!(ops, vec![DisplayOp::Sphere([0.0, 0.0, 0.0, 2.0], 2, 1)]);
    }

    #[test]
    fn plane_major_axis() {
        let ops = build_shape_display(&summary(27), [0.0; 4], 0, 0, &mut |_, _| {}, &mut |_, _| {});
        match &ops[0] {
            DisplayOp::Plane(_, axis, center, half) => {
                assert_eq!(axis[2], 1.0);
                assert_eq!(*half, [1.0, 2.0, 3.0, 0.0]);
                assert_eq!(*center, [1.0, 2.0, 3.0, 0.0]);
            }
            _ => panic!("plane expected"),
        }
    }

    #[test]
    fn breaching_motor_scan() {
        let states = [[0, 1, 0], [2, 0, 0]];
        let (b, ci, co) = find_most_breaching_motor(&states, &|i, c| if i == 0 { 0.0 } else if c == 0 { 5.0 } else { 0.0 }, &|_, _| 1.0);
        assert_eq!(b, 4.0);
        assert_eq!((ci, co), (1, 0));
    }
}
