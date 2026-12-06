//! B115 draft module 1: VA 005e0030..=005e62f0 (see scratch EXPECTATIONS.md).
use std::ptr::NonNull;

pub type Ptr = Option<NonNull<u8>>;
pub fn null() -> Ptr { None }
pub fn fake(v: usize) -> Ptr { NonNull::new(v as *mut u8) }

// VA 005e0030: scrap-array constructor.
pub struct ScrapArray { pub allocator: Ptr, pub buffer: Ptr, pub size: u32, pub capacity: u32 }
pub fn va_005e0030(cap_req: u32, size_req: u32, owner: Ptr,
    default_alloc: &mut dyn FnMut() -> Ptr, allocate: &mut dyn FnMut(u32) -> Ptr) -> ScrapArray {
    let owner = if owner.is_none() { default_alloc() } else { owner };
    let mut cap_req = cap_req;
    if size_req > cap_req { cap_req = size_req; }
    let mut s = ScrapArray { allocator: owner, buffer: null(), size: 0, capacity: 0 };
    if cap_req > 0 { s.buffer = allocate(cap_req); s.capacity = cap_req; }
    if size_req > 0 { s.size = size_req; }
    s
}

// VA 005e0330: append-slot growth.
pub struct AppendArray { pub allocator: Ptr, pub buffer: Ptr, pub size: u32, pub capacity: u32 }
pub fn va_005e0330(s: &mut AppendArray, allocate: &mut dyn FnMut(u32) -> Ptr,
    resize: &mut dyn FnMut(u32, u32)) -> u32 {
    if s.size == s.capacity {
        if s.capacity == 0 { s.buffer = allocate(4); s.capacity = 4; }
        else { let c = if s.capacity > 0x400 { s.capacity + 0x400 } else { s.capacity * 2 };
            resize(c, s.size); s.capacity = c; }
    }
    s.size += 1; s.size - 1
}

// VA 005e0390: obstacle undo data constructor.
pub struct UndoData { pub ids_cap_req: u32, pub info_cap_req: u32, pub flag: u32 }
pub fn va_005e0390() -> UndoData { UndoData { ids_cap_req: 32, info_cap_req: 32, flag: 0 } }

// VA 005e05d0: pair constructor over a shared list.
pub struct Pair05d0 { pub first_args: (u32, u32), pub second_args: (u32, u32), pub list_shared: bool }
pub fn va_005e05d0() -> Pair05d0 { Pair05d0 { first_args: (0x100, 0), second_args: (0x100, 0), list_shared: true } }

// VA 005e0650: destructor releasing each element payload in order.
pub fn va_005e0650(payloads: &[Ptr], release: &mut dyn FnMut(Ptr)) {
    for p in payloads { release(*p); }
}

// VA 005e0720: cutter undo restore.
pub struct MeshSizes { pub vertices: u32, pub triangles: u32 }
pub struct UndoCounts { pub added_tri_count: i32, pub first_added_tri: i32, pub first_added_vert: u32, pub first_added_tri_idx: u32 }
pub fn va_005e0720(mesh: &mut MeshSizes, undo: &UndoCounts,
    remove_range: &mut dyn FnMut(u16, u16)) -> bool {
    if undo.added_tri_count != 0 {
        remove_range(undo.first_added_tri as u16,
            (undo.first_added_tri + undo.added_tri_count - 1) as u16);
    }
    mesh.vertices = undo.first_added_vert;
    mesh.triangles = undo.first_added_tri_idx;
    true
}

// VA 005e3120 / 005e3160: locked value getters (lock id differs).
pub fn va_005e3120(value: Ptr, lock: &mut dyn FnMut(u32), unlock: &mut dyn FnMut()) -> Ptr {
    lock(0xE01BE0); let r = value; unlock(); r
}
pub fn va_005e3160(value: Ptr, lock: &mut dyn FnMut(u32), unlock: &mut dyn FnMut()) -> Ptr {
    lock(0xE01C10); let r = value; unlock(); r
}

// VA 005e31d0: two-stage resource init.
pub struct InitObj { pub a_made: bool, pub b_made: bool }
pub fn va_005e31d0(step1: &mut dyn FnMut() -> bool, step2: &mut dyn FnMut() -> bool) -> Option<InitObj> {
    if !step1() { return None; }
    if !step2() { return None; }
    Some(InitObj { a_made: true, b_made: true })
}

// VA 005e47c0: any-element predicate scan.
pub fn va_005e47c0(count: u32, elem: &dyn Fn(u32) -> Ptr, pred: &mut dyn FnMut(Ptr) -> bool) -> bool {
    let mut result = false;
    for i in 0..count { if pred(elem(i)) { result = true; } }
    result
}

// VA 005e4810: list drain variant A.
#[derive(Clone, Copy)] pub struct NodeA { pub has_next: bool, pub data: Ptr, pub next: i32 }
pub fn va_005e4810(nodes: &[NodeA], visit: &mut dyn FnMut(Ptr, u32), clear: &mut dyn FnMut()) -> bool {
    let mut idx: i32 = if nodes.is_empty() { -1 } else { 0 };
    while idx >= 0 {
        let n = nodes[idx as usize];
        if !(n.has_next || n.data.is_some()) { break; }
        visit(n.data, 0); idx = n.next;
    }
    clear(); true
}
// VA 005e4850: list drain variant B.
pub fn va_005e4850(nodes: &[NodeA], visit: &mut dyn FnMut(Ptr, u32), clear: &mut dyn FnMut()) -> bool {
    let mut idx: i32 = if nodes.is_empty() { -1 } else { 0 };
    while idx >= 0 {
        let n = nodes[idx as usize];
        if !n.has_next && n.data.is_none() { break; }
        visit(n.data, 1); idx = n.next;
    }
    clear(); true
}

// VA 005e4e20: destructor forwarding to cleanup.
pub fn va_005e4e20(cleanup: &mut dyn FnMut()) { cleanup(); }

// VA 005e5280: slot-array constructor with TLS tag guard.
pub struct SlotArray { pub field0c: u32, pub count: u32, pub slots: Vec<u8>, pub tls_index: u32 }
pub fn va_005e5280(count: u32, guard: &mut dyn FnMut(u32), tls_alloc: &mut dyn FnMut() -> u32) -> SlotArray {
    guard(6);
    SlotArray { field0c: 0, count, slots: vec![0; count as usize], tls_index: tls_alloc() }
}

// VA 005e54d0: guarded unique append.
pub fn va_005e54d0(enabled: bool, items: &[Ptr], item: Ptr, append: &mut dyn FnMut(Ptr)) {
    if enabled {
        if items.iter().any(|x| *x == item) { return; }
        append(item);
    }
}

// VA 005e5500 / 005e5520: single forward appends (by value / by reference).
pub fn va_005e5500(value: u32, append: &mut dyn FnMut(u32)) { append(value); }
pub fn va_005e5520(value: u32, append: &mut dyn FnMut(&u32)) { append(&value); }

// VA 005e6030: queue constructor.
pub struct Queue { pub count: u32, pub head: u32, pub tail: u32, pub delete_batch: u32,
    pub deleted_buffers_len: usize, pub manager_threads: u32 }
pub fn va_005e6030(threads: u32, batch: u32, new_entry: &mut dyn FnMut() -> u32) -> Queue {
    let head = new_entry();
    Queue { count: 0, head, tail: head, delete_batch: batch,
        deleted_buffers_len: (threads * 2) as usize, manager_threads: threads }
}

// VA 005e62f0: obstacle constructor.
pub struct Obstacle { pub payload_from_self: bool, pub enabled: bool, pub array: u32, pub unk88: u32 }
pub fn va_005e62f0() -> Obstacle { Obstacle { payload_from_self: true, enabled: true, array: 0, unk88: 0 } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn t_005e0030() {
        let mut nd = 0; let mut na = 0;
        let s = va_005e0030(2, 5, null(), &mut || { nd += 1; fake(9) }, &mut |c| { na = c; fake(3) });
        assert_eq!((nd, na, s.capacity, s.size), (1, 5, 5, 5));
        let s2 = va_005e0030(0, 0, fake(7), &mut || panic!(), &mut |_| panic!());
        assert_eq!((s2.capacity, s2.size), (0, 0));
    }
    #[test] fn t_005e0330() {
        let mut s = AppendArray { allocator: null(), buffer: null(), size: 0, capacity: 0 };
        assert_eq!(va_005e0330(&mut s, &mut |_| fake(1), &mut |_, _| panic!()), 0);
        assert_eq!(s.capacity, 4);
        s.size = 4; let mut rc = 0;
        assert_eq!(va_005e0330(&mut s, &mut |_| panic!(), &mut |c, _| rc = c), 4);
        assert_eq!(rc, 8);
        s.capacity = 0x401; s.size = 0x401;
        assert_eq!(va_005e0330(&mut s, &mut |_| panic!(), &mut |c, _| rc = c), 0x401);
        assert_eq!(rc, 0x401 + 0x400);
    }
    #[test] fn t_005e0390() { let u = va_005e0390(); assert_eq!((u.ids_cap_req, u.info_cap_req, u.flag), (32, 32, 0)); }
    #[test] fn t_005e05d0() { let p = va_005e05d0(); assert_eq!(p.first_args, (0x100, 0)); assert!(p.list_shared); }
    #[test] fn t_005e0650() { let mut v = vec![]; va_005e0650(&[fake(1), fake(2)], &mut |p| v.push(p)); assert_eq!(v.len(), 2); }
    #[test] fn t_005e0720() {
        let mut m = MeshSizes { vertices: 9, triangles: 9 }; let mut got = None;
        let u = UndoCounts { added_tri_count: 3, first_added_tri: 10, first_added_vert: 4, first_added_tri_idx: 7 };
        assert!(va_005e0720(&mut m, &u, &mut |a, b| got = Some((a, b))));
        assert_eq!(got, Some((10, 12))); assert_eq!((m.vertices, m.triangles), (4, 7));
        let u0 = UndoCounts { added_tri_count: 0, ..u };
        assert!(va_005e0720(&mut m, &u0, &mut |_, _| panic!()));
    }
    #[test] fn t_locks() {
        let mut locks = vec![]; let mut unlocks = 0;
        let r = va_005e3120(fake(5), &mut |id| locks.push(id), &mut || unlocks += 1);
        assert_eq!(r, fake(5)); assert_eq!(locks, vec![0xE01BE0]); assert_eq!(unlocks, 1);
        let r = va_005e3160(fake(6), &mut |id| locks.push(id), &mut || {});
        assert_eq!(r, fake(6)); assert_eq!(locks[1], 0xE01C10);
    }
    #[test] fn t_005e31d0() {
        assert!(va_005e31d0(&mut || false, &mut || panic!()).is_none());
        assert!(va_005e31d0(&mut || true, &mut || false).is_none());
        assert!(va_005e31d0(&mut || true, &mut || true).is_some());
    }
    #[test] fn t_005e47c0() {
        assert!(!va_005e47c0(3, &|_| fake(1), &mut |_| false));
        assert!(va_005e47c0(3, &|i| fake(i as usize + 1), &mut |p| p == fake(3)));
    }
    #[test] fn t_drains() {
        let nodes = vec![NodeA { has_next: true, data: fake(1), next: 1 },
                         NodeA { has_next: false, data: null(), next: -1 }];
        let mut v = vec![]; let mut c = 0;
        assert!(va_005e4810(&nodes, &mut |p, f| v.push((p, f)), &mut || c += 1));
        assert_eq!(v.len(), 1); assert_eq!(c, 1);
        let mut v2 = vec![];
        assert!(va_005e4850(&nodes, &mut |p, f| v2.push((p, f)), &mut || {}));
        assert_eq!(v2.len(), 1); assert_eq!(v2[0].1, 1);
    }
    #[test] fn t_misc() {
        let mut n = 0; va_005e4e20(&mut || n += 1); assert_eq!(n, 1);
        let mut g = 0;
        let s = va_005e5280(3, &mut |t| g = t, &mut || 42);
        assert_eq!((g, s.count, s.slots.len(), s.tls_index), (6, 3, 3, 42));
        let mut app = vec![];
        va_005e54d0(false, &[], fake(1), &mut |p| app.push(p)); assert!(app.is_empty());
        va_005e54d0(true, &[fake(1)], fake(1), &mut |p| app.push(p)); assert!(app.is_empty());
        va_005e54d0(true, &[], fake(1), &mut |p| app.push(p)); assert_eq!(app.len(), 1);
        let mut x = 0; va_005e5500(7, &mut |v| x = v); assert_eq!(x, 7);
        let mut y = 0; va_005e5520(8, &mut |v| y = *v); assert_eq!(y, 8);
        let q = va_005e6030(4, 9, &mut || 77);
        assert_eq!((q.head, q.tail, q.deleted_buffers_len, q.delete_batch), (77, 77, 8, 9));
        let o = va_005e62f0(); assert!(o.enabled && o.array == 0 && o.unk88 == 0);
    }
}
