//! リスト全消去・破棄・表示リフレッシュ系の下書き群。

/// ノード列の全消去（00661050）: 値と付随データを条件付きで破棄しながら進む。
/// 末尾でタイルの有無により同じ後処理がタイル経由／直接のどちらかで走る。
pub struct ClearNode {
    pub has_value: bool,
    pub has_data: bool,
}

#[allow(clippy::too_many_arguments)]
pub fn clear_node_list(
    nodes: &[ClearNode],
    entry: Option<&ClearNode>,
    suppress_delete: bool,
    own_data: bool,
    tile_present: bool,
    events: &mut dyn FnMut(&str, usize),
    set_tile_zero: &mut dyn FnMut(),
    refresh_a: &mut dyn FnMut(),
    refresh_b: &mut dyn FnMut(),
) -> (f32, bool, u16) {
    for (i, node) in nodes.iter().enumerate() {
        if !suppress_delete && node.has_value {
            events("delete_value", i);
        }
        if own_data && node.has_data {
            events("teardown_data", i);
            events("free_data", i);
        }
        events("free_item", i);
        events("delete_node", i);
    }
    if let Some(entry) = entry {
        if !suppress_delete && entry.has_value {
            events("delete_entry_value", 0);
        }
        if own_data && entry.has_data {
            events("teardown_entry_data", 0);
            events("free_entry_data", 0);
        }
        events("free_entry", 0);
    }
    if tile_present {
        set_tile_zero();
        refresh_a();
        refresh_b();
    } else {
        refresh_a();
        refresh_b();
    }
    (0.0, false, 0)
}

/// 項目列の全消去（0067e690）: 消去後に2つの更新呼び出しが続く。
pub fn clear_entry_list(
    nodes: &[ClearNode],
    entry: Option<&ClearNode>,
    suppress_delete: bool,
    own_data: bool,
    tile_present: bool,
    events: &mut dyn FnMut(&str, usize),
    set_tile_zero: &mut dyn FnMut(),
    refresh_scroll: &mut dyn FnMut(),
    refresh_layout: &mut dyn FnMut(),
) {
    for (i, node) in nodes.iter().enumerate() {
        if !suppress_delete && node.has_value {
            events("delete_object", i);
        }
        if own_data && node.has_data {
            events("teardown_aux", i);
            events("free_aux", i);
        }
        events("free_entry", i);
        events("teardown_node", i);
        events("free_node", i);
    }
    if let Some(entry) = entry {
        if !suppress_delete && entry.has_value {
            events("delete_object", usize::MAX);
        }
        if own_data && entry.has_data {
            events("teardown_aux", usize::MAX);
            events("free_aux", usize::MAX);
        }
        events("free_entry", usize::MAX);
    }
    if tile_present {
        set_tile_zero();
    }
    refresh_scroll();
    refresh_layout();
}

/// リスト全消去（0067da00）: 現在項目も同じ条件で破棄し、最後に2つの更新が走る。
pub fn clear_item_list(
    nodes: &[ClearNode],
    current: Option<&ClearNode>,
    suppress_delete: bool,
    own_data: bool,
    tile_present: bool,
    events: &mut dyn FnMut(&str, usize),
    set_tile_zero: &mut dyn FnMut(),
    refresh_scroll: &mut dyn FnMut(),
    refresh_layout: &mut dyn FnMut(),
) {
    for (i, node) in nodes.iter().enumerate() {
        if !suppress_delete && node.has_value {
            events("delete_object", i);
        }
        if own_data {
            events("delete_extra", i);
        }
        events("delete_item", i);
        events("delete_node", i);
    }
    if let Some(current) = current {
        if !suppress_delete && current.has_value {
            events("delete_current_object", 0);
        }
        if own_data {
            events("delete_current_extra", 0);
        }
        events("delete_current", 0);
    }
    if tile_present {
        set_tile_zero();
    }
    refresh_scroll();
    refresh_layout();
}

/// ペイロード列の消去（0066bc70）: 各オブジェクトを破棄してから入れ物を空にする。
pub fn clear_payload_list(
    payloads_have_object: &[bool],
    destroy_object: &mut dyn FnMut(usize),
    free_payload: &mut dyn FnMut(usize),
    clear_container: &mut dyn FnMut(),
) -> i32 {
    for (i, &has_object) in payloads_have_object.iter().enumerate() {
        if has_object {
            destroy_object(i);
        }
        free_payload(i);
    }
    clear_container();
    0
}

/// 3つの配列の解放（0067f5c0）: 先頭2つは要素を個別に破棄してから解放、
/// 3つ目は要素破棄込みの解放のみ。
pub fn free_three_arrays(
    first_len: usize,
    second_len: usize,
    events: &mut dyn FnMut(&str, usize),
) {
    for i in 0..first_len {
        events("delete_first", i);
    }
    events("free_first", 0);
    for i in 0..second_len {
        events("delete_second", i);
    }
    events("free_second", 0);
    events("free_third", 0);
}

/// レコード列の破棄（0067eb40）: 各レコードの文字列を解放しフィールドを零にする。
pub fn destroy_record_array(count: u32, teardown: &mut dyn FnMut(u32)) {
    let mut n = count;
    if n > 0 {
        let mut i = 0;
        loop {
            teardown(i);
            i += 1;
            n -= 1;
            if n == 0 {
                break;
            }
        }
    }
}

/// 項目配列の破棄（006686f0）。
pub fn destroy_item_array(
    items_present: &[bool],
    teardown_item: &mut dyn FnMut(usize),
    free_item: &mut dyn FnMut(usize),
    free_array: &mut dyn FnMut(),
) {
    for (i, &present) in items_present.iter().enumerate() {
        if present {
            teardown_item(i);
            free_item(i);
        }
    }
    free_array();
}

/// 同じグループの項目をまとめて削除（00668660）。
pub fn remove_group(
    groups: &[i32],
    selection: u32,
    use_group: &mut dyn FnMut(i32),
    set_flag: &mut dyn FnMut(),
    delete_at: &mut dyn FnMut(usize),
    remove_at: &mut dyn FnMut(usize),
) {
    let mut groups: Vec<i32> = groups.to_vec();
    if (selection as usize) < groups.len() {
        let selected = groups[selection as usize];
        let group = selected;
        use_group(group);
        set_flag();
        let mut index = selection as usize;
        while index < groups.len() {
            if groups[index] == group {
                delete_at(index);
                remove_at(index);
                groups.remove(index);
                index = index.wrapping_sub(1);
            }
            index += 1;
        }
    }
}

/// 現在項目の削除（00669690）。
pub fn remove_current(
    has_item: bool,
    has_next: bool,
    menu_present: bool,
    delete_item: &mut dyn FnMut(),
    remove_at: &mut dyn FnMut(),
    refresh_display: &mut dyn FnMut(),
    refresh_menu: &mut dyn FnMut(),
) {
    if has_item {
        delete_item();
        remove_at();
    }
    if !has_next {
        refresh_display();
    } else if menu_present {
        refresh_menu();
    }
}

/// 表示リフレッシュ（00668390）。
pub fn refresh_display(
    menu_present: bool,
    state_blocked: bool,
    set_tile: &mut dyn FnMut(i32, f32, i32),
    check_a: &mut dyn FnMut() -> bool,
    show_a: &mut dyn FnMut(),
    show_b: &mut dyn FnMut(),
    check_b: &mut dyn FnMut() -> bool,
    clear_flag: &mut dyn FnMut(i32),
) {
    if menu_present {
        set_tile(0x1772, 1.0, 1);
        if check_a() {
            show_a();
        } else {
            show_b();
        }
        if check_b() && !state_blocked {
            clear_flag(0);
        }
    }
}

/// 状態更新（00669cc0）: 保存バイトを書き、条件に応じて表示更新か表示処理へ進む。
#[allow(clippy::too_many_arguments)]
pub fn update_display_state(
    param: u8,
    saved: &mut u8,
    menu_present: &mut dyn FnMut() -> bool,
    display_refresh: &mut dyn FnMut(),
    selection: u32,
    item_count: u32,
    item_present: bool,
    counter: i32,
    notify: &mut dyn FnMut(i32, i32, i32, i32, i32),
    show_menu: &mut dyn FnMut(),
) {
    *saved = param;
    if menu_present() {
        if param != 0 {
            display_refresh();
        }
        if menu_present() {
            return;
        }
    }
    if *saved != 0 {
        return;
    }
    if selection >= item_count {
        return;
    }
    if !item_present {
        return;
    }
    if counter > 1 {
        notify(7, 0, 0, 0, 1);
        return;
    }
    show_menu();
}

/// 有効／無効の切替（0066a3a0）。
#[allow(clippy::too_many_arguments)]
pub fn toggle_display(
    enabled: bool,
    selection: &mut u32,
    pending_count: u32,
    saved_byte: &mut u8,
    current_byte: u8,
    menu_present: bool,
    item_present: bool,
    counter: i32,
    display_refresh: &mut dyn FnMut(),
    state_update: &mut dyn FnMut(u8),
    notify: &mut dyn FnMut(i32, i32, i32, i32, i32),
    show_menu: &mut dyn FnMut(),
) {
    if enabled {
        *selection = pending_count;
        display_refresh();
        *saved_byte = current_byte;
        if !menu_present && *selection < pending_count && item_present {
            if counter > 1 {
                notify(7, 0, 0, 0, 1);
            } else {
                show_menu();
            }
        }
    } else {
        *selection = 0;
        state_update(*saved_byte);
    }
}

/// 保留文字列の消化（0066a6c0）: 消費後も残っていれば解放し、長さ情報を零にする。
pub fn flush_pending_string(
    has_pending: &mut dyn FnMut() -> bool,
    consume: &mut dyn FnMut(),
    free_pending: &mut dyn FnMut(),
) -> (bool, u16, u16) {
    if has_pending() {
        consume();
        if has_pending() {
            free_pending();
        }
        return (false, 0, 0);
    }
    (false, 0, 0)
}
