//! リスト・表走査の下書き群。ノードはアリーナ（Vec＋インデックス）でモデル化する。

/// 00563cf0: index が負、または type ごとの件数以上なら null。そうでなければ要素の値を返す。
pub fn table_lookup_3cf0<T: Clone>(
    counts: &[i32],
    tables: &[Vec<Option<T>>],
    type_idx: usize,
    index: i32,
) -> Option<T> {
    if index < 0 {
        return None;
    }
    if index >= counts[type_idx] {
        return None;
    }
    tables[type_idx][index as usize].clone()
}

/// 00563cb0: type 0..8 の順に、各 type の件数分だけ要素の value を 0 にする（二重ループ）。
pub fn clear_table_3cb0(counts: &[i32; 8], tables: &mut [Vec<u32>; 8]) {
    for t in 0..8 {
        for i in 0..counts[t] {
            tables[t][i as usize] = 0;
        }
    }
}

/// 単方向リストのノード（アリーナモデル）。
#[derive(Clone, Debug, PartialEq)]
pub struct Node<T> {
    pub value: T,
    pub next: Option<usize>,
    pub prev: Option<usize>,
    pub key: u32,
}

/// 00565970: 末尾へ追加。head が無ければ head にし、あれば next を辿って末尾の next に付ける。
/// 追加ノードの next は変更しない（原典どおり）。
pub fn append_node_5970<T>(arena: &mut Vec<Node<T>>, head: &mut Option<usize>, node: usize) {
    let tail = match *head {
        None => {
            *head = Some(node);
            return;
        }
        Some(h) => h,
    };
    let mut cur = tail;
    while let Some(n) = arena[cur].next {
        cur = n;
    }
    arena[cur].next = Some(node);
}

/// 00567e40: リストから self を外す。self が head なら next を返す。そうでなければ head から
/// 辿り、self を見つけたら前任の next を self の next に付け替えて走査を止める。
/// 見つからなければ head をそのまま返す。
pub fn unlink_node_7e40<T>(
    arena: &mut Vec<Node<T>>,
    head: Option<usize>,
    this: usize,
) -> Option<usize> {
    if Some(this) == head {
        return arena[this].next;
    }
    let mut previous = head;
    while let Some(p) = previous {
        let current = arena[p].next;
        if current == Some(this) {
            arena[p].next = arena[this].next;
            break;
        }
        previous = current;
    }
    head
}

/// 00570f80: head から辿り key が一致するノードがあれば true、無ければ false。
pub fn contains_key_0f80<T>(arena: &[Node<T>], head: Option<usize>, key: u32) -> bool {
    let mut p = head;
    while let Some(i) = p {
        if arena[i].key == key {
            return true;
        }
        p = arena[i].next;
    }
    false
}

/// 00573030: 新規ノード（割当はシーム）を先頭へ挿入。旧 head があればその prev を新ノードへ、
/// 無ければ tail を新ノードにする。count を増やし head を更新して新ノードを返す。
pub fn prepend_node_3030(
    arena: &mut Vec<Node<u32>>,
    head: &mut Option<usize>,
    tail: &mut Option<usize>,
    count: &mut u32,
    value: u32,
    alloc: &mut dyn FnMut() -> usize,
) -> usize {
    let p = alloc();
    arena[p].value = value;
    arena[p].prev = None;
    arena[p].next = *head;
    if let Some(h) = *head {
        arena[h].prev = Some(p);
    } else {
        *tail = Some(p);
    }
    *count += 1;
    *head = Some(p);
    p
}

/// 00565db0: head から辿り、各ノードについて（next を先に保存してから）破棄シームと
/// 解放シームを呼び、最後に head を null にする。
pub fn clear_list_5db0<T>(
    arena: &[Node<T>],
    head: &mut Option<usize>,
    destroy: &mut dyn FnMut(usize),
    free: &mut dyn FnMut(usize),
) {
    let mut node = *head;
    while let Some(n) = node {
        let next = arena[n].next;
        destroy(n);
        free(n);
        node = next;
    }
    *head = None;
}

/// 0056cb00: ハッシュ表イテレータ前進。現在ノードの key/value を出力し、next があればそれへ、
/// 無ければ hash(key)+1 から count 未満の範囲で次の非空バケットを探し、無ければ null。
pub fn hash_iter_next_b00(
    arena: &[Node<u16>],
    buckets: &[Option<usize>],
    count: usize,
    iterator: &mut Option<usize>,
    hash: &dyn Fn(u32) -> usize,
) -> (u32, u16) {
    let node_idx = iterator.expect("iterator");
    let node = &arena[node_idx];
    let key = node.key;
    let value = node.value;
    if let Some(n) = node.next {
        *iterator = Some(n);
        return (key, value);
    }
    let mut index = hash(node.key) + 1;
    while index < count {
        if let Some(next) = buckets[index] {
            *iterator = Some(next);
            return (key, value);
        }
        index += 1;
    }
    *iterator = None;
    (key, value)
}

/// 00570e90: count が 0 なら null。そうでなければ先頭を取り出し（head 前進、次ノードの prev を
/// null に、無ければ tail を null に）、解放シームを呼んで count を減らし、値を返す。
pub fn queue_pop_0e90<T: Clone>(
    arena: &mut Vec<Node<T>>,
    head: &mut Option<usize>,
    tail: &mut Option<usize>,
    count: &mut u32,
    release: &mut dyn FnMut(usize),
) -> Option<T> {
    if *count == 0 {
        return None;
    }
    let p = (*head).expect("head");
    let n = arena[p].next;
    *head = n;
    if let Some(nn) = n {
        arena[nn].prev = None;
    } else {
        *tail = None;
    }
    let value = arena[p].value.clone();
    release(p);
    *count -= 1;
    Some(value)
}
