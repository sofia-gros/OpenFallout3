//! 入力捕捉・マップ表示・残りの計算系の下書き群。

/// 入力捕捉ポーリング（0067ff10）。
/// 戻り値: フラグビットが立っていれば 1、なければ 0。
#[allow(clippy::too_many_arguments)]
pub fn capture_input_poll(
    flags: &mut u32,
    mode: i32,
    tile_selected: bool,
    tile_value: f32,
    list_ready: bool,
    any_key_down: bool,
    cursor_unavailable: bool,
    axis: (i32, i32),
    scan: &mut dyn FnMut(i32) -> Option<bool>,
    events: &mut dyn FnMut(&str, i32),
) -> i32 {
    if (*flags >> 12) & 1 == 0 {
        return 0;
    }
    if tile_selected {
        if tile_value == 0.0 {
            events("rebuild_list", 0);
            events("fade", 0);
            events("set_cursor_flag", (!cursor_unavailable) as i32);
        } else if list_ready && !any_key_down {
            let mut found = false;
            match mode {
                2 => {
                    let mut i = 0;
                    loop {
                        match scan(i) {
                            None => break,
                            Some(hit) => {
                                events("sleep", 10);
                                if hit {
                                    found = true;
                                }
                            }
                        }
                        i += 1;
                        if found {
                            break;
                        }
                    }
                    if !found {
                        let mut j = 0;
                        loop {
                            match scan(0x100 + j) {
                                None => break,
                                Some(hit) => {
                                    events("sleep", 10);
                                    if hit {
                                        found = true;
                                    }
                                }
                            }
                            j += 1;
                            if found {
                                break;
                            }
                        }
                    }
                    events("check_unbind", 0);
                }
                1 => {
                    let mut i = 0;
                    loop {
                        match scan(i) {
                            None => break,
                            Some(hit) => {
                                events("sleep", 10);
                                if hit {
                                    found = true;
                                }
                            }
                        }
                        i += 1;
                        if found {
                            break;
                        }
                    }
                    events("check_unbind", 0);
                }
                0 => {
                    let mut i = 0;
                    while i & 0x100 == 0 {
                        if let Some(hit) = scan(i) {
                            found = hit || i == 1;
                            events("sleep", 10);
                            if !found {
                                events("send_key_message", 0);
                            }
                            break;
                        }
                        i += 1;
                    }
                }
                _ => {}
            }
            if found {
                events("list_reset", 1);
                events("list_clear_sel", 1);
                events("register_visitor", 0);
                events("set_title", mode);
                *flags |= 2;
            }
        }
        if cursor_unavailable && list_ready {
            if axis.0.abs() > 0x21f1 || axis.1.abs() > 0x21f1 {
                events("sleep", 10);
                events("send_axis_message", 0);
            }
        }
    }
    1
}

/// マップ画面のタイトルと時刻（006673f0）。
pub fn map_titles_and_time(
    menu_present: bool,
    state_ready: bool,
    hour_value: f32,
    date_text: &str,
    language_english: bool,
    events: &mut dyn FnMut(&str, String),
) {
    if !menu_present || !state_ready {
        return;
    }
    let hours = hour_value as i32;
    let minutes = ((hour_value - hours as f32) * 60.0) as i32;
    events("time_text", format!("{}, {}:{:02}", date_text, hours, minutes));
    events("player_name", String::new());
    if !language_english {
        for i in 1..=5 {
            events("title_a", format!("{}", i));
        }
        events("refresh_a", String::new());
        for i in 1..=4 {
            events("title_b", format!("{}", i));
        }
        events("refresh_b", String::new());
        events("title_child", String::new());
        events("title_headline", String::new());
    }
    events("switch_tab", String::new());
}

/// 種族性別メニューの終了処理（0066c550）。
pub fn racesex_close(
    menu_present: bool,
    check_result: i32,
    cursor_available: bool,
    items: &[Option<i32>],
    events: &mut dyn FnMut(&str, i32),
) {
    if !menu_present {
        return;
    }
    if check_result == 1 {
        if !cursor_available {
            return;
        }
        events("try_show_linked", 0);
        return;
    }
    events("global_call", 0);
    events("set_shown", 0x1772);
    events("menu_refresh", 0);
    events("menu_clear", 0);
    events("maybe_sound", 0);
    for item in items {
        if let Some(value) = item {
            events("apply_item", *value);
            events("delete_item", 0);
        }
    }
    events("player_set_flag", 0);
    events("player_mark", 1);
}

/// オプションタイルの同期（0067c780）。
pub fn sync_option_tile(
    has_option: bool,
    tile_found: bool,
    kind: i32,
    current: i32,
    count: u32,
    has_labels: bool,
    dim_const: f32,
    events: &mut dyn FnMut(&str, f32),
) {
    if !has_option {
        return;
    }
    if !tile_found {
        return;
    }
    if kind == 2 {
        events("set_value", current as f32);
    } else if has_labels && current >= 0 && (current as u32) <= count.wrapping_sub(1) {
        events("set_label", current as f32);
    }
    if kind == 0 {
        events("set_state", 1.0);
        return;
    }
    if current == 0 {
        events("set_state", dim_const);
        return;
    }
    if current == count as i32 - 1 {
        events("set_state", 0.0);
        return;
    }
    events("set_state", 1.0);
}

/// スライダのドラッグ（0067d260）。
pub fn slider_drag(
    event: i32,
    found: bool,
    is_selected_tile: bool,
    scale: f64,
    mouse_y: f32,
    tile_x: f32,
    control_scale: f64,
    tile_width: f64,
    count: u32,
    index: &mut i32,
    events: &mut dyn FnMut(&str, i32),
) -> bool {
    if event != 0x66 {
        return false;
    }
    if !found {
        return false;
    }
    if !is_selected_tile {
        return false;
    }
    let old = *index;
    let pixel = (scale * 0.5 + mouse_y as f64) as i32;
    let delta = pixel as f32 - tile_x;
    let scaled = delta as f64 * control_scale;
    let position = (scaled / tile_width) as f32;
    let mut new_index = position.ceil() as i32;
    if new_index < 0 {
        new_index = 0;
    } else if (new_index as u32) > count.wrapping_sub(1) {
        new_index = count.wrapping_sub(1) as i32;
    }
    *index = new_index;
    if old != new_index {
        events("selection_changed", new_index);
        return true;
    }
    false
}

/// クエストタイルの表示（0067d710）。
pub fn show_quest_tile(
    entry_present: bool,
    object_present: bool,
    object_width: u32,
    object_height: u32,
    mode_field_zero: bool,
    saved_value: i32,
    events: &mut dyn FnMut(&str, i32),
) -> bool {
    if entry_present && object_present {
        events("bind_object", 0);
        events("set_height", object_height as i32);
        events("set_width", object_width as i32);
        if mode_field_zero {
            events("mode_call", saved_value);
        }
        return true;
    }
    false
}

/// 要求の適用（00675d90）。
pub fn apply_request(index: u32, values: &[u32], resolve: &mut dyn FnMut(u32) -> u32, events: &mut dyn FnMut(&str, u32)) {
    let resolved = resolve(index);
    let value = values.get(resolved as usize).copied().unwrap_or(0);
    events("apply", value);
}

/// モード述語（0067bdd0）。
pub fn mode_predicate(mode: i32, cursor_unavailable: bool, device_check: &dyn Fn(i32) -> bool) -> bool {
    if mode == 255 {
        return false;
    }
    if cursor_unavailable {
        return mode == 3;
    }
    mode != 3 && device_check(mode)
}

/// モード巡回（0067be30）。
pub fn cycle_mode(mode: &mut i32, device_check: &dyn Fn(i32) -> bool, cursor_unavailable: bool) {
    let mut tries: u8 = 4;
    loop {
        *mode += 1;
        if *mode >= 4 {
            *mode = 0;
        }
        if mode_predicate(*mode, cursor_unavailable, device_check) {
            return;
        }
        tries -= 1;
        if tries == 0 {
            break;
        }
    }
}

/// アクター値の合計（00674df0）。
pub fn actor_value_sum(values: &[i32; 12]) -> i32 {
    values[5] + values[6] + values[7] + values[8] + values[9] + values[10] + values[11]
}

/// メッセージ項目の構築（006698e0）。
pub struct MessageEntry {
    pub icon: String,
    pub title: Option<String>,
    pub message: String,
    pub buttons_text: String,
    pub hotkeys: String,
    pub first_result: i32,
    pub warning_context: i32,
}

pub fn build_message_entry(
    message: &str,
    icon: &str,
    title: Option<&str>,
    first_result: i32,
    warning_context: i32,
    button_texts: &[&str],
) -> MessageEntry {
    let mut entry = MessageEntry {
        icon: icon.to_string(),
        title: None,
        message: message.to_string(),
        buttons_text: String::new(),
        hotkeys: String::new(),
        first_result,
        warning_context,
    };
    if let Some(t) = title {
        if !t.is_empty() {
            entry.title = Some(t.to_string());
        }
    }
    let mut iter = button_texts.iter();
    let mut current: &str = iter.next().copied().unwrap_or("");
    while !current.is_empty() {
        let mut s = current.to_string();
        if let Some(pos) = s.find('&') {
            let hot: String = s.chars().skip(pos + 1).take(1).collect();
            entry.hotkeys.push_str(&hot);
            s.remove(pos);
        }
        if s != " " {
            entry.buttons_text.push_str(&s);
        }
        entry.buttons_text.push(';');
        current = iter.next().copied().unwrap_or("");
    }
    entry
}

/// 操作設定の再読込トリガ（0067d6b0）。
pub fn controls_reload_trigger(
    menu_present: bool,
    check_result: i32,
    mode: i32,
    flags: &mut u32,
    events: &mut dyn FnMut(&str, i32),
) {
    if !menu_present || check_result != 1 {
        return;
    }
    events("reload_bindings", mode);
    *flags |= 2;
    events("register_visitor", 0);
}

/// スライダ同期（00679b80）。
pub fn slider_sync(
    menu_present: bool,
    bit5: bool,
    index: i32,
    count: u32,
    low: f32,
    high: f32,
    current: f32,
    round: &mut dyn FnMut(f32, f32) -> f32,
    state: &mut (i32, i32),
    events: &mut dyn FnMut(&str, f32),
) {
    if menu_present && bit5 {
        let t = index as f32 / (count.wrapping_sub(1)) as f32;
        let v = low + (high - low) * t;
        events("set_value", v);
        return;
    }
    let n = count.wrapping_sub(1) as f32;
    state.0 = round(((current - low) / (high - low)) * n, 1.0) as i32;
    state.1 = round(((1.0 - low) / (high - low)) * n, 1.0) as i32;
}

/// メニュー初期化フラグ（0067a7d0）。
pub fn menu_init_flag(flags: &mut u32, events: &mut dyn FnMut(&str, i32)) {
    if (*flags as u8) & 1 == 0 {
        *flags |= 0x10;
        events("init", 0);
    }
}
