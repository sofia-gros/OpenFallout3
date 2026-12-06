//! Trace-derived expectations, written from the recovered
//! canon bodies before the port implementation.
//! - Type predicate (0054a930): type byte 0x2A -> flags&1 as
//!   i32; any other type byte -> -1.
//! - Lazy getter (004487d0): cached slot non-null -> returned
//!   without calling the ensure helper; null + helper true ->
//!   the slot value is returned; null + helper false -> None.
//! - State copy (00454480): load(self), load(other), then
//!   merge, in that exact order.
//! - Gated build (004547d0): gate bit ((field08 >> 14) as
//!   u8) & 1 set -> nothing happens. Clear -> size global set
//!   to 0x18 first, allocate 0x18, field stores in canon
//!   order, mask 0x30032FE0 applied to field08 only when
//!   kind != 1, table word read at byte offset kind*12, then
//!   the virtual slot call runs last.
//! - Dynamic cast (00c0050a): null input -> null output and
//!   the delegate is never invoked.

use fo3_esm::explicit_callees::*;
use std::cell::RefCell;
use std::rc::Rc;

#[test]
fn predicate_matching_type_returns_flag_bit() {
    let v = TypeFlagged { type_tag: 0x2A, flags: 0xFE };
    assert_eq!(type_flag_predicate(&v), 0);
    let v = TypeFlagged { type_tag: 0x2A, flags: 0xFF };
    assert_eq!(type_flag_predicate(&v), 1);
}

#[test]
fn predicate_other_type_returns_minus_one() {
    let v = TypeFlagged { type_tag: 0x29, flags: 0xFF };
    assert_eq!(type_flag_predicate(&v), -1);
    let v = TypeFlagged { type_tag: 0, flags: 0 };
    assert_eq!(type_flag_predicate(&v), -1);
}

#[test]
fn lazy_getter_cached_skips_ensure() {
    let owner = LazySlot { cached: Some(7) };
    let called = Rc::new(RefCell::new(false));
    let c = called.clone();
    let got = lazy_cached_or_ensure(&owner, &mut || {
        *c.borrow_mut() = true;
        true
    });
    assert_eq!(got, Some(7));
    assert!(!*called.borrow());
}

#[test]
fn lazy_getter_ensure_false_returns_none() {
    let owner: LazySlot<u32> = LazySlot { cached: None };
    let got = lazy_cached_or_ensure(&owner, &mut || false);
    assert_eq!(got, None);
}

#[test]
fn lazy_getter_ensure_true_returns_slot_as_is() {
    // Canon returns the slot field itself once the helper
    // reports success; a helper seam that does not fill the
    // slot leaves the result None. The port invents nothing.
    let owner: LazySlot<u32> = LazySlot { cached: None };
    let got = lazy_cached_or_ensure(&owner, &mut || true);
    assert_eq!(got, None);
}

#[test]
fn state_copy_order_is_load_self_load_other_merge() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let l1 = log.clone();
    let l2 = log.clone();
    let mut ops = StateCopyOps {
        load: Box::new(move |which| l1.borrow_mut().push(which)),
        merge: Box::new(move || l2.borrow_mut().push("merge")),
    };
    copy_state_via_temps(&mut ops);
    assert_eq!(*log.borrow(), vec!["self", "other", "merge"]);
}

#[test]
fn gated_build_blocked_when_gate_bit_set() {
    let mut env = BuildEnv::default();
    let mut virt = false;
    let owner = GatedOwner { kind: 1, field08: 0x4000, field0c: 9 };
    gated_build(&owner, &mut env, &[0; 64], &mut || 0, &mut || virt = true);
    assert_eq!(env.allocated_size, None);
    assert_eq!(env.stored_size_global, None);
    assert!(!virt);
}

#[test]
fn gated_build_kind_one_keeps_value_unmasked() {
    let mut env = BuildEnv::default();
    let mut virt = false;
    // Bit 14 clear, other bits set; kind == 1: no mask.
    let owner = GatedOwner { kind: 1, field08: 0xFFFF_BFFF, field0c: 3 };
    let mut table = [0u32; 64];
    table[3] = 0x1111_2222;
    gated_build(&owner, &mut env, &table, &mut || 0x1234, &mut || virt = true);
    assert_eq!(env.stored_size_global, Some(0x18));
    assert_eq!(env.allocated_size, Some(0x18));
    let d = env.data.expect("data built");
    assert_eq!(d.field08, 0xFFFF_BFFF);
    // Table word at byte offset kind*12 = element index 3.
    assert_eq!(d.field00, 0x1111_2222);
    assert_eq!(d.field0c, 3);
    assert_eq!(d.field04, 0);
    assert_eq!(d.field10, 0);
    assert_eq!(d.field14, 0x1234);
    assert_eq!(d.field16, 0);
    assert!(virt);
}

#[test]
fn gated_build_other_kind_masks_value() {
    let mut env = BuildEnv::default();
    let mut virt = false;
    let owner = GatedOwner { kind: 2, field08: 0xFFFF_BFFF, field0c: 0 };
    let mut table = [0u32; 64];
    table[6] = 0xABCD;
    gated_build(&owner, &mut env, &table, &mut || 0, &mut || virt = true);
    let d = env.data.expect("data built");
    assert_eq!(d.field08, 0xFFFF_BFFF & 0x3003_2FE0);
    assert_eq!(d.field00, 0xABCD);
    assert!(virt);
}

#[test]
fn dynamic_cast_null_input_returns_none_without_delegate() {
    let called = Rc::new(RefCell::new(false));
    let c = called.clone();
    let got = dynamic_cast_seam(None, &mut |_| {
        *c.borrow_mut() = true;
        Some(1usize)
    });
    assert_eq!(got, None);
    assert!(!*called.borrow());
}
