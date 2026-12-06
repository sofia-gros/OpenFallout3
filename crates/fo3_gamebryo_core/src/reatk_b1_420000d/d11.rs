//! d11: 内部セル切替の下書き。
//! 根拠: 原典本体 0x0043a040 の計算トレース。
//! 注: セルが無い場合のセル参照は原典では未定義動作（一致対象外）。
//! モデルではセルがある場合のみたどる。

/// セル情報モデル。
#[derive(Clone)]
pub struct CellInfo {
    pub obj: Option<u32>,
    pub name: Option<String>,
    pub flags24: u32,
    pub ty26: u8,
    pub item_count: usize,
    pub node: u32,
    pub node_child_count: u16,
}

/// 0x0043a040 の所有者状態モデル。
pub struct ChangeState {
    pub interior: Option<u32>,
    pub saved_x: i32,
    pub saved_y: i32,
    pub grid_x: i32,
    pub grid_y: i32,
    /// バッファセル列。
    pub cells38: Vec<u32>,
    /// バッファ数大域。
    pub buffer_count: usize,
    pub world_space: u32,
    /// ポータルグラフの有無。
    pub portal: bool,
    /// 空フラッシュフラグ。
    pub sky_flush: bool,
}

/// 0x0043a040 のシーム。名前付き呼び出しは `record` へ順序どおり流れる。
pub struct ChangeSeams {
    /// 混雑判定シーム。
    pub busy: Box<dyn FnMut() -> bool>,
    /// レンダラ有無シーム。
    pub render_present: Box<dyn FnMut() -> bool>,
    /// 大域フラグ CC10。
    pub flag_cc10: bool,
    /// 判定呼び出しシーム (true, 0)。
    pub call_35070: Box<dyn FnMut(bool) -> bool>,
    /// 設定ビット 1 シーム。
    pub settings_bit1: Box<dyn FnMut() -> bool>,
    /// メニューイベントシーム。
    pub menu_event: Box<dyn FnMut() -> bool>,
    /// メニュー完了シーム。
    pub menus_done: Box<dyn FnMut() -> bool>,
    /// バッファ含有判定シーム。
    pub contains_cell: Box<dyn FnMut(u32) -> bool>,
    /// セル情報引きシーム。
    pub cell_info: Box<dyn FnMut(u32) -> CellInfo>,
    /// データ大域の有無。
    pub data_present: bool,
    /// シーン大域の有無。
    pub scene_present: bool,
    /// グリッド数大域。
    pub grids_to_load: u32,
    /// グリッドセル引きシーム。
    pub grid_cell: Box<dyn FnMut(u32, u32) -> Option<u32>>,
    /// ルートコントローラ引きシーム。
    pub root_controller: Box<dyn FnMut() -> Option<u32>>,
    /// チェッカシーム。
    pub checker: Box<dyn FnMut(u32) -> bool>,
    /// シーン有無シーム。
    pub scene_available: Box<dyn FnMut() -> bool>,
    /// 三人称判定シーム。
    pub third_person: Box<dyn FnMut() -> bool>,
    /// メニュー大域の有無。
    pub menus_present: bool,
    /// メニュー状態値。
    pub menus_mode: i32,
    /// 大域フラグ F621。
    pub flag_f621: bool,
    /// ロック判定シーム。
    pub lock_check: Box<dyn FnMut() -> bool>,
    /// イベント記録シーム。
    pub record: Box<dyn FnMut(&str)>,
}

const SENTINEL: i32 = 0x7fff_ffff;

/// 0x0043a040: 内部セルを切り替える。
pub fn change_interior_cell(
    st: &mut ChangeState,
    cell: Option<u32>,
    pos: (f32, f32),
    seams: &mut ChangeSeams,
) {
    if !(seams.busy)() {
        (seams.record)("ui_refresh");
    }
    (seams.record)("scene_flag:false");
    (seams.record)("scene_reset:0");
    let previous = st.interior;
    if previous == cell {
        (seams.record)("update_pos:false");
        return;
    }
    if (seams.render_present)() {
        (seams.record)("render_flush");
    }
    if seams.flag_cc10 {
        if previous.is_some() {
            (seams.record)("unload_a");
            if (seams.call_35070)(true) {
                (seams.record)("queue_reset");
            }
        } else if (seams.call_35070)(true) {
            (seams.record)("queue_reset");
        }
    }
    if !(seams.settings_bit1)() && !(seams.menu_event)() && !(seams.menus_done)() {
        (seams.record)("ui_load");
    }
    let info: Option<CellInfo> = cell.map(|c| (seams.cell_info)(c));
    if let Some(ci) = &info {
        if ci.obj.is_some() {
            (seams.record)("obj_call");
        }
    }
    if cell.is_some() {
        (seams.record)("name_call");
    }
    (seams.record)("mgr_a:0");
    (seams.record)("mgr_b");
    (seams.record)("mgr_c");
    let mut had_interior = false;
    if previous.is_some() {
        had_interior = true;
        (seams.record)("prev_set:true");
        (seams.record)("render_b");
        (seams.record)("mgr_add_player");
    }
    if !(seams.contains_cell)(cell.unwrap_or(0)) {
        if st.buffer_count > 0 {
            if let Some(last) = st.cells38.get(st.buffer_count - 1) {
                if *last != 0 {
                    (seams.record)(&format!("remove_last:{last}"));
                }
            }
        }
    }
    st.interior = cell;
    (seams.record)("flag_217:1");
    if let (Some(c), Some(ci)) = (cell, info.clone()) {
        if st.saved_x == SENTINEL && !had_interior {
            st.saved_x = st.grid_x;
            st.saved_y = st.grid_y;
            if seams.data_present {
                if seams.scene_present {
                    (seams.record)("scene_q_reset");
                }
                for x in 0..seams.grids_to_load {
                    for y in 0..seams.grids_to_load {
                        if let Some(loaded) = (seams.grid_cell)(x, y) {
                            let li = (seams.cell_info)(loaded);
                            if li.ty26 == 6 {
                                (seams.record)(&format!("loaded_set:false:{loaded}"));
                            }
                        }
                    }
                }
                if seams.scene_present {
                    (seams.record)("scene_q_mode:0");
                }
                if (seams.root_controller)().is_some() {
                    (seams.record)("ctrl_flag");
                    (seams.record)("call:00615510:0");
                }
                (seams.record)("root_update:0");
            }
        }
        st.grid_x = pos.0 as i32 >> 12;
        st.grid_y = pos.1 as i32 >> 12;
        (seams.record)("cell_load");
        let flag = (seams.settings_bit1)();
        (seams.record)("sky_poll");
        if ci.item_count > 0 && ci.ty26 != 3 {
            (seams.record)("transition:true");
        }
        (seams.record)("cell_world");
        let scene = (seams.scene_available)();
        if st.portal {
            (seams.record)("portal_sky");
        }
        if scene {
            (seams.record)("scene_q_reset");
        }
        (seams.record)("cell_set:true");
        if (seams.checker)(c) {
            (seams.record)("transition:true");
        }
        (seams.record)("attach_cell");
        if !flag {
            (seams.record)("global_load:1");
        }
        if scene {
            (seams.record)("scene_q_arg:0");
        }
        (seams.record)("mgr_d");
        if !(seams.busy)() && !flag && (seams.third_person)() {
            (seams.record)("iface:1");
        }
        if !flag {
            (seams.record)("proc_a");
            (seams.record)("call:00433ea0");
            (seams.record)("proc_b");
            (seams.record)("proc_c");
        }
        (seams.record)("queue_reset");
        (seams.record)("data_call");
        (seams.record)("node_update_a");
        if ci.node_child_count == 0 {
            (seams.record)("node_update_b");
        }
        (seams.record)("cell_d60c0:true");
        (seams.record)("call:00433570");
    }
    if !had_interior {
        if (seams.render_present)() {
            (seams.record)("render_done");
        }
        (seams.record)("call:00ae0cc0");
        (seams.record)("grid_clear");
    }
    if (seams.busy)() {
        (seams.record)("reset_a");
        if !seams.menus_present || seams.menus_mode != 0x17 {
            (seams.record)("event:2");
        }
    }
    if !seams.flag_f621 || (seams.lock_check)() {
        (seams.record)("lock:0");
        (seams.record)("call:0059ace0:1");
        if st.sky_flush {
            (seams.record)("sky_flush");
        }
        (seams.record)("call:0059ace0:1");
        (seams.record)("unlock");
    }
    (seams.record)("call:00619550:0");
    let name_ok = matches!(&info, Some(ci) if matches!(&ci.name, Some(n) if !n.is_empty()));
    if name_ok {
        let name = info.as_ref().unwrap().name.clone().unwrap();
        (seams.record)("ctx:0x1d");
        (seams.record)(&format!("load_image:{name}"));
        (seams.record)("set_image");
    } else {
        (seams.record)("clear_image");
    }
    if !(seams.settings_bit1)() {
        (seams.record)("final_call");
    }
}

#[cfg(test)]
#[path = "d11_tests.rs"]
mod tests;
