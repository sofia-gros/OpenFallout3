//! Negate-and-swap wrapper family. Canon trace (all seven): copy the input record,
//! negate the vector lanes x,y,z,w of the copy (in that order), build record(s) whose
//! table/scalar come from named seams (canon binds them by address; values are not in
//! the source tree), set filter = the int argument, then call the seam callee with the
//! two leading args SWAPPED. When the optional argument is present a second record is
//! built the same way and passed; otherwise the second record pointer is null.
use crate::b103_vec4::Vec4;
/// Canon input record: 0x50 bytes of opaque words, then the vector, then 4 opaque words.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CastInput { pub head: [u32; 20], pub v: Vec4, pub tail: [u32; 4] }
/// Canon query record: table id (seam), scalar (seam), key = the input vector, filter.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct QueryRecord { pub table: u32, pub scalar: f32, pub key: Vec4, pub filter: i32 }
pub struct Seams { pub table: u32, pub scalar: f32 }
fn negated(p: &CastInput) -> CastInput { let mut c = *p; c.v.x = -p.v.x; c.v.y = -p.v.y; c.v.z = -p.v.z; c.v.w = -p.v.w; c }
fn record(s: &Seams, p: &CastInput, filter: i32) -> QueryRecord { QueryRecord { table: s.table, scalar: s.scalar, key: p.v, filter } }
/// Shared trace for 009c0790 / 009c1960 / 009d2f50 (callee differs per row; see entry points).
pub fn wrap_negate_swap(seams: &Seams, a: i32, b: i32, p: &CastInput, d: i32, e: i32,
    callee: &mut dyn FnMut(i32, i32, &CastInput, &QueryRecord, Option<&QueryRecord>)) {
    let copy = negated(p);
    let qa = record(seams, p, d);
    if e != 0 { let qb = record(seams, p, e); callee(b, a, &copy, &qa, Some(&qb)); }
    else { callee(b, a, &copy, &qa, None); }
}
/// 009c0790 -> callee 00a3a750
pub fn f_009c0790(s: &Seams, a: i32, b: i32, p: &CastInput, d: i32, e: i32, c: &mut dyn FnMut(i32, i32, &CastInput, &QueryRecord, Option<&QueryRecord>)) { wrap_negate_swap(s, a, b, p, d, e, c); }
/// 009d2f50 -> callee 009d26b0
pub fn f_009d2f50(s: &Seams, a: i32, b: i32, p: &CastInput, d: i32, e: i32, c: &mut dyn FnMut(i32, i32, &CastInput, &QueryRecord, Option<&QueryRecord>)) { wrap_negate_swap(s, a, b, p, d, e, c); }
/// 009c1960 -> callee 00a3ab70. Canon parameter order is (a2, a1, ...) and the call
/// passes (a1, a2): net effect identical to the shared trace with swapped leading args.
pub fn f_009c1960(s: &Seams, a2: i32, a1: i32, p: &CastInput, value: i32, optional: i32, c: &mut dyn FnMut(i32, i32, &CastInput, &QueryRecord, Option<&QueryRecord>)) { wrap_negate_swap(s, a2, a1, p, value, optional, c); }
/// Transform-shaped variant (009cdeb0 / 009d3230 / 009d44e0 / 009ce1b0): the negated lane
/// is row 5 (translation) of a 7-row transform; collectors are built from the ORIGINAL
/// row, and the callee receives (b, a, &negated_copy, &c1, optional &c2).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform7 { pub rows: [Vec4; 7] }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CollectorRec { pub early: f32, pub dir: Vec4, pub target: usize }
pub fn wrap_transform(seams: &Seams, a: usize, b: usize, t: &Transform7, c: usize, d: usize,
    callee: &mut dyn FnMut(usize, usize, &Transform7, &CollectorRec, Option<&CollectorRec>)) {
    let mut m = *t; m.rows[5].x = -t.rows[5].x; m.rows[5].y = -t.rows[5].y; m.rows[5].z = -t.rows[5].z; m.rows[5].w = -t.rows[5].w;
    let c1 = CollectorRec { early: seams.scalar, dir: t.rows[5], target: c };
    if d != 0 { let c2 = CollectorRec { early: seams.scalar, dir: t.rows[5], target: d }; callee(b, a, &m, &c1, Some(&c2)); }
    else { callee(b, a, &m, &c1, None); }
}
/// 009cdeb0 -> callee 009cd860 (collector table seam set inside CollectorRec via `early` reuse is
/// not used here; canon Parameter carries table+scale seams — modelled by Seams).
pub fn f_009cdeb0(s: &Seams, a: usize, b: usize, t: &Transform7, c: usize, d: usize, cal: &mut dyn FnMut(usize, usize, &Transform7, &CollectorRec, Option<&CollectorRec>)) { wrap_transform(s, a, b, t, c, d, cal); }
/// 009d3230 -> callee 009d2540
pub fn f_009d3230(s: &Seams, a: usize, b: usize, t: &Transform7, c: usize, d: usize, cal: &mut dyn FnMut(usize, usize, &Transform7, &CollectorRec, Option<&CollectorRec>)) { wrap_transform(s, a, b, t, c, d, cal); }
/// 009d44e0 -> callee 009d37b0; canon collector early-out default is the literal 3.40282e38.
pub fn f_009d44e0(a: usize, b: usize, t: &Transform7, c: usize, d: usize, cal: &mut dyn FnMut(usize, usize, &Transform7, &CollectorRec, Option<&CollectorRec>)) {
    let s = Seams { table: 0, scalar: 3.40282e38 }; wrap_transform(&s, a, b, t, c, d, cal);
}
/// 009ce1b0 -> callee 009cd7f0: body-shaped record; lanes negated are field v (index 5 of 7).
pub fn f_009ce1b0(s: &Seams, a: i32, b: i32, t: &Transform7, p1: usize, p2: usize, cal: &mut dyn FnMut(i32, i32, &Transform7, &CollectorRec, Option<&CollectorRec>)) {
    let mut m = *t; m.rows[5].x = -t.rows[5].x; m.rows[5].y = -t.rows[5].y; m.rows[5].z = -t.rows[5].z; m.rows[5].w = -t.rows[5].w;
    let f1 = CollectorRec { early: s.scalar, dir: t.rows[5], target: p1 };
    if p2 != 0 { let f2 = CollectorRec { early: s.scalar, dir: t.rows[5], target: p2 }; cal(b, a, &m, &f1, Some(&f2)); }
    else { cal(b, a, &m, &f1, None); }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn inp() -> CastInput { CastInput { head: [0; 20], v: Vec4::new(1.0, -2.0, 3.0, -4.0), tail: [0; 4] } }
    #[test] fn negate_and_swap_no_optional() {
        let s = Seams { table: 7, scalar: 0.5 };
        let mut seen: Vec<(i32, i32, Vec4, i32, bool)> = Vec::new();
        f_009c0790(&s, 10, 20, &inp(), 3, 0, &mut |a, b, c, q, o| seen.push((a, b, c.v, q.filter, o.is_some())));
        assert_eq!(seen, vec![(20, 10, Vec4::new(-1.0, 2.0, -3.0, 4.0), 3, false)]);
    }
    #[test] fn negate_and_swap_with_optional() {
        let s = Seams { table: 7, scalar: 0.5 };
        let mut filters: Vec<i32> = Vec::new();
        f_009d2f50(&s, 1, 2, &inp(), 3, 9, &mut |_a, _b, _c, q, o| { filters.push(q.filter); filters.push(o.unwrap().filter); });
        assert_eq!(filters, vec![3, 9]);
    }
    #[test] fn transform_negates_row5_only() {
        let mut rows = [Vec4::new(0.0, 0.0, 0.0, 0.0); 7]; rows[5] = Vec4::new(1.0, 2.0, 3.0, 4.0); rows[0] = Vec4::new(9.0, 9.0, 9.0, 9.0);
        let t = Transform7 { rows }; let s = Seams { table: 0, scalar: 1.25 };
        let mut got: Vec<Vec4> = Vec::new();
        f_009d3230(&s, 1, 2, &t, 5, 0, &mut |_a, _b, m, c1, _o| { got.push(m.rows[5]); got.push(m.rows[0]); got.push(c1.dir); });
        assert_eq!(got, vec![Vec4::new(-1.0, -2.0, -3.0, -4.0), Vec4::new(9.0, 9.0, 9.0, 9.0), Vec4::new(1.0, 2.0, 3.0, 4.0)]);
    }
}
