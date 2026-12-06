//! d02: グリッド再読込、対象通知、フォーム有効化の下書き。
//! 根拠: 原典本体 0x00438c80 / 0x0043c1c0 / 0x0043cb10 の計算トレース。

/// 0x00438c80 の未同定 callee 群のシーム。
pub struct GridSeams {
    /// 読み込みグリッド数（大域値シーム）。
    pub grids_to_load: u32,
    /// 混雑判定シーム。開始時に 2 回評価される。
    pub busy_check: Box<dyn FnMut() -> bool>,
    /// 設定フラグ 0x10 の設定シーム。
    pub set_flag10: Box<dyn FnMut(bool)>,
    /// キュー大域の有無。
    pub queue_present: bool,
    /// キュー呼び出しシーム（"reset" / "arg0"）。
    pub queue_event: Box<dyn FnMut(&str)>,
    /// セル準備シーム (gx, gy, 世界 x, 世界 y)。
    pub prepare_cell: Box<dyn FnMut(u32, u32, i32, i32)>,
    /// セル引きシーム（世界 x, 世界 y）。生成なし。0 は無し。
    pub lookup_cell: Box<dyn FnMut(i32, i32) -> u32>,
    /// バッファ保持判定シーム。
    pub holds: Box<dyn FnMut(u32) -> bool>,
    /// マネージャ有効判定シーム。
    pub mgr_active: Box<dyn FnMut() -> bool>,
    /// マネージャ問い合わせシーム。
    pub mgr_poll: Box<dyn FnMut() -> bool>,
    /// マネージャ有効設定シーム。
    pub mgr_set_active: Box<dyn FnMut(bool)>,
    /// マネージャ (0,0,0) 呼び出しシーム。
    pub mgr_event: Box<dyn FnMut()>,
    /// 設定ビット 1 シーム。
    pub settings_bit1: Box<dyn FnMut() -> bool>,
    /// 設定更新シーム。
    pub settings_update: Box<dyn FnMut(i32)>,
    /// ワールド有無シーム。第 2 走査ではセルごとに評価される。
    pub world_present: Box<dyn FnMut() -> bool>,
    /// セル状態 (+0x26) シーム。
    pub cell_state: Box<dyn FnMut(u32) -> u8>,
    /// セルフラグ設定シーム。
    pub cell_set_flag: Box<dyn FnMut(u32, bool)>,
    /// セルのノード取得シーム。
    pub cell_node: Box<dyn FnMut(u32) -> u32>,
    /// ノード更新 A シーム。
    pub node_update_a: Box<dyn FnMut(u32)>,
    /// ノード子数 (+0xa8) シーム。
    pub node_child_count: Box<dyn FnMut(u32) -> u16>,
    /// ノード更新 B シーム（時刻 0.0 の更新データ）。
    pub node_update_b: Box<dyn FnMut(u32, f32)>,
    /// 保存参照の減算シーム。新しい参照数を返す。
    pub ref_decrement: Box<dyn FnMut(u32) -> i64>,
    /// 保存参照の破棄シーム。
    pub ref_destroy: Box<dyn FnMut(u32)>,
}

/// 0x00438c80 の所有者状態モデル。
pub struct GridState {
    pub center_x: i32,
    pub center_y: i32,
    /// PushBuffered の順序記録。
    pub buffered: Vec<u32>,
    /// 先頭追加リスト（先頭が最後に追加されたセル）。
    pub cell_list: Vec<u32>,
    /// 解放対象の保存参照。
    pub saved_ref: Option<u32>,
    /// 終了時に 1 になる大域フラグのモデル。
    pub out_flag: u8,
}

/// 0x00438c80: グリッド範囲のセルを再読込する。メモリ文脈タグは 26。
pub fn refresh_grid_cells(state: &mut GridState, seams: &mut GridSeams) {
    let grids = seams.grids_to_load;
    let corner_x = state.center_x - (grids as i32 >> 1);
    let corner_y = state.center_y - (grids as i32 >> 1);
    let mut postpone = false;
    if (seams.busy_check)() {
        postpone = true;
    }
    let busy = (seams.busy_check)();
    let _ = busy; // 原典でも 2 回目の結果は両腕同一の呼び出しにしか使われない。
    (seams.set_flag10)(true);
    if seams.queue_present {
        (seams.queue_event)("reset");
    }
    for gx in 0..grids {
        for gy in 0..grids {
            (seams.prepare_cell)(gx, gy, corner_x + gx as i32, corner_y + gy as i32);
            let cell = (seams.lookup_cell)(corner_x + gx as i32, corner_y + gy as i32);
            if (seams.holds)(cell) {
                state.buffered.push(cell);
            }
            let _ = (seams.mgr_poll)();
        }
    }
    if seams.queue_present {
        (seams.queue_event)("arg0");
    }
    if (seams.mgr_active)() {
        let prior = (seams.mgr_poll)();
        (seams.mgr_set_active)(true);
        (seams.mgr_event)();
        (seams.mgr_set_active)(false);
        (seams.mgr_set_active)(prior);
    }
    (seams.set_flag10)(false);
    if !(seams.settings_bit1)() {
        (seams.settings_update)(0);
    }
    if seams.queue_present {
        (seams.queue_event)("reset");
    }
    for gx in 0..grids {
        for gy in 0..grids {
            if (seams.world_present)() {
                let cell = (seams.lookup_cell)(corner_x + gx as i32, corner_y + gy as i32);
                if cell != 0 {
                    if (seams.cell_state)(cell) == 5 {
                        (seams.cell_set_flag)(cell, !postpone);
                        state.buffered.push(cell);
                        let node = (seams.cell_node)(cell);
                        (seams.node_update_a)(node);
                        if (seams.node_child_count)(node) == 0 {
                            (seams.node_update_b)(node, 0.0);
                        }
                    }
                    state.cell_list.insert(0, cell);
                }
            }
        }
    }
    if seams.queue_present {
        (seams.queue_event)("arg0");
    }
    if let Some(r) = state.saved_ref.take() {
        if (seams.ref_decrement)(r) == 0 {
            (seams.ref_destroy)(r);
        }
    }
    state.out_flag = 1;
}

/// 0x0043c1c0: 対象があればその処理を 1 回呼ぶ。
pub fn notify_target(target: Option<u32>, call: &mut dyn FnMut(u32)) {
    if let Some(t) = target {
        call(t);
    }
}

/// 0x0043cb10 のフォームモデル。
pub struct ActivateForm {
    /// フラグ群 (+0x08)。ビット 5 が立っていれば即時復帰。
    pub flags08: u32,
    /// フラグ群 (+0x24)。ビット 0 が立っていればサブ呼び出しを省く。
    pub flags24: u32,
    /// フィールド (+0x26)。
    pub field26: u8,
    /// フィールド (+0x50)。
    pub field50: u32,
}

/// 0x0043cb10 のシーム。
pub struct ActivateSeams {
    /// 設定ビット（+0x244 のビット 1）。
    pub settings_bit1: bool,
    /// プレイヤーフラグ (+0x5a9)。
    pub player_flag: u8,
    /// マネージャ登録シーム。
    pub register: Box<dyn FnMut()>,
    /// 残件有無シーム。
    pub next_pending: Box<dyn FnMut() -> bool>,
    /// 残件処理シーム。
    pub step: Box<dyn FnMut(i32)>,
    /// 参照チェックシーム。
    pub ref_check: Box<dyn FnMut() -> bool>,
}

/// 0x0043cb10 の大域状態モデル。
pub struct ActivateState {
    /// 処理中フラグ大域。
    pub busy_flag: u8,
    /// TLS カウンタ大域。
    pub tls: u32,
}

/// 0x0043cb10: フォームを有効化する一連の処理。実行したら true。
pub fn activate_form(
    form: Option<&mut ActivateForm>,
    state: &mut ActivateState,
    seams: &mut ActivateSeams,
    events: &mut Vec<String>,
) -> bool {
    let form = match form {
        Some(f) => f,
        None => return false,
    };
    if (form.flags08 >> 5) & 1 != 0 {
        return false;
    }
    state.busy_flag = 1;
    let mut saved: u8 = 0;
    if seams.settings_bit1 {
        saved = (!state.tls & 1) as u8;
        state.tls |= 1;
    }
    events.push("set_flag:true".to_string());
    (seams.register)();
    form.field26 = 1;
    events.push("clear_a".to_string());
    events.push("clear_b".to_string());
    while (seams.next_pending)() {
        (seams.step)(0);
        events.push("step:0".to_string());
    }
    if seams.player_flag == 0 {
        let v = !(seams.ref_check)();
        events.push(format!("set_bool:{v}"));
    }
    if form.flags24 & 1 == 0 {
        events.push("sub_a".to_string());
        events.push("call_a".to_string());
    }
    events.push("finalize".to_string());
    form.field50 = 0;
    if form.flags24 & 1 == 0 {
        events.push("sub_b".to_string());
        events.push("call_b".to_string());
    }
    if seams.settings_bit1 {
        events.push(format!("restore:{saved}"));
    }
    state.busy_flag = 0;
    true
}

#[cfg(test)]
#[path = "d02_tests.rs"]
mod tests;
