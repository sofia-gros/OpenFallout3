//! B100: 制約アトム初期化群（台帳 G026、VA 00936xxx〜00937xxx 帯）。
//! 各関数は「型IDを遅延解決して type スロットへ書き、引数を名前つきスロットへ順に書く」
//! という同一の計算トレースを持つ。型ID解決（元実装の名前引き）はシームとして分離した。
//! 下書き最大化モード: 検証は後段フェーズ。本モジュールは PASS を自己認証しない。

use crate::b100_refl::{lazy_type_id, ReflObj};

/// 型ID解決シームの型。
pub type Resolve<'a> = &'a mut dyn FnMut(&str) -> i32;

/// VA 009369f0: TYPE_BALL_SOCKET。type のみ書く。
pub fn init_ball_socket(obj: &mut ReflObj, cache: &mut i32, res: Resolve) {
    let id = lazy_type_id(cache, res, "TYPE_BALL_SOCKET");
    obj.set_i32("type", id);
}

/// VA 00936a40: TYPE_STIFF_SPRING。type と length を書く。
pub fn init_stiff_spring(obj: &mut ReflObj, cache: &mut i32, res: Resolve, length: f32) {
    let id = lazy_type_id(cache, res, "TYPE_STIFF_SPRING");
    obj.set_i32("type", id);
    obj.set_f32("length", length);
}

/// VA 00936bd0: TYPE_LIN_LIMIT。type / axisIndex / min / max を書く。
pub fn init_lin_limit(obj: &mut ReflObj, cache: &mut i32, res: Resolve, axis: i8, lo: f32, hi: f32) {
    let id = lazy_type_id(cache, res, "TYPE_LIN_LIMIT");
    obj.set_i32("type", id);
    obj.set_i8("axisIndex", axis);
    obj.set_f32("min", lo);
    obj.set_f32("max", hi);
}

/// VA 00936b20: TYPE_LIN_SOFT。type / axisIndex / tau / damping を書く。
pub fn init_lin_soft(
    obj: &mut ReflObj,
    cache: &mut i32,
    res: Resolve,
    axis_index: i8,
    tau: f32,
    damping: f32,
) {
    let id = lazy_type_id(cache, res, "TYPE_LIN_SOFT");
    obj.set_i32("type", id);
    obj.set_i8("axisIndex", axis_index);
    obj.set_f32("tau", tau);
    obj.set_f32("damping", damping);
}

/// VA 00936c80: TYPE_LIN_FRICTION。type / isEnabled / frictionAxis / maxFrictionForce。
pub fn init_lin_friction(
    obj: &mut ReflObj,
    cache: &mut i32,
    res: Resolve,
    enabled: i8,
    axis: i8,
    max_force: f32,
) {
    let id = lazy_type_id(cache, res, "TYPE_LIN_FRICTION");
    obj.set_i32("type", id);
    obj.set_i8("isEnabled", enabled);
    obj.set_i8("frictionAxis", axis);
    obj.set_f32("maxFrictionForce", max_force);
}

/// VA 00936e40: TYPE_2D_ANG。type / freeRotationAxis。
pub fn init_2d_ang(obj: &mut ReflObj, cache: &mut i32, res: Resolve, value: i8) {
    let id = lazy_type_id(cache, res, "TYPE_2D_ANG");
    obj.set_i32("type", id);
    obj.set_i8("freeRotationAxis", value);
}

/// VA 00936f40: TYPE_ANG_LIMIT。
/// type / isEnabled / limitAxis / minAngle / maxAngle / angularLimitsTauFactor。
pub fn init_ang_limit(
    obj: &mut ReflObj,
    cache: &mut i32,
    res: Resolve,
    enabled: i8,
    axis: i8,
    min_angle: f32,
    max_angle: f32,
    tau: f32,
) {
    let id = lazy_type_id(cache, res, "TYPE_ANG_LIMIT");
    obj.set_i32("type", id);
    obj.set_i8("isEnabled", enabled);
    obj.set_i8("limitAxis", axis);
    obj.set_f32("minAngle", min_angle);
    obj.set_f32("maxAngle", max_angle);
    obj.set_f32("angularLimitsTauFactor", tau);
}

/// VA 00937270: TYPE_ANG_FRICTION。
/// type / isEnabled / firstFrictionAxis / numFrictionAxes / maxFrictionTorque。
pub fn init_ang_friction(
    obj: &mut ReflObj,
    cache: &mut i32,
    res: Resolve,
    is_enabled: i8,
    first_axis: i8,
    num_axes: i8,
    max_torque: f32,
) {
    let id = lazy_type_id(cache, res, "TYPE_ANG_FRICTION");
    obj.set_i32("type", id);
    obj.set_i8("isEnabled", is_enabled);
    obj.set_i8("firstFrictionAxis", first_axis);
    obj.set_i8("numFrictionAxes", num_axes);
    obj.set_f32("maxFrictionTorque", max_torque);
}

/// VA 00936890: TYPE_SET_LOCAL_TRANSLATIONS。type / translationA / translationB。
pub fn init_set_local_translations(
    obj: &mut ReflObj,
    cache: &mut i32,
    res: Resolve,
    a: [f32; 4],
    b: [f32; 4],
) {
    let id = lazy_type_id(cache, res, "TYPE_SET_LOCAL_TRANSLATIONS");
    obj.set_i32("type", id);
    obj.set_v4("translationA", a);
    obj.set_v4("translationB", b);
}

/// VA 00936940: TYPE_SET_LOCAL_ROTATIONS。type / rotationA / rotationB。
pub fn init_set_local_rotations(
    obj: &mut ReflObj,
    cache: &mut i32,
    res: Resolve,
    a: [f32; 12],
    b: [f32; 12],
) {
    let id = lazy_type_id(cache, res, "TYPE_SET_LOCAL_ROTATIONS");
    obj.set_i32("type", id);
    obj.set_m12("rotationA", a);
    obj.set_m12("rotationB", b);
}

/// VA 009367e0: TYPE_SET_LOCAL_TRANSFORMS。type / transformA / transformB。
pub fn init_set_local_transforms(
    obj: &mut ReflObj,
    cache: &mut i32,
    res: Resolve,
    a: [f32; 16],
    b: [f32; 16],
) {
    let id = lazy_type_id(cache, res, "TYPE_SET_LOCAL_TRANSFORMS");
    obj.set_i32("type", id);
    obj.set_m16("transformA", a);
    obj.set_m16("transformB", b);
}

/// VA 00936d30: TYPE_LIN_MOTOR。
/// type / isEnabled / motorAxis / initializedOffset / previousTargetPositionOffset /
/// targetPosition / motor。
pub fn init_lin_motor(
    obj: &mut ReflObj,
    cache: &mut i32,
    res: Resolve,
    enabled: bool,
    axis: i8,
    init_offset: i16,
    prev_offset: i16,
    target: f32,
    motor: i64,
) {
    let id = lazy_type_id(cache, res, "TYPE_LIN_MOTOR");
    obj.set_i32("type", id);
    obj.set_i8("isEnabled", enabled as i8);
    obj.set_i8("motorAxis", axis);
    obj.set_i32("initializedOffset", init_offset as i32);
    obj.set_i32("previousTargetPositionOffset", prev_offset as i32);
    obj.set_f32("targetPosition", target);
    obj.set_ptr("motor", motor);
}

/// VA 00937030: TYPE_TWIST_LIMIT。
/// type / isEnabled / twistAxis / refAxis / minAngle / maxAngle / angularLimitsTauFactor。
pub fn init_twist_limit(
    obj: &mut ReflObj,
    cache: &mut i32,
    res: Resolve,
    enabled: i8,
    twist_axis: i8,
    ref_axis: i8,
    min_angle: f32,
    max_angle: f32,
    tau: f32,
) {
    let id = lazy_type_id(cache, res, "TYPE_TWIST_LIMIT");
    obj.set_i32("type", id);
    obj.set_i8("isEnabled", enabled);
    obj.set_i8("twistAxis", twist_axis);
    obj.set_i8("refAxis", ref_axis);
    obj.set_f32("minAngle", min_angle);
    obj.set_f32("maxAngle", max_angle);
    obj.set_f32("angularLimitsTauFactor", tau);
}

/// VA 00937340: TYPE_ANG_MOTOR。
/// type / isEnabled / motorAxis / initializedOffset / previousTargetAngleOffset /
/// correspondingAngLimitSolverResultOffset / targetAngle / motor。
#[allow(clippy::too_many_arguments)]
pub fn init_ang_motor(
    obj: &mut ReflObj,
    cache: &mut i32,
    res: Resolve,
    enabled: bool,
    axis: i8,
    init_offset: i16,
    prev_offset: i16,
    limit_offset: i16,
    target: f32,
    motor: i64,
) {
    let id = lazy_type_id(cache, res, "TYPE_ANG_MOTOR");
    obj.set_i32("type", id);
    obj.set_i8("isEnabled", enabled as i8);
    obj.set_i8("motorAxis", axis);
    obj.set_i32("initializedOffset", init_offset as i32);
    obj.set_i32("previousTargetAngleOffset", prev_offset as i32);
    obj.set_i32("correspondingAngLimitSolverResultOffset", limit_offset as i32);
    obj.set_f32("targetAngle", target);
    obj.set_ptr("motor", motor);
}

/// VA 00937470: TYPE_RAGDOLL_MOTOR。
/// type / isEnabled / initializedOffset / previousTargetAnglesOffset / targetFrameAinB /
/// motors[0..3]。
pub fn init_ragdoll_motor(
    obj: &mut ReflObj,
    cache: &mut i32,
    res: Resolve,
    enabled: bool,
    init_offset: i16,
    prev_offset: i16,
    frame: [f32; 12],
    motors: [i32; 3],
) {
    let id = lazy_type_id(cache, res, "TYPE_RAGDOLL_MOTOR");
    obj.set_i32("type", id);
    obj.set_i8("isEnabled", enabled as i8);
    obj.set_i32("initializedOffset", init_offset as i32);
    obj.set_i32("previousTargetAnglesOffset", prev_offset as i32);
    obj.set_m12("targetFrameAinB", frame);
    obj.set_i32s("motors", motors.to_vec());
}

/// VA 009375b0: TYPE_PULLEY。
/// type / fixedPivotAinWorld / fixedPivotBinWorld / ropeLength / leverageOnBodyB。
pub fn init_pulley(
    obj: &mut ReflObj,
    cache: &mut i32,
    res: Resolve,
    pivot_a: [f32; 4],
    pivot_b: [f32; 4],
    rope_length: f32,
    leverage: f32,
) {
    let id = lazy_type_id(cache, res, "TYPE_PULLEY");
    obj.set_i32("type", id);
    obj.set_v4("fixedPivotAinWorld", pivot_a);
    obj.set_v4("fixedPivotBinWorld", pivot_b);
    obj.set_f32("ropeLength", rope_length);
    obj.set_f32("leverageOnBodyB", leverage);
}

/// VA 00937140: TYPE_CONE_LIMIT。対象は配列オブジェクト自身。
/// type / isEnabled / twistAxisInA / refAxisInB / angleMeasurementMode /
/// minAngle / maxAngle / angularLimitsTauFactor。
#[allow(clippy::too_many_arguments)]
pub fn init_cone_limit(
    obj: &mut ReflObj,
    cache: &mut i32,
    res: Resolve,
    is_enabled: bool,
    twist_axis_in_a: bool,
    ref_axis_in_b: bool,
    angle_mode: bool,
    min_angle: f32,
    max_angle: f32,
    tau: f32,
) {
    let id = lazy_type_id(cache, res, "TYPE_CONE_LIMIT");
    obj.set_i32("type", id);
    obj.set_i8("isEnabled", is_enabled as i8);
    obj.set_i8("twistAxisInA", twist_axis_in_a as i8);
    obj.set_i8("refAxisInB", ref_axis_in_b as i8);
    obj.set_i8("angleMeasurementMode", angle_mode as i8);
    obj.set_f32("minAngle", min_angle);
    obj.set_f32("maxAngle", max_angle);
    obj.set_f32("angularLimitsTauFactor", tau);
}

/// VA 00936ab0: TYPE_LIN。静的 short ID を遅延解決し type(i16) と axisIndex を書く。
/// 元実装の ID は i16 スロットに格納される。
pub fn init_lin_type(obj: &mut ReflObj, cache: &mut i16, resolve: &mut dyn FnMut(&str) -> i16, flag: i8) {
    if *cache == -1 {
        *cache = resolve("TYPE_LIN");
    }
    obj.set_i32("type", *cache as i32);
    obj.set_i8("axisIndex", flag);
}

/// VA 00936eb0: 型名・メンバー名がアドレス束縛定数（未特定文字列）のため、
/// 名前自体をシーム引数で受ける形にした割当関数。
/// type / 第一メンバー / 第二メンバー の順に書く。
pub fn assign_two_chars(
    obj: &mut ReflObj,
    cache: &mut i32,
    type_name: &str,
    member1: &str,
    member2: &str,
    res: Resolve,
    first: i8,
    second: i8,
) {
    let id = lazy_type_id(cache, res, type_name);
    obj.set_i32("type", id);
    obj.set_i8(member1, first);
    obj.set_i8(member2, second);
}

/// VA 00936750: TYPE_BRIDGE。type と constraintData を書き、対象へ Set を呼ぶ。
/// 対象への Set(value, constraintData参照) はシームとして分離した。
pub fn init_bridge(
    obj: &mut ReflObj,
    cache: &mut i32,
    res: Resolve,
    value: i32,
    target_set: &mut dyn FnMut(i32, i32),
) {
    let id = lazy_type_id(cache, res, "TYPE_BRIDGE");
    obj.set_i32("type", id);
    obj.set_i32("constraintData", value);
    target_set(value, obj.get_i32("constraintData"));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn resolver() -> impl FnMut(&str) -> i32 {
        |name: &str| name.len() as i32 + 100
    }

    #[test]
    fn lin_limit_writes_in_trace_order() {
        let mut o = ReflObj::new();
        let mut cache = -1;
        let mut res = resolver();
        init_lin_limit(&mut o, &mut cache, &mut res, 2, -1.5, 3.5);
        assert_eq!(o.get_i32("type"), "TYPE_LIN_LIMIT".len() as i32 + 100);
        assert_eq!(o.get_i8("axisIndex"), 2);
        assert_eq!(o.get_f32("min"), -1.5);
        assert_eq!(o.get_f32("max"), 3.5);
    }

    #[test]
    fn ball_socket_writes_type_only() {
        let mut o = ReflObj::new();
        let mut cache = -1;
        let mut res = resolver();
        init_ball_socket(&mut o, &mut cache, &mut res);
        assert_eq!(o.fields.len(), 1);
        assert_eq!(o.get_i32("type"), "TYPE_BALL_SOCKET".len() as i32 + 100);
    }

    #[test]
    fn lin_motor_slots() {
        let mut o = ReflObj::new();
        let mut cache = -1;
        let mut res = resolver();
        init_lin_motor(&mut o, &mut cache, &mut res, true, 1, 0x40, 0x44, 2.25, 99);
        assert_eq!(o.get_i8("isEnabled"), 1);
        assert_eq!(o.get_i8("motorAxis"), 1);
        assert_eq!(o.get_i32("initializedOffset"), 0x40);
        assert_eq!(o.get_i32("previousTargetPositionOffset"), 0x44);
        assert_eq!(o.get_f32("targetPosition"), 2.25);
        assert_eq!(o.get_ptr("motor"), 99);
    }

    #[test]
    fn pulley_and_ragdoll() {
        let mut o = ReflObj::new();
        let mut cache = -1;
        let mut res = resolver();
        init_pulley(&mut o, &mut cache, &mut res, [1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], 4.5, 0.5);
        assert_eq!(o.get_f32("ropeLength"), 4.5);
        assert_eq!(o.get_v4("fixedPivotBinWorld"), [0.0, 1.0, 0.0, 0.0]);
        let mut p = ReflObj::new();
        let mut c2 = -1;
        let mut res2 = resolver();
        init_ragdoll_motor(&mut p, &mut c2, &mut res2, false, 1, 2, [0.0; 12], [7, 8, 9]);
        assert_eq!(p.get_i32s("motors"), vec![7, 8, 9]);
        assert_eq!(p.get_i8("isEnabled"), 0);
    }

    #[test]
    fn bridge_calls_target_set_after_writes() {
        let mut o = ReflObj::new();
        let mut cache = -1;
        let mut res = resolver();
        let mut seen = Vec::new();
        init_bridge(&mut o, &mut cache, &mut res, 55, &mut |v, d| seen.push((v, d)));
        assert_eq!(seen, vec![(55, 55)]);
        assert_eq!(o.get_i32("constraintData"), 55);
    }
}
