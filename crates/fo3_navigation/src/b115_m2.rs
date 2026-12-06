//! B115 draft module 2: VA 005e69b0..=005ec150.
use super::b115_m1::{fake, null, Ptr};

// VA 005e69b0: named lookup then dispatch.
pub fn va_005e69b0(name: &str, lookup: &dyn Fn(&str) -> Option<(Ptr, Ptr)>,
    resolve: &mut dyn FnMut(Ptr) -> Ptr, dispatch: &mut dyn FnMut(Ptr)) {
    if let Some((_obj, inner)) = lookup(name) {
        let found = resolve(inner);
        if found.is_some() { dispatch(found); }
    }
}
// VA 005e6e80: trivial constructor.
pub fn va_005e6e80() -> u32 { 0 }
// VA 005e6ef0: destructor zeroing field.
pub fn va_005e6ef0(field08: &mut u32) { *field08 = 0; }
// VA 005e7610 / 005fd3e0 share this field pattern; 005e7610 lives here.
pub struct EmptyArray { pub allocator: Ptr, pub data: Ptr, pub size: u32, pub capacity: u32 }
pub fn empty_array(default_alloc: &mut dyn FnMut() -> Ptr) -> EmptyArray {
    EmptyArray { allocator: default_alloc(), data: null(), size: 0, capacity: 0 }
}
pub fn va_005e7610(d: &mut dyn FnMut() -> Ptr) -> EmptyArray { empty_array(d) }
// VA 005e7680: guard then clear.
pub fn va_005e7680(guard: &mut dyn FnMut(), clear: &mut dyn FnMut()) { guard(); clear(); }
// VA 005e9570: cleanup(1) then free stored pointer.
pub fn va_005e9570(unk10: Ptr, cleanup: &mut dyn FnMut(u32), free: &mut dyn FnMut(Ptr)) {
    cleanup(1); free(unk10);
}
// VA 005e9890: base cleanup then conditional deletes in order.
pub fn va_005e9890(bc: Ptr, c0: Ptr, base: &mut dyn FnMut(),
    del: &mut dyn FnMut(Ptr, u32)) {
    base();
    if bc.is_some() { del(bc, 1); }
    if c0.is_some() { del(c0, 1); }
}
// VA 005e9a60: cleanup, delete+null twice, then two registry calls.
pub struct Obj9a60 { pub bc: Ptr, pub c0: Ptr, pub c4: u32 }
pub fn va_005e9a60(o: &mut Obj9a60, base: &mut dyn FnMut(), del: &mut dyn FnMut(Ptr, u32),
    call350: &mut dyn FnMut(u32), call370: &mut dyn FnMut(u32)) {
    base();
    if o.bc.is_some() { del(o.bc, 1); o.bc = null(); }
    if o.c0.is_some() { del(o.c0, 1); o.c0 = null(); }
    call350(o.c4); call370(o.c4);
}
// VA 005e9ad0: static singleton accessor (identity).
pub fn va_005e9ad0() -> usize {
    static INSTANCE: u32 = 0;
    &INSTANCE as *const u32 as usize
}
// VA 005e9c10: guarded singleton notify.
pub fn va_005e9c10(input: Option<(Ptr,)>, singleton: &mut dyn FnMut(Ptr) -> Ptr,
    notify: &mut dyn FnMut(Ptr)) {
    if let Some((data,)) = input { if data.is_some() { let s = singleton(data); notify(s); } }
}
// VA 005e9c80: triple-field constructor.
pub struct Triple9c<T> { pub first: T, pub index: i32, pub last: T }
pub fn va_005e9c80<T: Clone>(a: &T, value: i32, b: &T) -> Triple9c<T> {
    Triple9c { first: a.clone(), index: value, last: b.clone() }
}
// VA 005e9d60: guard then decref last if present.
pub fn va_005e9d60(last: Ptr, guard: &mut dyn FnMut(), decref: &mut dyn FnMut()) {
    guard(); if last.is_some() { decref(); }
}
// VA 005ea860: destructor self-forward.
pub fn va_005ea860(array_dtor: &mut dyn FnMut()) { array_dtor(); }
// VA 005ea8e0: item constructor.
pub struct Item8e0 { pub list_fields: (u32, u32, u32), pub input: Ptr, pub unk54: u32, pub list_cap_req: u32 }
pub fn va_005ea8e0(input: Ptr) -> Item8e0 {
    Item8e0 { list_fields: (0, 0, 0), input, unk54: 0, list_cap_req: 0 }
}
// VA 005eaa60: placement-construct range.
pub fn va_005eaa60(base: usize, count: u32, construct: &mut dyn FnMut(usize)) {
    for i in 0..count { construct(base + i as usize); }
}
// VA 005eb010: do-while init range.
pub fn va_005eb010(mut entry: usize, mut count: u32, init: &mut dyn FnMut(usize)) {
    if count > 0 { loop { init(entry); entry += 1; count -= 1; if count == 0 { break; } } }
}
// Shared buffer-release shape (005eb550, 005eb680, 005ebb20, 005ebbb0, 005f3690, 005f37b0).
pub struct Buffer { pub data: Ptr, pub capacity: u32, pub count: u32 }
pub fn buffer_release(b: &mut Buffer, guard: &mut dyn FnMut(), free: &mut dyn FnMut(Ptr)) {
    guard();
    if b.data.is_some() { free(b.data); b.data = null(); b.capacity = 0; b.count = 0; }
}
pub fn va_005eb550(b: &mut Buffer, g: &mut dyn FnMut(), f: &mut dyn FnMut(Ptr)) { buffer_release(b, g, f); }
pub fn va_005eb680(b: &mut Buffer, g: &mut dyn FnMut(), f: &mut dyn FnMut(Ptr)) { buffer_release(b, g, f); }
pub fn va_005ebb20(b: &mut Buffer, g: &mut dyn FnMut(), f: &mut dyn FnMut(Ptr)) { buffer_release(b, g, f); }
pub fn va_005ebbb0(b: &mut Buffer, g: &mut dyn FnMut(), f: &mut dyn FnMut(Ptr)) { buffer_release(b, g, f); }
// VA 005eb800: relocate block.
pub fn va_005eb800(block: &[u8], key: u32, alloc: &mut dyn FnMut(u32) -> Vec<u8>,
    free: &mut dyn FnMut()) -> Vec<u8> {
    let mut moved = alloc(key); moved.clear(); moved.extend_from_slice(block); free(); moved
}
// VA 005eb840 / 005eb9c0: scrap-array destructor forwards.
pub fn va_005eb840(dtor: &mut dyn FnMut()) { dtor(); }
pub fn va_005eb9c0(dtor: &mut dyn FnMut()) { dtor(); }
// VA 005ebf20 / 005ebf90 / 005ec080: reserve + placement construct.
pub fn va_005ebf20(value: i32, reserve: &mut dyn FnMut() -> usize,
    construct: &mut dyn FnMut(usize, i32)) -> usize {
    let idx = reserve(); construct(idx, value); idx
}
pub fn va_005ebf90(arg: i32, reserve: &mut dyn FnMut() -> usize,
    construct: &mut dyn FnMut(usize, i32)) -> usize {
    let idx = reserve(); construct(idx, arg); idx
}
pub fn va_005ec080(a: i32, b: i32, c: i32, reserve: &mut dyn FnMut() -> usize,
    construct: &mut dyn FnMut(usize, i32, i32, i32)) -> usize {
    let idx = reserve(); construct(idx, a, b, c); idx
}
// VA 005ec150: call target then return 1.
pub fn va_005ec150(call: &mut dyn FnMut()) -> i32 { call(); 1 }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn t_lookup() {
        let mut hits = 0;
        va_005e69b0("x", &|_| None, &mut |_| panic!(), &mut |_| panic!());
        va_005e69b0("x", &|_| Some((fake(1), fake(2))), &mut |_| null(), &mut |_| panic!());
        va_005e69b0("x", &|_| Some((fake(1), fake(2))), &mut |_| fake(3), &mut |_| hits += 1);
        assert_eq!(hits, 1);
    }
    #[test] fn t_simple() {
        assert_eq!(va_005e6e80(), 0);
        let mut f = 9; va_005e6ef0(&mut f); assert_eq!(f, 0);
        let a = va_005e7610(&mut || fake(4));
        assert_eq!((a.size, a.capacity), (0, 0)); assert_eq!(a.allocator, fake(4));
        let mut o1 = vec![]; let mut o2 = vec![];
        va_005e7680(&mut || o1.push(1), &mut || o2.push(2));
        assert_eq!((o1, o2), (vec![1], vec![2]));
        let mut s1 = vec![]; let mut s2 = vec![];
        va_005e9570(fake(8), &mut |v| s1.push(v), &mut |p| s2.push(p.map(|_| 99).unwrap_or(0) as u32));
        assert_eq!((s1, s2), (vec![1], vec![99]));
    }
    #[test] fn t_deletes() {
        let mut dels = vec![];
        va_005e9890(fake(1), null(), &mut || {}, &mut |p, f| dels.push((p, f)));
        assert_eq!(dels.len(), 1);
        let mut o = Obj9a60 { bc: fake(1), c0: fake(2), c4: 5 };
        let mut dvec = vec![]; let mut c350 = vec![]; let mut c370 = vec![];
        va_005e9a60(&mut o, &mut || {}, &mut |p, _| dvec.push(p.map(|x| x.as_ptr() as usize).unwrap_or(0)),
            &mut |v| c350.push(100 + v as usize), &mut |v| c370.push(200 + v as usize));
        assert_eq!(dvec, vec![1, 2]); assert_eq!(c350, vec![105]); assert_eq!(c370, vec![205]);
        assert!(o.bc.is_none() && o.c0.is_none());
    }
    #[test] fn t_singleton_and_ctor() {
        assert_eq!(va_005e9ad0(), va_005e9ad0());
        let mut n = 0;
        va_005e9c10(None, &mut |_| panic!(), &mut |_| panic!());
        va_005e9c10(Some((null(),)), &mut |_| panic!(), &mut |_| panic!());
        va_005e9c10(Some((fake(1),)), &mut |p| p, &mut |_| n += 1);
        assert_eq!(n, 1);
        let t = va_005e9c80(&10, 3, &20);
        assert_eq!((t.first, t.index, t.last), (10, 3, 20));
        let mut d = 0;
        va_005e9d60(null(), &mut || {}, &mut || d += 1); assert_eq!(d, 0);
        va_005e9d60(fake(1), &mut || {}, &mut || d += 1); assert_eq!(d, 1);
        let mut x = 0; va_005ea860(&mut || x += 1); assert_eq!(x, 1);
        let it = va_005ea8e0(fake(6));
        assert_eq!((it.list_fields, it.unk54), ((0, 0, 0), 0)); assert_eq!(it.input, fake(6));
    }
    #[test] fn t_ranges() {
        let mut v = vec![]; va_005eaa60(100, 3, &mut |a| v.push(a));
        assert_eq!(v, vec![100, 101, 102]);
        let mut w = vec![]; va_005eb010(50, 0, &mut |a| w.push(a)); assert!(w.is_empty());
        va_005eb010(50, 2, &mut |a| w.push(a)); assert_eq!(w, vec![50, 51]);
    }
    #[test] fn t_buffer_release() {
        let mut b = Buffer { data: fake(3), capacity: 8, count: 2 };
        let mut freed = 0;
        va_005eb550(&mut b, &mut || {}, &mut |_| freed += 1);
        assert_eq!(freed, 1); assert_eq!((b.capacity, b.count), (0, 0)); assert!(b.data.is_none());
        let mut b2 = Buffer { data: null(), capacity: 8, count: 2 };
        va_005eb680(&mut b2, &mut || {}, &mut |_| panic!());
        assert_eq!(b2.capacity, 8);
    }
    #[test] fn t_relocate_reserve() {
        let mut freed = false;
        let m = va_005eb800(&[1, 2, 3], 12, &mut |_| vec![0; 8], &mut || freed = true);
        assert_eq!(m, vec![1, 2, 3]); assert!(freed);
        let mut made = None;
        let idx = va_005ebf20(7, &mut || 4, &mut |i, v| made = Some((i, v)));
        assert_eq!(idx, 4); assert_eq!(made, Some((4, 7)));
        assert_eq!(va_005ec150(&mut || {}), 1);
    }
}
