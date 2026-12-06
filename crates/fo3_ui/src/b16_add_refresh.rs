//! The add-to-member-then-refresh family: each body forwards its
//! argument to the embedded member's add operation, then runs the
//! owner's refresh operation, in that order. Each canon body has its
//! own pair of callees, so each gets its own wrapper.

/// Canon: add the pointer to the member list, then refresh (pair A).
pub fn add_ptr_then_refresh_a<A: FnMut(usize), R: FnMut()>(value: usize, mut add: A, mut refresh: R) {
    add(value);
    refresh();
}

/// Canon: add the pointer to the member list, then refresh (pair B).
pub fn add_ptr_then_refresh_b<A: FnMut(usize), R: FnMut()>(value: usize, mut add: A, mut refresh: R) {
    add(value);
    refresh();
}

/// Canon: add the pointer to the member list, then refresh (pair C).
pub fn add_ptr_then_refresh_c<A: FnMut(usize), R: FnMut()>(value: usize, mut add: A, mut refresh: R) {
    add(value);
    refresh();
}

/// Canon: add the pointer to the member list, then refresh (pair D).
pub fn add_ptr_then_refresh_d<A: FnMut(usize), R: FnMut()>(value: usize, mut add: A, mut refresh: R) {
    add(value);
    refresh();
}

/// Canon: add the integer to the member, then refresh (pair E).
pub fn add_int_then_refresh_e<A: FnMut(i32), R: FnMut()>(value: i32, mut add: A, mut refresh: R) {
    add(value);
    refresh();
}

/// Canon: add the integer to the member, then refresh (pair F).
pub fn add_int_then_refresh_f<A: FnMut(i32), R: FnMut()>(value: i32, mut add: A, mut refresh: R) {
    add(value);
    refresh();
}

/// Canon: add the integer to the entry, then refresh (pair G).
pub fn add_int_then_refresh_g<A: FnMut(i32), R: FnMut()>(value: i32, mut add: A, mut refresh: R) {
    add(value);
    refresh();
}

/// Canon: message 32 runs the reset operation and returns true; any
/// other message returns false.
pub fn handle_reset_message<F: FnMut()>(message: u32, mut reset: F) -> bool {
    if message == 32 {
        reset();
        return true;
    }
    false
}

/// Canon: kind 0x20 runs the action operation and reports success; any
/// other kind reports failure without calling it.
pub fn handle_action_kind<F: FnMut()>(kind: i32, mut action: F) -> bool {
    let mut ok = false;
    if kind == 0x20 {
        action();
        ok = true;
    }
    ok
}

/// Canon: when the predicate operation returns false, run the fallback
/// operation.
pub fn run_fallback_when_predicate_false<P: FnMut() -> u8, F: FnMut()>(mut predicate: P, mut fallback: F) {
    if predicate() == 0 {
        fallback();
    }
}

/// Canon: insert the item into both owned lists, first list first,
/// each with the zero flag argument.
pub fn insert_into_both_lists<F: FnMut(usize, i32), G: FnMut(usize, i32)>(
    item: usize,
    mut first: F,
    mut second: G,
) {
    first(item, 0);
    second(item, 0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn add_then_refresh_order() {
        let log = RefCell::new(Vec::new());
        add_ptr_then_refresh_a(9, |v| log.borrow_mut().push(v as i32), || log.borrow_mut().push(-1));
        add_int_then_refresh_e(5, |v| log.borrow_mut().push(v), || log.borrow_mut().push(-2));
        assert_eq!(*log.borrow(), vec![9, -1, 5, -2]);
    }

    #[test]
    fn message_and_kind_gates() {
        let mut ran = 0;
        assert!(handle_reset_message(32, || ran += 1));
        assert!(!handle_reset_message(31, || ran += 1));
        assert_eq!(ran, 1);
        assert!(handle_action_kind(0x20, || ran += 1));
        assert!(!handle_action_kind(0x21, || ran += 1));
        assert_eq!(ran, 2);
        run_fallback_when_predicate_false(|| 0, || ran += 1);
        run_fallback_when_predicate_false(|| 1, || ran += 1);
        assert_eq!(ran, 3);
    }

    #[test]
    fn insert_both_order() {
        let log = RefCell::new(Vec::new());
        insert_into_both_lists(7, |v, f| log.borrow_mut().push((1, v, f)), |v, f| log.borrow_mut().push((2, v, f)));
        assert_eq!(*log.borrow(), vec![(1, 7, 0), (2, 7, 0)]);
    }
}
