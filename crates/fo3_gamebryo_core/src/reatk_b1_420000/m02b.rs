//! m02b: セーブ時除去とキー除去の下書き。
//! 配置先: crates/fo3_gamebryo_core/src/reatk_b1_420000/m02b.rs

use crate::reatk_b1_420000::m01::{save_list_remove, SaveNode};

// ================= 0x00421bb0 =================

/// フラグ付きセーブアイテム。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FlaggedSaveItem {
    /// フォームへの参照 id。
    pub form: u32,
    /// +0x04 のフラグ群。
    pub flags04: u32,
}

/// セーブ時の条件付き追加保存と未解決要素の除去（0x00421bb0）。
///
/// トレース: 先頭から IsEmpty でない間走査。各 item の id を再割当
/// （シーム）し、解決＋型変換（シーム）して検査（シーム）を通れば、
/// フラグ bit0 で追加保存 A（シーム）、bit1 で追加保存 B（シーム）を
/// 呼び（どちらも引数フラグは true）、フォームを差し替えて残す。
/// 通らなければ前ノードから外すか先頭を詰めて item を解放（シーム）。
#[allow(clippy::too_many_arguments)]
pub fn purge_with_extra_saves(
    nodes: &mut Vec<SaveNode>,
    items: &mut Vec<FlaggedSaveItem>,
    head: u32,
    arg_token: u32,
    arg_context: &mut dyn FnMut(i32) -> i32,
    remap_id: &mut dyn FnMut(&mut u32, i32),
    resolve_ref: &mut dyn FnMut(u32) -> u32,
    check_ref: &mut dyn FnMut(u32) -> bool,
    extra_save_a: &mut dyn FnMut(u32, u32, bool),
    extra_save_b: &mut dyn FnMut(u32, u32, bool),
    free_node: &mut dyn FnMut(u32),
    free_item: &mut dyn FnMut(u32),
) {
    let mut prev: u32 = 0;
    let mut cur: u32 = head;
    loop {
        if cur == 0 {
            break;
        }
        let ci = (cur - 1) as usize;
        if nodes[ci].next == 0 && nodes[ci].item == 0 {
            break;
        }
        let item = nodes[ci].item;
        let mut remove = true;
        let mut id = items[(item - 1) as usize].form;
        let ctx = arg_context(-1);
        remap_id(&mut id, ctx);
        let refr = resolve_ref(id);
        if refr != 0 && check_ref(refr) {
            let flags = items[(item - 1) as usize].flags04;
            if flags & 1 != 0 {
                extra_save_a(refr, arg_token, true);
            }
            if flags & 2 != 0 {
                extra_save_b(refr, arg_token, true);
            }
            items[(item - 1) as usize].form = refr;
            remove = false;
        }
        if remove {
            if prev != 0 {
                save_list_remove(nodes, prev, item, free_node);
                cur = nodes[(prev - 1) as usize].next;
            } else {
                crate::reatk_b1_420000::m01::save_list_remove_head(nodes, cur, free_node);
                // 先頭を詰めた場合、cur は同じノードを指したまま再走査する
            }
            free_item(item);
        } else {
            prev = cur;
            cur = nodes[ci].next;
        }
    }
}

// ================= 0x00421d90 =================

/// キー付きアイテム。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct KeyedItem {
    /// キー。
    pub key: i32,
}

/// キーで要素を除去する（0x00421d90）。
///
/// トレース: 先頭から IsEmpty でない間走査し、キーが一致したら、前
/// ノードがあれば前ノードから値を外し、無ければ自己除去（シーム）を
/// 呼び、item を解放（シーム）して戻る。前ノードを辿りながら進む。
pub fn remove_by_key(
    nodes: &mut Vec<SaveNode>,
    items: &[KeyedItem],
    head: u32,
    key: i32,
    remove_self: &mut dyn FnMut(&mut Vec<SaveNode>, u32),
    free_item: &mut dyn FnMut(u32),
) {
    let mut node = head;
    let mut prev: u32 = 0;
    loop {
        if node == 0 {
            break;
        }
        let ni = (node - 1) as usize;
        if nodes[ni].next == 0 && nodes[ni].item == 0 {
            break;
        }
        let item = nodes[ni].item;
        if items[(item - 1) as usize].key == key {
            if prev != 0 {
                save_list_remove(nodes, prev, item, &mut |_| {});
            } else {
                remove_self(nodes, node);
            }
            free_item(item);
            return;
        }
        prev = node;
        node = nodes[ni].next;
    }
}
