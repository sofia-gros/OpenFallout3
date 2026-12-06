//! 点-経路拘束データ: 記述子書き込み・有効判定・生成/破棄・
//! 経路差し替えと拘束構築の中核手順。
//!
//! 経路や変換の実体は呼び出し側シームとし、
//! ここではトレースで確定した定数・分岐・順序を担う。

/// 記述子ブロックへ 2 つの値を書く: オフセット 4 へ 7、先頭へ 0x3c。
pub fn write_descriptor_pair(block: &mut [i32; 2]) {
    block[1] = 7;
    block[0] = 0x3c;
}

/// 拘束アトム記述子（6 ワード）を書き込む。
/// 順序はトレース通り: +0x10 へ自身 +0xc の位置標識値（ここでは
/// 呼び出し側が渡すポインタ相当値）、+0x14 へ 0xc、+0 へ 0、
/// +4 へ 0x180、+8 へ 7、+0xc へ 8。
pub fn write_atom_descriptor(words: &mut [i32; 6], self_plus_c: i32) {
    words[4] = self_plus_c;
    words[5] = 0xc;
    words[0] = 0;
    words[1] = 0x180;
    words[2] = 7;
    words[3] = 8;
}

/// 有効判定: 対象ポインタ相当が非 0 かつ、もう一方の値が真。
pub fn constraint_is_active(has_target: bool, other: bool) -> bool {
    has_target && other
}

/// 生成時の初期値。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PointToPathInit {
    /// 経路（なし）
    pub has_path: bool,
    /// 摩擦（0.0）
    pub friction: f32,
    /// 向き拘束種別（1）
    pub orientation_constraint_type: i8,
    /// ローカル変換 2 件が単位変換かどうか
    pub local_transforms_identity: bool,
}

/// 生成: 経路なし、摩擦 0、向き拘束種別 1、ローカル変換は単位化する。
pub fn point_to_path_init() -> PointToPathInit {
    PointToPathInit {
        has_path: false,
        friction: 0.0,
        orientation_constraint_type: 1,
        local_transforms_identity: true,
    }
}

/// 破棄手順: 保持対象があれば参照解放シームを呼ぶ。戻り値は解放要否。
pub fn destroy_releases(has_held: bool) -> bool {
    has_held
}

/// 経路差し替え手順の操作列。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PathReplaceOp {
    /// 新経路の参照を増やす
    AddRefNew,
    /// 旧経路の参照を減らす
    RemoveRefOld,
    /// 本体側変換を単位化
    IdentityBodyA,
    /// 相手側変換を単位化
    IdentityBodyB,
    /// 本体側変換へ支点 A を設定
    SetTranslationA,
    /// 相手側変換へ支点 B を設定
    SetTranslationB,
}

/// 経路差し替え: 新経路があれば加算、旧経路があれば減算、代入後に
/// 両ローカル変換を単位化し、それぞれへ支点を設定する順序。
pub fn set_path_ops(has_new: bool, has_old: bool) -> Vec<PathReplaceOp> {
    let mut ops = Vec::new();
    if has_new {
        ops.push(PathReplaceOp::AddRefNew);
    }
    if has_old {
        ops.push(PathReplaceOp::RemoveRefOld);
    }
    ops.push(PathReplaceOp::IdentityBodyA);
    ops.push(PathReplaceOp::IdentityBodyB);
    ops.push(PathReplaceOp::SetTranslationA);
    ops.push(PathReplaceOp::SetTranslationB);
    ops
}

/// 向き拘束種別: なし。
pub const ORIENTATION_NONE: i8 = 0;
/// 向き拘束種別: 経路へ拘束。
pub const ORIENTATION_TO_PATH: i8 = 2;

/// 拘束構築で追加されるサブ拘束の種類。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubConstraint {
    /// 摩擦
    Friction,
    /// 線形（垂直方向 1）
    LinearPerp1,
    /// 線形（垂直方向 2）
    LinearPerp2,
    /// 角拘束 1
    AngularFirst,
    /// 角拘束 2
    AngularSecond,
    /// 経路向き角拘束
    AngularToPath,
    /// 制限
    Limit,
}

/// 拘束構築の中核分岐: 摩擦が正なら摩擦を追加し、線形 2 件は常に追加、
/// 向き拘束種別が「なし」より大なら角拘束 2 件を追加し、
/// 「経路へ拘束」と等しければ経路向き角拘束も追加、
/// 閉曲線でなければ制限を追加する。順序はトレース通り。
pub fn build_constraint_plan(friction: f32, orientation_type: i8, is_closed_curve: bool) -> Vec<SubConstraint> {
    let mut plan = Vec::new();
    if friction > 0.0 {
        plan.push(SubConstraint::Friction);
    }
    plan.push(SubConstraint::LinearPerp1);
    plan.push(SubConstraint::LinearPerp2);
    if orientation_type > ORIENTATION_NONE {
        plan.push(SubConstraint::AngularFirst);
        plan.push(SubConstraint::AngularSecond);
        if orientation_type == ORIENTATION_TO_PATH {
            plan.push(SubConstraint::AngularToPath);
        }
    }
    if !is_closed_curve {
        plan.push(SubConstraint::Limit);
    }
    plan
}

/// 制限支点の距離符号: 曲率の負値を使う。
pub fn limit_distance(curvature: f32) -> f32 {
    -curvature
}

/// 破棄（デストラクタ）後の解放判定: フラグ bit0 があれば解放する。
pub fn delete_needs_release(flags: u8) -> bool {
    flags & 1 != 0
}

/// 値転送シームの転送先オフセット（0x60 側メンバーへ所有者経由で書く）。
pub const FORWARD_MEMBER_OFFSET: usize = 0x60;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn descriptor_literals() {
        let mut block = [0; 2];
        write_descriptor_pair(&mut block);
        assert_eq!(block, [0x3c, 7]);
        let mut words = [0; 6];
        write_atom_descriptor(&mut words, 1234);
        assert_eq!(words, [0, 0x180, 7, 8, 1234, 0xc]);
    }

    #[test]
    fn init_and_active() {
        let init = point_to_path_init();
        assert!(!init.has_path);
        assert_eq!(init.friction, 0.0);
        assert_eq!(init.orientation_constraint_type, 1);
        assert!(init.local_transforms_identity);
        assert!(constraint_is_active(true, true));
        assert!(!constraint_is_active(false, true));
        assert!(!constraint_is_active(true, false));
        assert!(destroy_releases(true));
        assert!(!destroy_releases(false));
        assert!(delete_needs_release(1));
        assert!(!delete_needs_release(0));
    }

    #[test]
    fn set_path_order() {
        assert_eq!(
            set_path_ops(true, true),
            vec![
                PathReplaceOp::AddRefNew,
                PathReplaceOp::RemoveRefOld,
                PathReplaceOp::IdentityBodyA,
                PathReplaceOp::IdentityBodyB,
                PathReplaceOp::SetTranslationA,
                PathReplaceOp::SetTranslationB
            ]
        );
        assert_eq!(set_path_ops(false, false).len(), 4);
    }

    #[test]
    fn build_plan_branches() {
        assert_eq!(
            build_constraint_plan(0.0, 0, true),
            vec![SubConstraint::LinearPerp1, SubConstraint::LinearPerp2]
        );
        assert_eq!(
            build_constraint_plan(0.5, 2, false),
            vec![
                SubConstraint::Friction,
                SubConstraint::LinearPerp1,
                SubConstraint::LinearPerp2,
                SubConstraint::AngularFirst,
                SubConstraint::AngularSecond,
                SubConstraint::AngularToPath,
                SubConstraint::Limit
            ]
        );
        assert_eq!(limit_distance(0.25), -0.25);
        assert_eq!(FORWARD_MEMBER_OFFSET, 0x60);
    }
}
