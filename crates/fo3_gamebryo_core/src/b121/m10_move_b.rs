//! 007ddbc0〜007dfb70 区間: 移動状態の述語群と保存/読込列の下書き。

use crate::b121::common::{CallLog, Vec3};

/// 行332: 状態述語。a10 が 0 なら 0、3条件のどれかが成り立てば 1、他は 0。
pub fn va007ddc70_pred(a10: i32, a18: i32, a1c: i32, a28: i32) -> i8 {
    if a10 == 0 {
        return 0;
    }
    if a18 == -1 || a1c == -1 || a28 != 0 {
        return 1;
    }
    0
}

/// 行334: 複合述語。4条件がそろえば内部述語シームの結果、他は true。
pub fn va007dddb0_pred(unk24: i32, unk20_present: bool, unk20_10: i32, unk18: i32, unk1c: i32, unk28: i32, seam_pred: bool) -> bool {
    if unk24 != 0 && unk20_present && unk20_10 != 0 && (unk18 == -1 || unk1c == -1 || unk28 != 0) {
        return seam_pred;
    }
    true
}

/// 行335: 仮想状態の照会。3条件がそろえば照会シーム、他は false。
pub fn va007dddf0_query(has_interface: bool, has_state: bool, enabled: bool, first: i32, second: i32, last: i32, seam_query: bool) -> bool {
    if has_interface && has_state && enabled && (first == -1 || second == -1 || last != 0) {
        return seam_query;
    }
    false
}

/// 行336: 述語。保持連鎖の条件がそろえば内部述語シーム、他は false（行334とは既定値が逆）。
pub fn va007dde30_pred(has_p: bool, p10: i32, p18: i32, p1c: i32, p28: i32, seam_pred: bool) -> bool {
    if has_p && p10 != 0 {
        if p18 == -1 || p1c == -1 || p28 != 0 {
            return seam_pred;
        }
    }
    false
}

/// 行337: 可否述語。unk74 があれば false。状態が 6/7 でなければ内部チェックで
/// false になり得て、状態4でも false。それ以外は true。
pub fn va007dde60_ok(unk74: bool, state: i32, has_unk20: bool, inner_pred: bool) -> bool {
    if unk74 {
        return false;
    }
    if state != 6 && state != 7 {
        if has_unk20 && inner_pred {
            return false;
        }
        if state == 4 {
            return false;
        }
    }
    true
}

/// 行338: 可否述語。unk71 が 0 のときだけ、状態4・unk74・内部条件の順で true になり得る。
pub fn va007ddea0_ok(unk71: i32, unk6c: i32, unk74: i32, has_unk20: bool, inner_pred: bool, unk70: i32) -> bool {
    if unk71 == 0 {
        if unk6c == 4 {
            return true;
        }
        if unk74 != 0 {
            return true;
        }
        if has_unk20 && inner_pred && unk70 == 0 {
            return true;
        }
    }
    false
}

/// 行340: フラグ振り分け。上位バイト側は保持を確保してから合成し、
/// 下位側は上位を保って合成する。
pub fn va007de110_flags(unk34: &mut u32, flags: u32, has_object: bool, log: &mut CallLog) {
    if flags & 0xff00 != 0 {
        if !has_object {
            log.call("create_mover");
        }
        *unk34 = (*unk34 & 0xf) | (flags & 0xff00);
    }
    if flags & 0xf != 0 {
        *unk34 = (*unk34 & 0xff00) | (flags & 0xf);
    }
}

/// 行341: 位置の取得。2保持があれば委譲シーム、無ければ第3保持の位置を写す。
pub fn va007de1c0_pos(a20: bool, a24: bool, delegated: Vec3, fallback: Vec3, out: &mut Vec3, log: &mut CallLog) {
    if a20 && a24 {
        log.call("delegate_pos");
        *out = delegated;
        return;
    }
    *out = fallback;
}

/// 行342: 委譲述語。2保持があれば委譲シームの結果、無ければ 0。
pub fn va007de210_pred(a20: bool, a24: bool, delegated: i8, a: i32, b: i32, log: &mut CallLog) -> i8 {
    if a20 && a24 {
        log.0.push(format!("delegate_pred({},{})", a, b));
        return delegated;
    }
    0
}

/// 行343: 位置の設定。位置を写し活性を立て、条件がそろえば保持を生成する。
pub fn va007de230_set(position: &mut Vec3, active: &mut i32, value: Vec3, actor_process_level: bool, has_object: bool, log: &mut CallLog) {
    *position = value;
    *active = 1;
    if !actor_process_level && !has_object {
        log.call("create_mover");
    }
}

/// 行344: 原点ビットのコピー。原点シーム値の3ワードを写し、バイトを 0 にする。
pub fn va007de2e0_zero(zero_bits: [i32; 3], out: &mut [i32; 3], byte73: &mut u8) {
    *out = zero_bits;
    *byte73 = 0;
}

/// 行347: 状態述語。保持連鎖の条件がそろえば 1、他は 0（行332の別形）。
pub fn va007de3b0_pred(has_p: bool, a10: i32, a18: i32, a1c: i32, a28: i32) -> i8 {
    if has_p && a10 != 0 && (a18 == -1 || a1c == -1 || a28 != 0) {
        return 1;
    }
    0
}

/// 行348: 述語。保持があり、そのフラグがあれば 1。
pub fn va007de3e0_pred(has_p: bool, flag_b: bool) -> i8 {
    if has_p && flag_b {
        return 1;
    }
    0
}

/// 行345: 末尾要素の取り出し。状態の条件がそろえば、末尾要素の3値を写して true。
pub fn va007de300_last(has_state: bool, count: usize, first: i32, second: i32, flag: i32, last: Option<(f32, f32, f32)>, out: &mut Vec3) -> bool {
    if has_state && count != 0 {
        if first == -1 || second == -1 || flag != 0 {
            if let Some((x, y, z)) = last {
                *out = Vec3::new(x, y, z);
                return true;
            }
        }
    }
    false
}

/// 行346: 追跡末尾の取り出し。追跡が無く空なら false、条件が逆転していれば false、
/// 末尾があれば変換シームを呼んで true。
pub fn va007de360_last(has_track: bool, empty: bool, unk18: i32, unk1c: i32, unk28: bool, has_last: bool, log: &mut CallLog) -> bool {
    if !has_track || empty {
        return false;
    }
    if unk18 != -1 && unk1c != -1 && !unk28 {
        return false;
    }
    if !has_last {
        return false;
    }
    log.call("convert_last");
    true
}

/// 行333: 経路要求の組み立て。位置を作り、要求へ開始・終了・半径・対象・
/// 2つのプロジェクト値を順に設定する。半径が 0 以下なら 25.0 を使う。
pub fn va007ddc90_setup(radius: f32, actor_is_proj_owner: bool, log: &mut CallLog) {
    log.call("make_location");
    log.call("request_init");
    log.call("request_set_end");
    if radius <= 0.0 {
        log.call("request_set_radius(25.0)");
    } else {
        log.0.push(format!("request_set_radius({})", radius));
    }
    log.call("request_set_target");
    if actor_is_proj_owner {
        log.call("request_set98_from_proj");
    }
    log.call("request_set9d_from_proj");
    log.call("request_set9e_from_proj");
}

/// 行350: 移動状態の保存列。経過時間は現在時刻シーム値から保持時刻を引いて書く。
pub fn va007de880_save_ops(now: u32, timestamp: u32, has_request: bool, has_path: bool, handler_kind: i32) -> Vec<String> {
    let mut v: Vec<String> = [
        "write(movement40,2,0)", "write(movement42,2,0)", "write(pathing_failed,1,0)",
        "write(movement34,4,0)", "write(force_move_mode,1,0)", "write(movement38,4,0)",
        "write(stop_next_update,1,0)", "write(face_target,1,0)", "write(look_at_point,12,0)",
        "write(cached_move_delta,12,0)", "write(movement3c,4,0)", "write(waiting_for_path,1,0)",
        "write(process_level_changed,1,0)", "write(valid_delta,1,0)", "write(in_dialog,1,0)",
        "write(field78,1,0)", "write(state,4,0)",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    v.push(format!("write(elapsed={},4,0)", now.wrapping_sub(timestamp)));
    v.push("write(field84,4,0)".into());
    v.push("save_location".into());
    v.push("write_ref(reference,0)".into());
    let mut flags = 0u32;
    if has_request {
        flags |= 1;
    }
    if has_path {
        flags |= 2;
    }
    if handler_kind != 0 {
        flags |= if handler_kind > 0 { 8 } else { 4 };
    }
    v.push(format!("write(flags={},1,0)", flags));
    if has_request {
        v.push("write(request_type,1,0)".into());
        v.push("save_request".into());
    }
    if has_path {
        v.push("save_path".into());
    }
    if handler_kind != 0 {
        v.push("save_handler".into());
    }
    v
}

/// 行351: 移動状態の読込列（版分岐つき）。陳腐化フラグで要求/経路/担当を再構築する。
pub fn va007dea70_load_ops(version: u32, stale_flags: u8, path_stale_bad: bool) -> Vec<String> {
    let mut v: Vec<String> = [
        "read(movement40,2)", "read(movement42,2)", "read(pathing_failed,1)",
        "read(movement34,4)", "read(force_move_mode,1)", "read(movement38,4)",
        "read(stop_next_update,1)", "read(face_target,1)", "read(look_at_point,12)",
        "read(cached_move_delta,12)", "read(movement3c,4)", "read(waiting_for_path,1)",
        "read(process_level_changed,1)", "read(valid_delta,1)", "read(in_dialog,1)",
        "read(field78,1)", "read(state,4)",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    if version >= 14 {
        v.push("read(saved_time,4)".into());
        v.push("adjust_timestamp".into());
        v.push("read(field84,4)".into());
    }
    if version >= 7 {
        v.push("load_location".into());
    }
    v.push("read_ref(reference)".into());
    v.push("read(stale_flags,1)".into());
    if stale_flags & 1 != 0 {
        v.push("read(request_kind,1)".into());
        v.push("create_request".into());
        v.push("load_request".into());
    }
    if stale_flags & 2 != 0 {
        v.push("create_solution".into());
        v.push("load_solution".into());
        if path_stale_bad {
            v.push("mark_pathing_failed(state=7)".into());
        }
    }
    if stale_flags & 4 != 0 {
        v.push("create_handler_a".into());
    } else if stale_flags & 8 != 0 {
        v.push("create_handler_b".into());
    }
    if stale_flags & 0xc != 0 {
        v.push("load_handler".into());
    }
    v
}

/// 行352: 読込時の伝播。担当がいれば読み、第一要求があれば位置設定と種別分岐を行う。
pub fn va007dee10_load(has_handler: bool, has_first: bool, first_type: i32, has_controller: bool, has_group: bool, log: &mut CallLog) {
    if has_handler {
        log.call("handler_load");
    }
    if has_first {
        log.call("first_set_location");
        if first_type == 5 && has_controller && has_group {
            log.call("first_bind_graph");
        }
        log.call("first_load");
    }
}

/// 行355: 構築。原点2つと引数を置き、3参照を消去し、フラグ群を初期化する。
pub fn va007df2a0_ctor(arg0: i32, zero_vec: Vec3) -> (Vec3, Vec3, i32, u32, i32, i32) {
    (zero_vec, zero_vec, arg0, 0x101, 0xffff, 0xffff)
}

/// 行356: 状態リセット。状態を6にし、2リストを消去し、所有物があれば破棄、
/// 保留があれば資源を設定して落とし、更新シームを呼ぶ。
pub fn va007df400_reset(state: &mut i32, has_owned: bool, pending: &mut bool, log: &mut CallLog) {
    *state = 6;
    log.call("clear_a");
    log.call("clear_b");
    if has_owned {
        log.call("destroy_owned");
    }
    if *pending {
        log.call("set_new_resource");
        *pending = false;
    }
    log.call("update");
}

/// 行359: 状態の再評価。状態が6でなければ対象の照会で6へ戻し得て、汚れを立てる。
pub fn va007df740_refresh(state: &mut i32, has_subject: bool, subject_query: bool, dirty: &mut bool, active: &mut bool, flags: &mut u32) {
    if *state != 6 {
        if has_subject && !subject_query {
            *state = 6;
        }
        *dirty = true;
    }
    if *active {
        *dirty = true;
    }
    *active = false;
    *flags |= 2;
}

/// 行360: モードの正規化。範囲外なら6へ戻し、カウンタを消し、条件で対象を止め、
/// 保留があれば資源を新規作成し、フラグを立てる。
pub fn va007df780_normalize(mode: &mut i32, unk74: &mut bool, has_target: bool, stop: bool, flags: &mut u32, log: &mut CallLog) {
    if *mode < 7 || *mode > 8 {
        *mode = 6;
    }
    if has_target && stop {
        log.call("target_stop");
    }
    if *unk74 {
        log.call("create_resource");
        *unk74 = false;
    }
    *flags |= 2;
}

/// 行362: 全リセット。資源・参照・保持物の順に片付け、多数のフラグと値を初期化する。
pub fn va007df970_reset(enabled: &mut bool, log: &mut CallLog) -> (i32, u32, u32) {
    if *enabled {
        log.call("set_new_resource");
    }
    log.call("clear_field6c");
    log.call("set_ref1c(0)");
    log.call("set_ref20(0)");
    log.call("delete_obj24");
    log.call("barrier");
    log.call("barrier");
    log.call("barrier");
    *enabled = false;
    (0x101, 0xffff, 0xffff)
}

#[cfg(test)]
#[path = "m10_move_b_tests.rs"]
mod tests;
