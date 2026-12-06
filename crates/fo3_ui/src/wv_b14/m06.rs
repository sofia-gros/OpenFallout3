//! 選択・検索・単発イベント系の下書き群。

/// ID 検索（0067c010）: 項目が無いノードに当たれば即座に偽。
pub fn list_contains_id(items: &[Option<u32>], id: u32) -> bool {
    for item in items {
        match item {
            None => return false,
            Some(found) => {
                if *found == id {
                    return true;
                }
            }
        }
    }
    false
}

/// 選択アクション（0067c300）: 0=選択、1=解除、2=反転。
pub fn apply_select_action(
    list_ready: bool,
    tile_present: bool,
    contained: bool,
    selected: bool,
    action: i32,
    set_selected: &mut dyn FnMut(i32),
) -> bool {
    if list_ready && tile_present && contained {
        match action {
            0 => {
                if !selected {
                    set_selected(1);
                    return true;
                }
            }
            1 => {
                if selected {
                    set_selected(0);
                    return true;
                }
            }
            2 => {
                set_selected(!selected as i32);
                return true;
            }
            _ => {}
        }
    }
    false
}

/// 選択アクション（0067c450）: タイルへ直接書き込む版。
pub fn apply_select_action_tile(
    ready: bool,
    tile_present: bool,
    contained: bool,
    selected: bool,
    mode: i32,
    set_float: &mut dyn FnMut(f32),
    set_bool_via_float: &mut dyn FnMut(bool),
) -> bool {
    if !ready || !tile_present || !contained {
        return false;
    }
    match mode {
        0 => {
            if selected {
                return false;
            }
            set_float(1.0);
            true
        }
        1 => {
            if !selected {
                return false;
            }
            set_float(0.0);
            true
        }
        2 => {
            set_bool_via_float(!selected);
            true
        }
        _ => false,
    }
}

/// 全項目への選択適用（0067d9c0）: フラグで絞る場合は未設定の項目だけ。
pub fn apply_selection_to_all(items: &[(bool, i32)], filter: bool, apply: &mut dyn FnMut(i32, i32)) {
    for &(has_flag, ptr) in items {
        if !filter || !has_flag {
            apply(ptr, 1);
        }
    }
}

/// 複数選択の可否（0067d210）。
pub fn query_multiple(mode: u32, menu_present: bool, flag_bit3: bool, item_count: u32) -> u32 {
    if menu_present {
        if flag_bit3 || mode != 0 {
            return 0;
        }
        if item_count <= 1 {
            return 0;
        }
    }
    1
}

/// スクロールリンクの設定（0067ac00）。
#[allow(clippy::too_many_arguments)]
pub fn setup_scroll_link(
    has_main: bool,
    has_link_target: bool,
    link: &mut dyn FnMut(&str, i32),
    set_float: &mut dyn FnMut(&str, f32, i32),
    global_float: f32,
) {
    if !has_main {
        return;
    }
    if has_link_target {
        link("a_link", 0xfa2);
        link("a_finish", 0);
        link("b_link", 0xfb0);
        link("b_finish", 0);
    } else {
        set_float("hx", global_float, 1);
        set_float("sh", 0.0, 1);
    }
}

/// ハイライト位置の同期（0067ad50）。
pub fn sync_highlight(
    has_tile: bool,
    has_selected: bool,
    link: &mut dyn FnMut(&str, i32),
    set_float: &mut dyn FnMut(&str, f32, bool),
) {
    if has_tile {
        if has_selected {
            link("y_link", 0xfa2);
            link("y_finish", 0);
            link("h_link", 0xfb0);
            link("h_finish", 0);
        } else {
            set_float("hy", -1.0, true);
            set_float("sh", 0.0, true);
        }
    }
}

/// スカラー削除デストラクタ（00674500）: テーブル差し替え→大域クリア→基底破棄→条件付き解放。
pub fn scalar_deleting_destructor(flags: u32, events: &mut dyn FnMut(&str)) -> bool {
    events("set_table");
    events("clear_global");
    events("base_teardown");
    if flags & 1 != 0 {
        events("deallocate");
    }
    true
}

/// スカラー削除デストラクタ（0067f3c0）: リスト破棄→条件付き解放。
pub fn scalar_deleting_destructor_list(flags: u32, events: &mut dyn FnMut(&str)) -> bool {
    events("teardown_list");
    if flags & 1 != 0 {
        events("deallocate");
    }
    true
}

/// メニュー表示（00674530）。
pub fn show_sleep_wait_menu(
    menu_present: bool,
    setting_blocked: bool,
    menu_flag: bool,
    events: &mut dyn FnMut(&str),
) {
    if menu_present {
        if !setting_blocked {
            events("system_refresh");
        }
        if menu_flag {
            events("hud_call");
        }
        events("tile_show");
        events("menu_show");
    }
}

/// キューメニューのリフレッシュ（0067eea0）。
pub fn refresh_queue_menu(
    has_save: bool,
    node_data: &[i32],
    events: &mut dyn FnMut(&str, i32),
) {
    if has_save {
        events("global_refresh", 0);
    }
    events("queue_clear", 0);
    for &data in node_data {
        if data == 0 {
            break;
        }
        events("list_add", data);
    }
}

/// 引数ディスパッチ（00676070）: 管理値と閾値の比較で渡す値を選ぶ。
pub fn dispatch_by_threshold(value: i32, threshold: i32, low: i32, high: i32) -> i32 {
    if value < threshold {
        low
    } else {
        high
    }
}

/// 通知（00676360）: 端末の現在値が期待値と一致すれば端末表示、なければ効果音。
pub fn notify_or_sound(
    terminal_present: bool,
    current: i32,
    expected: i32,
    events: &mut dyn FnMut(&str),
) {
    if terminal_present && current == expected {
        events("show_terminal");
        return;
    }
    events("play_sound");
}

/// アクティベーションのディスパッチ（00668440）。
pub fn dispatch_activation(
    index: i8,
    size: u32,
    events: &mut dyn FnMut(&str, i32),
    action_count: &mut dyn FnMut() -> i16,
) {
    if index as i32 != size.wrapping_sub(1) as i32 {
        events("call_target", index as i32);
    } else {
        let count = action_count();
        events("call_action", count as i32);
    }
    events("clear_array", 0);
}

/// 対象チェック（0066ae80）: 判定関数は各辺で呼び直される。
pub fn guard_check(param_present: bool, guard_field: bool, param_kind: i32, check: &mut dyn FnMut() -> i32) -> i32 {
    if !param_present || !guard_field {
        return 0;
    }
    if (check() == 0 && param_kind == 0x15) || (check() == 1 && param_kind == 0x16) {
        1
    } else {
        0
    }
}

/// 対象チェック（0066ae00）。
pub fn guard_value_check(
    item_present: bool,
    value_present: bool,
    guard_target_present: bool,
    target_value: i32,
    item_value: i32,
) -> i32 {
    if item_present && value_present && guard_target_present && target_value == item_value {
        1
    } else {
        0
    }
}

/// フィールド一致チェック（0066ae40 / 0066adc0 と同形）。
pub fn field_match_check(obj_present: bool, obj_field: u32, guard_sub_field: u32) -> bool {
    obj_present && obj_field != 0 && guard_sub_field == obj_field
}

/// ペイロード一致チェック（0066b0f0）。
pub fn payload_match_check(
    item_present: bool,
    payload_present: bool,
    first_present: bool,
    next_present: bool,
    first_equals: bool,
) -> i32 {
    if item_present
        && payload_present
        && (next_present || first_present)
        && first_equals
    {
        1
    } else {
        0
    }
}

/// イベント17のタイル処理（006732f0）。
pub fn handle_event_17(event: u32, events: &mut dyn FnMut(&str, f32)) {
    if event == 17 {
        events("selected", 1.0);
        events("first", 0.0);
        events("second", 0.0);
    }
}

/// イベント14のタイル処理（00672880）。
pub fn handle_event_14(event: u32, list_count: u32, events: &mut dyn FnMut(&str, f32)) {
    if event == 14 {
        events("primary", 0.0);
        if list_count > 1 {
            events("secondary", 0.0);
        }
    }
}

/// コントロールイベント（00679710）。
pub fn handle_control_event(event: i32, control_present: bool, global_float: f32, set: &mut dyn FnMut(f32)) {
    if control_present && (event == 100 || event == 101) {
        set(global_float);
    }
}
