//! d13: 現在セルの再読込の下書き。
//! 根拠: 原典本体 0x0043a670 の計算トレース。
//! 注: 末尾のワールド参照は原典では無条件（無い場合は未定義動作で一致
//! 対象外）。モデルでは有無シームで判定する。

/// 0x0043a670 の所有者状態モデル。
pub struct ReloadState {
    pub name: Option<u32>,
    pub interior: Option<u32>,
    pub saved_x: i32,
    pub saved_y: i32,
    pub grid_x: i32,
    pub grid_y: i32,
    pub old_x: i32,
    pub old_y: i32,
    /// 読み込み済みリストの有無フラグ。
    pub loaded_flag: bool,
    /// オブジェクト待ちフラグ。
    pub wait_flag: bool,
    pub flag_217: bool,
    pub flag_7ba0: bool,
    pub flag_cf81: bool,
    pub center: (f32, f32),
    pub prev_center: (f32, f32),
    pub height_out: f32,
    pub flag_cafc: bool,
    pub flag_f29a: bool,
    pub flag_f29b: bool,
}

/// 0x0043a670 のシーム。名前付き呼び出しは `record` へ順序どおり流れる。
pub struct ReloadSeams {
    /// ワールド有無シーム（開始時と末尾で評価）。
    pub world_present: Box<dyn FnMut() -> bool>,
    /// 名前テキスト引きシーム。
    pub name_text: Box<dyn FnMut(u32) -> u32>,
    /// 一時シーン引きシーム。
    pub scene_tmp: Box<dyn FnMut() -> Option<u32>>,
    /// シーンキー引きシーム。
    pub scene_key: Box<dyn FnMut(u32) -> u32>,
    /// メインセルキー引きシーム。
    pub main_key: Box<dyn FnMut() -> u32>,
    /// 含有判定シーム。
    pub contains: Box<dyn FnMut(u32) -> bool>,
    /// モード判定シーム（複数回評価される）。
    pub mode: Box<dyn FnMut() -> bool>,
    /// 再読込可否シーム。
    pub reload_check: Box<dyn FnMut((f32, f32)) -> bool>,
    /// 内部セルのグリッド引きシーム。
    pub interior_grid: Box<dyn FnMut(u32) -> Option<u32>>,
    /// ルート落下フラグシーム。
    pub drop_flag: Box<dyn FnMut() -> bool>,
    /// 空問い合わせシーム。
    pub sky_poll: Box<dyn FnMut() -> bool>,
    /// グリッドセル引きシーム。
    pub cell_at: Box<dyn FnMut(i32, i32) -> u32>,
    /// チェッカシーム。
    pub checker: Box<dyn FnMut(u32) -> bool>,
    /// ルート有無シーム。
    pub root_present: Box<dyn FnMut() -> bool>,
    /// 処理中判定シーム。
    pub playing: Box<dyn FnMut() -> bool>,
    /// シーン完了判定シーム。
    pub scene_done: Box<dyn FnMut(u32) -> bool>,
    /// テクスチャ値 A シーム。
    pub tex_val_a: Box<dyn FnMut() -> u32>,
    /// テクスチャ値 B シーム。
    pub tex_val_b: Box<dyn FnMut() -> u32>,
    /// メニュー大域の有無。
    pub menus_present: bool,
    /// メニュー状態値。
    pub menus_mode: i32,
    /// 大域フラグ F621。
    pub flag_f621: bool,
    /// ロック判定シーム。
    pub lock_check: Box<dyn FnMut() -> bool>,
    /// 中心定数シーム。
    pub center_const: f32,
    /// 高さ源シーム。
    pub height_now: f32,
    /// ワールドチェックシーム（末尾）。
    pub world_check: Box<dyn FnMut() -> bool>,
    /// 名前文字列引きシーム。
    pub name_str: Box<dyn FnMut(u32) -> String>,
    /// イベント記録シーム。
    pub record: Box<dyn FnMut(&str)>,
}

const SENTINEL: i32 = 0x7fff_ffff;

/// 0x0043a670: 現在セルを再読込する。
pub fn reload_current_cell(st: &mut ReloadState, point: (f32, f32), seams: &mut ReloadSeams) {
    if (seams.world_present)() {
        (seams.record)("terrain_a");
        (seams.record)("terrain_b");
    }
    st.flag_217 = false;
    if let Some(n) = st.name {
        let v = (seams.name_text)(n);
        (seams.record)(&format!("name_call:{v}"));
    }
    (seams.record)("call:00ad3b60:0");
    (seams.record)("root_54380:1");
    let scene_tmp = (seams.scene_tmp)();
    if let Some(scene) = scene_tmp {
        if (seams.main_key)() == (seams.scene_key)(scene) {
            (seams.record)("main_clear:0");
        }
        (seams.record)("scene_set:true");
        if !(seams.contains)(scene) {
            (seams.record)(&format!("activate_scene:{scene}"));
        } else {
            (seams.record)("scene_set36:true");
        }
        (seams.record)("call:008d7dc0:0");
        if !(seams.mode)() {
            if st.saved_x != SENTINEL {
                if st.loaded_flag {
                    st.grid_x = st.saved_x;
                    st.grid_y = st.saved_y;
                    (seams.record)("reload_grid");
                } else {
                    st.grid_x = SENTINEL;
                    st.grid_y = SENTINEL;
                    st.old_x = st.grid_x;
                    st.old_y = st.grid_y;
                }
                st.saved_x = SENTINEL;
                st.saved_y = SENTINEL;
            } else if !(seams.reload_check)(point) {
                st.grid_x = SENTINEL;
                st.grid_y = SENTINEL;
                st.old_x = st.grid_x;
                st.old_y = st.grid_y;
            }
        }
        (seams.record)("main_c");
        (seams.record)("main_add_player");
    }
    if let Some(cell) = st.interior {
        if (seams.interior_grid)(cell).is_some() {
            (seams.record)("grid_reset:0");
        }
        (seams.record)("call:00615510:1");
    }
    let drop = (seams.drop_flag)();
    (seams.record)(&format!("root_reset69:{drop}"));
    let mode = (seams.mode)();
    let state_b = (seams.sky_poll)();
    (seams.record)(&format!("update_pos:{}", !state_b));
    let cell_a = (seams.cell_at)(st.grid_x, st.grid_y);
    if (seams.checker)(cell_a) {
        (seams.record)(&format!("transition:1:{cell_a}"));
    }
    if (seams.root_present)() {
        (seams.record)("root_q_reset");
    }
    if !mode {
        (seams.record)("global_load:4");
    }
    (seams.record)("call:0047b860");
    (seams.record)("reset_a");
    (seams.record)("reset_b");
    if (seams.root_present)() {
        (seams.record)("root_q_arg:0");
    }
    (seams.record)("mgr_d");
    (seams.record)("call:00435870");
    st.flag_7ba0 = false;
    (seams.record)("place_sound");
    st.flag_7ba0 = true;
    if !(seams.playing)() && !mode {
        (seams.record)("iface:true");
    }
    if !mode {
        (seams.record)("proc_a");
        (seams.record)("call:00433ea0");
        (seams.record)("proc_b");
        (seams.record)("proc_c");
    }
    if let Some(scene) = scene_tmp {
        if !(seams.scene_done)(scene) {
            let a = (seams.tex_val_a)();
            (seams.record)(&format!("tex_refresh:{a}"));
            let b = (seams.tex_val_b)();
            (seams.record)(&format!("tex_refresh:{b}"));
        }
    }
    (seams.record)("call:004332e0");
    (seams.record)("sky_mode:0");
    (seams.record)("obj_update");
    (seams.record)("call:00619550:0");
    if (seams.playing)() {
        (seams.record)("reset_a2");
        if !seams.menus_present || seams.menus_mode != 0x17 {
            (seams.record)("event:2");
        }
    }
    if !seams.flag_f621 || (seams.lock_check)() {
        (seams.record)("lock:0");
        (seams.record)("call:0059ace0:1");
        if st.wait_flag {
            (seams.record)("sky_flush");
        }
        (seams.record)("call:0059ace0:1");
        (seams.record)("unlock");
    }
    match st.name {
        Some(n) => {
            let s = (seams.name_str)(n);
            if !s.is_empty() {
                (seams.record)("ctx:0x1d");
                (seams.record)("load_image");
                (seams.record)("set_image");
            } else {
                (seams.record)("clear_image");
            }
        }
        None => {
            (seams.record)("clear_image");
        }
    }
    st.flag_cf81 = true;
    st.center = (
        (st.grid_x as f32 + 0.5) * seams.center_const,
        (st.grid_y as f32 + 0.5) * seams.center_const,
    );
    st.prev_center = st.center;
    st.height_out = seams.height_now;
    st.flag_cafc = false;
    st.flag_f29a = st.flag_cafc;
    st.flag_f29b = (seams.world_check)();
    if !(seams.mode)() {
        (seams.record)("final_call");
    }
}

#[cfg(test)]
#[path = "d13_tests.rs"]
mod tests;
