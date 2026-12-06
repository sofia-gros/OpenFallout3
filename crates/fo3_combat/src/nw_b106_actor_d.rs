//! B106: アクター行動行 (台帳 G018, 残部) の部分着地下書き。
//! 大規模な行は入口ゲートと主要な呼び出し順序のみを実装し、
//! 残りは op ログのシームへ分離する (理由は行別表に記録)。
//! テストの期待値は台帳トレースだけから先に決めた。

/// VA 00701460 の入口ゲート: ref が無い、または ref が処理中で
/// 対象外なら何もしない。
pub fn push_gate(has_ref: bool, ref_busy: bool, ref_flagged: bool) -> bool {
    if !has_ref {
        return false;
    }
    if ref_busy && !ref_flagged {
        return false;
    }
    true
}

/// VA 00702640 の入口ゲート: プレイヤーでプロセスがあり
/// 現在アイテムが準備完了のときだけ進む。
pub fn weapon_display_gate(is_player: bool, has_process: bool, has_current: bool, ready: bool) -> bool {
    is_player && has_process && has_current && ready
}

/// VA 00703810 の中核 (部分着地): 対象解決の分岐。
/// プレイヤーでなければ vtable 経由、プレイヤーなら TLS か
/// メンバ経由で対象を得る。
pub fn resolve_target_path(is_player: bool, is_tls_current: bool) -> &'static str {
    if !is_player {
        "vtable116"
    } else if is_tls_current {
        "tls248"
    } else {
        "member5c"
    }
}

/// VA 007041b0 の後段ゲート: allow が立ち、対象がプレイヤーに
/// 近い場合のみ移動処理へ進む (距離比較はシーム)。
pub fn move_proceed(allow: bool, near_player: bool) -> bool {
    allow && near_player
}

/// VA 007045c0 の入口 (部分着地): process とその状態がある場合
/// のみ本体へ進む。本体は巨大なため op ログで骨格を示す。
pub fn process_swap_gate(has_process: bool, state_nonzero: bool) -> bool {
    has_process && state_nonzero
}

/// VA 00704fd0 の入口 (部分着地): 時間の決定。
/// fTime が 0 で更新印が無い場合、モード 4 かつカメラ対象なら
/// base*scale、それ以外は base を使う。
pub fn update_delta(elapsed: f32, no_update: bool, mode: i32, is_camera_target: bool, base: f32, scale: f32) -> f32 {
    let mut t = elapsed;
    if t == 0.0 && !no_update {
        if mode == 4 && is_camera_target {
            t = base * scale;
        } else {
            t = base;
        }
    }
    t
}

/// VA 00706450 の入口ゲート: グローバル禁止印があれば即戻る。
pub fn particle_gate(global_block: bool) -> bool {
    !global_block
}

/// VA 007084f0 の入口 (部分着地): 戦闘アラーム停止の条件。
pub fn alarm_stop_gate(v304: bool, player_has_target: bool, has_f8: bool, target_is_player: bool) -> bool {
    v304 && player_has_target && has_f8 && target_is_player
}

/// VA 00708bf0 の入口ゲート列 (部分着地):
/// プレイヤー本人は false、ベースが無ければ false、
/// フォームフラグ bit30 が立てば false。
pub fn guard_gate(is_player: bool, has_base: bool, form_flag30: bool) -> bool {
    if is_player {
        return false;
    }
    if !has_base {
        return false;
    }
    if form_flag30 {
        return false;
    }
    true
}

/// VA 00709630 の入口 (部分着地): v22c(1) なら即戻る。
/// 非アクティブ化の場合はフラグを立てて時間印を書き戻る。
pub fn set_active_route(v22c1: bool, active: bool) -> &'static str {
    if v22c1 {
        "return"
    } else if !active {
        "deactivate"
    } else {
        "activate"
    }
}

/// VA 00709f00 の入口 (部分着地): ノードが無ければ何もしない。
pub fn refresh_gate(has_node: bool) -> bool {
    has_node
}

/// VA 0070a070 の 1 アクター分のスキップ判定 (部分着地):
/// 死亡、無効フラグ、状態インデックス条件、プレイヤー多重、
/// フォロワー条件のいずれかで continue する。
pub fn place_skip(
    dead: bool,
    disabled_flag: bool,
    status_blocked: bool,
    player_flagged: bool,
    follower_blocked: bool,
    has_process: bool,
) -> bool {
    if dead {
        return true;
    }
    if disabled_flag {
        return true;
    }
    if status_blocked {
        return true;
    }
    if player_flagged {
        return true;
    }
    if follower_blocked {
        return true;
    }
    !has_process
}

/// VA 0070a7a0 の入口ゲート: 追加リストと対象が無ければ戻る。
pub fn scatter_gate(has_extra: bool, has_root: bool) -> bool {
    has_extra && has_root
}

/// VA 0070d300 の入口ゲート: 無効化されているか初回印が
/// 無ければ何もしない。
pub fn ai_tick_gate(disabled: bool, first_flag: bool) -> bool {
    !disabled && first_flag
}

/// VA 0070dd00 の入口 (部分着地): 対象データの取得経路。
pub fn biped_data_path(is_player: bool) -> &'static str {
    if is_player {
        "player_biped"
    } else {
        "own_data"
    }
}

/// VA 00710140 の後段 (部分着地): フォーム種別 0x12 の有無で
/// hasFormType を決める。
pub fn form_type_flag(form_type: Option<u32>) -> bool {
    form_type == Some(0x12)
}

/// VA 00710360 の入口 (部分着地): フラグ 0x8000020 が立てば
/// 初期化系の呼び出し列が走る。
pub fn form_change_route(flags: u32) -> bool {
    flags & 0x8000020 != 0
}

/// VA 00710870 の入口ゲート: 引き当て対象と unk3c が無ければ
/// 結果は空 (0)。
pub fn package_gate(has_a: bool, has_unk3c: bool) -> bool {
    has_a && has_unk3c
}

/// VA 00710af0 の分岐: direct ならフラグを立ててから適用、
/// それ以外は一時値を経由する (順序が違う原典の構造)。
pub fn bone_apply_order(direct: bool, mode: i32) -> &'static [&'static str] {
    if direct {
        if mode == 0 {
            &["apply", "set_flag"]
        } else {
            &["apply"]
        }
    } else {
        &["snapshot", "apply", "restore_notify"]
    }
}

/// VA 007111a0 の入口ゲート: 対象がプレイヤーでなければ戻る。
/// さらに両者の警報無視条件が重なれば戻る。
pub fn murder_alarm_gate(target_is_player: bool, both_ignore: bool, sneak_av_full: bool) -> bool {
    if !target_is_player {
        return false;
    }
    if both_ignore {
        return false;
    }
    if sneak_av_full {
        return false;
    }
    true
}

/// VA 00711770 の入口 (部分着地): 既存の制御体があり
/// 削除指定なら先に破棄する。
pub fn ragdoll_gate(has_existing: bool, delete_existing: bool, ops: &mut Vec<&'static str>) {
    if has_existing && delete_existing {
        ops.push("delete_existing");
    }
    ops.push("load_model");
}

/// VA 00711d60 の入口ゲート: 3D とセルが無ければ戻り、
/// 時間が上限以上ならスキップ印を立てて戻る。
pub fn big_update_gate(has_3d: bool, has_cell: bool, cell_ready: bool, time: f32, time_limit: f32) -> &'static str {
    if !has_3d || !has_cell || !cell_ready {
        "return"
    } else if time >= time_limit {
        "skip"
    } else {
        "run"
    }
}

/// VA 00713470 の入口 (部分着地): 種別 0x29 かつ v094 なら
/// 共有処理へ回して戻る。
pub fn equip_route(form_type: u32, v094: bool) -> &'static str {
    if form_type == 0x29 && v094 {
        "share"
    } else {
        "main"
    }
}

/// VA 007152b0 の入口ゲート: プレイヤー本人か process が
/// 無ければ戻る。
pub fn combat_tick_gate(is_player: bool, has_process: bool) -> bool {
    !is_player && has_process
}

/// VA 00715c00 の順序骨格 (部分着地)。
pub fn form_applied_order(ops: &mut Vec<&'static str>) {
    ops.push("base_769bf0");
    ops.push("notify_form");
    ops.push("maybe_v2a0");
    ops.push("move_update");
    ops.push("maybe_refresh");
    ops.push("values_sync");
    ops.push("scatter");
}

/// VA 00716ff0 の入口ゲート: グローバル禁止印があれば戻る。
pub fn dismember_gate(global_block: bool) -> bool {
    !global_block
}

/// VA 00718a90 と VA 00718f00 の入口 (部分着地): 状態 3 (18a90) /
/// 状態 2 (18f00) のプロセスなら即 true。
pub fn process_state_early(state: Option<i32>, target_state: i32) -> Option<bool> {
    if state == Some(target_state) {
        Some(true)
    } else {
        None
    }
}

/// VA 007192f0 の入口 (部分着地): レベル 1 のプロセスなら即 true。
pub fn cleanup_early(process_level: Option<i32>) -> Option<bool> {
    if process_level == Some(1) {
        Some(true)
    } else {
        None
    }
}

/// VA 007199e0 の中核 (部分着地): 対象の種別による分岐。
/// 0x29 は弾薬件数の差し替え、0x28 は武器装備の差し戻し判定。
pub fn drop_route(form_type: u32) -> &'static str {
    match form_type {
        0x29 => "ammo",
        0x28 => "weapon",
        _ => "other",
    }
}

/// VA 0071a090 の入口 (部分着地): クエストアイテムを座り/睡眠
/// 状態のプレイヤーが落とす場合は通知して戻る。
pub fn drop_gate(is_player: bool, sit_sleep_state: i32, quest_item: bool) -> bool {
    if is_player && sit_sleep_state != -1 && quest_item {
        return false;
    }
    true
}

/// VA 0071a690 の入口ゲート: 対象が自分、キャッシュ印、
/// 無効状態のいずれかなら戻る。
pub fn combat_react_gate(v139: bool, cache_flag: bool, is_target_self: bool) -> bool {
    !(v139 || cache_flag || is_target_self)
}

/// VA 0071ac50 の入口ゲート (部分着地): 消失済みなら戻り、
/// v1a0 の場合はプレイヤー以外は戻る。
pub fn death_gate_b(gone: bool, v1a0: bool, is_player: bool) -> bool {
    if gone {
        return false;
    }
    if v1a0 && !is_player {
        return false;
    }
    true
}

/// VA 0071c3f0 の入口ゲート: グローバル禁止、ボディデータ無し、
/// ヒット無し、再入上限のいずれかで戻る。
pub fn limb_eval_gate(global_block: bool, has_body_data: bool, has_hit: bool, reentry: u32, reentry_max: u32) -> bool {
    if global_block {
        return false;
    }
    if !has_body_data || !has_hit {
        return false;
    }
    if reentry >= reentry_max {
        return false;
    }
    true
}

/// VA 0071c930 の入口ゲート: プロセス無し、ヒット無しで戻り、
/// キュー有効ならキューへ回す。
pub fn hit_apply_route(has_process: bool, has_hit: bool, queue_on: bool) -> &'static str {
    if !has_process {
        "return"
    } else if !has_hit {
        "return"
    } else if queue_on {
        "queue"
    } else {
        "apply"
    }
}

/// VA 0071df10 の入口ゲート: 制御体とその先頭が無ければ戻る。
pub fn hit_scan_gate(has_controller: bool, has_head: bool) -> bool {
    has_controller && has_head
}

/// VA 0071e7d0 の入口 (部分着地): キュー有効なら即委譲する。
pub fn attack_dispatch_route(queue_on: bool) -> &'static str {
    if queue_on {
        "queue"
    } else {
        "direct"
    }
}

/// VA 0071f3c0 の入口ゲート (部分着地): v22c/v230 なら戻り、
/// プレイヤーで一人称でなければ警告して戻る。
pub fn anim_update_gate(v22c: bool, v230: bool, is_player: bool, first_person: bool) -> &'static str {
    if v22c || v230 {
        "return"
    } else if is_player && !first_person {
        "warn"
    } else {
        "run"
    }
}

/// VA 00713b00 の入口 (部分着地): ダメージ処理の可否。
pub fn blood_gate(can_process: bool, damage: f32) -> bool {
    can_process && damage > 0.0
}

/// VA 00715d80 の入口 (部分着地): ワールドとクエリが無ければ
/// 結果は false のまま。
pub fn melee_gate(has_world: bool, has_query: bool) -> bool {
    has_world && has_query
}

/// VA 00717b40 の入口ゲート: リスト、前提、プロセス、装備
/// データのいずれかが無ければ戻る。
pub fn equipment_gate(has_list: bool, has_prereq: bool, has_process: bool, has_equipment: bool) -> bool {
    has_list && has_prereq && has_process && has_equipment
}
#[cfg(test)]
#[path = "nw_b106_actor_d_tests.rs"]
mod tests;
