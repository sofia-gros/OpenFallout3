//! B106: アニメーション状態の小さなディスパッチ群 (台帳 G018)。
//! 未モデル化の呼び出しは名前つきシーム (op ログ) として分離する。
//! テストの期待値は台帳トレースだけから先に決めた。

/// VA 00701080: force なら状態 3、状態が 3 なら状態 0 へ切り替える。
pub fn mode_switch_a(fc: i32, force: bool, set_mode: &mut dyn FnMut(i32)) {
    if force {
        set_mode(3);
        return;
    }
    if fc == 3 {
        set_mode(0);
    }
}

/// VA 007010b0: flag なら状態 5 と対象の初期化、状態が 5 なら 0 へ。
pub fn mode_switch_b(fc: i32, flag: bool, set_mode: &mut dyn FnMut(i32), init_target: &mut dyn FnMut()) {
    if flag {
        set_mode(5);
        init_target();
    } else if fc == 5 {
        set_mode(0);
    }
}

/// VA 00707830: アクティブ化の設定。
/// オブジェクトが無い場合は ready のときだけ種別で値を決めて
/// プロセスへ通知し false を返す。ある場合は active を設定し、
/// プレイヤーなら 00707450 を、それ以外は通知 (0x8000) を呼ぶ。
pub fn set_active(
    has_object: bool,
    ready: bool,
    kind: i32,
    value: bool,
    is_player: bool,
    ops: &mut Vec<&'static str>,
) -> bool {
    if !has_object {
        if ready {
            let v = kind == 7;
            let _ = v;
            ops.push(if v { "notify_value_true" } else { "notify_value_false" });
        }
        return false;
    }
    let _ = value;
    if is_player {
        ops.push("call_707450");
    } else {
        ops.push("notify_8000");
    }
    true
}

/// VA 007078d0: 種別 0x8c のアニメーション再生判定。
pub fn play_action_708d(
    child_type: i32,
    has_child: bool,
    has_receiver: bool,
    blocked: bool,
    selected_group: i32,
    group_of: &dyn Fn(i32) -> i32,
    ops: &mut Vec<&'static str>,
) {
    if child_type == 10 {
        return;
    }
    if !has_child {
        return;
    }
    if !has_receiver || blocked {
        return;
    }
    let selected = selected_group;
    if group_of(selected) == 0x8c {
        ops.push("play_group");
        ops.push("notify7");
        ops.push("set_animation");
    }
}

/// VA 00707af0: 種別 0x8d のアニメーション再生/停止。
pub fn play_action_7af0(
    process_type: i32,
    has_animation: bool,
    has_process: bool,
    busy: bool,
    group_id: i32,
    group_of: &dyn Fn(i32) -> i32,
    is_player: bool,
    ops: &mut Vec<&'static str>,
) {
    if process_type == 10 {
        return;
    }
    if !has_animation || !has_process || busy {
        return;
    }
    if group_of(group_id) == 0x8d {
        ops.push("play_group");
        ops.push("notify8");
        ops.push("set_group");
    } else {
        ops.push("stop_track4");
        if is_player {
            ops.push("stop_track4_firstperson");
        }
    }
}

/// VA 00707d30: 種別 0xa4 のアニメーション再生。
pub fn play_action_7d30(
    has_global: bool,
    has_controller: bool,
    has_obj: bool,
    v214: bool,
    selected: i32,
    group_of: &dyn Fn(i32) -> i32,
    is_player: bool,
    ops: &mut Vec<&'static str>,
) {
    if !has_global || !has_controller {
        return;
    }
    if !has_obj || !has_controller {
        return;
    }
    if v214 {
        return;
    }
    if group_of(selected) == 0xa4 {
        ops.push("play_group");
        ops.push("notify10");
        ops.push("set_group");
        if is_player {
            ops.push("vats_reset");
        }
    }
}

/// VA 00707f30 の入力。
pub struct WeaponActionInput {
    pub has_m60: bool,
    pub has_obj: bool,
    pub flags: u8,
    /// 武器があるかと、その (flags, ammo) 情報。
    pub weapon: Option<WeaponInfo>,
    pub busy_or_moving: bool,
    pub is_player_busy: bool,
    pub lookup_code: i32,
}

#[derive(Clone, Copy, Debug)]
pub struct WeaponInfo {
    pub flags: u32,
    pub ammo_kind: Option<i32>,
    pub flag: bool,
}

/// VA 00707f30: 武器アクションコードの決定。
/// flags のビットで result (0xb..0xe) を先に決め、武器があれば
/// mode (flags の 0x800→2、0x2000→3、0x400→1) と b を決めて
/// コードを引き、0xb..0xe のときだけ再生して result を返す。
/// それ以外は 0xff を返す。テーブルの kind 値はシームで受ける。
pub fn weapon_action_code(
    input: &WeaponActionInput,
    kind_table: &dyn Fn(i32) -> i32,
    play: &mut dyn FnMut(i32),
) -> i32 {
    if !input.has_m60 || !input.has_obj {
        return 0xff;
    }
    let mut result: i32 = 0xff;
    if input.flags & 1 != 0 {
        result = 0xb;
    } else if input.flags & 2 != 0 {
        result = 0xc;
    } else if input.flags & 4 != 0 {
        result = 0xd;
    } else if input.flags & 8 != 0 {
        result = 0xe;
    }
    let mut code: i32 = 0xff;
    if let Some(w) = &input.weapon {
        let mut mode: i32 = 0;
        if w.flags & 0x800 != 0 {
            mode = 2;
        } else if w.flags & 0x2000 != 0 {
            mode = 3;
        } else if w.flags & 0x400 != 0 {
            mode = 1;
        }
        let mut b: i32 = 0;
        if input.busy_or_moving || input.is_player_busy || (w.ammo_kind.is_some() && input.busy_or_moving) {
            b = match w.ammo_kind {
                Some(kind) => kind_table(kind),
                None => 1,
            };
        }
        let _ = b;
        let _ = mode;
        code = input.lookup_code;
    }
    match code {
        0xb | 0xc | 0xd | 0xe => {
            play(code);
            result
        }
        _ => 0xff,
    }
}

/// VA 00703430: 要求の転送可否。
pub fn forward_check_a(
    can_act: bool,
    has_current: bool,
    level: i32,
    has_state: bool,
    child_result: bool,
) -> bool {
    if !can_act {
        return true;
    }
    if has_current && level == 0 && has_state {
        return true;
    }
    child_result
}

/// VA 00703490: 値の転送可否。
pub fn forward_check_b(
    can_act: bool,
    has_context: bool,
    ctx_unknown028: bool,
    ctx_unknown2a4: bool,
    target_result: bool,
) -> bool {
    if !can_act {
        return true;
    }
    if has_context && !ctx_unknown028 && ctx_unknown2a4 {
        return true;
    }
    target_result
}

/// VA 00701970: コントローラのフラグ設定。
pub fn controller_flag(
    has_controller: bool,
    flag_is_set: bool,
    f15: f32,
    ops: &mut Vec<&'static str>,
) {
    if has_controller && !flag_is_set {
        let allow = f15 == 0.0;
        ops.push(if allow { "set_flag_allow" } else { "set_flag_deny" });
    }
}

/// VA 007019e0: 準備完了判定。
pub fn ready_check(
    is_dead: bool,
    weapon: Option<(i32, bool)>,
    has_flag: bool,
    holder_check: Option<bool>,
    ops: &mut Vec<&'static str>,
) -> bool {
    if is_dead {
        return false;
    }
    if let Some((wtype, _)) = weapon {
        let ready = weapon.map(|(_, r)| r).unwrap_or(false);
        if !((wtype == 5 && ready) || (wtype == 6 && ready)) {
            return false;
        }
    }
    if has_flag {
        ops.push("set_flag0");
        return false;
    }
    if let Some(stats_ok) = holder_check {
        if !stats_ok {
            return true;
        }
    }
    false
}

/// VA 007092c0: サウンド系クエリの結果。
pub fn sound_query(has_unk60: bool, inner_present: bool, unk08_present: bool, b: bool, compute: &dyn Fn(bool) -> i32) -> i32 {
    let mut result = 0;
    if has_unk60 && inner_present && unk08_present {
        result = compute(b);
    }
    result
}

/// VA 007133e0: 装備の振り分け。プロセス条件を満たせばプロセス経由、
/// それ以外は直接 (0070da60) へ。
pub fn equip_dispatch(
    has_process: bool,
    process_level_le1: bool,
    is_player: bool,
    menu_open: bool,
    ops: &mut Vec<&'static str>,
) {
    if has_process && process_level_le1 && (!is_player || !menu_open) {
        ops.push("process_add");
    } else {
        ops.push("direct_add");
    }
}

/// VA 00702d60: アイテム受け渡し。未存在のアイテムはプロセスの
/// テーブル引きで有効化してから受信者へ渡す。
pub fn item_receive(has_item: bool, item_present: bool, ops: &mut Vec<&'static str>) {
    if has_item && !item_present {
        ops.push("activate_item");
    }
    ops.push("receive");
}

/// VA 0070aeb0 の中核判定: 現在のモデル状態フラグと新しい状態
/// (hurt/toddler/child/female) を比べ、更新が要るかを返す。
/// female は child のときだけ base 由来、それ以外は旧値を使う。
pub fn model_update_needed(
    old: (bool, bool, bool, bool),
    av_hurt: bool,
    is_toddler: bool,
    child: bool,
    base_female: bool,
) -> bool {
    let (old_hurt, old_toddler, old_child, old_female) = old;
    let female = if child { base_female } else { old_female };
    child != old_child || is_toddler != old_toddler || av_hurt != old_hurt || female != base_female
}

/// VA 007181b0: 値変更の伝播。kind が 29/30 以外は伝播のみ。
/// 29/30 のときは反対側の値を読み、両方をクリアして閾値通知する。
pub fn limb_value_propagate(
    has_member: bool,
    kind: i32,
    value: f32,
    flag72: bool,
    opposite_value: f32,
    self_value: f32,
    ops: &mut Vec<&'static str>,
    notify: &mut dyn FnMut(f32, f32, f32),
) {
    if !has_member {
        return;
    }
    ops.push("propagate");
    if kind != 29 && kind != 30 {
        return;
    }
    if flag72 {
        return;
    }
    let factor = if value <= 0.0 { 0.0 } else { 1.0 };
    ops.push("clear_both");
    notify(factor, self_value, opposite_value);
}

/// VA 00716fb0: 敵対判定への委譲。プレイヤー本人か flag181 があれば
/// 引数によらず true (引数がプレイヤーの場合は除く)。
pub fn hostile_check(is_player_self: bool, flag181: bool, param_is_player: bool, delegate: &dyn Fn() -> bool) -> bool {
    if !param_is_player && (is_player_self || flag181) {
        return true;
    }
    delegate()
}

#[cfg(test)]
#[path = "nw_b106_anim_tests.rs"]
mod tests;
