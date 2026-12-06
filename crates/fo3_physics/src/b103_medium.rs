//! Medium bodies with seam callees.
use crate::b103_factories::{Heap, TAG};
/// 009cb0c0: two-iteration loop. Per iteration i: if a[i] != 0: take objs[i].record's
/// shape; allocate a node (0x40, tag 0x27), size word 0x40; value = shape.f10 +
/// shape_query(shape) + const_seam (canon double constant, address-bound);
/// node_init(shape.f20, shape.f30, value) -> node id; if out_present: out[i].record =
/// record, out[i].unk08 = record.unk08; out[i].node = id; out[i].edge = -1;
/// records_out[i] = record id; objs[i].record becomes the out entry id.
/// Else records_out[i] = 0.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShapeRec { pub f10: f32, pub f20: u32, pub f30: u32 }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OutEntry { pub record: usize, pub unk08: i32, pub node: usize, pub edge: i32 }
pub fn f_009cb0c0<H: Heap>(h: &mut H, a: &[i32; 2], obj_records: &mut [usize; 2], record_shape: &[ShapeRec; 2], record_unk08: &[i32; 2],
    out: &mut [OutEntry; 2], out_present: bool, records_out: &mut [usize; 2], const_seam: f32,
    shape_query: &mut dyn FnMut(usize) -> f32, node_init: &mut dyn FnMut(u32, u32, f32) -> usize) {
    for i in 0..2 {
        if a[i] != 0 {
            let rec = obj_records[i];
            let shape = record_shape[i];
            let _ = h.alloc(0x40, 0x27);
            let val = shape.f10 + shape_query(rec) + const_seam;
            let p = node_init(shape.f20, shape.f30, val);
            if out_present { out[i].record = rec; out[i].unk08 = record_unk08[i]; }
            out[i].node = p; out[i].edge = -1;
            records_out[i] = rec;
            obj_records[i] = usize::MAX - i; // out entry stands in as the new record (canon: objs[i].record = (Rec*)out.p)
        } else { records_out[i] = 0; }
    }
    let _ = TAG;
}
/// 009cd250: allocate rec (0x24, 0x1f), size word 0x24; init seam (a1, a2, a4) fills rec;
/// if rec.unk1c == 0x1d: visit seam with (last(a1 chain), last(a2 chain), a3) via a1's object;
/// rec.unk14 = a1 object id. If rec.unk20 == 0x1d: visit with (last(a2), last(a1), a3) via
/// a2's object; rec.unk18 = a2 object id. Returns the rec fields.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RecFields { pub unk1c: i32, pub unk20: i32, pub unk14: usize, pub unk18: usize }
pub fn last_in_chain(next: &[usize], start: usize) -> usize { let mut cur = start; while next[cur] != 0 { cur = next[cur]; } cur }
pub fn f_009cd250(chain_next: &[usize], obj_of: &[usize], a1: usize, a2: usize, a3: i32,
    init: &mut dyn FnMut(usize, usize) -> RecFields, visit: &mut dyn FnMut(usize, usize, usize, i32)) -> RecFields {
    let mut r = init(a1, a2);
    if r.unk1c == 0x1d { let l2 = last_in_chain(chain_next, a2); let l1 = last_in_chain(chain_next, a1); visit(obj_of[a1], l1, l2, a3); r.unk14 = obj_of[a1]; }
    if r.unk20 == 0x1d { let l1 = last_in_chain(chain_next, a1); let l2 = last_in_chain(chain_next, a2); visit(obj_of[a2], l2, l1, a3); r.unk18 = obj_of[a2]; }
    r
}
#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)] struct H { calls: Vec<(u32, u32)> }
    impl Heap for H { fn alloc(&mut self, size: u32, tag: u32) -> u32 { self.calls.push((size, tag)); 0 } }
    #[test] fn cb0c0_branches() {
        let mut h = H::default();
        let mut objs = [11usize, 22]; let shapes = [ShapeRec { f10: 1.0, f20: 100, f30: 200 }, ShapeRec { f10: 0.0, f20: 0, f30: 0 }];
        let mut out = [OutEntry { record: 0, unk08: 0, node: 0, edge: 0 }; 2]; let mut recs = [0usize; 2];
        f_009cb0c0(&mut h, &[1, 0], &mut objs, &shapes, &[7, 8], &mut out, true, &mut recs, 0.5, &mut |_| 2.0, &mut |a, b, v| { assert_eq!((a, b), (100, 200)); assert_eq!(v, 3.5); 42 });
        assert_eq!(h.calls, vec![(0x40, 0x27)]); assert_eq!(recs, [11, 0]); assert_eq!(out[0].node, 42); assert_eq!(out[0].edge, -1); assert_eq!(out[0].unk08, 7);
    }
    #[test] fn cd250_visits() {
        let next = [0usize, 2, 0, 0]; let obj_of = [0usize, 100, 200, 300];
        let mut visits: Vec<(usize, usize, usize, i32)> = Vec::new();
        let r = f_009cd250(&next, &obj_of, 1, 3, 9, &mut |_a, _b| RecFields { unk1c: 0x1d, unk20: 0, unk14: 0, unk18: 0 }, &mut |o, x, y, t| visits.push((o, x, y, t)));
        assert_eq!(visits, vec![(100, 2, 3, 9)]); assert_eq!(r.unk14, 100); assert_eq!(r.unk18, 0);
    }
}
