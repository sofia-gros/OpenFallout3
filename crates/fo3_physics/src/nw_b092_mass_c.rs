//! B092 ドラフト (慣性テンソル主軸化 / 質量合成系)。
//! 根拠: 台帳 ledger-G028 のトレース (正典 f3blk_00960000_o2.cpp)。

use crate::nw_b092_mass_a::{MassProperties, Mat3};
use crate::nw_b092_types::*;

/// VA 00972180: 慣性テンソルの主軸化 (Jacobi 回転 5 回まで)。
/// 各回で非対角の最大二乗要素を選び、1.4210855e-14 未満なら終了。
/// 回転角は原典の a / sina / r / co / si の計算順そのまま。
/// 終了後、主軸の列 0 を正規化し、列 1 = 列2 × 列0、列 2 = 列0 × 列1
/// として直交化する。
pub fn diagonalize_inertia(inertia: &mut Mat3, principle_axis_out: &mut Mat3) {
    *principle_axis_out = Mat3::identity();
    let mut iterations = 5;
    while iterations > 0 {
        iterations -= 1;
        let mut max_val_sqrd = inertia.get(1, 0) * inertia.get(1, 0);
        let mut max_r = 1usize;
        let mut max_c = 0usize;
        for c in 0..2usize {
            let mut v = inertia.get(2, c);
            v *= v;
            if v > max_val_sqrd {
                max_val_sqrd = v;
                max_r = 2;
                max_c = c;
            }
        }
        if max_val_sqrd < 1.4210855e-14 {
            break;
        }
        let w = inertia.get(max_c, max_r);
        let x = inertia.get(max_c, max_c);
        let y = inertia.get(max_r, max_r);
        let a = (y - x) / (2.0 * w);
        let sina = if a > 0.0 { 1.0 } else { -1.0 };
        let r = sina / (a.abs() + (1.0 + a * a).sqrt());
        let co = 1.0 / (1.0 + r * r).sqrt();
        let si = r * co;
        let mut rot = Mat3::identity();
        rot.set(max_c, max_c, co);
        rot.set(max_r, max_r, co);
        rot.set(max_c, max_r, -si);
        rot.set(max_r, max_c, si);
        let tmp = rot.mul(inertia);
        rot.set(max_c, max_r, si);
        rot.set(max_r, max_c, -si);
        *inertia = tmp.mul(&rot);
        let tmp2 = principle_axis_out.mul(&rot);
        *principle_axis_out = tmp2;
    }
    principle_axis_out.cols[0] = principle_axis_out.cols[0].normalize3();
    let c1 = V4::cross(principle_axis_out.cols[2], principle_axis_out.cols[0]).normalize3();
    principle_axis_out.cols[1] = c1;
    let c2 = V4::cross(principle_axis_out.cols[0], principle_axis_out.cols[1]).normalize3();
    principle_axis_out.cols[2] = c2;
}

/// VA 00972930 の要素。
#[derive(Clone, Copy, Debug, Default)]
pub struct MassElement {
    pub transform: QsTransform,
    pub properties: MassProperties,
}

/// VA 00972930: 要素群の質量特性を合成する。総質量が 0 以下なら 1。
/// 重心は質量加重平均、慣性は基底変換シーム + 平行軸シームで寄せ集める。
pub fn combine_mass_elements(
    elements: &[MassElement],
    result: &mut MassProperties,
    change_basis: impl Fn(&mut Mat3, &QsTransform),
    add_inertia: impl Fn(&V4, f32, &mut Mat3),
) -> i32 {
    let mut group_center = V4::new(0.0, 0.0, 0.0, 0.0);
    let mut group_mass = 0.0f32;
    let mut group_volume = 0.0f32;
    for e in elements {
        let com_world = e.transform.transform_pos(e.properties.center_of_mass);
        group_center = group_center.add_mul4(e.properties.mass, com_world);
        group_mass += e.properties.mass;
        group_volume += e.properties.volume;
    }
    if group_mass <= 0.0 {
        return 1;
    }
    group_center = group_center.mul4(1.0 / group_mass);
    result.center_of_mass = group_center;
    result.mass = group_mass;
    result.volume = group_volume;
    result.inertia = Mat3::zero();
    for e in elements {
        let mut inertia_tensor = e.properties.inertia;
        change_basis(&mut inertia_tensor, &e.transform);
        let com_world = e.transform.transform_pos(e.properties.center_of_mass);
        let shift = V4::sub4(com_world, group_center);
        add_inertia(&shift, e.properties.mass, &mut inertia_tensor);
        result.inertia = result.inertia.add(&inertia_tensor);
    }
    0
}

/// VA 00970b70: 引数がある場合のみ、頂点列シームで頂点を用意し形状を
/// 構築シームで作り、半径を設定、初期化/解放/後処理シームを順に呼ぶ。
pub fn build_convex_shape_from_arg(
    has_arg: bool,
    num_verts: usize,
    radius: f32,
    mut verts: impl FnMut(usize),
    mut construct: impl FnMut(f32),
    mut init: impl FnMut(),
    mut release: impl FnMut(),
    mut post: impl FnMut(),
) {
    if has_arg {
        verts(num_verts);
        construct(radius);
        init();
        release();
        post();
    }
}

/// VA 00970d40: ソースの unk04 が非 0 の場合のみ、抽出シームを呼んで
/// 構築シームの結果を返す。それ以外は 0 (なし)。
pub fn build_object_from_source(
    src_unk04: u32,
    mut extract: impl FnMut(),
    mut construct: impl FnMut() -> usize,
) -> usize {
    let mut result = 0usize;
    if src_unk04 != 0 {
        extract();
        result = construct();
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diagonalize_diagonal_input() {
        let mut inertia = Mat3 {
            cols: [
                V4::new(3.0, 0.0, 0.0, 0.0),
                V4::new(0.0, 2.0, 0.0, 0.0),
                V4::new(0.0, 0.0, 1.0, 0.0),
            ],
        };
        let mut axes = Mat3::zero();
        diagonalize_inertia(&mut inertia, &mut axes);
        assert_eq!(inertia.get(0, 0), 3.0);
        assert_eq!(axes.cols[0], V4::new(1.0, 0.0, 0.0, 0.0));
        assert_eq!(axes.cols[1], V4::new(0.0, 1.0, 0.0, 0.0));
        assert_eq!(axes.cols[2], V4::new(0.0, 0.0, 1.0, 0.0));
    }

    #[test]
    fn combine_two_equal_masses() {
        let e = |x: f32| MassElement {
            transform: QsTransform {
                translation: V4::new(x, 0.0, 0.0, 0.0),
                ..Default::default()
            },
            properties: MassProperties {
                volume: 2.0,
                mass: 3.0,
                center_of_mass: V4::new(0.0, 0.0, 0.0, 0.0),
                inertia: Mat3::zero(),
            },
        };
        let mut result = MassProperties::default();
        let rc = combine_mass_elements(&[e(-1.0), e(1.0)], &mut result, |_, _| {}, |_, _, _| {});
        assert_eq!(rc, 0);
        assert_eq!(result.mass, 6.0);
        assert_eq!(result.volume, 4.0);
        assert_eq!(result.center_of_mass, V4::new(0.0, 0.0, 0.0, 0.0));
        let mut empty = MassProperties::default();
        assert_eq!(combine_mass_elements(&[], &mut empty, |_, _| {}, |_, _, _| {}), 1);
    }
}
