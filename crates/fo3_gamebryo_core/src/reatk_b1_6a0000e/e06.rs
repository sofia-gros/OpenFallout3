//! 0x006a5b40 / 0x006a7f80: 大域条件で切り替わる値ブレンドと効果発動。

/// 0x006a5b40: 前処理を常に行い、大域フラグ有効かつ水準 2 以上なら
/// prepare(1.0)→指標/100 を [下限,上限] の外側で 0/1 に丸め→
/// (1-値) を 0..1 で正規化して 2 つの乱数境界をブレンドし set(1, 値)。
/// 条件が無ければ代替処理。
#[allow(clippy::too_many_arguments)]
pub fn blend_update(
    mode: u32,
    global_on: bool,
    global_level: i32,
    mut metric: impl FnMut(u32) -> f32,
    clamp_lo: f64,
    clamp_hi: f64,
    mut rand_lo: impl FnMut() -> f32,
    mut rand_hi: impl FnMut() -> f32,
    mut ev: impl FnMut(String),
) {
    ev("pre".to_string());
    if global_on && global_level >= 2 {
        ev("prepare:1".to_string());
        let mut value = (metric(mode) as f64 / 100.0) as f32;
        if (value as f64) < clamp_lo {
            value = 0.0;
        }
        if (value as f64) > clamp_hi {
            value = 1.0;
        }
        let low = rand_lo();
        let high = rand_hi();
        let t = ((1.0f32 - value) as f64 - 0.0) / (1.0 - 0.0);
        let blended = (low as f64 + (high - low) as f64 * t) as f32;
        ev(format!("set:1:{}", blended));
    } else {
        ev("fallback".to_string());
    }
}

/// 0x006a7f80: 基底処理を先に行い、対象がいて値スロット(指標)>0 なら、
/// 大域条件＋プレイヤー時は slot260(1.0)→slot224(1, 定数) で戻り、
/// そうでなければ process の状態が 4 以外のとき適用処理を呼ぶ。
#[allow(clippy::too_many_arguments)]
pub fn effect_trigger(
    has_actor: bool,
    actor_value: i32,
    global_on: bool,
    global_level: i32,
    is_player: bool,
    const_a720: f32,
    process_state: Option<i32>,
    mut ev: impl FnMut(String),
) {
    ev("base".to_string());
    if !has_actor {
        return;
    }
    if actor_value > 0 {
        if global_on && global_level >= 2 && is_player {
            ev("slot260:1".to_string());
            ev(format!("slot224:1:{}", const_a720));
            return;
        }
        if let Some(state) = process_state {
            if state != 4 {
                ev("apply_fd70".to_string());
            }
        }
    }
}
