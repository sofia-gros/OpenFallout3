//! B111 コア部: 小規模で計算が閉じる行の下書き。
//! 各関数の doc は正典トレースの計算順序を示す（日本語）。

/// VA 00640000: dest を初期化した後、i 行・j 列の順に
/// dest.rows[i][j] = src.rows[order[i]][ order[j] ] を代入し dest を返す。
pub fn b111_00640000_grid_permute(
    src_rows: &[Vec<u8>],
    order: &[u8],
    n: u8,
    init_dest: &mut dyn FnMut(u8) -> Vec<Vec<u8>>,
) -> Vec<Vec<u8>> {
    let mut dest = init_dest(n);
    for i in 0..(n as usize) {
        for j in 0..(n as usize) {
            let s = &src_rows[order[i] as usize];
            let oj = order[j];
            dest[i][j] = s[oj as usize];
        }
    }
    dest
}

/// VA 006440e0: 包含していれば 0、そうでなければ 1 を返す。
pub fn b111_006440e0_contains_inverted(contains: bool) -> u32 {
    if contains { 0 } else { 1 }
}

/// VA 00644100: 差分 d を作り、d.y != 0 なら atan(d.x/d.y) を取り
/// d.y < 0 なら π を加え、d.y == 0 かつ d.x < 0 なら π とする。
/// 最後に角度正規化シームを通し 180/π を掛ける。因子 180/π は
/// f32 で割ってから double へ広げた値（正典の精度順序どおり）。
/// π 加算の定数も正典では float リテラル（末尾 f）であり、double へ
/// 広げた値 3.1415927410125732421875 を加える（f64 リテラルではない）。
pub fn b111_00644100_angle_degrees(
    from: (f32, f32),
    to: (f32, f32),
    normalize: &mut dyn FnMut(f32) -> f64,
) -> f64 {
    let mut angle: f32 = 0.0;
    let dx = to.0 - from.0;
    let dy = to.1 - from.1;
    if dy != 0.0 {
        angle = (dx / dy).atan();
        if dy < 0.0 {
            angle = (angle as f64 + (3.14159265358979323846f32 as f64)) as f32;
        }
    } else if dx < 0.0 {
        angle = 3.14159265f32;
    }
    normalize(angle) * ((180.0f32 / 3.14159265f32) as f64)
}

/// VA 00645c20: next も item も無ければ 1、あれば 0。
pub fn b111_00645c20_node_is_empty(has_next: bool, has_item: bool) -> i32 {
    if !has_next && !has_item { 1 } else { 0 }
}

/// VA 00653050: 引数が無ければ true、内側の文字が '.' でなければ true。
pub fn b111_00653050_outer_char_check(inner_char: Option<char>) -> bool {
    match inner_char {
        None => true,
        Some(c) => c != '.',
    }
}

/// VA 00652de0: グローバルがあればその値を、無ければ 0 を返す。
pub fn b111_00652de0_global_value_or_zero(global_value: Option<i32>) -> i32 {
    global_value.unwrap_or(0)
}

/// VA 00657ea0: cur を next へ進め、無くなれば head へ戻す。
/// 戻り値は新しい cur のインデックス（head は usize::MAX で表す）。
pub fn b111_00657ea0_iter_advance(next: Option<usize>) -> usize {
    next.unwrap_or(usize::MAX)
}

/// VA 0065a060: 判定シームが真なら 28、偽なら 20。
pub fn b111_0065a060_pick_28_or_20(flag: bool) -> u32 {
    if flag { 28 } else { 20 }
}

/// VA 00649bf0: index-1 <= 0x49（符号なし）のときだけ values[index] へ書く。
pub fn b111_00649bf0_indexed_store(values: &mut [u32], index: u32, value: u32) {
    if index.wrapping_sub(1) <= 0x49 {
        values[index as usize] = value;
    }
}

/// VA 0065d7d0: グローバルがあり unk118 < n*n なら 1、他は 0。
pub fn b111_0065d7d0_below_square(unk118: Option<u32>, n: u32) -> i32 {
    match unk118 {
        Some(v) if v < n * n => 1,
        _ => 0,
    }
}

/// VA 0065d800 / 0065d830: グローバルがあればタイル値、無ければ 1.0。
pub fn b111_0065d800_tile_value_or_one(tile_value: Option<f32>) -> f32 {
    tile_value.unwrap_or(1.0)
}

/// VA 0065d380: item があり、現在の所有者が item の所有者と違えば 1。
pub fn b111_0065d380_current_differs(item_owner: Option<u32>, current: u32) -> i32 {
    match item_owner {
        Some(owner) if current != owner => 1,
        _ => 0,
    }
}

/// VA 0065d560: obj が無いか、フラグ 11 ありか、内部チェック真なら 1。
pub fn b111_0065d560_blocked(obj_present: bool, flag11: bool, inner_check: bool) -> i32 {
    if !obj_present || flag11 || inner_check { 1 } else { 0 }
}

/// VA 00641b50: 現在 tick が次回更新 tick を超えたときだけ更新を呼ぶ。
pub fn b111_00641b50_refresh_if_due(now_tick: u32, next_tick: u32, refresh: &mut dyn FnMut()) {
    if now_tick > next_tick {
        refresh();
    }
}

/// VA 00641fa0: リセット処理を呼び、フラグを false、値を 0 にする。
/// 戻り値は (flag, value) の着地後の状態。
pub fn b111_00641fa0_reset_target(reset: &mut dyn FnMut()) -> (bool, i32) {
    reset();
    (false, 0)
}

/// VA 0065a170: グローバルがあれば state へ 7 を書く。
pub fn b111_0065a170_set_state_seven(state: Option<&mut u32>) {
    if let Some(s) = state {
        *s = 7;
    }
}

/// VA 0064bfb0: グローバルがあればその object で有効化を呼ぶ。
pub fn b111_0064bfb0_activate_if_present(
    object: Option<u32>,
    activate: &mut dyn FnMut(u32, i32, bool),
) {
    if let Some(obj) = object {
        activate(obj, 0, true);
    }
}

/// VA 0065d590: タイルへ選択キーで 0.0 / true を設定する呼び出し 1 回。
/// キーはマップメニュー構築時点のスナップショット値 (selected) を受け取る。
pub fn b111_0065d590_tile_set_zero(selected_key: u32, ops: &mut Vec<(u32, f32, bool)>) {
    ops.push((selected_key, 0.0, true));
}

/// VA 00652b20: 0xfac の値が 0 以上かを float 化して 0xfa3 へ設定する。
pub fn b111_00652b20_tile_set_nonnegative(fac_value: f32, ops: &mut Vec<(u32, f32, bool)>) {
    let v = if fac_value >= 0.0 { 1.0 } else { 0.0 };
    ops.push((0xfa3, v, true));
}

/// VA 00640cf0: 名前を消去し初期化シームを呼び、タイルへ 0x1005 と
/// 0x1008 の順に -1.0 / true を設定する。
pub fn b111_00640cf0_clear_name_and_tile(
    name_cleared: &mut bool,
    init_name: &mut dyn FnMut(),
    ops: &mut Vec<(u32, f32, bool)>,
) {
    *name_cleared = true;
    init_name();
    ops.push((0x1005, -1.0, true));
    ops.push((0x1008, -1.0, true));
}

/// VA 0065a1f0: スロット 2,3,0,1 の順に問い合わせ、短絡 OR で返す。
pub fn b111_0065a1f0_any_control(check: &mut dyn FnMut(u32, u32) -> bool, control: u32) -> bool {
    check(2, control) || check(3, control) || check(0, control) || check(1, control)
}

/// VA 0065d320: enable のときだけ 0xfa1=348.0、0xfa2=170.0 の順に設定。
pub fn b111_0065d320_enable_layout(enable: bool, ops: &mut Vec<(u32, f32, bool)>) {
    if enable {
        ops.push((0xfa1, 348.0, true));
        ops.push((0xfa2, 170.0, true));
    }
}

/// VA 0065d860 / 0065d890: ホルダがあるときだけ値をタイルへ設定する。
/// キーはマップメニュー構築時点のスナップショット値 (magnification) を受け取る。
pub fn b111_0065d860_set_if_holder(
    holder_present: bool,
    magnification_key: u32,
    value: f32,
    ops: &mut Vec<(u32, f32, bool)>,
) {
    if holder_present {
        ops.push((magnification_key, value, true));
    }
}

/// VA 006552f0: タイルがあり enabled 特性が真のときだけ true。
pub fn b111_006552f0_tile_enabled(tile_present: bool, enabled: bool) -> bool {
    tile_present && enabled
}

/// VA 00657c10: レベルが上限以上なら 0.0、他は (value-low)/(high-low)。
pub fn b111_00657c10_level_progress(
    level: i32,
    cap: i32,
    value: f32,
    bound: &mut dyn FnMut(i32) -> f32,
) -> f32 {
    if level >= cap {
        return 0.0;
    }
    let low = bound(level);
    let high = bound(level + 1);
    (value - low) / (high - low)
}

/// VA 0065e9b0: グローバルなし→true、blocked→false、リスト走査で
/// watched と一致すれば false。data が無いノードで走査を止める。
pub fn b111_0065e9b0_menu_allowed(
    global_present: bool,
    blocked: bool,
    list_data: &[Option<u32>],
    watched: u32,
) -> bool {
    if !global_present {
        return true;
    }
    if blocked {
        return false;
    }
    let mut allowed = true;
    for entry in list_data {
        match entry {
            None => break,
            Some(d) => {
                if *d == watched {
                    allowed = false;
                }
            }
        }
    }
    allowed
}

/// VA 00646610 / 006465c0: 非アクティブ→false。走査で真の項目があれば
/// true、無ければフラグを落として false。
pub fn b111_00646610_scan_or_deactivate(active: bool, flags: &[bool]) -> (bool, bool) {
    if !active {
        return (false, false);
    }
    for f in flags {
        if *f {
            return (true, true);
        }
    }
    (false, false)
}
