//! B106: 死亡通知/初期化/対象決定の行 (台帳 G018)。
//! テストの期待値は台帳トレースだけから先に決めた。


/// VA 0070d7d0 の中核 (部分着地): 死亡通知の理由コード。
/// 所有者がプレイヤーでフラグ 0x20000 があれば理由 1、
/// 引数のアクターがプレイヤーでフラグ 0x4000 があれば理由 2、
/// それ以外は理由 0 (通知なし)。種別 0x1a の通知はシーム。
pub fn death_notify_reason(flags: u32, owner_is_player: bool, arg_is_player: bool) -> i32 {
    if owner_is_player && (flags & 0x20000) != 0 {
        1
    } else if arg_is_player && (flags & 0x4000) != 0 {
        2
    } else {
        0
    }
}

/// VA 00710360 の本体骨格 (部分着地): フォーム由来の初期化。
/// 割り当て順序はトレースどおりで、詳細はシーム。
pub fn form_init_order(ops: &mut Vec<&'static str>) {
    ops.push("base_700230_style");
    ops.push("flags_from_form");
    ops.push("levels_from_form");
    ops.push("av_base_from_form");
    ops.push("copy_forms");
    ops.push("compute_av");
    ops.push("faction_setup");
    ops.push("equipment_setup");
    ops.push("refresh_flags");
}

/// VA 00719e10 の入口 (部分着地): プロセス変更の対象決定。
/// 入力アクターがある場合はその v5c 対象、無ければ自分。
pub fn process_change_target(has_input: bool) -> &'static str {
    if has_input {
        "input_target"
    } else {
        "self"
    }
}

/// VA 0071e150 の入口ゲート (部分着地): 対象が無い/無効なら
/// 戻り、キュー有効ならキューへ回す。
pub fn hit_apply2_route(target_valid: bool, queue_on: bool) -> &'static str {
    if !target_valid {
        "return"
    } else if queue_on {
        "queue"
    } else {
        "apply"
    }
}

/// VA 00703b50: 戦闘対象リストの有無判定。
/// リストが無い、または (次が無くデータも無い) 場合は false。
/// 現在オブジェクトのフォーム種別が 0x22/0x23 なら false。
/// それ以外は true。
pub fn has_combat_list(list: Option<(bool, bool)>, current_form_type: Option<u32>) -> bool {
    let Some((has_next, has_data)) = list else {
        return false;
    };
    if !has_next && !has_data {
        return false;
    }
    if let Some(t) = current_form_type {
        if t == 0x22 || t == 0x23 {
            return false;
        }
    }
    true
}

/// VA 0070cc70 の入口分岐 (部分着地): 入力レコードの処理経路。
/// process が無ければ何もしない。context が未設定なら解決する。
/// 種別が 0x1a..0x1c の範囲外でモードが 0 でない場合に限り
/// 再選択/リセット分岐へ進む。
pub fn input_record_route(
    has_process: bool,
    context_unset: bool,
    record_type: u32,
    mode: i32,
    procedure_type: Option<u32>,
    ops: &mut Vec<&'static str>,
) {
    if !has_process {
        return;
    }
    if context_unset {
        ops.push("resolve_context");
    }
    if record_type != 0x1c && record_type != 0x1b && record_type != 0x1a && mode != 0 {
        let special = (record_type == 0x15 || record_type == 0x1c) && mode == 4;
        if !special {
            let proc_ok = procedure_type.map(|t| t <= 0x14).unwrap_or(true);
            if mode != 4 && mode != 9 && proc_ok {
                ops.push("reselect_706310");
            } else {
                ops.push("reset40c");
            }
        }
    }
    ops.push("apply_record");
}

/// VA 00710e20 の入口ゲート (部分着地): 攻撃犯罪の通知。
/// 攻撃者がプレイヤーでなければ戻り、v200 でも戻る。
/// 自分と攻撃者の両方が有効アイテム持ちなら戻り、
/// 攻撃者の v193 でも戻る。
pub fn attack_crime_gate(
    attacker_is_player: bool,
    v200: bool,
    self_enabled: bool,
    attacker_enabled: bool,
    attacker_v193: bool,
) -> bool {
    if !attacker_is_player {
        return false;
    }
    if v200 {
        return false;
    }
    if self_enabled && attacker_enabled {
        return false;
    }
    if attacker_v193 {
        return false;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn combat_list_rules() {
        assert!(!has_combat_list(None, None));
        assert!(!has_combat_list(Some((false, false)), None));
        assert!(has_combat_list(Some((true, false)), None));
        assert!(has_combat_list(Some((false, true)), Some(0x10)));
        assert!(!has_combat_list(Some((true, true)), Some(0x22)));
        assert!(!has_combat_list(Some((true, true)), Some(0x23)));
    }

    #[test]
    fn input_record_routes() {
        let mut ops = vec![];
        input_record_route(false, false, 0x10, 1, None, &mut ops);
        assert!(ops.is_empty());
        let mut ops2 = vec![];
        input_record_route(true, true, 0x10, 1, Some(0x10), &mut ops2);
        assert_eq!(ops2, vec!["resolve_context", "reselect_706310", "apply_record"]);
        let mut ops3 = vec![];
        input_record_route(true, false, 0x1a, 1, None, &mut ops3);
        assert_eq!(ops3, vec!["apply_record"]);
        let mut ops4 = vec![];
        input_record_route(true, false, 0x10, 4, None, &mut ops4);
        assert_eq!(ops4, vec!["reset40c", "apply_record"]);
    }

    #[test]
    fn attack_crime_gates() {
        assert!(!attack_crime_gate(false, false, false, false, false));
        assert!(!attack_crime_gate(true, true, false, false, false));
        assert!(!attack_crime_gate(true, false, true, true, false));
        assert!(attack_crime_gate(true, false, true, false, false));
        assert!(!attack_crime_gate(true, false, false, false, true));
    }

#[test]
    fn death_notify_reasons() {
        assert_eq!(death_notify_reason(0x20000, true, false), 1);
        assert_eq!(death_notify_reason(0x4000, false, true), 2);
        assert_eq!(death_notify_reason(0x20000, false, true), 0);
        assert_eq!(death_notify_reason(0, true, true), 0);
        assert_eq!(process_change_target(true), "input_target");
        assert_eq!(process_change_target(false), "self");
        assert_eq!(hit_apply2_route(false, true), "return");
        assert_eq!(hit_apply2_route(true, true), "queue");
        assert_eq!(hit_apply2_route(true, false), "apply");
    }
}
