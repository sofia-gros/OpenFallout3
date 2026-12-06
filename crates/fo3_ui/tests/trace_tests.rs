//! TEST-EXPECTATIONS.md に対応するトレース検証テスト。
use fo3_ui::tile_value_forward::*;
use std::ptr;
use std::sync::atomic::{AtomicI32, AtomicUsize, Ordering};
use std::sync::{Mutex, MutexGuard};
static LOCK: Mutex<()> = Mutex::new(());
fn guard() -> MutexGuard<'static, ()> { LOCK.lock().unwrap() }

static APPLY_N: AtomicUsize = AtomicUsize::new(0);
static APPLY_ARG: AtomicI32 = AtomicI32::new(0);

fn blk(v: usize) -> *mut u8 { v as *mut u8 }

#[test]
fn forward_no_owner() {
    let _g = guard();
    APPLY_N.store(0, Ordering::SeqCst);
    forward_block_value(blk(0x1000), 1.5, 7, |_| ptr::null_mut(), |_, _, a| { APPLY_N.fetch_add(1, Ordering::SeqCst); APPLY_ARG.store(a, Ordering::SeqCst); });
    assert_eq!(APPLY_N.load(Ordering::SeqCst), 0);
}

#[test]
fn forward_with_owner() {
    let _g = guard();
    APPLY_N.store(0, Ordering::SeqCst);
    forward_block_value(blk(0x1000), 1.5, 7, |_| blk(0x2000), |o, v, a| {
        assert_eq!(o, blk(0x2000));
        assert_eq!(v, 1.5f32);
        APPLY_N.fetch_add(1, Ordering::SeqCst);
        APPLY_ARG.store(a, Ordering::SeqCst);
    });
    assert_eq!(APPLY_N.load(Ordering::SeqCst), 1);
    assert_eq!(APPLY_ARG.load(Ordering::SeqCst), 7);
}
