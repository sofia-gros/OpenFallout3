//! d08: グリッド位置更新の下書き。
//! 根拠: 原典本体 0x004399f0 の計算トレース。
//! 注: グリッド有効経路では位置は原典でも無条件に参照される（無い場合は
//! 未定義動作で一致対象外）。モデルでは (0,0) として扱う。

/// 0x004399f0 の所有者状態モデル。
pub struct GridPosState {
    pub grid_x: i32,
    pub grid_y: i32,
    pub last_x: i32,
    pub last_y: i32,
    pub unk80: f32,
    pub unk84: f32,
    pub interior: Option<u32>,
    pub world: Option<u32>,
    pub unk7d: bool,
    /// 読み込み済みフラグ大域。
    pub flag_cafc: bool,
    /// 処理中フラグ大域。
    pub flag_f29a: bool,
    /// 出力フラグ大域。
    pub out_flag: u8,
    /// 現在中心大域。
    pub center: (f32, f32),
    /// 旧中心大域。
    pub prev_center: (f32, f32),
    /// 高さ出力大域。
    pub height_out: f32,
}

/// 0x004399f0 のシーム。名前付き呼び出しは `record` へ順序どおり流れる。
pub struct GridSeams {
    /// 設定ビット引きシーム (1 / 5)。
    pub settings_bit: Box<dyn FnMut(i32) -> bool>,
    /// グリッドセル引きシーム。
    pub cell_at: Box<dyn FnMut(i32, i32) -> u32>,
    /// プレイヤー大域の有無。
    pub player_present: bool,
    /// グリッド数大域。
    pub grids_to_load: u32,
    /// 大域フラグ B98。
    pub flag_b98: Box<dyn FnMut() -> bool>,
    /// 大域フラグ C0C。
    pub flag_c0c: Box<dyn FnMut() -> bool>,
    /// 大域フラグ CC10。
    pub flag_cc10: bool,
    /// 半径源大域。
    pub half_source: Box<dyn FnMut() -> i32>,
    /// キュー可否シーム。
    pub can_queue: Box<dyn FnMut(bool) -> bool>,
    /// 混雑判定シーム。
    pub busy: Box<dyn FnMut() -> bool>,
    /// キュー空き判定シーム。
    pub queue_idle: Box<dyn FnMut() -> bool>,
    /// キュー有効判定シーム。
    pub queue_active: Box<dyn FnMut() -> bool>,
    /// プレイヤーのセル id シーム。
    pub player_cell: u32,
    /// 中心センチネル大域。
    pub sentinel_center: (f32, f32),
    /// 高さ源大域。
    pub height_value: f32,
    /// キュー管理の有無。
    pub queue_present: bool,
    /// イベント記録シーム。
    pub record: Box<dyn FnMut(&str)>,
}

const SENTINEL: i32 = 0x7fff_ffff;

fn f2i(v: f32) -> i32 {
    v as i32
}

/// 0x004399f0: 位置に応じてグリッドを更新する。
pub fn update_grid_position(
    st: &mut GridPosState,
    pos: Option<(f32, f32)>,
    arg: bool,
    seams: &mut GridSeams,
) -> i32 {
    (seams.record)("clear_list");
    (seams.record)("reset_a");
    if st.flag_cafc && !st.flag_f29a && st.interior.is_none() {
        st.flag_cafc = false;
        (seams.record)("reset_b");
    }
    if (seams.settings_bit)(1) {
        (seams.record)("sky_update");
    }
    let cell = match st.interior {
        Some(c) => c,
        None => {
            if st.grid_x != SENTINEL && st.grid_y != SENTINEL {
                (seams.cell_at)(st.grid_x, st.grid_y)
            } else {
                0
            }
        }
    };
    (seams.record)(&format!("sky_set:{cell}"));
    if !seams.player_present {
        return 0;
    }
    if st.grid_x != SENTINEL && st.grid_y != SENTINEL {
        let (px, py) = pos.unwrap_or((0.0, 0.0));
        let x = f2i(px);
        let y = f2i(py);
        let dx = x - (st.grid_x << 12) - 2048;
        let dy = y - (st.grid_y << 12) - 2048;
        let range: f32 = if seams.grids_to_load == 3 {
            3072.0
        } else {
            4096.0
        };
        st.unk80 = range - dx.abs() as f32;
        st.unk84 = range - dy.abs() as f32;
        let forced = (seams.settings_bit)(1);
        if st.unk80 > 0.0 && st.unk84 > 0.0 && !forced {
            if (seams.flag_b98)() && st.interior.is_none() {
                let cx = x >> 12;
                let cy = y >> 12;
                if st.last_x != cx || st.last_y != cy {
                    if (seams.flag_c0c)() && (seams.can_queue)(true) {
                        (seams.record)("queue_reset");
                    }
                    let half = (seams.half_source)() >> 1;
                    let mut new_x = st.last_x;
                    let ddx = cx - new_x;
                    if ddx != 0 {
                        new_x += ddx * (half + 1);
                        for i in -half..=half {
                            (seams.record)(&format!("preload:{new_x}:{}", st.last_y + i));
                        }
                    }
                    let mut new_y = st.last_y;
                    let ddy = cy - new_y;
                    if ddy != 0 {
                        new_y += ddy * (half + 1);
                        for i in -half..=half {
                            (seams.record)(&format!("preload:{}:{new_y}", st.last_x + i));
                        }
                    }
                    if ddx != 0 && ddy != 0 {
                        (seams.record)(&format!("preload:{new_x}:{new_y}"));
                    }
                }
                st.last_x = cx;
                st.last_y = cy;
            }
            return 0;
        }
        st.out_flag = 0;
        let mut loading = (seams.busy)();
        if !loading && (seams.queue_idle)() && !(seams.settings_bit)(1) {
            loading = true;
        }
        let mut cx = x >> 12;
        let mut cy = y >> 12;
        if (seams.settings_bit)(1) && (seams.settings_bit)(5) {
            cx = st.grid_x;
            cy = st.grid_y;
        }
        st.last_x = cx;
        st.last_y = cy;
        let ddx = cx - st.grid_x;
        st.grid_x = cx;
        let ddy = cy - st.grid_y;
        st.grid_y = cy;
        st.prev_center = st.center;
        let center = (
            (st.grid_x as f32 + 0.5) * 4096.0,
            (st.grid_y as f32 + 0.5) * 4096.0,
        );
        st.center = center;
        if st.prev_center == seams.sentinel_center || ddx.abs() > 1 || ddy.abs() > 1 {
            st.prev_center = center;
        }
        st.height_out = seams.height_value;
        st.flag_cafc = true;
        st.flag_f29a = true;
        (seams.record)("reset_a");
        (seams.record)("reset_b");
        (seams.record)("queue_reset2");
        if (seams.queue_active)() {
            (seams.record)("queue_flush");
        }
        if st.interior.is_none() || forced {
            if seams.flag_cc10 && (seams.can_queue)(true) {
                (seams.record)("queue_reset");
            }
            if st.world.is_none() {
                (seams.record)(&format!("ensure_world:{}", seams.player_cell));
            }
            let moved = ddx.abs() > 1 || ddy.abs() > 1;
            if seams.queue_present {
                if moved || !arg {
                    (seams.record)("q_arg:false");
                    (seams.record)("q_mode:false");
                }
                (seams.record)("q_reset_soft");
            }
            (seams.record)(&format!("set_center:{cx}:{cy}"));
            if seams.queue_present {
                if !loading && moved {
                    let _ = (seams.queue_idle)();
                }
                if moved {
                    (seams.record)("q_mode:false");
                } else {
                    (seams.record)(&format!("q_mode:{arg}"));
                }
            }
            if !loading {
                (seams.record)("load_cells");
            }
            if ddx.abs() > 1 || ddy.abs() > 1 {
                (seams.record)("reload_far");
            }
            if seams.queue_present {
                (seams.record)("q_reset_hard");
            }
            (seams.record)("grid_refresh");
            st.unk7d = true;
            if seams.queue_present {
                if moved {
                    (seams.record)("q_arg:false");
                } else {
                    (seams.record)(&format!("q_arg:{arg}"));
                }
            }
        }
        (seams.record)("queue_reset");
        (seams.record)("process");
        if st.interior.is_none() {
            (seams.record)("terrain_update");
        }
        st.out_flag = 1;
        return 1;
    }
    if let Some((px, py)) = pos {
        st.grid_x = f2i(px) >> 12;
        st.grid_y = f2i(py) >> 12;
        st.last_x = st.grid_x;
        st.last_y = st.grid_y;
    }
    (seams.record)("transition:true");
    (seams.record)("update_pos:false");
    1
}

#[cfg(test)]
#[path = "d08_tests.rs"]
mod tests;
