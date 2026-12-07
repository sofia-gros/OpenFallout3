//! B075 下書き (続き): 速度制限つき両側拘束・複数軸スキーマ・
//! 単一エントリ・モータ拘束・線形両側ラッパ。
//!
//! 検証は後段フェーズで行う。

use crate::b075_constraint::{
    stamp_type_byte, BilateralInfo, ConstraintBody, ConstraintQueryIn, JacobianRow, EPSILON_BIAS,
};
use crate::b075_gsk::Vec4;

/// 速度制限つき両側拘束の再構築シーム (3 軸ぶんの行を作り直す本体は別系統)。
pub trait LimitedBilateralSeam {
    /// 位置組から初期ヤコビアン (3 行) を作る。
    fn build_initial(&mut self, pos_a: &Vec4, pos_b: &Vec4, query: &ConstraintQueryIn) -> [JacobianRow; 3];
    /// 指定ピボット組と軸方向で 1 行作る。
    fn build_axis(
        &mut self,
        p1: &Vec4,
        p2: &Vec4,
        dir: &Vec4,
        query: &ConstraintQueryIn,
    ) -> JacobianRow;
}

/// 速度制限つき両側拘束: 誤差ベクトルの長さが上限を超えたら、
/// 4 乗根の割合で重心から寄せた点で 3 軸を作り直し、
/// 誤差成分へその割合を掛けて線形 w へ戻す。
pub fn build_limited_bilateral<S: LimitedBilateralSeam>(
    seam: &mut S,
    pos_a: &Vec4,
    pos_b: &Vec4,
    max_velocity: f32,
    query: &ConstraintQueryIn,
    body_a_pos: &Vec4,
    body_b_pos: &Vec4,
) -> [JacobianRow; 3] {
    let mut jac = seam.build_initial(pos_a, pos_b, query);
    let error = Vec4::new(jac[0].linear.w, jac[1].linear.w, jac[2].linear.w, 0.0);
    let len = error.length_squared3().sqrt();
    let limit = max_velocity * query.rhs_factor;
    if len > limit {
        let fraction = (limit / len).sqrt().sqrt();
        let p1 = Vec4::interpolate4(body_a_pos, pos_a, fraction);
        let p2 = Vec4::interpolate4(body_b_pos, pos_b, fraction);
        let axes = [
            Vec4::new(1.0, 0.0, 0.0, 0.0),
            Vec4::new(0.0, 1.0, 0.0, 0.0),
            Vec4::new(0.0, 0.0, 1.0, 0.0),
        ];
        for (i, axis) in axes.iter().enumerate() {
            jac[i] = seam.build_axis(&p1, &p2, axis, query);
        }
        jac[0].linear.w = error.x * fraction;
        jac[1].linear.w = error.y * fraction;
        jac[2].linear.w = error.z * fraction;
    }
    jac
}

/// 複数軸スキーマの 1 行 (両剛体の角部とスケール)。
#[derive(Clone, Copy, Debug, Default)]
pub struct SchemaRow {
    /// A 側角部 (w は対角の逆数、x 最下位バイトに種別 0x0D)。
    pub angular0: Vec4,
    /// B 側角部 (w は重み付き減衰)。
    pub angular1: Vec4,
    /// スケール (入力スケール × tau)。
    pub scale: f32,
}

/// 複数軸スキーマの構築: カウンタは末尾から逆順に数えるが、軸と重みは
/// 先頭から順に消費し、軸ごとにスキーマ行を 1 つずつ作って進める。
/// 各行は軸を両剛体で回転 (B 側は全成分反転してから) し、二乗重み合計の
/// 水平 3 成分和にイプシロンを加えた対角から逆数を作り、重み×減衰を
/// B 側 w へ、入力スケール × tau をスケールへ入れ、A 側 x に
/// イプシロンを加えて種別 0x0D を打つ。
pub fn build_multi_axis_schema(
    axes: &[Vec4],
    weights: &[f32],
    in_scale: f32,
    tau: f32,
    damping: f32,
    body_a: &ConstraintBody,
    body_b: &ConstraintBody,
    out: &mut Vec<SchemaRow>,
) {
    let num_axes = axes.len() as i32;
    let mut i = num_axes - 1;
    let mut idx = 0usize;
    while i >= 0 {
        let axis = &axes[idx];
        let weight = weights[idx];
        let angular0 = if body_a.matrix_is_identity {
            *axis
        } else {
            body_a.core_from_world.rotate_dir(axis)
        };
        let angular1 = if body_b.matrix_is_identity {
            axis.neg4()
        } else {
            body_b.core_from_world.rotate_dir(&axis.neg4())
        };
        let mut tmp_a = Vec4::new(
            angular0.x * angular0.x,
            angular0.y * angular0.y,
            angular0.z * angular0.z,
            angular0.w * angular0.w,
        );
        let mut tmp_b = Vec4::new(
            angular1.x * angular1.x,
            angular1.y * angular1.y,
            angular1.z * angular1.z,
            angular1.w * angular1.w,
        );
        tmp_a = Vec4::new(
            tmp_a.x * body_a.inv_masses.x,
            tmp_a.y * body_a.inv_masses.y,
            tmp_a.z * body_a.inv_masses.z,
            tmp_a.w * body_a.inv_masses.w,
        );
        tmp_b = Vec4::new(
            tmp_b.x * body_b.inv_masses.x,
            tmp_b.y * body_b.inv_masses.y,
            tmp_b.z * body_b.inv_masses.z,
            tmp_b.w * body_b.inv_masses.w,
        );
        tmp_a = tmp_a.add4(&tmp_b);
        let sum = tmp_a.x + tmp_a.y + tmp_a.z;
        let diag = sum + EPSILON_BIAS;
        let mut row = SchemaRow {
            angular0,
            angular1,
            scale: in_scale * tau,
        };
        row.angular0.w = 1.0 / diag;
        row.angular1.w = weight * damping;
        row.angular0.x = stamp_type_byte(row.angular0.x + EPSILON_BIAS, 0x0D);
        out.push(row);
        idx += 1;
        i -= 1;
    }
}

/// 単一拘束エントリの入力 (接触点・方向・付随値と、その保持者の値)。
#[derive(Clone, Copy, Debug, Default)]
pub struct SingleEntryInput {
    /// 接触点 (ワールド)。
    pub position: Vec4,
    /// 拘束方向。
    pub direction: Vec4,
    /// 入力側の付随スカラ。
    pub field20: f32,
    /// 保持者側のスカラ (線形 w の左項)。
    pub holder_field04: f32,
}

/// 単一拘束エントリの相手情報 (両剛体と付随スカラ群)。
#[derive(Clone, Copy, Debug, Default)]
pub struct SingleEntryPair {
    /// 相手側の付随スカラ (入力値と掛けて付随値になる)。
    pub field04: f32,
    /// 線形 w の右項。
    pub field1c: f32,
    /// A 角部 w の分子 (対角で割る)。
    pub field20: f32,
    /// A 剛体。
    pub body_a: ConstraintBody,
    /// B 剛体。
    pub body_b: ConstraintBody,
}

/// 単一拘束エントリの構築: 線形部へ方向を入れ、腕 (接触点 - 剛体位置) と
/// 方向の外積を A 側は da×方向、B 側は 方向×db の向きで作って各剛体で
/// 回転し (恒等ならそのまま)、角部の二乗へ各剛体の慣性重みを掛けて
/// 合算したもの (w は両剛体の慣性 w の和で上書き) にイプシロンを加えた
/// 対角を B 角部の w へ、その対角で相手値を割ったものを A 角部の w へ、
/// 保持者値 × 相手値を線形 w へ入れる。
pub fn build_single_entry(input: &SingleEntryInput, pair: &SingleEntryPair) -> JacobianRow {
    let a = &pair.body_a;
    let b = &pair.body_b;
    let mut row = JacobianRow {
        linear: input.direction,
        ..Default::default()
    };
    let da = input.position.sub4(&a.center_of_mass);
    let db = input.position.sub4(&b.center_of_mass);
    let ca = da.cross3(&input.direction);
    row.angular_a = if a.matrix_is_identity {
        ca
    } else {
        a.core_from_world.rotate_dir(&ca)
    };
    let cb = input.direction.cross3(&db);
    row.angular_b = if b.matrix_is_identity {
        cb
    } else {
        b.core_from_world.rotate_dir(&cb)
    };
    let mut va = Vec4::new(
        row.angular_a.x * row.angular_a.x,
        row.angular_a.y * row.angular_a.y,
        row.angular_a.z * row.angular_a.z,
        row.angular_a.w * row.angular_a.w,
    );
    let mut vb = Vec4::new(
        row.angular_b.x * row.angular_b.x,
        row.angular_b.y * row.angular_b.y,
        row.angular_b.z * row.angular_b.z,
        row.angular_b.w * row.angular_b.w,
    );
    va = Vec4::new(
        va.x * a.inv_masses.x,
        va.y * a.inv_masses.y,
        va.z * a.inv_masses.z,
        va.w * a.inv_masses.w,
    );
    vb = Vec4::new(
        vb.x * b.inv_masses.x,
        vb.y * b.inv_masses.y,
        vb.z * b.inv_masses.z,
        vb.w * b.inv_masses.w,
    );
    va = va.add4(&vb);
    va.w = a.inv_masses.w + b.inv_masses.w;
    let denom = va.x + va.y + va.z + va.w + EPSILON_BIAS;
    row.angular_b.w = denom;
    row.angular_a.w = pair.field20 / denom;
    row.linear.w = input.holder_field04 * pair.field1c;
    row
}

/// 単一拘束エントリの発行 (種別 8): 構築結果へ
/// 付随値 (入力値 × 相手値) を入れ、線形 x にイプシロンを加え種別 8 を打つ。
pub fn emit_single_entry(input: &SingleEntryInput, pair: &SingleEntryPair) -> JacobianRow {
    let mut row = build_single_entry(input, pair);
    row.field30 = input.field20 * pair.field04;
    row.linear.x = stamp_type_byte(row.linear.x + EPSILON_BIAS, 8);
    row
}

/// モータ拘束: 線形部へ方向を入れ、腕 (点 - 重心) と方向の外積を角部へ
/// (恒等でなければコア回転で写す) し、角部の二乗重み合計 (+イプシロン)
/// を B 角部の w へ、その逆数を A 角部の w と戻り値へ入れる。
pub fn build_motor(
    v: &Vec4,
    p: &Vec4,
    a: &ConstraintBody,
    b: &ConstraintBody,
) -> (JacobianRow, f32) {
    let mut row = JacobianRow {
        linear: *v,
        ..Default::default()
    };
    let da = p.sub4(&a.center_of_mass);
    let db = p.sub4(&b.center_of_mass);
    let ca = da.cross3(v);
    row.angular_a = if a.matrix_is_identity {
        ca
    } else {
        a.core_from_world.rotate_dir(&ca)
    };
    let cb = v.cross3(&db);
    row.angular_b = if b.matrix_is_identity {
        cb
    } else {
        b.core_from_world.rotate_dir(&cb)
    };
    let mut aa = Vec4::new(
        row.angular_a.x * row.angular_a.x,
        row.angular_a.y * row.angular_a.y,
        row.angular_a.z * row.angular_a.z,
        row.angular_a.w * row.angular_a.w,
    );
    let mut bb = Vec4::new(
        row.angular_b.x * row.angular_b.x,
        row.angular_b.y * row.angular_b.y,
        row.angular_b.z * row.angular_b.z,
        row.angular_b.w * row.angular_b.w,
    );
    aa = Vec4::new(
        aa.x * a.inv_masses.x,
        aa.y * a.inv_masses.y,
        aa.z * a.inv_masses.z,
        aa.w * a.inv_masses.w,
    );
    bb = Vec4::new(
        bb.x * b.inv_masses.x,
        bb.y * b.inv_masses.y,
        bb.z * b.inv_masses.z,
        bb.w * b.inv_masses.w,
    );
    aa = aa.add4(&bb);
    aa.w = b.inv_masses.w + a.inv_masses.w;
    let mut d = aa.x + aa.y + aa.z + aa.w;
    d += EPSILON_BIAS;
    row.angular_b.w = d;
    let inv = 1.0 / d;
    row.angular_a.w = inv;
    (row, inv)
}

/// 線形両側拘束のラッパ: 開始・終了・書き出しの 3 段を順に呼ぶ。
pub trait LinearBilateralFlow {
    /// 開始段 (ピボットと方向から行の下地を作る)。
    fn begin(&mut self, info: &BilateralInfo, query: &ConstraintQueryIn) -> JacobianRow;
    /// 終了段 (右辺を確定する)。
    fn end(&mut self, row: &mut JacobianRow, custom_rhs: f32, rhs_factor: f32);
    /// 書き出し段。
    fn flush(&mut self, row: &JacobianRow);
}

/// 線形両側拘束ラッパの実行順序。
pub fn run_linear_bilateral<F: LinearBilateralFlow>(
    flow: &mut F,
    info: &BilateralInfo,
    query: &ConstraintQueryIn,
    custom_rhs: f32,
) -> JacobianRow {
    let mut row = flow.begin(info, query);
    flow.end(&mut row, custom_rhs, query.rhs_factor);
    flow.flush(&row);
    row
}

#[cfg(test)]
mod tests {
    use super::*;

    fn identity_body(inv_mass_w: f32) -> ConstraintBody {
        ConstraintBody {
            matrix_is_identity: true,
            inv_masses: Vec4::new(1.0, 1.0, 1.0, inv_mass_w),
            ..Default::default()
        }
    }

    fn single_fixture() -> (SingleEntryInput, SingleEntryPair) {
        let input = SingleEntryInput {
            position: Vec4::new(1.0, 0.0, 0.0, 0.0),
            direction: Vec4::new(0.0, 0.0, 1.0, 0.0),
            field20: 4.0,
            holder_field04: 2.0,
        };
        let pair = SingleEntryPair {
            field04: 5.0,
            field1c: 3.0,
            field20: 14.0,
            body_a: identity_body(2.0),
            body_b: identity_body(3.0),
        };
        (input, pair)
    }

    /// 単一エントリ構築: da×方向 = (0,-1,0)、方向×db = (0,1,0) で
    /// 対角は 1+1+w和(5)+eps = 7+eps、A 角部 w は 相手値/対角。
    #[test]
    fn single_entry_build_trace() {
        let (input, pair) = single_fixture();
        let row = build_single_entry(&input, &pair);
        let denom = 7.0 + EPSILON_BIAS;
        assert_eq!(row.angular_a.y, -1.0);
        assert_eq!(row.angular_b.y, 1.0);
        assert!((row.angular_b.w - denom).abs() < 1e-6);
        assert!((row.angular_a.w - 14.0 / denom).abs() < 1e-6);
        assert_eq!(row.linear.z, 1.0);
        assert_eq!(row.linear.w, 6.0);
    }

    /// 単一エントリ発行: 付随値は 入力値×相手値、種別 8 が打たれる。
    #[test]
    fn single_entry_emit_stamps() {
        let (input, pair) = single_fixture();
        let row = emit_single_entry(&input, &pair);
        assert_eq!(row.field30, 20.0);
        assert_eq!(row.linear.x.to_bits() & 0xFF, 8);
    }
}

