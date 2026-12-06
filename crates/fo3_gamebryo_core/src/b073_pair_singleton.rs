//! B073: 対呼出クリーンアップ・単独保持の解放・登録結果の格納の下書き。
//!
//! 外部呼出はシーム（トレイト／クロージャ）として明示し、中核の呼出順序・
//! 条件評価・代入順序は台帳要素トレース通りに実装する。

/// 対で呼ばれる二つの後始末処理を持つ対象。
pub trait PairCleanup {
    /// 先に呼ばれる後始末。
    fn cleanup_first(&mut self);
    /// 後で呼ばれる後始末。
    fn cleanup_second(&mut self);
}

/// 対象へ第一の後始末、続いて第二の後始末を同じ対象に対して順に呼ぶ。
pub fn run_pair_cleanup<T: PairCleanup>(target: &mut T) {
    target.cleanup_first();
    target.cleanup_second();
}

/// 対呼出クリーンアップその1（第一→第二の順）。
pub fn pair_cleanup_1<T: PairCleanup>(target: &mut T) {
    run_pair_cleanup(target);
}
/// 対呼出クリーンアップその2（第一→第二の順）。
pub fn pair_cleanup_2<T: PairCleanup>(target: &mut T) {
    run_pair_cleanup(target);
}
/// 対呼出クリーンアップその3（第一→第二の順）。
pub fn pair_cleanup_3<T: PairCleanup>(target: &mut T) {
    run_pair_cleanup(target);
}
/// 対呼出クリーンアップその4（第一→第二の順）。
pub fn pair_cleanup_4<T: PairCleanup>(target: &mut T) {
    run_pair_cleanup(target);
}
/// 対呼出クリーンアップその5（第一→第二の順）。
pub fn pair_cleanup_5<T: PairCleanup>(target: &mut T) {
    run_pair_cleanup(target);
}

/// 参照カウント式の減算操作を持つ保持対象。
pub trait Decrement {
    /// 保持を一つ減らす。
    fn decrement(&mut self);
}

/// 単独保持スロットの解放。保持がある場合だけ減算し、その後に必ず
/// スロットを空にする。保持が無ければ何もしない。
pub fn release_singleton<T: Decrement>(slot: &mut Option<T>) {
    if let Some(held) = slot.as_mut() {
        held.decrement();
    }
    *slot = None;
}

/// 単独保持の解放その1。
pub fn release_singleton_1<T: Decrement>(slot: &mut Option<T>) {
    release_singleton(slot);
}
/// 単独保持の解放その2。
pub fn release_singleton_2<T: Decrement>(slot: &mut Option<T>) {
    release_singleton(slot);
}
/// 単独保持の解放その3。
pub fn release_singleton_3<T: Decrement>(slot: &mut Option<T>) {
    release_singleton(slot);
}
/// 単独保持の解放その4。
pub fn release_singleton_4<T: Decrement>(slot: &mut Option<T>) {
    release_singleton(slot);
}
/// 単独保持の解放その5。
pub fn release_singleton_5<T: Decrement>(slot: &mut Option<T>) {
    release_singleton(slot);
}
/// 単独保持の解放その6。
pub fn release_singleton_6<T: Decrement>(slot: &mut Option<T>) {
    release_singleton(slot);
}

/// 登録呼出の結果をスロットへ格納する。登録呼出は一度だけ評価され、
/// その戻り値がそのまま代入される。
pub fn store_registration<S>(slot: &mut Option<S>, register: impl FnOnce() -> S) {
    *slot = Some(register());
}

/// 登録結果の格納その1。
pub fn store_registration_1<S>(slot: &mut Option<S>, register: impl FnOnce() -> S) {
    store_registration(slot, register);
}
/// 登録結果の格納その2。
pub fn store_registration_2<S>(slot: &mut Option<S>, register: impl FnOnce() -> S) {
    store_registration(slot, register);
}
/// 登録結果の格納その3。
pub fn store_registration_3<S>(slot: &mut Option<S>, register: impl FnOnce() -> S) {
    store_registration(slot, register);
}
/// 登録結果の格納その4。
pub fn store_registration_4<S>(slot: &mut Option<S>, register: impl FnOnce() -> S) {
    store_registration(slot, register);
}
/// 登録結果の格納その5。
pub fn store_registration_5<S>(slot: &mut Option<S>, register: impl FnOnce() -> S) {
    store_registration(slot, register);
}
/// 登録結果の格納その6。
pub fn store_registration_6<S>(slot: &mut Option<S>, register: impl FnOnce() -> S) {
    store_registration(slot, register);
}
/// 登録結果の格納その7。
pub fn store_registration_7<S>(slot: &mut Option<S>, register: impl FnOnce() -> S) {
    store_registration(slot, register);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    struct Rec {
        log: RefCell<Vec<&'static str>>,
    }
    impl PairCleanup for Rec {
        fn cleanup_first(&mut self) {
            self.log.borrow_mut().push("first");
        }
        fn cleanup_second(&mut self) {
            self.log.borrow_mut().push("second");
        }
    }

    #[test]
    fn pair_cleanup_order_is_first_then_second() {
        let mut rec = Rec { log: RefCell::new(Vec::new()) };
        pair_cleanup_1(&mut rec);
        pair_cleanup_5(&mut rec);
        assert_eq!(*rec.log.borrow(), vec!["first", "second", "first", "second"]);
    }

    struct Counted {
        decs: std::rc::Rc<std::cell::Cell<u32>>,
    }
    impl Decrement for Counted {
        fn decrement(&mut self) {
            self.decs.set(self.decs.get() + 1);
        }
    }

    #[test]
    fn release_singleton_decrements_once_then_clears() {
        let counter = std::rc::Rc::new(std::cell::Cell::new(0));
        let mut slot = Some(Counted { decs: counter.clone() });
        release_singleton_3(&mut slot);
        assert!(slot.is_none());
        assert_eq!(counter.get(), 1);
    }

    #[test]
    fn release_singleton_empty_does_nothing() {
        let mut slot: Option<Counted> = None;
        release_singleton_6(&mut slot);
        assert!(slot.is_none());
    }

    #[test]
    fn store_registration_stores_produced_value() {
        let mut slot: Option<u32> = None;
        store_registration_7(&mut slot, || 41 + 1);
        assert_eq!(slot, Some(42));
        store_registration_1(&mut slot, || 7);
        assert_eq!(slot, Some(7));
    }
}
