//! メニューの表示・消去・フェード系の下書き群。副作用はイベント列として表す。

/// 数値入力タイルの生成（0066c6d0）: フィールド初期化とタイル操作の順序。
pub fn create_value_tile(value: i32, events: &mut dyn FnMut(&str, i32)) {
    events("field_range", 0);
    events("field_value", 20);
    events("field_other", 20);
    events("field_zero", 0);
    events("create_child", 0);
    events("set_value", value);
    events("set_text", 0);
    events("set_hidden", 0);
    events("lookup_id", 0);
    events("set_id_value", 1);
    events("finish", 0);
    events("field_tail", 0);
}

/// 一括フェード（0066b7b0）: 率が正の間、各項目へ現在値＋移動量を書く。
pub fn fade_items(rate: f32, amount: i32, items: &[f32], set: &mut dyn FnMut(usize, f32)) {
    if rate <= 0.0 {
        return;
    }
    for (i, &current) in items.iter().enumerate() {
        set(i, amount as f32 * rate + current);
    }
}

/// テキスト表示（00671b10）。
pub fn show_label(
    fade_constants: (f32, f32, f32),
    is_active: bool,
    events: &mut dyn FnMut(&str, f32),
) {
    events("set_text", 0.0);
    events("hide_other", 0.0);
    events("show", 1.0);
    if !is_active {
        events("fade", fade_constants.0);
    }
}

/// フェードアウト手順（0067af30）。
pub fn fade_out_menu(menu_present: bool, events: &mut dyn FnMut(&str)) {
    if !menu_present {
        return;
    }
    events("set_flag");
    events("fade_tile34");
    events("fade_tile28");
    events("fade_tile4c");
}

/// フェードイン手順（0067dff0）: 項目ごとに未選択なら選択適用。
pub fn fade_in_menu(
    menu_present: bool,
    entry_flags: &[u8],
    events: &mut dyn FnMut(&str, i32),
) {
    if !menu_present {
        return;
    }
    events("list_enable", 1);
    events("fade_tile_a", 0);
    for &flag in entry_flags {
        if flag == 0 {
            events("select_entry", 1);
        }
    }
    events("fade_tile_b", 0);
}

/// フェードアウト＋閉じる（0067c6f0）。
pub fn fade_and_close(menu_present: bool, alpha: f32, check_ok: bool, events: &mut dyn FnMut(&str)) {
    if !menu_present {
        return;
    }
    if alpha > 0.0 {
        events("fade");
    }
    events("set_flag");
    if !check_ok {
        events("close");
    }
}

/// 閉じる処理（0067c840）。
pub fn close_start_menu(bit12: bool, alpha: f32, events: &mut dyn FnMut(&str)) {
    events("hide_tile");
    events("list_disable");
    if alpha > 0.0 {
        events("fade");
    }
    if bit12 {
        events("queue_callback");
        events("clear_flag");
        events("clear_tile_a");
        events("clear_tile_b");
    }
}

/// 値リセット＋更新（0067f8a0）。
pub fn reset_and_refresh(menu_present: bool, events: &mut dyn FnMut(&str)) {
    if menu_present {
        events("set_zero");
        events("clear_flag");
        events("refresh");
    }
}

/// 値セット＋更新（0067f8e0）。
pub fn set_and_refresh(menu_present: bool, events: &mut dyn FnMut(&str)) {
    if menu_present {
        events("set_zero");
        events("set_flag");
        events("refresh");
    }
}

/// プロファイル画面の更新（0067f830）。
pub fn refresh_profiles(menu_present: bool, bit7: bool, events: &mut dyn FnMut(&str)) {
    if menu_present {
        if bit7 {
            events("stop_component");
            events("set_flag");
            events("refresh_profiles");
            events("refresh_saves");
            events("clear_flag");
        } else {
            events("refresh_saves");
        }
    }
}

/// 開始メニューのボタン更新（0067b070）。
pub fn update_start_button(menu_present: bool, bit12: bool, modern: bool, mode_is_3: bool, events: &mut dyn FnMut(&str)) {
    if menu_present && bit12 {
        events("set_text");
        events("set_visible");
        if modern && mode_is_3 {
            events("hide_other");
        }
    }
}

/// コントロールクリア（0067a580）。
pub fn clear_control(menu_present: bool, events: &mut dyn FnMut(&str)) {
    if menu_present {
        events("clear");
        events("set_text");
        events("set_flag");
    }
}

/// コントロール選択の適用（0067d800）。
pub fn apply_control_selection(modern: bool, events: &mut dyn FnMut(&str, i32)) {
    events("set_enabled", 1);
    events("get_value", 0);
    events("select_value", 1);
    events("set_tile", 0);
    if !modern {
        events("clear_flag", 0);
    }
}

/// セーブ画面の初期化（0067e0f0）。
pub fn init_save_menu(bit3: bool, bit20: bool, modern: bool, events: &mut dyn FnMut(&str)) {
    if bit3 {
        events("set_first_value");
        events("set_first_text_a");
    } else {
        events("set_first_text_b");
        events("set_first_zero");
    }
    events("controls_enable");
    events("controls_restore");
    events("controls_refresh");
    if modern {
        events("hud_focus");
        events("slider_zero");
        events("slider_fade");
    }
    events("reset_elapsed");
    events("queue_callback");
    events("set_tile_value");
    if bit20 {
        events("show_tile");
        return;
    }
    events("fade_tile40");
    events("fade_tile3c");
    events("set_caption");
}

/// 空リストの初期化（0067ed50）。
pub fn init_empty_list(list_empty: bool, events: &mut dyn FnMut(&str)) {
    if list_empty {
        events("add_placeholder");
        events("set_text");
        events("set_property");
        events("fade_tile40");
        events("fade_tile3c");
        events("set_caption");
        events("hide_tile");
        events("set_flag");
    } else {
        events("remove_all");
        events("refresh");
    }
}

/// 端末メニューを開く（006794c0）。
pub fn open_terminal_menu(menu_present: bool, id_matches: bool, flag_ok: bool, movie_present: bool, has_field: bool, events: &mut dyn FnMut(&str)) {
    if !menu_present {
        return;
    }
    if id_matches {
        events("attach");
        events("set_global");
        if !flag_ok {
            if movie_present {
                events("movie_close");
            }
            events("cleanup");
            return;
        }
        events("set_arg");
        events("show");
        events("assign_camera");
        events("mark_byte");
        events("begin");
        return;
    }
    if has_field {
        events("menu_close");
    }
}

/// 終了処理（00679960）。
pub fn shutdown_menus(iface_present: bool, events: &mut dyn FnMut(&str)) {
    events("delete_menu");
    events("call_a");
    events("call_b");
    events("renderer_call");
    if iface_present {
        events("iface_deactivate");
        events("iface_show");
    }
    events("set_state_flag");
    events("queue_call");
}

/// 本メニューを開く（00676150）。
pub fn open_book_menu(menu_present: bool, terminal_present: bool, events: &mut dyn FnMut(&str)) {
    if !menu_present {
        return;
    }
    events("load_model");
    events("shadow_clear");
    events("shadow_refresh");
    events("scene_clear");
    events("pointer_clear");
    for _ in 0..9 {
        events("group_clear");
    }
    if terminal_present {
        events("tile_show");
        events("terminal_show");
    }
}

/// マップメニューのリセット（00660680）。
pub fn reset_map_menu(menu_present: bool, node_present: bool, child_present: &[bool], array_present: bool, prop_ok: bool, events: &mut dyn FnMut(&str)) {
    if !menu_present || !node_present {
        return;
    }
    for &child in child_present {
        if child {
            events("remove_child");
        }
    }
    events("clear_tile30");
    events("hide_tile30");
    events("hide_tile34");
    events("reset_tile34");
    events("clear_list_d0");
    events("clear_tile38");
    events("reset_tile3c");
    events("clear_list_c8");
    if array_present {
        events("free_array");
    }
    events("zero_fields");
    if prop_ok {
        events("prop_call");
        events("clear_caption");
    }
    events("zero_float");
    events("hide_tile68");
}

/// メニューを閉じる（0067c5a0）。
#[allow(clippy::too_many_arguments)]
pub fn close_menu(
    menu_present: bool,
    flags: u32,
    arg: u8,
    check_a: &mut dyn FnMut() -> i32,
    state_id: &mut dyn FnMut() -> i32,
    refresh_check: &mut dyn FnMut() -> bool,
    check_b: &mut dyn FnMut() -> bool,
    check_c: &mut dyn FnMut() -> bool,
    tile_count: usize,
    events: &mut dyn FnMut(&str, i32),
) {
    if !menu_present {
        return;
    }
    if flags & 1 != 0 && check_a() != 0 && check_a() == state_id() {
        events("state_refresh", 0);
    }
    if !menu_present || refresh_check() {
        return;
    }
    if check_b() {
        events("clear_input_flag", 0);
    }
    if flags & 4 == 0 {
        if flags & 0x1000 != 0 {
            events("queue_close", 0);
        }
        if flags & 1 != 0 {
            events("toggle_off", 0);
        }
        for _ in 0..tile_count {
            events("tile_show", 0);
        }
        events("tile_arg", arg as i32);
        events("menu_show", 0);
        events("menu_clear", 0);
    }
    if check_c() {
        events("input_refresh", 0);
    }
    events("audio_refresh", 0);
}
