//! ヒープブロックガード付き解放のモデル。
//!
//! 各本体はブロックポインタを読み、空ブロック番兵 (0xe207a8) と
//! 等しくなければ、ブロック先頭の 8 バイト手前を指すポインタで
//! 参照カウント解放関数を呼ぶ。番兵と等しい場合は何もしない。

/// 空ブロック番兵の値。
pub const EMPTY_BLOCK_SENTINEL: usize = 0x00e2_07a8;

/// 参照カウント解放関数のシグネチャ: ブロックヘッダへのポインタを受ける。
pub type BlockReleaseFn = fn(*mut i32);

/// 番兵でない場合だけ、ブロックの 8 バイト手前を解放関数へ渡す。
pub fn release_block_if_not_empty(block: usize, release: BlockReleaseFn) {
    if block != EMPTY_BLOCK_SENTINEL {
        release((block as *mut u8).wrapping_sub(8) as *mut i32);
    }
}

/// ブロックポインタを保持するグローバル状態。
#[derive(Debug, Clone, Copy, Default)]
pub struct HeapBlockGlobals {
    /// 現在のブロックポインタ。
    pub block_pointer: usize,
}

/// グローバル (0x108f3fc) のブロックポインタに対するガード付き解放。
pub fn release_global_block_at_0x108f3fc(globals: &HeapBlockGlobals, release: BlockReleaseFn) {
    release_block_if_not_empty(globals.block_pointer, release);
}

/// グローバル (0x1091984) のブロックポインタに対するガード付き解放。
pub fn release_global_block_at_0x1091984(globals: &HeapBlockGlobals, release: BlockReleaseFn) {
    release_block_if_not_empty(globals.block_pointer, release);
}

/// グローバル (0x1091f14) のブロックポインタに対するガード付き解放。
pub fn release_global_block_at_0x1091f14(globals: &HeapBlockGlobals, release: BlockReleaseFn) {
    release_block_if_not_empty(globals.block_pointer, release);
}

/// グローバル (0x1091f1c) のブロックポインタに対するガード付き解放。
pub fn release_global_block_at_0x1091f1c(globals: &HeapBlockGlobals, release: BlockReleaseFn) {
    release_block_if_not_empty(globals.block_pointer, release);
}

/// グローバル (0x1092700) のブロックポインタに対するガード付き解放。
pub fn release_global_block_at_0x1092700(globals: &HeapBlockGlobals, release: BlockReleaseFn) {
    release_block_if_not_empty(globals.block_pointer, release);
}

/// グローバル (0x1092704) のブロックポインタに対するガード付き解放。
pub fn release_global_block_at_0x1092704(globals: &HeapBlockGlobals, release: BlockReleaseFn) {
    release_block_if_not_empty(globals.block_pointer, release);
}

/// ブロックポインタをオフセット 0x4 に保持する所有者状態。
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct StringBlockOwnerState {
    _pad_0x0: [u8; 4],
    /// ブロックポインタ。
    pub block_pointer: usize,
}

impl Default for StringBlockOwnerState {
    fn default() -> Self {
        // 全フィールドが数値かバイトブロックなので、全ゼロ値が妥当な既定値である。
        unsafe { std::mem::zeroed() }
    }
}
impl StringBlockOwnerState {
    /// 自身のブロックポインタに対するガード付き解放。
    pub fn release_block_if_not_empty(&self, release: BlockReleaseFn) {
        release_block_if_not_empty(self.block_pointer, release);
    }
}

#[cfg(test)]
#[allow(dead_code)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    static SEEN: AtomicUsize = AtomicUsize::new(0);
    static CALLS: AtomicUsize = AtomicUsize::new(0);
    fn fake_release(p: *mut i32) { CALLS.fetch_add(1, Ordering::SeqCst); SEEN.store(p as usize, Ordering::SeqCst); }
    #[test]
    fn release_global_block_at_0x108f3fc_behavior() {
        CALLS.store(0, Ordering::SeqCst);
        let g = HeapBlockGlobals { block_pointer: EMPTY_BLOCK_SENTINEL };
        release_global_block_at_0x108f3fc(&g, fake_release);
        assert_eq!(CALLS.load(Ordering::SeqCst), 0);
        let g = HeapBlockGlobals { block_pointer: 0x5000 };
        release_global_block_at_0x108f3fc(&g, fake_release);
        assert_eq!(CALLS.load(Ordering::SeqCst), 1);
        assert_eq!(SEEN.load(Ordering::SeqCst), 0x5000 - 8);
    }
    #[test]
    fn release_global_block_at_0x1091984_behavior() {
        CALLS.store(0, Ordering::SeqCst);
        let g = HeapBlockGlobals { block_pointer: EMPTY_BLOCK_SENTINEL };
        release_global_block_at_0x1091984(&g, fake_release);
        assert_eq!(CALLS.load(Ordering::SeqCst), 0);
        let g = HeapBlockGlobals { block_pointer: 0x5000 };
        release_global_block_at_0x1091984(&g, fake_release);
        assert_eq!(CALLS.load(Ordering::SeqCst), 1);
        assert_eq!(SEEN.load(Ordering::SeqCst), 0x5000 - 8);
    }
    #[test]
    fn release_global_block_at_0x1091f14_behavior() {
        CALLS.store(0, Ordering::SeqCst);
        let g = HeapBlockGlobals { block_pointer: EMPTY_BLOCK_SENTINEL };
        release_global_block_at_0x1091f14(&g, fake_release);
        assert_eq!(CALLS.load(Ordering::SeqCst), 0);
        let g = HeapBlockGlobals { block_pointer: 0x5000 };
        release_global_block_at_0x1091f14(&g, fake_release);
        assert_eq!(CALLS.load(Ordering::SeqCst), 1);
        assert_eq!(SEEN.load(Ordering::SeqCst), 0x5000 - 8);
    }
    #[test]
    fn release_global_block_at_0x1091f1c_behavior() {
        CALLS.store(0, Ordering::SeqCst);
        let g = HeapBlockGlobals { block_pointer: EMPTY_BLOCK_SENTINEL };
        release_global_block_at_0x1091f1c(&g, fake_release);
        assert_eq!(CALLS.load(Ordering::SeqCst), 0);
        let g = HeapBlockGlobals { block_pointer: 0x5000 };
        release_global_block_at_0x1091f1c(&g, fake_release);
        assert_eq!(CALLS.load(Ordering::SeqCst), 1);
        assert_eq!(SEEN.load(Ordering::SeqCst), 0x5000 - 8);
    }
    #[test]
    fn release_global_block_at_0x1092700_behavior() {
        CALLS.store(0, Ordering::SeqCst);
        let g = HeapBlockGlobals { block_pointer: EMPTY_BLOCK_SENTINEL };
        release_global_block_at_0x1092700(&g, fake_release);
        assert_eq!(CALLS.load(Ordering::SeqCst), 0);
        let g = HeapBlockGlobals { block_pointer: 0x5000 };
        release_global_block_at_0x1092700(&g, fake_release);
        assert_eq!(CALLS.load(Ordering::SeqCst), 1);
        assert_eq!(SEEN.load(Ordering::SeqCst), 0x5000 - 8);
    }
    #[test]
    fn release_global_block_at_0x1092704_behavior() {
        CALLS.store(0, Ordering::SeqCst);
        let g = HeapBlockGlobals { block_pointer: EMPTY_BLOCK_SENTINEL };
        release_global_block_at_0x1092704(&g, fake_release);
        assert_eq!(CALLS.load(Ordering::SeqCst), 0);
        let g = HeapBlockGlobals { block_pointer: 0x5000 };
        release_global_block_at_0x1092704(&g, fake_release);
        assert_eq!(CALLS.load(Ordering::SeqCst), 1);
        assert_eq!(SEEN.load(Ordering::SeqCst), 0x5000 - 8);
    }
    #[test]
    fn string_block_owner_release() {
        CALLS.store(0, Ordering::SeqCst);
        let mut s = StringBlockOwnerState::default();
        s.block_pointer = EMPTY_BLOCK_SENTINEL;
        s.release_block_if_not_empty(fake_release);
        assert_eq!(CALLS.load(Ordering::SeqCst), 0);
        s.block_pointer = 0x6000;
        s.release_block_if_not_empty(fake_release);
        assert_eq!(CALLS.load(Ordering::SeqCst), 1);
        assert_eq!(SEEN.load(Ordering::SeqCst), 0x6000 - 8);
    }
}
