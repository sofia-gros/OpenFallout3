//! ホロテープ再生・メッセージキー・残りの小物系の下書き群。

/// ホロテープ停止（006649e0）。
pub fn stop_holotape(
    current_playing: bool,
    has_current: bool,
    volume: &mut f32,
    current: &mut Option<usize>,
    start_time: &mut u32,
    loading: &mut bool,
    events: &mut dyn FnMut(&str, i32),
) {
    if has_current && current_playing {
        events("current_stop", 0);
    }
    events("sounds_clear", 0);
    events("subtitles_clear", 0);
    *volume = 0.0;
    *current = None;
    *start_time = 0;
    *loading = false;
    events("play_stop_sound", 0x121);
    events("audio_reset", 0);
    events("flag_clear", 0);
}

/// ホロテープ再生の更新（00664aa0）。
/// sounds は (再生中か, 長さ。None=未準備) の列。
#[allow(clippy::too_many_arguments)]
pub fn holotape_update(
    loading: &mut bool,
    sounds: &[(bool, Option<i32>)],
    current: &mut Option<usize>,
    volume: &mut f32,
    start_time: &mut u32,
    advance_stamp: &mut u32,
    fade_duration: f32,
    now: u32,
    suffix: &str,
    events: &mut dyn FnMut(&str, String),
) {
    if *loading {
        let mut all_ready = true;
        let mut none_playing = true;
        let mut total: i32 = 0;
        let mut count: i32 = 0;
        for (i, &(playing, duration)) in sounds.iter().enumerate() {
            if playing {
                none_playing = false;
                if current.is_none() {
                    *current = Some(i);
                }
                match duration {
                    None => all_ready = false,
                    Some(d) => {
                        total += d;
                        count += 1;
                    }
                }
            }
        }
        if none_playing {
            events("stop", String::new());
            events("fade_audio", format!("{}", fade_duration));
        } else if all_ready {
            *loading = false;
            *volume = ((count - 1) * 500 + total) as f32;
            events("current_play", String::new());
            *start_time = now;
            events("show_subtitle", "0".to_string());
            events("subtitles_advance", String::new());
        }
    } else if *volume > 0.0 {
        let mut offset = now.wrapping_sub(*start_time) as f32;
        if offset > *volume {
            offset = *volume;
        }
        let remaining = (*volume - offset) as i32;
        events(
            "info_text",
            format!(
                "{:02}:{:02}:{:01} {}",
                remaining / 60000,
                remaining % 60000 / 1000,
                remaining % 1000 / 100,
                suffix
            ),
        );
        events("completion", format!("{}", offset / *volume));
    }
    if let Some(ci) = *current {
        let playing = sounds.get(ci).map(|s| s.0).unwrap_or(false);
        if !playing {
            if *advance_stamp == 0 {
                *advance_stamp = now;
            }
            if ci + 1 < sounds.len() && now.wrapping_sub(*advance_stamp) > 500 {
                *current = Some(ci + 1);
                events("current_play", String::new());
                *advance_stamp = 0;
                events("show_subtitle", "1".to_string());
                events("subtitles_advance", String::new());
            } else if ci + 1 >= sounds.len() {
                events("info_text", format!("00:00:0 {}", suffix));
                events("completion", "1".to_string());
                events("tile_reset", String::new());
                events("stop", String::new());
            }
        }
    }
}

/// メッセージメニューのキー処理（006694d0）。
/// 戻り値: (モード, 選択添字)。モード 6=確定、-1=取消。
pub fn message_menu_key(
    entry_index: usize,
    entry_count: usize,
    warning_context: i32,
    button_count: i32,
    hotkeys: &str,
    key: i32,
    has_entry: bool,
) -> Option<(i32, i32)> {
    if entry_index >= entry_count || !has_entry {
        return None;
    }
    if key == 1 && warning_context != 0x17 {
        return Some((6, button_count - 1));
    }
    if key == 0x20 {
        return Some((-1, 0));
    }
    if !hotkeys.is_empty() {
        let key_upper = (key as u8 as char).to_ascii_uppercase();
        for (i, ch) in hotkeys.chars().enumerate() {
            if ch.to_ascii_uppercase() == key_upper {
                return Some((6, i as i32));
            }
        }
    }
    None
}

/// メニュー表示（0066aa00）。
pub fn show_menu_simple(menu_present: bool, check: bool, events: &mut dyn FnMut(&str, i32)) {
    if !menu_present {
        return;
    }
    events("set_shown", 0x1772);
    if check {
        events("refresh_a", 0);
    } else {
        events("refresh_b", 0);
    }
}

/// 色チャンネルの適用（0066ba80）。
pub fn apply_color_channels(items: &[u32], packed: u32, events: &mut dyn FnMut(&str, u32)) {
    let r = packed & 0xff;
    let g = (packed >> 8) & 0xff;
    let b = (packed >> 16) & 0xff;
    for &kind in items {
        match kind {
            0x1d => events("set_channel", r),
            0x1e => events("set_channel", g),
            0x1f => events("set_channel", b),
            _ => {}
        }
    }
}

/// 顔生成の再試行（0066d8b0）。
pub fn facegen_retry(code: i32, step: &mut dyn FnMut(i32, i32, bool) -> bool) {
    let mut i: u32 = 0;
    if code == 0x21 {
        loop {
            if !step(10, 0x13, false) {
                return;
            }
            let old = i;
            i += 1;
            if old >= 3 {
                break;
            }
        }
    } else if code == 0x22 {
        loop {
            if !step(0x13, 0x14, true) {
                return;
            }
            let old = i;
            i += 1;
            if old >= 3 {
                break;
            }
        }
    }
}

/// 修理選択メッセージ（006723e0）。
#[allow(clippy::too_many_arguments)]
pub fn repair_selection_message(
    message: u32,
    selected_present: bool,
    broken_present: bool,
    selected_is_broken: bool,
    list_count: u32,
    tile_index: i32,
    saved_index: &mut i32,
    scroll_step: f32,
    input_amount: f64,
    input_restriction: f64,
    setting_value: f32,
    broken_kind: u8,
    selected_kind: u8,
    chosen_value: f64,
    left_value: f64,
    right_value: f64,
    computed_value: f64,
    events: &mut dyn FnMut(&str, String),
) {
    if message != 14 {
        return;
    }
    let index = if selected_present { tile_index } else { 0 };
    if *saved_index != index {
        let amount = if *saved_index < index { scroll_step } else { -scroll_step };
        events("scroll", format!("{}", amount));
        *saved_index = index;
    }
    if !selected_present || !broken_present {
        return;
    }
    if selected_is_broken {
        if list_count > 1 {
            events("show_text", "default".to_string());
        }
        events("line_alpha", "128".to_string());
        return;
    }
    let amount = input_amount as f32;
    let restriction = input_restriction as i32;
    if restriction > 100 {
        events("show_text", format!("{}%", setting_value * 10.0));
        events("line_alpha", "128".to_string());
        return;
    }
    if restriction > 0 {
        events("show_text", format!("{}%", restriction));
        events("line_alpha", "128".to_string());
        return;
    }
    events("line_alpha", "255".to_string());
    events("chosen_set", format!("{}", amount));
    events("chosen_show", "1".to_string());
    events("hidden_hide", "0".to_string());
    if broken_kind == 40 {
        events("value_label", "a".to_string());
        events("value_set", "computed_a".to_string());
    } else if selected_kind == 24 {
        events("value_label", "b".to_string());
        events("value_set", "computed_b".to_string());
    }
    let scaled = ((chosen_value - left_value) * 100.0) as f32;
    let bonus = (computed_value - right_value) as f32;
    let bonus = if bonus > 0.0 { bonus } else { 0.0 };
    let scaled_pos = if scaled > 0.0 { scaled } else { 0.0 };
    events("label1", format!("+{}%", (scaled_pos + 0.5) as i32));
    events("label2", format!("+{}", (bonus + 0.5) as i32));
}

/// 修理対象の選択（00672d90）。
#[allow(clippy::too_many_arguments)]
pub fn select_repair_item(
    menu_present: bool,
    has_item: bool,
    health_percent: f32,
    form_type: u8,
    armor_raw: u16,
    value_a: i32,
    value_b: i32,
    caps_count: i32,
    cursor_unavailable: bool,
    events: &mut dyn FnMut(&str, i32),
) {
    if !menu_present {
        return;
    }
    let health = (health_percent as f64 / 100.0) as f32;
    events("set_health", health as i32);
    events("show_health", 1);
    if form_type == 0x28 {
        events("value_label", 0);
        events("value_set", value_a);
    } else {
        events("value_label", 1);
        let _ = armor_raw;
        events("value_set", value_b);
    }
    if has_item {
        events("set_name", 0);
        events("rebuild_list", 0);
    }
    events("register_rows", 0);
    events("sort_rows", 0);
    events("set_caps", caps_count);
    if has_item && cursor_unavailable {
        events("hud_show_selected", 0);
    }
    events("handle_count", 0);
    if has_item {
        events("call_flag", 1);
        events("play_sound", 6);
    }
}

/// 表示メニューの音声付きリフレッシュ（006731d0）。
pub fn display_menu_refresh(sound_value: i32, events: &mut dyn FnMut(&str, i32)) {
    events("play_sound", sound_value);
    events("set_shown", 0x1772);
    events("refresh", 0);
}

/// 複合コントロールの構築（00676a80）。
pub fn build_multi_control(value: i32, controls: &[i32]) -> (i32, Vec<i32>) {
    (value, controls.to_vec())
}

/// タイルのフェード（0067a5f0）。
pub fn fade_tile(
    show: bool,
    trait_id: i32,
    alpha: f32,
    duration: f32,
    default_duration: f32,
    events: &mut dyn FnMut(&str, f32),
) {
    let _trait = if trait_id == i32::MIN { -2 } else { trait_id };
    let duration = if duration < 0.0 { default_duration } else { duration };
    if show && alpha < 255.0 {
        events("fade", 255.0);
        let _ = duration;
    } else if !show && alpha > 0.0 {
        events("fade", 0.0);
    }
}

/// 有効フラグの設定（0067a7f0／0067a9c0／0067aab0）。
pub fn set_enabled_flag(value: u8, events: &mut dyn FnMut(&str, f32)) {
    events("set_enabled", value as f32);
}

/// インターフェースフラグの設定（0067b040）。
pub fn set_interface_flags(flags_a: &mut u32, flags_b: &mut u32, manager_byte: &mut u8, events: &mut dyn FnMut(&str, i32)) {
    *flags_a |= 1;
    *flags_b |= 1;
    events("manager_call", 0);
    *manager_byte = 1;
}

/// オプション全体のリフレッシュ（0067bd60）。
pub fn refresh_all_options(
    flags: &mut u32,
    callbacks: &[bool],
    is_slider_sync: &[bool],
    selected: &mut Option<usize>,
    events: &mut dyn FnMut(&str, i32),
) {
    *flags &= !0x20;
    for (i, &has) in callbacks.iter().enumerate() {
        if has {
            events("option_update", i as i32);
        }
        if is_slider_sync.get(i).copied().unwrap_or(false) {
            *selected = Some(i);
        }
    }
    *flags |= 0x20;
}

/// キー→値マップの検索（0067c040）。
pub fn map_find(entries: &[Option<(u32, i32)>], key: u32) -> Option<i32> {
    for entry in entries {
        match entry {
            None => return None,
            Some((k, v)) => {
                if *k == key {
                    return Some(*v);
                }
            }
        }
    }
    None
}

/// リストの整列（0067cf50）。
pub fn sort_list_in_place(items: &[i32], compare: &dyn Fn(i32, i32) -> i32) -> Vec<i32> {
    let count = items.iter().filter(|&&x| x != 0).count();
    let mut head: Vec<i32> = items.iter().take(count).copied().collect();
    // 正典はシェルソート（不安定）: gap を 1 から末尾添字 / 9 を超える
    // まで 3 倍 +1 で増やし、その後 gap を 3 で割りながら挿入ソート。
    let last = count as i32 - 1;
    let mut gap: i32 = 1;
    let limit = last / 9;
    while gap <= limit {
        gap = 3 * gap + 1;
    }
    while gap > 0 {
        let mut i = gap;
        while i <= last {
            let mut j = i;
            let value = head[i as usize];
            while j >= gap && compare(value, head[(j - gap) as usize]) < 0 {
                head[j as usize] = head[(j - gap) as usize];
                j -= gap;
            }
            head[j as usize] = value;
            i += 1;
        }
        gap /= 3;
    }
    head
}

/// タイルラベルの充填（0067d860）。
pub fn fill_tile_label(
    has_tile: bool,
    has_object: bool,
    trait_done: bool,
    kind: i32,
    use_const_value: bool,
    field8: i32,
    field14: i32,
    const_value: i32,
    events: &mut dyn FnMut(&str, i32),
) {
    if !has_tile || !has_object {
        return;
    }
    if trait_done {
        return;
    }
    match kind {
        1 => events("set_text_a", 0),
        2 => events("set_text_b", 0),
        _ => {
            events("object_update", 0);
            events("set_text_value", field8);
        }
    }
    let value = if use_const_value {
        const_value
    } else {
        events("object_update", 0);
        field14
    };
    events("set_second", value);
    events("set_done", 1);
}

/// リストの再番号付け（0067de20）。
pub fn renumber_list(
    entries: &[Option<bool>],
    scroll_offset: &mut f32,
    counter: &mut u16,
    events: &mut dyn FnMut(&str, i32),
) {
    *scroll_offset = 0.0;
    *counter = 0;
    for entry in entries {
        match entry {
            None => break,
            Some(false) => {
                events("set_index", *counter as i32);
                *counter = counter.wrapping_add(1);
                events("scroll_to", 0);
            }
            Some(true) => {}
        }
    }
    events("scroll_step", 0);
    events("apply_selection", 0);
}

/// 対象表示の更新（0067e360）。
#[allow(clippy::too_many_arguments)]
pub fn update_target_display(
    flags: &mut u32,
    has_target: bool,
    cursor_unavailable: bool,
    timer_enabled: bool,
    is_special: bool,
    language_french: bool,
    name_present: bool,
    quest_shown: bool,
    events: &mut dyn FnMut(&str, String),
) {
    if (*flags >> 18) & 1 != 0 {
        *flags &= !0x40000;
        return;
    }
    let mut shown = [false; 3];
    let mut primary = false;
    if has_target {
        if cursor_unavailable && timer_enabled {
            events("timer_start", String::new());
            primary = true;
            events("hide_primary", String::new());
        } else {
            primary = quest_shown;
        }
        if is_special {
            events("set_name_special", String::new());
            shown[0] = true;
        } else {
            events("object_update", String::new());
            events("set_name", String::new());
            shown[0] = name_present;
            let sep = if language_french { " " } else { "" };
            events("set_detail_a", format!("detail{}", sep));
            shown[1] = true;
            events("set_detail_b", format!("detail{}", sep));
            shown[2] = true;
        }
    } else if cursor_unavailable {
        events("timer_clear", String::new());
    }
    events("set_has_target", format!("{}", has_target as i32));
    events("set_primary", format!("{}", primary as i32));
    events("set_show0", format!("{}", shown[0] as i32));
    events("set_show1", format!("{}", shown[1] as i32));
    events("set_show2", format!("{}", shown[2] as i32));
}
