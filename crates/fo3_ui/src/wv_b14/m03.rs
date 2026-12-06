//! スライダー・スクロール・クランプ系の下書き群。

/// 範囲の設定（0066b580）: 下限・上限を書き、現在値が範囲外ならクランプ関数を呼ぶ。
pub fn set_value_bounds(
    has_value: bool,
    lower: i32,
    upper: i32,
    set_float: &mut dyn FnMut(i32, f32, i32),
    get_float: &mut dyn FnMut(i32) -> f32,
    clamp_to: &mut dyn FnMut(i32),
) {
    if has_value {
        set_float(0x1006, lower as f32, 1);
        set_float(0x1007, upper as f32, 1);
        if (get_float(0x1005) as i32) < lower {
            clamp_to(lower);
        }
        if (get_float(0x1005) as i32) > upper {
            clamp_to(upper);
        }
    }
}

/// 値のクランプ（0066b4c0）: 範囲内に収め、変化したら書き戻して真を返す。
pub fn clamp_value(
    has_tile: bool,
    value: i32,
    get_float: &mut dyn FnMut(i32) -> f32,
    set_float: &mut dyn FnMut(i32, f32, bool),
    child_flag_is_zero: &mut dyn FnMut() -> bool,
    child_set: &mut dyn FnMut(f32, bool),
) -> bool {
    if has_tile {
        let old = get_float(0x1005) as i32;
        let low = get_float(0x1006) as i32;
        let high = get_float(0x1007) as i32;
        let mut value = value;
        if value < low {
            value = low;
        }
        if value > high {
            value = high;
        }
        if old != value {
            let result = value as f32;
            set_float(0x1005, result, true);
            if child_flag_is_zero() {
                child_set(result, true);
            }
            return true;
        }
    }
    false
}

/// 正負フラグの走査（0066b140）: バケット内の項目を調べ、負・正の有無を書き出す。
/// 走査前にリセット呼び出しが1回ある。両方見つかれば早期に抜ける。
pub fn scan_sign_flags(
    bucket_values: &mut dyn FnMut() -> Option<i32>,
    reset: &mut dyn FnMut(),
    set_negative: &mut dyn FnMut(f32),
    set_positive: &mut dyn FnMut(f32),
) {
    let mut neg = false;
    let mut pos = false;
    reset();
    loop {
        if neg && pos {
            break;
        }
        match bucket_values() {
            None => break,
            Some(value) => match value {
                -1 => neg = true,
                1 => pos = true,
                _ => {}
            },
        }
    }
    set_negative(neg as i32 as f32);
    set_positive(pos as i32 as f32);
}

/// コールバック結果でタイルを更新（0066b600）: 真なら 2.0、偽なら 1.0 を書く。
pub fn update_callback_tiles(
    has_callback: bool,
    items: &[(bool, bool)],
    named_id: &mut dyn FnMut() -> u32,
    set_float: &mut dyn FnMut(u32, f32, bool),
) {
    if has_callback {
        for &(callback_result, has_tile) in items {
            if callback_result {
                if has_tile {
                    let id = named_id();
                    set_float(id, 2.0, true);
                }
            } else if has_tile {
                let id = named_id();
                set_float(id, 1.0, true);
            }
        }
    }
}

/// 件数差（0067cdf0 / 0067d150 と同形）: 項目数からタイル値を引く。
pub fn count_difference(item_count: u32, tile_value: f64) -> u32 {
    item_count.wrapping_sub(tile_value as u32)
}

/// スクロール段数計算 A（0067d030）。
#[allow(clippy::too_many_arguments)]
pub fn scroll_step_a(
    has_primary: bool,
    elapsed: f32,
    get_float: &mut dyn FnMut(i32) -> f32,
    item_count: &mut dyn FnMut() -> u32,
    round: &mut dyn FnMut(f32) -> f32,
    set_primary: &mut dyn FnMut(i32, f32, bool),
    scroll_delta_id: i32,
    has_secondary: bool,
    set_secondary: &mut dyn FnMut(i32, f32, bool),
    item_count_id: i32,
) {
    if !has_primary {
        return;
    }
    let remaining = get_float(0xfb0);
    let mut count: i32 = 1;
    if elapsed > 0.0 && remaining > 0.0 && remaining < elapsed {
        let progress = item_count() as f32 * (elapsed - remaining) / elapsed;
        let n = round(progress) as i32 + 1;
        count = if n > 2 { n } else { 2 };
        if count > 1 {
            set_primary(
                scroll_delta_id,
                (elapsed - remaining) / (count - 1) as f32,
                true,
            );
        }
    }
    if has_secondary {
        set_secondary(item_count_id, count as f32, true);
    }
}

/// スクロール段数計算 B（0067dd00）: 対象タイルが無ければ何もしない。
pub fn scroll_step_b(
    has_tile: bool,
    range: f32,
    get_float: &mut dyn FnMut(i32) -> f32,
    item_count: &mut dyn FnMut() -> i32,
    round: &mut dyn FnMut(f32) -> f32,
    set_tile: &mut dyn FnMut(i32, f32, i32),
    scroll_delta_id: i32,
    has_counter_tile: bool,
    set_counter: &mut dyn FnMut(i32, f32, i32),
    item_count_id: i32,
) {
    if !has_tile {
        return;
    }
    let delta = get_float(0xfb0);
    let mut n: i32 = 1;
    if range > 0.0 && delta > 0.0 && delta < range {
        let m = round(item_count() as f32 * (range - delta) / range) as i32 + 1;
        n = if m > 2 { m } else { 2 };
        if n > 1 {
            set_tile(scroll_delta_id, (range - delta) / (n - 1) as f32, 1);
        }
    }
    if has_counter_tile {
        set_counter(item_count_id, n as f32, 1);
    }
}

/// 選択移動（00661490）: コードから移動量を求め、有効な項目を探して返す。
/// 項目は (位置値, 有効フラグ) の列で与える。返り値は項目の添え字。
pub struct MoveObject {
    pub position: f64,
    pub enabled: bool,
}

#[allow(clippy::too_many_arguments)]
pub fn move_selection(
    code: i32,
    list_enabled: bool,
    count: u16,
    current: Option<usize>,
    scroll_amount: Option<(f64, f64)>,
    objects: &[MoveObject],
    object_at: &mut dyn FnMut(i32) -> Option<usize>,
    round: &mut dyn FnMut(f32) -> f32,
) -> Option<usize> {
    let mut found: Option<usize> = None;
    let mut v: i32 = 0;
    match code {
        2 => v = 1,
        1 => v = -1,
        15 => {
            if let Some((amount, divisor)) = scroll_amount {
                v = round((-amount / divisor) as f32) as i32;
            }
        }
        16 => {
            if let Some((amount, divisor)) = scroll_amount {
                v = round((amount / divisor) as f32) as i32;
            }
        }
        _ => {}
    }
    if list_enabled && v != 0 && count != 0 {
        let last = count as i32 - 1;
        let mut cur: i32 = if let Some(current) = current {
            let mut c = objects[current].position as i32 + v;
            if c < 0 {
                c = 0;
            } else if c > last {
                c = last;
            }
            c
        } else if v > 0 {
            0 & last
        } else {
            -1 & last
        };
        // 状態機械: top/scan/check/desc の goto 構造をそのまま写す。
        enum Phase {
            Top,
            Scan(usize),
            Check,
            Desc(i32),
            Wrap(i32),
            End,
        }
        let mut phase = Phase::Top;
        loop {
            match phase {
                Phase::Top => {
                    phase = Phase::Scan(0);
                }
                Phase::Scan(mut n) => {
                    if n < objects.len() {
                        if objects[n].position == cur as f64 {
                            found = Some(n);
                        }
                        n += 1;
                        if found.is_none() {
                            phase = Phase::Scan(n);
                        } else {
                            phase = Phase::Check;
                        }
                    } else if found.is_none() {
                        phase = Phase::End;
                    } else {
                        phase = Phase::Check;
                    }
                }
                Phase::Check => {
                    if let Some(f) = found {
                        if objects[f].enabled {
                            phase = Phase::End;
                            continue;
                        }
                    }
                    found = None;
                    if v > 0 {
                        cur += 1;
                        if cur > last {
                            phase = Phase::Desc(last - 1);
                            continue;
                        }
                    }
                    if v < 0 {
                        cur -= 1;
                        if cur >= 0 {
                            phase = Phase::Top;
                            continue;
                        }
                        phase = Phase::Wrap(1);
                        continue;
                    }
                    phase = Phase::Top;
                }
                Phase::Wrap(mut i) => {
                    if let Some(f) = found {
                        if objects[f].enabled {
                            phase = Phase::End;
                            continue;
                        }
                    }
                    if i > last {
                        phase = Phase::End;
                        continue;
                    }
                    found = object_at(i);
                    i += 1;
                    phase = Phase::Wrap(i);
                }
                Phase::Desc(mut i) => {
                    if let Some(f) = found {
                        if objects[f].enabled {
                            phase = Phase::End;
                            continue;
                        }
                    }
                    if i < 0 {
                        phase = Phase::End;
                        continue;
                    }
                    found = object_at(i);
                    i -= 1;
                    phase = Phase::Desc(i);
                }
                Phase::End => break,
            }
        }
    }
    if found != current {
        found
    } else {
        None
    }
}
