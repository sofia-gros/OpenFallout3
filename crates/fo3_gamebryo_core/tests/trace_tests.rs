//! TEST-EXPECTATIONS.md に対応するトレース検証テスト。
use fo3_gamebryo_core::heap_manager::*;
use std::ptr;
use std::sync::atomic::{AtomicI32, AtomicUsize, Ordering};
use std::sync::{Mutex, MutexGuard};
static LOCK: Mutex<()> = Mutex::new(());
fn guard() -> MutexGuard<'static, ()> { LOCK.lock().unwrap() }

static RAW_LAST: AtomicUsize = AtomicUsize::new(0);
static RAW_FREE_N: AtomicUsize = AtomicUsize::new(0);
static FREE_A: AtomicUsize = AtomicUsize::new(0);
static FREE_B: AtomicUsize = AtomicUsize::new(0);
static FREE_C: AtomicUsize = AtomicUsize::new(0);
static SUB_LAST_SIZE: AtomicUsize = AtomicUsize::new(0);
static SUB_LAST_ARG: AtomicI32 = AtomicI32::new(0);
static SUB_CALLS: AtomicUsize = AtomicUsize::new(0);
static SC_CALLS: AtomicUsize = AtomicUsize::new(0);
static POOL_REL: AtomicUsize = AtomicUsize::new(0);

fn blk(v: usize) -> *mut u8 { v as *mut u8 }
fn raw_ok(size: u32) -> *mut u8 { RAW_LAST.store(size as usize, Ordering::SeqCst); blk(0x5000) }
fn raw_free(_p: *mut u8) { RAW_FREE_N.fetch_add(1, Ordering::SeqCst); }
fn raw_free_a(_p: *mut u8) { FREE_A.fetch_add(1, Ordering::SeqCst); }
fn raw_free_b(_p: *mut u8) { FREE_B.fetch_add(1, Ordering::SeqCst); }
fn raw_free_c(_p: *mut u8) { FREE_C.fetch_add(1, Ordering::SeqCst); }
fn sub_ok(_h: &mut SubHeap, size: u32, arg: i32) -> *mut u8 {
    SUB_LAST_SIZE.store(size as usize, Ordering::SeqCst);
    SUB_LAST_ARG.store(arg, Ordering::SeqCst);
    SUB_CALLS.fetch_add(1, Ordering::SeqCst);
    blk(0x6000)
}
fn sub_fail(_h: &mut SubHeap, size: u32, arg: i32) -> *mut u8 {
    SUB_LAST_SIZE.store(size as usize, Ordering::SeqCst);
    SUB_LAST_ARG.store(arg, Ordering::SeqCst);
    SUB_CALLS.fetch_add(1, Ordering::SeqCst);
    ptr::null_mut()
}
fn sc_ok(_h: &mut SizeClassHeap) -> *mut u8 { SC_CALLS.fetch_add(1, Ordering::SeqCst); blk(0x7000) }
fn hook_flag_true(_m: &mut HeapManager, _h: usize, v: i32, flag: &mut bool) -> i32 { *flag = true; v + 1 }

fn active_mgr() -> HeapManager {
    let mut m = HeapManager { active: true, ..Default::default() };
    m.default_heap = Some(SubHeap::default());
    m
}

#[test]
fn alloc_inactive_raw_unchanged() {
    let _g = guard();
    let mut m = HeapManager::default();
    m.default_heap = Some(SubHeap::default());
    let r = m.alloc(13, 0, raw_ok, |_| ptr::null_mut(), sub_fail, |_, _, v, _| v);
    assert_eq!(RAW_LAST.load(Ordering::SeqCst), 13);
    assert_eq!(r, blk(0x5000));
}

#[test]
fn alloc_no_default_raw_unchanged() {
    let _g = guard();
    let mut m = HeapManager { active: true, ..Default::default() };
    let r = m.alloc(100, 0, raw_ok, |_| ptr::null_mut(), sub_fail, |_, _, v, _| v);
    assert_eq!(RAW_LAST.load(Ordering::SeqCst), 100);
    assert_eq!(r, blk(0x5000));
}

#[test]
fn alloc_alignment() {
    let _g = guard();
    for (input, expect) in [(0u32, 8usize), (8, 8), (9, 12), (13, 16), (16, 16)] {
        SUB_CALLS.store(0, Ordering::SeqCst);
        let mut m = active_mgr();
        let r = m.alloc(input, 0, raw_ok, |_| ptr::null_mut(), sub_ok, |_, _, v, _| v);
        assert_eq!(r, blk(0x6000));
        assert_eq!(SUB_LAST_SIZE.load(Ordering::SeqCst), expect, "input {input}");
        assert_eq!(SUB_LAST_ARG.load(Ordering::SeqCst), 0);
    }
}

#[test]
fn alloc_size_class_hit() {
    let _g = guard();
    SC_CALLS.store(0, Ordering::SeqCst);
    SUB_CALLS.store(0, Ordering::SeqCst);
    let mut m = active_mgr();
    m.size_class_enabled = true;
    m.size_class_heaps = (0..129).map(|_| None).collect();
    m.size_class_heaps[128] = Some(SizeClassHeap::default()); // 0x200 >> 2
    let r = m.alloc(0x200, 0, raw_ok, sc_ok, sub_fail, |_, _, v, _| v);
    assert_eq!(r, blk(0x7000));
    assert_eq!(SC_CALLS.load(Ordering::SeqCst), 1);
    assert_eq!(SUB_CALLS.load(Ordering::SeqCst), 0);
}

#[test]
fn alloc_size_class_skipped_over_limit() {
    let _g = guard();
    SC_CALLS.store(0, Ordering::SeqCst);
    let mut m = active_mgr();
    m.size_class_enabled = true;
    m.size_class_heaps = (0..200).map(|_| Some(SizeClassHeap::default())).collect();
    let r = m.alloc(0x204, 0, raw_ok, sc_ok, sub_ok, |_, _, v, _| v);
    assert_eq!(r, blk(0x6000));
    assert_eq!(SC_CALLS.load(Ordering::SeqCst), 0);
}

#[test]
fn alloc_thread_fail_then_default_then_raw() {
    let _g = guard();
    SUB_CALLS.store(0, Ordering::SeqCst);
    let mut m = active_mgr();
    m.thread_heaps[3] = Some(SubHeap::default());
    // 両 heap 失敗 -> フック flag=true -> raw(aligned) 成功。
    let r = m.alloc(20, 3, raw_ok, |_| ptr::null_mut(), sub_fail, hook_flag_true);
    assert_eq!(r, blk(0x5000));
    assert_eq!(SUB_CALLS.load(Ordering::SeqCst), 2); // thread + default 再試行
    assert_eq!(RAW_LAST.load(Ordering::SeqCst), 20);
}

#[test]
fn free_null_noop() {
    let _g = guard();
    RAW_FREE_N.store(0, Ordering::SeqCst);
    let mut m = active_mgr();
    m.free(ptr::null_mut(), raw_free_a, |_, _| false, |_, _| {}, |_, _| None, |_, _, _| {});
    assert_eq!(FREE_A.load(Ordering::SeqCst), 0);
}

#[test]
fn free_inactive_raw() {
    let _g = guard();
    FREE_B.store(0, Ordering::SeqCst);
    let mut m = HeapManager::default();
    m.default_heap = Some(SubHeap::default());
    m.free(blk(0x9000), raw_free_b, |_, _| false, |_, _| {}, |_, _| None, |_, _, _| {});
    assert_eq!(FREE_B.load(Ordering::SeqCst), 1);
}

#[test]
fn free_pool_hit() {
    let _g = guard();
    FREE_C.store(0, Ordering::SeqCst);
    POOL_REL.store(0, Ordering::SeqCst);
    let mut m = active_mgr();
    let p = blk(0xAB00_1000); // >>24 = 0xAB
    m.pools[0xAB] = Some(Pool::default());
    m.free(p, raw_free_c, |_, _| true, |_, _| { POOL_REL.fetch_add(1, Ordering::SeqCst); }, |_, _| None, |_, _, _| {});
    assert_eq!(POOL_REL.load(Ordering::SeqCst), 1);
    assert_eq!(FREE_C.load(Ordering::SeqCst), 0);
}

#[test]
fn free_no_heap_raw() {
    let _g = guard();
    RAW_FREE_N.store(0, Ordering::SeqCst);
    let mut m = active_mgr();
    m.free(blk(0x9000), raw_free, |_, _| false, |_, _| {}, |_, _| None, |_, _, _| {});
    assert_eq!(RAW_FREE_N.load(Ordering::SeqCst), 1);
}

