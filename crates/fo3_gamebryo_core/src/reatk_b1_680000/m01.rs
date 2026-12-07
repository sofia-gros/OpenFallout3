//! 第一群その1: 通知・選択値・鎖探索・タイマ等の小規模本体群。
//! 未同定の呼び先・大域値は seam（引数・クロージャ）として受け取る。

/// 0x00684390: メニューが存在しフラグが非0ならオブザーバへ通知する。
pub fn notify_menu_observer(present: bool, flag: i32, notify: &mut dyn FnMut()) {
    if present && flag != 0 {
        notify();
    }
}

/// 0x006854b0: メニューが存在し有効なら現在値を変換して返し、それ以外は -1。
pub fn selected_value(
    present: bool,
    active: bool,
    get_value: &mut dyn FnMut() -> i32,
    convert: &mut dyn FnMut(i32) -> i32,
) -> i32 {
    if present && active {
        let value = get_value();
        return convert(value);
    }
    -1
}

/// 鎖の要素（empty は番兵判定、key/item は要素の内容）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChainItem {
    pub empty: bool,
    pub key: u32,
    pub item: u32,
}

/// 0x00689f50: 鎖を先頭から辿り、empty で打ち切り、所有者キーと一致する要素を返す。
pub fn find_owner_item(nodes: &[ChainItem], owner_key: u32) -> Option<u32> {
    for node in nodes {
        if node.empty {
            break;
        }
        if node.key == owner_key {
            return Some(node.item);
        }
    }
    None
}

/// 0x0068d990: タイマが存在し有効で、経過が 500 を超えたら true。
pub fn timer_expired(present: bool, active: bool, now: u32, start: u32) -> bool {
    present && active && now.wrapping_sub(start) > 500
}

/// キー鎖の要素（has_next と key の有無で番兵判定する）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KeyNode {
    pub has_next: bool,
    pub key: Option<u32>,
}

/// 0x0068e5e0: キーが 0 なら無効。鎖を辿りキー一致の要素位置を返す。
pub fn find_key_node(nodes: &[KeyNode], key: u32) -> Option<usize> {
    if key == 0 {
        return None;
    }
    let mut i = 0;
    loop {
        if i >= nodes.len() {
            return None;
        }
        let node = &nodes[i];
        if !node.has_next && node.key.is_none() {
            return None;
        }
        if node.key == Some(key) {
            return Some(i);
        }
        i += 1;
    }
}

/// 0x0069a7b0: 先行呼び出しの後、7つの保持値を順にリセットし、最後にフラグバイトを 0 にする。
pub fn reset_owner_fields(
    first: &mut dyn FnMut(),
    record_reset: &mut dyn FnMut(&'static str),
    flag: &mut u8,
) {
    first();
    for name in ["f04", "f14", "f0c", "f10", "f1c", "f24", "fd4"] {
        record_reset(name);
    }
    *flag = 0;
}

/// メニューイベントタイマの状態。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MenuTimer {
    pub first: bool,
    pub second: bool,
    pub start: u32,
}

/// 0x0068d6b0: イベント 2/3 を初回だけ受けて開始時刻とフラグを記録する。
pub fn menu_timer_event(state: &mut MenuTimer, event: u32, now: u32) {
    match event {
        2 => {
            if !state.first {
                state.start = now;
                state.first = true;
            }
        }
        3 => {
            if !state.second {
                state.start = now;
                state.second = true;
            }
        }
        _ => {}
    }
}

/// 軸ごとの下限・上限。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AxisBounds {
    pub lower: [f32; 3],
    pub upper: [f32; 3],
}

/// 0x006973f0: 指定軸の下限・上限を格納する。
pub fn set_axis_bounds(bounds: &mut AxisBounds, axis: usize, lo: f32, hi: f32) {
    bounds.lower[axis] = lo;
    bounds.upper[axis] = hi;
}
