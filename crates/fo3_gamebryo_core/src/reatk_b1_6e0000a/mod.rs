//! Drafts for the <=99-line band of f3blk_006e0000_o2.cpp (wave B1-5a).
//! Pointers are modelled as u32 identifiers (0 = null). Callees whose
//! identity or constants are not established are named seams (closures).
//! Every observable call/write is recorded in order into a `Log`.

pub type Log = Vec<String>;

pub fn e(log: &mut Log, s: String) {
    log.push(s);
}

pub mod m01;
pub mod m02;
pub mod m03;
pub mod m04;
pub mod m05;
pub mod m06;
pub mod m07;
pub mod m08;
pub mod m09;
