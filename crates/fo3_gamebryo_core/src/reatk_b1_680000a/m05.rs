//! ≤100行帯その5: ゲームパッドタブ・全体値・スロット更新・開始メニュー開放等。

/// タブ群の状態（0x006855e0）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TabsState {
    pub button_present: bool,
    pub gamepad: bool,
}

/// 0x006855e0: 条件が揃えばボタンとタブ群へ入力種別を反映し、最後に振り分ける。
pub fn gamepad_tabs(state: &TabsState, flag_b28: bool, flag_cac: bool, log: &mut dyn FnMut(String)) {
    if state.button_present && flag_b28 && !flag_cac {
        log(format!("button_value={}", if state.gamepad { 10 } else { 11 }));
        log(format!("button_text({})", if state.gamepad { "pad" } else { "kbd" }));
        for _ in 0..5 {
            log(format!("tab_enabled={}", !state.gamepad));
        }
        for _ in 0..3 {
            log(format!("action_enabled={}", !state.gamepad));
        }
    }
    log(format!("dispatch({})", state.gamepad));
}

/// 全体値の所有者（0x0068da80）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GState {
    pub enabled: bool,
    pub value: i32,
}

/// 0x0068da80: 所有者が存在し有効なら、その値への参照を返す。
pub fn global_value(owner: Option<&mut GState>) -> Option<&mut i32> {
    owner.and_then(|g| if g.enabled { Some(&mut g.value) } else { None })
}

/// スロット（0x00686500）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Slot {
    pub id: i32,
    pub info: Option<String>,
}

/// スロット群の状態（0x00686500）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SlotsState {
    pub slots: [Slot; 3],
    pub unk21c: bool,
}

/// 0x00686500: モード対象スロットの情報を差し替え、検査値をタイルへ反映する。
/// check は id を書き換えることがある（正典はポインタ渡し）。
#[allow(clippy::too_many_arguments)]
pub fn slots_refresh(
    state: &mut SlotsState,
    source_present: bool,
    mode: i32,
    get_info: &mut dyn FnMut(i32) -> Option<String>,
    check: &mut dyn FnMut(&mut i32) -> i32,
    tile_str: &dyn Fn(i32) -> String,
    format_text: &dyn Fn(&str, &str) -> String,
    log: &mut dyn FnMut(String),
) {
    if !source_present {
        return;
    }
    for i in 0..3 {
        if mode != i as i32 && mode != 3 {
            continue;
        }
        if state.slots[i].info.is_some() {
            log(format!("delete_info({i})"));
            state.slots[i].info = None;
        }
        let info = get_info(state.slots[i].id);
        state.slots[i].info = info.clone();
        let value = check(&mut state.slots[i].id);
        log(format!("slot_faf({i},{value})"));
        let text = match &info {
            Some(name) => {
                let text = format_text(name, &tile_str(state.slots[i].id));
                if i == 0 {
                    log("tile98_faf=1".to_string());
                }
                text
            }
            None => {
                let text = tile_str(state.slots[i].id);
                if i == 0 {
                    if state.unk21c {
                        log("refresh_b10".to_string());
                    }
                    log("tile98_faf=0".to_string());
                }
                text
            }
        };
        log(format!("slot_text({i},{text})"));
    }
}

/// 活動消去の状態（0x00699dc0）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ActState {
    pub active_b9: bool,
    pub active_4d: bool,
    pub active_60: bool,
    pub related: Option<u32>,
    pub enabled: bool,
    pub service_present: bool,
}

/// 0x00699dc0: 3つの活動フラグを消し、関連に印を付け、宛先へ適用する。
pub fn clear_activities(state: &mut ActState, log: &mut dyn FnMut(String)) {
    state.active_b9 = false;
    state.active_4d = false;
    state.active_60 = false;
    if let Some(flags) = &mut state.related {
        *flags |= 1;
    }
    // 宛先適用は関連の有無とは独立の if (有効 && サービス存在)。
    if state.enabled && state.service_present {
        log("get_dest(3)".to_string());
        log("apply".to_string());
    }
}

/// 開始メニュー開放の子タイル（0x00683780）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OpenChild {
    pub has_menu: bool,
    pub has_tile: bool,
    pub depth_mode: i32,
    pub fa7: f32,
}

/// 開始メニュー開放の入力（0x00683780）。
#[derive(Clone, Debug)]
pub struct OpenIn {
    pub from_main: bool,
    pub tls_flag: bool,
    pub callbacks_present: bool,
    pub init_done: bool,
    pub children: Vec<OpenChild>,
    pub previous_present: bool,
    pub root_float: f32,
    pub menu_id: i32,
    pub menu_present: bool,
    pub menu_has_tile: bool,
    pub depth: f32,
    pub mode: i32,
}

/// 0x00683780: 子タイルの深度条件を検査し、開始メニューを読み込んで開く。
pub fn start_menu_open(inp: &OpenIn, log: &mut dyn FnMut(String)) -> bool {
    log("guard(13)".to_string());
    if !inp.from_main && !inp.tls_flag {
        log("wake(1)".to_string());
    }
    if inp.callbacks_present {
        log("set_callbacks".to_string());
    }
    if !inp.init_done {
        log("init".to_string());
    }
    for child in &inp.children {
        if child.has_menu && child.has_tile && (child.depth_mode == 8 || child.depth_mode == 2) {
            if child.fa7 != 6008.0 {
                return false;
            }
        }
    }
    if inp.previous_present {
        log("delete_previous".to_string());
    }
    log("read_xml".to_string());
    if inp.menu_present {
        if inp.menu_id == 0x3f5 {
            log("set_tile".to_string());
            if inp.root_float == 6006.0 || inp.root_float == 102.0 {
                log(format!("set_depth({})", inp.depth));
                log(format!("open_menu({},{})", inp.from_main, inp.mode));
                return true;
            }
        }
        if inp.menu_has_tile {
            log("delete_menu".to_string());
        }
    }
    false
}

/// 件数表示の要素（0x006863b0）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CountEntry {
    pub hidden: bool,
    pub count: u8,
    pub name: Option<&'static str>,
}

/// 0x006863b0: 状態が有効なら非表示でない要素を書式化して一覧へ追加する。
pub fn item_count_list(
    state_present: bool,
    enabled: bool,
    entries: &[CountEntry],
    format_count: &dyn Fn(&str, u8) -> String,
    format_plain: &dyn Fn(&str) -> String,
    log: &mut dyn FnMut(String),
) {
    if !state_present || !enabled {
        return;
    }
    log("menu_table7".to_string());
    for entry in entries {
        if entry.hidden {
            continue;
        }
        let name = entry.name.unwrap_or("");
        let text = if entry.count > 1 {
            format_count(name, entry.count)
        } else {
            format_plain(name)
        };
        log(format!("add({text})"));
    }
}

/// 範囲初期化の状態（0x0069d6e0）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RangeState {
    pub e8: i32,
}

/// 0x0069d6e0: 範囲があれば全体値を退避→ゼロ設定→復元し、印を立てる。
pub fn range_reset(range_present: bool, global: &mut i32, state: &mut RangeState, log: &mut dyn FnMut(String)) {
    if range_present {
        let saved = *global;
        *global = 0;
        log("range_set(0,0)".to_string());
        *global = saved;
    }
    state.e8 = 1;
}

/// 0x006844f0: メニューとタイルが揃えば全体文字列をタイルへ設定する。
pub fn tile_text_global(menu_present: bool, tile_present: bool, text: &str, log: &mut dyn FnMut(String)) {
    if menu_present && tile_present {
        log(format!("set_text({text})"));
    }
}

/// ヘルプページの状態（0x0068d420）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HelpState {
    pub current: u32,
    pub count: u32,
    pub pages: Vec<u32>,
}

/// 0x0068d420: ページ番号が範囲内なら現在ページを移し該当ページを表示する。
pub fn help_page(state: &mut HelpState, page: u32, log: &mut dyn FnMut(String)) {
    if page >= state.count {
        return;
    }
    state.current = page;
    log(format!("page_text({}/{})", page + 1, state.count));
    if (page as usize) < state.pages.len() {
        log(format!("show_page({})", state.pages[page as usize]));
        log("post".to_string());
    }
}

/// タイル挿入の状態（0x00685ef0 / 0x00685d20 共用）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct InsertState {
    pub parent_present: bool,
    pub unk18: i32,
    pub unk2c: u8,
    pub counter: u16,
    pub items: Vec<(u32, i32)>,
    pub visible_items: f32,
}

/// 0x00685ef0: タイルを生成して一覧へ挿入し、必要ならスクロールバーを結ぶ。
/// default_faa は未設定時に書く値、post_a_name は番号付き挿入後の後処理名。
#[allow(clippy::too_many_arguments)]
pub fn tile_insert(
    state: &mut InsertState,
    new_tile: u32,
    has_faa: bool,
    value: i32,
    prop: Option<&str>,
    index: i32,
    id: i32,
    default_faa: f32,
    post_a_name: &str,
    log: &mut dyn FnMut(String),
) -> Option<u32> {
    if !state.parent_present || (state.unk18 == 0 && id == 0) {
        return None;
    }
    if !has_faa {
        log(format!("set_faa({default_faa})"));
    }
    if let Some(prop) = prop {
        log(format!("set_text({prop})"));
    }
    if index != 0 {
        state.items.push((new_tile, value));
        if state.unk2c & 1 != 0 {
            log(post_a_name.to_string());
        }
    } else {
        state.items.push((new_tile, value));
        if state.unk2c & 1 != 0 {
            log("post_b1".to_string());
            log("post_b2".to_string());
        }
        let n = state.counter;
        state.counter = state.counter.wrapping_add(1);
        log(format!("set_fac({n})"));
    }
    if state.items.len() == 1 && state.visible_items > 0.0 {
        log("sb_reset".to_string());
        log(format!("sb_bind({new_tile})"));
        log(format!("sb_set({})", state.visible_items));
        log("sb_activate".to_string());
    }
    Some(new_tile)
}

#[cfg(test)]
mod tests_vv91 {
    use super::*;

    #[test]
    fn gamepad_tabs_writes_five_tabs() {
        let st = TabsState { button_present: true, gamepad: false };
        let mut logs = Vec::new();
        gamepad_tabs(&st, true, false, &mut |s| logs.push(s));
        assert_eq!(logs.iter().filter(|l| l.starts_with("tab_enabled")).count(), 5);
        assert_eq!(logs.iter().filter(|l| l.starts_with("action_enabled")).count(), 3);
    }

    #[test]
    fn start_menu_open_requires_root_float() {
        let inp = OpenIn {
            from_main: true, tls_flag: false, callbacks_present: false, init_done: true,
            children: vec![], previous_present: false, root_float: 1.0, menu_id: 0x3f5,
            menu_present: true, menu_has_tile: true, depth: 0.0, mode: 0,
        };
        let mut logs = Vec::new();
        assert!(!start_menu_open(&inp, &mut |s| logs.push(s)));
        assert!(logs.iter().any(|l| l == "delete_menu"));
        assert!(!logs.iter().any(|l| l.starts_with("open_menu")));
    }

    #[test]
    fn clear_activities_apply_does_not_require_related() {
        // 判別: 関連が無くても宛先適用は起きる (独立の if)。
        let mut st = ActState {
            active_b9: true, active_4d: true, active_60: true,
            related: None, enabled: true, service_present: true,
        };
        let mut logs = Vec::new();
        clear_activities(&mut st, &mut |s| logs.push(s));
        assert_eq!(logs, vec!["get_dest(3)".to_string(), "apply".to_string()]);
        // 有効でない/サービス無しなら関連があっても適用しない。
        let mut st2 = ActState {
            active_b9: true, active_4d: true, active_60: true,
            related: Some(0), enabled: false, service_present: true,
        };
        let mut logs2 = Vec::new();
        clear_activities(&mut st2, &mut |s| logs2.push(s));
        assert!(logs2.is_empty());
        assert_eq!(st2.related, Some(1));
    }
}
