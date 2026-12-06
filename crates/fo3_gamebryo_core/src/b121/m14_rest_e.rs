//! 補完分割モジュール（400行制限のための分割）。

use crate::b121::common::CallLog;

/// 行170（部分）: VATS コマンドの外形。近接分岐の骨格を写す。
pub fn va007d00e0_command(is_melee: bool, log: &mut CallLog) {
    if is_melee {
        log.call("melee_setup");
        log.call("resolve_idle");
    }
}

/// 行171（部分）: 状態値の再評価の外形。分岐の骨格のみを写す。
pub fn va007d02e0_eval(log: &mut CallLog) {
    log.call("evaluate_state");
}

/// 行178（部分）: 終了処理の外形。状態があれば一覧を掃除してコマンドを追加し、
/// 状態4への遷移処理を呼ぶ流れを写す。
pub fn va007d08a0_finish(has_state: bool, state: i32, log: &mut CallLog) {
    if has_state {
        log.call("clear_list_cond");
    }
    log.call("add_end_command");
    if state != 4 {
        log.call("enter_state4");
    }
    log.call("notify(4)");
}

/// 行195（部分）: 手榴弾攻撃の外形。経路計算シームの成否で結果を決める流れを写す。
pub fn va007d20c0_grenade(active: bool, path_ok: bool, has_form: bool, sound_ok: bool, log: &mut CallLog) -> bool {
    let mut result = false;
    if active {
        if path_ok {
            result = true;
        }
    } else if path_ok {
        result = true;
    }
    if result && has_form && !sound_ok {
        result = false;
    }
    if !result && active {
        log.call("owner_reset");
    }
    result
}

/// 行196: デバッグ表示。種別別の文言と残量表示を写す。
pub fn va007d22b0_debug(kind: i32, b30: bool, f38: f32, now: f32, f34: f32, out: &mut Vec<String>) {
    match kind {
        0 => out.push("kind_text_a".to_string()),
        1 => out.push("kind_text_b".to_string()),
        _ => {}
    }
    out.push("values".to_string());
    if b30 {
        out.push("flag_text".to_string());
    }
    if f38 != 0.0 {
        out.push(format!("remaining={:.2}/{:.2}", now - f34, f38));
    }
}

/// 行197（部分）: パッケージ実行の外形。必須物の確認、射程判定、発射の順序を写す。
pub fn va007d2380_package(has_weapon: bool, has_anim: bool, has_proj_form: bool, log: &mut CallLog) {
    if !has_weapon || !has_anim || !has_proj_form {
        log.call("fail_missing");
        return;
    }
    log.call("package_step");
}

/// 行225（部分）: 状態1のステップ外形。
pub fn va007d45b0_step(state: i32, log: &mut CallLog) {
    if state != 1 {
        return;
    }
    log.call("melee_step_state1");
}

/// 行227（部分）: 反応手続きの外形。確率計算と分岐の骨格を写す。
pub fn va007d4730_react(has_target: bool, log: &mut CallLog) {
    if !has_target {
        return;
    }
    log.call("reaction_roll");
}

/// 行228: 状態4への移行。条件で通知と失敗フラグを行い、状態と時刻を設定する。
pub fn va007d4ba0_to4(kind: i32, actor_valid: bool, state: &mut i32, now: &mut f32, now_value: f32, log: &mut CallLog) {
    if *state != 4 {
        log.call("notify_data");
        if !actor_valid {
            log.call("mark_failed");
        }
    }
    *state = 4;
    log.call("set_mode(3)");
    *now = now_value;
    log.call("step_timer");
}

/// 行229（部分）: 攻撃手続きの外形。多数のゲートを順に確認する流れを写す。
pub fn va007d4c00_attack(state: i32, has_target: bool, elapsed: f64, log: &mut CallLog) {
    if state != 3 {
        return;
    }
    if !has_target {
        return;
    }
    if elapsed < 1.0 {
        return;
    }
    log.call("attack_roll");
}

/// 行230（部分）: 近接攻撃の外形。スコア計算と乱数分岐の骨格を写す。
pub fn va007d4ec0_melee(state: i32, has_target: bool, controller_busy: bool, log: &mut CallLog) {
    if state != 3 || !has_target {
        return;
    }
    if controller_busy {
        return;
    }
    log.call("melee_scores");
}

/// 行233（部分）: 反応状態の外形。タイマー超過分岐と移動分岐の骨格を写す。
pub fn va007d5510_react(state: i32, expired: bool, log: &mut CallLog) {
    if state != 2 {
        return;
    }
    if expired {
        log.call("to_state0");
        return;
    }
    log.call("reaction_step");
}

/// 行234（部分）: 待機状態の外形。
pub fn va007d5780_wait(kind: i32, log: &mut CallLog) {
    if kind != 1 {
        return;
    }
    log.call("wait_step");
}

/// 行235（部分）: 経路要求の外形。経路が使える分岐と代替分岐を写す。
pub fn va007d5860_path(path_ok: bool, log: &mut CallLog) {
    if path_ok {
        log.call("path_route");
    } else {
        log.call("direct_request");
    }
    log.call("submit_request");
}

/// 行236（部分）: 状態3のステップ外形。
pub fn va007d5b00_step(state: i32, log: &mut CallLog) {
    if state != 3 {
        return;
    }
    log.call("ranged_step_state3");
}

/// 行237: 状態3への移行と経路要求の発行。
pub fn va007d5d50_go(log: &mut CallLog) {
    log.call("set_state(3)");
    log.call("build_and_submit");
    log.call("step_state3");
}

/// 行238（部分）: 状態4のステップ外形。
pub fn va007d5e20_step(state: i32, log: &mut CallLog) {
    if state != 4 {
        return;
    }
    log.call("ranged_step_state4");
}

/// 行239（部分）: 手続きの分岐ディスパッチ外形。
pub fn va007d61b0_step(active_state: i32, log: &mut CallLog) {
    if active_state != 0 {
        return;
    }
    log.call("procedure_branch");
}

/// 行240（部分）: メインステップの外形。回避カウンタ、状態ディスパッチ、末尾処理を写す。
pub fn va007d6300_step(state: i32, log: &mut CallLog) {
    log.call("avoid_counter");
    log.call("dispatch_state");
    match state {
        0 => log.call("step_procedure"),
        2 => log.call("step_react"),
        1 => log.call("step_wait"),
        3 => log.call("step_state3"),
        4 => log.call("step_state4"),
        _ => {}
    }
    log.call("finish_step");
}

/// 行251（部分）: 遠隔攻撃の外形。必須物確認と状態機械の骨格のみを写す（本体は巨大）。
pub fn va007d68f0_ranged(has_weapon: bool, has_anim: bool, has_projectile: bool, log: &mut CallLog) {
    if !has_weapon || !has_anim || !has_projectile {
        log.call("fail_missing");
        return;
    }
    log.call("ranged_state_machine");
}

/// 行260（部分）: カバー手続きの外形。存在確認と状態機械の骨格のみを写す（本体は巨大）。
pub fn va007d7bf0_cover(location_exists: bool, log: &mut CallLog) {
    if !location_exists {
        log.call("fail_cover_gone");
        return;
    }
    log.call("cover_state_machine");
}

/// 行270（部分）: 接近手続きの外形。対象なし早期帰還と状態機械の骨格を写す（本体は巨大）。
pub fn va007d91b0_engage(has_target: bool, log: &mut CallLog) {
    if !has_target {
        return;
    }
    log.call("engage_state_machine");
}

/// 行275（部分）: 回避手続きの外形。状態0/1の骨格を写す。
pub fn va007d9f60_evade(state: i32, log: &mut CallLog) {
    match state {
        0 => log.call("evade_setup"),
        1 => log.call("evade_follow"),
        _ => {}
    }
}

/// 行279（部分）: 隠蔽手続きの外形。状態機械の骨格を写す。
pub fn va007da3d0_hide(state: i32, log: &mut CallLog) {
    match state {
        0 => log.call("hide_setup"),
        1 => log.call("hide_move"),
        2 => log.call("hide_wait"),
        _ => {}
    }
}

/// 行292（部分）: 参照の付け替え。基底シームの後、保持参照を再解決する流れを写す。
pub fn va007db060_resolve(log: &mut CallLog) {
    log.call("get_actor");
    log.call("base_resolve_stream");
    log.call("resolve_form");
    log.call("swap_ref");
}

/// 行293（部分）: 移動要求の組み立ての外形。モード分岐と要求構築の骨格を写す（本体は巨大）。
pub fn va007db110_build(log: &mut CallLog) -> bool {
    log.call("build_move_request");
    true
}

/// 行294: 委譲。取得シームの結果を組み立てシームへ渡す。
pub fn va007db5c0_delegate(log: &mut CallLog) -> bool {
    log.call("get_avoid");
    va007db110_build(log)
}

/// 行295（部分）: 移動手続きの外形。状態機械の骨格を写す（本体は巨大）。
pub fn va007db650_move(state: i32, log: &mut CallLog) {
    match state {
        0 => log.call("move_setup"),
        1 | 2 => log.call("move_follow"),
        3 => log.call("move_finish"),
        _ => {}
    }
}

/// 行305（部分）: 探索手続きの外形。状態機械の骨格を写す（本体は巨大）。
pub fn va007dc8b0_search(state: i32, log: &mut CallLog) {
    let _ = state;
    log.call("search_state_machine");
}

/// 行349（部分）: 経路の再評価の外形。ゲート群と解決要求の発行の骨格を写す（本体は巨大）。
pub fn va007de400_reeval(log: &mut CallLog) {
    log.call("reevaluate_path");
}

/// 行353（部分）: 状態の外形。種別分岐の骨格を写す。
pub fn va007def00_step(kind: i32, log: &mut CallLog) {
    if kind == 4 || kind == 9 {
        return;
    }
    if kind != 0 {
        log.call("delegated_step");
        return;
    }
    log.call("local_step");
}

/// 行354（部分）: フラグ設定の外形。引数が偽なら早期処理、真なら間引き判定の骨格を写す。
pub fn va007defe0_set(arg: bool, flagged: &mut bool, counter: &mut i32, log: &mut CallLog) {
    *flagged = arg;
    if !arg {
        log.call("or_flags(2)");
        return;
    }
    log.call("throttled_update");
    *counter += 1;
}

/// 行307（部分）: 武器切替の外形。完了確認、対象の状態確認、切替分岐を写す。
pub fn va007dd5d0_switch(done: bool, anim_state: i32, log: &mut CallLog) {
    if done {
        log.call("set_done");
        return;
    }
    if anim_state != -1 {
        return;
    }
    log.call("switch_weapon_step");
}

/// 行311（部分）: アイテム使用の外形。装備確認と種別分岐を写す。
pub fn va007dd7b0_use(process_kind: i32, log: &mut CallLog) {
    if process_kind == 0 {
        log.call("equip_step");
        return;
    }
    log.call("use_item_step");
}

/// 行313（部分）: デバッグ表示。名称解決の分岐を写す。
pub fn va007dd8c0_debug(animating: bool, has_form: bool, out: &mut Vec<String>) {
    if animating {
        out.push("animating_text".to_string());
    }
    if !has_form {
        return;
    }
    out.push("form_info".to_string());
}

