//! マップメニュー系の下書き群。

/// マップメニューの構築（00666a50）: 特性IDの登録とフィールド初期化。
pub struct MapMenuInit {
    pub rotation: f32,
    pub active: bool,
    pub sound_list: u32,
    pub update_pending: bool,
    pub display_mode: u32,
    pub saved_music_volume: f32,
    pub needs_update: bool,
    pub local_map: bool,
}

pub fn init_map_menu(music_volume: f32, events: &mut dyn FnMut(&str)) -> MapMenuInit {
    for name in [
        "_Title",
        "_Value",
        "_CurrentTab",
        "_selected",
        "_TextAlpha",
        "_x",
        "_y",
        "_Magnification",
    ] {
        events(name);
    }
    MapMenuInit {
        rotation: 0.0,
        active: true,
        sound_list: 0,
        update_pending: false,
        display_mode: 32,
        saved_music_volume: music_volume,
        needs_update: true,
        local_map: false,
    }
}

/// ノートタブの充填（00664000）。
pub fn fill_notes_tab(
    menu_present: bool,
    items: &[(bool, bool)],
    alpha_marked: f32,
    alpha_normal: f32,
    base_alpha: f32,
    note_count: u8,
    player_flag_nonzero: bool,
    events: &mut dyn FnMut(&str, f32),
) {
    if !menu_present {
        return;
    }
    events("tab_reset", 0.0);
    for &(_has_name, flagged) in items {
        events("add_item", base_alpha);
        let alpha = if flagged { alpha_marked } else { alpha_normal };
        events("set_alpha", alpha);
    }
    events("tab_call", 1.0);
    events("set_callback", 0.0);
    // 正典: 表示数はメニュー自身の件数フィールド (float)count、
    // 有効化はプレイヤーのフラグ語が非ゼロかどうかを (float) 化したもの。
    events("set_showing", note_count as f32);
    events("set_enabled", player_flag_nonzero as i32 as f32);
}

/// クエストタブの充填（00664140）。
pub fn fill_quests_tab(
    items: &[bool],
    current_index: Option<usize>,
    alpha_dim: f32,
    events: &mut dyn FnMut(&str, f32),
) {
    events("menu_reset", 0.0);
    for (i, &has) in items.iter().enumerate() {
        events("add_item", 0.0);
        events("set_name", 0.0);
        events("set_selected", (current_index == Some(i)) as i32 as f32);
        events("set_alpha", if has { 255.0 } else { alpha_dim });
    }
    events("set_sort", 0.0);
    events("set_callback", 0.0);
    events("teardown_found", 0.0);
}

/// 目標タブの充填（00664ea0）。
pub fn fill_objectives_tab(
    items: &[(bool, bool, bool, bool)],
    has_active: bool,
    modern: bool,
    events: &mut dyn FnMut(&str, i32),
) {
    events("clear_objectives", 0);
    events("clear_quests", 0);
    for &(displayed, completed, quest_completed, is_active_quest) in items {
        if !displayed {
            continue;
        }
        events("add_objective", 0);
        if completed {
            events("objective_done", 128);
        } else if quest_completed {
            events("objective_quest_done", 128);
        } else {
            events("objective_open", 255);
        }
        let _ = is_active_quest;
        events("maybe_add_quest", 0);
    }
    events("sort_objectives", 0);
    events("sort_quests", 0);
    events("quests_call", 1);
    if has_active {
        events("select_active", 0);
        if modern {
            events("hud_focus", 0);
            events("quests_update", 0);
        }
    } else {
        events("objectives_callback", 0);
    }
}

/// マーカー全消去（00662a90）。
pub fn clear_markers(first_present: bool, rest_count: usize, events: &mut dyn FnMut(&str, i32)) {
    if first_present {
        events("remove_child", 0);
        events("clear_child", 0);
        events("delete_child", 0);
    }
    for _ in 0..rest_count {
        events("remove_child", 0);
        events("clear_child", 0);
        events("delete_child", 0);
    }
}

/// マップ更新のディスパッチ（00663b00）。
pub fn map_update(mode: i8, events: &mut dyn FnMut(&str, i32)) {
    match mode {
        0 | 3 => {
            events("player_move", 0);
            if mode == 0 {
                events("clear_markers", 0);
            }
            events("place_marker", 0);
        }
        1 => {
            events("player_move_alt", 0);
            events("clear_markers", 0);
        }
        _ => {}
    }
    events("reset_position", 0);
    events("cursor_position", 0);
    events("tile_show", 0);
}

/// タブ切替（00667220）。
pub fn switch_map_tab(tab: u32, events: &mut dyn FnMut(&str, i32)) {
    events("reset_lists", 0);
    events("tile_show", 0);
    match tab {
        0x1c => {
            events("begin_or_fill", 0);
        }
        0x1d => {
            events("copy_field", 0);
            events("fill_local", 0);
        }
        0x1e => {
            events("fill_world", 0);
        }
        0x1f => {
            events("fill_notes", 0);
            events("select_note", 0);
        }
        0x20 => {
            events("fill_quests", 0);
            events("focus_quest", 0);
        }
        _ => {}
    }
}

/// マップメニューのイベント（00666e00）。
#[allow(clippy::too_many_arguments)]
pub fn map_menu_event(
    gate_open: bool,
    has_sound: bool,
    sound_playing: bool,
    sound_flag: &mut bool,
    index: &mut u32,
    saved_stamp: &mut u32,
    now: u32,
    pip_ready: bool,
    mode: i32,
    cursor_unavailable: bool,
    cursor_flag: &mut bool,
    highlight: (f32, f32),
    bounds: (f64, f64),
    stamp: u32,
    interval: f32,
    note_selected: bool,
    pending: bool,
    events: &mut dyn FnMut(&str, i32),
) {
    if gate_open && has_sound && sound_playing {
        events("sound_stop", 0);
        *sound_flag = true;
        *saved_stamp = now;
    } else if !gate_open && has_sound && *sound_flag {
        events("sound_resume", 0);
        *sound_flag = false;
        *index += now - *saved_stamp;
    }
    if !pip_ready {
        return;
    }
    if gate_open {
        match mode {
            0x1c => {
                events("reset_count", 0);
                for _ in 0..25 {
                    events("clear_slot", 0);
                }
                // break が無く 0x1d へ落ちる。
                map_highlight(cursor_unavailable, highlight, bounds, events);
            }
            0x1d => {
                map_highlight(cursor_unavailable, highlight, bounds, events);
            }
            0x1f => {
                if stamp != 0 && (now.wrapping_sub(stamp) as f32) >= interval * 1000.0 && note_selected {
                    events("note_highlight", 0);
                    events("note_select", 1);
                    events("state_clear", 0);
                }
            }
            0x20 => {
                events("tab_action", 0);
            }
            _ => {}
        }
        *cursor_flag = false;
    } else if !*cursor_flag && !cursor_unavailable && mode <= 0x1d {
        events("cursor_show", 0);
        *cursor_flag = true;
    }
    if pending || has_sound {
        events("sound_update", 0);
    }
}

fn map_highlight(
    cursor_unavailable: bool,
    highlight: (f32, f32),
    bounds: (f64, f64),
    events: &mut dyn FnMut(&str, i32),
) {
    if !cursor_unavailable {
        let (x, y) = highlight;
        if x < 0.0 || y < 0.0 || x as f64 > bounds.0 || y as f64 > bounds.1 {
            events("cursor_parent_show", 0);
        } else {
            events("cursor_parent_hide", 0);
            events("handle_selection", 0);
        }
        events("set_highlight", 0);
        events("refresh", 0);
    }
}
