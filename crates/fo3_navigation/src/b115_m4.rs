//! B115 draft module 4: VA 005f43c0..=005fff60.
use super::b115_m1::{fake, null, Ptr};
use super::b115_m2::{empty_array, EmptyArray};

// VA 005f43c0: scrap ctor over simple-array base.
pub struct Scrap43 { pub base_made: bool, pub allocator: Ptr, pub init_args: (u32, u32) }
pub fn va_005f43c0(cap: u32, initial: u32, alloc: Ptr,
    default_alloc: &mut dyn FnMut() -> Ptr) -> Scrap43 {
    let a = if alloc.is_none() { default_alloc() } else { alloc };
    Scrap43 { base_made: true, allocator: a, init_args: (initial, cap) }
}
// VA 005f54e0: build-path length query.
pub fn va_005f54e0(a: Ptr, b: Ptr, out: &mut f32,
    build: &mut dyn FnMut(Ptr, Ptr) -> Option<f32>) -> bool {
    match build(a, b) { Some(len) => { *out = len; true } None => { *out = 0.0; false } }
}
// VA 005f6850 / 005f68d0 / 005f8210: temporary-object forwards.
pub fn va_005f6850(a: u32, b: u32, c: u32, d: u32,
    make: &dyn Fn(u32, u32) -> u32, method: &mut dyn FnMut(u32, u32, u32) -> i32) -> i32 {
    let t = make(a, b); method(t, c, d)
}
pub fn va_005f68d0(a: i32, b: i32, make: &dyn Fn(i32, i32) -> u32,
    method: &mut dyn FnMut(u32) -> u32) -> u32 {
    let t = make(a, b); method(t)
}
pub fn va_005f8210(a: Ptr, b: Ptr, make: &dyn Fn(Ptr, Ptr) -> u32,
    method: &mut dyn FnMut(u32) -> bool) -> bool {
    let t = make(a, b); method(t)
}
// VA 005f6940: scope then method.
pub fn va_005f6940(start: Ptr, goal: Ptr, arg: Ptr,
    make: &dyn Fn(Ptr, Ptr) -> u32, method: &mut dyn FnMut(u32, Ptr) -> i32) -> i32 {
    let s = make(start, goal); method(s, arg)
}
// VA 005f7ae0: forward with two zero args.
pub fn va_005f7ae0(a: i32, b: i32, c: i32, fwd: &mut dyn FnMut(i32, i32, i32, i32, i32)) {
    fwd(a, b, c, 0, 0);
}
// VA 005f7cc0: forward with trailing 1, truncated to u8.
pub fn va_005f7cc0(p: Ptr, f: f32, out: Ptr, fwd: &mut dyn FnMut(Ptr, f32, Ptr, u32) -> u32) -> u8 {
    fwd(p, f, out, 1) as u8
}
// VA 005fc730: first/second fallback getter.
pub fn va_005fc730(first: Ptr, second: Ptr, value: u32,
    probe: &mut dyn FnMut(Ptr, u32) -> Ptr) -> Ptr {
    if first.is_some() { return first; }
    if second.is_some() { let r = probe(second, value); if r.is_some() { return r; } }
    null()
}
// VA 005fc750: validity predicate.
pub fn va_005fc750(has_data: bool, has_member: bool, index: u32) -> bool {
    if !has_data { return false; }
    if !has_member { return false; }
    index != 0xffff
}
// VA 005fc8b0: guarded member query.
pub fn va_005fc8b0(has_data: bool, disabled: bool, member: u32, result: &mut Ptr,
    query: &mut dyn FnMut(&mut Ptr, u32)) -> bool {
    if has_data && !disabled {
        query(result, member);
        if result.is_some() { return true; }
        return false;
    }
    false
}
// VA 005fcba0: position store with conditional update.
pub struct SelCba0 { pub position: [f32; 3], pub unk24: u32, pub unk1c: Ptr, pub unk20: u32 }
pub fn va_005fcba0(s: &mut SelCba0, point: [f32; 3],
    hash: &mut dyn FnMut(&[f32; 3]) -> u32, update: &mut dyn FnMut([f32; 3], u32, Ptr)) {
    s.position = point; s.unk24 = 0xffff;
    if s.unk1c.is_some() && hash(&s.position) != s.unk20 { update(point, 0, s.unk1c); }
}
// VA 005fcbf0: fallback pointer getter.
pub fn va_005fcbf0(unk10: Ptr, unk14_target: Ptr, unk26: u32) -> Ptr {
    if unk10.is_some() { return unk10; }
    if unk14_target.is_some() && (unk26 & 1) != 0 { return unk14_target; }
    null()
}
// VA 005fd3e0: empty-array ctor (same pattern as 005e7610).
pub fn va_005fd3e0(d: &mut dyn FnMut() -> Ptr) -> EmptyArray { empty_array(d) }
// VA 005fd510: vtable stamp + init(first,0,second).
pub struct ObjD510 { pub vtable: u32, pub init_args: (u32, u32, u32) }
pub fn va_005fd510(first: u32, second: u32, token: u32) -> ObjD510 {
    ObjD510 { vtable: token, init_args: (first, 0, second) }
}
// VA 005fd540: ctor forward.
pub fn va_005fd540(a: u32, b: u32, c: u32, init: &mut dyn FnMut(u32, u32, u32)) { init(a, b, c); }
// VA 005fd6d0: extract pair then init.
pub fn va_005fd6d0(obj: Ptr, get: &mut dyn FnMut(Ptr, &mut Ptr, &mut Ptr),
    init: &mut dyn FnMut(Ptr, Ptr, Ptr)) {
    let mut first = null(); let mut second = null();
    get(obj, &mut first, &mut second); init(obj, first, second);
}
// VA 005fd720: selection append.
pub fn va_005fd720(single: Ptr, list: Ptr, append_slot: &mut dyn FnMut(Ptr),
    forward_list: &mut dyn FnMut()) -> bool {
    if single.is_some() { append_slot(single); return true; }
    if list.is_some() { forward_list(); return true; }
    false
}
// VA 005feff0: float-field ctor.
pub fn va_005feff0() -> (f32, f32, f32) { (0.0, 0.0, 0.0) }
// VA 005ff430 / 005ffa60: int ctors with init call.
pub struct CtorFf { pub field00_token: bool, pub field10: u32, pub init_arg: i32 }
pub fn va_005ff430(arg: i32) -> CtorFf { CtorFf { field00_token: true, field10: 0, init_arg: arg } }
pub fn va_005ffa60(arg: i32) -> CtorFf { CtorFf { field00_token: false, field10: 0, init_arg: arg } }
// VA 005ffac0: dtor forward.
pub fn va_005ffac0(fwd: &mut dyn FnMut()) { fwd(); }
// VA 005ffc00: reset + forward + trailing call.
pub fn va_005ffc00(value44: u32, unk1c: usize, fwd: &mut dyn FnMut(),
    tail: &mut dyn FnMut(usize, u32)) -> f32 {
    let value18: f32 = 0.0; fwd(); tail(unk1c, value44); value18
}
// VA 005ffdf0: clamp non-positive slots to 127.
pub fn va_005ffdf0(slots: &mut [i32]) -> u32 {
    let mut i = 0u32;
    while (i as usize) < slots.len() {
        if slots[i as usize] <= 0 { slots[i as usize] = 127; }
        i += 1;
    }
    i
}
// VA 005ffe10: map find then data+offset.
pub fn va_005ffe10(key: u32, data_base: usize,
    find: &mut dyn FnMut(u32, &mut u32) -> bool) -> usize {
    let mut out = key;
    if find(key, &mut out) { data_base + out as usize } else { 0 }
}
// VA 005fff60: map membership.
pub fn va_005fff60(key: u32, find: &mut dyn FnMut(u32, u32) -> bool) -> bool { find(key, key) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn t_43c0() {
        let s = va_005f43c0(10, 2, null(), &mut || fake(9));
        assert!(s.base_made); assert_eq!(s.allocator, fake(9)); assert_eq!(s.init_args, (2, 10));
        let s2 = va_005f43c0(10, 2, fake(3), &mut || panic!());
        assert_eq!(s2.allocator, fake(3));
    }
    #[test] fn t_54e0() {
        let mut o = 9.0;
        assert!(va_005f54e0(fake(1), fake(2), &mut o, &mut |_, _| Some(3.5)));
        assert_eq!(o, 3.5);
        assert!(!va_005f54e0(fake(1), fake(2), &mut o, &mut |_, _| None));
        assert_eq!(o, 0.0);
    }
    #[test] fn t_temporaries() {
        assert_eq!(va_005f6850(1, 2, 3, 4, &|a, b| a + b, &mut |t, c, d| (t + c + d) as i32), 10);
        assert_eq!(va_005f68d0(1, 2, &|a, b| (a + b) as u32, &mut |t| t * 2), 6);
        assert!(va_005f8210(fake(1), fake(2), &|_, _| 5, &mut |t| t == 5));
        assert_eq!(va_005f6940(fake(1), fake(2), fake(3), &|_, _| 7, &mut |s, _| s as i32), 7);
        let mut got = None;
        va_005f7ae0(1, 2, 3, &mut |a, b, c, d, e| got = Some((a, b, c, d, e)));
        assert_eq!(got, Some((1, 2, 3, 0, 0)));
        assert_eq!(va_005f7cc0(fake(1), 1.0, fake(2), &mut |_, _, _, last| { assert_eq!(last, 1); 300 }), 44);
    }
    #[test] fn t_getters() {
        assert_eq!(va_005fc730(fake(1), fake(2), 0, &mut |_, _| panic!()), fake(1));
        assert_eq!(va_005fc730(null(), fake(2), 5, &mut |_, v| fake(v as usize)), fake(5));
        assert_eq!(va_005fc730(null(), null(), 5, &mut |_, _| panic!()), null());
        assert!(!va_005fc750(false, true, 0));
        assert!(!va_005fc750(true, false, 0));
        assert!(va_005fc750(true, true, 0));
        assert!(!va_005fc750(true, true, 0xffff));
        let mut r = null();
        assert!(!va_005fc8b0(true, true, 1, &mut r, &mut |_, _| panic!()));
        assert!(va_005fc8b0(true, false, 1, &mut r, &mut |res, _| *res = fake(9)));
        assert_eq!(va_005fcbf0(null(), fake(4), 1), fake(4));
        assert_eq!(va_005fcbf0(null(), fake(4), 0), null());
        assert_eq!(va_005fcbf0(fake(2), fake(4), 1), fake(2));
    }
    #[test] fn t_cba0_and_ctors() {
        let mut s = SelCba0 { position: [0.0; 3], unk24: 0, unk1c: fake(1), unk20: 7 };
        let mut upd = 0;
        va_005fcba0(&mut s, [1.0, 2.0, 3.0], &mut |_| 8, &mut |_, _, _| upd += 1);
        assert_eq!(s.unk24, 0xffff); assert_eq!(upd, 1);
        va_005fcba0(&mut s, [1.0, 2.0, 3.0], &mut |_| 7, &mut |_, _, _| upd += 1);
        assert_eq!(upd, 1);
        let a = va_005fd3e0(&mut || fake(2)); assert_eq!(a.size, 0);
        let o = va_005fd510(1, 2, 0xDC4DC0);
        assert_eq!(o.init_args, (1, 0, 2)); assert_eq!(o.vtable, 0xDC4DC0);
        let mut got = None;
        va_005fd540(1, 2, 3, &mut |a, b, c| got = Some((a, b, c)));
        assert_eq!(got, Some((1, 2, 3)));
        let mut init = None;
        va_005fd6d0(fake(1), &mut |_, f, s| { *f = fake(10); *s = fake(11); },
            &mut |_, f, s| init = Some((f, s)));
        assert_eq!(init, Some((fake(10), fake(11))));
    }
    #[test] fn t_selection_tail() {
        let mut app = vec![];
        assert!(va_005fd720(fake(1), null(), &mut |p| app.push(p), &mut || panic!()));
        assert_eq!(app.len(), 1);
        assert!(va_005fd720(null(), fake(2), &mut |_| panic!(), &mut || {}));
        assert!(!va_005fd720(null(), null(), &mut |_| panic!(), &mut || panic!()));
        assert_eq!(va_005feff0(), (0.0, 0.0, 0.0));
        assert_eq!(va_005ff430(5).init_arg, 5);
        assert_eq!(va_005ffa60(6).field10, 0);
        let mut n = 0; va_005ffac0(&mut || n += 1); assert_eq!(n, 1);
        let mut tail = None;
        let v = va_005ffc00(44, 28, &mut || {}, &mut |a, b| tail = Some((a, b)));
        assert_eq!(v, 0.0); assert_eq!(tail, Some((28, 44)));
        let mut slots = vec![-1, 5, 0];
        assert_eq!(va_005ffdf0(&mut slots), 3);
        assert_eq!(slots, vec![127, 5, 127]);
        assert_eq!(va_005ffe10(3, 1000, &mut |_, o| { *o = 7; true }), 1007);
        assert_eq!(va_005ffe10(3, 1000, &mut |_, _| false), 0);
        assert!(va_005fff60(4, &mut |k, v| k == v));
    }
}
