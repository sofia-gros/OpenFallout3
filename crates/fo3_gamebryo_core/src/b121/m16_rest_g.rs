//! 補完分割モジュール（400行制限のための分割）。

use crate::b121::common::CallLog;

/// 行280: デバッグ表示。モード別の文言。
pub fn va007da7c0_debug(mode: i32, elapsed: f32, duration: f32, out: &mut Vec<String>) {
    match mode {
        2 => {
            out.push("HIDING".to_string());
            out.push(format!("Hiding Timer: {:.2}/{:.2}", elapsed, duration));
        }
        1 => out.push("MOVING_TO_COVER".to_string()),
        0 => out.push("INITIALIZING".to_string()),
        _ => {}
    }
}

/// 行281（部分）: 状態別の後始末。関連対象の後始末/基底処理/文脈適用の順序を写す。
pub fn va007da850_refresh(state: i32, mode: i32, flag: bool, log: &mut CallLog) {
    if state == 1 || state == 2 {
        if mode != 2 {
            log.call("related_stop");
        }
    } else if state == 3 {
        log.call("finish_proc");
    }
    log.call("base_refresh");
    if flag {
        log.call("context_apply");
    }
}

/// 行291: 保存列。基底保存→値→2つの部分→4値→3つの部分→位置→フラグ→派生フラグ。
pub fn va007daf90_save_ops() -> Vec<&'static str> {
    vec!["base_save", "write(m10,4,0)", "save_part14", "save_part24", "write(m34,4,0)", "write_ref(m38,0)", "write(m3c,4,0)", "write(m60,4,0)", "save_part64", "save_part40", "save_part6c", "save_part74", "write(m48,12,0)", "write(m54,1,0)", "write(m5c_derived,1,0)"]
}

/// 行298（部分）: 後始末。スロットの対象を外し、後始末シーム群を条件で呼ぶ。
pub fn va007dc2c0_cleanup(slot_matches: bool, kind: i32, has_slot: bool, has_unk3c: bool, log: &mut CallLog) {
    if slot_matches {
        log.call("clear_slot_target");
    }
    log.call("actor_stop");
    log.call("finish_proc");
    if kind == 5 || kind == 4 {
        log.call("actor_open");
    }
    if kind == 2 && has_slot && has_unk3c {
        log.call("slot_apply");
    }
}

/// 行300: 保存列（行258と同系の別レコード）。
pub fn va007dc350_save_ops() -> Vec<&'static str> {
    vec!["base_save", "write(m10,4,0)", "save_part2c", "save_timer1c", "save_timer14", "save_timer24", "write_ref(m3c,0)"]
}

/// 行301: 読込列。
pub fn va007dc3b0_load_ops() -> Vec<&'static str> {
    vec!["base_load", "read(field10,4)", "load_point2c", "load_timer1c", "load_timer14", "load_timer24", "read_ref(form3c)"]
}

/// 行308: 保存列。基底保存→武器参照→フラグ。
pub fn va007dd710_save_ops() -> Vec<&'static str> {
    vec!["base_save", "write_ref(weapon,0)", "write(flag,1,0)"]
}

/// 行309: 読込列。基底読込→武器解決→値。
pub fn va007dd740_load_ops() -> Vec<&'static str> {
    vec!["base_load", "resolve_weapon", "read(value14,1)"]
}

/// 行312: 読込列。基底読込→参照解決→状態。
pub fn va007dd870_load_ops() -> Vec<&'static str> {
    vec!["base_load", "resolve_weapon_cast", "read(state,1)"]
}

/// 行331（部分）: 対象の移動適用の外形。分岐で委譲先を切り替え、位置適用と
/// セル照合、成否の分岐を写す。
pub fn va007ddbc0_move(use_alt_path: bool, has_cell: bool, cell_changed: bool, special: bool, log: &mut CallLog) -> bool {
    if use_alt_path {
        log.call("alt_move_a");
        log.call("alt_move_b");
    } else {
        log.call("actor_move");
    }
    log.call("apply_pos");
    if has_cell {
        if cell_changed {
            log.call("cell_changed");
        }
        if special {
            return true;
        }
        return false;
    }
    true
}

/// 行339（部分）: 入力の集約。2系統の入力源から速度とフラグを集め、
/// フラグ補正を順に適用して保持する流れを写す。
pub fn va007ddee0_input(
    use_primary: bool,
    primary_flags: u32,
    input_flags: u32,
    moved_in: bool,
    held_flags: &mut u32,
    log: &mut CallLog,
) -> bool {
    let mut flags;
    let mut moved = false;
    if use_primary {
        flags = primary_flags;
        log.call("read_primary_velocity");
        moved = true;
    } else {
        flags = input_flags;
        if moved_in {
            moved = true;
        }
    }
    if flags & 0x200 != 0 {
        flags = (flags & !0x200) | 0x100;
    }
    if flags & 0x400 != 0 {
        flags &= !0x400;
    }
    *held_flags = flags;
    log.call("store_input");
    moved
}

/// 行357（部分）: 状態の後片付け。状態を 0 にし、更新シーム、2参照の解放、
/// 資源の再作成、末尾フラグ操作の順序を写す。
pub fn va007df4d0_clear(clear_pending: bool, pending: &mut bool, log: &mut CallLog) {
    log.call("update");
    log.call("release_first");
    if *pending {
        log.call("create_resource");
        if clear_pending {
            *pending = false;
        }
    }
    log.call("release_second");
    log.call("set_state_byte(0)");
    log.call("or_control_flag(2)");
}

/// 行358（部分）: 開始判定。後片付けの後、条件で即座に開始するか、
/// 保持物を生成して開始シームを試すかを写す。
pub fn va007df5a0_start(ok: bool, special: bool, start_ok: bool, state: &mut i32, log: &mut CallLog) -> bool {
    log.call("clear_state(1)");
    if ok {
        if !special {
            *state = 6;
            log.call("actor_apply");
            return true;
        }
    }
    if !ok {
        *state = 6;
        return true;
    }
    log.call("ensure_mover");
    if start_ok {
        *state = 4;
        return true;
    }
    *state = 6;
    false
}

/// 行361（部分）: 有効化処理の外形。ゲート、資源確保、適用試行、失敗時の処理を写す。
pub fn va007df860_enable(enabled: bool, has_subject: bool, subject_is_los: bool, subject_blocked: bool, has_resource: bool, apply_ok: bool, log: &mut CallLog) {
    if !enabled || !has_subject {
        return;
    }
    let skip = subject_is_los && !subject_blocked;
    if !has_resource {
        log.call("create_resource");
    }
    if !skip && apply_ok {
        return;
    }
    log.call("path_update(true)");
}

/// 行364（部分）: 経路要求の受付。近接判定で即座に開始できる分岐と、
/// 種別ディスパッチ、担当への取り付け、成功/失敗の分岐を写す。
pub fn va007dfb70_accept(kind: i32, close_enough: bool, speed_changed: bool, above: bool, start_ok: bool, manager_query: bool, log: &mut CallLog) -> bool {
    log.call("prepare_request");
    log.call("clear_state(0)");
    if close_enough {
        log.call("normalize_mode(1)");
        if speed_changed != above {
            return start_ok;
        }
        return true;
    }
    match kind {
        0 | 3 | 4 | 5 | 6 | 7 | 8 => log.call("create_typed_request"),
        _ => {}
    }
    log.call("attach_manager");
    if manager_query {
        log.call("start_with_manager");
    }
    log.call("finalize_request");
    false
}

/// 行241: ダミー。空の本体。
pub fn va007d6500_dummy() {}

/// 行246相当は本バンドルに存在しない（行番号は台帳の欠番）。

/// 行264: 後始末。基底シーム、対象の後始末、基底処理の順。
pub fn va007d8880_cleanup(log: &mut CallLog) {
    log.call("base_refresh");
    log.call("actor_stop");
    log.call("finish_proc");
}

/// 行290（部分）: デバッグ表示。状態名と目的地・対象・タイマーの表示順序を写す。
pub fn va007dace0_debug(state: i32, has_target: bool, dest_timer_set: bool, out: &mut Vec<String>) {
    match state {
        0 => out.push("INITIALIZING".to_string()),
        1 => out.push("MOVING".to_string()),
        2 => {
            out.push("MOVING_USING_COVER".to_string());
            out.push("cover_timer".to_string());
        }
        3 => {
            out.push("HIDING_BEHIND_COVER".to_string());
            out.push("hide_timer".to_string());
            out.push("cover_timer".to_string());
        }
        _ => {}
    }
    out.push("destination".to_string());
    if has_target {
        out.push("target".to_string());
    }
    if dest_timer_set {
        out.push("dest_timer".to_string());
    }
}

