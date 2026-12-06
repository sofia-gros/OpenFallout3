//! 効果コントローラ出力の計算、ポーズ適用モード分岐、ブレンド適用、
//! 対象保持、テレポート判定の下書き。角度換算定数と閾値はトレース由来。

/// 度からラジアンへの係数（トレースの定数）。
pub const DEG_TO_RAD: f32 = 0.01745329238474369;
/// 単位換算係数のシーム値の置き場（トレースでは大域定数を参照する）。
pub type SeamF32 = f32;

/// 効果出力。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct EffectOutput {
    /// 光ベクトル (x, y, z)。
    pub light_vector: [f32; 3],
    /// 変位 (x, y, z, w)。
    pub displacement: [f32; 4],
    /// 角度 Z。
    pub angle_z: f32,
    /// 原点 Z。
    pub origin_z: f32,
    /// 原点 X。
    pub origin_x: f32,
    /// 原点 Y。
    pub origin_y: f32,
    /// 角度 X。
    pub angle_x: f32,
    /// 角度 Y。
    pub angle_y: f32,
}

/// 効果出力の計算に必要な入力（シームで解決済みの値群）。
#[derive(Debug, Clone, Copy)]
pub struct EffectInput {
    /// ルート・中間・末端の各オブジェクトが揃っているか。
    pub chain_ok: bool,
    /// プロパティ群が揃っているか。
    pub props_ok: bool,
    /// 基底ソースの最終角度。
    pub base_final_angle: f32,
    /// 基底ソースの原点角度。
    pub base_origin_angle: f32,
    /// 角度スケール定数（シーム）。
    pub angle_scale: f32,
    /// 角度差から引かれる大域定数（シーム）。
    pub angle_global_sub: f32,
    /// 初期方向。
    pub initial_direction: [f32; 3],
    /// 最終ソースがあるか。無い場合は特殊ソースを使う。
    pub has_final: bool,
    /// 特殊ソースが得られたか（最終ソースが無い場合に必要）。
    pub has_special: bool,
    /// 最終方向。
    pub final_direction: [f32; 3],
    /// 特殊ソースの初期方向。
    pub special_initial_direction: [f32; 3],
    /// 末端オブジェクトの変位。
    pub end_displacement: [f32; 4],
    /// 大域加算値（シーム）。
    pub global_add: f32,
    /// 大域値（角度 Z の符号反転元、シーム）。
    pub global_angle_z_source: f32,
    /// 中間オブジェクトの原点 x と末端 x。
    pub mid_origin_x: f32,
    /// 中間オブジェクトの末端 x。
    pub mid_end_x: f32,
    /// 末端オブジェクトの原点 x。
    pub end_origin_x: f32,
}

fn normalize3(v: [f32; 3]) -> [f32; 3] {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if len == 0.0 {
        return v;
    }
    [v[0] / len, v[1] / len, v[2] / len]
}

/// 効果出力を計算する。欠けた要素があれば偽を返して何も書かない。
/// 角度は (90 - 最終角度 * スケール - 大域) を度→ラジアン→cos とする等、
/// トレースの計算順序をそのまま写す。
pub fn compute_effect_output(input: &EffectInput, out: &mut EffectOutput) -> bool {
    if !input.chain_ok || !input.props_ok {
        return false;
    }
    let mut diff = 90.0 - input.base_final_angle * input.angle_scale - input.angle_global_sub;
    diff *= DEG_TO_RAD;
    let angle_x = -diff.cos();
    let mut d2 = input.base_origin_angle * input.angle_scale + 90.0 - 20.0;
    d2 *= DEG_TO_RAD;
    let angle_y = d2.cos();
    let k_final = if input.has_final {
        input.final_direction
    } else {
        if !input.has_special {
            return false;
        }
        input.special_initial_direction
    };
    let mut displacement = input.end_displacement;
    let final_x = k_final[0] + input.global_add;
    out.light_vector = normalize3(input.initial_direction);
    let disp_len = (displacement[0] * displacement[0]
        + displacement[1] * displacement[1]
        + displacement[2] * displacement[2])
        .sqrt();
    if disp_len < 0.5 {
        displacement = [0.0; 4];
    }
    out.displacement = displacement;
    out.angle_z = -input.global_angle_z_source;
    out.origin_z = (input.mid_origin_x - input.mid_end_x) + 2.0 * input.end_origin_x + final_x;
    out.origin_x = input.end_origin_x;
    out.origin_y = out.origin_z - 2.0 * final_x;
    out.angle_x = angle_x;
    out.angle_y = angle_y;
    true
}

/// ポーズ適用のモード分岐。中核の分岐と復元順序を着地し、
/// 実処理はイベントシームとする（部分着地）。
#[derive(Debug, Clone, Copy)]
pub struct PoseController {
    /// 現在モード。
    pub mode: i32,
    /// 強制モードフラグ。
    pub force_mode: bool,
    /// 初期化が必要か。
    pub needs_init: bool,
    /// アクティブか。
    pub active: bool,
    /// 物理ステップ量（シーム値）。
    pub step_amount: f32,
}

/// ポーズを適用する。強制モード時はモードを 1 にしてから処理し、最後に復元する。
pub fn apply_pose_controller(
    ctl: &mut PoseController,
    has_input: bool,
    bone_speeds_over_limit: bool,
    events: &mut Vec<String>,
) {
    let old_mode = ctl.mode;
    if ctl.force_mode {
        ctl.mode = 1;
    }
    if ctl.needs_init {
        events.push("init_skeleton".into());
        ctl.needs_init = false;
    }
    if !has_input {
        events.push("build_pose_from_skeleton".into());
        events.push("blend_pose".into());
        if ctl.mode != 1 {
            events.push("compose_output".into());
        }
    } else {
        events.push("copy_input".into());
    }
    match ctl.mode {
        3 => {
            events.push("finalize_a".into());
            events.push("finalize_b".into());
            ctl.mode = 0;
        }
        2 => {
            if ctl.active {
                events.push("processor_stop".into());
                ctl.active = false;
            }
            if ctl.step_amount > 0.0 {
                events.push("processor_step".into());
                if bone_speeds_over_limit {
                    events.push("skeleton_update".into());
                    ctl.active = true;
                }
            }
        }
        1 => events.push("apply_pose".into()),
        _ => {}
    }
    if ctl.force_mode {
        ctl.mode = old_mode;
        ctl.force_mode = false;
    }
}

/// ブレンドモードの選択結果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlendChoice {
    /// モード（0, 1, 2）。
    pub mode: i32,
    /// 希望モーション。
    pub desired_motion: i32,
}

/// 継承ゲインと速度ゲインからブレンドモードを選ぶ。
/// 継承 0: 状態 1 なら早期終了を表すため mode=-1 を返す。速度 0 か強制で 1、それ以外 0。
/// 継承 1: 状態 2 なら 1、それ以外 2。希望モーションは 6。
/// その他: 状態 2 なら 1、それ以外 0。
pub fn choose_blend_mode(heir_gain: f32, vel_gain: f32, forced: bool, state: i32) -> BlendChoice {
    if heir_gain == 0.0 {
        if state == 1 {
            return BlendChoice { mode: -1, desired_motion: 1 };
        }
        BlendChoice { mode: if vel_gain == 0.0 || forced { 1 } else { 0 }, desired_motion: 1 }
    } else if heir_gain == 1.0 {
        BlendChoice { mode: if state == 2 { 1 } else { 2 }, desired_motion: 6 }
    } else {
        BlendChoice { mode: if state == 2 { 1 } else { 0 }, desired_motion: 1 }
    }
}

/// 位置の線形ブレンド。x と w は f32 演算、y と z は f64 経由の積を f32 へ戻す
/// （トレースの精度差を再現する）。
pub fn blend_position(current: [f32; 4], target: [f32; 4], blend: f32) -> [f32; 4] {
    let inv = 1.0 - blend;
    [
        inv * current[0] + blend * target[0],
        (current[1] as f64 * inv as f64 + blend as f64 * target[1] as f64) as f32,
        (current[2] as f64 * inv as f64 + blend as f64 * target[2] as f64) as f32,
        inv * current[3] + blend * target[3],
    ]
}

/// 対象保持: ソースがあれば保持オブジェクトを作って設定シームへ渡し、
/// 参照カウントが残れば 1 減らして 0 で解放シームを呼ぶ。
/// その後ソース使用シーム、対象チェーンが揃えばフラグの下位 5 ビットを取り込む。
pub fn hold_target(
    has_source: bool,
    refcount_after_create: i32,
    chain_flags: Option<u32>,
    events: &mut Vec<String>,
    held_flags: &mut u32,
) {
    if !has_source {
        return;
    }
    events.push("create_held".into());
    events.push("set_held".into());
    if refcount_after_create != 0 {
        let mut rc = refcount_after_create;
        rc -= 1;
        if rc == 0 {
            events.push("release_held".into());
        }
    }
    events.push("use_source".into());
    if let Some(f) = chain_flags {
        *held_flags = f & 0x1f;
    }
}

/// テレポート判定の結果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TeleportDecision {
    /// 本体が無いため何もしない。
    NoBody,
    /// 変化が小さく、速度だけゼロ化して戻る。
    ZeroVelocityOnly,
    /// 時間ステップが 0 で戻る。
    ZeroTimestep,
    /// 速度が上限を超えテレポートする。
    Teleport,
    /// 通常の速度設定経路。
    SetVelocity,
}

/// 位置・回転の差分から処理を選ぶ。位置差の二乗長が 0.001^2 超、または
/// 四元数ドット積の 1 からの乖離が 1e-6 超なら移動ありとみなす。
pub fn decide_teleport(
    has_body: bool,
    pos_diff_len_sq: f32,
    quat_dot: f32,
    linear_is_zero: bool,
    angular_is_zero: bool,
    timestep: f32,
    velocity_len_sq: f32,
    max_velocity: f32,
    events: &mut Vec<String>,
) -> TeleportDecision {
    if !has_body {
        return TeleportDecision::NoBody;
    }
    let moved = pos_diff_len_sq > 0.001 * 0.001 || (quat_dot - 1.0).abs() > 1e-6;
    if !moved {
        if !linear_is_zero {
            events.push("zero_linear".into());
        }
        if !angular_is_zero {
            events.push("zero_angular".into());
        }
        return TeleportDecision::ZeroVelocityOnly;
    }
    if timestep == 0.0 {
        return TeleportDecision::ZeroTimestep;
    }
    if velocity_len_sq > max_velocity * max_velocity {
        events.push("teleport".into());
        return TeleportDecision::Teleport;
    }
    TeleportDecision::SetVelocity
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base_input() -> EffectInput {
        EffectInput {
            chain_ok: true,
            props_ok: true,
            base_final_angle: 0.0,
            base_origin_angle: 0.0,
            angle_scale: 1.0,
            angle_global_sub: 0.0,
            initial_direction: [0.0, 3.0, 0.0],
            has_final: true,
            has_special: false,
            final_direction: [1.0, 0.0, 0.0],
            special_initial_direction: [0.0; 3],
            end_displacement: [0.1, 0.0, 0.0, 0.0],
            global_add: 0.5,
            global_angle_z_source: 2.0,
            mid_origin_x: 10.0,
            mid_end_x: 4.0,
            end_origin_x: 3.0,
        }
    }

    #[test]
    fn effect_output_math() {
        let mut out = EffectOutput::default();
        assert!(compute_effect_output(&base_input(), &mut out));
        // 光ベクトルは正規化される。
        assert_eq!(out.light_vector, [0.0, 1.0, 0.0]);
        // 変位長 0.1 < 0.5 なのでゼロ化。
        assert_eq!(out.displacement, [0.0; 4]);
        assert_eq!(out.angle_z, -2.0);
        // origin_z = (10-4) + 2*3 + (1+0.5) = 13.5
        assert_eq!(out.origin_z, 13.5);
        assert_eq!(out.origin_x, 3.0);
        assert_eq!(out.origin_y, 13.5 - 3.0);
        // angle_x = -cos(90deg) ≒ 0
        assert!(out.angle_x.abs() < 1e-6);
    }

    #[test]
    fn effect_output_requires_special_when_no_final() {
        let mut input = base_input();
        input.has_final = false;
        input.has_special = false;
        let mut out = EffectOutput::default();
        assert!(!compute_effect_output(&input, &mut out));
    }

    #[test]
    fn blend_mode_table() {
        assert_eq!(choose_blend_mode(0.0, 1.0, false, 1).mode, -1);
        assert_eq!(choose_blend_mode(0.0, 0.0, false, 0).mode, 1);
        assert_eq!(choose_blend_mode(0.0, 1.0, false, 0).mode, 0);
        assert_eq!(choose_blend_mode(1.0, 0.0, false, 2).mode, 1);
        assert_eq!(choose_blend_mode(1.0, 0.0, false, 0).desired_motion, 6);
        assert_eq!(choose_blend_mode(0.5, 0.0, false, 2).mode, 1);
    }

    #[test]
    fn blend_position_endpoints() {
        assert_eq!(blend_position([1.0, 2.0, 3.0, 4.0], [5.0, 6.0, 7.0, 8.0], 0.0), [1.0, 2.0, 3.0, 4.0]);
        assert_eq!(blend_position([1.0, 2.0, 3.0, 4.0], [5.0, 6.0, 7.0, 8.0], 1.0), [5.0, 6.0, 7.0, 8.0]);
    }

    #[test]
    fn teleport_decisions() {
        let mut ev = Vec::new();
        assert_eq!(decide_teleport(false, 1.0, 1.0, true, true, 1.0, 0.0, 1.0, &mut ev), TeleportDecision::NoBody);
        assert_eq!(decide_teleport(true, 0.0, 1.0, false, true, 1.0, 0.0, 1.0, &mut ev), TeleportDecision::ZeroVelocityOnly);
        assert_eq!(decide_teleport(true, 1.0, 1.0, true, true, 0.0, 0.0, 1.0, &mut ev), TeleportDecision::ZeroTimestep);
        assert_eq!(decide_teleport(true, 1.0, 1.0, true, true, 0.5, 25.0, 4.0, &mut ev), TeleportDecision::Teleport);
        assert_eq!(decide_teleport(true, 1.0, 1.0, true, true, 0.5, 1.0, 4.0, &mut ev), TeleportDecision::SetVelocity);
    }
}
