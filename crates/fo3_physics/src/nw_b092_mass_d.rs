//! B092 ドラフト (形状ディスパッチによる質量特性系)。
//! 根拠: 台帳 ledger-G028 のトレース (正典 f3blk_00960000_o2.cpp)。

use crate::nw_b092_mass_a::MassProperties;
use crate::nw_b092_mass_c::{combine_mass_elements, MassElement};
use crate::nw_b092_types::*;

/// VA 00975d50 の形状モデル。
#[derive(Clone, Debug)]
pub enum ShapeModel {
    Sphere { radius: f32 },
    Box { half_extents: V4 },
    ConvexSpheres { points: Vec<V4> },
    Triangle { a: V4, b: V4, c: V4, radius: f32 },
    Translate { child: Box<ShapeModel>, translation: V4 },
    Transform { child: Box<ShapeModel>, transform: Transform },
    MultiSphere { spheres: Vec<V4> },
    Container { children: Vec<ShapeModel> },
    Capsule { a: V4, b: V4, radius: f32 },
    Cylinder { a: V4, b: V4, radius: f32 },
    /// 種別 27: done へ直行 (合成しない)。
    Done,
    /// 未対応種別: そのまま戻る。
    Other,
}

/// VA 00975d50 の原始形状シーム。
pub struct PrimitiveSeams<'a> {
    pub sphere: &'a dyn Fn(f32, &mut MassProperties),
    pub box_shape: &'a dyn Fn(V4, &mut MassProperties),
    pub triangle: &'a dyn Fn(V4, V4, V4, f32, &mut MassProperties),
    pub capsule: &'a dyn Fn(V4, V4, f32, &mut MassProperties),
    pub cylinder: &'a dyn Fn(V4, V4, f32, &mut MassProperties),
    pub points: &'a dyn Fn(&[V4], &mut MassProperties),
    /// 基底変換シーム (合成用)。
    pub change_basis: &'a dyn Fn(&mut crate::nw_b092_mass_a::Mat3, &QsTransform),
    /// 平行軸シーム (合成用)。
    pub add_inertia: &'a dyn Fn(&V4, f32, &mut crate::nw_b092_mass_a::Mat3),
    /// 体積によるスケール (009717b0 の対象構造版)。
    pub scale_properties: &'a dyn Fn(&mut MassProperties, f32),
}

/// VA 00975d50: 形状種別で分岐して原始質量特性を求め、体積が非 0 なら
/// 体積でスケールし、既存 result (単位変換) と今回分 (transform 付き)
/// の 2 要素を VA 00972930 の合成で result へ寄せる。再帰種別
/// (Translate/Transform/MultiSphere/Container) は合成せず直接 result
/// へ再帰する。種別 27 と未対応は合成せず戻る。
pub fn shape_mass_properties(
    shape: &ShapeModel,
    transform: &Transform,
    result: &mut MassProperties,
    seams: &PrimitiveSeams,
) {
    let mut mass_properties = MassProperties::default();
    match shape {
        ShapeModel::Sphere { radius } => (seams.sphere)(*radius, &mut mass_properties),
        ShapeModel::Box { half_extents } => (seams.box_shape)(*half_extents, &mut mass_properties),
        ShapeModel::ConvexSpheres { points } => {
            (seams.points)(points, &mut mass_properties);
        }
        ShapeModel::Triangle { a, b, c, radius } => {
            (seams.triangle)(*a, *b, *c, *radius, &mut mass_properties)
        }
        ShapeModel::Translate { child, translation } => {
            let mut local = Transform::default();
            local.rotation = Rot3::identity();
            local.translation = *translation;
            let mut combined = Transform::default();
            combined.set_mul(transform, &local);
            let qs = transform_to_qs(&combined);
            let _ = qs;
            shape_mass_properties(child, &combined, result, seams);
            return;
        }
        ShapeModel::Transform {
            child,
            transform: inner,
        } => {
            let mut combined = Transform::default();
            combined.set_mul(transform, inner);
            shape_mass_properties(child, &combined, result, seams);
            return;
        }
        ShapeModel::MultiSphere { spheres } => {
            for s in spheres {
                let mut t = *transform;
                // 球中心への平行移動: 回転列で中心を回し平行移動へ加える
                // (原典の FUN_008d28e0 相当)。
                let rotated = transform.rotation.rotate_dir(*s);
                t.translation = V4::add4(transform.translation, rotated);
                let sphere = ShapeModel::Sphere { radius: s.w };
                shape_mass_properties(&sphere, &t, result, seams);
            }
            return;
        }
        ShapeModel::Container { children } => {
            for child in children {
                shape_mass_properties(child, transform, result, seams);
            }
            return;
        }
        ShapeModel::Capsule { a, b, radius } => {
            (seams.capsule)(*a, *b, *radius, &mut mass_properties)
        }
        ShapeModel::Cylinder { a, b, radius } => {
            (seams.cylinder)(*a, *b, *radius, &mut mass_properties)
        }
        ShapeModel::Done | ShapeModel::Other => return,
    }
    if mass_properties.volume != 0.0 {
        let volume = mass_properties.volume;
        (seams.scale_properties)(&mut mass_properties, volume);
        let existing = MassElement {
            transform: QsTransform::identity(),
            properties: *result,
        };
        let current = MassElement {
            transform: transform_to_qs(transform),
            properties: mass_properties,
        };
        let mut combined = MassProperties::default();
        combine_mass_elements(
            &[existing, current],
            &mut combined,
            seams.change_basis,
            seams.add_inertia,
        );
        *result = combined;
    }
}

/// Transform (回転行列形) から QsTransform へ。
pub fn transform_to_qs(t: &Transform) -> QsTransform {
    QsTransform {
        translation: t.translation,
        rotation: quat_from_rot(t.rotation),
        scale: V4::new(1.0, 1.0, 1.0, 1.0),
    }
}

/// VA 009767c0: 整数列を作業列へコピーし、集計シームへ渡す。
pub fn forward_items_to_aggregate(
    items: &[i32],
    arg: i32,
    value: f32,
    mut aggregate: impl FnMut(&[i32], i32, f32),
) {
    let arr: Vec<i32> = items.to_vec();
    aggregate(&arr, arg, value);
}

/// VA 009768c0: 単位変換で VA 00975d50 を呼び、体積 (先頭フィールド)
/// が非 0 なら t / 体積 で全体をスケールし、結果を出力へコピーする。
/// スケールと出力コピーはシーム (009717b0 / 00976ae0 の対象構造版)。
pub fn shape_mass_scaled(
    shape: &ShapeModel,
    t: f32,
    seams: &PrimitiveSeams,
    scale_whole: impl Fn(&mut MassProperties, f32),
    mut copy_out: impl FnMut(&MassProperties),
) {
    let identity = Transform {
        rotation: Rot3::identity(),
        translation: V4::new(0.0, 0.0, 0.0, 0.0),
    };
    let mut result = MassProperties::default();
    shape_mass_properties(shape, &identity, &mut result, seams);
    let mut a = result;
    if a.volume != 0.0 {
        let volume = a.volume;
        scale_whole(&mut a, t / volume);
        copy_out(&a);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nw_b092_mass_a::Mat3;
    use std::cell::Cell;

    fn test_seams() -> PrimitiveSeams<'static> {
        PrimitiveSeams {
            sphere: &|r, out| {
                out.volume = r;
                out.mass = 1.0;
            },
            box_shape: &|_h, _o| {},
            triangle: &|_a, _b, _c, _r, _o| {},
            capsule: &|_a, _b, _r, _o| {},
            cylinder: &|_a, _b, _r, _o| {},
            points: &|_p, _o| {},
            change_basis: &|_m: &mut Mat3, _t| {},
            add_inertia: &|_s, _m, _t| {},
            scale_properties: &|_o, _s| {},
        }
    }

    #[test]
    fn shape_dispatch_sphere_combines() {
        let seams = test_seams();
        let mut result = MassProperties::default();
        let shape = ShapeModel::Sphere { radius: 2.0 };
        shape_mass_properties(&shape, &Transform::default(), &mut result, &seams);
        // 要素は result(質量0) と今回分(質量1) — 合成は総質量 1 で成立し、
        // 体積は今回分の 2 が残る。
        assert_eq!(result.mass, 1.0);
        assert_eq!(result.volume, 2.0);
        // Done は何もしない。
        let mut result2 = MassProperties::default();
        shape_mass_properties(&ShapeModel::Done, &Transform::default(), &mut result2, &seams);
        assert_eq!(result2.mass, 0.0);
    }

    #[test]
    fn forward_and_scaled() {
        let got = Cell::new(0i32);
        forward_items_to_aggregate(&[1, 2, 3], 5, 0.5, |arr, arg, _v| {
            got.set(arr.len() as i32 + arg);
        });
        assert_eq!(got.get(), 8);
    }
}
