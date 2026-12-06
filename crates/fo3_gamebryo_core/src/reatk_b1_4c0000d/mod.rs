//! Wave B1-4d draft crate (200-499 line band of the category-B holds).
//! Integration is done by the finisher lane; see PLACEMENT.md.
pub mod m01;
pub mod m02;
pub mod m03;
pub mod m04;
pub mod m05;
pub mod m06;
pub mod m07;
pub mod m08;

/// Shared event log: every seam call is recorded in call order.
pub type Ev = Vec<String>;
pub fn push(ev: &mut Ev, s: String) { ev.push(s); }
