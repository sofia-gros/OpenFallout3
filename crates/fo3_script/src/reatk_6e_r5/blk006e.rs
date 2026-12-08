//! REATK-R5: f3blk_006e0000 系 5 行の下書き。

/// 除去処理のロック名 (origin 0x00e10e58 の文字列定数)。
pub const REMOVE_NAME: &str = "GarbageCollector::Remove(TESObjectREFR)";

/// 収集配列の大域群 (origin 0x00f6daec 本体、件数 0x00f6daf2、補助件数 0x00f6daf4)。
#[derive(Clone, Debug, Default)]
pub struct GcArray {
    /// 要素スロット
    pub slots: Vec<usize>,
    /// 件数 (符号なし短整数)
    pub count: u16,
    /// 補助件数 (符号なし短整数)
    pub aux: u16,
}

fn remove_at(g: &mut GcArray, i: usize) {
    if (i as u32) < g.count as u32 {
        g.count -= 1;
        let last = g.count as usize;
        let old = g.slots[i];
        g.slots[i] = g.slots[last];
        g.slots[last] = 0;
        if old != 0 {
            g.aux -= 1;
        }
    }
}

/// ロック付き除去 006e2da0: ロック取得 (名前付き、seam) の後、一致する
/// 最初の要素を末尾詰めで除去し、ロックを解放する (seam)。
/// ロック大域は origin 0x01079fe0。
pub fn locked_remove(g: &mut GcArray, item: usize, acquire: &mut dyn FnMut(&str), release: &mut dyn FnMut()) {
    acquire(REMOVE_NAME);
    let mut i = 0usize;
    while (i as u32) < g.count as u32 {
        if g.slots[i] == item {
            remove_at(g, i);
            break;
        }
        i += 1;
    }
    release();
}

/// ヒープスコープ付き転送 006e63d0: TLS スロット (+0x298、seam が指す値) を
/// 0x27 に差し替えて転送先 (seam) を呼び、戻りで元の値を復元する。
/// 世界ポインタは大域 (origin 0x0107a224) の保有値として引数で受ける。
pub fn dispatch_6e63d0(world: usize, arg: i32, tls_slot: &mut i32, call: &mut dyn FnMut(usize, i32)) {
    let saved = *tls_slot;
    *tls_slot = 0x27;
    call(world, arg);
    *tls_slot = saved;
}

/// 起動通知 006e6580: 対象大域 (origin 0x0107a3c0) があるときだけ、
/// 信号 seam の対で挟んで管理呼び出し (seam、種別 0x22) を行い、
/// 2 つのカウンタ (origin 0x01175a78 / 0x01175aa0) を 1 ずつ減らす。
#[allow(clippy::too_many_arguments)]
pub fn startup_6e6580(
    target_present: bool,
    context: usize,
    concurrent: bool,
    argument: usize,
    target: usize,
    counters: &mut (i32, i32),
    signal_a: &mut dyn FnMut(i32, bool),
    signal_b: &mut dyn FnMut(i32, bool),
    invoke: &mut dyn FnMut(i32, usize, usize, usize, bool, bool),
) {
    if target_present {
        signal_a(7, true);
        signal_b(0, true);
        invoke(0x22, context, target, if concurrent { 0 } else { argument }, false, true);
        counters.0 -= 1;
        signal_b(0, false);
        counters.1 -= 1;
        signal_a(7, false);
    }
}

/// 廃棄ヒープの確保フラグ (origin 0x00e27ed4 の符号なし値 = 4)。
/// 同アドレスの名前文字列とは分離定義する (GLOBALS-SPEC の二重使用)。
pub const SCRAP_FLAGS: u32 = 4;
/// 廃棄ヒープ要求の名前 (origin 0x00e27ed4 +4 の文字列)。
pub const SCRAP_REQUEST_NAME: &str = "ScrapHeapManager::RequestBuffer()";

/// コマンド複製キュー 006e85e0。
#[derive(Clone, Debug, Default)]
pub struct MsgQueue {
    /// ノード列 (末尾が尾)
    pub nodes: Vec<[u32; 8]>,
}

/// 複製して末尾へ追加 006e85e0: 確保 (seam、ノード 36 バイト、フラグ
/// SCRAP_FLAGS) の後、メッセージを複写して連結し、常に true を返す。
pub fn enqueue_6e85e0(q: &mut MsgQueue, message: [u32; 8], alloc: &mut dyn FnMut(u32, u32)) -> bool {
    alloc(36, SCRAP_FLAGS);
    q.nodes.push(message);
    true
}

/// 006f0ee0 の構築結果。
#[derive(Clone, Copy, Default)]
pub struct ScrapCtor {
    /// ヒープ取得 (大域 origin 0x01090a78 の呼び先、seam) の結果
    pub allocator_result: i32,
    /// オフセット 0x04
    pub f04: i32,
    /// オフセット 0x08
    pub f08: i32,
    /// オフセット 0x0c
    pub f0c: i32,
}

/// 構築 006f0ee0: ヒープ取得結果を入れ、続いて 3 フィールドを 0 にする。
pub fn construct_6f0ee0(get_allocator: &mut dyn FnMut() -> i32) -> ScrapCtor {
    let mut s = ScrapCtor::default();
    s.allocator_result = get_allocator();
    s.f04 = 0;
    s.f08 = 0;
    s.f0c = 0;
    s
}
