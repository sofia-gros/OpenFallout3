//! m03: ステータス画面・リスト項目追加・所有者チック群。
use crate::reatk_b1_680000b::Log;

/// 0x00684ff0: Bobble／TotalEarsSold のスクリプト変数を統計へ登録し、リストを全域再構築する。
/// 各引数は (script・vars 揃い, 検索成功時の値)。
pub fn quest_stats_684ff0(bobble: Option<(bool, Option<f64>)>, ears: Option<(bool, Option<f64>)>, log: &mut Log) {
    if let Some((ready, val)) = bobble {
        if ready {
            if let Some(v) = val {
                let _ = v as i32;
                log.push("stat_10");
            }
        }
    }
    if let Some((ready, val)) = ears {
        if ready {
            if let Some(v) = val {
                let _ = v as i32;
                log.push("stat_17");
            }
        }
    }
    log.push("list_fill");
}

/// 0x006860c0 の状態。
#[derive(Default)]
pub struct StatsMenuState {
    pub cur: [u32; 5],
    pub active: u32,
}

/// 0x006860c0 の入力。
#[derive(Default)]
pub struct SelectTileIn {
    pub index: u32,
    pub has_tile: bool,
    pub mode: u32,
    pub tile_fac: f32,
    pub tile_value: u32,
    pub g28: bool,
    pub gcac: bool,
    pub unk30: bool,
    pub next_cat: u32,
    pub unk21c: bool,
    pub list_hit: bool,
}

/// 0x006860c0: モード値 (0x1004) で分岐するタイル選択。0 はカテゴリ切替、
/// 1–3 はリスト項目表示、4 は同期のみ。
pub fn select_tile_6860c0(st: &mut StatsMenuState, inp: &SelectTileIn, log: &mut Log) {
    let _ = (inp.index, inp.has_tile);
    match inp.mode {
        0 => {
            if inp.tile_fac > 0.0 {
                crate::reatk_b1_680000b::m02::slider_sync_6847f0(inp.tile_value, &mut st.cur[0], log);
            }
            if (!inp.g28 || inp.gcac) && inp.unk30 {
                let next = inp.next_cat;
                if next != 6 {
                    log.push("deactivate");
                    st.active = next;
                    log.push("activate");
                    log.push("sound");
                    if !inp.unk21c {
                        log.push("call_685b10");
                    }
                }
            }
        }
        1 => {
            if inp.list_hit {
                crate::reatk_b1_680000b::m02::slider_sync_6847f0(inp.tile_value, &mut st.cur[1], log);
                log.push("show_item");
            }
        }
        2 => {
            if inp.list_hit {
                crate::reatk_b1_680000b::m02::slider_sync_6847f0(inp.tile_value, &mut st.cur[2], log);
                log.push("show_item");
            }
        }
        3 => {
            if inp.list_hit {
                crate::reatk_b1_680000b::m02::slider_sync_6847f0(inp.tile_value, &mut st.cur[3], log);
                log.push("show_detail");
            }
        }
        4 => {
            if inp.list_hit {
                crate::reatk_b1_680000b::m02::slider_sync_6847f0(inp.tile_value, &mut st.cur[4], log);
            }
        }
        _ => {}
    }
}

/// 0x006862b0: 条件が揃いカテゴリ結果が 6 でなければ再構築を呼ぶ。
pub fn maybe_refresh_6862b0(unk21c: u32, g28: bool, gcac: bool, result_cat: u32, log: &mut Log) {
    if unk21c != 0 && (!g28 || gcac) {
        if result_cat != 6 {
            log.push("call_685b10");
        }
    }
}

/// 0x006862f0 の状態。
pub struct TickOwner {
    pub pending: bool,
    pub ready: bool,
}

/// 0x006862f0: pending を落とし、管理有効時は期限到来で再構築予約を更新、
/// ready でキー未押下なら再構築する。
pub fn tick_owner_6862f0(
    st: &mut TickOwner,
    mgr_enabled: bool,
    has_input: bool,
    ticks: u32,
    deadline: &mut u32,
    tile_secs: f32,
    key_down: bool,
    log: &mut Log,
) {
    st.pending = false;
    if mgr_enabled {
        if has_input && ticks >= *deadline {
            log.push("call_6843b0");
            let now = ticks;
            // 期限は double で計算し 64bit 整数化した後、下位 32bit だけを
            // 保存する (32bit 幅で巻き戻る)。比較も 32bit 幅で行う。
            *deadline = (((now as f64) + (tile_secs as f64) * 1000.0) as i64) as u32;
        }
        if st.ready && !key_down {
            log.push("call_685b10");
        }
    }
}

/// 0x006867b0: モードが 0–2 の範囲外（符号なし比較）か現在と同値なら false。
/// 有効時は再構築してからタイルへモードを書く。
pub fn set_mode_6867b0(mode: i32, current: i32, active: bool, log: &mut Log) -> bool {
    if (mode as u32) > 2 || current == mode {
        return false;
    }
    if active {
        log.push("call_685b10");
    }
    log.push("set_1004");
    true
}

/// 0x00686800 の入力。
#[derive(Default)]
pub struct AddEntryIn {
    pub menu_present: bool,
    pub unk018_present: bool,
    pub a4_present: bool,
    pub tile_has_faa: bool,
    pub text_present: bool,
    pub cmp_present: bool,
    pub flags: u32,
    /// 正典の所有者カウンタは 16 ビット幅で 65536 で巻き戻る
    pub count: u16,
    pub node_values: Vec<bool>,
    pub visible: f32,
}

/// 0x00686800 の結果。
pub struct AddEntryOut {
    pub placed: bool,
    pub fac_value: Option<u16>,
    pub count_after: u16,
}

/// 0x00686800: メニューへ項目タイルを追加する。比較関数ありは整列挿入、
/// なしは末尾追加で連番を書く。表示数が 1 になった時だけ可視項目数の連動を行う。
pub fn add_entry_686800(inp: &mut AddEntryIn, log: &mut Log) -> AddEntryOut {
    let mut out = AddEntryOut { placed: false, fac_value: None, count_after: inp.count };
    if !inp.menu_present {
        return out;
    }
    if !inp.unk018_present && !inp.a4_present {
        return out;
    }
    log.push("make_tile");
    if !inp.tile_has_faa {
        log.push("set_faa");
    }
    if inp.text_present {
        log.push("set_text");
    }
    if inp.cmp_present {
        log.push("insert_sorted");
        if inp.flags & 1 == 1 {
            log.push("call_630a00");
        }
    } else {
        log.push("insert_tail");
        if inp.flags & 1 == 1 {
            log.push("call_65f300");
            log.push("call_62fe80");
        }
        let v = inp.count;
        inp.count = inp.count.wrapping_add(1);
        out.count_after = inp.count;
        out.fac_value = Some(v);
        log.push("set_fac");
    }
    let shown = inp.node_values.iter().filter(|v| **v).count();
    if shown == 1 && inp.visible > 0.0 {
        log.push("visible_link");
    }
    out.placed = true;
    out
}

/// 0x00688e30: 統計画面の初期化呼び出し後、言語が ENGLISH でなければ
/// タブ名・子テキストをローカライズ文字列で上書きする。
pub fn stats_localize_688e30(lang: &str, log: &mut Log) {
    log.push("call_688020");
    log.push("call_684ff0");
    log.push("call_686500");
    log.push("call_685860");
    if lang == "ENGLISH" {
        return;
    }
    // 正典の順序と件数: 5タブ、2副タブ、root 2件、子 7件 (Text/Title x4/Text/Text)
    for _ in 0..5 {
        log.push("tab_text");
    }
    for _ in 0..2 {
        log.push("secondary_text");
    }
    log.push("root_text");
    log.push("root_text");
    log.push("child_text");
    for _ in 0..4 {
        log.push("child_title");
    }
    log.push("child_text");
    log.push("child_text");
}

#[cfg(test)]
mod tests_vv91 {
    use super::*;

    #[test]
    fn deadline_uses_double_above_2pow24() {
        let mut st = TickOwner { pending: true, ready: false };
        let mut deadline = 0u32;
        let ticks = (1u32 << 24) + 1; // f32 では 2^24 に丸まる値
        let mut log = Vec::new();
        tick_owner_6862f0(&mut st, true, true, ticks, &mut deadline, 0.5, false, &mut log);
        assert_eq!(deadline, ticks + 500);
    }

    #[test]
    fn deadline_wraps_at_32bit() {
        // 判別: 合計が 2^32 を超えると保存値は下位 32bit に巻き戻る。
        let mut st = TickOwner { pending: true, ready: false };
        let mut deadline = 0u32;
        let ticks = 0xffff_ff00u32;
        let mut log = Vec::new();
        tick_owner_6862f0(&mut st, true, true, ticks, &mut deadline, 1.0, false, &mut log);
        assert_eq!(deadline, 744);
    }
}
