//! ヒープ管理オブジェクトの割当・解放ペアのトレース忠実モデル。
//!
//! 単一の大域管理オブジェクトが担う 2 つの本体を移植する:
//! 割当側 (サイズ 281 バイト) と解放側 (サイズ 128 バイト)。
//! 両者は同じ管理オブジェクトを見る (既定ヒープのオフセット
//! 0x100 が両ビューで一致すること、同一原典ファイル
//! f3blk_00860000 系に属し alloc/free の対であることが根拠)。
//! 管理オブジェクトのレイアウト根拠:
//! - 先頭バイト: 有効フラグ (割当側・解放側とも最初に見る)
//! - +0x100: 既定ヒープへのポインタ
//! - 割当側ビュー: 先頭から 61 個のスレッド別ヒープ配列、
//!   +0x118 に 1 バイト、+0x119 にサイズクラス有効フラグ
//! - 解放側ビュー: +0x04..+0x100 は未使用フィールド群
//!
//! 依存はすべて named seam として引数で受ける (捏造しない):
//! - S-raw-alloc / S-raw-free: CRT 側の素の割当・解放シーム
//!   (割当側フォールバック先アドレス 0xc063f5 系、
//!    解放側フォールバック先アドレス 0xc064b8 系)
//! - S-size-class: サイズクラスヒープ表 (大域表 0x1090fe0 系、
//!   インデックスは aligned >> 2)
//! - S-pool-table: 解放側のプール表 (大域表 0x1090be0 系、
//!   インデックスはアドレス >> 24)
//! - S-pool-contains / S-pool-release: プールの所属判定
//!   (0x86b870 系) とプールへの返却 (0x86d930 系)
//! - S-heap-finder: 解放側の所属ヒープ探索 (0x86b7d0 系)
//! - S-subheap-alloc / S-subheap-free: サブヒープの割当と、
//!   仮想スロット +0x0c 経由の解放 (第 2 引数は常に 0)
//! - S-oom-hook: 枯渇時フック (0x006e2080 系)。value を更新し、
//!   flag を立てたときだけ CRT フォールバックへ進む
//! - S-tls-index: スレッド別ヒープ選択に使う TLS 値
//!   (スレッドデータ +0x298)。呼び出し側が値として渡す
//!
//! 現代化層の判定材料: 台帳では両本体とも memory_alloc 系の
//! 到達を理由に「現代化層」と分類されている。本モジュールは
//! 判定を行わず、トレース忠実な下書きとして置く (判定は
//! コーディネーターが行う)。


/// 素の割当シームの型 (サイズを受け取りポインタを返す)。
pub type RawAllocFn = fn(u32) -> *mut u8;
/// 素の解放シームの型。
pub type RawFreeFn = fn(*mut u8);
/// サイズクラスヒープの確保シームの型 (引数なし、失敗時 null)。
pub type SizeClassAllocFn = fn(&mut SizeClassHeap) -> *mut u8;
/// サブヒープ割当シームの型 (サイズ, 予備引数) を受ける。
pub type SubHeapAllocFn = fn(&mut SubHeap, u32, i32) -> *mut u8;
/// サブヒープ解放シームの型 (ポインタ, フラグ) を受ける。
pub type SubHeapFreeFn = fn(&mut SubHeap, *mut u8, i32);
/// プール所属判定シームの型。
pub type PoolContainsFn = fn(&Pool, *mut u8) -> bool;
/// プール返却シームの型。
pub type PoolReleaseFn = fn(&mut Pool, *mut u8);
/// 枯渇フックシームの型。(ヒープ番号, 前回値, flag) を受け新値を返す。
pub type OomHookFn = fn(&mut HeapManager, usize, i32, &mut bool) -> i32;
/// 所属ヒープ探索シームの型。見つかればヒープ番号を返す。
pub type HeapFinderFn = fn(&HeapManager, *mut u8) -> Option<usize>;

/// サイズクラスヒープ (実体はシーム側が持つ)。
#[derive(Debug, Default)]
pub struct SizeClassHeap {
    /// シーム実装側の状態置き場。
    pub state: usize,
}

/// サブヒープ (実体はシーム側が持つ)。
#[derive(Debug, Default)]
pub struct SubHeap {
    /// シーム実装側の状態置き場。
    pub state: usize,
}

/// プール (実体はシーム側が持つ)。
#[derive(Debug, Default)]
pub struct Pool {
    /// シーム実装側の状態置き場。
    pub state: usize,
}

/// ヒープ管理オブジェクトのモデル。
pub struct HeapManager {
    /// 有効フラグ (先頭バイト)。
    pub active: bool,
    /// サイズクラス有効フラグ (+0x119)。
    pub size_class_enabled: bool,
    /// スレッド別ヒープ配列 (61 要素)。
    pub thread_heaps: Vec<Option<SubHeap>>,
    /// 既定ヒープの番号 (`thread_heaps` と同じ番号空間ではなく、
    /// `default_heap` フィールド自体が実体を持つ)。
    pub default_heap: Option<SubHeap>,
    /// サイズクラスヒープ表 (インデックス aligned >> 2)。
    pub size_class_heaps: Vec<Option<SizeClassHeap>>,
    /// 解放側プール表 (インデックス アドレス >> 24、256 要素)。
    pub pools: Vec<Option<Pool>>,
}

impl Default for HeapManager {
    fn default() -> Self {
        Self {
            active: false,
            size_class_enabled: false,
            thread_heaps: (0..61).map(|_| None).collect(),
            default_heap: None,
            size_class_heaps: Vec::new(),
            pools: (0..256).map(|_| None).collect(),
        }
    }
}

impl HeapManager {
    /// 割当側本体。計算トレース:
    /// 1. 無効なら素の割当へ `bytes` をそのまま渡して返す。
    /// 2. 既定ヒープが無ければ同じく素の割当へそのまま渡す。
    /// 3. 整列: `bytes <= 8` なら 8、他は `(bytes + 3) & !3`。
    /// 4. サイズクラス有効かつ aligned <= 0x200 なら
    ///    表 [aligned >> 2] のヒープを試し、成功すれば返す。
    /// 5. TLS 値で選んだスレッドヒープ (無ければ既定ヒープ) で
    ///    割当 (aligned, 0)。失敗し既定と別なら既定でも再試行
    ///    (第 2 引数は失敗結果 = 0)。
    /// 6. 枯渇フックで value を更新し、flag が立たなければ
    ///    5 へ戻る。flag が立ったら素の割当 (aligned) を試し、
    ///    成功すれば返し、失敗すれば 5 へ戻る (無限リトライ)。
    #[allow(clippy::too_many_arguments)]
    pub fn alloc(
        &mut self,
        bytes: u32,
        tls_index: i32,
        raw_alloc: RawAllocFn,
        size_class_alloc: SizeClassAllocFn,
        subheap_alloc: SubHeapAllocFn,
        oom_hook: OomHookFn,
    ) -> *mut u8 {
        if !self.active {
            return raw_alloc(bytes);
        }
        if self.default_heap.is_none() {
            return raw_alloc(bytes);
        }
        let aligned = if bytes <= 8 {
            8
        } else {
            (bytes + 3) & !3u32
        };
        let thread_value = tls_index;
        if self.size_class_enabled && aligned <= 0x200 {
            let idx = (aligned >> 2) as usize;
            if let Some(heap) = self.size_class_heaps.get_mut(idx).and_then(|h| h.as_mut()) {
                let result = size_class_alloc(heap);
                if !result.is_null() {
                    return result;
                }
            }
        }
        let mut flag = false;
        let mut value: i32 = 0;
        loop {
            // スレッドヒープがあればそれを、無ければ既定を使う。
            let use_thread = thread_value >= 0
                && self
                    .thread_heaps
                    .get(thread_value as usize)
                    .map(|h| h.is_some())
                    .unwrap_or(false);
            let result = if use_thread {
                let heap = self.thread_heaps[thread_value as usize].as_mut().unwrap();
                subheap_alloc(heap, aligned, 0)
            } else {
                let heap = self.default_heap.as_mut().unwrap();
                subheap_alloc(heap, aligned, 0)
            };
            if !result.is_null() {
                return result;
            }
            if use_thread {
                // 既定ヒープでも再試行 (第 2 引数は失敗結果 = 0)。
                let heap = self.default_heap.as_mut().unwrap();
                let result2 = subheap_alloc(heap, aligned, result as i32);
                if !result2.is_null() {
                    return result2;
                }
            }
            // 枯渇フックには選択中ヒープ側を表す番号を渡す:
            // スレッドヒープ使用時はその番号、他は usize::MAX を
            // 既定ヒープの番兵とする (モデル上の表現)。
            let hook_heap = if use_thread {
                thread_value as usize
            } else {
                usize::MAX
            };
            value = oom_hook(self, hook_heap, value, &mut flag);
            if !flag {
                continue;
            }
            let result = raw_alloc(aligned);
            if !result.is_null() {
                return result;
            }
        }
    }

    /// 解放側本体。計算トレース:
    /// 1. null なら何もせず戻る。
    /// 2. 無効、または既定ヒープが無ければ素の解放へ渡す。
    /// 3. プール表 [(アドレス >> 24)] のプールが存在し所属判定が
    ///    真なら、そのプールへ返却して戻る。
    /// 4. 所属ヒープ探索で見つかれば、そのヒープへ (p, 0) で解放。
    /// 5. 見つからなければ素の解放へ渡す。
    pub fn free(
        &mut self,
        p: *mut u8,
        raw_free: RawFreeFn,
        pool_contains: PoolContainsFn,
        pool_release: PoolReleaseFn,
        heap_finder: HeapFinderFn,
        subheap_free: SubHeapFreeFn,
    ) {
        if p.is_null() {
            return;
        }
        if !self.active {
            raw_free(p);
            return;
        }
        if self.default_heap.is_none() {
            raw_free(p);
            return;
        }
        let idx = (p as usize) >> 24;
        if let Some(pool) = self.pools.get_mut(idx).and_then(|x| x.as_mut()) {
            if pool_contains(pool, p) {
                pool_release(pool, p);
                return;
            }
        }
        if let Some(heap_idx) = heap_finder(self, p) {
            // 探索結果はスレッドヒープ番号空間の番号として扱う。
            // 既定ヒープ番兵 (usize::MAX) の場合は既定側へ解放する。
            if heap_idx == usize::MAX {
                let heap = self.default_heap.as_mut().unwrap();
                subheap_free(heap, p, 0);
            } else if let Some(heap) = self
                .thread_heaps
                .get_mut(heap_idx)
                .and_then(|h| h.as_mut())
            {
                subheap_free(heap, p, 0);
            } else {
                raw_free(p);
            }
        } else {
            raw_free(p);
        }
    }
}

