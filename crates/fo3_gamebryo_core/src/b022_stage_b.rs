//! 汎用ステージング領域その 2 の下書き（方位更新・優先度更新・
//! 各種コンストラクタ・容量の切り上げ）。
//!
//! 未モデル化の呼び出し先は名前つきシーム（クロージャ引数）として
//! 明示し、呼び出し順序は原典の計算トレースどおりに保つ。

/// 角度を -π..π へ巻き戻す（原典の範囲正規化呼び出し相当）。
pub fn wrap_angle(value: f32, min: f32, max: f32) -> f32 {
    let width = max - min;
    let mut v = value;
    while v > max {
        v -= width;
    }
    while v < min {
        v += width;
    }
    v
}

/// 値を範囲へクランプする。
pub fn clamp(value: f32, lo: f32, hi: f32) -> f32 {
    if value < lo {
        lo
    } else if value > hi {
        hi
    } else {
        value
    }
}

/// 方位更新の入力モデル。
#[derive(Debug, Clone, Copy)]
pub struct HeadingInput {
    /// 現在方位（ラジアン）。
    pub current: f32,
    /// 目標方位（ラジアン、巻き戻し前）。
    pub target: f32,
    /// 副目標値（末尾シームへ渡す）。
    pub to_target: f32,
    /// 時間刻み。
    pub dt: f32,
    /// 最大回転速度（度）。
    pub max_rotation_deg: f32,
    /// 経路スケール（経路シームが決める。既定 1.0）。
    pub path_scale: f32,
    /// 経路があるか。
    pub has_path: bool,
    /// 要求があるか。
    pub has_request: bool,
    /// 先読み距離内かどうか（多段ラダーの最終段の条件）。
    pub lookahead_within: bool,
}

/// 方位更新の結果。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HeadingOutput {
    /// 新しい方位。
    pub heading: f32,
    /// 回転量の絶対値。
    pub rotation: f32,
    /// 乗数（書き込みがあった場合のみ）。
    pub mult: Option<f32>,
}

/// 方位を目標へ寄せる中核計算（部分着地）。
///
/// 現在・目標を -π..π へ巻き戻し、差分の絶対値が約 1 度
/// (0.01745329238474369) 未満なら回転しない。そうでなければ
/// x = 最大回転 × 度→ラジアン × dt × 3 × スケール を上限に差分を
/// クランプする。x が差分未満のときは乗数ラダー（2.7 超→0.05、
/// 2.0 超→0.1、1.6 超→0.2、先読み内→0.5）を評価する。末尾に
/// 副処理シームを呼ぶ。経路スケールの算出自体は呼び出し側シーム。
pub fn update_heading(input: &HeadingInput, after: impl FnOnce(f32, f32)) -> HeadingOutput {
    let pi = 3.1415927f32;
    let current = wrap_angle(input.current, -pi, pi);
    let mut target = wrap_angle(input.target, -pi, pi);
    let mut cnt = target - current;
    cnt = wrap_angle(cnt, -pi, pi);
    let abs_difference = (cnt as f64).abs() as f32;
    let mut mult = None;
    if abs_difference >= 0.01745329238474369 {
        let scale = input.path_scale;
        let x = input.max_rotation_deg * 0.01745329238474369 * input.dt * 3.0 * scale;
        if x < abs_difference {
            if abs_difference > 2.700000047683716 {
                mult = Some(0.05);
            } else if abs_difference > 2.0 {
                mult = Some(0.1);
            } else if abs_difference > 1.600000023841858 {
                mult = Some(0.2);
            } else if input.has_path && input.has_request && input.lookahead_within {
                mult = Some(0.5);
            }
        }
        cnt = clamp(cnt, -x, x);
        target = cnt + current;
    }
    let rotation = (cnt as f64).abs() as f32;
    after(input.dt, input.to_target);
    HeadingOutput {
        heading: target,
        rotation,
        mult,
    }
}

/// 優先度更新対象の読み取りモデル。
#[derive(Debug, Clone, Copy)]
pub struct PriorityActor {
    /// 位置。
    pub position: [f32; 3],
    /// 下位オブジェクトのリーフ種別（無い場合は None）。
    pub leaf_type: Option<i32>,
}

/// 優先度更新の状態モデル。
#[derive(Debug, Clone, Copy, Default)]
pub struct PriorityState {
    /// ティック値。
    pub tick: u32,
    /// 自分の位置。
    pub pos_actor: [f32; 3],
    /// 相手の位置。
    pub pos_other: [f32; 3],
    /// スケール。
    pub scale: f32,
    /// 優先度。
    pub priority: i32,
}

/// 優先度とスケールを更新する。
///
/// アクタがあればティックと位置を取り直し、相手がいればその位置も
/// 取り直す。リーフ種別でスケールと結果値を決め（0→512/3、
/// 1→全体値/2、2→128/1、3→512/3、4→全体値/3）、優先度は結果値と
/// の最大値へ上げる。
pub fn update_priority(
    state: &mut PriorityState,
    actor: Option<&PriorityActor>,
    other: Option<&PriorityActor>,
    tick_now: impl Fn() -> u32,
    global_scale: f32,
) {
    if let Some(a) = actor {
        state.tick = tick_now();
        state.pos_actor = a.position;
    }
    if let Some(o) = other {
        state.pos_other = o.position;
    }
    let leaf = actor.and_then(|a| a.leaf_type);
    let mut result = 0;
    if let Some(kind) = leaf {
        match kind {
            0 => {
                state.scale = 512.0;
                result = 3;
            }
            1 => {
                state.scale = global_scale;
                result = 2;
            }
            2 => {
                state.scale = 128.0;
                result = 1;
            }
            3 => {
                state.scale = 512.0;
                result = 3;
            }
            4 => {
                state.scale = global_scale;
                result = 3;
            }
            _ => {}
        }
    }
    state.priority = state.priority.max(result);
}

/// バッファつきオブジェクトの初期化モデル。
#[derive(Debug, Clone, PartialEq)]
pub struct BufferedInit {
    /// オフセット 0x84。
    pub m84: u32,
    /// オフセット 0x88。
    pub m88: u32,
    /// オフセット 0x8c。
    pub m8c: u32,
    /// オフセット 0x90。
    pub m90: u32,
    /// オフセット 0x94。
    pub m94: u32,
    /// オフセット 0x95。
    pub m95: u8,
    /// ゼロ初期化されるバッファ。
    pub buffer: Vec<u8>,
}

/// フィールドを 0 にし、バッファ全体を 0 で埋めて生成する。
pub fn new_buffered(buffer_len: usize) -> BufferedInit {
    BufferedInit {
        m84: 0,
        m88: 0,
        m8c: 0,
        m90: 0,
        m94: 0,
        m95: 0,
        buffer: vec![0; buffer_len],
    }
}

/// 2 フィールドだけの初期化モデル。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct PairInit {
    /// オフセット 0xb4 相当。
    pub b4: u32,
    /// オフセット 0xa8 相当。
    pub a8: u32,
}

/// 両フィールドを 0 にして生成する。
pub fn new_pair_init() -> PairInit {
    PairInit { b4: 0, a8: 0 }
}

/// 散らかったオフセットの初期化モデル。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ScatteredInit {
    /// オフセット 0x04。
    pub m4: u8,
    /// オフセット 0x05。
    pub m5: u8,
    /// オフセット 0x08。
    pub m8: u32,
    /// オフセット 0x84c。
    pub m84c: u32,
}

/// 全フィールドを 0 にして生成する。
pub fn new_scattered_init() -> ScatteredInit {
    ScatteredInit::default()
}

/// 容量を段階的に切り上げる。
///
/// 16 以下は小さい側の段階（2 超→4、4 超→8、8 超→16、それ以下は
/// そのまま）、16 超は 32/64/128/256/512/1024 の段階。
pub fn round_up_capacity(value: u32) -> u32 {
    if value > 16 {
        if value > 64 {
            if value > 128 {
                if value > 256 {
                    if value > 512 {
                        1024
                    } else {
                        512
                    }
                } else {
                    256
                }
            } else {
                128
            }
        } else if value > 32 {
            64
        } else {
            32
        }
    } else if value > 4 {
        if value > 8 {
            16
        } else {
            8
        }
    } else if value > 2 {
        4
    } else {
        value
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capacity_steps() {
        assert_eq!(round_up_capacity(0), 0);
        assert_eq!(round_up_capacity(2), 2);
        assert_eq!(round_up_capacity(3), 4);
        assert_eq!(round_up_capacity(5), 8);
        assert_eq!(round_up_capacity(9), 16);
        assert_eq!(round_up_capacity(16), 16);
        assert_eq!(round_up_capacity(17), 32);
        assert_eq!(round_up_capacity(33), 64);
        assert_eq!(round_up_capacity(65), 128);
        assert_eq!(round_up_capacity(129), 256);
        assert_eq!(round_up_capacity(257), 512);
        assert_eq!(round_up_capacity(513), 1024);
        assert_eq!(round_up_capacity(5000), 1024);
    }

    #[test]
    fn priority_leaf_table() {
        let mut state = PriorityState::default();
        let actor = PriorityActor {
            position: [1.0, 2.0, 3.0],
            leaf_type: Some(2),
        };
        update_priority(&mut state, Some(&actor), None, || 4242, 999.0);
        assert_eq!(state.tick, 4242);
        assert_eq!(state.scale, 128.0);
        assert_eq!(state.priority, 1);
        let actor1 = PriorityActor {
            position: [0.0; 3],
            leaf_type: Some(1),
        };
        update_priority(&mut state, Some(&actor1), None, || 1, 999.0);
        assert_eq!(state.scale, 999.0);
        assert_eq!(state.priority, 2);
    }

    #[test]
    fn heading_small_difference_no_rotation() {
        let input = HeadingInput {
            current: 1.0,
            target: 1.001,
            to_target: 0.0,
            dt: 0.016,
            max_rotation_deg: 90.0,
            path_scale: 1.0,
            has_path: false,
            has_request: false,
            lookahead_within: false,
        };
        let mut called = false;
        let out = update_heading(&input, |_, _| called = true);
        assert!(called);
        assert_eq!(out.mult, None);
        assert!((out.rotation - 0.001).abs() < 1e-6);
    }

    #[test]
    fn heading_mult_ladder() {
        let input = HeadingInput {
            current: 0.0,
            target: 2.5,
            to_target: 0.0,
            dt: 0.001,
            max_rotation_deg: 10.0,
            path_scale: 1.0,
            has_path: false,
            has_request: false,
            lookahead_within: false,
        };
        let out = update_heading(&input, |_, _| {});
        // 差分 2.5 > 2.0 かつ x が小さいので乗数は 0.1。
        assert_eq!(out.mult, Some(0.1));
    }

    #[test]
    fn inits_are_zero() {
        let b = new_buffered(16);
        assert_eq!(b.buffer, vec![0u8; 16]);
        assert_eq!(b.m95, 0);
        assert_eq!(new_pair_init(), PairInit { b4: 0, a8: 0 });
        assert_eq!(new_scattered_init().m84c, 0);
    }
}
