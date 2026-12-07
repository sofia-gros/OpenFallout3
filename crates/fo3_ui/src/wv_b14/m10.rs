//! メニュー生成系の下書き群。生成手順はイベント列で表す。

/// 数量メニューの生成（0066a700）。
pub fn create_quantity_menu(
    max: i32,
    initial: i32,
    has_old: bool,
    touch_flag: bool,
    menu_ok: bool,
    tiles_present: bool,
    language_english: bool,
    events: &mut dyn FnMut(&str, i32),
) -> bool {
    if has_old {
        events("delete_old", 0);
    }
    if touch_flag {
        events("set_flag", 0);
    }
    events("load_tile", 0x3f8);
    if menu_ok {
        events("attach", 0);
        if !tiles_present {
            return false;
        }
        events("play_sound", 0x121);
        events("apply_resolution", 0);
        let value = initial.min(max);
        let mut big_step = (max / 20).max(1);
        let small_step = (max / 4).max(1);
        if big_step > 10 {
            big_step -= big_step % 10;
        }
        events("set_max", max);
        events("set_value", value);
        events("set_big_step", big_step);
        events("set_small_step", small_step);
        events("set_zero", 0);
        events("store_callback", 0);
        if !language_english {
            events("localize", 0);
        }
        if touch_flag {
            events("background_alpha", 0);
        }
        events("begin", 0);
        return true;
    }
    events("delete_failed", 0);
    false
}

/// メッセージメニューの生成（00669700）。
pub fn create_message_menu(
    has_old: bool,
    touch_flag: bool,
    menu_ok: bool,
    tiles_present: bool,
    item_ready: bool,
    input_flag: bool,
    events: &mut dyn FnMut(&str, i32),
) -> bool {
    if has_old {
        events("delete_old", 0);
    }
    if touch_flag {
        events("set_flag", 0);
    }
    events("load_tile", 0x3e9);
    if menu_ok {
        events("attach", 0);
        if !tiles_present {
            return false;
        }
        events("play_sound", 0x121);
        events("apply_resolution", 0);
        events("init_sub", 0);
        if item_ready {
            events("fill_items", 0);
        }
        if touch_flag {
            events("background_alpha", 0);
        }
        if input_flag {
            events("input_call", 1);
        }
        events("begin", 0);
        events("final_call", 0);
        return true;
    }
    events("delete_failed", 0);
    false
}

/// マップメニューの生成（006621c0）。
pub fn create_map_menu(
    has_old: bool,
    menu_ok: bool,
    tiles_present: bool,
    node_chain_ok: bool,
    events: &mut dyn FnMut(&str, i32),
) -> bool {
    if has_old {
        events("delete_old", 0);
    }
    events("load_tile", 0x3ff);
    events("register_path", 0);
    if menu_ok {
        events("set_flag", 1);
        events("attach", 0);
        if !tiles_present {
            return false;
        }
        events("apply_resolution", 0);
        events("notify", 0x3ff);
        events("setup_tabs", 0);
        events("init_subs", 0);
        if node_chain_ok {
            events("mark_prop", 0);
        }
        events("clear_title", 0);
        events("set_flags", 0);
        events("reset_map", 0);
        events("begin", 1);
        return true;
    }
    events("delete_failed", 0);
    false
}

/// Pip メニューの取得／生成（00670be0）。
pub fn get_or_create_pip_menu(
    existing: bool,
    tile_present: bool,
    strings_empty: bool,
    language_code: i32,
    events: &mut dyn FnMut(&str, i32),
) -> bool {
    if existing {
        return true;
    }
    events("load_tile", 0x40c);
    if !tile_present {
        return false;
    }
    events("attach", 0);
    if strings_empty {
        events("set_strings", 0);
        if language_code != 3 {
            events("convert_strings", 0);
        }
    }
    events("store_state", 0);
    events("player_call", 0);
    events("collect_items", 0);
    events("setup_mode", 0);
    events("maybe_register", 0);
    true
}

/// 修理サービスメニューの生成（00673790）。
pub fn create_repair_services_menu(
    vendor_present: bool,
    has_old: bool,
    menu_ok: bool,
    init_ok: bool,
    language_not_english: bool,
    events: &mut dyn FnMut(&str, i32),
) -> bool {
    if !vendor_present {
        return false;
    }
    if has_old {
        events("delete_old", 0);
    }
    events("load_tile", 0x422);
    if menu_ok {
        events("attach", 0);
        if !init_ok {
            return false;
        }
        events("apply_resolution", 0);
        events("set_fades", 0);
        events("store_vendor", 0);
        events("init_list", 0);
        events("refresh", 0);
        events("global_call", 0);
        if language_not_english {
            events("localize", 0);
        }
        events("begin", 0);
        return true;
    }
    events("delete_failed", 0);
    false
}

/// 修理メニューの生成（00671f40）。
pub fn create_repair_menu(
    has_old: bool,
    menu_ok: bool,
    tiles_present: bool,
    events: &mut dyn FnMut(&str, i32),
) -> bool {
    if has_old {
        events("delete_old", 0);
    }
    events("load_tile", 0x40b);
    if menu_ok {
        events("attach", 0);
        if !tiles_present {
            return false;
        }
        events("apply_resolution", 0);
        events("init_sub", 0);
        events("clear_flag", 0);
        events("set_fades", 0);
        events("begin", 1);
        return true;
    }
    events("delete_failed", 0);
    false
}

/// メニューアクションのディスパッチ（00679820）。
pub fn dispatch_menu_action(
    actions: &[i32],
    events: &mut dyn FnMut(&str, i32),
    resolve_index: &mut dyn FnMut(i32) -> i32,
) {
    events("tile_show", 0);
    let mut result = false;
    let mut i = 0;
    loop {
        if i >= 10 {
            break;
        }
        let action = actions[i];
        if action == 0x3f5 {
            break;
        }
        let index = if action == 1 {
            match resolve_index(1) {
                -1 => {
                    i += 1;
                    continue;
                }
                v => v,
            }
        } else {
            resolve_index(action)
        };
        if index < 29 {
            events("create_object", index + 0x168);
            result = true;
        }
        i += 1;
        if result {
            break;
        }
    }
    events("apply_object", result as i32);
}

/// 開始メニューのイベント（0067eb80）。
pub fn start_menu_event(
    tile_present: bool,
    object_contained: bool,
    in_second_list: bool,
    modern: bool,
    elapsed: f32,
    tile_value: f32,
    selection_matches: bool,
    events: &mut dyn FnMut(&str, i32),
) {
    if tile_present && object_contained {
        events("select_object", 0);
    }
    if in_second_list {
        if modern {
            events("refresh", 0);
        } else if tile_value <= elapsed {
            events("refresh", 0);
        }
    }
    if selection_matches {
        events("show_tile", 0);
    }
}

/// 開始メニューのインジケータ（0067eca0）。
pub fn start_menu_indicator(
    special: bool,
    tile_present: bool,
    modern: bool,
    contained: bool,
    indicator_present: bool,
    events: &mut dyn FnMut(&str, i32),
) {
    if tile_present && special {
        events("copy_value", 0);
    }
    if !modern && contained {
        events("refresh", 0);
    }
    if !special && indicator_present {
        events("hide_indicator", 0);
    }
}

/// プロファイル一覧（0067efe0）。
pub fn list_profiles(
    done: &mut bool,
    signed_in: i32,
    count: i32,
    query_results: &[bool],
    events: &mut dyn FnMut(&str, i32),
) {
    if *done {
        return;
    }
    events("add_tile", 0);
    events("set_tile", 0);
    if count != 0 && signed_in <= count {
        events("text_a", 0);
    } else if signed_in != 0 {
        events("text_b", 0);
    } else {
        events("text_a", 0);
    }
    for (i, &ok) in query_results.iter().enumerate().take(count.max(0) as usize) {
        if ok {
            events("add_profile", i as i32);
        }
        *done = true;
    }
}

/// レンダー呼び出し（006758c0）。
pub fn render_frame(
    terminal_present: bool,
    smart_present: bool,
    renderer_mode: i32,
    renderer_sub: i32,
    events: &mut dyn FnMut(&str, i32),
) {
    if !terminal_present || !smart_present {
        return;
    }
    if (renderer_mode == 1 || renderer_mode == 2) && renderer_sub == 1 {
        events("renderer_call", 4);
    }
    events("scene_begin", 1);
    events("scene_attach", 0);
    events("render_a", 0);
    events("render_b", 0);
    events("scene_clear", 0);
    events("scene_end", 0);
}
