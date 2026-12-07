//! Havok メッシュの合成処理（バンドル B082）。
//!
//! 複数の部分オブジェクトへの呼び出しを 1 つの手順として並べる関数群。
//! 呼び出し順序は本文通りで、相手先の処理自体は名前つきシームで表す。

use crate::b082_mesh_containers::{clear_and_free_buffer, free_all_blocks, FreeLog, OwnedItemArray};

/// 2 つの所有配列の全要素解放を順に行う（合成デストラクタの本体）。
pub fn free_all_items_of_two<T: Copy>(
    first: &mut OwnedItemArray<T>,
    second: &mut OwnedItemArray<T>,
    item_size: usize,
    free_log: &mut FreeLog,
) {
    first.free_all_items(item_size, free_log);
    second.free_all_items(item_size, free_log);
}

/// ブロック列を全て解放し、ブロック数・先頭ノード・ノード数を 0 にする。
pub fn release_block_list(
    blocks: &mut Vec<usize>,
    block_size: usize,
    first_node: &mut Option<usize>,
    node_count: &mut u32,
    free_log: &mut FreeLog,
) {
    for _ in blocks.iter() {
        free_log.push(block_size);
    }
    blocks.clear();
    *first_node = None;
    *node_count = 0;
}

/// 生成オブジェクトの破棄: 第 1 部分の全要素解放→全ブロック解放、
/// 第 2 部分の全要素解放→全ブロック解放を順に行い、フラグ 1 で
/// 自分自身（サイズつき）を解放する。戻り値は自己解放したか。
#[allow(clippy::too_many_arguments)]
pub fn destroy_spawned_object<T: Copy>(
    first: &mut OwnedItemArray<T>,
    first_blocks: &mut Vec<usize>,
    second: &mut OwnedItemArray<T>,
    second_blocks: &mut Vec<usize>,
    item_size: usize,
    block_size: usize,
    release_first: &mut dyn FnMut(),
    release_second: &mut dyn FnMut(),
    flags: u8,
    self_size: usize,
    free_log: &mut FreeLog,
) -> bool {
    first.free_all_items(item_size, free_log);
    free_all_blocks(first_blocks, block_size, free_log, release_first);
    second.free_all_items(item_size, free_log);
    free_all_blocks(second_blocks, block_size, free_log, release_second);
    if flags & 1 != 0 {
        free_log.push(self_size);
        return true;
    }
    false
}

/// 状態初期化と 3 配列の解放をまとめたデストラクタ本体。
///
/// 順序: 状態初期化シーム → 要素 4 の配列解放 → 要素 16 の配列解放 →
/// 要素 16 の配列解放 → 部分オブジェクトのデストラクタシーム →
/// バッファ消去シーム → 第 1 部分の全要素解放＋全ブロック解放 →
/// 第 2 部分の全要素解放＋全ブロック解放。
#[allow(clippy::too_many_arguments)]
pub fn reset_state_and_free<T: Copy>(
    reset_state: &mut dyn FnMut(),
    arr_a: (&mut usize, &mut u32),
    arr_b: (&mut usize, &mut u32),
    arr_c: (&mut usize, &mut u32),
    sub_destructor: &mut dyn FnMut(),
    clear_buffers: &mut dyn FnMut(),
    first: &mut OwnedItemArray<T>,
    first_blocks: &mut Vec<usize>,
    second: &mut OwnedItemArray<T>,
    second_blocks: &mut Vec<usize>,
    item_size: usize,
    block_size: usize,
    release_first: &mut dyn FnMut(),
    release_second: &mut dyn FnMut(),
    free_log: &mut FreeLog,
) {
    reset_state();
    clear_and_free_buffer(arr_a.0, arr_a.1, 4, free_log);
    clear_and_free_buffer(arr_b.0, arr_b.1, 16, free_log);
    clear_and_free_buffer(arr_c.0, arr_c.1, 16, free_log);
    sub_destructor();
    clear_buffers();
    first.free_all_items(item_size, free_log);
    free_all_blocks(first_blocks, block_size, free_log, release_first);
    second.free_all_items(item_size, free_log);
    free_all_blocks(second_blocks, block_size, free_log, release_second);
}

/// エントリ処理シームを呼び、続けてブロック列の解放手順を行う合成呼び出し。
pub fn process_entries_and_release(
    process_entries: &mut dyn FnMut(),
    blocks: &mut Vec<usize>,
    block_size: usize,
    first_node: &mut Option<usize>,
    node_count: &mut u32,
    free_log: &mut FreeLog,
) {
    process_entries();
    release_block_list(blocks, block_size, first_node, node_count, free_log);
}

/// 構築シームで組を作り、処理シームへ（組、-1）を渡す 2 呼び出しの合成。
pub fn build_pair_and_process(
    fill_pair: &mut dyn FnMut(&mut [usize; 2]),
    process: &mut dyn FnMut(&[usize; 2], i32),
) {
    let mut pair = [0usize; 2];
    fill_pair(&mut pair);
    process(&pair, -1);
}

/// メッシュ根オブジェクトの削除デストラクタ。
///
/// 順序: 再構築シーム（引数 1）→ 部分デストラクタシーム →
/// エントリ配列の解放（要素 8）→ 第 2 部分のブロック解放シーム →
/// 第 2 部分のブロック全解放シーム → エントリ処理シーム →
/// 要素消去シーム → フラグ 1 で自分自身（サイズつき）を解放。
#[allow(clippy::too_many_arguments)]
pub fn mesh_root_destructor(
    rebuild: &mut dyn FnMut(i32),
    sub_destructor: &mut dyn FnMut(),
    entry_len: &mut usize,
    entry_cap_bits: &mut u32,
    release_list: &mut dyn FnMut(),
    free_blocks: &mut dyn FnMut(),
    process_entries: &mut dyn FnMut(),
    clear_items: &mut dyn FnMut(),
    flags: u8,
    self_size: usize,
    free_log: &mut FreeLog,
) -> bool {
    rebuild(1);
    sub_destructor();
    clear_and_free_buffer(entry_len, entry_cap_bits, 8, free_log);
    release_list();
    free_blocks();
    process_entries();
    clear_items();
    if flags & 1 != 0 {
        free_log.push(self_size);
        return true;
    }
    false
}

/// ブロック方式のノード置き場（先頭ブロックの空きで確保先が決まる）。
pub struct BlockList<T: Copy> {
    /// ノード列（値・前・次）。
    pub nodes: Vec<(T, Option<usize>, Option<usize>)>,
    /// 本体リストの先頭。
    pub head: Option<usize>,
    /// ノード数。
    pub node_count: u32,
    /// ブロック数。
    pub block_count: u32,
    /// 先頭ブロックの最初の空きノード（なければ None）。
    pub first_block_first_free: Option<usize>,
}

/// ブロック方式でノードを 1 つ確保し、本体リストの先頭へ挿入する。
/// ブロック数が 0 か先頭ブロックに空きがなければ、まずブロック追加
/// シームを呼ぶ。戻り値は挿入したノードの添字。
pub fn push_front_block_list<T: Copy>(
    list: &mut BlockList<T>,
    value: T,
    add_block: &mut dyn FnMut(&mut BlockList<T>),
    allocate: &mut dyn FnMut(&mut BlockList<T>) -> usize,
) -> usize {
    if list.block_count == 0 || list.first_block_first_free.is_none() {
        add_block(list);
    }
    let node_idx = allocate(list);
    list.nodes[node_idx].0 = value;
    list.nodes[node_idx].1 = None;
    list.nodes[node_idx].2 = list.head;
    if let Some(h) = list.head {
        list.nodes[h].1 = Some(node_idx);
    }
    list.node_count += 1;
    list.head = Some(node_idx);
    node_idx
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::b082_mesh_containers::PodArray;

    fn owned_pair() -> (OwnedItemArray<i32>, Vec<usize>, OwnedItemArray<i32>, Vec<usize>) {
        let mut a = OwnedItemArray { array: PodArray::new(), counter_a: 5, counter_b: 6 };
        a.array.data = vec![1, 2];
        let mut b = OwnedItemArray { array: PodArray::new(), counter_a: 7, counter_b: 8 };
        b.array.data = vec![3];
        (a, vec![10, 20], b, vec![30])
    }

    #[test]
    fn destroy_spawned_order() {
        let (mut a, mut ab, mut b, mut bb) = owned_pair();
        let mut log = Vec::new();
        let rel = std::cell::RefCell::new(Vec::new());
        let freed = destroy_spawned_object(
            &mut a, &mut ab, &mut b, &mut bb, 0x10, 0x20,
            &mut || rel.borrow_mut().push(1), &mut || rel.borrow_mut().push(2), 1, 0x99, &mut log,
        );
        assert!(freed);
        // 要素解放 (a:2件, b:1件) とブロック解放が a→b の順に並ぶ
        assert_eq!(log, vec![0x10, 0x10, 0x20, 0x20, 0x10, 0x20, 0x99]);
        assert_eq!(*rel.borrow(), vec![1, 2]);
        assert_eq!(a.counter_a, 0);
    }

    #[test]
    fn pair_and_block_list() {
        let mut seen = Vec::new();
        build_pair_and_process(&mut |p| { p[0] = 11; p[1] = 22; }, &mut |p, arg| seen.push((p[0], p[1], arg)));
        assert_eq!(seen, vec![(11, 22, -1)]);
        let mut list = BlockList { nodes: vec![(0, None, None), (0, None, None)], head: None, node_count: 0, block_count: 0, first_block_first_free: None };
        let mut next_free = 0usize;
        let idx = push_front_block_list(
            &mut list, 42,
            &mut |l: &mut BlockList<i32>| { l.block_count = 1; l.first_block_first_free = Some(0); },
            &mut |_| { let i = next_free; next_free += 1; i },
        );
        assert_eq!(idx, 0);
        assert_eq!(list.head, Some(0));
        assert_eq!(list.node_count, 1);
        assert_eq!(list.nodes[0].0, 42);
    }

}
