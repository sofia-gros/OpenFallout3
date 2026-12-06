//! B115 draft module 3: VA 005ec420..=005f4240.
use super::b115_m1::{fake, null, Ptr};
use super::b115_m2::Buffer;

// VA 005ec420: constructor with vtable token + zeroed fields.
pub struct ObjEc420 { pub vtable: u32, pub f5c: u32, pub f60: u32, pub f64: u32 }
pub fn va_005ec420(vtable_token: u32) -> ObjEc420 { ObjEc420 { vtable: vtable_token, f5c: 0, f60: 0, f64: 0 } }
// VA 005ecde0: reserve + construct-range + init.
pub fn va_005ecde0(value: i32, base: usize, reserve: &mut dyn FnMut() -> usize,
    construct_range: &mut dyn FnMut(usize, u32), init: &mut dyn FnMut(usize, i32)) -> usize {
    let idx = reserve(); construct_range(base + idx, 1); init(base + idx, value); idx
}
// VA 005ece20: array copy-out.
pub fn va_005ece20(data: &[u32], out_set_size: &mut dyn FnMut(u32), out: &mut Vec<u32>) {
    out_set_size(data.len() as u32); out.clear(); out.extend_from_slice(data);
}
// VA 005ecef0: forty-array copy to destination.
pub fn va_005ecef0(data: &[u32], resize: &mut dyn FnMut(u32, bool),
    copy_elem: &mut dyn FnMut(u32)) {
    resize(data.len() as u32, true);
    for v in data { copy_elem(*v); }
}
// VA 005ee830: pair-scope constructor.
pub struct ScopeEe830 { pub allocator: Ptr, pub first: Ptr, pub second: Ptr, pub nested_flag: bool }
pub fn va_005ee830(first: Ptr, second: Ptr, default_alloc: &mut dyn FnMut() -> Ptr) -> ScopeEe830 {
    ScopeEe830 { allocator: default_alloc(), first, second, nested_flag: false }
}
// VA 005f10d0: position store.
pub fn va_005f10d0(value: [f32; 3]) -> [f32; 3] { value }
// VA 005f1100: position copy-out.
pub fn va_005f1100(position: [f32; 3], result: &mut [f32; 3]) -> usize {
    *result = position; result as *mut [f32; 3] as usize
}
// VA 005f1240 / 005f1260: chained forwards.
pub fn va_005f1240(arg: Ptr, chain: &mut dyn FnMut(Ptr)) { chain(arg); }
pub fn va_005f1260(a: Ptr, b: Ptr, chain: &mut dyn FnMut(Ptr, Ptr)) { chain(a, b); }
// VA 005f14e0: zeroed record with default point.
pub struct Rec14e0 { pub b00: u8, pub b01: u8, pub b02: u8, pub unk04: u32,
    pub pos: [f32; 3], pub tail: [u8; 6] }
pub fn va_005f14e0(default_point: [f32; 3]) -> Rec14e0 {
    Rec14e0 { b00: 0, b01: 0, b02: 0, unk04: 0, pos: default_point, tail: [0; 6] }
}
// VA 005f24b0: vtable-stamp array (stride 0x54 bytes).
pub fn va_005f24b0(buf: &mut [u8], mut count: u32, token: usize) {
    let mut off = 0usize;
    while count > 0 {
        buf[off..off + 8].copy_from_slice(&token.to_ne_bytes());
        off += 0x54; count -= 1;
    }
}
// VA 005f2730: forward with fixed middle args.
pub fn va_005f2730(a: u32, b: u32, c: u32, d: u32, fwd: &mut dyn FnMut(u32, u32, u32, u32, u32, u32)) {
    fwd(a, b, 0, 65535, c, d);
}
// VA 005f2760: locate then probe.
pub fn va_005f2760(p: [f32; 3], cell: Ptr, world: Ptr, arg: Ptr,
    locate: &mut dyn FnMut([f32; 3], Ptr, Ptr) -> u32, probe: &mut dyn FnMut(u32, Ptr) -> bool) -> bool {
    let loc = locate(p, cell, world); probe(loc, arg)
}
// VA 005f3610: array truncate.
pub struct Arr3610 { pub size: u32, pub last: u32, pub data_base: usize }
pub fn va_005f3610(s: &mut Arr3610, index: u32,
    destroy: &mut dyn FnMut(usize, u32), resize: &mut dyn FnMut(u32, u32)) {
    if index != s.last {
        if index < s.size { destroy(s.data_base + index as usize, s.size - index); s.size = index; }
        resize(index, s.size); s.last = index;
    }
}
// VA 005f3690 / 005f37b0: buffer releases (shared shape in m2).
pub fn va_005f3690(b: &mut Buffer, g: &mut dyn FnMut(), f: &mut dyn FnMut(Ptr)) {
    super::b115_m2::buffer_release(b, g, f);
}
pub fn va_005f37b0(b: &mut Buffer, g: &mut dyn FnMut(), f: &mut dyn FnMut(Ptr)) {
    super::b115_m2::buffer_release(b, g, f);
}
// VA 005f3870: grow-by-realloc (element size 8).
pub fn va_005f3870(old: &[u8], next_cap: u32, alloc: &mut dyn FnMut(u32) -> Vec<u8>,
    free: &mut dyn FnMut()) -> Vec<u8> {
    let mut next = alloc(next_cap * 8); next.clear(); next.extend_from_slice(old); free(); next
}
// VA 005f4110: probe-or-FLT_MAX.
pub fn va_005f4110(a1: i32, a2: i32, f: f32, a4: i32, a5: i32,
    probe: &mut dyn FnMut(i32, i32, f32, i32, i32) -> Option<f32>) -> f32 {
    match probe(a1, a2, f, a4, a5) { Some(v) => v, None => f32::MAX }
}
// VA 005f4240: destructor self-forward.
pub fn va_005f4240(dtor: &mut dyn FnMut()) { dtor(); }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn t_ec420() { let o = va_005ec420(0xE01EC4); assert_eq!((o.vtable, o.f5c, o.f60, o.f64), (0xE01EC4, 0, 0, 0)); }
    #[test] fn t_ecde0() {
        let mut seq1 = vec![]; let mut seq2 = vec![];
        let idx = va_005ecde0(9, 100, &mut || 3, &mut |a, n| seq1.push((a, n as i32)), &mut |a, v| seq2.push((a, v)));
        assert_eq!(idx, 3); assert_eq!(seq1, vec![(103, 1)]); assert_eq!(seq2, vec![(103, 9)]);
    }
    #[test] fn t_copies() {
        let mut n = 0; let mut out = vec![9];
        va_005ece20(&[1, 2], &mut |s| n = s, &mut out);
        assert_eq!(n, 2); assert_eq!(out, vec![1, 2]);
        let mut args = None; let mut elems = vec![];
        va_005ecef0(&[5, 6], &mut |s, b| args = Some((s, b)), &mut |v| elems.push(v));
        assert_eq!(args, Some((2, true))); assert_eq!(elems, vec![5, 6]);
    }
    #[test] fn t_scope_pos() {
        let s = va_005ee830(fake(1), fake(2), &mut || fake(3));
        assert_eq!(s.allocator, fake(3)); assert!(!s.nested_flag);
        assert_eq!(va_005f10d0([1.0, 2.0, 3.0]), [1.0, 2.0, 3.0]);
        let mut r = [0.0; 3]; let p = va_005f1100([4.0, 5.0, 6.0], &mut r);
        assert_eq!(r, [4.0, 5.0, 6.0]); assert_ne!(p, 0);
        let rec = va_005f14e0([7.0, 8.0, 9.0]);
        assert_eq!((rec.b00, rec.unk04), (0, 0)); assert_eq!(rec.pos, [7.0, 8.0, 9.0]);
        assert_eq!(rec.tail, [0; 6]);
    }
    #[test] fn t_stamp_fwd() {
        let mut buf = vec![0u8; 0x54 * 2];
        va_005f24b0(&mut buf, 2, 0xDC4DC0);
        assert_eq!(&buf[0..8], &0xDC4DC0usize.to_ne_bytes());
        assert_eq!(&buf[0x54..0x54 + 8], &0xDC4DC0usize.to_ne_bytes());
        let mut got = None;
        va_005f2730(1, 2, 3, 4, &mut |a, b, c, d, e, f| got = Some((a, b, c, d, e, f)));
        assert_eq!(got, Some((1, 2, 0, 65535, 3, 4)));
        assert!(va_005f2760([0.0; 3], null(), null(), null(), &mut |_, _, _| 42, &mut |l, _| l == 42));
    }
    #[test] fn t_trunc_grow() {
        let mut s = Arr3610 { size: 10, last: 10, data_base: 0 };
        let mut d = None; let mut r = None;
        va_005f3610(&mut s, 10, &mut |_, _| panic!(), &mut |_, _| panic!());
        va_005f3610(&mut s, 4, &mut |a, n| d = Some((a, n)), &mut |i, sz| r = Some((i, sz)));
        assert_eq!(d, Some((4, 6))); assert_eq!(r, Some((4, 4))); assert_eq!(s.last, 4);
        let mut freed = false;
        let n = va_005f3870(&[1, 2], 3, &mut |cap| vec![0; cap as usize], &mut || freed = true);
        assert_eq!(n, vec![1, 2]); assert!(freed);
        assert_eq!(va_005f4110(0, 0, 0.0, 0, 0, &mut |_, _, _, _, _| None), f32::MAX);
        assert_eq!(va_005f4110(0, 0, 0.0, 0, 0, &mut |_, _, _, _, _| Some(2.5)), 2.5);
        let mut x = 0; va_005f4240(&mut || x += 1); assert_eq!(x, 1);
        let mut b = Buffer { data: fake(1), capacity: 1, count: 1 };
        va_005f3690(&mut b, &mut || {}, &mut |_| {});
        assert!(b.data.is_none());
    }
}
