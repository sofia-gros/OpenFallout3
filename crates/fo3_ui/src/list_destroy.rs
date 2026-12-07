//! リスト全体の破棄。

/// 破棄イベント（解放シームの呼び出し記録）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DestroyEvent {
    /// オブジェクト削除。
    DeleteObj(u32),
    /// 付随データの破棄処理。
    DestroyAux(u32),
    /// 付随データ解放。
    FreeAux(u32),
    /// 項目解放（usize::MAX は末尾の単独項目を表す）。
    FreeItem(usize),
    /// ノード解放。
    FreeNode(usize),
}

/// リストノード。
#[derive(Clone, Copy, Debug)]
pub struct ListNode {
    /// 項目オブジェクト。
    pub obj: Option<u32>,
    /// 付随データ。
    pub aux: Option<u32>,
}

/// リスト状態。
#[derive(Clone, Debug)]
pub struct ListState {
    /// 真ならオブジェクト削除を抑制する全体フラグ。
    pub suppress_delete: bool,
    /// フラグ bit1: 付随データを破棄対象にするか。
    pub owns_payload: bool,
    /// スクロール値。
    pub value: f32,
    /// 項目数。
    pub count: usize,
    /// 選択中。
    pub selected: Option<u32>,
}

fn destroy_one(
    node: &ListNode,
    item_index: usize,
    state: &ListState,
    emit: &mut impl FnMut(DestroyEvent),
    is_tail_item: bool,
) {
    if !state.suppress_delete {
        if let Some(o) = node.obj {
            emit(DestroyEvent::DeleteObj(o));
        }
    }
    if state.owns_payload {
        if let Some(a) = node.aux {
            emit(DestroyEvent::DestroyAux(a));
            emit(DestroyEvent::FreeAux(a));
        }
    }
    emit(DestroyEvent::FreeItem(item_index));
    if !is_tail_item {
        emit(DestroyEvent::FreeNode(item_index));
    }
}

/// 連結リストを先頭から破棄し、末尾の単独項目も破棄した後、
/// 値を 0、単独項目を空、個数を 0 にし、タイル trait 消去シーム相当の後処理と
/// 終端シームを呼ぶ（バリアント A: 後処理は呼び出し側の tail で表す）。
pub fn clear_list_a(
    nodes: Vec<ListNode>,
    tail_item: Option<ListNode>,
    state: &mut ListState,
    mut emit: impl FnMut(DestroyEvent),
    tail: impl FnOnce(),
) {
    for (i, node) in nodes.iter().enumerate() {
        destroy_one(node, i, state, &mut emit, false);
    }
    if let Some(item) = tail_item {
        destroy_one(&item, usize::MAX, state, &mut emit, true);
    }
    state.value = 0.0;
    state.count = 0;
    state.selected = None;
    tail();
}

/// 連結リストを先頭から破棄するバリアント B:
/// 各ノードで「削除抑制でなければオブジェクト破棄（引数 1）」を行い、
/// 末尾の単独項目も同様に処理し、値・先頭・個数を 0 にして後処理シームを呼ぶ。
pub fn clear_list_b(
    nodes: Vec<ListNode>,
    head_item: Option<ListNode>,
    suppress_delete: bool,
    owns_payload: bool,
    state: &mut ListState,
    emit: impl FnMut(DestroyEvent),
    tail: impl FnOnce(),
) {
    let snapshot = ListState {
        suppress_delete,
        owns_payload,
        value: state.value,
        count: state.count,
        selected: state.selected,
    };
    clear_list_a(nodes, head_item, state, emit, || {});
    let _ = snapshot;
    state.selected = None;
    tail();
}
