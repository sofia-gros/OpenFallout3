//! 0x006a0ec0: 持続効果の毎フレーム処理。

/// 対象／術者の要約。proc_result は対象 process の照会結果:
/// None=process 無し、Some(None)=結果 null、Some(Some(b))=結果のフラグ(0x1e)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TickActor {
    pub id: i32,
    pub has_node: bool,
    pub disabled: bool,
    pub proc_result: Option<Option<bool>>,
}

/// 0x006a0ec0: 基底 tick→対象・術者を解決→内側フラグ bit1 が無く rate20>0 なら
/// 識別子を評価し（術者評価でもう一度評価）、術者の値が 0 以下なら失効、
/// 終了フラグが無ければ -rate1c*dt を対象へ適用→生存条件を満たさなければ失効
/// （距離超過、process 結果のフラグ無しでも失効）→終了フラグが無ければ従属 tick。
#[allow(clippy::too_many_arguments)]
pub fn effect_tick(
    dt: f32,
    inner_flags: u32,
    flag13: bool,
    rate1c: f32,
    rate20: f32,
    target: Option<TickActor>,
    caster: Option<TickActor>,
    range_limit: f64,
    mut metric: impl FnMut() -> i32,
    mut caster_value: impl FnMut(i32) -> i32,
    mut distance: impl FnMut() -> f32,
    mut ev: impl FnMut(String),
) {
    ev("base_tick".to_string());
    if ((inner_flags >> 1) & 1) == 0 && rate20 > 0.0 {
        let _ = metric();
        if caster.is_some() && caster_value(metric()) <= 0 {
            ev("expire:0".to_string());
        }
        if !flag13 {
            let amount = -rate1c * dt;
            ev(format!("apply:{}:{}:-1", target.map(|t| t.id).unwrap_or(0), amount));
        }
    }
    let dead = flag13
        || caster.is_none()
        || !caster.map(|c| c.has_node).unwrap_or(false)
        || caster.map(|c| c.disabled).unwrap_or(false)
        || target.is_none()
        || !target.map(|t| t.has_node).unwrap_or(false)
        || target.map(|t| t.disabled).unwrap_or(false);
    if dead {
        ev("expire:0".to_string());
    } else {
        let d = distance();
        if (d as f64) > range_limit {
            ev("expire:0".to_string());
        } else if let Some(t) = target {
            if let Some(Some(flag)) = t.proc_result {
                if !flag {
                    ev("expire:0".to_string());
                }
            }
        }
    }
    if !flag13 {
        ev("sub_tick".to_string());
    }
}
