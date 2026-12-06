//! B087 バンドル: クラス RTTI グローバルオブジェクト初期化子 39 件の登録表。
//!
//! 原典では、各クラスの RTTI オブジェクト (名前文字列と基底クラス RTTI
//! オブジェクトへのリンクを持つ 8 バイトの静的オブジェクト) が、起動時の
//! 動的初期化子によってコンストラクタ (名前と基底をそのまま格納するだけ)
//! で初期化される。本バンドルの 39 行は台帳 ledger-S052 の行
//! 498–500, 506, 885–910, 915–923 で、台帳のキーアドレスはシンボル名に
//! 埋め込まれたトークンであり、実初期化子は別のアドレスに束縛されている
//! (行ごとの対応は S2-ARB-RTTI-GAP の確定済み表による)。
//!
//! 実オブジェクトそのものは [`crate::rtti_objects`] に束縛アドレス側の
//! 行として既に下書きされているため、本モジュールは二重にオブジェクトを
//! 作らず、本バンドルの 39 行が指すオブジェクトへの参照を台帳順に並べた
//! 登録表として着地する。各行の初期化の効果 (名前の格納・基底リンクの
//! 格納) は参照先オブジェクトがそのまま保持する。

use crate::rtti_objects::*;

/// 本バンドル 39 行の RTTI オブジェクト (台帳 ledger-S052 の行順)。
///
/// 並びは台帳行 498, 499, 500, 506, 885, 886, 887, 888, 889, 890, 891,
/// 892, 893, 894, 895, 896, 897, 898, 899, 900, 901, 902, 903, 904, 905,
/// 906, 907, 908, 909, 910, 915, 916, 917, 918, 919, 920, 921, 922, 923
/// の順である。
pub static B087_RTTI_INITIALIZER_OBJECTS: [&RttiObject; 39] = [
    &NI_P_SYS_FIELD_MAX_DISTANCE_CTLR_RTTI,
    &NI_P_SYS_FIELD_MAGNITUDE_CTLR_RTTI,
    &NI_P_SYS_FIELD_ATTENUATION_CTLR_RTTI,
    &NI_P_SYS_EMITTER_SPEED_CTLR_RTTI,
    &NI_P_SYS_EMITTER_PLANAR_ANGLE_VAR_CTLR_RTTI,
    &NI_P_SYS_EMITTER_PLANAR_ANGLE_CTLR_RTTI,
    &NI_D3_D_SHADER_CONSTANT_MAP_RTTI,
    &NI_P_SYS_EMITTER_LIFE_SPAN_CTLR_RTTI,
    &NI_P_SYS_EMITTER_INITIAL_RADIUS_CTLR_RTTI,
    &NI_P_SYS_EMITTER_DECLINATION_VAR_CTLR_RTTI,
    &NI_P_SYS_EMITTER_DECLINATION_CTLR_RTTI,
    &NI_P_SYS_EMITTER_CTLR_DATA_RTTI,
    &NI_P_SYS_DRAG_MODIFIER_RTTI,
    &NI_P_SYS_DRAG_FIELD_MODIFIER_RTTI,
    &NI_P_SYS_COLOR_MODIFIER_RTTI,
    &NI_P_SYS_COLLIDER_MANAGER_RTTI,
    &NI_P_SYS_BOUND_UPDATE_MODIFIER_RTTI,
    &NI_P_SYS_BOMB_MODIFIER_RTTI,
    &BHK_POSITION_CONSTRAINT_MOTOR_RTTI,
    &NI_P_SYS_AGE_DEATH_MODIFIER_RTTI,
    &NI_P_SYS_AIR_FIELD_SPREAD_CTLR_RTTI,
    &NI_P_SYS_AIR_FIELD_MODIFIER_RTTI,
    &NI_P_SYS_AIR_FIELD_INHERIT_VELOCITY_CTLR_RTTI,
    &NI_P_SYS_AIR_FIELD_AIR_FRICTION_CTLR_RTTI,
    &NI_MESH_P_SYS_DATA_RTTI,
    &NI_P_SYS_FIELD_MODIFIER_RTTI,
    &NI_P_SYS_COLLIDER_RTTI,
    &NI_P_SYS_MODIFIER_BOOL_CTLR_RTTI,
    &NI_P_SYS_MODIFIER_FLOAT_CTLR_RTTI,
    &BS_FADE_NODE_RTTI,
    &DISTANT_LOD_SHADER_PROPERTY_RTTI,
    &TALL_GRASS_SHADER_PROPERTY_RTTI,
    &SHADOW_SCENE_NODE_RTTI,
    &BS_SHADER_ACCUMULATOR_RTTI,
    &BS_SHADER_PP_LIGHTING_PROPERTY_RTTI,
    &BHK_VELOCITY_CONSTRAINT_MOTOR_RTTI,
    &WATER_SHADER_PROPERTY_RTTI,
    &BHK_SPRING_DAMPER_CONSTRAINT_MOTOR_RTTI,
    &NI_GPU_PROGRAM_CACHE_RTTI,
];

#[cfg(test)]
mod tests {
    use super::*;

    /// 台帳行順の (名前, 基底名) 期待表。期待値は各行トレースの
    /// コンストラクタ引数 (名前・基底) の確定対応表からの独立リテラル。
    const EXPECTED: [(&str, Option<&str>); 39] = [
        ("NiPSysFieldMaxDistanceCtlr", Some("NiPSysModifierFloatCtlr")),
        ("NiPSysFieldMagnitudeCtlr", Some("NiPSysModifierFloatCtlr")),
        ("NiPSysFieldAttenuationCtlr", Some("NiPSysModifierFloatCtlr")),
        ("NiPSysEmitterSpeedCtlr", Some("NiPSysModifierFloatCtlr")),
        ("NiPSysEmitterPlanarAngleVarCtlr", Some("NiPSysModifierFloatCtlr")),
        ("NiPSysEmitterPlanarAngleCtlr", Some("NiPSysModifierFloatCtlr")),
        ("NiD3DShaderConstantMap", None),
        ("NiPSysEmitterLifeSpanCtlr", Some("NiPSysModifierFloatCtlr")),
        ("NiPSysEmitterInitialRadiusCtlr", Some("NiPSysModifierFloatCtlr")),
        ("NiPSysEmitterDeclinationVarCtlr", Some("NiPSysModifierFloatCtlr")),
        ("NiPSysEmitterDeclinationCtlr", Some("NiPSysModifierFloatCtlr")),
        ("NiPSysEmitterCtlrData", Some("NiObject")),
        ("NiPSysDragModifier", Some("NiPSysModifier")),
        ("NiPSysDragFieldModifier", Some("NiPSysFieldModifier")),
        ("NiPSysColorModifier", Some("NiPSysModifier")),
        ("NiPSysColliderManager", Some("NiPSysModifier")),
        ("NiPSysBoundUpdateModifier", Some("NiPSysModifier")),
        ("NiPSysBombModifier", Some("NiPSysModifier")),
        ("bhkPositionConstraintMotor", None),
        ("NiPSysAgeDeathModifier", Some("NiPSysModifier")),
        ("NiPSysAirFieldSpreadCtlr", Some("NiPSysModifierFloatCtlr")),
        ("NiPSysAirFieldModifier", Some("NiPSysFieldModifier")),
        ("NiPSysAirFieldInheritVelocityCtlr", Some("NiPSysModifierFloatCtlr")),
        ("NiPSysAirFieldAirFrictionCtlr", Some("NiPSysModifierFloatCtlr")),
        ("NiMeshPSysData", Some("NiPSysData")),
        ("NiPSysFieldModifier", Some("NiPSysModifier")),
        ("NiPSysCollider", Some("NiObject")),
        ("NiPSysModifierBoolCtlr", Some("NiPSysModifierCtlr")),
        ("NiPSysModifierFloatCtlr", Some("NiPSysModifierCtlr")),
        ("BSFadeNode", Some("NiNode")),
        ("DistantLODShaderProperty", Some("BSShaderLightingProperty")),
        ("TallGrassShaderProperty", Some("BSShaderLightingProperty")),
        ("ShadowSceneNode", Some("NiNode")),
        ("BSShaderAccumulator", Some("NiAlphaAccumulator")),
        ("BSShaderPPLightingProperty", Some("BSShaderLightingProperty")),
        ("bhkVelocityConstraintMotor", None),
        ("WaterShaderProperty", Some("BSShaderProperty")),
        ("bhkSpringDamperConstraintMotor", None),
        ("NiGPUProgramCache", None),
    ];

    #[test]
    fn b087_rtti_table_matches_trace_names_and_bases() {
        assert_eq!(B087_RTTI_INITIALIZER_OBJECTS.len(), 39);
        for (object, (name, base)) in B087_RTTI_INITIALIZER_OBJECTS.iter().zip(EXPECTED.iter()) {
            assert_eq!(object.name(), *name);
            assert_eq!(object.base().map(|b| b.name()), *base);
        }
    }

    #[test]
    fn b087_rtti_root_rows_have_no_base() {
        // 基底引数がヌル (ルート登録) の 5 件: 表の位置 6, 18, 35, 37, 38。
        for index in [6usize, 18, 35, 37, 38] {
            assert!(B087_RTTI_INITIALIZER_OBJECTS[index].base().is_none());
        }
        // それ以外は全て基底を持つ。
        for (index, object) in B087_RTTI_INITIALIZER_OBJECTS.iter().enumerate() {
            if ![6usize, 18, 35, 37, 38].contains(&index) {
                assert!(object.base().is_some(), "index {index}");
            }
        }
    }

    #[test]
    fn b087_rtti_kind_of_walks_base_chain() {
        // NiPSysDragFieldModifier → NiPSysFieldModifier → NiPSysModifier → NiObject。
        let drag_field = B087_RTTI_INITIALIZER_OBJECTS[13];
        assert!(drag_field.is_kind_of("NiPSysDragFieldModifier"));
        assert!(drag_field.is_kind_of("NiPSysFieldModifier"));
        assert!(drag_field.is_kind_of("NiPSysModifier"));
        assert!(drag_field.is_kind_of("NiObject"));
        assert!(!drag_field.is_kind_of("NiNode"));
    }
}
