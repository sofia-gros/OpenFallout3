//! UI/メニュー系のゲート・リスト操作 (原典アドレスは証拠コメントに記載)。

/// 0x006199d0: 有効な状態と対象がある場合だけ対象の値バイトへ書く。
pub struct ByteTarget { pub value: u8 }
pub struct GateState { pub enabled: bool }
pub fn set_byte_006199d0(state: Option<&GateState>, target: Option<&mut ByteTarget>, value: u8) {
    if let (Some(s), Some(t)) = (state, target) { if s.enabled { t.value = value; } }
}

/// 0x00619e90: 有効な状態の結果を返し、それ以外は None を返す。
pub struct ResultState<T> { pub enabled: bool, pub result: Option<T> }
pub fn gated_result_00619e90<T: Copy>(state: Option<&ResultState<T>>) -> Option<T> {
    match state { Some(s) if s.enabled => s.result, _ => None }
}

/// 0x0061e200: エントリスタックの最上位を返す。
pub fn stack_top_0061e200<T: Copy>(entries: &[Option<T>; 10]) -> Option<T> {
    let mut index = 0usize;
    while index < 10 { if entries[index].is_none() { break; } index += 1; }
    if index >= 10 { return entries[9]; }
    if index == 0 { return None; }
    entries[index - 1]
}

/// 0x006191a0: 有効な場合だけメニュースタックの最上位を返し、それ以外は 0 を返す。
pub struct MenuStack { pub enabled: bool, pub stack: [i32; 10] }
pub fn menu_top_006191a0(state: Option<&MenuStack>) -> i32 {
    match state {
        Some(s) if s.enabled => {
            let entries: [Option<i32>; 10] = core::array::from_fn(|i| if s.stack[i] != 0 { Some(s.stack[i]) } else { None });
            stack_top_0061e200(&entries).unwrap_or(0)
        }
        _ => 0,
    }
}

/// 0x006192a0: ゲート状態による振り分けと入力フォールバック。
pub struct DispatchState { pub enabled: bool, pub flag: u8, pub recorded: Vec<(i32, i32)> }
pub fn dispatch_006192a0(state: Option<&mut DispatchState>, gate_blocked: bool, input_log: &mut Vec<(i32, i32)>, a: i32, b: i32) {
    // 原典は最後に状態ポインタを無条件に参照する。状態が無い場合は原典では未定義動作のため対象外 (MAPPING 参照)。
    let active = matches!(state.as_ref(), Some(s) if s.enabled) && !gate_blocked;
    if active {
        if let Some(s) = state { s.recorded.push((a, b)); s.flag = 0; }
    } else {
        input_log.push((0, 0x17)); input_log.push((1, 0x17));
        if let Some(s) = state { s.flag = 0; }
    }
}

/// 0x00619310: active かつ enabled の場合だけ真を返す。
pub struct ActiveState { pub active: bool, pub enabled: bool }
pub fn nested_gate_00619310(state: Option<&ActiveState>) -> bool {
    match state { Some(s) if s.active => s.enabled, _ => false }
}

/// 0x00619510: プロキシの仮想関数が真の場合だけ (引数, 0) で呼び出す。
pub fn proxy_gate_00619510(proxy_ok: Option<bool>, arg: i32, calls: &mut Vec<(i32, i32)>) {
    if let Some(true) = proxy_ok { calls.push((arg, 0)); }
}

/// 0x006190f0: フラグが立つ場合だけ呼び出す。
pub struct CtxFlag { pub flag_21c: bool, pub calls: u32 }
pub fn ctx_gate_006190f0(ctx: Option<&mut CtxFlag>) {
    if let Some(c) = ctx { if c.flag_21c { c.calls += 1; } }
}

/// 0x0061dde0: グローバルがありフラグ bit0 が 0 の場合だけ 1 を返す。
pub fn flags_gate_0061dde0(global_flags: Option<u8>) -> i32 {
    match global_flags { Some(f) if f & 1 == 0 => 1, _ => 0 }
}

/// 0x0061e4a0: 双方向リストからキーが一致するノードを取り除く。
#[derive(Clone, Debug, PartialEq)]
pub struct ListNode { pub key: usize, pub previous: Option<usize>, pub next: Option<usize> }
pub struct ListRoot { pub root: usize, pub nodes: Vec<Option<ListNode>>, pub freed: Vec<usize> }
pub fn remove_by_key_0061e4a0(list: &mut ListRoot, key: usize) {
    let mut current = list.nodes[list.root].as_ref().and_then(|r| r.next);
    while let Some(idx) = current {
        let node = list.nodes[idx].as_ref().unwrap().clone();
        if node.key == key {
            let next = node.next;
            if let Some(p) = node.previous { if let Some(prev) = list.nodes[p].as_mut() { prev.next = next; } }
            if let Some(n) = next { if let Some(nn) = list.nodes[n].as_mut() { nn.previous = node.previous; } }
            if node.next.is_none() {
                let root = list.root;
                if let Some(r) = list.nodes[root].as_mut() { r.previous = node.previous; }
            }
            list.nodes[idx] = None;
            list.freed.push(idx);
            return;
        }
        current = node.next;
    }
}
