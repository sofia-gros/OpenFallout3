//! 各種既定値生成（回転制約・参照オブジェクト・制約オブジェクト・ブリッジ）。

use crate::{Vec4, ZERO4};

/// 回転制約データの既定値。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RotationalDefaults {
    /// 局所変換 A が恒等か。
    pub local_a_identity: bool,
    /// 局所変換 B が恒等か。
    pub local_b_identity: bool,
    /// 角軸の第1軸。
    pub angular_first_axis: i32,
    /// 角軸の個数。
    pub angular_num_axes: i32,
    /// 局所種別。
    pub local_type: i32,
    /// 角種別。
    pub angular_type: i32,
    /// 参照数。
    pub references: i32,
    /// ユーザデータ。
    pub user_data: u32,
}
/// 回転制約データの既定生成。
pub fn rotational_defaults() -> RotationalDefaults {
    RotationalDefaults {
        local_a_identity: true,
        local_b_identity: true,
        angular_first_axis: 0,
        angular_num_axes: 3,
        local_type: 4,
        angular_type: 13,
        references: 1,
        user_data: 0,
    }
}

/// 参照つきオブジェクトの既定値（幅3/0x14、参照数1、f70=0, f74=1）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RefObjectDefaults {
    /// 幅その1。
    pub width_a: u32,
    /// 幅その2。
    pub width_b: u32,
    /// 参照数。
    pub ref_count: i32,
    /// 補助値。
    pub aux: u32,
    /// ゼロベクトル群（4個）。
    pub vectors: [Vec4; 4],
    /// 末尾値その1。
    pub tail_a: f32,
    /// 末尾値その2。
    pub tail_b: f32,
}
/// 参照つきオブジェクトの既定生成。
pub fn ref_object_defaults() -> RefObjectDefaults {
    RefObjectDefaults {
        width_a: 3,
        width_b: 0x14,
        ref_count: 1,
        aux: 0,
        vectors: [ZERO4; 4],
        tail_a: 0.0,
        tail_b: 1.0,
    }
}

/// 制約オブジェクトの既定生成（その2）: フラグ1、参照0、短整数 2 と 7、
/// 変換は恒等、末尾バイト 0。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ConstraintObjectDefaults {
    /// 先頭タグ。
    pub tag: u32,
    /// フラグ。
    pub flag: u8,
    /// 参照数（揮発）。
    pub ref_count: i32,
    /// 短整数その1。
    pub short_a: i16,
    /// 短整数その2。
    pub short_b: i16,
    /// 変換 A が恒等か。
    pub transform_a_identity: bool,
    /// 変換 B が恒等か。
    pub transform_b_identity: bool,
    /// 末尾バイト。
    pub tail: u8,
}
/// 制約オブジェクトの既定生成を行う。
pub fn constraint_object_defaults(tag: u32) -> ConstraintObjectDefaults {
    ConstraintObjectDefaults {
        tag,
        flag: 1,
        ref_count: 0,
        short_a: 2,
        short_b: 7,
        transform_a_identity: true,
        transform_b_identity: true,
        tail: 0,
    }
}

/// ブリッジつきオブジェクトの既定生成。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BridgeDefaults {
    /// タグ。
    pub tag: u32,
    /// 補助フラグ。
    pub aux: u8,
    /// 補助値。
    pub aux_value: u32,
    /// ブリッジ種別。
    pub bridge_type: i32,
    /// 子。
    pub child: u32,
    /// 浮動小数。
    pub value: f32,
    /// 真偽。
    pub enabled: bool,
    /// 変換 A が恒等か。
    pub transform_a_identity: bool,
    /// 変換 B が恒等か。
    pub transform_b_identity: bool,
    /// ブリッジへ自己登録したか。
    pub bridge_registered: bool,
}
/// ブリッジつきオブジェクトの既定生成を行う。
pub fn bridge_defaults(tag: u32) -> BridgeDefaults {
    BridgeDefaults {
        tag,
        aux: 1,
        aux_value: 0,
        bridge_type: 1,
        child: 0,
        value: 0.0,
        enabled: true,
        transform_a_identity: true,
        transform_b_identity: true,
        bridge_registered: true,
    }
}

