//! 補完D: 最終残行（大きな状態機械は外形のみ partial として写す）。

use crate::b121::common::{CallLog, Vec3};

/// 行210: 対象の横方向距離。対象があり移動フラグがあれば、横成分の二乗和の平方根。
pub fn va007d2e90_len(has_target: bool, move_flags: u32, vec: Vec3) -> f32 {
    if has_target && (move_flags & 0xf) != 0 {
        let squared = vec.y * vec.y + vec.x * vec.x;
        return squared.sqrt();
    }
    0.0
}

/// 行209（部分）: 距離述語。対象のオフセットを加味した二乗距離と保持半径の比較。
pub fn va007d2d40_pred(has_target: bool, move_flags: u32, dist: f32, len_sq: f32) -> bool {
    if has_target && (move_flags & 0xf) != 0 {
        let r = dist;
        return len_sq >= r * r;
    }
    false
}

/// 行211: 経路要求の委譲。位置を構築して要求シームを呼ぶだけの本体。
pub fn va007d2f20_delegate(log: &mut CallLog) {
    log.call("make_location");
    log.call("pathing_query");
}

/// 行207（部分）: 距離チェック。禁止フラグで帰り、二乗距離が定数の二乗未満なら帰り、
/// 対象の状態が悪ければ失敗フラグを立てる。
pub fn va007d2c70_check(banned: bool, dist2: f32, threshold_const: f32, actor_ok: bool, failed: &mut bool) {
    if banned {
        return;
    }
    if !(dist2 >= threshold_const * threshold_const) {
        return;
    }
    if !actor_ok {
        *failed = true;
    }
}

/// 行216（部分）: 手続きの進行判定。早期帰還、対象なしの終了、到達判定と終了の分岐を写す。
pub fn va007d3200_step(guard_ok: bool, has_target: bool, reached: bool, log: &mut CallLog) {
    if !guard_ok {
        return;
    }
    if !has_target {
        log.call("finish_proc");
        return;
    }
    if reached {
        log.call("finish_proc");
    }
}

/// 行220（部分）: デバッグ表示。移動方向と攻撃種別の文言選択を写す。
pub fn va007d3970_debug(maneuver_state: i32, combat_state: i32, attack: u32, out: &mut Vec<String>) {
    let _ = (maneuver_state, combat_state);
    let attack_name = match attack {
        0x1a => "LEFT",
        0x20 => "RIGHT",
        0x5c => "NORMAL POWER",
        0x5d => "FORWARD POWER",
        0x5e => "BACK POWER",
        0x5f => "LEFT POWER",
        0x60 => "RIGHT POWER",
        _ => "",
    };
    out.push(attack_name.to_string());
}

/// 行271相当の小物: 行268（部分）経路探索の外形。
pub fn va007d8b20_search(elapsed: f32, path_flag: bool, request_ok: bool, arg: bool, log: &mut CallLog) -> bool {
    if elapsed < 5.0 {
        return false;
    }
    if path_flag {
        log.call("build_request_global");
        if !request_ok {
            return false;
        }
        log.call1("set_mode", if arg { 3 } else { 1 });
        return true;
    }
    log.call("build_request_local");
    if !request_ok {
        return false;
    }
    log.call1("set_mode", if arg { 3 } else { 1 });
    true
}

/// 行269（部分）: デバッグ表示。状態名の列挙を写す。
pub fn va007d8e30_debug(state: i32, out: &mut Vec<String>) {
    let name = match state {
        0 => "INITIALIZING",
        1 => "HOLDING",
        2 => "CROUCHING",
        3 => "MOVING_OPTIMAL_CLOSE",
        4 => "MOVING_OPTIMAL_FAR",
        5 => "APPROACHING_TARGET",
        8 => "MOVING_TO_TARGET",
        6 => "DODGING FORWARD/BACKWARD",
        7 => "DODGING LEFT/RIGHT",
        _ => "",
    };
    if !name.is_empty() {
        out.push(name.to_string());
    }
}

/// 行304（部分）: デバッグ表示。状態名の列挙を写す。
pub fn va007dc4d0_debug(state: i32, out: &mut Vec<String>) {
    let name = match state {
        0 => "INITIALIZING",
        1 => "INVESTIGATING",
        2 => "SEARCHING DOOR",
        3 => "SEARCHING",
        4 => "LOOKING DOOR FADE",
        5 => "LOOKING DOOR",
        6 => "LOOKING",
        7 => "SEARCH_STATE_LOOKING_AROUND_NEW_SPACE",
        8 => "SEARCH_STATE_MOVING_TO_SEARCH_CENTER",
        _ => "",
    };
    if !name.is_empty() {
        out.push(name.to_string());
    }
}

/// 行252（部分）: デバッグ表示。状態名の列挙を写す。
pub fn va007d74e0_debug(state: i32, out: &mut Vec<String>) {
    let name = match state {
        0 => "IDLE",
        1 => "FIRING",
        2 => "COOLDOWN",
        3 => "SUPPRESSIVE_FIRE",
        _ => "",
    };
    if !name.is_empty() {
        out.push(name.to_string());
    }
}

/// 行289（部分）: 回避先の取得。回避検索シームの結果を書き、モードで対象を切り替える。
pub fn va007dab90_avoid(mode: i32, use_target_table: bool, log: &mut CallLog) {
    log.call("avoid_search");
    log.call("stamp_timer");
    match mode {
        0 | 1 => log.call("target_from_owner"),
        4 => log.call("target_from_movement"),
        _ => {}
    }
    if use_target_table {
        log.call("adjust_by_table");
    }
}

/// 行194（部分）: 攻撃タイマーの判定。管理シームの結果で分岐し、タイマー状態で
/// 対象フィールドへ書き込む流れを写す。
pub fn va007d2020_try(manage_ok: bool, timer_limit: f32, timer_expired: bool, has_m14: bool, proc_field: &mut i32, state: &mut i32, log: &mut CallLog) -> bool {
    if !manage_ok {
        if timer_limit == 0.0 {
            log.call("timer_start");
        } else if timer_expired {
            *proc_field = 1;
        }
        if has_m14 {
            log.call("proc_mark");
            *state = 2;
        }
        return false;
    }
    true
}

/// 行201（部分）: 射撃手続きの外形。対象の空間照合、初期化、確率射撃、弾薬消費の順序を写す。
pub fn va007d2750_shoot(same_space: bool, unk10: i32, log: &mut CallLog) {
    if !same_space {
        log.call("fail_different_space");
        return;
    }
    if unk10 == 0 {
        log.call("init_shot");
    }
    log.call("maybe_shoot");
    log.call("consume_ammo");
}

/// 行187（部分）: 戦闘手続きの外形。対象なしの失敗、状態別の進行、末尾の状態設定を写す。
pub fn va007d1ae0_step(has_ref: bool, status: i32, state: &mut i32, log: &mut CallLog) {
    if !has_ref {
        log.call("fail_null_target");
        *state = 1;
        return;
    }
    if status != 3 {
        log.call("tile_actions");
    }
    if status == 2 {
        log.call("to_status3");
        return;
    }
    *state = 2;
}

/// 行190（部分）: 目標点の計算。保持が無く対象も無ければ原点、他は計算シーム結果。
pub fn va007d1e40_point(has_m14: bool, has_target: bool, computed: Vec3, zero_vec: Vec3) -> Vec3 {
    if !has_m14 && !has_target {
        return zero_vec;
    }
    computed
}

/// 行64（部分）: 衝突の確定処理の外形。衝突一覧の走査と種別4の分岐、
/// 対象の取り付け、末尾の確定シームの順序だけを写す（本体は巨大なため partial）。
pub fn va007c5260_attach(impacts_empty: bool, impact_result: u32, log: &mut CallLog) {
    if impacts_empty {
        return;
    }
    if impact_result == 4 {
        log.call("select_next_impact");
    }
    log.call("attach_sequence");
    log.call("finalize_attach");
}

/// 行126（部分）: 発射体生成の外形。種別ディスパッチ、共通初期化、音の設定、
/// 一覧登録の順序を写す。
pub fn va007c9d80_create(ammo_type: u32, has_projectile: bool, initialize: bool, log: &mut CallLog) -> bool {
    match ammo_type {
        0x10000 => log.call("create_beam"),
        0x20000 => log.call("create_grenade_like"),
        0x40000 => log.call("create_other"),
        0x80000 => log.call("reuse_or_create"),
        _ => {}
    }
    if has_projectile {
        log.call("set_range_speed");
        log.call("set_flag20000");
    }
    if has_projectile && initialize {
        log.call("initialize_projectile");
    }
    if has_projectile {
        log.call("register_projectile");
    }
    has_projectile
}

/// 行127（部分）: 自己更新の外形。早期帰還、対象ノードの解決、姿勢の適用順序を写す。
pub fn va007ca1c0_update(flag2: bool, flag3: bool, mode: i32, log: &mut CallLog) {
    if flag2 && !flag3 && mode != 4 {
        return;
    }
    log.call("resolve_node");
    log.call("apply_transform");
}

/// 行167（部分）: VATS 状態遷移の外形。状態が変わる場合だけ分岐処理を行い、
/// 末尾の状態別後処理を呼ぶ流れを写す。
pub fn va007cfb90_set_state(state: &mut i32, new_state: i32, log: &mut CallLog) {
    if new_state != *state {
        log.call("set_current_actor");
        match new_state {
            3 | 2 => log.call("enter_active"),
            4 => log.call("enter_vats"),
            0 => log.call("enter_idle"),
            _ => {}
        }
        *state = new_state;
    }
    match new_state {
        0 => log.call("leave_cleanup"),
        2 | 3 => log.call("update_light"),
        _ => {}
    }
}

#[cfg(test)]
#[path = "m13_rest_d_tests.rs"]
mod tests;

/// 行139（部分）: 世界の付け替えの外形。管理者の有無で分岐し、世界が変われば
/// 状態を再設定する流れを写す。
pub fn va007cbcb0_world(has_controller: bool, world_changed: bool, node_changed: bool, log: &mut CallLog) {
    if has_controller {
        if world_changed {
            log.call("controller_set_state(0)");
            log.call("controller_set_height");
            log.call("controller_set_pos");
        }
        if node_changed {
            log.call("controller_set_node");
        }
    } else {
        log.call("resolve_world_from_collision");
    }
    log.call("apply_world_change");
}

/// 行163（部分）: VATS ライトの配置の外形。対象と記録とライトのゲートを通過したら
/// 中心と色を計算してライトへ適用する流れを写す。
pub fn va007cf5f0_light(has_actor_vo: bool, has_record: bool, has_light: bool, log: &mut CallLog) {
    if has_actor_vo && has_record && has_light {
        log.call("place_vats_light");
    }
}
