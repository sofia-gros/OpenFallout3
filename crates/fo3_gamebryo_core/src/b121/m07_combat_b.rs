//! 007d3910〜007d68f0 区間: 戦闘手続きの状態機械と小物群の下書き。

use crate::b121::common::{CallLog, Vec3};

/// 行219: 状態設定。異なる場合だけ、遷移条件に応じて早期帰還・通知・失敗フラグを行い、
/// 最後に状態を置く（早期帰還時は状態を置かない）。
pub fn va007d3910_set_state(state: &mut i32, mode: i32, dodge_ok: bool, actor_valid: bool, flagged: &mut i32, log: &mut CallLog) {
    if *state != mode {
        if mode == 0 && *state == 4 && dodge_ok {
            return;
        }
        if mode == 4 || *state == 4 {
            log.call("notify_data");
        }
        if !actor_valid {
            *flagged = 1;
        }
    }
    *state = mode;
}

/// 行226: 状態0への復帰（行219と同形の別関数）。
pub fn va007d46e0_reset(state: &mut i32, dodge_ok: bool, actor_valid: bool, failed: &mut bool, log: &mut CallLog) {
    if *state != 0 {
        if *state == 4 && dodge_ok {
            return;
        }
        if *state == 4 {
            log.call("notify_data");
        }
        if !actor_valid {
            *failed = true;
        }
    }
    *state = 0;
}

/// 行232: 状態ディスパッチ。状態ごとに担当シームを呼ぶ。
/// 状態3では文脈と対象の条件で追加の呼び出しを抑える。
pub fn va007d5470_dispatch(state: i32, ctx_ready: bool, inv: i32, has_actor: bool, actor_blocked: bool, log: &mut CallLog) {
    match state {
        0 => log.call("step_init"),
        1 => log.call("step_move"),
        2 => log.call("step_reaction"),
        3 => {
            if !ctx_ready && inv == 0 {
                if !has_actor || !actor_blocked {
                    log.call("step_attack");
                }
            }
        }
        _ => {}
    }
}

/// 行231: 初期ステップ。状態0でなければ帰る。追随中なら状態3へ進めて攻撃ステップ、
/// 対象要素があればその種別を適用する。
pub fn va007d53c0_step(state: &mut i32, group_is_follow: bool, slot_is_3: bool, has_item: bool, item_kind: i32, log: &mut CallLog) {
    if *state != 0 {
        return;
    }
    if group_is_follow {
        if slot_is_3 {
            *state = 3;
            log.call("step_attack");
        }
        if has_item {
            log.call1("apply_item_kind", item_kind);
        }
    } else {
        *state = 3;
    }
}

/// 行242: リセット。リンク先の状態へ2回通知し、値を 0 にする。
pub fn va007d6560_reset(mode: i32, value: &mut f32, log: &mut CallLog) {
    log.call1("link_first", mode);
    log.call("link_second(1)");
    *value = 0.0;
}

/// 行243: リセット。保持対象へ2回リセット通知し、値を 0 にする。
pub fn va007d65a0_reset(value: &mut f32, log: &mut CallLog) {
    log.call("target_reset_a(0)");
    log.call("target_reset_b(0)");
    *value = 0.0;
}

/// 行250: 手続きリセット。2つのシーム、フラグ消去、リンク通知、値とモードの初期化。
pub fn va007d6890_reset(flagged: &mut i32, value: &mut f32, mode: &mut i32, log: &mut CallLog) {
    log.call("get_actor");
    log.call("finish_proc");
    *flagged = 0;
    log.call("link_first(0)");
    log.call("link_second(0)");
    *value = 0.0;
    *mode = 0xff;
}

/// 行244: 目標点の取得。対象が無ければ原点を書き、あれば計算シームの結果を書く。
pub fn va007d65e0_point(has_target: bool, computed: Vec3, zero_vec: Vec3) -> Vec3 {
    if !has_target {
        return zero_vec;
    }
    computed
}

/// 行245: 種別ディスパッチ。種別3なら保持値を、種別1/2なら再計算して保持値を、
/// それ以外は false を返す。
pub fn va007d6670_get(kind: i32, held: Vec3, recomputed: Vec3, out: &mut Vec3) -> bool {
    match kind {
        3 => {
            *out = held;
            true
        }
        1 | 2 => {
            *out = recomputed;
            true
        }
        _ => false,
    }
}

/// 行247: 視野判定。保持位置が原点なら false、視野角の下限を適用して判定シームへ。
pub fn va007d6710_fov(pos_is_zero: bool, fov: f32, angle_const: f64, log: &mut CallLog) -> bool {
    if pos_is_zero {
        return false;
    }
    let f = if (fov as f64) > angle_const { fov } else { 15.0 };
    let r = (f as f64) * 0.01745329238474369;
    log.0.push(format!("fov_check({})", r));
    true
}

/// 行248: 保存列。基底保存→値・位置→タイマー5件（順序はトレースどおり）。
pub fn va007d67c0_save_ops() -> Vec<&'static str> {
    vec!["base_save", "write(value10,4,0)", "write(x,12,0)", "save_timer20", "save_timer30", "save_timer40", "save_timer28", "save_timer38"]
}

/// 行249: 読込列。基底読込→モード・ベクトル→タイマー4件、版10以上で5件目。
pub fn va007d6820_load_ops(version: u32) -> Vec<&'static str> {
    let mut v = vec!["base_load", "read(mode,4)", "read(vector,12)", "load_timer20", "load_timer30", "load_timer40", "load_timer28"];
    if version >= 10 {
        v.push("load_timer38");
    }
    v
}

/// 行223: 回避カウンタの進行。時間超過か歩数が残っていれば担当シーム結果を加算し、
/// 4以上で状態をリセットして時刻と制限を再設定する。
pub fn va007d41b0_avoid(now: f32, last: f32, limit: f32, count: &mut i32, active: &mut i32, step_result: i32, new_limit: f32, log: &mut CallLog) {
    if now - last > limit || *count > 0 {
        *count += step_result;
        log.call("avoid_step");
    }
    if *count >= 4 {
        *active = 0;
        *count = 0;
        log.call("reset_avoid_timer");
    }
}

/// 行221: 対象側の後始末シーム2件の後に回避チェックシームを呼ぶ。
pub fn va007d3c70_cleanup(log: &mut CallLog) {
    log.call("actor_stop_a");
    log.call("actor_stop_b");
    log.call("avoid_check");
}

/// 行222（部分）: 回避ステップ。初期化、早期帰還、速度/幅の正規化までは写し、
/// 方向別ケースはシーム順序で表す。
pub fn va007d3ca0_step(
    initialized: &mut bool,
    open: [bool; 4], // 左,右,前,後
    has_target_flag: bool,
    actor_valid: bool,
    step: u32,
    moved_len: f32,
    threshold_const: f32,
    speed_in: f32,
    width_in: f32,
    blocked: &mut u16,
    path_ok: bool,
) -> i32 {
    if !*initialized {
        *initialized = true;
    }
    let _ = open;
    if !has_target_flag && actor_valid {
        return 4;
    }
    if !has_target_flag && step == 0 && moved_len < threshold_const {
        return 4;
    }
    let mut speed = speed_in;
    if speed == 0.0 {
        speed = 32.0;
    }
    let mut width = width_in;
    if width == 0.0 {
        width = speed;
    }
    let ratio = speed / width;
    if ratio > 0.5 && ratio < 2.0 {
        if !(speed > width) {
            speed = width;
        }
        width = speed;
    }
    if !(speed < 64.0) {
        speed = 64.0;
    }
    if !(width < 64.0) {
        width = 64.0;
    }
    let _ = (speed, width);
    // 方向ケース: step 0=後(2), 1=前(1), 2=左(4), 3=右(8) のブロックビット
    let bit: u16 = match step {
        0 => 2,
        1 => 1,
        2 => 4,
        3 => 8,
        _ => 0,
    };
    if bit != 0 {
        let open_flag = open[(step as usize).min(3)];
        if open_flag && path_ok {
            *blocked &= !bit;
        } else {
            *blocked |= bit;
        }
    }
    1
}

/// 行224（部分）: 攻撃選択の外形。切替フラグの初期化、武器取得、対象なし早期帰還、
/// 強攻撃可否、射程補正、通常射程内の武器攻撃/代替攻撃の決定順序を写す。
pub fn va007d4220_choose(
    has_target: bool,
    do_power_by_seam: bool,
    style_is_4: bool,
    random_pct: u32,
    within_reach: bool,
    weapon_attack: i32,
    anim_state_is_3: bool,
    anim_code: u32,
    mid_attack: bool,
    power_attack: i32,
    switch_attack: &mut bool,
    do_power: &mut bool,
) -> i32 {
    *switch_attack = false;
    let mut attack: i32 = 0xff;
    if !has_target {
        return attack;
    }
    *do_power = do_power_by_seam;
    let mut reach_bonus = 0.0f32;
    if style_is_4 {
        reach_bonus += 0.0; // 射程定数シーム値は呼び出し側で加算される
        if random_pct < 2 {
            reach_bonus += 100.0;
        }
    }
    let _ = reach_bonus;
    if !mid_attack {
        if *do_power {
            attack = power_attack;
        }
        if attack == 0xff && within_reach {
            attack = if weapon_attack != 0xff {
                weapon_attack
            } else if anim_code == 'l' as u32 {
                0x1a
            } else {
                0x20
            };
        }
    } else if anim_state_is_3 {
        if *do_power {
            attack = power_attack;
        }
        if attack == 0xff && within_reach {
            attack = match anim_code {
                0x33 => 0x26,
                0x34 => 0x2c,
                0x35 => 0x32,
                0x36 => 0x38,
                0x37 => 0x3e,
                0x38 => 0x44,
                0x6c => 0x1a,
                _ => {
                    if weapon_attack != 0xff {
                        weapon_attack
                    } else {
                        0x20
                    }
                }
            };
            *switch_attack = true;
        }
    }
    attack
}

#[cfg(test)]
#[path = "m07_combat_b_tests.rs"]
mod tests;
