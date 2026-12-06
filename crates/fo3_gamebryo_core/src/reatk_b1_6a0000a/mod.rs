//! Draft modules for the small-body band (under 50 body lines) of the
//! 0x006a0000 block, category B re-attack wave B1-3a.
//! Each function mirrors the computation trace of its original body:
//! condition evaluation order, iteration order, assignment/call order,
//! side effects and constants. Unidentified callees, constants and
//! globals are exposed as named seams (closure / value parameters).

pub mod m01;
pub mod m02;
pub mod m03;
pub mod m04;
pub mod m05;
pub mod m06;
pub mod m07;
pub mod m08;
pub mod m09;

/// Shared event log used by seam closures in tests and drafts.
pub type Events = Vec<String>;

pub fn ev(events: &mut Events, text: &str) {
    events.push(text.to_string());
}
