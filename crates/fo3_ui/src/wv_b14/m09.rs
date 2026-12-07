//! 修理・サービスメニュー系の下書き群。

/// 本メニューの操作（00676430）。
#[allow(clippy::too_many_arguments)]
pub fn book_menu_action(
    action: i32,
    state: &mut (i32, i32, bool),
    total: &mut dyn FnMut() -> i32,
    limit: i32,
    mode_value: &mut dyn FnMut() -> i32,
    count_of: &mut dyn FnMut(i32) -> i32,
    set_count: &mut dyn FnMut(i32, i32),
    count_alt: &mut dyn FnMut(i32) -> i32,
    special_available: bool,
    events: &mut dyn FnMut(&str, i32),
) {
    match action {
        4 => {
            if total() == limit {
                events("open_terminal", 0);
            } else {
                events("play_error", 0x121);
            }
            return;
        }
        0 | 1 => {
            if !state.2 {
                return;
            }
            events("turn_page", action);
        }
        2 | 3 => {
            let mode = mode_value();
            if mode != -1 {
                let n = count_of(mode);
                if action == 2 {
                    if total() < limit {
                        set_count(mode, if n + 1 < 10 { n + 1 } else { 10 });
                    }
                } else {
                    set_count(mode, if n - 1 > 1 { n - 1 } else { 1 });
                }
                let m = count_alt(mode);
                if n != m {
                    events("play_sound", 0x121);
                }
            } else {
                // 正典の else 分岐: 特殊モードが使え、メンバ mode が 8 の
                // ときだけ、overrideMode + 4 を id として件数を増減する。
                // 使えない場合は何もせず末尾の通知へ進む（break 相当）。
                if special_available && state.0 == 8 {
                    let id = state.1 + 4;
                    let n = count_of(id);
                    if action == 2 {
                        if total() < limit {
                            let mut v = n + 1;
                            if v >= 10 {
                                v = 10;
                            }
                            set_count(id, v);
                        }
                    } else {
                        let mut v = n - 1;
                        if v <= 1 {
                            v = 1;
                        }
                        set_count(id, v);
                    }
                    let m = count_alt(id);
                    if n != m {
                        events("play_sound", 0x121);
                    }
                }
            }
        }
        5 => {
            events("pick", 0);
            return;
        }
        6 => {
            if state.0 == 8 && state.1 > 1 {
                state.1 -= 1;
                events("play_sound", 0x121);
            }
        }
        7 => {
            if state.0 == 8 && state.1 < 7 {
                state.1 += 1;
                events("play_sound", 0x121);
            }
        }
        _ => return,
    }
    events("refresh_callbacks", 0);
}

/// 本の再生更新（00675470）。
pub fn book_playback_update(
    gate_open: bool,
    language_french: bool,
    key_pressed: bool,
    controller_rtti: &[bool],
    page_flag: bool,
    page: i32,
    sequence_found: bool,
    sequence_state: (f32, f32),
    elapsed: f32,
    page_time: &mut f32,
    events: &mut dyn FnMut(&str, i32),
) {
    if !gate_open {
        return;
    }
    let _key = if language_french { 0x10 } else { 0x1e };
    if key_pressed {
        events("close", 4);
        return;
    }
    if !controller_rtti.is_empty() {
        let mut sequence = false;
        if !page_flag || page > 0 {
            sequence = sequence_found;
        }
        let time = *page_time + elapsed;
        *page_time = time;
        // 正典はコントローラ存在時に常に unk54 を書く: シーケンスが
        // あれば (unk34 < unk30 かつ page > 0) のときだけ false、
        // それ以外とシーケンス無しでは true。
        let unk54 = if sequence {
            events("sequence_update", 0);
            !(sequence_state.0 < sequence_state.1 && page > 0)
        } else {
            true
        };
        events("set_unk54", unk54 as i32);
        // コントローラ列は RTTI チェックを通った最初の1つだけを更新する。
        for &passes_rtti in controller_rtti {
            if passes_rtti {
                events("controller_update", 0);
                break;
            }
        }
    }
    events("scene_update", 0);
}

/// 睡眠／待機メニューのイベント（006745a0）。
#[allow(clippy::too_many_arguments)]
pub fn sleep_wait_event(
    event: i32,
    flag45: bool,
    global_a: bool,
    global_b: bool,
    tile_value: i32,
    player_flag_byte: bool,
    events: &mut dyn FnMut(&str, i32),
    player_fields: &mut (i32, bool),
) {
    match event {
        4 => {
            events("set_mode", 1);
            if (flag45 && global_a) || (!flag45 && global_b) {
                events("menu_manager_call", 0);
            }
            if flag45 {
                events("sound_call", 0);
            }
            events("flag44_on", 0);
            events("tile38_hide", 0);
            events("tile2c_hide", 0);
            player_fields.1 = flag45;
            player_fields.0 = tile_value + 1;
            if !player_flag_byte {
                events("queue_call", 0);
            }
        }
        5 => {
            events("set_mode", 2);
            player_fields.0 = 0;
            player_fields.1 = false;
            events("show_menu", 0);
        }
        _ => {}
    }
}

/// 修理メニューのイベント（006741c0）。
pub fn repair_event(
    id: u32,
    tile_present: bool,
    tile_active: bool,
    events: &mut dyn FnMut(&str, i32),
) {
    match id {
        14 => {
            events("queue_task", 0);
            events("player_set", 0);
            events("play_ok", 0x121);
            events("refresh", 0);
        }
        15 => {
            events("show_display", 0);
        }
        17 => {
            if tile_active {
                events("apply", 0);
                events("player_set", 0);
                events("play_ok", 0x121);
                events("refresh", 0);
            } else {
                events("play_denied", 0x121);
            }
        }
        _ => {
            let _ = tile_present;
        }
    }
}

/// 修理メニューのリフレッシュ（006735c0）。
pub fn repair_menu_refresh(
    menu_present: bool,
    player_value: i32,
    cap: i32,
    self_field: i32,
    total: i32,
    events: &mut dyn FnMut(&str, String),
) {
    if !menu_present {
        return;
    }
    events("reset_total", String::new());
    events("menu_event", String::new());
    events("register_callback", String::new());
    events("queue_callback", String::new());
    events("set_callback", String::new());
    let first = if player_value > cap {
        format!("cap:{}", cap)
    } else {
        format!("value:{}", player_value)
    };
    events("tile2c_text", first);
    events("tile28_text", format!("self:{}", self_field));
    events("tile60_text", format!("total:{}", total));
    let flag = total > 0 && total <= player_value;
    events("tile60_flag", format!("{}", flag as i32));
}

/// 修理行の表示（00673340）。
#[allow(clippy::too_many_arguments)]
pub fn repair_row_display(
    tile_present: bool,
    value_present: bool,
    cost: i32,
    player_value: i32,
    alpha_const: f32,
    base_const: f32,
    position_value: f32,
    value_amount: f64,
    flagged: bool,
    total: &mut i32,
    events: &mut dyn FnMut(&str, f32),
) {
    if !tile_present || !value_present {
        return;
    }
    let alpha = if cost > 0 && cost <= player_value { 255.0 } else { alpha_const };
    events("set_alpha_base", base_const);
    events("set_cost", cost as f32);
    *total += cost;
    events("tail_alpha", alpha);
    events("child_alpha", alpha);
    events("head_alpha", alpha);
    events("set_enabled_flag", (position_value >= 0.0) as i32 as f32);
    events("child_value", value_amount as f32);
    events("set_available", (alpha == 255.0) as i32 as f32);
    if flagged {
        events("head_show", 1.0);
    }
}

/// 修理アクション（00673050）。
pub fn repair_action(
    action: u32,
    control_present: bool,
    tile_value: f32,
    limit: f64,
    is_selected_global: bool,
    control_active: bool,
    list_count: u32,
    item_flagged: bool,
    events: &mut dyn FnMut(&str, i32),
) {
    match action {
        12 => {
            events("call_a", 36);
            events("call_b", 1);
        }
        14 => {
            if tile_value < limit as f32 {
                return;
            }
            if is_selected_global || !control_active {
                return;
            }
            events("apply_repair", 0);
            events("consume", 0);
            events("play_sound", 0x121);
            events("remove_item", 0);
            if list_count == 1 {
                events("action_close", 12);
            } else {
                events("show_item", 0);
            }
            if item_flagged {
                events("player_call", 0);
                events("refresh", 0);
            }
        }
        _ => {}
    }
}

/// 修理率の計算（006720c0）。
pub fn repair_ratio(raw: f64, type_factor: f32) -> f32 {
    let ratio = (raw / 100.0) as f32;
    // 正典の三項クランプ（ratio < 1.0f ? ratio : 1.0f）: NaN は 1.0f になる。
    let ratio = if ratio < 1.0 { ratio } else { 1.0 };
    type_factor * ratio
}

/// 重量タイルの設定（00671c30）。
pub fn setup_weight_tile(
    tile_present: bool,
    item_present: bool,
    weight: f32,
    flagged: bool,
    ratio_raw: f64,
    count: i32,
    same_item: bool,
    events: &mut dyn FnMut(&str, f32),
) {
    if !tile_present || !item_present {
        return;
    }
    events("set_kind", 14.0);
    events("set_parent_flag", 0.0);
    events("set_weight", (weight * 0.6000000238418579) as f64 as f32);
    if flagged {
        events("set_parent_show", 1.0);
    }
    let mut ratio = (ratio_raw / 100.0) as f32;
    if ratio >= 1.0 {
        ratio = 1.0;
    }
    if count > 0 && !same_item {
        events("child_show", 128.0);
        events("set_count", count as f32);
    } else {
        events("set_ratio", ratio);
    }
}

/// パネルリセット（00671bd0）。
pub fn reset_panel(events: &mut dyn FnMut(&str, i32)) {
    events("panel_reset", 0);
    events("global_clear", 0);
    events("set_mode", 14);
    events("clear_property", 0xfa9);
    events("set_value", 0);
}

/// 所有タイルの設定（00679740）。
pub fn setup_owner_tiles(
    queue_present: bool,
    queue_enabled: bool,
    flags: u32,
    has_first: bool,
    has_second: bool,
    events: &mut dyn FnMut(&str, i32),
) {
    let enabled = queue_present && queue_enabled;
    if has_first {
        events("first", enabled as i32);
    }
    if has_second {
        let value = if flags & 1 != 0 || enabled { 1 } else { 0 };
        events("second", value);
    }
}

/// フラグ付きクエリ（006797d0）。
pub fn flagged_query(flags: u32, global_present: bool, check_result: i8) -> i32 {
    if flags & 0x80000 != 0 && global_present && check_result != 0 {
        return 1;
    }
    0
}

/// 空リスト表示（0067eef0）。
pub fn show_empty_list(
    item_count: u32,
    tile_a_alpha: f64,
    tile_b_alpha: f64,
    limit: f64,
    events: &mut dyn FnMut(&str, i32),
) {
    if item_count == 0 {
        events("add_placeholder", 0);
    }
    events("list_enable", 1);
    if tile_a_alpha < limit {
        events("fade_a", 0);
    }
    if tile_b_alpha < limit {
        events("fade_b", 0);
    }
}

/// カメラ生成（00675660）: フラスタム計算は純計算、適用はイベント。
pub fn create_surgery_camera(
    widescreen: bool,
    far: f32,
    near: f32,
    height_wide: i32,
    height_normal: i32,
    width: i32,
    fov: f32,
    events: &mut dyn FnMut(&str, f32),
) -> (f32, f32, f32, f32) {
    let _ = widescreen;
    events("set_port", 0.0);
    let ratio = far / near;
    events("set_ratio", ratio);
    let height = if widescreen { height_wide } else { height_normal };
    let aspect = height as f32 / width as f32;
    let angle = fov * 0.017453292 * 0.15;
    let half = (angle as f64).tan() as f32;
    let left = -half * 0.75;
    let right = half * 0.75;
    let bottom = -half * aspect * 0.75;
    let top = half * aspect * 0.75;
    events("apply_frustum", 0.0);
    events("set_translate", 1.0);
    events("update", 0.0);
    events("look_at", 0.0);
    events("set_lod", 1.0);
    events("set_name", 0.0);
    (left, right, top, bottom)
}

/// 起動時初期化（0067bf60）。
pub fn startup_init(started: &mut bool, world_ready: bool, flag_absent: bool, events: &mut dyn FnMut(&str, i32)) {
    if !*started {
        events("iface_init", 0);
        if world_ready {
            events("settings_set", 1);
            events("world_load", 1);
            events("world_init", 0);
            if !flag_absent {
                events("settings_set", 1);
            } else {
                events("settings_clear", 0);
            }
            events("cache_refresh", 0);
            events("world_cleanup", 0);
        }
        events("other_call", 0);
        events("runtime_call", 0);
        *started = true;
    }
    events("final_call", 0);
}
