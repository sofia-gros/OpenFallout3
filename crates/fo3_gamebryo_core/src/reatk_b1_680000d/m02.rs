//! 統計メニューまわり: 00686ee0 / 006880d0 / 00694f20。

/// 0x00686ee0 の効果採用判定。戻り 1 = ステータス一覧へ追加、0 = 追加しない。
#[allow(clippy::too_many_arguments)]
pub fn status_effect_accepted(
    is_valid: bool,
    is_hidden: bool,
    is_script: bool,
    flag13: bool,
    affected_valid: bool,
    duration: f32,
    spell_type: i32,
    type4_extra: bool,
) -> i32 {
    if !(is_valid && !is_hidden && (!is_script || flag13)) {
        return 0;
    }
    if affected_valid
        && (duration != 0.0
            || spell_type == 1
            || spell_type == 6
            || spell_type == 10
            || (spell_type == 4 && type4_extra))
    {
        1
    } else if flag13 {
        1
    } else {
        0
    }
}

/// 0x00686ee0 末尾: 一覧タイル高さ = min(8, 件数) * 1件の高さ。
pub fn status_list_height(num_items: i32, tile_height: f32) -> f32 {
    std::cmp::min(8, num_items) as f32 * tile_height
}

/// 0x006880d0: フラグ 0x2000 付きと種別 0x1f を除く AV インデックス列。
pub fn accepted_av_indices(indices: &[i32], hidden: &[bool]) -> Vec<i32> {
    indices
        .iter()
        .zip(hidden.iter())
        .filter(|(idx, hid)| !**hid && **idx != 0x1f)
        .map(|(idx, _)| *idx)
        .collect()
}

/// 回復選択肢: (フォーム種別, タイル番号, 利用可否関数を持つか)。正典の代入順そのまま。
pub const HEALING_OPTIONS: [(i32, i32, bool); 3] = [(0, 10, true), (2, 31, false), (3, 11, true)];

/// フィールドビット設定表 (a, b, bits)。正典の呼び出し順そのまま。
pub const FIELD_BITS: [(i32, i32, i32); 17] = [
    (0, 1, 2), (0, 2, 1), (0, 3, 3),
    (2, 0, 0), (2, 1, 4), (2, 2, 1), (2, 3, 3),
    (1, 0, 0), (1, 1, 4), (1, 3, 2),
    (3, 0, 0), (3, 1, 5), (3, 2, 2),
    (4, 0, 2), (4, 3, 5),
    (5, 0, 2), (5, 2, 4),
];

#[derive(Clone, Copy, Debug)]
pub struct StatsCreateIn {
    pub old_menu_present: bool,
    pub menu_id: i32,
    pub has_all_slots: bool,
    pub tile_float: f32,
    pub stage_present: bool,
    pub days: u32,
    pub misc_count: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct StatsCreateOut {
    pub created: bool,
    pub events: Vec<String>,
}

/// 0x006880d0: 統計メニュー生成の分岐と順序（タイル操作は event として記録する seam モデル）。
pub fn stats_menu_create(inp: &StatsCreateIn) -> StatsCreateOut {
    let mut events: Vec<String> = Vec::new();
    if inp.old_menu_present {
        events.push("delete_old".to_string());
    }
    events.push("create_tile".to_string());
    if inp.menu_id == 0x3eb {
        events.push("bind_menu".to_string());
        if !inp.has_all_slots {
            return StatsCreateOut { created: false, events };
        }
        if inp.tile_float == 6006.0 || inp.tile_float == 102.0 {
            events.push("set_depth".to_string());
        }
        events.push("tutorial_notify".to_string());
        events.push(format!("days:{}", if inp.stage_present { inp.days } else { 1000 }));
        events.push("level_text".to_string());
        events.push("primary_list".to_string());
        events.push("secondary_list".to_string());
        events.push("perk_list".to_string());
        for i in 0..inp.misc_count {
            events.push(format!("misc:{}", i));
        }
        for (form, tile, _) in HEALING_OPTIONS {
            events.push(format!("healing:{}:{}", form, tile));
        }
        events.push("status_list".to_string());
        for (a, b, bits) in FIELD_BITS {
            events.push(format!("fieldbits:{}:{}:{}", a, b, bits));
        }
        events.push("labels".to_string());
        events.push("show".to_string());
        StatsCreateOut { created: true, events }
    } else {
        events.push("delete_new".to_string());
        StatsCreateOut { created: false, events }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct QueueState {
    pub current_ap: f32,
    pub max_ap: f32,
    pub counter: i32,
    pub queue_count: i32,
    pub selected: i32,
}

/// 0x00694f20 のキャンセル分岐（action なし）。AP を戻して上限で止め、キュー末尾を取り除く。
pub fn queue_cancel(st: &mut QueueState, queued_cost: f32, queued_type: i32, busy: bool, flag2: i32) -> Vec<&'static str> {
    let mut events = Vec::new();
    st.selected = 0;
    events.push("refresh_markers");
    if queued_type == 0x10 && flag2 == 2 {
        events.push("end_vats");
    }
    if !busy {
        st.current_ap += queued_cost;
    }
    if st.current_ap > st.max_ap {
        st.current_ap = st.max_ap;
    }
    events.push("tile_faf:1");
    if queued_type != 9 && st.queue_count > 0 {
        st.queue_count -= 1;
        events.push("pop_last_mismatch");
    }
    if st.queue_count > 0 {
        st.queue_count -= 1;
        events.push("pop_last");
    }
    events.push("sound:UIMenuCancel");
    events
}

/// 0x00694f20 の追加分岐。AP を差し引き、カウンタと表示テキスト列を正典順に進める。
pub fn queue_add(
    st: &mut QueueState,
    action_cost: f32,
    is_typed: bool,
    add_entry: bool,
    typed_text: String,
    placeholder_text: String,
) -> (Vec<String>, Vec<&'static str>) {
    let mut events = vec!["sound:UIVATSMove"];
    st.current_ap -= action_cost;
    let mut texts = Vec::new();
    let mut text = typed_text;
    if is_typed {
        st.counter += 1;
        if add_entry {
            texts.push(text.clone());
            st.counter += 1;
            text = placeholder_text;
            events.push("entry_added");
        }
    } else {
        st.counter += 1;
    }
    texts.push(text);
    st.queue_count += 1;
    (texts, events)
}

/// キュー件数から AP タイルの表示値（0件で 0、それ以外 1）。
pub fn ap_tile_value(queue_count: i32) -> i32 {
    if queue_count == 0 { 0 } else { 1 }
}
