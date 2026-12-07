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
    /// 現在レベルと次レベル閾値 (書式分岐の入力)
    pub level: i32,
    pub level_threshold: i32,
    /// レベルまわりのタイル書込値 (現在/永久・種別c・種別b の seam)
    pub level_tile_values: (f32, f32, f32),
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
        // 正典: ヘッダ更新の呼び出しが通知と日数の間にある
        events.push("refresh_header".to_string());
        events.push(format!("days:{}", if inp.stage_present { inp.days } else { 1000 }));
        // 正典: レベルが閾値以上かで書式が切り替わり、4タイルへ書く
        if inp.level >= inp.level_threshold {
            events.push("level_text_at".to_string());
        } else {
            events.push("level_text_next".to_string());
        }
        events.push(format!("tile_1009:{}", inp.level_tile_values.0));
        events.push(format!("tile_100a:{}", inp.level_tile_values.1));
        events.push(format!("tile_100b:{}", inp.level_tile_values.2));
        events.push(format!("tile_100c:{}", inp.level));
        events.push("primary_list".to_string());
        events.push("secondary_list".to_string());
        events.push("perk_list".to_string());
        // パーク一覧初期化の直後にある単独呼び出し
        events.push("call_6863b0".to_string());
        // 正典: その他ループは固定 26 回
        for i in 0..26 {
            events.push(format!("misc:{}", i));
        }
        for (form, tile, _) in HEALING_OPTIONS {
            events.push(format!("healing:{}:{}", form, tile));
        }
        // 状態一覧の初期化は13件のリスト追加より前
        events.push("status_list".to_string());
        // 正典: 単例経由の13件のリスト追加 (タイル 12,13,24 / 18,19 / 14,15 / 16,17 / 22,23 / 20,21)
        for t in [12, 13, 24, 18, 19, 14, 15, 16, 17, 22, 23, 20, 21] {
            events.push(format!("add_head:{}", t));
        }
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
/// last_text_matches は末尾エントリの文字列が種別9の名前と一致するか。
pub fn queue_cancel(
    st: &mut QueueState,
    queued_cost: f32,
    queued_type: i32,
    busy: bool,
    flag2: i32,
    last_text_matches: bool,
) -> Vec<&'static str> {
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
    // 1回目の除去は、キャンセル種別が 9 でなく、末尾文字列が種別9の
    // 名前と一致し、末尾が存在するときだけ。
    if queued_type != 9 && last_text_matches && st.queue_count > 0 {
        st.queue_count -= 1;
        events.push("pop_last_match");
    }
    if st.queue_count > 0 {
        st.queue_count -= 1;
        events.push("pop_last");
    }
    events.push("sound:UIMenuCancel");
    events
}

/// 0x00694f20 の追加分岐のテキスト構築入力。
#[derive(Clone, Debug)]
pub struct QueueAddText {
    /// 部位が選択されている (値が -1 でない)
    pub limb_selected: bool,
    /// 対象の有効判定
    pub target_v100: bool,
    pub has_weapon: bool,
    pub is_melee: bool,
    /// 部位情報が引けたか。引けない場合は呼び出しが即終了する
    pub limb_info_present: bool,
    /// 部位名。部位情報はあるが名前が無い場合は None で、
    /// その場合は既定文字列が連結される (3状態表現)
    pub limb_name: Option<String>,
    /// 部位名が無い場合の既定文字列
    pub limb_name_default: String,
    pub target_kind: i32,
    pub combat_target_name: String,
    /// 戦闘対象が取得できたか
    pub combat_target_present: bool,
    /// 武器の種別 (10 でないことが部位名経路と戦闘名経路の条件)
    pub weapon_type: i32,
}

/// 0x00694f20 の追加分岐。AP を差し引き、カウンタと表示テキスト列を正典順に進める。
/// 型付きテキストは条件で部位名か戦闘対象名を連結し、部位情報が引けない
/// 場合は何も追加せず即座に戻る。型付き+追加エントリでは2件追加する。
pub fn queue_add(
    st: &mut QueueState,
    action_cost: f32,
    is_typed: bool,
    add_entry: bool,
    typed_text: String,
    placeholder_text: String,
    text_in: &QueueAddText,
) -> (Vec<String>, Vec<&'static str>) {
    let mut events = vec!["sound:UIVATSMove"];
    st.current_ap -= action_cost;
    let mut texts = Vec::new();
    let mut text = typed_text;
    if is_typed {
        // カウンタは型付き判定の直後に増える (部位名経路の即時リターン
        // より前)。
        st.counter += 1;
        // テキスト構築: 部位名の経路。ゲートの種別判定は武器種別
        // (戦闘名側のサブゲートと同じ入力) で行う。
        if text_in.limb_selected
            && text_in.target_v100
            && text_in.has_weapon
            && !text_in.is_melee
            && text_in.weapon_type != 10
        {
            if !text_in.limb_info_present {
                // 部位情報が引けない場合は関数から即座に戻る
                return (texts, events);
            }
            // 部位情報あり: 名前があればその名前、無ければ既定文字列
            let name = text_in
                .limb_name
                .clone()
                .unwrap_or_else(|| text_in.limb_name_default.clone());
            text = format!("{}{}", text, name);
        } else if text_in.target_kind != 2 {
            // 戦闘名は (対象あり・武器あり・非近接・武器種別 != 10) の
            // ときだけ連結され、それ以外は対象名だけになる。
            if text_in.combat_target_present
                && text_in.has_weapon
                && !text_in.is_melee
                && text_in.weapon_type != 10
            {
                text = format!("{}{}", text, text_in.combat_target_name);
            }
        }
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
    st.queue_count += if is_typed && add_entry { 2 } else { 1 };
    (texts, events)
}

/// キュー件数から AP タイルの表示値（0件で 0、それ以外 1）。
pub fn ap_tile_value(queue_count: i32) -> i32 {
    if queue_count == 0 { 0 } else { 1 }
}

/// 0x00686ee0 の本体入力: 効果1件 (採用判定への入力と表示情報)。
#[derive(Clone, Debug)]
pub struct StatusEffectIn {
    pub accepted_args: (bool, bool, bool, bool, bool, f32, i32, bool),
    /// 放射線ステージの spell と一致するか (蓄積コンテナへの振り分け)
    pub radiation_match: bool,
    pub av_name: String,
    pub magnitude: f32,
    /// ポーション (装備種別13) か
    pub is_potion: bool,
    pub display_name: String,
    /// 名前付き効果の文字列群 (区切りで連結される)
    pub named_texts: Vec<String>,
    /// 効果データエントリ (名前, 大きさ)。大きさ 0 は文字列化されない
    pub data_entries: Vec<(String, f32)>,
}

/// 0x00686ee0 本体: 更新保留なら即戻り (保留は入口で立てられ、
/// この関数内では落とされない)。一覧クリアと旧コンテナ破棄の後、
/// 放射線ステージに一致する効果だけを専用コンテナへ蓄積し、その
/// エントリ群からコンテナタイルを構築する (無ければ非表示)。
/// メイン一覧は採用効果のみで組み、名前付き効果文字列を構築する。
/// 高さは min(8, 採用件数) * タイル高さ (採用 0 件なら 0)。
/// 戻り値は (イベント列, 一覧タイル高さ, 保留フラグの後値)。
pub fn status_effects_build(
    pending: bool,
    radiation_stage: bool,
    effects: &[StatusEffectIn],
    tile_height: f32,
) -> (Vec<String>, f32, bool) {
    let mut ev = Vec::new();
    if pending {
        // 保留中は即戻り (何もしない)
        return (ev, 0.0, true);
    }
    ev.push("clear_list".to_string());
    ev.push("delete_radiation_container".to_string());
    // 放射線蓄積: 外側ゲート (有効・非隠し・(非スクリプトまたは flag13))
    // を満たしステージ spell に一致する効果だけが専用コンテナへ入る。
    let mut radiation_entries: Vec<(&String, f32)> = Vec::new();
    if radiation_stage {
        for e in effects {
            let a = e.accepted_args;
            let outer_gate = a.0 && !a.1 && (!a.2 || a.3);
            if outer_gate && e.radiation_match {
                if radiation_entries.is_empty() {
                    ev.push("create_radiation_effect".to_string());
                }
                ev.push("accumulate_effect".to_string());
                radiation_entries.push((&e.av_name, e.magnitude));
            }
        }
    }
    // コンテナタイル構築: 蓄積エントリのみ (件数上限なし、32 はタイル番号)
    if !radiation_entries.is_empty() {
        for (i, (name, mag)) in radiation_entries.iter().enumerate() {
            ev.push(format!("tile:{}:name:{}", i, name));
            ev.push(format!("tile:{}:magnitude:{}", i, mag));
        }
        ev.push("tile32_visible:true".to_string());
    } else {
        ev.push("tile32_visible:false".to_string());
    }
    // メイン一覧ループ
    let mut accepted = 0i32;
    for e in effects {
        let a = e.accepted_args;
        if status_effect_accepted(a.0, a.1, a.2, a.3, a.4, a.5, a.6, a.7) == 1 {
            accepted += 1;
            ev.push("add_to_list".to_string());
            if e.is_potion {
                ev.push("item_tile:potion_value".to_string());
            } else {
                ev.push(format!("item_tile:{}", e.display_name));
            }
            // 名前付き効果文字列: 名前部を区切り連結し、データ部が
            // あれば区切りを挟んで大きさ非0のエントリを連結する。
            let mut text = e.named_texts.join(", ");
            if !e.named_texts.is_empty() && !e.data_entries.is_empty() {
                text.push_str(", ");
            }
            let data_parts: Vec<String> = e
                .data_entries
                .iter()
                .filter(|(_, m)| *m != 0.0)
                .map(|(n, m)| format!("{} {}", n, m))
                .collect();
            text.push_str(&data_parts.join(", "));
            ev.push(format!("streffects:{}", text));
        }
    }
    let height = if accepted > 0 {
        ev.push("ptile_set_1006:0".to_string());
        status_list_height(accepted, tile_height)
    } else {
        ev.push("tile33_height:0".to_string());
        0.0
    };
    ev.push("relayout".to_string());
    (ev, height, true)
}
