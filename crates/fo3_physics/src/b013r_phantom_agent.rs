//! 幽霊型エージェントの振り分け補助（B013 残り分）。
//!
//! 選択子が特定値のときだけ対象へ振り分け、最後に第一対象の後処理を呼ぶ処理、
//! 振り分け先の第四スロットへ委譲する処理、仮想第一スロットへ委譲する処理を置く。

/// 振り分け対象が備える操作のシーム。
pub trait PhantomDispatchTarget {
    /// 順序付きペアで振り分ける。
    fn dispatch_pair(&mut self, first: i32, second: i32);
    /// 後処理（引数 1 で呼ばれる）。
    fn finish(&mut self, value: i32);
}

/// 振り分け先オブジェクトのシーム（第四スロット）。
pub trait FourthSlotDispatch {
    /// 第四スロットを呼ぶ。
    fn call_slot4(&mut self, first: i32, second: i32) -> i32;
}

/// 仮想第一スロットを持つオブジェクトのシーム。
pub trait FirstSlotObject {
    /// 第一スロットを呼ぶ。
    fn call_slot1(&mut self, first: i32, second: i32) -> i32;
}

/// 振り分け選択子の値。
pub const DISPATCH_SELECTOR: i32 = 0x1d;

/// 選択子が `0x1d` の対象だけへ振り分け、最後に第一対象の後処理を呼ぶ。
///
/// 評価順序: 第一選択子の判定と振り分け、第二選択子の判定と振り分け
/// （引数は入れ替え）、後処理の順。
pub fn dispatch_by_selectors(
    selector_a: i32,
    selector_b: i32,
    first: &mut dyn PhantomDispatchTarget,
    second: &mut dyn PhantomDispatchTarget,
    arg_a: i32,
    arg_b: i32,
) {
    if selector_a == DISPATCH_SELECTOR {
        first.dispatch_pair(arg_a, arg_b);
    }
    if selector_b == DISPATCH_SELECTOR {
        second.dispatch_pair(arg_b, arg_a);
    }
    first.finish(1);
}

/// 振り分け先の第四スロットへ委譲する（第三引数は使わない）。
pub fn dispatch_to_slot4(
    dispatch: &mut dyn FourthSlotDispatch,
    first: i32,
    second: i32,
) -> i32 {
    dispatch.call_slot4(first, second)
}

/// オブジェクトの仮想第一スロットへ委譲する（第三引数は使わない）。
pub fn call_first_virtual_slot(obj: &mut dyn FirstSlotObject, a1: i32, a2: i32) -> i32 {
    obj.call_slot1(a1, a2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    struct Rec {
        log: RefCell<Vec<String>>,
    }
    impl PhantomDispatchTarget for Rec {
        fn dispatch_pair(&mut self, a: i32, b: i32) {
            self.log.borrow_mut().push(format!("d{a},{b}"));
        }
        fn finish(&mut self, v: i32) {
            self.log.borrow_mut().push(format!("f{v}"));
        }
    }

    #[test]
    fn selector_dispatch_order() {
        let mut a = Rec { log: RefCell::new(vec![]) };
        let mut b = Rec { log: RefCell::new(vec![]) };
        dispatch_by_selectors(0x1d, 0x1d, &mut a, &mut b, 7, 9);
        assert_eq!(*a.log.borrow(), vec!["d7,9", "f1"]);
        assert_eq!(*b.log.borrow(), vec!["d9,7"]);
        let mut a2 = Rec { log: RefCell::new(vec![]) };
        let mut b2 = Rec { log: RefCell::new(vec![]) };
        dispatch_by_selectors(3, 4, &mut a2, &mut b2, 7, 9);
        assert_eq!(*a2.log.borrow(), vec!["f1"]);
        assert!(b2.log.borrow().is_empty());
    }

    struct S4;
    impl FourthSlotDispatch for S4 {
        fn call_slot4(&mut self, a: i32, b: i32) -> i32 {
            a * 10 + b
        }
    }
    struct S1;
    impl FirstSlotObject for S1 {
        fn call_slot1(&mut self, a: i32, b: i32) -> i32 {
            a - b
        }
    }

    #[test]
    fn slot_delegations() {
        assert_eq!(dispatch_to_slot4(&mut S4, 4, 2), 42);
        assert_eq!(call_first_virtual_slot(&mut S1, 9, 5), 4);
    }
}
