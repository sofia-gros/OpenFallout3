// Tests written from the ledger traces / binary traces BEFORE implementation.
//
// Trace 00600960: mov [this+4], 0x00DC4DC0; ret. Only the +4 field changes.
// Trace 00766020: if member(+0x60)==0 -> return 0 (no call); else tail-call
//   member vtable slot +0x278 and return its result unchanged, exactly once.
// Trace 006cd570: if global log object==0 -> nothing; else forward the same
//   format and the same argument list to its write method, exactly once.

use fo3_esm::forwarded_member_getter::{ForwardOwner, ForwardTarget};
use std::cell::Cell;

struct MockTarget {
    calls: Cell<usize>,
    result: usize,
}
impl ForwardTarget for MockTarget {
    fn invoke_slot_278(&self) -> usize {
        self.calls.set(self.calls.get() + 1);
        self.result
    }
}

#[test]
fn getter_returns_zero_and_never_calls_when_member_absent() {
    let owner = ForwardOwner { member: None };
    assert_eq!(owner.forwarded_value(), 0);
}

#[test]
fn getter_returns_slot_result_unchanged_and_calls_once() {
    let mock = MockTarget { calls: Cell::new(0), result: 0x00AB_CDEF };
    let owner = ForwardOwner { member: Some(&mock) };
    assert_eq!(owner.forwarded_value(), 0x00AB_CDEF);
    assert_eq!(mock.calls.get(), 1);
}

#[test]
fn getter_propagates_zero_result_from_slot() {
    let mock = MockTarget { calls: Cell::new(0), result: 0 };
    let owner = ForwardOwner { member: Some(&mock) };
    assert_eq!(owner.forwarded_value(), 0);
    assert_eq!(mock.calls.get(), 1);
}

