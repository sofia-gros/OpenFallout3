//! 波B1-8c その1: VATS ダメージ比率・タイマー・統計タブ・所有者ティック。

/// 0x0068e730: VATS のキュー済み攻撃と新規コマンドのダメージを差し引き、
/// 現在体力との関係で返す。apply はダメージ適用 seam（原典の適用関数）。
/// 現在体力 0 なら 0、current が現在体力を上回れば現在体力そのもの、
/// それ以外は current / 基準値(16)。
pub fn vats_damage_fraction(
    has_actor: bool,
    is_actor: bool,
    queue: &[(bool, f32)],
    new_command_damage: f32,
    current_health: f32,
    base_value: f32,
    apply: &dyn Fn(f32) -> f32,
) -> f32 {
    if !has_actor || !is_actor {
        return 0.0;
    }
    let mut current = 0.0f32;
    for &(targets_actor, damage) in queue {
        if targets_actor {
            current -= apply(-damage);
        }
    }
    current -= apply(-new_command_damage);
    if current_health == 0.0 {
        return 0.0;
    }
    if current > current_health {
        current_health
    } else {
        current / base_value
    }
}

/// タイマー状態（0x0069e2a0 の対象フィールド）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TimerState {
    pub base: f32,
    pub norm: f32,
    pub flag_b5: bool,
    pub flag_b4: bool,
    pub active: i32,
    pub a0: f32,
    pub a8: f32,
    pub a4: f32,
    pub tick_f: f32,
}

/// 0x0069e2a0: 基準時刻（-1 で未設定）を引いて divisor で割り norm へ。
/// flag_b5 かつ norm > threshold+1 のときだけ遷移し、start/end と
/// tick の float 化を書き込む。divisor/threshold/start/end は大域定数 seam。
pub fn timer_update(s: &mut TimerState, value: f32, divisor: f32, threshold: f32, start: f32, end: f32, tick: u32) {
    if s.base == -1.0 {
        s.base = value;
    }
    let v = (value - s.base) / divisor;
    s.norm = v;
    // 閾値との比較は倍精度 (閾値 + 1.0 の境界を正確に保つ)
    if s.flag_b5 && (v as f64) > (threshold as f64) + 1.0 {
        s.flag_b4 = false;
        s.flag_b5 = false;
        s.active = 1;
        s.a0 = start;
        s.a8 = end;
        s.a4 = end;
        s.tick_f = tick as f32;
    }
}

/// 0x00685860 のタブ値: 添字 i に対する評価 id は [25,28,26,27,30,29]。
/// FLT_MAX から開始し厳密に小さいものだけを採る。初期添字は 6。
pub fn pick_lowest_tab(values: [f32; 6]) -> usize {
    let mut best = f32::MAX;
    let mut idx = 6usize;
    for (i, &v) in values.iter().enumerate() {
        if v < best {
            best = v;
            idx = i;
        }
    }
    idx
}

/// 0x00685860 全体: 最小タブを求め、ゲームパッド時は旧タブ消灯→
/// active 切替→新タブ点灯の順で seam へ記録する。
pub fn stats_tab_activate(
    gamepad: bool,
    values: [f32; 6],
    active: usize,
    old_next_present: bool,
    new_next_present: bool,
    log: &mut dyn FnMut(&'static str),
) -> usize {
    let idx = pick_lowest_tab(values);
    if gamepad {
        let _ = active;
        log("old_tile_reset");
        log("old_tile_set");
        // 正典: 次要素があるときだけ旧リストの次要素を無効化する
        if old_next_present {
            log("old_next_off");
        }
    }
    if gamepad {
        log("new_tile_anim");
        // 正典: 次要素があるときだけ新リストの次要素を有効化する
        if new_next_present {
            log("new_next_on");
        }
    }
    idx
}

/// 所有者ティック状態（0x00699c50）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OwnerTick {
    pub active_flag: bool,
    pub flag4d: bool,
    pub flag60: bool,
    pub flag74: bool,
    pub flag95: bool,
    pub deadline: f32,
    pub start: f32,
    pub elapsed: f32,
}

/// 0x00699c50: active = 管理者フラグ || 追加判定。前回も今回も非活性なら
/// false で即戻る。それ以外は v48、条件付きサブ更新群、v44 の順に呼び、
/// flag95 が立っていれば v4c を呼んで true。期限超過で flag95 を立てる。
pub fn owner_tick(s: &mut OwnerTick, time: f32, manager_active: bool, extra_check: bool, log: &mut dyn FnMut(&'static str)) -> bool {
    let was_active = s.active_flag;
    s.active_flag = manager_active || extra_check;
    if !s.active_flag && !was_active {
        return false;
    }
    log("v48");
    if s.flag4d {
        log("v38");
    }
    if s.flag60 {
        log("v3c");
    }
    if s.flag74 {
        log("v40");
    }
    log("v44");
    if s.flag95 {
        log("v4c");
        return true;
    }
    if time > s.deadline {
        s.flag95 = true;
        s.start = time;
        s.elapsed = 0.0;
    }
    true
}

#[cfg(test)]
mod tests_vv91 {
    use super::*;

    #[test]
    fn next_off_on_require_next_presence() {
        let mut logs = Vec::new();
        stats_tab_activate(true, [0.0; 6], 0, false, false, &mut |t| logs.push(t));
        assert!(!logs.contains(&"old_next_off"));
        assert!(!logs.contains(&"new_next_on"));
    }
}
