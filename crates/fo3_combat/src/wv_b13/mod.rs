//! Drafts for canon block f3blk_007c0000 (projectile / combat-procedure area).
//! Pointer and vtable seams are modelled as value state plus a call log:
//! fields keep their canon offsets in the names, seam calls are recorded in
//! order in `Log`, and seam return values are supplied as plain values.

/// Ordered record of seam (callee) invocations, in canon call order.
#[derive(Default, Debug, PartialEq)]
pub struct Log(pub Vec<&'static str>);
impl Log {
    pub fn rec(&mut self, what: &'static str) {
        self.0.push(what);
    }
}

pub mod a;
pub mod b;
pub mod c;
pub mod d;
pub mod e;
pub mod f;
pub mod g;
pub mod h;
pub mod i;
pub mod j;
pub mod k;
pub mod l;
pub mod m;
pub mod n;
pub mod o;
pub mod p;
pub mod q;
pub mod r;
pub mod s;
pub mod t;
pub mod u;
pub mod v;
pub mod w;
pub mod x;
pub mod y;
pub mod z;
pub mod aa;
pub mod ab;
pub mod ac;
pub mod ad;
pub mod ae;
pub mod af;
pub mod ag;
pub mod ah;
pub mod ai;
pub mod aj;
pub mod ak;
pub mod al;
pub mod am;
pub mod an;
pub mod ao;
pub mod ap;
pub mod aq;
pub mod ar;
pub mod av;
pub mod at;
pub mod au;
