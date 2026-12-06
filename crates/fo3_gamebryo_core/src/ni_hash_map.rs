//! ハッシュ表・名前表・スロット表の走査と削除のモデル。
//!
//! 全バケット消去 (1001 バケット): 各バケットの連結をたどり、
//! ノードの第 2 ワード経由で参照先の次ポインタを切り、ノードを
//! 解放シームへ渡す。最後に末尾ワードを 0 にする。ここでは連結の
//! 形だけをモデル化し、解放は件数で観測する。
//!
//! 反復子 GetNext: 現在ノードがあればその値を返して次へ進み、
//! バケットが尽きたら後続バケット (713 まで) の先頭へ移る。
//! 戻り値は「現在ノードが存在するか」。
//!
//! 名前表のノード削除: ノードの参照オブジェクト名からバケットを
//! 計算 (接頭辞長シーム + ハッシュ) し、連結から外して件数を減らす。
//!
//! ハッシュでシェーダを探す: バケット連結を走査し、
//! (ノードの加算値 + オブジェクトのハッシュ値) を述語シームへ渡す。
//! 一致したら出力スロットの旧オブジェクトを付け替え手順
//! (旧があれば参照減算し 0 で解放、新オブジェクトを参照加算)
//! で差し替え、見つけたとして打ち切る。
//!
//! キーで取得: 連結を走査しキーが一致したエントリのオブジェクトへ
//! 同じ付け替え手順を適用する。
//!
//! 全スロット消去 (713 スロット): 各スロットの連結をたどり、
//! オブジェクトがあれば参照減算し 0 で解放呼び出し、ノードを
//! 解放シームへ渡す。最後に末尾ワードを 0 にする。
//!
//! オブジェクトからノードを探す: 名前ハッシュでバケット番号を
//! 求め、7 テーブルそれぞれのそのバケットへ検索シームを適用し、
//! 最初に見つかったものを返す。

use crate::ni_ref_map::RefCounted;

/// 連結ノード (値ワード列を持つ)。
#[derive(Debug)]
pub struct ChainNode {
    /// ワード列 (要素 1 が次リンクの代わりに使われる原典形状の名残で、
    /// ここでは next が連結を担う)。
    pub words: [i32; 2],
    /// 保持オブジェクト番号 (0 はなし)。
    pub object: u32,
    /// 次ノード。
    pub next: Option<Box<ChainNode>>,
}

/// 全バケット消去。解放したノード数を返す。
pub fn clear_all_buckets(buckets: &mut Vec<Option<Box<ChainNode>>>, tail_word: &mut i32) -> u32 {
    let mut freed = 0u32;
    for slot in buckets.iter_mut() {
        let mut current = slot.take();
        while let Some(mut node) = current {
            current = node.next.take();
            freed += 1;
        }
        *slot = None;
    }
    *tail_word = 0;
    freed
}

/// 反復子の現在項目。
#[derive(Debug)]
pub struct IterItem {
    /// 値。
    pub value: u32,
    /// 次項目。
    pub next: Option<Box<IterItem>>,
}

/// 713 バケット表の反復子。
#[derive(Debug)]
pub struct MapIterator {
    /// 現在項目。
    pub item: Option<Box<IterItem>>,
    /// 現在バケット番号。
    pub bucket: usize,
}

/// 反復子の本体。バケット移行時の先頭取得はシームで受ける。
pub fn map_get_next_owned(
    iter: &mut MapIterator,
    out: &mut Option<u32>,
    bucket_head: &mut dyn FnMut(usize) -> Option<Box<IterItem>>,
) -> bool {
    if iter.item.is_some() {
        let mut current = iter.item.take().unwrap();
        *out = Some(current.value);
        iter.item = current.next.take();
        if iter.item.is_none() {
            while {
                iter.bucket += 1;
                iter.bucket < 713
            } {
                if let Some(head) = bucket_head(iter.bucket) {
                    iter.item = Some(head);
                    break;
                }
            }
        }
    }
    iter.item.is_some()
}

/// 名前表ノード。
#[derive(Debug)]
pub struct NameNode {
    /// 参照オブジェクトの名前 (終端付き)。
    pub name: Vec<u8>,
    /// データワード。
    pub data: i32,
    /// 次ノード。
    pub next: Option<Box<NameNode>>,
}

/// 名前表 (713 バケット) から、対象ノードと同じ連結要素を削除する。
/// バケット計算はハッシュ関数と接頭辞長シームで行う。
pub fn name_table_remove_node(
    buckets: &mut [Option<Box<NameNode>>],
    count: &mut u32,
    target_name: &[u8],
    target_data: i32,
    hash: &dyn Fn(&[u8]) -> u32,
    prefix_len: &dyn Fn(&[u8], i32) -> usize,
) -> bool {
    let skip = prefix_len(target_name, 1);
    let bucket = hash(&target_name[skip.min(target_name.len())..]) as usize % buckets.len();
    let head_is_target = match &buckets[bucket] {
        Some(node) => node.data == target_data && node.name == target_name,
        None => false,
    };
    if buckets[bucket].is_none() {
        return false;
    }
    if head_is_target {
        let mut node = buckets[bucket].take().unwrap();
        buckets[bucket] = node.next.take();
        *count = count.wrapping_sub(1);
        return true;
    }
    let mut current = &mut buckets[bucket];
    loop {
        let next_is_target = match current.as_ref() {
            Some(node) => match &node.next {
                Some(next) => next.data == target_data && next.name == target_name,
                None => false,
            },
            None => false,
        };
        if next_is_target {
            let node = current.as_mut().unwrap();
            let mut target = node.next.take().unwrap();
            node.next = target.next.take();
            *count = count.wrapping_sub(1);
            return true;
        }
        match current.as_mut() {
            Some(node) => {
                if node.next.is_none() {
                    return false;
                }
                current = &mut node.next;
            }
            None => return false,
        }
    }
}

/// 全スロット消去。解放したノード数を返す。
pub fn clear_all_slots(
    slots: &mut Vec<Option<Box<ChainNode>>>,
    objects: &mut [RefCounted],
    tail_word: &mut i32,
) -> u32 {
    let mut freed = 0u32;
    for slot in slots.iter_mut() {
        let mut current = slot.take();
        while let Some(mut node) = current {
            current = node.next.take();
            if node.object != 0 {
                let obj = &mut objects[node.object as usize];
                obj.ref_count -= 1;
                if obj.ref_count == 0 {
                    obj.release_calls += 1;
                }
            }
            freed += 1;
        }
        *slot = None;
    }
    *tail_word = 0;
    freed
}

/// オブジェクトからノードを探す。検索シームは (テーブル番号,
/// バケット番号) を受けて見つけたノード番号を返す。
pub fn find_node_by_object(
    name: &[u8],
    hash: &dyn Fn(&[u8]) -> u32,
    prefix_len: &dyn Fn(&[u8], i32) -> usize,
    find_in: &mut dyn FnMut(usize, u32) -> Option<u32>,
) -> Option<u32> {
    let skip = prefix_len(name, 1);
    let idx = hash(&name[skip.min(name.len())..]);
    let mut result = None;
    for i in 0..7 {
        result = find_in(i, idx);
        if result.is_some() {
            break;
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chain(object: u32, next: Option<Box<ChainNode>>) -> Option<Box<ChainNode>> {
        Some(Box::new(ChainNode { words: [0, 0], object, next }))
    }

    #[test]
    fn clear_buckets_frees_all() {
        let mut buckets = vec![chain(1, chain(2, None)), None, chain(3, None)];
        let mut tail = 9;
        let freed = clear_all_buckets(&mut buckets, &mut tail);
        assert_eq!(freed, 3);
        assert_eq!(tail, 0);
        assert!(buckets.iter().all(|b| b.is_none()));
    }

    #[test]
    fn get_next_advances_within_bucket() {
        let mut iter = MapIterator {
            item: Some(Box::new(IterItem {
                value: 10,
                next: Some(Box::new(IterItem { value: 20, next: None })),
            })),
            bucket: 0,
        };
        let mut out = None;
        let has = map_get_next_owned(&mut iter, &mut out, &mut |_| None);
        assert_eq!(out, Some(10));
        assert!(has);
        let has = map_get_next_owned(&mut iter, &mut out, &mut |_| None);
        assert_eq!(out, Some(20));
        assert!(!has);
    }

    #[test]
    fn get_next_moves_to_next_bucket() {
        let mut iter = MapIterator {
            item: Some(Box::new(IterItem { value: 5, next: None })),
            bucket: 0,
        };
        let mut out = None;
        let has = map_get_next_owned(&mut iter, &mut out, &mut |bucket| {
            if bucket == 3 {
                Some(Box::new(IterItem { value: 7, next: None }))
            } else {
                None
            }
        });
        assert_eq!(out, Some(5));
        assert!(has);
        assert_eq!(iter.bucket, 3);
    }

    
    
    
    #[test]
    fn clear_slots_decrements() {
        let mut slots = vec![chain(1, None), chain(0, None)];
        let mut objects = [RefCounted::default(); 2];
        objects[1] = RefCounted { ref_count: 1, release_calls: 0 };
        let mut tail = 3;
        let freed = clear_all_slots(&mut slots, &mut objects, &mut tail);
        assert_eq!(freed, 2);
        assert_eq!(objects[1].release_calls, 1);
        assert_eq!(tail, 0);
    }

    #[test]
    fn name_table_remove() {
        let mut buckets: Vec<Option<Box<NameNode>>> = (0..713).map(|_| None).collect();
        buckets[5] = Some(Box::new(NameNode {
            name: b"foo\0".to_vec(),
            data: 1,
            next: Some(Box::new(NameNode { name: b"bar\0".to_vec(), data: 2, next: None })),
        }));
        let mut count = 2;
        let removed = name_table_remove_node(
            &mut buckets,
            &mut count,
            b"bar\0",
            2,
            &|_| 5,
            &|_, _| 0,
        );
        assert!(removed);
        assert_eq!(count, 1);
    }

    #[test]
    fn find_node_scans_seven_tables() {
        let mut seen = Vec::new();
        let result = find_node_by_object(
            b"name\0",
            &|_| 77,
            &|_, _| 0,
            &mut |table, idx| {
                seen.push((table, idx));
                if table == 2 {
                    Some(55)
                } else {
                    None
                }
            },
        );
        assert_eq!(result, Some(55));
        assert_eq!(seen, vec![(0, 77), (1, 77), (2, 77)]);
    }
}
