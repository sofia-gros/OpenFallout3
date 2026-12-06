//! グローバルカウンタの減算と通知呼び出しのモデル。
//!
//! 各本体は共有カウンタから引数を引いた後 (32 ビット符号付きの
//! 回り込みあり)、通知先を本体ごとの定数ペアで呼ぶ。減算が先で、
//! 通知はその後に 1 回だけ行われる。

/// 減算後に呼ばれる通知先のシグネチャ。引数は本体ごとの定数ペアである。
pub type SubtractNotifyFn = fn(i32, i32);

/// 共有カウンタを保持するグローバル状態。
#[derive(Debug, Clone, Copy, Default)]
pub struct SubtractCounterGlobals {
    /// 減算対象のカウンタ。
    pub counter: i32,
}

/// カウンタ (アドレス 0x1175a68) から amount を引き、通知先を (3, 0) で呼ぶ。
pub fn subtract_from_counter_at_0x1175a68_and_notify(globals: &mut SubtractCounterGlobals, amount: i32, notify: SubtractNotifyFn) {
    globals.counter = globals.counter.wrapping_sub(amount);
    notify(3, 0);
}

/// カウンタ (アドレス 0x1175a78) から amount を引き、通知先を (0, 0) で呼ぶ。
pub fn subtract_from_counter_at_0x1175a78_and_notify(globals: &mut SubtractCounterGlobals, amount: i32, notify: SubtractNotifyFn) {
    globals.counter = globals.counter.wrapping_sub(amount);
    notify(0, 0);
}

/// カウンタ (アドレス 0x1175a90) から amount を引き、通知先を (255, 0) で呼ぶ。
pub fn subtract_from_counter_at_0x1175a90_and_notify(globals: &mut SubtractCounterGlobals, amount: i32, notify: SubtractNotifyFn) {
    globals.counter = globals.counter.wrapping_sub(amount);
    notify(255, 0);
}

#[cfg(test)]
#[allow(dead_code)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicI32, Ordering};
    static SEEN_A: AtomicI32 = AtomicI32::new(0);
    static SEEN_B: AtomicI32 = AtomicI32::new(0);
    fn record(a: i32, b: i32) { SEEN_A.store(a, Ordering::SeqCst); SEEN_B.store(b, Ordering::SeqCst); }
    #[test]
    fn subtract_from_counter_at_0x1175a68_and_notify_behavior() {
        let mut g = SubtractCounterGlobals { counter: 100 };
        subtract_from_counter_at_0x1175a68_and_notify(&mut g, 30, record);
        assert_eq!(g.counter, 70);
        assert_eq!(SEEN_A.load(Ordering::SeqCst), 3);
        assert_eq!(SEEN_B.load(Ordering::SeqCst), 0);
    }
    #[test]
    fn subtract_from_counter_at_0x1175a78_and_notify_behavior() {
        let mut g = SubtractCounterGlobals { counter: 100 };
        subtract_from_counter_at_0x1175a78_and_notify(&mut g, 30, record);
        assert_eq!(g.counter, 70);
        assert_eq!(SEEN_A.load(Ordering::SeqCst), 0);
        assert_eq!(SEEN_B.load(Ordering::SeqCst), 0);
    }
    #[test]
    fn subtract_from_counter_at_0x1175a90_and_notify_behavior() {
        let mut g = SubtractCounterGlobals { counter: 100 };
        subtract_from_counter_at_0x1175a90_and_notify(&mut g, 30, record);
        assert_eq!(g.counter, 70);
        assert_eq!(SEEN_A.load(Ordering::SeqCst), 255);
        assert_eq!(SEEN_B.load(Ordering::SeqCst), 0);
    }
}
