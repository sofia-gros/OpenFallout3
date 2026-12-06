//! 汎用ステージング領域その 4 の下書き（速度の再帰適用）。
//!
//! 未モデル化の呼び出し先は名前つきシーム（クロージャ引数）として
//! 明示し、呼び出し順序は原典の計算トレースどおりに保つ。

/// 3 成分ベクトル。
pub type Vec3 = [f32; 3];
/// 4 成分ベクトル。
pub type Vec4 = [f32; 4];

/// 速度適用の対象ノード。
#[derive(Debug)]
pub struct VelocityNode {
    /// トークン。
    pub token: usize,
    /// 子ノード。
    pub children: Vec<VelocityNode>,
}

/// 衝突情報のモデル。
#[derive(Debug, Clone, Copy)]
pub struct CollisionInfo {
    /// 剛体フィルタ（無い場合は None）。
    pub rigid_filter: Option<u32>,
    /// 開始値。
    pub begin_value: f32,
    /// 終了値。
    pub end_value: f32,
}

/// コントローラのモデル。
#[derive(Debug, Clone)]
pub struct ControllerState {
    /// モード。
    pub mode: u32,
    /// キーの実効件数。
    pub keys_effective: usize,
    /// キー列（値・接線・時刻）。
    pub keys: Vec<(f32, f32, f32)>,
    /// フラグ。
    pub flags: u32,
    /// 開始時刻。
    pub start_time: f32,
    /// 停止時刻。
    pub stop_time: f32,
    /// 位相。
    pub phase: f32,
    /// 周波数。
    pub frequency: f32,
}

/// 速度適用のシーム記録。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum VelocityOp {
    /// 運動種別を設定する（衝突側）。
    SetCollisionMotion(i32),
    /// コントローラを更新する。
    UpdateController,
    /// 共有点つきで速度を適用する。
    ApplyWithPoint {
        /// 対象トークン。
        token: usize,
        /// 変換済み速度ベクトル。
        vector: Vec4,
    },
    /// 本体側の運動種別を設定する。
    SetBodyMotion(i32),
    /// 本体へ速度を適用する。
    ApplyBodyVelocity {
        /// 対象トークン。
        token: usize,
        /// 変換済み速度ベクトル。
        vector: Vec4,
    },
}

/// 速度を再帰的に適用する（部分着地）。
///
/// 引数があれば衝突シームを引き、あればコントローラシームを引く。
/// 速度表（フィルタ上位から引くシーム）が負でなくコントローラが
/// あれば: 無効化でない場合はキー初期化（実効件数 0 のとき開始値・
/// 終了値・速度から 2 キーを作る）、フラグ (flags & 0xfef5) | 0xc5、
/// 開始=時刻・停止=速度・位相 0・周波数 1 を設定して更新シーム。
/// 続いて対象に別コントローラが無ければ共有点変換シームで速度を
/// 適用する。無効化の場合は衝突の運動種別を 1 にする。
/// 衝突が無ければ代替シームを引き、フィルタ層が 8 でも 29 でも
/// ないか上位ビットが 0x1400 の場合に本体運動種別 1 を設定し、
/// 無効化でなければ速度を適用する。最後に子ノードへ再帰する。
/// 衝突・コントローラ・代替の解決は名前つきシームとして残す。
#[allow(clippy::too_many_arguments)]
pub fn apply_velocity_recursive<Sink>(
    node: &VelocityNode,
    velocity: Vec3,
    time: f32,
    disable: bool,
    point_factor: Vec3,
    controllers: &mut std::collections::HashMap<usize, (ControllerState, f32)>,
    collision_of: &dyn Fn(usize) -> Option<CollisionInfo>,
    fallback_of: &dyn Fn(usize) -> Option<(u32, usize)>,
    has_other_controller: &dyn Fn(usize) -> bool,
    transform_point: &dyn Fn(Vec3) -> Vec4,
    sink: &mut Sink,
) where
    Sink: FnMut(VelocityOp),
{
    if let Some(collision) = collision_of(node.token) {
        let filter = collision.rigid_filter.unwrap_or(0);
        let speed_index = ((filter >> 8) & 31) as usize;
        let _ = speed_index;
        if let Some((controller, speed)) = controllers.get_mut(&node.token) {
            let speed = *speed;
            if speed >= 0.0 {
                if !disable {
                    controller.mode = 2;
                    if controller.keys_effective == 0 {
                        controller.keys = vec![
                            (collision.begin_value, collision.end_value, 0.0),
                            (0.0, 0.0, speed),
                        ];
                    }
                    let flags = controller.flags;
                    controller.start_time = time;
                    controller.stop_time = speed;
                    controller.flags = (flags & 0xfef5) | 0xc5;
                    controller.phase = 0.0;
                    controller.frequency = 1.0;
                    sink(VelocityOp::UpdateController);
                    if !has_other_controller(node.token) {
                        let scaled = [
                            velocity[0] * point_factor[0],
                            velocity[1] * point_factor[1],
                            velocity[2] * point_factor[2],
                        ];
                        let vector = transform_point(scaled);
                        sink(VelocityOp::ApplyWithPoint {
                            token: node.token,
                            vector,
                        });
                    }
                } else {
                    sink(VelocityOp::SetCollisionMotion(1));
                }
            }
        }
    } else if let Some((filter, body_token)) = fallback_of(node.token) {
        let layer = filter & 0x7f;
        if (layer != 8 && layer != 29) || (filter & 0x1f00) == 0x1400 {
            sink(VelocityOp::SetBodyMotion(1));
            if !disable {
                let scaled = [
                    velocity[0] * point_factor[0],
                    velocity[1] * point_factor[1],
                    velocity[2] * point_factor[2],
                ];
                let vector = transform_point(scaled);
                sink(VelocityOp::ApplyBodyVelocity {
                    token: body_token,
                    vector,
                });
            }
        }
    }
    for child in &node.children {
        apply_velocity_recursive(
            child,
            velocity,
            time,
            disable,
            point_factor,
            controllers,
            collision_of,
            fallback_of,
            has_other_controller,
            transform_point,
            sink,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node() -> VelocityNode {
        VelocityNode {
            token: 1,
            children: Vec::new(),
        }
    }

    #[test]
    fn fallback_layer_gate() {
        let mut ops = Vec::new();
        apply_velocity_recursive(
            &node(),
            [1.0, 0.0, 0.0],
            0.0,
            false,
            [2.0, 2.0, 2.0],
            &mut std::collections::HashMap::new(),
            &|_| None,
            &|_| Some((0x1400 | 8, 42)),
            &|_| false,
            &|v| [v[0], v[1], v[2], 0.0],
            &mut |op| ops.push(op),
        );
        // 層 8 だが上位が 0x1400 なので適用される。
        assert_eq!(ops.len(), 2);
        assert_eq!(ops[0], VelocityOp::SetBodyMotion(1));
        // 層 8 で上位が 0 なら何もしない。
        let mut ops2 = Vec::new();
        apply_velocity_recursive(
            &node(),
            [1.0, 0.0, 0.0],
            0.0,
            false,
            [1.0, 1.0, 1.0],
            &mut std::collections::HashMap::new(),
            &|_| None,
            &|_| Some((8, 42)),
            &|_| false,
            &|v| [v[0], v[1], v[2], 0.0],
            &mut |op| ops2.push(op),
        );
        assert!(ops2.is_empty());
    }

    #[test]
    fn collision_controller_setup() {
        let mut ops = Vec::new();
        apply_velocity_recursive(
            &node(),
            [0.0, 0.0, 0.0],
            1.5,
            false,
            [1.0, 1.0, 1.0],
            &mut {
                let mut m = std::collections::HashMap::new();
                m.insert(
                    1usize,
                    (
                        ControllerState {
                            mode: 0,
                            keys_effective: 0,
                            keys: Vec::new(),
                            flags: 0xffff,
                            start_time: 0.0,
                            stop_time: 0.0,
                            phase: 9.0,
                            frequency: 9.0,
                        },
                        2.0,
                    ),
                );
                m
            },
            &|_| {
                Some(CollisionInfo {
                    rigid_filter: Some(0),
                    begin_value: 3.0,
                    end_value: 4.0,
                })
            },
            &|_| None,
            &|_| false,
            &|v| [v[0], v[1], v[2], 0.0],
            &mut |op| ops.push(op),
        );
        assert_eq!(ops[0], VelocityOp::UpdateController);
        assert!(matches!(ops[1], VelocityOp::ApplyWithPoint { .. }));
    }
}
