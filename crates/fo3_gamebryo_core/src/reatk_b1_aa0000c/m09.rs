//! 第九群: ロックフリー表の検索と挿入。
//! メモリ読み書き・原子的交換・キー比較は seam として受け取る。

/// 危険ポインタ 3 本 (次・現在・前)。
#[derive(Clone, Copy, Debug, Default)]
pub struct Hazards {
    pub next: u32,
    pub current: u32,
    pub previous: u32,
}

/// 表メモリ seam (0x00aa33a0 / 0x00aa31d0 共通)。
pub trait TableMemory {
    /// タグ語を読む。
    fn tag(&mut self, addr: u32) -> u32;
    /// ノードの次タグを読む。
    fn node_next(&mut self, node: u32) -> u32;
    /// ノードのペイロード対象を読む (複写に伴う参照勘定は seam 側)。
    fn node_payload(&mut self, node: u32) -> u32;
    /// ノードのキー 2 ワードを読む。
    fn node_key(&mut self, node: u32) -> (u32, u32);
    /// ノードのペイロード対象を直接書く。
    fn set_payload_object(&mut self, node: u32, object: u32);
    /// リンクへの原子的交換。交換前の値を返す。
    fn cas_link(&mut self, addr: u32, exchange: u32, comparand: u32) -> u32;
    /// 退役掃除 seam。
    fn cleanup(&mut self);
    /// キー比較 seam。
    fn compare_key(&mut self, k0: u32, k1: u32, a: u32, b: u32) -> bool;
    /// 結果判定 seam。
    fn result_key(&mut self, k0: u32, k1: u32, a: u32, b: u32) -> bool;
}

/// 検索子の状態。
#[derive(Clone, Copy, Debug, Default)]
pub struct SearchState {
    pub buckets_addr: u32,
    pub threshold: u32,
    pub link: u32,
    pub current: u32,
    pub next: u32,
    pub retired: u32,
    pub count: u32,
}

const NEXT_OFFSET: u32 = 12;

/// 印付きノードを取り除く共通処理。成功したら true。
fn unlink_marked(
    st: &mut SearchState,
    node: u32,
    candidate: u32,
    mem: &mut dyn TableMemory,
) -> bool {
    let dead = st.next & !1;
    if mem.cas_link(st.link, dead, candidate) != candidate {
        return false;
    }
    mem.set_payload_object(node, 0);
    mem.set_payload_object(node, st.retired);
    st.count += 1;
    st.retired = node;
    if st.count == st.threshold {
        mem.cleanup();
    }
    true
}

/// 0x00aa33a0: バケットから辿り、値と一致するペイロードがあれば true。
/// 辿る途中で印付きノード (次タグ bit0) を見つけたら、リンクを次の
/// ノードへ付け替える原子的交換を試み、成功したらそのノードの
/// ペイロードを退役リストへ繋いで件数を数え、閾値で掃除 seam を呼ぶ。
/// リンクや次タグが途中で変わっていたら外側からやり直す。
pub fn search_value(
    st: &mut SearchState,
    hazards: &mut Hazards,
    index: u32,
    value_object: u32,
    mem: &mut dyn TableMemory,
) -> bool {
    let bucket = st.buckets_addr + index * 4;
    loop {
        st.link = bucket;
        st.current = mem.tag(st.link);
        hazards.current = st.current & !1;
        let stable = st.current & !1;
        if mem.tag(st.link) != stable {
            continue;
        }
        loop {
            if (st.current & !1) == 0 {
                return false;
            }
            let node = st.current & !1;
            st.next = mem.node_next(node);
            hazards.next = st.next & !1;
            if st.next != mem.node_next(node) {
                break;
            }
            let item = mem.node_payload(node);
            let candidate = st.current & !1;
            if mem.tag(st.link) != candidate {
                break;
            }
            if st.next & 1 == 0 {
                if item == value_object {
                    return true;
                }
                st.link = node + NEXT_OFFSET;
                hazards.previous = st.current & !1;
            } else if !unlink_marked(st, node, candidate, mem) {
                break;
            }
            st.current = st.next;
            hazards.current = st.next & !1;
        }
    }
}

/// 0x00aa31d0: バケットから辿り、キー比較 seam が真になったノードで
/// 止まり、結果判定 seam の戻りを返す。印付きノードの除去と
/// やり直しの規則は値検索版と同形。
pub fn search_key(
    st: &mut SearchState,
    hazards: &mut Hazards,
    index: u32,
    a: u32,
    b: u32,
    mem: &mut dyn TableMemory,
) -> bool {
    let bucket = st.buckets_addr + index * 4;
    'restart: loop {
        loop {
            st.link = bucket;
            st.current = mem.tag(st.link);
            hazards.current = st.current & !1;
            let stable = st.current & !1;
            if mem.tag(st.link) == stable {
                break;
            }
        }
        let mut k0;
        let mut k1;
        loop {
            if (st.current & !1) == 0 {
                return false;
            }
            let node = st.current & !1;
            st.next = mem.node_next(node);
            hazards.next = st.next & !1;
            if st.next != mem.node_next(node) {
                continue 'restart;
            }
            let (nk0, nk1) = mem.node_key(node);
            k0 = nk0;
            k1 = nk1;
            let candidate = st.current & !1;
            if mem.tag(st.link) != candidate {
                continue 'restart;
            }
            if st.next & 1 == 0 {
                if mem.compare_key(k0, k1, a, b) {
                    break;
                }
                st.link = node + NEXT_OFFSET;
                hazards.previous = st.current & !1;
            } else {
                let dead = st.next & !1;
                if mem.cas_link(st.link, dead, candidate) != candidate {
                    continue 'restart;
                }
                mem.set_payload_object(node, 0);
                mem.set_payload_object(node, st.retired);
                st.count += 1;
                st.retired = node;
                if st.count == st.threshold {
                    mem.cleanup();
                }
            }
            st.current = st.next;
            hazards.current = st.next & !1;
        }
        return mem.result_key(k0, k1, a, b);
    }
}

/// 挿入の所有者状態 (0x00aa3a60)。
#[derive(Clone, Copy, Debug, Default)]
pub struct InsertOwner {
    /// 前リンク語のアドレスを保持するフィールド。
    pub prev_next_addr: u32,
    /// 左ノード語 (印ビット付きうる)。
    pub left: u32,
    pub out1: u32,
    pub out2: u32,
    pub out3: u32,
}

/// 挿入の seam 群。
pub struct InsertIo<'a> {
    /// 検索 seam (キー検索版の結果)。
    pub search: &'a mut dyn FnMut(i32, (u32, u32)) -> bool,
    /// キー生成 seam。
    pub make_key: &'a mut dyn FnMut((u32, u32)) -> i64,
    /// ノード生成 seam (キー, 値)。
    pub create_node: &'a mut dyn FnMut(i64, u32) -> u32,
    /// ノード削除 seam (0 は無操作が契約)。
    pub delete_node: &'a mut dyn FnMut(u32),
    /// 左ノードの対象への代入 seam。
    pub assign_left: &'a mut dyn FnMut(u32, u32),
    /// ノードの次語を書く seam。
    pub set_node_next: &'a mut dyn FnMut(u32, u32),
    /// 原子的交換 seam (アドレス, 交換値, 比較値)。交換前の値を返す。
    pub cas: &'a mut dyn FnMut(u32, i32, i32) -> i32,
    /// 完了通知 seam。
    pub done: &'a mut dyn FnMut(),
}

/// 0x00aa3a60: TLS スロットへ 6 を書いて守り (終了時に復元)、挿入を
/// 試み続ける。既にキーがあれば作ったノードを削除し、置換指定なら
/// 左ノードの対象へ値を代入し、そうでなければ結果を false にして
/// 終わる。無ければノードを 1 度だけ作り、左ノードの印なし値を次語に
/// 書いて、前リンクへの原子的交換が成功したら完了通知 seam を呼んで
/// 終わる。終了前に 3 つの出力先を全て 0 にする。
pub fn insert_entry(
    owner: &mut InsertOwner,
    index: i32,
    key: (u32, u32),
    value: u32,
    replace: bool,
    tls_slot: &mut i32,
    io: &mut InsertIo,
) -> bool {
    let saved = *tls_slot;
    *tls_slot = 6;
    let mut result = true;
    let mut node: u32 = 0;
    loop {
        if (io.search)(index, key) {
            (io.delete_node)(node);
            if replace {
                (io.assign_left)(owner.left & !1, value);
            } else {
                result = false;
            }
            break;
        }
        if node == 0 {
            let made_key = (io.make_key)(key);
            node = (io.create_node)(made_key, value);
        }
        let next_value = owner.left & !1;
        (io.set_node_next)(node, next_value);
        let expected = next_value as i32;
        let desired = (node & !1) as i32;
        if (io.cas)(owner.prev_next_addr, desired, expected) == expected {
            (io.done)();
            break;
        }
    }
    owner.out1 = 0;
    owner.out2 = 0;
    owner.out3 = 0;
    *tls_slot = saved;
    result
}
