//! リスト除去・種族性別キー処理・顔モーフ・マップ表示系の下書き群。

/// リストノードの データ。
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ListNodeData {
    pub tile: i32,
    pub extra: i32,
    pub filtered: bool,
}

/// リストノードの除去（0067dea0）。
/// nodes は先頭がリスト先頭。node_index が対象、prev_index が前ノード。
#[allow(clippy::too_many_arguments)]
pub fn remove_list_node(
    nodes: &mut Vec<ListNodeData>,
    node_index: Option<usize>,
    prev_index: Option<usize>,
    current: &mut i32,
    root_present: bool,
    filtered_count: &mut f64,
    filtered_step: f64,
    flags: u16,
    events: &mut dyn FnMut(&str, i32),
) -> bool {
    let Some(ni) = node_index else {
        return false;
    };
    let data = nodes[ni];
    if data.tile == *current {
        let next_tile = if ni + 1 < nodes.len() {
            Some(nodes[ni + 1].tile)
        } else if let Some(pi) = prev_index {
            if pi != ni {
                Some(nodes[pi].tile)
            } else {
                None
            }
        } else {
            None
        };
        *current = next_tile.unwrap_or(0);
        if let Some(t) = next_tile {
            events("show_tile", t);
        }
    }
    if root_present && data.filtered {
        *filtered_count -= filtered_step;
        events("filtered_dec", 0);
    }
    events("delete_tile", data.tile);
    if (flags >> 1) & 1 != 0 && data.extra != 0 {
        events("extra_destroy", data.extra);
        events("extra_free", data.extra);
    }
    events("data_free", 0);
    nodes.remove(ni);
    events("node_free", 0);
    if flags & 1 != 0 {
        events("refresh", 0);
    }
    true
}

/// 値による除去（0067ea20）。
pub fn remove_by_value(
    nodes: &mut Vec<ListNodeData>,
    values: &[i32],
    value: i32,
    current: &mut i32,
    root_present: bool,
    filtered_count: &mut f64,
    filtered_step: f64,
    flags: u16,
    events: &mut dyn FnMut(&str, i32),
) -> bool {
    if value == 0 || nodes.is_empty() {
        return false;
    }
    let mut prev: Option<usize> = None;
    let mut found: Option<usize> = None;
    for (i, &v) in values.iter().enumerate() {
        if v == value {
            found = Some(i);
            break;
        }
        prev = Some(i);
    }
    remove_list_node(
        nodes,
        found,
        prev,
        current,
        root_present,
        filtered_count,
        filtered_step,
        flags,
        events,
    )
}

/// 項目ステップ移動（0066b690）。
/// nodes は (次ノード添字, 項目ID) の列。items は項目の先頭値（0=なし）。
pub fn factory_step(
    step: i32,
    nodes: &[(Option<usize>, i32)],
    head: Option<usize>,
    tail: Option<usize>,
    selected_item: &mut i32,
    item_first: &dyn Fn(i32) -> i32,
    item_link: &dyn Fn(i32) -> Option<usize>,
    contains: &dyn Fn(i32) -> bool,
    events: &mut dyn FnMut(&str, i32),
) -> bool {
    let flag = step == 1 || step == 15;
    let mut result = true;
    match step {
        1 | 2 => {
            let mut found: Option<usize> = None;
            let mut cursor = head;
            while let Some(n) = cursor {
                found = Some(n);
                let item = nodes[n].1;
                cursor = nodes[n].0;
                if *selected_item == item {
                    break;
                }
                if cursor.is_none() {
                    found = None;
                    break;
                }
            }
            // 走査で見つからなかった場合は found は末尾ノードではなく「なし」扱い。
            let matched = found.is_some() && *selected_item == nodes[found.unwrap()].1;
            let r = if matched {
                let f = found.unwrap();
                if flag {
                    item_link(nodes[f].1)
                } else {
                    nodes[f].0
                }
            } else if flag {
                tail
            } else {
                head
            };
            match r {
                Some(ri) => *selected_item = nodes[ri].1,
                None => result = false,
            }
        }
        16 => {
            if let Some(t) = tail {
                *selected_item = nodes[t].1;
            }
        }
        15 => {
            if let Some(h) = head {
                *selected_item = nodes[h].1;
            }
        }
        _ => return false,
    }
    if *selected_item != 0 {
        let first = item_first(*selected_item);
        if first != 0 {
            let mut i = 100;
            while i != 0 {
                let target = item_first(*selected_item);
                i -= 1;
                if contains(target) {
                    break;
                }
                events("advance", if flag { 2 } else { 3 });
            }
            events("select", item_first(*selected_item));
        }
    }
    result
}

/// ノードのスキップ歩行（0066c970）。
pub fn walk_skip(
    has_arg: bool,
    global_ready: bool,
    walk_ready: bool,
    node_count: usize,
    count: i32,
    build: &mut dyn FnMut(Option<usize>) -> i32,
) -> i32 {
    if !has_arg || !global_ready || !walk_ready {
        return 0;
    }
    let mut remaining = count;
    let mut index: Option<usize> = if node_count > 0 { Some(0) } else { None };
    while index.is_some() && remaining != 0 {
        index = match index {
            Some(i) if i + 1 < node_count => Some(i + 1),
            _ => None,
        };
        remaining -= 1;
    }
    build(index)
}

/// 種族性別プロパティの選択（0066ce10）。
#[allow(clippy::too_many_arguments)]
pub fn racesex_property(
    property: i32,
    flags: u32,
    first_state: i32,
    second_state: i32,
    selected: i32,
    has_actor: bool,
    events: &mut dyn FnMut(&str, i32),
) -> bool {
    if property >= 20 {
        return false;
    }
    events("set_value", property);
    events("build_camera", property);
    if property == 5 {
        if flags & 1 != 0 {
            events("confirm", 0);
        }
    } else if property == 8 {
        if (flags >> 1) & 1 != 0 {
            events("select", 0);
        }
    } else if property == 3 {
        events("action", 0);
    }
    events("fill_sliders", 0);
    if has_actor && property < 4 {
        events("actor_update", property);
    }
    events("first_enabled", (first_state < 20) as i32);
    events("second_enabled", (second_state < 20 || property == selected) as i32);
    events("second_text", (property == selected) as i32);
    true
}

/// 種族性別メニューのキー処理（0066cf90）。
#[allow(clippy::too_many_arguments)]
pub fn racesex_key(
    menu_open: bool,
    key: i32,
    stick_delta: i32,
    flags: &mut u32,
    current_next: i32,
    start_index: i32,
    next_of: &dyn Fn(i32) -> i32,
    prev_of: &dyn Fn(i32) -> i32,
    select_property: &mut dyn FnMut(i32) -> bool,
    navigate: &mut dyn FnMut(i32) -> bool,
    active_tile: i32,
    tile_a: i32,
    tile_b: i32,
    tile_a_shown: bool,
    tile_b_shown: bool,
    child_found: bool,
    events: &mut dyn FnMut(&str, i32),
) -> bool {
    if !menu_open {
        return false;
    }
    if key >= 0 {
        if key != 4 && key != 3 && stick_delta.abs() < 7849 {
            *flags |= 0x10;
        } else {
            *flags &= !0x10;
        }
    }
    match key {
        10 => {
            if select_property(current_next) {
                events("play_ok", 0);
            }
            true
        }
        13 | 14 => {
            // 正典: index は現在位置取得から始め、index >= 4 の間
            // その index の GetNext() でチェーンを辿って解決し、
            // 解決した index の GetNext()/GetPrev() を使う。
            let mut index = start_index;
            while index >= 4 {
                index = next_of(index);
            }
            let changed = if key == 13 {
                select_property(next_of(index))
            } else {
                select_property(prev_of(index))
            };
            if changed {
                events("play_mode", 0);
            } else if key == 14 {
                events("show_confirm", 0);
            }
            true
        }
        3 | 4 | 15 | 16 => {
            let tile = active_tile;
            if tile == tile_a && key == 3 && tile_b_shown {
                events("show_tile", tile_b);
                return true;
            }
            if tile == tile_b && key == 4 && tile_a_shown {
                events("show_tile", tile_a);
                return true;
            }
            if tile != 0 {
                let id = match key {
                    15 => 0x66,
                    16 => 0x67,
                    3 => 0x68,
                    4 => 0x64,
                    _ => return false,
                };
                if child_found {
                    events("set_child", id);
                    return true;
                }
            }
            // 子が無い場合は case 1 へ落ちる。
            navigate(1)
        }
        1 => navigate(1),
        2 => {
            if active_tile == tile_a || active_tile == tile_b {
                return true;
            }
            if navigate(2) {
                return true;
            }
            if tile_a_shown {
                events("show_none", 0);
                events("clear_item", 0);
                events("show_tile", tile_a);
                return true;
            }
            if tile_b_shown {
                events("show_none", 0);
                events("clear_item", 0);
                events("show_tile", tile_b);
                return true;
            }
            false
        }
        _ => false,
    }
}

/// 顔モーフの適用（0066d910）。
pub fn face_morph(
    remove: bool,
    shape: bool,
    texture: bool,
    roots_present: bool,
    second_root_present: bool,
    geometries: &[(bool, bool, bool)],
    events: &mut dyn FnMut(&str, i32),
) {
    if !roots_present {
        return;
    }
    events("set_flags", 0x800);
    if remove {
        // 正典: 第2オブジェクトの root が非 null の場合にのみ、
        // 両コントローラの detach 処理を行う。後続の更新処理は
        // ゲートの外で常に行う。
        if second_root_present {
            events("detach_skin_b", 0);
            events("detach_skin_a", 0);
        }
        events("process_refresh", 0);
        events("npc_refresh", 0);
        events("npc_rebuild", 0);
    } else {
        events("read_coordinates", 0);
        if shape {
            events("morph_coordinates", 0);
        }
        for _pass in 0..2 {
            if shape {
                events("mark_controller", 0);
            }
            for &(has_model, has_face, texture_matches) in geometries {
                if !has_model || !has_face {
                    continue;
                }
                if shape {
                    events("apply_morph", 0);
                }
                if texture && texture_matches {
                    events("generate_texture", 0);
                    events("set_texture", 0);
                }
            }
        }
    }
    events("pip_action", 0);
}

/// クエストマーカーの再構築（00662470）。
/// quests は (対象種別, 対象あり, フォールバック条件) の列。
/// 種別 0=経路対象, 1=先頭対象, 2=対象なし。
pub fn rebuild_quest_markers(
    mode: i32,
    existing_a: usize,
    existing_b: usize,
    quests: &[(i32, bool)],
    events: &mut dyn FnMut(&str, i32),
) {
    for _ in 0..existing_a {
        events("remove_marker_a", 0);
    }
    for _ in 0..existing_b {
        events("remove_marker_b", 0);
    }
    for &(kind, fallback) in quests {
        let mut target = kind != 2;
        if !target && fallback {
            target = true;
            events("refetch_target", 0);
        }
        if target {
            events("place_marker", if mode == 29 { 1 } else { 0 });
            events("link_value", 0);
        }
    }
}

/// 単独クエストマーカー（00662870）。
pub fn place_single_quest_marker(
    mode: i32,
    has_target: bool,
    fallback_ok: bool,
    events: &mut dyn FnMut(&str, i32),
) {
    let mut reference = has_target;
    if !reference && fallback_ok {
        reference = true;
    }
    if reference {
        events("place_marker", if mode == 29 { 1 } else { 0 });
        events("set_icon", 24);
        events("link_value", 0);
    }
}

/// ワールドマップの更新（00665160）。
pub fn update_world_map(
    world_state: (bool, bool, bool),
    global_flag: bool,
    tile_has_child_16: bool,
    resolve_fallback_a: &mut dyn FnMut() -> (bool, bool, bool),
    resolve_fallback_b: &mut dyn FnMut() -> (bool, bool, bool),
    refs: &[(bool, bool, bool, bool)],
    changed: &mut bool,
    events: &mut dyn FnMut(&str, i32),
) {
    let (mut has_world, mut has_data, mut has_size) = world_state;
    if !has_world || !has_data || !has_size {
        events("resolve_fallback_a", 0);
        let state = resolve_fallback_a();
        has_world = state.0;
        has_data = state.1;
        has_size = state.2;
        *changed = true;
    }
    // 正典はフォールバックAの後に条件を再評価し、成功していれば
    // フォールバックBを実行しない。
    if !has_world || !has_data || !has_size {
        events("resolve_fallback_b", 0);
        let state = resolve_fallback_b();
        has_world = state.0;
        has_data = state.1;
        has_size = state.2;
        *changed = true;
    }
    if !has_world || !has_data {
        return;
    }
    if global_flag || *changed {
        events("set_texture", 0);
        events("set_size", 0);
        *changed = false;
    }
    events("setup_view", 0);
    events("set_bounds", 0);
    // マーカー全体は tile 子 0x16 が無い場合だけ処理し、その場合は
    // ループ後に head を解放する。
    if !tile_has_child_16 {
        let mut marker_index = 0;
        for &(present, is_marker_type, hidden, same_world) in refs {
            if !present {
                break;
            }
            if !is_marker_type || hidden || !same_world {
                continue;
            }
            events("add_marker", marker_index);
            marker_index += 1;
        }
        events("release_head", 0);
    }
    events("player_marker", 0);
}

/// ローカルマップ範囲の計算（006655a0 の範囲部分）。
pub fn local_map_bounds(
    pos: (f32, f32),
    interior: bool,
    transformed: (f32, f32),
    grid: i32,
) -> ((f32, f32), (f32, f32)) {
    if interior {
        let e = ((transformed.0 as i32 - 2048) >> 12) - (grid >> 1);
        let d = ((transformed.1 as i32 - 2048) >> 12) - (grid >> 1);
        let a = ((e * 4096 + 2048) as f32, ((d + grid - 1) * 4096 + 2048) as f32);
        // 正典: 第2点の y も (d * 4096) + 2048。
        let c = (((e + grid - 1) * 4096 + 2048) as f32, (d * 4096 + 2048) as f32);
        ((a.0, a.1 + 4096.0), (c.0 + 4096.0, c.1))
    } else {
        let e = ((pos.0 as i32) >> 12) - (grid >> 1);
        let d = ((pos.1 as i32) >> 12) - (grid >> 1);
        let a = ((e * 4096) as f32, ((d + grid - 1) * 4096) as f32);
        let b = (((e + grid - 1) * 4096) as f32, (d * 4096) as f32);
        ((a.0, a.1 + 4096.0), (b.0 + 4096.0, b.1))
    }
}

/// ローカルマップの更新（006655a0）。
pub fn update_local_map(
    has_world_field: bool,
    container_empty: bool,
    refs: &[(bool, bool, bool, f32, bool, bool)],
    events: &mut dyn FnMut(&str, i32),
) {
    events("compute_bounds", 0);
    events("setup_view", 0);
    if has_world_field {
        if container_empty {
            for &(is_ref_form, flag23, suppressed, alpha, in_range, has_door) in refs {
                if flag23 || suppressed || !is_ref_form {
                    continue;
                }
                if !(alpha > 0.0 && in_range) {
                    continue;
                }
                events("add_marker", 22);
                if has_door {
                    events("set_location", 0);
                }
            }
        }
        events("player_marker", 0);
    }
    events("show_tiles", 1);
}

/// プレイヤーマーカーの更新（006642b0）。
pub fn update_player_marker(
    mode: i32,
    interior: bool,
    has_target: bool,
    projected: (f32, f32),
    angle: f32,
    has_fade: bool,
    parent_width: f64,
    parent_height: f64,
    tile_width: f64,
    tile_height: f64,
    has_quest_target: bool,
    events: &mut dyn FnMut(&str, f32),
) {
    let mut r = (0.5_f32, 0.5_f32);
    let target = if mode == 0x1d && interior {
        has_target
    } else {
        true
    };
    if target {
        r = projected;
        events("set_visible", 1.0);
        events("set_x", r.0);
        events("set_y", r.1);
        events("set_angle", angle);
    } else {
        events("set_visible", 0.0);
    }
    if !has_fade {
        events("fade_in", 0.0);
    }
    events(
        "set_offset_x",
        (parent_width * 0.5 - tile_width * r.0 as f64) as f32,
    );
    events(
        "set_offset_y",
        (parent_height * 0.5 - tile_height * r.1 as f64) as f32,
    );
    events("quest_markers", 0.0);
    if has_quest_target {
        events("clear_markers", 0.0);
        events("single_marker", 0.0);
    }
}
