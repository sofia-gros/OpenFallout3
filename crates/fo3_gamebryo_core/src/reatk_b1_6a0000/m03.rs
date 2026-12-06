//! 第一群その3: リスト走査系。
//! リスト取得・変換・通知は seam クロージャで受け取る。

/// 0x006a3920: 配列を走査し、変換できた要素を通知するたび index を 0 に戻して再走査する
/// （原典はループ増分で次回 index=1 から見る点まで再現）。
/// input が無い場合は原典では未定義動作のため、呼び出し側で除外する契約。
pub fn remove_matching(
    has_input: bool,
    fetch: impl Fn() -> Vec<i32>,
    cast: impl Fn(i32) -> Option<i32>,
    mut notify: impl FnMut(i32),
) {
    if !has_input {
        return;
    }
    let mut index: usize = 0;
    while index < fetch().len() {
        let item = fetch()[index];
        if let Some(target) = cast(item) {
            notify(target);
            index = 0;
        }
        index += 1;
    }
}

/// 0x006b6ed0 のリストノード（empty は sentinel 判定）。
#[derive(Clone, Copy, Debug)]
pub struct SumNode {
    pub empty: bool,
    pub entry: Option<(i32, f32)>,
}

/// 0x006b6ed0: キー取得とゲートを通過したら、キー一致エントリの値を合計する。sentinel で打ち切り。
pub fn sum_matching(has_input: bool, key: Option<i32>, gate_ok: bool, nodes: Vec<SumNode>) -> f32 {
    let mut result: f32 = 0.0;
    if has_input {
        if let Some(key) = key {
            if gate_ok {
                for node in &nodes {
                    if node.empty {
                        break;
                    }
                    if let Some((entry_key, value)) = node.entry {
                        if entry_key == key {
                            result += value;
                        }
                    }
                }
            }
        }
    }
    result
}

/// 0x006a7bb0 の他者要素。
#[derive(Clone, Copy, Debug)]
pub struct FilterItem {
    pub is_self: bool,
    pub state: i32,
    pub metric: f32,
}

/// 0x006a7bb0 のリストノード。
#[derive(Clone, Copy, Debug)]
pub struct FilterNode {
    pub item: Option<FilterItem>,
    pub last_empty: bool,
}

/// 0x006a7bb0: 自分以外で state==0 かつ metric <= 大域値*自身の値 の要素へ通知する。
/// context は child が無い場合だけ metric 取得に渡る（解決済み値で受領）。
pub fn filter_notify(
    nodes: Vec<FilterNode>,
    _child_missing: bool,
    _context: Option<i32>,
    value: f32,
    global_scale: f32,
    mut event: impl FnMut(&str),
) {
    for node in &nodes {
        if node.last_empty && node.item.is_none() {
            break;
        }
        if let Some(item) = node.item {
            if !item.is_self && item.state == 0 {
                let threshold = value;
                if item.metric <= global_scale * threshold {
                    event("notify");
                }
            }
        }
    }
}

/// 0x006a21c0 のリストノード。
#[derive(Clone, Copy, Debug)]
pub struct AttachNode {
    pub item: Option<i32>,
    pub last_empty: bool,
}

/// 0x006a21c0: sentinel まで各 item を attach し、最後に owner の actor を更新する。
pub fn attach_list(
    nodes: Vec<AttachNode>,
    has_owner: bool,
    has_actor: bool,
    mut event: impl FnMut(&str),
) {
    for node in &nodes {
        if node.last_empty && node.item.is_none() {
            break;
        }
        if let Some(item) = node.item {
            let label = format!("attach{item}");
            event(&label);
        }
    }
    if has_owner && has_actor {
        event("update");
    }
}

/// 0x006a1f00: version>=42 のとき各効果を復元・登録し、flags の bit10 があれば追加処理。
pub fn restore_effects(version: u8, effects: Vec<i32>, flags: u32, mut event: impl FnMut(&str)) {
    if version >= 42 {
        for effect in &effects {
            let label = format!("restore{effect}");
            event(&label);
            let label = format!("register{effect}");
            event(&label);
        }
    }
    if (flags >> 10) & 1 == 1 {
        event("extra");
    }
}

/// 0x006a25b0: 3フィールドを順に解放し、全ノードの item を更新する（sentinel 打ち切りなし）。
pub fn cleanup_fields(
    first: Option<i32>,
    second: Option<i32>,
    third: Option<i32>,
    nodes: Vec<Option<i32>>,
    _value: i32,
    mut event: impl FnMut(&str),
) -> (Option<i32>, Option<i32>, Option<i32>) {
    if first.is_some() {
        event("relA");
    }
    if second.is_some() {
        event("relB");
    }
    if third.is_some() {
        event("relC");
    }
    for node in &nodes {
        if let Some(item) = node {
            let label = format!("upd{item}");
            event(&label);
        }
    }
    (None, None, None)
}
