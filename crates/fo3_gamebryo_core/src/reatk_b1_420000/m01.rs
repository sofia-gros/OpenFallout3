//! m01: 追加データ（extra data）系リスト操作の下書き群。
//! 配置先: crates/fo3_gamebryo_core/src/reatk_b1_420000/m01.rs
//!
//! ポインタは u32 の id で表し、0 が null。実体はアリーナ（Vec）の添字+1 が id。
//! 未同定の外部呼び出し・大域はシーム（クロージャ引数／Option 引数）にし、値は発明しない。

use crate::reatk_b1_420000::chain::{chain_add_head, chain_find_by_key, chain_prepend, Chain};

/// m01b の項目を m01 の名前空間からも見せる（テスト用）。
pub use crate::reatk_b1_420000::m01b::*;

#[cfg(test)]
#[path = "m01_tests.rs"]
mod tests;

// ================= 0x004204c0 =================

/// 活性化参照データ（+0x00 参照 id、+0x08 遅延秒）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ActivateData {
    /// 参照先オブジェクトの id。
    pub refr: u32,
    /// 遅延。
    pub delay: f32,
}

/// 親参照リストとフラグを持つ追加データ。
#[derive(Clone, Debug, Default)]
pub struct ActivateExtra {
    /// 親参照データ id のリスト。
    pub refs: Chain,
    /// フラグ（相手から複写される）。
    pub flags: u8,
}

/// 親参照リストの複写（0x004204c0）。
///
/// トレース: 型変換シームで相手を得て、 null なら何もしない。自分のリストを
/// クリア（シーム）してから相手リストを先頭から走査し、各データを複写して
/// AddHead で自分のリストへ積む（結果は逆順になる）。最後にフラグを複写する。
/// 走査は「データを読む→次へ進む→複写して積む」の順序を守る。
pub fn copy_parent_refs(
    own: &mut ActivateExtra,
    other: Option<&ActivateExtra>,
    arena: &mut Vec<ActivateData>,
    clear_list: &mut dyn FnMut(&mut Chain),
) {
    let other = match other {
        Some(o) => o,
        None => return,
    };
    clear_list(&mut own.refs);
    let mut idx = 0usize;
    loop {
        if idx >= other.refs.items.len() {
            break;
        }
        if other.refs.is_terminal_empty(idx) {
            break;
        }
        let data_id = other.refs.items[idx];
        idx += 1;
        let data = arena[(data_id - 1) as usize];
        arena.push(data);
        let copy_id = arena.len() as u32;
        chain_add_head(&mut own.refs, copy_id);
    }
    own.flags = other.flags;
}

// ================= 0x00420590 =================

/// セーブ対象リストのノード（item は SaveItem の id、next は次ノードの id）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SaveNode {
    /// アイテム id（0 = null）。
    pub item: u32,
    /// 次ノード id（0 = 終端）。
    pub next: u32,
}

/// セーブ対象アイテム。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SaveItem {
    /// フォームへの参照 id。
    pub form: u32,
}

/// id からアリーナ添字を引く。
fn arena_index(id: u32) -> usize {
    (id - 1) as usize
}

/// 値を探して外す（0x00421610 のトレース、0x00420590 のチャンク内定義）。
///
/// `start` ノードから走査する。値が null なら何もしない。先頭ノード自身が
/// 一致したら次ノードの内容を引き継ぎ次ノードを解放、そうでなければ一致
/// ノードを鎖から外して解放する。解放したノード id を `free_node` に渡す。
pub(crate) fn save_list_remove(nodes: &mut Vec<SaveNode>, start: u32, value: u32, free_node: &mut dyn FnMut(u32)) {
    if value == 0 {
        return;
    }
    let s = arena_index(start);
    let first = nodes[s].next;
    if first == 0 && nodes[s].item == 0 {
        return;
    }
    let mut cur = start;
    let mut prev = start;
    loop {
        let ci = arena_index(cur);
        if nodes[ci].item == value {
            break;
        }
        prev = cur;
        cur = nodes[ci].next;
        if cur == 0 {
            return;
        }
    }
    if cur == start {
        if first != 0 {
            let fi = arena_index(first);
            nodes[s].next = nodes[fi].next;
            nodes[s].item = nodes[fi].item;
            nodes[fi].next = 0;
            free_node(first);
        } else {
            nodes[s].item = 0;
        }
    } else {
        let pi = arena_index(prev);
        let ci = arena_index(cur);
        nodes[pi].next = nodes[ci].next;
        nodes[ci].next = 0;
        free_node(cur);
    }
}

/// 先頭ノードの内容を次ノードで置き換える（RemoveHead のトレース）。
pub(crate) fn save_list_remove_head(nodes: &mut Vec<SaveNode>, head: u32, free_node: &mut dyn FnMut(u32)) {
    let h = arena_index(head);
    let n = nodes[h].next;
    if n != 0 {
        let ni = arena_index(n);
        nodes[h].next = nodes[ni].next;
        nodes[h].item = nodes[ni].item;
        nodes[ni].next = 0;
        free_node(n);
    } else {
        nodes[h].item = 0;
    }
}

/// セーブ時の ID 再割当と未解決要素の除去（0x00420590）。
///
/// トレース: 先頭ノードから do-while で走査。末尾空ノードで打ち切り。
/// 各 item のフォーム id を文脈シーム付きで再割当（シーム）し、解決（シーム）
/// できなければ、前ノードがある場合は前ノードから値を外し、なければ先頭を
/// 詰め、item を解放（シーム）する。解決できればフォームを解決先に差し替える。
#[allow(clippy::too_many_arguments)]
pub fn purge_unresolved_on_save(
    nodes: &mut Vec<SaveNode>,
    items: &mut Vec<SaveItem>,
    head: u32,
    arg_context: &mut dyn FnMut(i32) -> i32,
    remap_id: &mut dyn FnMut(&mut u32, i32),
    resolve: &mut dyn FnMut(u32) -> u32,
    free_node: &mut dyn FnMut(u32),
    free_item: &mut dyn FnMut(u32),
) {
    let mut prev: u32 = 0;
    let mut cur: u32 = head;
    loop {
        let ci = arena_index(cur);
        if nodes[ci].next == 0 && nodes[ci].item == 0 {
            break;
        }
        let item = nodes[ci].item;
        let key = item;
        let mut id = items[arena_index(item)].form;
        let ctx = arg_context(-1);
        remap_id(&mut id, ctx);
        let resolved = resolve(id);
        if resolved == 0 {
            if prev != 0 {
                save_list_remove(nodes, prev, key, free_node);
                cur = nodes[arena_index(prev)].next;
            } else {
                save_list_remove_head(nodes, cur, free_node);
            }
            free_item(item);
        } else {
            items[arena_index(item)].form = resolved;
            prev = cur;
            cur = nodes[ci].next;
        }
        if cur == 0 {
            break;
        }
    }
}

// ================= 0x00420690 =================

/// 検査を通った参照だけを残すリスト再構築（0x00420690）。
///
/// トレース: 元リストを走査し、id を再割当（シーム）→参照解決＋型変換
/// （シーム）→検査（シーム）を通ったものだけ追加保存処理（シーム、引数
/// フラグは常に true）を呼んで一時リストへ Prepend する。元リストを消去し、
/// 一時リストの走査順に本リストへ Prepend して戻し（順序は元どおり）、
/// 一時リストを消去する。消去は共有リスト消去シームに委ねる。
pub fn rebuild_checked_refs(
    list: &mut Chain,
    arg_token: u32,
    remap_id: &mut dyn FnMut(&mut u32, u32),
    resolve_ref: &mut dyn FnMut(u32) -> u32,
    check_ref: &mut dyn FnMut(u32) -> bool,
    extra_save: &mut dyn FnMut(u32, u32, bool),
) {
    let mut tmp = Chain::new();
    let mut idx = 0usize;
    loop {
        if idx >= list.items.len() {
            break;
        }
        if !(idx + 1 < list.items.len() || list.items[idx] != 0) {
            break;
        }
        let mut id = list.items[idx];
        remap_id(&mut id, arg_token);
        let refr = resolve_ref(id);
        if refr != 0 && check_ref(refr) {
            extra_save(refr, arg_token, true);
            chain_prepend(&mut tmp, refr);
        }
        idx += 1;
    }
    // 元リスト消去（共有消去トレース: 全ノードを捨て空リストに戻す）
    *list = Chain::new();
    let mut j = 0usize;
    loop {
        if j >= tmp.items.len() {
            break;
        }
        let item = tmp.items[j];
        if item == 0 {
            break;
        }
        chain_prepend(list, item);
        j += 1;
    }
    // 一時リスト消去
    tmp = Chain::new();
    let _ = tmp;
}

// ================= 0x00420820 =================

/// デカール参照エントリ（キー＋6 ワード、計 0x1C バイト）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DecalEntry {
    /// キー（+0x00）。
    pub key: i32,
    /// +0x04..+0x1C の 6 ワード。
    pub words: [i32; 6],
}

/// デカール参照リストの比較（0x00420820）。戻り値は「異なるか」。
///
/// トレース: 型変換（シーム）できなければ true。個数が違えば true。
/// 相手リストを走査し、末尾空ノードに当たれば false。各 item のキーで
/// 自分のリストを引いて、引けなければ true、バイト比較で違えば true。
/// 最後まで一致すれば false。
pub fn decal_refs_differ(
    own: &Chain,
    own_entries: &[DecalEntry],
    other: Option<(&Chain, &[DecalEntry])>,
) -> bool {
    let (other_chain, other_entries) = match other {
        Some(v) => v,
        None => return true,
    };
    if own.count_non_null() != other_chain.count_non_null() {
        return true;
    }
    let mut idx = 0usize;
    loop {
        if idx >= other_chain.items.len() {
            break;
        }
        if other_chain.is_terminal_empty(idx) {
            return false;
        }
        let item_id = other_chain.items[idx];
        idx += 1;
        let item = &other_entries[(item_id - 1) as usize];
        let found = chain_find_by_key(own, |id| own_entries[(id - 1) as usize].key, item.key);
        match found {
            None => return true,
            Some(found_id) => {
                if own_entries[(found_id - 1) as usize] != *item {
                    return true;
                }
            }
        }
    }
    false
}

// ================= 0x00420ac0 =================

/// 反射参照エントリ（キー＋値、計 8 バイト）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ReflectorEntry {
    /// キー（+0x00）。
    pub key: i32,
    /// 値（+0x04）。
    pub value: i32,
}

/// 反射参照リストの比較（0x00420ac0）。トレースは 0x00420820 と同型
/// （相手は反射参照型への変換シーム、比較は 8 バイト）。
pub fn reflected_refs_differ(
    own: &Chain,
    own_entries: &[ReflectorEntry],
    other: Option<(&Chain, &[ReflectorEntry])>,
) -> bool {
    let (other_chain, other_entries) = match other {
        Some(v) => v,
        None => return true,
    };
    if own.count_non_null() != other_chain.count_non_null() {
        return true;
    }
    let mut idx = 0usize;
    loop {
        if idx >= other_chain.items.len() {
            break;
        }
        if other_chain.is_terminal_empty(idx) {
            return false;
        }
        let item_id = other_chain.items[idx];
        idx += 1;
        let item = &other_entries[(item_id - 1) as usize];
        let found = chain_find_by_key(own, |id| own_entries[(id - 1) as usize].key, item.key);
        match found {
            None => return true,
            Some(found_id) => {
                if own_entries[(found_id - 1) as usize] != *item {
                    return true;
                }
            }
        }
    }
    false
}

