//! m02: フラグ付け・併合・遷移記録・除去系の下書き群。
//! 配置先: crates/fo3_gamebryo_core/src/reatk_b1_420000/m02.rs
//!
//! ポインタは u32 の id で表し、0 が null。実体はアリーナ（Vec）の添字+1 が id。

use crate::reatk_b1_420000::chain::{chain_prepend, Chain};

/// m01 の反射参照エントリを再公開する。
pub use crate::reatk_b1_420000::m01::ReflectorEntry;

/// m02b の項目を再公開する（テスト用）。
pub use crate::reatk_b1_420000::m02b::*;

#[cfg(test)]
#[path = "m02_tests.rs"]
mod tests;

// ================= 0x00420d70 =================

/// 反射参照リストの比較（0x00420d70）。トレースは 0x00420ac0 と同一
/// （型変換シーム不可なら true、個数差で true、末尾空ノードで false、
/// キー引き不可かバイト差で true、全一致で false）。
pub fn reflector_refs_differ(
    own: &Chain,
    own_entries: &[ReflectorEntry],
    other: Option<(&Chain, &[ReflectorEntry])>,
) -> bool {
    crate::reatk_b1_420000::m01::reflected_refs_differ(own, own_entries, other)
}

// ================= 0x00421100 =================

/// フラグエントリ（キー +0x00、フラグ +0x04 の符号付きバイト。確保は 8 バイト）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FlagEntry {
    /// キー。
    pub key: i32,
    /// フラグ。
    pub flag: i8,
}

/// キーに -1 フラグを立てる（0x00421100）。
///
/// トレース: リストを先頭から（item が null のノードで打ち切り）走査し、
/// キーが一致したらそのフラグを -1 にして戻る。無ければリスト自体が
/// 無い場合は空ノードを作り、8 バイト確保したエントリにキーと -1 を
/// 設定して先頭へ挿入（挿入トレースは chain_prepend）する。
pub fn mark_flag_entry(list: &mut Option<Chain>, entries: &mut Vec<FlagEntry>, key: i32) {
    if let Some(chain) = list.as_ref() {
        let mut idx = 0usize;
        loop {
            if idx >= chain.items.len() {
                break;
            }
            let item = chain.items[idx];
            if item == 0 {
                break;
            }
            if entries[(item - 1) as usize].key == key {
                entries[(item - 1) as usize].flag = -1;
                return;
            }
            idx += 1;
        }
    }
    if list.is_none() {
        *list = Some(Chain::new());
    }
    entries.push(FlagEntry { key, flag: -1 });
    let id = entries.len() as u32;
    chain_prepend(list.as_mut().unwrap(), id);
}

// ================= 0x00421180 =================

/// フラグ要素（キー、フラグ）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FlagElem {
    /// キー（+0x00 側の要素側）。
    pub key: i32,
    /// フラグ。
    pub flag: u8,
}

/// リンクノード（+0x00 要素 id、+0x04 次ノード id）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LinkNode {
    /// 要素 id。
    pub elem: u32,
    /// 次ノード id。
    pub next: u32,
}

/// キーでフラグを設定する（0x00421180）。
///
/// トレース: 先頭ノードから鎖を辿る。要素が null のノードで打ち切り。
/// キーが一致したら要素のフラグを書いて戻る。無ければ新規要素を作り
/// （フラグ→キーの順に書く）、先頭ノードへ head-swap 挿入する。
/// 注: 先頭ノード自体が無い場合、原典は null のメソッド呼び出しで
/// 未定義動作となるため対象外（この下書きでは何もしない）。
pub fn set_flag_by_key(
    nodes: &mut Vec<LinkNode>,
    elems: &mut Vec<FlagElem>,
    head: u32,
    key: i32,
    flag: u8,
) {
    let mut node = head;
    while node != 0 {
        let ni = (node - 1) as usize;
        let e = nodes[ni].elem;
        if e == 0 {
            break;
        }
        if elems[(e - 1) as usize].key == key {
            elems[(e - 1) as usize].flag = flag;
            return;
        }
        node = nodes[ni].next;
    }
    if head == 0 {
        return;
    }
    let mut elem = FlagElem::default();
    elem.flag = flag;
    elem.key = key;
    elems.push(elem);
    let elem_id = elems.len() as u32;
    // 先頭ノードへの head-swap 挿入
    let h = (head - 1) as usize;
    if nodes[h].elem != 0 {
        let old = nodes[h];
        nodes.push(LinkNode { elem: old.elem, next: old.next });
        let new_node = nodes.len() as u32;
        nodes[h].next = new_node;
    }
    nodes[h].elem = elem_id;
}

// ================= 0x004211e0 =================

/// 併合対象アイテム（キー、状態バイト）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MarkItem {
    /// キー。
    pub key: i32,
    /// 状態。
    pub state: u8,
}

/// 併合用ノード（item は MarkItem の id、next は次ノード id）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MarkNode {
    /// アイテム id。
    pub item: u32,
    /// 次ノード id。
    pub next: u32,
}

/// 印付け済みアイテムの併合（0x004211e0）。
///
/// トレース: 自分のリストを走査（item が null で打ち切り、次へ進んでから
/// 処理）し、各 item の状態を 0xff にしてキーを見済み集合へ登録（シーム、
/// 値は常に true）する。相手があれば相手リストを同様に走査し、見済み
/// 引き（シーム）で「無い」か「値が false」の item だけを複写
/// （キーと状態 0xff のみ設定）して自分の先頭へ head-swap 挿入する。
pub fn merge_marked_items(
    nodes: &mut Vec<MarkNode>,
    items: &mut Vec<MarkItem>,
    own_head: u32,
    source_head: Option<u32>,
    seen_insert: &mut dyn FnMut(i32, bool),
    seen_lookup: &mut dyn FnMut(i32) -> Option<bool>,
) {
    let mut node = own_head;
    while node != 0 {
        let ni = (node - 1) as usize;
        let item = nodes[ni].item;
        if item == 0 {
            break;
        }
        node = nodes[ni].next;
        let ii = (item - 1) as usize;
        items[ii].state = 0xff;
        let key = items[ii].key;
        seen_insert(key, true);
    }
    if let Some(src_head) = source_head {
        let mut node = src_head;
        while node != 0 {
            let ni = (node - 1) as usize;
            let item = nodes[ni].item;
            if item == 0 {
                break;
            }
            node = nodes[ni].next;
            let src = items[(item - 1) as usize];
            match seen_lookup(src.key) {
                Some(true) => {}
                _ => {
                    items.push(MarkItem { key: src.key, state: 0xff });
                    let copy_id = items.len() as u32;
                    // 自分の先頭ノードへの head-swap 挿入
                    let h = (own_head - 1) as usize;
                    if nodes[h].item != 0 {
                        let old = nodes[h];
                        nodes.push(MarkNode { item: old.item, next: old.next });
                        let new_node = nodes.len() as u32;
                        nodes[h].next = new_node;
                    }
                    nodes[h].item = copy_id;
                }
            }
        }
    }
}

// ================= 0x00421500 =================

/// 遷移記録（旧 4 値＋新 4 値＋特殊フラグ）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TransitionRecord {
    /// 旧 a。
    pub a: i32,
    /// 旧 b。
    pub b: i32,
    /// 旧 c。
    pub c: i32,
    /// 旧 d。
    pub d: i32,
    /// 引数 e。
    pub e: i32,
    /// 引数 f。
    pub f: i32,
    /// 引数 g。
    pub g: i32,
    /// 引数 h。
    pub h: i32,
    /// next が 2 のとき真。
    pub special: bool,
}

/// 遷移所有者（種別と現在 4 値）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TransitionOwner {
    /// 現在の種別。
    pub kind: i32,
    /// 現在値 a。
    pub a: i32,
    /// 現在値 b。
    pub b: i32,
    /// 現在値 c。
    pub c: i32,
    /// 現在値 d。
    pub d: i32,
}

/// 種別遷移の記録（0x00421500）。
///
/// トレース: next が 0 なら何もせず false。next が現在の種別と異なり
/// 現在の種別が 0 でなければ、旧 4 値と引数 4 値で記録を作りリストへ
/// 追加（シーム）して true を返す用意をする。その後（記録の有無に
/// かかわらず）現在値を引数で置き換え、種別を next にする。
pub fn record_transition(
    owner: &mut TransitionOwner,
    next: i32,
    e: i32,
    f: i32,
    g: i32,
    h: i32,
    add_record: &mut dyn FnMut(TransitionRecord),
) -> bool {
    let mut saved = false;
    if next != 0 {
        if next != owner.kind && owner.kind != 0 {
            let record = TransitionRecord {
                a: owner.a,
                b: owner.b,
                c: owner.c,
                d: owner.d,
                e,
                f,
                g,
                h,
                special: 2 == next,
            };
            add_record(record);
            saved = true;
        }
        owner.a = e;
        owner.b = f;
        owner.c = g;
        owner.d = h;
        owner.kind = next;
    }
    saved
}

// ================= 0x00421810 =================

/// 切断部位の追加データ（0x00421810 のコンストラクタ）。
#[derive(Clone, Debug, Default)]
pub struct DismemberedExtra {
    /// 基底の型タグ（コンストラクタ引数 0x5f）。
    pub base_type: u8,
    /// +0x0C（short）。
    pub field_0c: i16,
    /// +0x10。
    pub field_10: i32,
    /// +0x14。
    pub field_14: i32,
    /// +0x18。
    pub field_18: i32,
    /// +0x1C（char）。
    pub field_1c: i8,
    /// +0x20 の配列のデータ id（0 = null）。
    pub array_data: Option<u32>,
    /// 配列の要素数。
    pub array_size: u32,
    /// 配列の容量。
    pub array_capacity: u32,
}

impl DismemberedExtra {
    /// コンストラクタのトレース: 基底を型 0x5f で初期化し、各フィールドへ
    /// 0, -1, 0, -1, 0 の順に書く。配列は空（data なし、size/capacity 0）。
    pub fn new() -> Self {
        DismemberedExtra {
            base_type: 0x5f,
            field_0c: 0,
            field_10: -1,
            field_14: 0,
            field_18: -1,
            field_1c: 0,
            array_data: None,
            array_size: 0,
            array_capacity: 0,
        }
    }
}

