//! 第一群その4: アクション開始・更新・量適用。

/// 0x006bae00 の状態。
#[derive(Clone, Copy, Debug)]
pub struct ActionState {
    pub has_source: bool,
    pub actor: Option<i32>,
    pub active: bool,
    pub receiver: Option<i32>,
    pub blocked: bool,
    pub value: f32,
    pub threshold: f32,
    pub is_player: bool,
}

/// 0x006bae00: 開始条件を満たせば開始処理と適用を行い、満たさなければ終了通知する。
pub fn run_action(state: &mut ActionState, mut event: impl FnMut(&str)) {
    if state.has_source {
        if let Some(_actor) = state.actor {
            if !state.active || (state.receiver.is_some() && !state.blocked) {
                if state.value >= state.threshold && !state.active {
                    event("start");
                    if state.is_player {
                        event("player");
                    }
                    state.active = true;
                }
                if state.receiver.is_some() && !state.blocked {
                    event("apply");
                }
                return;
            }
        }
    }
    event("end0");
}

/// 0x006b9760: 無効化されておらず actor がいれば、level で分岐して状態を設定し、
/// link データがあれば penalty を適用する。
pub fn update_actor(
    not_disabled: bool,
    has_actor: bool,
    level: i32,
    has_node: bool,
    check_result: bool,
    has_link_data: bool,
    mut event: impl FnMut(&str),
) {
    if not_disabled && has_actor {
        if level < 50 {
            event("clear0");
            if has_node {
                event("nodeset1");
            }
            event("setval");
        } else if !check_result {
            event("setval");
        }
        if has_link_data {
            event("penalty");
        }
    }
}

/// 0x006a0e60: 前処理→（flags bit1 または time==0 のとき）量の反転適用→後処理2件。
pub fn apply_amount(flags: u32, _amount: f32, time: f32, _target: Option<i32>, mut event: impl FnMut(&str)) {
    event("pre");
    if ((flags >> 1) & 1) == 1 || time == 0.0 {
        event("apply");
    }
    event("second");
    event("third");
}

/// 0x006a6b10: 前処理は常時。actor と取得値があれば 1 - 値/除数 を [0,1] に丸めて適用する。
/// 計算は原典どおり倍精度で行い、結果を単精度へ落とす。
pub fn clamp_apply(has_actor: bool, retrieved: Option<f32>, _key: i32, divisor: f64, mut event: impl FnMut(&str)) {
    event("pre");
    if has_actor {
        if let Some(raw) = retrieved {
            let mut value = (1.0f64 - (raw as f64) / divisor) as f32;
            if value < 0.0 {
                value = 0.0;
            } else if value > 1.0 {
                value = 1.0;
            }
            let label = format!("apply{value}");
            event(&label);
        }
    }
}
