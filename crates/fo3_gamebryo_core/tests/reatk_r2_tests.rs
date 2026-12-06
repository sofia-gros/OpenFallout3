//! 期待値は原典トレースの読み取りだけから書いた。
use fo3_gamebryo_core::reatk_r2_blk_a::*;
use fo3_gamebryo_core::reatk_r2_blk_a2::*;
use fo3_gamebryo_core::reatk_r2_blk_e::*;
use fo3_gamebryo_core::reatk_r2_memmove::*;
use std::cell::Cell;

#[test]
fn ad370_transforms_only_status_0_to_4() {
    for (status, expect) in [(0, 20), (4, 20), (5, 10), (-1, 10)] {
        let mut h = StatusHolder { status, stored_value: 10 };
        h.apply_transform(|v| v * 2);
        assert_eq!(h.stored_value, expect, "status={status}");
    }
}

#[test]
fn ad440_resolves_only_type_le_4() {
    let mut r = IdResolver { type_code: 4, id: 7, pointer: 0 };
    r.resolve(|id| id as usize + 100);
    assert_eq!(r.pointer, 107);
    let mut r = IdResolver { type_code: 5, id: 7, pointer: 9 };
    r.resolve(|id| id as usize + 100);
    assert_eq!(r.pointer, 9);
    let mut r = IdResolver { type_code: 0, id: 0, pointer: 9 };
    r.resolve(|_| 555);
    assert_eq!(r.pointer, 0);
}

#[test]
fn af350_ctor_fields() {
    let v = Af350::new(3, 1.5);
    assert_eq!((v.value0c, v.value08, v.value10, v.flag14), (3, 1.5, 0.0, 0));
}

#[test]
fn memmove_forward_and_backward_overlap() {
    unsafe {
        // dest < source: forward
        let mut buf: Vec<[u32; 4]> = (0..6).map(|i| [i, 0, 0, 0]).collect();
        let base = buf.as_mut_ptr();
        move_element_16(base, base.add(2), 3);
        assert_eq!(buf[0][0], 2);
        assert_eq!(buf[2][0], 4);
        // dest > source: backward
        let mut buf2: Vec<u8> = vec![1, 2, 3, 4, 5, 6];
        let b2 = buf2.as_mut_ptr();
        move_bytes(b2.add(2), b2, 3);
        assert_eq!(buf2, vec![1, 2, 1, 2, 3, 6]);
        // count 0: no change; dest==source: no change
        move_bytes(b2, b2, 0);
        move_bytes(b2, b2, 3);
        assert_eq!(buf2, vec![1, 2, 1, 2, 3, 6]);
        // 84-byte records
        let mut rec: Vec<[u32; 21]> = (0..4).map(|i| { let mut a = [0; 21]; a[0] = i; a }).collect();
        let rp = rec.as_mut_ptr();
        move_record_84(rp.add(1), rp, 2);
        assert_eq!(rec[1][0], 0);
        assert_eq!(rec[2][0], 1);
    }
}

#[test]
fn b90b0_growth_rules() {
    let calls = Cell::new(0);
    let mut o = GrowOwner { data_token: 0, count: 0, capacity: 0 };
    let idx = o.push_slot(|n| { assert_eq!(n, 4); 77 }, |_, _| panic!("no resize"));
    assert_eq!((idx, o.data_token, o.capacity, o.count), (0, 77, 4, 1));
    // capacity 4 -> next 8
    o.count = 4;
    let idx = o.push_slot(|_| panic!("no alloc"), |next, cnt| { assert_eq!((next, cnt), (8, 4)); calls.set(1); });
    assert_eq!((idx, o.capacity), (4, 8));
    assert_eq!(calls.get(), 1);
    // capacity 2048 -> +1024
    o.count = 2048; o.capacity = 2048;
    o.push_slot(|_| panic!(), |next, _| assert_eq!(next, 3072));
    assert_eq!(o.capacity, 3072);
}

#[test]
fn b9270_remove_vertex_fixes_adjacency() {
    let mut mesh = VertMesh {
        verts: vec![[0.0; 3], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0]],
        vert_count: 3,
        tris: vec![
            Tri { v: [0; 3], adj: [1, 2, 0], flags: 0b011 },
            Tri { v: [0; 3], adj: [0, 0, 0], flags: 0 },
        ],
    };
    mesh.remove_vertex(1);
    // RemoveAt: n=min(3-1-1,1)=1, copy data[3-1]=data[2] into data[1]; count=2
    assert_eq!(mesh.verts[1], [2.0, 0.0, 0.0]);
    assert_eq!(mesh.vert_count, 2);
    // tri0: k0 adj==idx(1) -> clear (flags bit0 off, adj=0xffff); k1 adj==2==count -> set to idx=1
    assert_eq!(mesh.tris[0].flags & 1, 0);
    assert_eq!(mesh.tris[0].adj[0], 0xffff);
    assert_eq!(mesh.tris[0].adj[1], 1);
    assert_eq!(mesh.tris[0].flags & 2, 2);
    assert_eq!(mesh.tris[1].flags, 0);
}

#[test]
fn bafb0_base_first_then_target_only_when_enabled() {
    let order = Cell::new(0);
    let o = ApplyOwner { has_target: true };
    o.apply_setting(true, |_| order.set(order.get() + 1), |v| { assert!(v); order.set(order.get() + 10); });
    assert_eq!(order.get(), 11);
    let order2 = Cell::new(0);
    o.apply_setting(false, |_| order2.set(1), |_| order2.set(99));
    assert_eq!(order2.get(), 1);
}

#[test]
fn bb620_shrink_path_and_plain_path() {
    // plain path: capacity small, should_shrink false because size > capacity>>2
    let mut a = ItemArray { data: vec![[0, 0], [1, 0], [2, 0], [3, 0]], size: 4, capacity: 4 };
    a.remove_at(1, true, |_| panic!("no alloc"), || panic!("no dealloc"));
    assert_eq!(a.size, 3);
    assert_eq!(a.data[1], [2, 0]);
    // shrink path: capacity 0x900, size 2 -> should_shrink (2 <= 0x900-0x800=0x100), newCap=0x900-0x400=0x500
    let mut big = ItemArray { data: vec![[9, 0]; 0x900], size: 2, capacity: 0x900 };
    big.data[0] = [10, 0]; big.data[1] = [11, 0]; big.data[2] = [12, 0];
    let dealloc = Cell::new(false);
    big.remove_at(0, true, |n| vec![[0, 0]; n as usize], || dealloc.set(true));
    assert_eq!(big.capacity, 0x500);
    assert_eq!(big.size, 1);
    assert!(dealloc.get());
    // second move count = size-1 = 1: new_data[0] = old[1]
    assert_eq!(big.data[0], [11, 0]);
}

#[test]
fn bb6f0_resize_branches() {
    // empty buffer: allocate + capacity updated
    let mut p = PointerArray { buffer: None, size: 0, capacity: 0 };
    p.resize_buffer(8, 0, |n| vec![0; n as usize], |_, _| panic!(), || panic!());
    assert_eq!(p.capacity, 8);
    assert_eq!(p.buffer.as_ref().unwrap().len(), 8);
    // preserve == capacity: reallocate
    let mut p = PointerArray { buffer: Some(vec![1, 2]), size: 2, capacity: 2 };
    p.resize_buffer(4, 2, |_| panic!(), |mut old, n| { old.resize(n as usize, 0); old }, || panic!());
    assert_eq!(p.buffer.as_ref().unwrap().len(), 4);
    // preserve != capacity: allocate+copy+deallocate, capacity NOT updated (canon quirk)
    let mut p = PointerArray { buffer: Some(vec![5, 6, 7]), size: 3, capacity: 3 };
    p.resize_buffer(9, 1, |n| vec![0; n as usize], |_, _| panic!(), || {});
    assert_eq!(p.buffer.as_ref().unwrap()[0], 5);
    assert_eq!(p.capacity, 3);
}

#[test]
fn bb800_request_paths() {
    // a2==0 with ptr and a3!=0: release, clear ptr/hi/lo
    let mut o = RangeOwner { ptr: 50, lo: 3, hi: 7 };
    let r = o.request(0, 1, |_| panic!(), |p| p + 1000);
    assert_eq!((r, o.ptr, o.hi, o.lo), (1050, 0, 0, 0));
    // a2>hi, hi==0: alloc
    let mut o = RangeOwner { ptr: 0, lo: 0, hi: 0 };
    let r = o.request(12, 0, |n| n * 10, |_| panic!());
    assert_eq!((r, o.ptr, o.hi, o.lo), (120, 120, 12, 12));
    // a2>hi, hi!=0: result = a2+lo, hi=a2, then lo=a2
    let mut o = RangeOwner { ptr: 1, lo: 4, hi: 6 };
    let r = o.request(10, 0, |_| panic!(), |_| panic!());
    assert_eq!((r, o.hi, o.lo), (14, 10, 10));
    // a2<lo with a3: result=hi>>2; if a2<=result, result=2*a2, hi=a2
    let mut o = RangeOwner { ptr: 1, lo: 20, hi: 40 };
    let r = o.request(8, 1, |_| panic!(), |_| panic!());
    assert_eq!((r, o.hi, o.lo), (16, 8, 8));
    // lo<=a2<=hi: lo=a2, return hi
    let mut o = RangeOwner { ptr: 1, lo: 2, hi: 9 };
    let r = o.request(5, 0, |_| panic!(), |_| panic!());
    assert_eq!((r, o.lo), (9, 5));
}

#[test]
fn bba50_copy_to_sets_size_and_copies() {
    let mut alloc = |n: u32| vec![[0; 4]; n as usize];
    let mut free = || {};
    let mut resize = |data: &mut Vec<[i32; 4]>, n: u32, _keep: u32| data.resize(n as usize, [0; 4]);
    let src = ElemArray { data: Some(vec![[1, 0, 0, 0], [2, 0, 0, 0]]), count: 2, capacity: 2 };
    let mut dst = ElemArray { data: None, count: 0, capacity: 0 };
    {
        let mut seams = ArraySeams { allocate: &mut alloc, free: &mut free, resize: &mut resize };
        src.copy_to(&mut dst, &mut seams);
    }
    assert_eq!(dst.count, 2);
    assert_eq!(dst.capacity, 2);
    assert_eq!(dst.data.as_ref().unwrap()[1], [2, 0, 0, 0]);
}

#[test]
fn bc940_copy_assigns_refs_with_inc_dec() {
    let mut pool = RefPool { counts: vec![1, 1], destroyed: vec![] };
    let src = vec![Some(1usize), Some(1usize)];
    let mut dst: Vec<Option<usize>> = vec![Some(0), None];
    copy_ref_array(&src, &mut dst, &mut pool, |n, flag| { assert_eq!((n, flag), (2, 1)); });
    // old slot0 target 0 decremented to 0 -> destroyed; target1 incremented twice
    assert_eq!(pool.destroyed, vec![0]);
    assert_eq!(pool.counts[1], 3);
    assert_eq!(dst, src);
}

#[test]
fn bf390_removes_all_matching_and_clears_flag() {
    let mut o = EntryOwner {
        records: vec![FlagRecord { flags: 0x1000 | 0x1 }, FlagRecord { flags: 0x1000 }],
        entries: vec![(7, 0), (8, 1), (7, 1)],
        entry_count: 3,
    };
    assert!(o.remove_by_id(7));
    assert_eq!(o.entry_count, 1);
    assert_eq!(o.entries[0].0, 8);
    assert_eq!(o.records[0].flags, 0x1);
    assert_eq!(o.records[1].flags, 0);
}

#[test]
fn eacb0_kind6_run() {
    // kinds: idx0=6, idx1=6 (flags&4 -> end increments then break), run = [0,1]
    let kinds = [6u8, 6, 6, 3];
    let flags = [0i32, 4, 0, 0];
    let (ok, s, e) = find_kind6_run(4, &flags, |i| Some(kinds[i as usize]), 0);
    assert_eq!((ok, s, e), (true, 0, 1));
    // non-6 start fails
    let (ok, _, _) = find_kind6_run(4, &flags, |i| Some(kinds[i as usize]), 3);
    assert!(!ok);
    // missing info fails
    let (ok, _, _) = find_kind6_run(4, &flags, |_| None, 0);
    assert!(!ok);
    // run to end: kinds all 6, no flag -> end = count-1
    let (ok, s, e) = find_kind6_run(3, &[0, 0, 0], |_| Some(6), 0);
    assert_eq!((ok, s, e), (true, 0, 2));
}

#[test]
fn eb_ctor_family_max_and_defaults() {
    // alloc None -> heap default used; n = max(2,5)=5
    let r = scrap_array_ctor(2, 5, None, || 42, |n| n * 100);
    assert_eq!((r.allocator_token, r.data_token, r.capacity, r.size), (42, 500, 5, 5));
    // n=0 -> no allocate, size stays 0
    let r = scrap_array_ctor(0, 0, Some(7), || panic!(), |_| panic!());
    assert_eq!((r.allocator_token, r.data_token, r.capacity, r.size), (7, 0, 0, 0));
    // reserve>count: capacity=reserve, size=count
    let r = scrap_array_ctor(9, 3, Some(7), || panic!(), |n| n);
    assert_eq!((r.data_token, r.capacity, r.size), (9, 9, 3));
}

#[test]
fn fc120_sum_contributions() {
    let far = 1.0e30f32;
    let rec = FalloffRecord {
        start: Point3 { x: 0.0, y: 0.0, z: 0.0 },
        end: Point3 { x: 0.0, y: 0.0, z: 0.0 },
        radius: 2.0, strength: 3.0, kind: 0,
    };
    // point at start: distance 0 -> (1-0/4)*3 = 3
    let p = Point3 { x: 0.0, y: 0.0, z: 0.0 };
    assert_eq!(sum_falloff(&[rec], &p, far), 3.0);
    // point at distance 1: (1-1/4)*3 = 2.25; two records double it
    let p = Point3 { x: 1.0, y: 0.0, z: 0.0 };
    assert_eq!(sum_falloff(&[rec, rec], &p, far), 4.5);
    // beyond radius: 0; empty: 0
    let p = Point3 { x: 3.0, y: 0.0, z: 0.0 };
    assert_eq!(sum_falloff(&[rec], &p, far), 0.0);
    assert_eq!(sum_falloff(&[], &p, far), 0.0);
    // kind 1 segment: start(0,0,0) end(2,0,0), point (1,1,0): proj=2, len=4, dist=2 - 4/4=1 -> same 2.25
    let seg = FalloffRecord { start: Point3 { x: 0.0, y: 0.0, z: 0.0 }, end: Point3 { x: 2.0, y: 0.0, z: 0.0 }, radius: 2.0, strength: 3.0, kind: 1 };
    let p = Point3 { x: 1.0, y: 1.0, z: 0.0 };
    assert_eq!(sum_falloff(&[seg], &p, far), 2.25);
}
