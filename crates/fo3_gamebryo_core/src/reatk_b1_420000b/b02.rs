//! b02: MRU リスト・キュー状態・セル移動テスト・木走査・整列・生成系（8行）。
//! 配置先: crates/fo3_gamebryo_core/src/reatk_b1_420000b/b02.rs


#[cfg(test)]
#[path = "b02_tests.rs"]
mod tests;

// ================= 0x00433570 =================

/// 項目を先頭へ寄せる MRU 操作（0x00433570）。
///
/// トレース: 含有判定シームが真なら、容量の範囲を先頭から探し、見つけた
/// 位置から先頭までを 1 つずつ後ろへずらして先頭へ値を置く（無ければ
/// 何もしない）。偽なら末尾から先頭へ走査し、末尾の非 null 項目を
/// 追い出しシームへ渡し、全項目を 1 つ後ろへずらして先頭を 0 にした後、
/// 先頭へ値を置く。
pub fn touch_mru_item(
    items: &mut [u32],
    capacity: u32,
    value: u32,
    contains: &mut impl FnMut(u32) -> bool,
    evict: &mut impl FnMut(u32),
) {
    let cap = capacity as usize;
    if contains(value) {
        let mut i = 0usize;
        while i < cap {
            if items[i] == value {
                let mut j = i;
                while j > 0 {
                    items[j] = items[j - 1];
                    j -= 1;
                }
                items[0] = value;
                return;
            }
            i += 1;
        }
        return;
    }
    let last = cap as i32 - 1;
    let mut i = last;
    while i >= 0 {
        let iu = i as usize;
        if i == last && items[iu] != 0 {
            evict(items[iu]);
        }
        if i > 0 {
            items[iu] = items[iu - 1];
        } else {
            items[0] = 0;
        }
        i -= 1;
    }
    items[0] = value;
}

// ================= 0x00433800 =================

/// 項目を取り除いて追い出し、列を詰める（0x00433800）。
///
/// トレース: 容量の範囲を先頭から探し、一致したら追い出しシームへ渡して
/// その位置を 0 にし、走査を止める。続いて止めた位置から末尾の 1 つ前
/// までを前へ詰め、末尾を 0 にし、dirty を立てる。見つからなかった場合も
/// 末尾の 0 化と dirty は実行される。
pub fn remove_and_evict_item(
    items: &mut [u32],
    capacity: u32,
    item: u32,
    evict: &mut impl FnMut(u32),
    dirty: &mut bool,
) {
    let cap = capacity as usize;
    let mut i = 0usize;
    while i < cap {
        if items[i] == item {
            evict(item);
            items[i] = 0;
            break;
        }
        i += 1;
    }
    while i + 1 < cap {
        items[i] = items[i + 1];
        i += 1;
    }
    items[cap - 1] = 0;
    *dirty = true;
}

// ================= 0x00430bc0 =================

/// 参照ビュー（+0x3c の対象 id だけを保持）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RefView {
    /// 対象オブジェクト id（0 が null）。
    pub field_3c: u32,
}

/// キュー項目（フラグ 64 ビットと状態設定シームの記録）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct QueuedEntry {
    /// フラグ（lo/hi を合わせた 64 ビット）。
    pub flags: i64,
    /// SetState シームへ渡された値の記録。
    pub state_sets: Vec<i32>,
}

/// マップ反復子の状態（フラグのビット 2 が終了）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct IterState {
    /// 反復子フラグ。
    pub flags: u8,
}

/// キュー全項目の状態を最新化する（0x00430bc0）。
///
/// トレース: do-while でマップ反復シームを回す（終了は反復子フラグの
/// ビット 2）。取得できたら参照の対象を読み、対象がある場合のみ:
/// 現在値はキュー項目フラグを 16 ビット右シフトした下位バイト。
/// 対象が引数 target と一致し参照チェックシームが真なら状態 0、
/// そうでなければ管理シーム (対象, 0) の結果。現在値と違えば
/// SetState シームで書く。
pub fn update_queued_states(
    refs: &[RefView],
    queues: &mut [QueuedEntry],
    target: u32,
    next: &mut impl FnMut(&mut IterState, &mut u32, &mut u32) -> bool,
    iter: &mut IterState,
    ref_check: &mut impl FnMut(u32) -> bool,
    mgr_state: &mut impl FnMut(u32, i32) -> i32,
) {
    loop {
        let mut key = 0u32;
        let mut value = 0u32;
        if next(iter, &mut key, &mut value) {
            let obj = refs[(key - 1) as usize].field_3c;
            if obj != 0 {
                let q = &queues[(value - 1) as usize];
                let cur = ((q.flags >> 16) as u8) as i32;
                let state = if obj == target && ref_check(key) {
                    0
                } else {
                    mgr_state(obj, 0)
                };
                if cur != state {
                    queues[(value - 1) as usize].state_sets.push(state);
                }
            }
        }
        if iter.flags & 2 != 0 {
            break;
        }
    }
}

// ================= 0x004344f0 =================

/// 保持項目を差し替える（0x004344f0）。
///
/// トレース: 旧項目があり新しい項目と異なれば、旧項目を破棄シーム→
/// 解放シームの順に処理し、スロットを 0 にする。その後スロットへ
/// 新しい項目を代入する（同値・null の場合は破棄も解放もしない）。
pub fn replace_item(
    slot: &mut u32,
    value: u32,
    destroy: &mut impl FnMut(u32),
    free: &mut impl FnMut(u32),
) {
    let old = *slot;
    if old != 0 && old != value {
        destroy(old);
        free(old);
        *slot = 0;
    }
    *slot = value;
}

// ================= 0x004365d0 =================

/// セル情報（移動テストの入力）。
#[derive(Clone, Debug, PartialEq)]
pub struct CellInfo {
    /// セル id（%08X 表示と読み込みシームに使う）。
    pub id: u32,
    /// フラグバイト（ビット 0 が内部セル）。
    pub flags: u8,
    /// セル名（None は空文字列として表示）。
    pub name: Option<String>,
    /// 外部セルの格子 x（取得 callee の結果を保持）。
    pub grid_x: i32,
    /// 外部セルの格子 y（取得 callee の結果を保持）。
    pub grid_y: i32,
}

impl CellInfo {
    fn name(&self) -> &str {
        self.name.as_deref().unwrap_or("")
    }
}

/// セル移動まわりのシーム群。
pub trait MoveSeams {
    /// 書式付きログ出力シーム（整形済み文字列を受け取る）。
    fn log(&mut self, msg: String);
    /// 時刻取得シーム。
    fn tick(&mut self) -> u32;
    /// セル読み込みシーム。
    fn load_cell(&mut self, a: i32, cell: u32);
    /// モード設定シーム。
    fn set_mode(&mut self, v: i32);
    /// 浮動小数値の設定シーム。
    fn set_float(&mut self, v: f32);
    /// 管理オブジェクト呼び出しシーム（1 と 2 が 2 種の呼び出し）。
    fn mgr_call(&mut self, which: u8);
    /// 種別設定シーム。
    fn set_type(&mut self, ty: u32);
}

/// セル移動の負荷テスト（0x004365d0）。
///
/// トレース: セルが null なら何もしない。内部セル（フラグビット 0）なら
/// 「Moving to interior cell %08X 名前」、外部なら格子座標つきで記録。
/// 時刻取得→読み込み (0, セル) →モード 5→時刻取得→時刻取得から
/// start を引いて総時間を時:分:秒へ分解し、経過秒つきで完了を記録。
/// 続いて浮動小数 120.0 の設定、管理呼び出し 1・2・1 の順、種別が
/// 4 か 5 の場合のみ種別設定シームを呼ぶ。
pub fn move_to_cell_test(cell: Option<&CellInfo>, ty: u32, start: u32, seams: &mut impl MoveSeams) {
    let cell = match cell {
        Some(c) => c,
        None => return,
    };
    let interior = cell.flags & 1 != 0;
    if interior {
        seams.log(format!("Moving to interior cell {:08X} {}", cell.id, cell.name()));
    } else {
        seams.log(format!(
            "Moving to exterior cell {:08X} ({},{}) {}",
            cell.id,
            cell.grid_x,
            cell.grid_y,
            cell.name()
        ));
    }
    let begin = seams.tick();
    seams.load_cell(0, cell.id);
    seams.set_mode(5);
    let end = seams.tick();
    let mut total = seams.tick().wrapping_sub(start);
    let hours = total / 3_600_000;
    total -= hours * 3_600_000;
    let minutes = total / 60_000;
    total -= minutes * 60_000;
    let seconds = total / 1000;
    let elapsed = end.wrapping_sub(begin);
    let elapsed_secs = (elapsed as f32) / 1000.0;
    if interior {
        seams.log(format!(
            "Interior cell finished loading in {elapsed_secs:.2} seconds.  Total test time: {hours:02}:{minutes:02}:{seconds:02}"
        ));
    } else {
        seams.log(format!(
            "Exterior cell ({},{}) finished loading in {elapsed_secs:.2} seconds.  Total test time: {hours:02}:{minutes:02}:{seconds:02}",
            cell.grid_x, cell.grid_y
        ));
    }
    seams.set_float(120.0);
    seams.mgr_call(1);
    seams.mgr_call(2);
    seams.mgr_call(1);
    if ty == 4 || ty == 5 {
        seams.set_type(ty);
    }
}

