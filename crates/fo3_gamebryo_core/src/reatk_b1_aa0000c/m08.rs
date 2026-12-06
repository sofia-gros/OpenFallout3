//! 第八群: ロックフリー走査とキューの取り出し。
//! メモリ読み書きと原子的交換は seam として受け取る。値は発明しない。

/// 走査用メモリ seam (0x00aa26f0)。
pub trait ScanMemory {
    /// バケット語を読む。
    fn bucket_word(&mut self, addr: u32) -> u32;
    /// ノードのキーを読む。
    fn node_key(&mut self, node: u32) -> i64;
    /// ノードの次語を読む。
    fn node_next(&mut self, node: u32) -> u32;
    /// ノードのデータを出力先へ代入する (参照勘定は seam 側)。
    fn assign_data(&mut self, node: u32);
    /// キーを出力先へ写す。
    fn copy_key(&mut self, key: i64, out: &mut i64);
}

/// 走査子 (0x00aa26f0)。
#[derive(Clone, Copy, Debug, Default)]
pub struct Scanner {
    pub buckets_addr: u32,
    pub first_buffer: u32,
    pub second_buffer: u32,
    pub third_buffer: u32,
    pub prev_addr: u32,
    pub current: u32,
}

impl Scanner {
    /// 0x00aa26f0: バケット語を読み、印なし値が安定している間だけ進む。
    /// ノードが無ければ false。キーを写しデータを代入して true とし、
    /// ノードの次語に印 (bit0) が無ければ終わる。印があれば先頭から
    /// やり直す。終了時に 3 つのバッファを全て 0 にする。
    pub fn scan_first(
        &mut self,
        bucket_index: u32,
        key_out: &mut i64,
        mem: &mut dyn ScanMemory,
    ) -> bool {
        let offset = bucket_index * 4;
        let mut tmp;
        loop {
            self.prev_addr = self.buckets_addr + offset;
            self.current = mem.bucket_word(self.prev_addr);
            self.second_buffer = self.current & !1;
            let expect = self.current & !1;
            let curr = mem.bucket_word(self.prev_addr);
            if curr != expect {
                continue;
            }
            if (self.current & !1) == 0 {
                tmp = false;
                break;
            }
            let node = self.current & !1;
            let key = mem.node_key(node);
            mem.copy_key(key, key_out);
            mem.assign_data(node);
            tmp = true;
            if mem.node_next(node) & 1 == 0 {
                break;
            }
        }
        self.first_buffer = 0;
        self.second_buffer = 0;
        self.third_buffer = 0;
        tmp
    }
}

/// キュー状態 (0x00aa3640)。
#[derive(Clone, Copy, Debug, Default)]
pub struct QueueState {
    pub head: u32,
    pub tail: u32,
}

/// キュー用メモリ seam。
pub trait QueueMemory {
    /// ノードの次を読む。
    fn next_of(&mut self, node: u32) -> u32;
    /// ノードのデータ対象を読む。
    fn data_obj(&mut self, node: u32) -> u32;
    /// ノードのデータ対象を書く。
    fn set_data_obj(&mut self, node: u32, object: u32);
    /// 参照を増やす。
    fn incref(&mut self, object: u32);
    /// 参照を減らす (0 になれば削除は seam 側)。
    fn decref(&mut self, object: u32);
    /// 頭への原子的交換。交換前の値を返す。
    fn cas_head(&mut self, queue: &mut QueueState, exchange: u32, comparand: u32) -> u32;
    /// 尾への原子的交換。交換前の値を返す。
    fn cas_tail(&mut self, queue: &mut QueueState, exchange: u32, comparand: u32) -> u32;
    /// 取り出し後の後処理 seam。
    fn after_pop(&mut self);
    /// ノードの回収 seam。
    fn retire(&mut self, node: u32);
}

fn assign_ptr(out: &mut u32, src: u32, mem: &mut dyn QueueMemory) {
    if *out != src {
        if *out != 0 {
            mem.decref(*out);
        }
        *out = src;
        if src != 0 {
            mem.incref(src);
        }
    }
}

/// 0x00aa3640: 頭が安定するまで読み直し、尾と次を読む。頭が変わって
/// いなければ: 次が無ければ危険ポインタ 1 を消し、出力へ 0 を代入して
/// false。頭と尾が同じなら尾の前進を試みる。そうでなければ次の
/// ノードのデータを出力へ代入し、頭の交換に成功したら抜ける。
/// その後、後処理 seam、次ノードのデータへの 0 代入、危険ポインタの
/// 消去、頭ノードの回収 seam の順に処理して true を返す。
/// 注記: 原典は頭が 0 の場合に次を読む (空キューはダミーノード前提)。
/// seam は頭が有効な間だけ呼ばれる契約とする。
pub fn queue_pop(
    queue: &mut QueueState,
    out: &mut u32,
    hazard1: &mut u32,
    hazard2: &mut u32,
    mem: &mut dyn QueueMemory,
) -> bool {
    let mut head: u32 = 0;
    let mut next: u32;
    loop {
        loop {
            head = queue.head;
            *hazard1 = head;
            if head == queue.head {
                break;
            }
        }
        let tail = queue.tail;
        next = mem.next_of(head);
        *hazard2 = next;
        if head == queue.head {
            if next == 0 {
                *hazard1 = 0;
                assign_ptr(out, 0, mem);
                return false;
            }
            if head == tail {
                mem.cas_tail(queue, next, tail);
            } else {
                let src = mem.data_obj(next);
                assign_ptr(out, src, mem);
                if mem.cas_head(queue, next, head) == head {
                    break;
                }
            }
        }
    }
    mem.after_pop();
    let mut slot = mem.data_obj(next);
    assign_ptr(&mut slot, 0, mem);
    mem.set_data_obj(next, slot);
    *hazard1 = 0;
    *hazard2 = 0;
    mem.retire(head);
    true
}
