//! 修理リスト再構築・バインド表示・オプション再構築系の下書き群。

/// 修理リストの再構築（00672a20）。
/// items は (個数, 体力%, 同一コンテナか, 追加データ一致か) の列。
pub fn rebuild_repair_list(
    has_broken: bool,
    items: &[(i32, f32, bool, bool)],
    extras_per_item: &[usize],
    language_english: bool,
    broken_index: &mut Option<usize>,
    events: &mut dyn FnMut(&str, i32),
) {
    if !has_broken {
        return;
    }
    events("collect", 0);
    for (gi, &(count, health, same_container, extra_matches)) in items.iter().enumerate() {
        for i in 0..count {
            if health < 100.0 || !same_container {
                if i == 0 {
                    events("add_existing", gi as i32);
                    if same_container && extra_matches {
                        *broken_index = Some(gi);
                        events("mark_repair_item", 1);
                        events("link_height", 0);
                        events("link_y", 0);
                    }
                } else {
                    events("add_split", gi as i32);
                    for _ in 0..extras_per_item.get(gi).copied().unwrap_or(0) {
                        events("copy_extra", 0);
                    }
                    events("add_item", gi as i32);
                }
            }
        }
    }
    if !language_english {
        events("title_headline", 0);
        events("title_item", 0);
        events("title_value_a", 0);
        events("title_value_b", 0);
        events("title_hint1", 0);
        events("title_hint2", 0);
    }
}

/// 修理の適用（マージ）（006739e0）。
/// node_matches は対象リスト各ノードがコピーと一致するか。
pub fn apply_repair_merge(
    skill: i32,
    lerp_low: f32,
    lerp_high: f32,
    divisor: f64,
    base_value: f32,
    count: i32,
    node_matches: &[bool],
    events: &mut dyn FnMut(&str, i32),
) -> f32 {
    let t = skill as f64 / 100.0;
    let lerped = (lerp_low as f64 + (lerp_high - lerp_low) as f64 * t) as f32;
    let ratio = (lerped as f64 / divisor) as f32;
    // 正典の RepMin(値, 1.0f)（a < b ? a : b）: NaN は 1.0f になる。
    let ratio = if ratio < 1.0 { ratio } else { 1.0 };
    let health = base_value * ratio;
    events("find_entry", 0);
    events("copy_create", 0);
    events("copy_from", 0);
    events("copy_set_count", 1);
    events("copy_set_health", 0);
    if count > 1 {
        events("source_set_count", count - 1);
    }
    let mut merged = false;
    for &matches in node_matches {
        if !matches {
            events("node_increment", 0);
            merged = true;
        }
    }
    if !merged {
        if count > 1 {
            events("add_copy_to_list", 0);
        } else {
            events("source_set_health", 0);
        }
    } else if count == 1 {
        events("remove_source", 0);
    }
    if merged || count == 1 {
        events("copy_clear_flag", 0);
        events("copy_delete", 0);
    }
    health
}

/// バインドラベルの決定（0067d410）。
/// 戻り値: (ラベル種別, 値)。種別 0=空, 1=表A, 2=表B, 3=マウス書式, 4=表C,
/// 5=ボタン書式（値=ボタンラベル番号）, 6=数値書式。
pub fn binding_label(
    menu_present: bool,
    mode: i32,
    key: u8,
    table_a: &[bool],
    table_b: &[bool],
    table_c: &[bool],
    device_count: i32,
    events: &mut dyn FnMut(&str, i32),
) -> Option<(i32, i32)> {
    if !menu_present {
        return None;
    }
    events("set_kind", 1);
    let result = if key == 255 {
        (0, 0)
    } else if mode == 0 && (key as usize) < 238 && table_a.get(key as usize).copied().unwrap_or(false) {
        (1, key as i32)
    } else if mode == 1 && key < 9 && table_b.get(key as usize).copied().unwrap_or(false) {
        (2, key as i32)
    } else if mode == 2 {
        if (key as i32) < device_count {
            (3, key as i32 + 1)
        } else if (32..40).contains(&key) && table_c.get(key as usize).copied().unwrap_or(false) {
            (4, key as i32)
        } else {
            (0, 0)
        }
    } else if mode == 3 {
        match key {
            16 => (5, 0),
            17 => (5, 1),
            15 => (5, 2),
            14 => (5, 3),
            8 => (5, 4),
            9 => (5, 5),
            10 => (5, 6),
            11 => (5, 7),
            12 => (5, 8),
            13 => (5, 9),
            7 => (5, 10),
            _ => (6, key as i32),
        }
    } else {
        (6, key as i32)
    };
    if result.0 == 5 {
        events("set_kind", 2);
    }
    events("set_text", result.0);
    Some(result)
}

/// 操作一覧の充填（0067f6e0）。
pub fn fill_controls_list(
    mode: i32,
    item_values: &[i32],
    type_visible: &dyn Fn(i32) -> bool,
    cursor_available: bool,
    events: &mut dyn FnMut(&str, i32),
) {
    events("list_reset", 0);
    events("list_flag", 1);
    for i in 0..0x1c_i32 {
        let include = if mode == 3 {
            matches!(i, 0xe | 5 | 4 | 7 | 8 | 0xc | 0xd | 0xf | 6 | 0x10 | 0x1b)
        } else {
            type_visible(i)
        };
        if include {
            events("add_entry", item_values.get(i as usize).copied().unwrap_or(0));
            events("set_entry_name", i);
        }
    }
    events("register_visitor", 0);
    if cursor_available {
        events("set_title", mode);
        events("set_visible", 1);
    }
}

/// オプション一覧の再構築（0067f920）。
pub struct OptionRow {
    pub mask: u32,
    pub is_sync_callback: bool,
    pub is_slider_callback: bool,
    pub controller_present: bool,
    pub kind: i32,
    pub count: u32,
    pub limit: i32,
}

pub fn rebuild_options(
    mask: u32,
    tile_alpha: f64,
    user_options: &[OptionRow],
    basic_count: usize,
    modern_flag: bool,
    width_candidates: [Option<f64>; 4],
    width_const: f64,
    events: &mut dyn FnMut(&str, f32),
) {
    events("list_clear", 0.0);
    events("list_flag", 1.0);
    if tile_alpha < 255.0 {
        events("fade_in", 0.0);
    }
    events("set_title", 0.0);
    for (i, opt) in user_options.iter().enumerate() {
        if opt.mask & mask == 0 {
            continue;
        }
        if (opt.is_sync_callback || opt.is_slider_callback) && opt.controller_present {
            events("clear_slider_tile", i as f32);
            continue;
        }
        events("add_option", i as f32);
        if opt.is_slider_callback {
            events("set_slider_flag", modern_flag as i32 as f32);
        }
        if opt.kind == 2 {
            events("set_value", opt.count.wrapping_sub(1) as f32);
        }
        if opt.limit != 0 {
            events("set_limit", opt.limit as f32);
        }
        events("sync_option", i as f32);
    }
    for j in 0..basic_count {
        let _ = j;
        events("add_basic", 0.0);
        events("set_basic_name", 0.0);
        events("set_basic_value", 16.0);
        events("basic_child_a", 0.0);
        events("basic_child_b", 0.0);
        events("basic_child_c", 1.0);
    }
    let mut maximum = 0.0f32;
    if mask & 8 != 0 {
        let candidate = width_candidates[0].unwrap_or(0.0) as f32;
        if width_const > candidate as f64 {
        } else {
            maximum = candidate;
        }
    }
    if mask & 16 != 0 {
        let candidate = width_candidates[1].unwrap_or(0.0) as f32;
        if maximum > candidate {
        } else {
            maximum = candidate;
        }
    }
    if mask & 32 != 0 {
        let candidate = width_candidates[2].unwrap_or(0.0) as f32;
        if maximum > candidate {
        } else {
            maximum = candidate;
        }
    }
    if mask & 64 != 0 {
        let candidate = width_candidates[3].unwrap_or(0.0) as f32;
        if maximum > candidate {
        } else {
            maximum = candidate;
        }
    }
    // 正典は幅を float のままトレイトへ設定する（切り捨てなし）。
    events("set_width", maximum);
}

/// ポップアップ一覧の充填（0067fd70）。
pub fn fill_popup_list(
    mask: u32,
    x: i32,
    y: i32,
    width: u32,
    visible: bool,
    tile_alpha: f64,
    parent_x: f32,
    parent_y: f32,
    option_masks: &[u32],
    events: &mut dyn FnMut(&str, i32),
) {
    events("list_clear", 0);
    events("list_flag", 1);
    if tile_alpha < 255.0 {
        events("fade_in", 0);
    }
    events("set_x", (x as f32 - parent_x) as i32);
    events("set_y", (y as f32 - parent_y) as i32);
    events("set_width", width as i32);
    events("set_visible", visible as i32);
    for (i, &m) in option_masks.iter().enumerate() {
        if m & mask != 0 {
            events("add_option", i as i32);
            events("set_option_label", i as i32);
        }
    }
}
