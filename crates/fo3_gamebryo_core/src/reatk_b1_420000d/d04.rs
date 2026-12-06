//! d04: セル遷移処理と終了シーケンスの下書き。
//! 根拠: 原典本体 0x00433a30 / 0x00439300 の計算トレース。

/// ノード情報モデル。
pub struct NodeInfo {
    /// 種別 (+0x04)。
    pub kind: u32,
    /// フラグ (+0x24)。ビット 0 で解決を省く。
    pub flags24: u32,
    /// 子ノード (+0x3c)。0 は無し。
    pub child: u32,
    /// 解決結果シーム値。
    pub resolve: u32,
    /// 展開結果シーム値。
    pub expand: u32,
}

/// 他フォームモデル（ビット 3 が必要）。
pub struct OtherForm {
    pub bit3: bool,
}

/// アプリケーションモデル（モード +0x5c）。
pub struct AppModel {
    pub mode: i32,
}

/// 0x00433a30 の所有者状態。
pub struct TransState {
    pub flag51: u8,
    pub flag52: u8,
}

/// 0x00433a30 のシーム。
pub struct TransSeams {
    /// 混雑判定シーム。
    pub busy: Box<dyn FnMut() -> bool>,
    /// 他フォーム大域。
    pub other_form: Option<OtherForm>,
    /// ノード情報引きシーム。
    pub node_info: Box<dyn FnMut(u32) -> NodeInfo>,
    /// 大域バイト。
    pub global_byte: u8,
    /// チェッカシーム。
    pub checker: Box<dyn FnMut() -> bool>,
    /// proc の位置引きシーム。
    pub proc_pos: Box<dyn FnMut(u32) -> u32>,
    /// second の位置引きシーム。
    pub second_pos: Box<dyn FnMut(u32) -> u32>,
    /// 位置妥当性シーム。
    pub valid: Box<dyn FnMut(u32) -> bool>,
    /// メニュー状態値（フラグなし経路用）。
    pub menus_value: Option<i32>,
}

/// 0x00433a30: セル遷移の可否と対象解決。
pub fn process_transition(
    state: &mut TransState,
    flag: i8,
    node: Option<u32>,
    app: &mut AppModel,
    seams: &mut TransSeams,
    events: &mut Vec<String>,
) -> bool {
    if flag == 0 {
        let mv = seams.menus_value;
        return process_transition_menus(state, mv, app, seams, events);
    }
    if (seams.busy)() {
        match &seams.other_form {
            None => return false,
            Some(o) => {
                if !o.bit3 {
                    return false;
                }
            }
        }
    }
    if state.flag51 != 0 {
        return false;
    }
    if state.flag52 != 0 {
        return false;
    }
    events.push("clear_self".to_string());
    events.push("set:0x14".to_string());
    let mut second: u32 = 0;
    let mut proc_: u32 = 0;
    let mut cur_node: u32 = node.unwrap_or(0);
    if let Some(node_id) = node {
        let info = (seams.node_info)(node_id);
        match info.kind {
            0x41 => {
                proc_ = node_id;
            }
            0x39 => {
                second = node_id;
                if info.flags24 & 1 == 0 {
                    proc_ = info.resolve;
                    cur_node = info.resolve;
                    second = 0;
                }
            }
            0x3a..=0x40 => {
                second = info.child;
                if second != 0 {
                    let child_info = (seams.node_info)(second);
                    if child_info.flags24 & 1 == 0 {
                        proc_ = child_info.resolve;
                        second = 0;
                    }
                } else {
                    proc_ = info.expand;
                }
            }
            _ => {}
        }
    }
    if seams.global_byte == 0 && !(seams.checker)() {
        if proc_ != 0 {
            let pos = (seams.proc_pos)(proc_);
            if (seams.valid)(pos) {
                events.push("poke".to_string());
            }
        } else if second != 0 {
            let pos = (seams.second_pos)(second);
            if (seams.valid)(pos) {
                events.push("poke".to_string());
            }
        }
    }
    events.push(format!("begin:{cur_node}"));
    if app.mode == 2 {
        app.mode = 1;
    }
    events.push("app_v30".to_string());
    if app.mode == 1 {
        app.mode = 2;
    }
    true
}

/// 0x00433a30 のフラグなし経路。
pub fn process_transition_menus(
    _state: &mut TransState,
    menus_value: Option<i32>,
    _app: &mut AppModel,
    _seams: &mut TransSeams,
    events: &mut Vec<String>,
) -> bool {
    events.push("reset_a".to_string());
    if let Some(v) = menus_value {
        if v == 0x17 {
            return false;
        }
    }
    events.push("event:2".to_string());
    false
}

/// 0x00439300 の所有者状態モデル。
pub struct DtorState {
    /// セル管理大域の有無。
    pub mgr_present: bool,
    /// 保持要素 (+0x34)。
    pub item: Option<u32>,
    /// 要素の遮断判定結果。
    pub item_blocked: bool,
    /// 資源 (+0x64) の有無。
    pub resource: bool,
    /// 要素配列 4 件の有無。
    pub elems: [bool; 4],
    pub field20: u32,
    pub field1c: u32,
    pub field68: u32,
    pub item_field: u32,
    pub flag_b4: u8,
}

/// 0x00439300: 終了シーケンス。イベント列に呼び出し順序を記録する。
pub fn tes_destructor(state: &mut DtorState, events: &mut Vec<String>) {
    events.push("vtable".to_string());
    events.push("global_zero".to_string());
    events.push("player_flag:1".to_string());
    events.push("save_all".to_string());
    events.push("call:004c1d70".to_string());
    events.push("ref_reset:0,0".to_string());
    events.push("sky_zero".to_string());
    state.field20 = 0;
    state.field1c = 0;
    state.field68 = 0;
    events.push("fields_zero".to_string());
    events.push("process_clear".to_string());
    events.push("list8c_clear".to_string());
    if state.mgr_present {
        events.push("unk08_v8".to_string());
        events.push("saved_ref_clear".to_string());
        events.push("out_flag:1".to_string());
    }
    events.push("call:00435070:0,0".to_string());
    if let Some(item) = state.item {
        if !state.item_blocked {
            events.push(format!("activate_item:{item}"));
        }
    }
    events.push("call:00433630:0".to_string());
    state.item_field = 0;
    state.flag_b4 = 1;
    events.push("list94_clear".to_string());
    events.push("call:00436190".to_string());
    events.push("call:0058c1e0".to_string());
    events.push("call:0059ace0:0".to_string());
    events.push("call:004391f0".to_string());
    events.push("call:004368e0".to_string());
    events.push("ref_a4_clear".to_string());
    events.push("ref_ac_clear".to_string());
    events.push("call:005b5f90".to_string());
    events.push("call:0048c5c0".to_string());
    events.push("call:007d06c0".to_string());
    events.push("mgr_finalize".to_string());
    if state.resource {
        events.push("res_release".to_string());
        events.push("res_free".to_string());
    }
    events.push("player_flag:1".to_string());
    events.push("call:00aaae80".to_string());
    events.push("delete:0106ca70".to_string());
    events.push("delete:0116d138".to_string());
    events.push("delete:0116d714".to_string());
    events.push("delete:unk08".to_string());
    events.push("delete:01079ca4".to_string());
    events.push("call:006d0870".to_string());
    events.push("call:006d5ea0".to_string());
    events.push("ref_c0_clear".to_string());
    events.push("delete:0106cdcc".to_string());
    events.push("free_buf:38".to_string());
    events.push("free_buf:3c".to_string());
    events.push("list8c_clear".to_string());
    events.push("call:00494150".to_string());
    for (i, present) in state.elems.iter().enumerate() {
        if *present {
            events.push(format!("elem_call:{i}"));
            events.push(format!("elem_free:{i}"));
        }
    }
    events.push("call:0056b350".to_string());
    events.push("container_clear".to_string());
}

#[cfg(test)]
#[path = "d04_tests.rs"]
mod tests;
