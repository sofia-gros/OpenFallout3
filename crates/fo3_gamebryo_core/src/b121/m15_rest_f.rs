//! 補完分割モジュール（400行制限のための分割）。

use crate::b121::common::{CallLog, Vec3};

/// 行87（部分）: 照準姿勢の適用。ノードが無ければ帰り、位置を写し、
/// 2つの回転分岐を条件で適用する。
pub fn va007c7730_pose(has_node: bool, arg1: bool, arg2: bool, flag_c0_6: bool, log: &mut CallLog) {
    if !has_node {
        return;
    }
    log.call("copy_aim_pos");
    if arg1 {
        log.call("apply_rotation_a");
    }
    if arg2 && flag_c0_6 {
        log.call("apply_rotation_b");
    }
}

/// 行88: 委譲。対象が準備完了で、条件のどれかが成り立てば命中シームを呼ぶ。
pub fn va007c7870_dispatch(has_actor: bool, ready: bool, active: bool, state_bit0: bool, blocked: bool, log: &mut CallLog) {
    if has_actor && ready {
        if active || !state_bit0 || blocked {
            log.call("apply_hit");
        }
    }
}

/// 行92（部分）: 状態遷移の外形。前状態との比較、状態別の遷移シーム、
/// プロセス差し替えの順序を写す。
pub fn va007c7af0_transition(prev: i32, state: i32, log: &mut CallLog) -> bool {
    if prev == state {
        return true;
    }
    match state {
        0 => {
            log.call("to_state0");
            true
        }
        1 => {
            log.call("to_state1");
            true
        }
        _ => {
            log.call("replace_process");
            true
        }
    }
}

/// 行93: プロセス生成。旧があれば登録解除し、新規プロセスを差し替えて初期化する。
pub fn va007c7c30_create(has_process: bool, log: &mut CallLog) -> bool {
    if has_process {
        log.call("unregister_old");
    }
    log.call("create_process");
    log.call("attach_previous");
    if has_process {
        log.call("destroy_old(1)");
    }
    log.call("register_new(0,0,0,0)");
    log.call("activate(0)");
    log.call("process_ready");
    true
}

/// 行94: プロセス差し替え（種別1）。行93と同形で登録種別だけが違う。
pub fn va007c7d00_create(has_process: bool, log: &mut CallLog) -> bool {
    if has_process {
        log.call("unregister_old");
    }
    log.call("create_process_a");
    log.call("attach_previous");
    log.call("delete_old");
    log.call("register_new(1,0,0,0)");
    true
}

/// 行95: プロセス差し替え（種別2）。
pub fn va007c7dc0_create(has_process: bool, log: &mut CallLog) -> bool {
    if has_process {
        log.call("unregister_old");
    }
    log.call("create_process_b");
    log.call("attach_process");
    log.call("delete_old");
    log.call("register_new(2,0,0,0)");
    true
}

/// 行96: プロセス差し替え（種別3）。
pub fn va007c7e80_create(has_process: bool, log: &mut CallLog) -> bool {
    if has_process {
        log.call("unregister_old");
    }
    log.call("create_process_c");
    log.call("attach_previous");
    log.call("delete_old");
    log.call("register_new(3,0,0,0)");
    true
}

/// 行97: 音データの補完。保持先が空で源があれば ID から解決して3値を写す。
pub fn va007c7f40_fill(dst_empty: bool, has_src: bool, resolved: [i32; 3], dst: &mut [i32; 3]) {
    if dst_empty {
        if has_src {
            *dst = resolved;
        }
    }
}

/// 行98: 音の停止。保持があれば停止し、まだ保持があれば解放する。
pub fn va007c7fa0_stop(held1: bool, held2: bool, log: &mut CallLog) {
    if held1 {
        log.call("sound_stop");
        if held2 {
            log.call("sound_release");
        }
    }
}

/// 行99: 回転の分解と適用。分解シームの3値を2つの適用シームへ渡す。
pub fn va007c7fd0_apply(parts: (f32, f32, f32), log: &mut CallLog) {
    log.call("decompose");
    log.call1("apply_vm", parts.0);
    log.call1("apply_angle", parts.1);
}

/// 行102: 構築。本体の初期値群（行137のリセット値と同系）。
pub fn va007c80a0_ctor(zero_vec: Vec3) -> [f32; 6] {
    let _ = zero_vec;
    [0.0, 1.0, 1.0, 0.0, 0.0, 1.0] // c0,c4,c8,cc,d0,d8 相当の初期値
}

/// 行104（部分）: 終了処理の外形。デバッグ出力、種別分岐、読み込み分岐を写す。
pub fn va007c8650_finish(kind: u32, loaded: bool, log: &mut CallLog) {
    log.call("debug_names");
    if kind == 0x3e {
        log.call("special_finish");
    }
    if loaded {
        log.call("loaded_finish(1)");
    } else {
        log.call("unloaded_finish");
    }
}

/// 行106（部分）: 姿勢の再適用。フラグ消去、ノード取得、拡大・位置・回転の適用順序を写す。
pub fn va007c8790_pose(has_node: bool, log: &mut CallLog) {
    log.call("set_flag(0)");
    if !has_node {
        return;
    }
    log.call("set_scale(1)");
    log.call("copy_pos");
    log.call("copy_rot");
    log.call("attach_check");
}

/// 行107（部分）: 読み込み後の配置。複数ゲートを通過したら配置シーム列を呼ぶ。
pub fn va007c8890_place(bit3: bool, bit2: bool, loaded: bool, has_node: bool, log: &mut CallLog) {
    if bit3 || !bit2 {
        return;
    }
    if !loaded {
        return;
    }
    if !has_node {
        return;
    }
    log.call("place_node");
}

/// 行108（部分）: 移動適用。旧位置と新位置の差を保持し、その長さを加算する。
pub fn va007c89a0_move(old: Vec3, new: Vec3, accum: &mut f32, log: &mut CallLog) -> Vec3 {
    log.call("apply_move_value");
    let delta = new.sub(old);
    *accum += delta.length();
    delta
}

/// 行109: コピー構築。17フィールドを順に写す。
pub fn va007c8a50_copy(dst: &mut [i32; 17], src: &[i32; 17]) {
    *dst = *src;
}

/// 行111（部分）: 衝撃の適用。参照ゲート群を通過し、種別が6以上なら帰り、
/// 衝撃ベクトルを正規化して適用シームを呼ぶ。
pub fn va007c8be0_impulse(kind: i32, body_type: u32, r: f32, imp: Vec3, pt: Vec3, log: &mut CallLog) {
    if kind != 1 {
        return;
    }
    if body_type >= 6 {
        return;
    }
    if r == 0.0 {
        return;
    }
    let len = imp.length();
    let mut n = imp;
    if len > 0.0 {
        n = imp.scale(1.0 / len);
    }
    log.0.push(format!("apply_impulse({:?},{:?})", n.scale(r), pt));
}

/// 行112（部分）: 所有者通知の判定。フォームのフラグ、名前長、所有者の状態を順に確認する。
pub fn va007c8dc0_notify(flag60_3: bool, name_len: usize, has_owner: bool, owner_blocked_a: bool, owner_blocked_b: bool, actor_special: bool, log: &mut CallLog) {
    if !flag60_3 {
        return;
    }
    if name_len == 0 {
        return;
    }
    if !has_owner {
        return;
    }
    if owner_blocked_a || owner_blocked_b {
        return;
    }
    if actor_special {
        return;
    }
    log.call("bind_owner");
}

/// 行113（部分）: 対象探索の外形。範囲の二乗、候補走査、予備候補の確率判定を写す。
pub fn va007c8e70_search(range: f32, mult_const: f32, has_m3c: bool, m3c_bit0: bool, log: &mut CallLog) -> bool {
    let mut r = range;
    if has_m3c && !m3c_bit0 {
        r *= mult_const;
    }
    let _range_sq = r * r;
    log.call("scan_candidates");
    false
}

/// 行114: 子の取り付け。ノードが無く、基底の保持物が無く、無効でなければ取り付ける。
pub fn va007c91a0_attach(has_node: bool, has_base_item: bool, disabled: bool, log: &mut CallLog) {
    if !has_node {
        return;
    }
    if !has_base_item || disabled {
        return;
    }
    log.call("attach_child");
}

/// 行117（部分）: 終了可否の判定の外形。基底フラグと状態の確認、音の停止、
/// 通知分岐、結果 true の設定順序を写す。
pub fn va007c9290_judge(flag60_5: bool, flag_c0_9: bool, skip: bool, log: &mut CallLog) -> bool {
    let mut result = false;
    if flag60_5 && !flag_c0_9 {
        log.call("stop_action_sound");
        if !skip {
            log.call("show_text");
        }
        log.call("or_flags(0x200)");
        log.call("resolve_allowed");
        if !skip {
            log.call("notify_kill");
        }
        result = true;
    }
    result
}

