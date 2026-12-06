// Tests written from the ledger traces / binary traces BEFORE implementation.
//
// Trace 00600960: mov [this+4], 0x00DC4DC0; ret. Only the +4 field changes.
// Trace 00766020: if member(+0x60)==0 -> return 0 (no call); else tail-call
//   member vtable slot +0x278 and return its result unchanged, exactly once.
// Trace 006cd570: if global log object==0 -> nothing; else forward the same
//   format and the same argument list to its write method, exactly once.

use fo3_gamebryo_core::debug_log_forward::{debug_log, LogArg, LogSink};
use fo3_gamebryo_core::element_table_reset::ContainerElement;
use std::cell::Cell;

#[test]
fn reset_writes_shared_table_constant_at_offset4() {
    let mut e = ContainerElement { head: 0xAABB_CCDD, secondary_table: 0 };
    e.reset_secondary_table();
    assert_eq!(e.secondary_table, 0x00DC_4DC0);
}

#[test]
fn reset_leaves_other_fields_untouched() {
    let mut e = ContainerElement { head: 0x1122_3344, secondary_table: 0x7777 };
    e.reset_secondary_table();
    assert_eq!(e.head, 0x1122_3344);
}

#[test]
fn reset_is_idempotent() {
    let mut e = ContainerElement { head: 7, secondary_table: 1 };
    e.reset_secondary_table();
    e.reset_secondary_table();
    assert_eq!(e.secondary_table, 0x00DC_4DC0);
    assert_eq!(e.head, 7);
}

struct RecordingSink {
    calls: Cell<usize>,
    last_format: std::cell::RefCell<String>,
    last_args: std::cell::RefCell<Vec<LogArg>>,
}
impl LogSink for RecordingSink {
    fn write_formatted(&self, format: &str, args: &[LogArg]) {
        self.calls.set(self.calls.get() + 1);
        *self.last_format.borrow_mut() = format.to_string();
        *self.last_args.borrow_mut() = args.to_vec();
    }
}

#[test]
fn log_does_nothing_when_sink_absent() {
    // Must simply return without panicking; nothing observable happens.
    debug_log(None, "value=%d", &[LogArg::U32(3)]);
}

#[test]
fn log_forwards_format_and_args_unchanged_once() {
    let sink = RecordingSink {
        calls: Cell::new(0),
        last_format: std::cell::RefCell::new(String::new()),
        last_args: std::cell::RefCell::new(Vec::new()),
    };
    let args = [LogArg::U32(42), LogArg::Ptr(0x1000), LogArg::F64(1.5)];
    debug_log(Some(&sink), "x=%d p=%p f=%f", &args);
    assert_eq!(sink.calls.get(), 1);
    assert_eq!(sink.last_format.borrow().as_str(), "x=%d p=%p f=%f");
    assert_eq!(sink.last_args.borrow().as_slice(), args.as_slice());
}

#[test]
fn log_forwards_empty_args() {
    let sink = RecordingSink {
        calls: Cell::new(0),
        last_format: std::cell::RefCell::new(String::new()),
        last_args: std::cell::RefCell::new(Vec::new()),
    };
    debug_log(Some(&sink), "plain", &[]);
    assert_eq!(sink.calls.get(), 1);
    assert!(sink.last_args.borrow().is_empty());
}
