//! Pip メニュー・種族性別メニュー・顔生成系の下書き群。

/// Pip のアイテム表示更新（0066b230）。
pub fn pip_items_update(
    player_active: bool,
    fields: (i32, i32, i32, i32),
    has_tile_a: bool,
    has_tile_b: bool,
    has_tile_c: bool,
    has_list: bool,
    events: &mut dyn FnMut(&str, i32),
) {
    if player_active {
        events("register", 0);
    }
    let (a, b, c, d) = fields;
    if a != 0 && b != 0 {
        events("update_list", 0);
    }
    if c != 0 {
        events("update_tile", 0);
    }
    if has_tile_a {
        events("tile_a", 0);
    }
    if d != 0 {
        events("update_d", 0);
    }
    if has_tile_b {
        events("tile_b", 0);
    }
    if has_list {
        events("tile_c", 0);
    }
    let _ = has_tile_c;
}

/// Pip のページ充填（0066b3b0）。
pub fn pip_fill_page(
    mode: i32,
    flag0: bool,
    flag1: bool,
    flag2: bool,
    has_container: bool,
    events: &mut dyn FnMut(&str, i32),
) {
    events("page_update", 0);
    events("flag_set", 0);
    match mode {
        5 => {
            events("load_stats", 0);
        }
        6 => {
            events("load_items", 0);
        }
        7 => {
            if flag0 {
                events("radio", 0);
            } else {
                events("notes", 0);
            }
        }
        8 => {
            if flag1 {
                events("radio", 0);
            } else {
                events("quests", 0);
            }
        }
        _ => {}
    }
    if flag2 {
        events("refresh", 0);
    }
    if has_container {
        events("container_text", 0);
    }
    events("post_update", 0);
}

/// Pip の有効化（0066ad10）。
pub fn pip_activate(
    state_active: bool,
    enabled: bool,
    menu_present: bool,
    field: i32,
    events: &mut dyn FnMut(&str, i32),
) {
    if !enabled && state_active {
        events("menu_call", 0);
    }
    if state_active {
        if menu_present {
            events("menu_event", 0);
            events("menu_action", 0);
            events("sub_update", 0);
            if field != 0 {
                events("field_update", 0);
            }
            events("refresh", 0);
        }
        events("iface_update", 0);
    }
    if !enabled {
        events("disable", 0);
    }
}

/// Pip のアクション（0066aa40）。
pub fn pip_action(
    pip_present: bool,
    action: u32,
    field5c: i32,
    count: usize,
    selected_flagged: bool,
    events: &mut dyn FnMut(&str, i32),
) {
    if !pip_present {
        return;
    }
    events("reset", 0);
    match action {
        5 | 6 | 7 | 8 => {
            if field5c != 0 {
                events("field_reset", 0);
            }
            let offset = match action {
                5 => 0,
                6 => 0xa0,
                7 => 0x140,
                _ => 0x1e0,
            };
            events("load_mode", offset);
            events("set_mode", action as i32);
            events("clear_sel", 0);
            if action == 8 {
                events("maybe_load", 0);
            }
            events("clear", 0);
            events("update", 0);
            events("refresh", 0);
            events("queue", 0);
        }
        12 => {
            for _ in 0..count {
                events("release_sound", 0);
            }
            events("end_sound", 0);
            events("stop", 0);
            if selected_flagged {
                events("cleanup", 0);
            }
            events("set_mode", 4);
            events("menu_action", 12);
        }
        _ => {}
    }
}

/// Pip のサブアクション（0066ab70）。
pub fn pip_sub_action(
    pip_present: bool,
    action: u32,
    count: usize,
    events: &mut dyn FnMut(&str, i32),
) {
    if !pip_present {
        return;
    }
    match action {
        0x1a | 0x1b | 0x1c | 0x1d => {
            events("remove_selected", 0);
            events("reset_list", 0);
            events("clear", 0);
            events("update", 0);
            events("refresh", 0);
            events("queue", 0);
        }
        0x19 => {
            events("clear", 0);
            events("update", 0);
            events("refresh", 0);
            events("queue", 0);
        }
        0x1e => {
            for _ in 0..count {
                events("release_sound", 0);
            }
            events("end_sound", 0);
            events("stop", 0);
            events("set_mode", 4);
            events("menu_action", 0x1e);
        }
        _ => {}
    }
}

/// Pip の非アクティブ化（0066acf0）。
pub fn pip_deactivate(pip_present: bool, menu_present: bool, events: &mut dyn FnMut(&str, i32)) {
    if !pip_present {
        return;
    }
    events("post", 0);
    if menu_present {
        events("menu_call", 0);
    }
    events("end_call", 0);
}

/// Pip の構築（0066a590）。
pub fn construct_pip_menu(menu_ok: bool, events: &mut dyn FnMut(&str, i32)) {
    events("base_init", 0);
    events("global_set", 0);
    events("lookup_ids", 0);
    events("init_audio", 0);
    events("manager_lookup", 0);
    events("state_zero", 0);
    events("load_settings", 0);
    events("queue_init", 0);
    events("manager_call", 0);
    if menu_ok {
        events("open_pip", 0);
    }
    events("mode_calls", 0);
    events("register_modes", 0);
    events("queue_b_init", 0);
    events("register_queue_b", 0);
    events("final_call", 0);
}

/// 種族性別メニューの生成（0066c7c0）。
pub fn create_racesex_menu(
    has_old: bool,
    pip_flag: bool,
    menu_ok: bool,
    tiles_present: bool,
    ready: bool,
    events: &mut dyn FnMut(&str, i32),
) -> bool {
    if has_old {
        events("delete_old", 0);
    }
    events("load_tile", 0x3fa);
    if menu_ok {
        events("attach", 0);
        if !tiles_present {
            return false;
        }
        events("apply_resolution", 0);
        events("set_background", 0);
        events("create_camera", 0);
        events("create_light", 0);
        events("camera_assign", 0);
        if ready {
            events("setup_preview", 0);
            events("create_player_copy", 0);
            events("scene_attach", 0);
        }
        events("begin", 0);
        if pip_flag {
            events("pip_call", 0);
        }
        return true;
    }
    events("delete_failed", 0);
    false
}

/// 種族性別メニューの初期化（0066c8c0）。
pub fn init_racesex_menu(
    has_scene_a: bool,
    has_scene_b: bool,
    events: &mut dyn FnMut(&str, i32),
) {
    if has_scene_a {
        events("scene_a_reset", 0);
    }
    if has_scene_b {
        events("scene_b_reset", 0);
    }
    events("fill_names", 0);
    events("set_list", 0);
    events("play_sound", 0x121);
    events("queue_update", 0);
}

/// 種族性別メニューの確定（0066c9d0）。
pub fn racesex_confirm(
    has_actor: bool,
    choice_index: usize,
    has_face_tile: bool,
    events: &mut dyn FnMut(&str, i32),
) {
    if !has_actor {
        return;
    }
    if choice_index != 0 {
        events("apply_race", 0);
    }
    events("apply_sex", 0);
    events("copy_face", 0);
    if has_face_tile {
        events("copy_values", 0);
    }
    events("update_actor", 0);
    events("close", 0);
}

/// 種族性別メニューの選択（0066ca90）。
pub fn racesex_select(
    selected_index: i32,
    selection_present: bool,
    events: &mut dyn FnMut(&str, i32),
) {
    if selected_index == 0 {
        return;
    }
    events("list_select", 0);
    if selection_present {
        events("apply_selection", 0);
    }
    events("play_sound", 0x121);
    events("update", 0);
}

/// 種族性別メニューのアクション（0066cb10）。
pub fn racesex_action(
    action: u32,
    actor_present: bool,
    value_index: usize,
    count: i32,
    events: &mut dyn FnMut(&str, i32),
) {
    match action {
        4 | 0x12 => {
            if actor_present {
                events("store_sex", 0);
            }
            if value_index != 0 {
                events("apply_race", 0);
            }
            events("close", action as i32);
        }
        0xd => {
            events("tab", 1);
        }
        0xe => {
            events("tab", 2);
        }
        0xf => {
            events("tab", 3);
        }
        0x13 => {
            events("update_value", 0);
            if count <= 0 {
                events("list_update", 0);
            }
            events("tab", 0);
        }
        0x11 => {
            events("copy_sex", 0);
            events("apply_race", 0);
            events("play_sound", 0x121);
        }
        0x10 => {
            events("set_race", 0);
            events("play_sound", 0x121);
            events("update", 0);
        }
        5 => {
            events("next_tab", 0);
        }
        6 => {
            events("prev_tab", 0);
        }
        _ => {}
    }
}

/// 顔スライダの充填（0066b9b0）。
pub fn fill_face_sliders(
    items: &[i32],
    flag60: bool,
    events: &mut dyn FnMut(&str, i32),
) {
    events("sort", 0);
    for (i, &raw) in items.iter().enumerate() {
        events("add_slider", i as i32);
        let shown = (raw as f64 * 100.0) as i32;
        let _ = shown;
        if flag60 {
            events("update_face", 0);
        }
    }
    events("list_call", 0);
}

/// 顔プレビューの更新（0066c0c0）。
pub fn update_face_preview(
    has_actor: bool,
    mode: i32,
    copy_present: bool,
    copy_active: bool,
    events: &mut dyn FnMut(&str, i32),
) {
    if !has_actor {
        return;
    }
    events("copy_update", 0);
    if mode != 4 && mode != 3 {
        if copy_present && copy_active {
            events("copy_show", 0);
        }
    } else {
        events("show", 0);
    }
    events("actor_update", 0);
}

/// プレビューカメラの構築（0066c1e0）。
pub fn build_preview_camera(
    has_group: bool,
    events: &mut dyn FnMut(&str, f32),
) {
    events("camera_create", 0.0);
    events("set_port", 0.0);
    events("set_ratio", 0.0);
    events("set_distance", 0.0);
    if has_group {
        events("group_call", 0.0);
    }
    events("set_translate", 1.0);
    events("update", 0.0);
    events("set_name", 0.0);
    events("scene_attach", 0.0);
}

/// プレビューライトの構築（0066c330）。
pub fn build_preview_light(
    has_tile: bool,
    has_light: bool,
    events: &mut dyn FnMut(&str, i32),
) {
    if has_tile {
        events("tile_reset", 0);
    }
    if !has_light {
        events("light_create", 0);
        events("light_set", 0);
        events("light_attach", 0);
    }
    events("queue_attach", 0);
}

/// 種族性別メニューの構築（0066d300）。
pub fn construct_racesex_menu(events: &mut dyn FnMut(&str, i32)) {
    events("base_init", 0);
    events("lookup_ids", 0);
    events("state_zero", 0);
    events("register_modes", 0);
    events("init_sub", 0);
    events("lookup_props", 0);
}

/// 顔生成のシーン構築（0066d560）。
pub fn build_face_scene(
    group_ready: bool,
    scene_present: bool,
    events: &mut dyn FnMut(&str, i32),
) {
    events("global_call", 0);
    if group_ready {
        events("group_reset", 0);
    }
    if scene_present {
        events("scene_fill", 0);
        events("scene_call", 0);
    }
    events("queue_init", 0);
    events("camera_create", 0);
    events("camera_params", 0);
    events("light_create", 0);
    events("light_set", 0);
    events("light_attach", 0);
    events("queue_attach", 0);
}

/// 顔生成プレビューの構築（0066d6c0）。
pub fn build_face_preview(events: &mut dyn FnMut(&str, i32)) {
    events("global_call", 0);
    events("copy_values", 0);
    events("global_call2", 0);
    events("scene_call", 0);
    events("call_a", 0);
    events("update", 0);
}

/// プレビューカメラの向き（0066e480）。
pub fn face_camera_look(
    source: (f32, f32, f32),
    target: (f32, f32, f32),
    events: &mut dyn FnMut(&str, f32),
) -> (f32, f32, f32) {
    let direction = (target.0 - source.0, target.1 - source.1, target.2 - source.2);
    let length = (direction.0 * direction.0 + direction.1 * direction.1 + direction.2 * direction.2).sqrt();
    let _ = length;
    events("set_direction", 0.0);
    events("set_position", 0.0);
    direction
}

/// シーンの更新（0066e610）。
pub fn update_face_scene(
    has_object: bool,
    object_child: bool,
    count: i32,
    events: &mut dyn FnMut(&str, i32),
) {
    events("scene_update", 0);
    if has_object && object_child {
        events("object_update", 0);
    }
    if count > 0 {
        events("player_update", 0);
    }
}

/// 顔の描画（0066fce0）。
pub fn draw_face(
    flag: bool,
    global_present: bool,
    flag2: bool,
    copy_present: bool,
    copy_active: bool,
    events: &mut dyn FnMut(&str, i32),
) {
    if flag {
        events("draw_a", 0);
    }
    if global_present {
        events("global_update", 0);
    }
    if flag2 {
        events("draw_b", 0);
        if copy_present && copy_active {
            events("copy_show", 0);
        }
    }
}

/// 顔の描画2（0066ff30）。
pub fn draw_face2(
    state: i32,
    copy_present: bool,
    copy_active: bool,
    events: &mut dyn FnMut(&str, i32),
) {
    events("global_update", 0);
    if state == 1 {
        events("draw_a", 0);
        if copy_present && copy_active {
            events("copy_show", 0);
        }
    } else {
        events("draw_b", 0);
    }
    events("call_a", 0);
}

/// 顔スライダのアクション（0066e530）。
pub fn face_slider_action(
    action: u32,
    mode: i32,
    selected_present: bool,
    events: &mut dyn FnMut(&str, i32),
) {
    if action != 0x12 && action != 0x13 && action != 0x10 {
        return;
    }
    events("iface_call", 0);
    if action == 0x13 || action == 0x10 {
        events("set_selected", 0);
        if action == 0x13 {
            events("tile_set", mode);
        }
    }
    if selected_present {
        events("apply_slider", 0);
    }
}

/// 顔のアクション（0066bad0）。
pub fn face_action(action: u32, events: &mut dyn FnMut(&str, i32)) {
    match action {
        0x14 => events("toggle", 0),
        0xd => events("tab", 1),
        0xe => events("tab", 2),
        0xf => events("tab", 3),
        0x13 => {
            events("list_select", 0);
            events("tab", 0);
        }
        0x10 => {
            events("slider_apply", 0);
            events("update", 0);
            events("tab", 0);
        }
        0x11 => {
            events("color_apply", 0);
            events("tab", 0);
        }
        5 => events("next_tab", 0),
        6 => events("prev_tab", 0),
        _ => {}
    }
}

/// 顔のタブ切替（0066bd10）。
pub fn face_tab(tab: i32, selected_present: bool, events: &mut dyn FnMut(&str, i32)) {
    events("global_call", 0);
    if selected_present {
        events("store_selected", 0);
    }
    events("list_update", 0);
    match tab {
        0 => {
            events("fill_sliders", 0);
            events("update_face", 0);
        }
        1 => {
            events("fill_parts", 0);
            events("update_face", 0);
        }
        2 => {
            events("fill_colors", 0);
        }
        _ => {}
    }
    events("set_tab", tab);
}

/// 顔生成のアクション（0066fbe0）。
pub fn facegen_action(action: u32, mode: i32, events: &mut dyn FnMut(&str, i32)) {
    match action {
        4 => {
            events("apply", 0);
            events("close", 0);
        }
        0x14 => {
            if mode != 4 && mode != 3 {
                events("preview_off", 0);
                events("copy_mode", 4);
            }
            events("global_call", 0);
        }
        0x13 => {
            events("list_select", 0);
            events("set_mode", 0);
        }
        _ => {}
    }
}

/// 種族性別のアクション（00670a30）。
pub fn racesex_menu_action(action: u32, events: &mut dyn FnMut(&str, i32)) {
    match action {
        0xd => events("tab", 1),
        0xe => events("tab", 2),
        0xf => events("tab", 3),
        0x13 => {
            events("list_select", 0);
            events("tab", 0);
        }
        0x11 => {
            events("apply_sex", 0);
            events("apply_race", 0);
            events("play_sound", 0x121);
        }
        0x10 => {
            events("set_race", 0);
            events("play_sound", 0x121);
            events("update", 0);
        }
        5 => events("next_tab", 0),
        6 => events("prev_tab", 0),
        _ => {}
    }
}

/// 種族性別タブ（00670830）。
pub fn racesex_tab(tab: i32, has_tile: bool, has_actor: bool, events: &mut dyn FnMut(&str, i32)) {
    if has_tile {
        events("tile_update", 0);
    }
    if has_actor {
        events("actor_copy", 0);
    }
    match tab {
        0 => {
            events("list_a", 0);
            events("list_b", 0);
        }
        1 => {
            events("list_c", 0);
        }
        2 => {
            events("list_d", 0);
            events("list_e", 0);
        }
        _ => {}
    }
    events("set_tab", tab);
}

/// 種族性別のタブ操作（00670e40）。
pub fn racesex_tab_action(
    action: u32,
    has_actor: bool,
    sex_value: i32,
    events: &mut dyn FnMut(&str, i32),
) {
    if action == 0x14 {
        events("actor_clear", 0);
        events("scene_update", 0);
    } else if action == 0x12 {
        if has_actor {
            events("store_sex", sex_value);
        }
        events("close", 0x12);
    }
}

/// 顔のイベント（0066b8f0）。
pub fn face_event(
    pip_present: bool,
    mode: i32,
    selection_present: bool,
    events: &mut dyn FnMut(&str, i32),
) {
    if !pip_present {
        return;
    }
    events("global_call", 0);
    events("face_call", 0);
    match mode {
        9 => {
            events("iface_call", 0);
            if selection_present {
                events("apply_selection", 0);
            }
            events("call_a", 0);
        }
        10 => {
            events("slider_apply", 0);
        }
        11 => {
            events("parts_apply", 0);
        }
        12 => {
            events("color_apply", 0);
        }
        _ => {}
    }
    events("post", 0);
}

/// Pip のサブメニュー構築（00663d00）。
pub fn build_pip_submenu(events: &mut dyn FnMut(&str, i32)) {
    events("base_init", 0);
    events("register_queue", 0);
    events("lookup_ids", 0);
    events("state_zero", 0);
    events("queue_init", 0);
}

/// Pip のアクション2（0066aee0）。
pub fn pip_action2(
    pip_present: bool,
    action: u32,
    flag: bool,
    events: &mut dyn FnMut(&str, i32),
) {
    if !pip_present {
        return;
    }
    match action {
        5 => events("update_a", 0),
        6 => events("update_b", 0),
        7 => {
            events("iface_call", 0);
            if flag {
                events("call_a", 0);
            } else {
                events("call_b", 0);
            }
        }
        _ => {}
    }
}

/// Pip のページ操作（00669c30）。
pub fn pip_page_action(
    pip_present: bool,
    action: u32,
    events: &mut dyn FnMut(&str, i32),
) {
    if !pip_present {
        return;
    }
    match action {
        0x1a => {
            events("mode_a", 0);
            events("tab", 0);
        }
        0x1b => {
            events("mode_b", 0);
            events("tab", 1);
        }
        0x1c => {
            events("mode_c", 0);
            events("tab", 2);
        }
        0x1d => {
            events("mode_d", 0);
            events("tab", 3);
        }
        0x19 => {
            events("fill_all", 0);
        }
        _ => {}
    }
}

/// Pip のタブ（0066b050）。
pub fn pip_tab(
    tab: i32,
    flag: bool,
    state_field: i32,
    has_tile: bool,
    events: &mut dyn FnMut(&str, i32),
) {
    if flag {
        events("global_call", 0);
    }
    if state_field != 0 {
        events("state_clear", 0);
    }
    if has_tile {
        events("tile_update", 0);
    }
    match tab {
        0 => events("fill_a", 0),
        1 => events("fill_b", 0),
        2 => events("fill_c", 0),
        3 => events("fill_d", 0),
        _ => {}
    }
}

/// 顔生成のタブ（00676260）。
pub fn facegen_tab(
    pip_present: bool,
    tab: i32,
    has_actor: bool,
    events: &mut dyn FnMut(&str, i32),
) {
    if !pip_present {
        return;
    }
    match tab {
        0 => {
            events("fill_a", 0);
            events("slider_call", 0);
        }
        1 => {
            events("fill_b", 0);
            events("slider_call", 0);
        }
        2 => {
            events("fill_c", 0);
        }
        3 => {
            events("fill_d", 0);
            if has_actor {
                events("actor_call", 0);
            }
        }
        _ => {}
    }
}
