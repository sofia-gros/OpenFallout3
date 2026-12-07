//! 本・端末メニュー系の下書き群。

/// 本の所持数増加（00676940）。
pub fn increase_book_count(
    terminal_present: bool,
    book_id: i32,
    count_of: &mut dyn FnMut(i32) -> i32,
    current_total: &mut dyn FnMut() -> i32,
    limit: i32,
    events: &mut dyn FnMut(&str, i32),
) {
    if !terminal_present {
        return;
    }
    if book_id != -1 {
        let n = count_of(book_id);
        if n < 10 {
            events("play_sound", 0x121);
        }
        if current_total() < limit {
            let mut v = n + 1;
            if v >= 10 {
                v = 10;
            }
            events("set_count", v);
        }
    }
    events("refresh_callbacks", 0);
}

/// 本の所持数減少（00676880）。
pub fn decrease_book_count(
    terminal_present: bool,
    index: i32,
    count_of: &mut dyn FnMut(i32) -> i32,
    events: &mut dyn FnMut(&str, i32),
) {
    if terminal_present {
        if index != -1 {
            let count = count_of(index);
            if count > 1 {
                events("play_sound", 0x121);
            }
            let mut next = count - 1;
            if next <= 1 {
                next = 1;
            }
            events("set_count", next);
        }
        events("refresh_callbacks", 0);
    }
}

/// ページ送り（00675a00）。
pub struct PageState {
    pub page: i32,
    pub forward_flag: bool,
}

pub fn turn_page(
    state: &mut PageState,
    forward: bool,
    controller_present: bool,
    forward_names: &[i32],
    backward_names: &[i32],
    events: &mut dyn FnMut(&str, i32),
    find_sequence: &mut dyn FnMut(i32) -> bool,
) -> bool {
    if forward {
        state.forward_flag = true;
        if state.page < 9 {
            state.page += 1;
            events("play_sound", 0x121);
        } else {
            return false;
        }
    } else {
        state.forward_flag = false;
        if state.page >= 1 {
            state.page -= 1;
            events("play_sound", 0x121);
        } else {
            return false;
        }
    }
    events("release_sound", 0);
    events("get_controller", 0);
    if !controller_present {
        return true;
    }
    let name = if state.forward_flag {
        if state.page <= 0 {
            return true;
        }
        forward_names[state.page as usize]
    } else {
        backward_names[state.page as usize]
    };
    if find_sequence(name) {
        events("reset_time", 0);
        events("start_sequence", 0);
        events("set_controller_flag", 8);
        events("set_sequence_field", 0);
    }
    true
}

/// コールバック群の実行（006763b0）: 現在グループの第一群→第二群の順。
pub fn run_callback_group(
    index: i32,
    first: &[i32],
    second: &[i32],
    events: &mut dyn FnMut(&str, i32),
) {
    if index >= 9 {
        return;
    }
    for &id in first {
        events("first", id);
    }
    for &id in second {
        events("second", id);
    }
}

/// 端末の適用＋更新（00676a20 は引数 1、00676a50 は引数 0）。
pub fn apply_and_refresh(terminal_present: bool, flag: bool, value: i32, events: &mut dyn FnMut(&str, i32)) {
    if terminal_present && flag {
        events("apply", value);
        events("refresh", 0);
    }
}

/// 本メニューのキー処理（00674d80）。
pub fn handle_book_key(key: i32, events: &mut dyn FnMut(&str, i32)) -> bool {
    let mut handled = false;
    if key == -2147483647 || key == -2147483646 {
        events("scroll", (key == -2147483647) as i32);
        handled = true;
    }
    if key == -2147483645 || key == -2147483644 {
        events("zoom", (key != -2147483645) as i32 + 3);
        handled = true;
    }
    handled
}

/// モード解決（00675be0）。
pub fn resolve_mode(mode: i32, override_mode: i32, flag_a: bool, flag_b: bool) -> i32 {
    let mut result = mode;
    if result > 0 && result < 9 {
        if flag_a && !flag_b && result == 8 {
            result = override_mode;
        }
        return result + 4;
    }
    -1
}

/// 残量表示（00675de0）。
pub fn show_remaining(diff: i32, events: &mut dyn FnMut(&str, i32)) {
    if diff > 1 {
        events("set_text", 0);
        return;
    }
    if diff == 1 {
        events("set_value_mid", 0);
    } else if diff == 0 {
        events("set_value_last", 0);
    }
}

/// 2桁表示（00675e50）。
pub fn show_two_digits(
    has_first: bool,
    has_second: bool,
    diff: i32,
    events: &mut dyn FnMut(&str, i32),
) {
    if !has_first || !has_second {
        return;
    }
    if diff == 0 {
        events("flag_first_on", 0);
        events("flag_second_on", 0);
        return;
    }
    let tens = diff / 10;
    let ones = diff % 10;
    if tens > 0 {
        events("flag_first_off", 0);
        events("apply_first", tens);
    } else {
        events("flag_first_on", 0);
    }
    events("flag_second_off", 0);
    events("apply_second", ones);
}

/// フラグ設定（00675f10）: 判定結果でビットを消す／立て、条件が合えば再度立てる。
pub fn update_mode_flag(
    kind: i32,
    flag_a: bool,
    flag_b: bool,
    mode_is_8: bool,
    subject_differs: bool,
    flags: &mut u32,
) {
    if kind > 1 {
        *flags &= !1;
    } else {
        *flags |= 1;
    }
    if flag_a && !flag_b && mode_is_8 && subject_differs {
        *flags |= 1;
    }
}

/// 本のフラグ設定（00675f80）。
pub fn update_book_flag(
    count: i32,
    terminal_present: bool,
    total: i32,
    limit: i32,
    flag_a: bool,
    flag_b: bool,
    terminal_mode: i32,
    terminal_field: i32,
    id: i32,
    flags: &mut u32,
) {
    if count >= 10 || (terminal_present && total >= limit) {
        *flags |= 1;
    } else {
        *flags &= !1;
    }
    if flag_a && !flag_b && terminal_mode == 8 && id != terminal_field + 4 {
        *flags |= 1;
    }
}

/// 時刻ラベル（00674820）。
pub fn format_time_label(time: f32, weekday: &str, month: &str, am: &str, pm: &str) -> String {
    let mut hour = time as i32;
    let minute = ((time - hour as f32) * 60.0) as i32;
    if time >= 0.0 && time < 1.0 {
        hour = 12;
    } else if time >= 13.0 {
        hour -= 12;
    }
    format!(
        "{}, {}, {}:{:02} {}",
        weekday,
        month,
        hour,
        minute,
        if time < 12.0 { am } else { pm }
    )
}

/// 睡眠ラベル（006746b0）。
pub fn update_sleep_label(
    current: f32,
    stored: &mut f32,
    tile_active: bool,
    prefix_positive: &str,
    prefix_negative: &str,
    round_const: f64,
    events: &mut dyn FnMut(&str, i32),
) -> Option<String> {
    if current == *stored {
        return None;
    }
    if tile_active {
        events("notify", 4);
    }
    let v = current;
    *stored = v;
    let prefix = if v > 0.0 { prefix_positive } else { prefix_negative };
    let rounded = (v as f64 + round_const) as f32 as i32;
    Some(format!("{} {}", rounded, prefix))
}

/// キーでの値調整（00674790）。
pub fn adjust_by_key(
    tile_active: bool,
    key: i32,
    current: f32,
    step_up: f32,
    step_down: f32,
    events: &mut dyn FnMut(&str, f32),
) -> bool {
    let mut done = false;
    if tile_active && (key == 0xf || key == 0x10) {
        let delta = if key == 0xf { step_up } else { step_down };
        events("set_value", current + delta);
        events("set_fade", 1.0);
        done = true;
    }
    done
}

/// 端末の周回更新（00674990）。
#[allow(clippy::too_many_arguments)]
pub fn terminal_tick(
    state: &mut (bool, bool, f32),
    device_check_a: bool,
    device_check_b: bool,
    player_check: bool,
    global_check: bool,
    elapsed: f32,
    events: &mut dyn FnMut(&str, i32),
) -> bool {
    if device_check_a {
        state.0 = true;
    }
    if (state.0 && device_check_b) || (state.1 && !player_check) {
        if !global_check {
            events("close", 5);
            return false;
        }
    }
    if !state.1 {
        return false;
    }
    state.2 += elapsed;
    if state.2 >= 1.0 {
        state.2 = 0.0;
    } else {
        return false;
    }
    events("queue_call", 0);
    events("player_call", 0);
    events("set_value", 0);
    events("set_fade", 0);
    events("refresh_time_label", 0);
    true
}

/// テクスチャ読み込み（00675030）: 番号付き→メッセージ→プラットフォーム別の順。
pub fn load_terminal_textures(platform_is_xbox: bool, events: &mut dyn FnMut(&str, i32)) {
    for i in 0..11 {
        events("load_numbered", i);
    }
    for j in 1..5 {
        events("load_message", 10 + j);
    }
    let _ = platform_is_xbox;
    events("load_platform_off", 16);
    events("load_on", 15);
    events("load_platform_off", 17);
    events("load_on", 18);
    events("load_platform_off", 19);
    events("load_platform_on", 20);
    events("load_decrease_off", 21);
    events("load_decrease_on", 22);
    events("load_increase_off", 23);
    events("load_increase_on", 24);
}
