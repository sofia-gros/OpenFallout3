//! ソルバのステップ駆動、動力チェーン情報の組み立て、形状折り畳みの下書き。

/// ソルバ情報のモデル。
#[derive(Debug, Clone, Copy)]
pub struct SolverInfo {
    /// 積分速度係数の第 0 成分。
    pub inv_integrate_velocity_factor0: f32,
    /// ステップ数の逆数。
    pub inv_num_steps: f32,
    /// 総ステップ数。
    pub num_steps: i32,
    /// サブステップ当たりの大域加速度（重力）。
    pub global_acceleration: [f32; 4],
}

/// 速度積分ステップ。最終ステップ判定（current >= num_steps - 1）で
/// 終了フラグを立て、和係数 = inv_num_steps * 係数0 を全成分に広げて
/// 積分シームを呼び、常に 1 を返す。
pub fn integrate_velocity_step(
    info: &SolverInfo,
    current_step: i32,
    out_finished: &mut bool,
    events: &mut Vec<String>,
) -> i32 {
    let sum_factor = info.inv_num_steps * info.inv_integrate_velocity_factor0;
    let mut is_last = false;
    *out_finished = false;
    if current_step >= info.num_steps - 1 {
        is_last = true;
        *out_finished = true;
    }
    events.push(format!("integrate:gravity_last={is_last}:factor={sum_factor}"));
    1
}

/// ステップ用一時構造の初期化（積分位置係数 0、現在ステップ 0）と駆動シーム。
pub fn step_jacobian_initial(events: &mut Vec<String>) -> (f32, i32) {
    events.push("step_jacobian".into());
    (0.0, 0)
}

/// フライングカラーズ付きステップ。ソルバが無ければ生成シームを呼び、
/// 得られなければ 0。積分位置係数はマイクロステップが 0 のとき 1.0、
/// それ以外 0.0。駆動後は 1 を返す。
pub fn step_jacobian_flying(
    solver_exists: bool,
    create_solver: &mut dyn FnMut() -> bool,
    current_step: i32,
    current_micro_step: i32,
    events: &mut Vec<String>,
) -> i32 {
    let mut exists = solver_exists;
    if !exists {
        exists = create_solver();
        if !exists {
            return 0;
        }
    }
    let integrate_positions = if current_micro_step != 0 { 0.0 } else { 1.0 };
    events.push(format!("step_jacobian:step={current_step}:integrate={integrate_positions}"));
    1
}

/// 動力チェーン情報のモデル。
#[derive(Debug, Clone, PartialEq)]
pub struct PoweredChainInfo {
    /// 制約数。
    pub num_constraints: i32,
    /// タウ。
    pub tau: f32,
    /// 減衰。
    pub damping: f32,
    /// 線形ヤコビアンへのトークン。
    pub j_token: u64,
    /// 角度ヤコビアンへのトークン。
    pub j_ang_token: u64,
    /// アキュムレータオフセットへのトークン。
    pub va_token: u64,
    /// アキュムレータ基底トークン。
    pub accums_base: u64,
    /// 行列バッファへのトークン。
    pub triples_token: u64,
    /// モータ状態へのトークン。
    pub motors_token: u64,
    /// 一時バッファへのトークン。
    pub g_temp_token: u64,
    /// 速度バッファへのトークン。
    pub velocities_token: u64,
}

/// チェーン情報の組み立てと角度 RHS の加算、モータ状態に応じた速度処理、
/// 有効化/無効化スキャンのループ、逆順のインパルス適用までを
/// イベントシームで表す（部分着地: 行列計算本体はシーム）。
#[allow(clippy::too_many_arguments)]
pub fn build_powered_chain_info(
    num_constraints: i32,
    tau: f32,
    damping: f32,
    tokens: [u64; 8],
    accums_base: u64,
    angular_rhs: &mut [f32],
    motor_velocities: &[f32],
    motor_states: &[i32],
    integrate_positions: f32,
    velocities_ang: &mut [f32],
    events: &mut Vec<String>,
) -> PoweredChainInfo {
    let info = PoweredChainInfo {
        num_constraints,
        tau,
        damping,
        j_token: tokens[0],
        j_ang_token: tokens[1],
        va_token: tokens[2],
        accums_base,
        triples_token: tokens[3],
        motors_token: tokens[4],
        g_temp_token: tokens[5],
        velocities_token: tokens[6],
    };
    // 角度 RHS: 制約 × 3 方向に motor_velocity * 積分位置係数を加算する。
    for c in 0..num_constraints as usize {
        for d in 0..3 {
            let idx = c * 3 + d;
            angular_rhs[idx] += motor_velocities[idx] * integrate_positions;
        }
    }
    events.push("calculate_velocities".into());
    // モータ状態: 0 = 無効（角度速度を 0 に）、1 = 正常（何もしない）、
    // それ以外は明示インパルスで上書きするシームを呼ぶ。
    for c in 0..num_constraints as usize {
        for d in 0..3 {
            let idx = c * 3 + d;
            match motor_states[idx] {
                0 => velocities_ang[idx] = 0.0,
                1 => {}
                _ => events.push(format!("overwrite_velocity:{c}:{d}")),
            }
        }
    }
    events.push("scan_enable_loop".into());
    events.push("scan_disable_loop".into());
    events.push("apply_impulses_reverse".into());
    let _ = tokens[7];
    info
}

/// 形状種別。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShapeKind {
    /// 変換形状。
    Transform,
    /// 凸変換形状。
    ConvexTransform,
    /// 凸平行移動形状。
    ConvexTranslate,
    /// 球。
    Sphere,
    /// リスト。
    List,
    /// その他。
    Other,
}

/// 共有形状の振る舞い。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SharedBehaviour {
    /// 常に折り畳む。
    Always,
    /// 決して折り畳まない。
    Never,
    /// 参照数が閾値未満なら折り畳む。
    IfLessThanThreshold,
}

/// 変換形状の折り畳み判定（前半部）。変換の抽出、球に対する回転の単位化、
/// 変換が単位変換に近ければ子形状への置換、共有振る舞いによる変更可否の決定
/// までを着地し、リスト形状以降の伝播はシームとする（部分着地）。
#[allow(clippy::too_many_arguments)]
pub fn collapse_transform_shape_precheck(
    kind: ShapeKind,
    child_kind: ShapeKind,
    transform_is_identity_approx: bool,
    behaviour: SharedBehaviour,
    child_ref_count: u32,
    threshold: u32,
    removed_counter: &mut u32,
    events: &mut Vec<String>,
) -> Option<bool> {
    // 対応する種別でなければこの経路の対象外（呼び出し側前提）。
    match kind {
        ShapeKind::Transform | ShapeKind::ConvexTransform => {
            events.push("extract_transform_and_child".into())
        }
        ShapeKind::ConvexTranslate => events.push("identity_with_translation".into()),
        _ => {}
    }
    if child_kind == ShapeKind::Sphere {
        events.push("reset_rotation_to_identity".into());
    }
    if transform_is_identity_approx {
        *removed_counter += 1;
        events.push("add_reference_child".into());
        events.push("set_replacement".into());
        return Some(true);
    }
    let allow = match behaviour {
        SharedBehaviour::Always => true,
        SharedBehaviour::Never => false,
        SharedBehaviour::IfLessThanThreshold => child_ref_count < threshold,
    };
    events.push(format!("allow_changes:{allow}"));
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info() -> SolverInfo {
        SolverInfo {
            inv_integrate_velocity_factor0: 0.5,
            inv_num_steps: 0.25,
            num_steps: 4,
            global_acceleration: [0.0, 0.0, -9.8, 0.0],
        }
    }

    #[test]
    fn integrate_last_step_flag() {
        let mut ev = Vec::new();
        let mut fin = true;
        assert_eq!(integrate_velocity_step(&info(), 2, &mut fin, &mut ev), 1);
        assert!(!fin);
        assert_eq!(integrate_velocity_step(&info(), 3, &mut fin, &mut ev), 1);
        assert!(fin);
    }

    #[test]
    fn flying_solver_creation_gate() {
        let mut ev = Vec::new();
        assert_eq!(step_jacobian_flying(false, &mut || false, 0, 0, &mut ev), 0);
        assert_eq!(step_jacobian_flying(false, &mut || true, 1, 0, &mut ev), 1);
        assert!(ev.iter().any(|e| e.contains("integrate=1")));
        let mut ev2 = Vec::new();
        assert_eq!(step_jacobian_flying(true, &mut || false, 1, 2, &mut ev2), 1);
        assert!(ev2.iter().any(|e| e.contains("integrate=0")));
    }

    #[test]
    fn powered_chain_rhs_and_motor_states() {
        let mut rhs = [0.0f32; 6];
        let mut vang = [1.0f32; 6];
        let mut ev = Vec::new();
        let info = build_powered_chain_info(
            2, 0.5, 0.25, [1, 2, 3, 4, 5, 6, 7, 8], 99,
            &mut rhs, &[2.0; 6], &[0, 1, 2, 1, 0, 2], 0.5, &mut vang, &mut ev,
        );
        assert_eq!(info.num_constraints, 2);
        assert_eq!(rhs, [1.0; 6]);
        assert_eq!(vang[0], 0.0);
        assert_eq!(vang[1], 1.0);
        assert!(ev.contains(&"overwrite_velocity:0:2".to_string()));
    }

    #[test]
    fn collapse_identity_replaces() {
        let mut ev = Vec::new();
        let mut removed = 0;
        let r = collapse_transform_shape_precheck(
            ShapeKind::Transform, ShapeKind::Sphere, true,
            SharedBehaviour::Never, 0, 0, &mut removed, &mut ev,
        );
        assert_eq!(r, Some(true));
        assert_eq!(removed, 1);
        let r2 = collapse_transform_shape_precheck(
            ShapeKind::Transform, ShapeKind::Other, false,
            SharedBehaviour::IfLessThanThreshold, 2, 3, &mut removed, &mut ev,
        );
        assert_eq!(r2, None);
        assert!(ev.contains(&"allow_changes:true".to_string()));
    }
}
