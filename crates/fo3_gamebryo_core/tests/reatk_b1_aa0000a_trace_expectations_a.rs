// トレース期待値テスト A（s01 / s02）— 実装前に原典トレースだけから記述。
use fo3_gamebryo_core::reatk_b1_aa0000a::s01::*;
use fo3_gamebryo_core::reatk_b1_aa0000a::s02::*;
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;
fn log() -> Log { Rc::new(RefCell::new(Vec::new())) }

#[test]
fn t_00aa6560_order() {
    // table差替 → Suspend(thread) → Close(thread) → Close(handle1c) → Close(handle10)
    let lg = log(); let l2 = lg.clone(); let l3 = lg.clone();
    let mut s = ThreadCleanup { table: 0, thread: 11, handle10: 12, handle1c: 13 };
    s.shutdown(99, &mut move |h| l2.borrow_mut().push(format!("suspend{h}")),
               &mut move |h| l3.borrow_mut().push(format!("close{h}")));
    assert_eq!(s.table, 99);
    assert_eq!(*lg.borrow(), vec!["suspend11", "close11", "close13", "close12"]);
}

#[test]
fn t_00ab4be0_order() {
    // prep(handle) → read(reader,self) で result → read(reader,linked) の値を result へ書く
    let lg = log(); let l2 = lg.clone(); let l3 = lg.clone(); let l4 = lg.clone();
    let mut o = LinkOwner { id: 100, linked: 200 };
    o.duplicate(7, 8,
        &mut move |h| l2.borrow_mut().push(format!("prep{h}")),
        &mut move |reader, src| { l3.borrow_mut().push(format!("read{reader}:{src}")); if src == 100 { 300 } else { 400 } },
        &mut move |dst, v| l4.borrow_mut().push(format!("write{dst}={v}")));
    assert_eq!(*lg.borrow(), vec!["prep7", "read8:100", "read8:200", "write300=400"]);
}

#[test]
fn t_00aaa9d0_rotation() {
    // in=(0, arg1*100, 0), (sn,cs) を seam から。r.x=-sn*in.y, r.y=cs*in.y, r.z=0
    let r = rotate_to_global(2.0, 0.5, &mut |_a| (0.5f32, 0.25f32));
    assert_eq!(r, [-100.0, 50.0, 0.0]);
}

#[test]
fn t_00aaaa60_clone() {
    // 新規は kind=4000 strength=1.0 → 基底複製 → strength を自値で上書き
    let src = ModifierClone { kind: 1, strength: 3.5 };
    let out = src.clone_modifier(&mut |o| { o.kind = 7; o.strength = 9.0; });
    assert_eq!(out.kind, 7);
    assert_eq!(out.strength, 3.5);
}

#[test]
fn t_00ab5650_destroy() {
    let lg = log(); let l2 = lg.clone(); let l3 = lg.clone();
    let mut o = ScalarDtor { table: 0 };
    let r = o.destroy(0xE8B15C, 55, 0, &mut move || l2.borrow_mut().push("base".into()),
                      &mut move |id, sz| l3.borrow_mut().push(format!("free{id}:{sz}")));
    assert_eq!(r, 55); assert_eq!(o.table, 0xE8B15C);
    assert_eq!(*lg.borrow(), vec!["base"]);
    let lg = log(); let l2 = lg.clone();
    let mut o = ScalarDtor { table: 0 };
    o.destroy(1, 55, 1, &mut || {}, &mut move |id, sz| l2.borrow_mut().push(format!("free{id}:{sz}")));
    assert_eq!(*lg.borrow(), vec!["free55:212"]); // 0xd4 = 212
}

#[test]
fn t_00ab6d10_load_order() {
    let lg = log(); let l2 = lg.clone(); let l3 = lg.clone();
    let mut s = StreamLoad { value: 0.0 };
    let n = s.load(&mut move || l2.borrow_mut().push("base".into()),
                   &mut move || l3.borrow_mut().push("member".into()),
                   &mut |v| { *v = 1.25; 4 });
    assert_eq!(n, 4); assert_eq!(s.value, 1.25);
    assert_eq!(*lg.borrow(), vec!["base", "member", "member"]);
}

#[test]
fn t_00aa48b0_stages() {
    let lg = log(); let l2 = lg.clone(); let l3 = lg.clone();
    let mut t = StageTask { stage: 0 };
    t.run(&mut move || l2.borrow_mut().push("slot".into()),
          &mut move || l3.borrow_mut().push("finish".into()));
    assert_eq!(t.stage, 5);
    assert_eq!(*lg.borrow(), vec!["slot", "finish"]);
}

#[test]
fn t_00aae920_gate() {
    assert!(!type_gate(None, 9, &mut |_| 9, &mut |_, _| true));
    assert!(!type_gate(Some(3), 9, &mut |_| 8, &mut |_, _| true));
    assert!(type_gate(Some(3), 9, &mut |_| 9, &mut |a, b| a == b));
}

#[test]
fn t_00ab9fe0_equals() {
    let a = ItemList { items: vec![1, 2, 3] };
    assert!(!a.equals(None));
    assert!(!a.equals(Some(&ItemList { items: vec![1, 2] })));
    assert!(!a.equals(Some(&ItemList { items: vec![1, 9, 3] })));
    assert!(a.equals(Some(&ItemList { items: vec![1, 2, 3] })));
}

#[test]
fn t_00aab2c0_flag_gate() {
    let lg = log(); let l2 = lg.clone();
    let mut f = FlaggedCall { flags: 1 };
    f.call(1, 2, &mut move |a, b| l2.borrow_mut().push(format!("{a},{b}")));
    assert!(lg.borrow().is_empty());
    let mut f = FlaggedCall { flags: 2 };
    f.call(1, 2, &mut |a, b| lg.borrow_mut().push(format!("{a},{b}")));
    assert_eq!(*lg.borrow(), vec!["1,2"]);
}

#[test]
fn t_00aad1b0_builder() {
    // measure >= 0 の時だけ build_points、最後に finish は常時
    let lg = log(); let l2 = lg.clone(); let l3 = lg.clone();
    let b = PointsBuilder::new(4, 77, [1.0, 2.0, 3.0],
        &mut || 0.0, &mut move || l2.borrow_mut().push("build".into()),
        &mut move || l3.borrow_mut().push("finish".into()));
    assert_eq!(b.count, 4); assert_eq!(b.points_id, 77);
    assert_eq!(b.position, [1.0, 2.0, 3.0]);
    assert_eq!(*lg.borrow(), vec!["build", "finish"]);
    let lg = log(); let l2 = lg.clone();
    let _ = PointsBuilder::new(1, 1, [0.0; 3], &mut || -1.0,
        &mut move || l2.borrow_mut().push("build".into()), &mut || {});
    assert!(lg.borrow().is_empty());
}

#[test]
fn t_00ab6440_create() {
    let o = create_float_object(5, &mut |o, a| { o.values[0] = a as f32; });
    assert_eq!(o.values[0], 5.0);
    assert!(o.values[1..].iter().all(|v| *v == 0.0));
    assert_eq!(o.values.len(), 12);
}

#[test]
fn t_00aadeb0_partial_copy() {
    let src = BigObj { field_fc: 1, field_100: 2, field_104: 3 };
    let out = src.copy_partial(&mut || BigObj { field_fc: 9, field_100: 9, field_104: 9 });
    assert_eq!(out.field_fc, 1); assert_eq!(out.field_100, 2);
    assert_eq!(out.field_104, 9); // 0x104 はコピーされない
}

#[test]
fn t_create_seams() {
    assert_eq!(create_default_object(&mut || 42), 42);       // 00ab7ac0
    assert_eq!(create_plain_object(&mut || 43), 43);         // 00ab5f10
    assert_eq!(create_update_object(&mut || 44), 44);        // 00ab6be0
}

// ---------- s02 ----------

#[test]
fn t_00aa2be0_queues() {
    // TLS を 6 にして構築し元へ戻す。count=0, size=n, queues を順に生成
    let mut tls = 123i32;
    let q = QueueSet::construct(3, 10, 20, &mut tls, &mut |a, b| a + b);
    assert_eq!(tls, 123);
    assert_eq!(q.count, 0); assert_eq!(q.size, 3);
    assert_eq!(q.queues, vec![30, 30, 30]);
}

#[test]
fn t_00ab61a0_group_copy() {
    let src = Grouped { groups: [[1, 2, 3, 4]; 3], values: [1.0, 2.0, 3.0, 4.0, 5.0, 6.0] };
    let mut dst = Grouped::default();
    src.copy_to(&mut dst, &mut |d| { d.groups[0][0] = 99; d.values[0] = 99.0; });
    assert_eq!(dst.groups, [[1, 2, 3, 4]; 3]);
    assert_eq!(dst.values, [1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
}

#[test]
fn t_00aa0ae0_dual() {
    let lg = log(); let l2 = lg.clone(); let l3 = lg.clone(); let l4 = lg.clone();
    dual_set(7, &mut move |v| l2.borrow_mut().push(format!("g{v}")),
             &mut move |v| l3.borrow_mut().push(format!("a{v}")),
             &mut move |v| l4.borrow_mut().push(format!("b{v}")));
    assert_eq!(*lg.borrow(), vec!["g7", "a7", "b7"]);
}

#[test]
fn t_00aa80d0_grow() {
    // データなし: Allocate し capacity=newCapacity
    let mut b = Buffer::default();
    let ev = b.grow(10, 0);
    assert_eq!(ev, "alloc_new"); assert_eq!(b.capacity, 10);
    // count==capacity: Reallocate（capacity は原典どおり更新されない）
    let mut b = Buffer { items: vec![1, 2], capacity: 2, has_data: true };
    let ev = b.grow(8, 2);
    assert_eq!(ev, "realloc"); assert_eq!(b.capacity, 2); assert_eq!(b.items, vec![1, 2]);
    // それ以外: Allocate+copy(count)+Free、capacity は更新されない
    let mut b = Buffer { items: vec![1, 2, 3], capacity: 5, has_data: true };
    let ev = b.grow(9, 2);
    assert_eq!(ev, "alloc_copy"); assert_eq!(b.items, vec![1, 2]); assert_eq!(b.capacity, 5);
}

#[test]
fn t_00aac320_search() {
    let s = RecordSet { entries: vec![Triple { first: 1, second: 2, third: 3 }, Triple { first: 4, second: 5, third: 6 }], count: 2 };
    assert!(s.any_match(0, 0, &mut |_, _, a, b, c| a == 4 && b == 5 && c == 6));
    assert!(!s.any_match(0, 0, &mut |_, _, _, _, _| false));
    let s0 = RecordSet { entries: vec![], count: 0 };
    assert!(!s0.any_match(0, 0, &mut |_, _, _, _, _| true));
    let sn = RecordSet { entries: vec![Triple { first: 1, second: 1, third: 1 }], count: -3 };
    assert!(!sn.any_match(0, 0, &mut |_, _, _, _, _| true));
}

#[test]
fn t_00aba1f0_named_array() {
    let a = NamedArray::new("global_name", 0, &mut |_| panic!("alloc called"));
    assert_eq!(a.capacity, 0); assert_eq!(a.name, "global_name");
    let a = NamedArray::new("n", 4, &mut |c| c * 10);
    assert_eq!(a.capacity, 4); assert_eq!(a.alloc_result, 40);
}

#[test]
fn t_00aa8030_plane_sets() {
    let v = construct_plane_sets(3);
    assert_eq!(v.len(), 3);
    assert!(v.iter().all(|p| p.active_planes == 63));
    assert!(construct_plane_sets(0).is_empty());
    // 負数 count は原典でも unsigned 化で巨大回数になるため、テストでは回さない（トレース注記として STATUS/MAPPING に記録）。
}

#[test]
fn t_00aa6490_thread_host() {
    let lg = log(); let l2 = lg.clone();
    let h = ThreadHost::new(Some("worker"), &mut || (55, 56),
                            &mut move |id, name| l2.borrow_mut().push(format!("{id}:{name}")));
    assert_eq!(h.wake, (0, 0x7fff_ffff)); assert_eq!(h.lock_sem, (1, 1));
    assert_eq!(h.thread, 55); assert_eq!(h.thread_id, 56);
    assert_eq!(*lg.borrow(), vec!["56:worker"]);
    let lg = log(); let l2 = lg.clone();
    let _ = ThreadHost::new(None, &mut || (1, 2), &mut move |id, name| l2.borrow_mut().push(format!("{id}:{name}")));
    assert!(lg.borrow().is_empty());
}

#[test]
fn t_00aae690_detach() {
    let mut n = SlotNode { slots: vec![10, 20, 30] };
    let r = n.detach(5, &mut |_| Some((77, 1)));
    assert_eq!(r, Some(77)); assert_eq!(n.slots, vec![10, -1, 30]);
    let r = n.detach(5, &mut |_| None);
    assert_eq!(r, None); assert_eq!(n.slots, vec![10, -1, 30]);
}

#[test]
fn t_00ab5680_light_clone() {
    // values をコピーしてから基底複製（基底が values を触れば上書きされる順序）
    let src = LightClone { values: [1, 2, 3, 4] };
    let out = src.clone_light(0, &mut |o, _| { o.values[0] = 99; });
    assert_eq!(out.values, [99, 2, 3, 4]);
}

#[test]
fn t_00ab8880_fill_reverse() {
    let lg = log(); let l2 = lg.clone(); let l3 = lg.clone(); let l4 = lg.clone();
    let o = FillOwner { values: vec![10, 20, 30], count: 3 };
    o.fill(&mut move || l2.borrow_mut().push("base".into()),
           &mut move |n| l3.borrow_mut().push(format!("init{n}")),
           &mut move |i, v| l4.borrow_mut().push(format!("set{i}={v}")));
    assert_eq!(*lg.borrow(), vec!["base", "init3", "set2=30", "set1=20", "set0=10"]);
    let lg = log(); let l2 = lg.clone();
    let o = FillOwner { values: vec![], count: 0 };
    o.fill(&mut move || l2.borrow_mut().push("base".into()), &mut |_| panic!(), &mut |_, _| panic!());
    assert_eq!(*lg.borrow(), vec!["base"]);
}

#[test]
fn t_00ab95d0_decal_copy() {
    let mut g = BoxGroup::default(); g.count = 2;
    g.first[0] = [1.0, 2.0, 3.0]; g.second[1] = [4.0, 5.0, 6.0];
    let src = DecalData { count: 1, groups: vec![g] };
    let mut dst = DecalData { count: 0, groups: vec![BoxGroup::default()] };
    src.copy_to(&mut dst, &mut |_| {}, &mut || BoxGroup::default());
    assert_eq!(dst.count, 1); assert_eq!(dst.groups[0].count, 2);
    assert_eq!(dst.groups[0].first[0], [1.0, 2.0, 3.0]);
    assert_eq!(dst.groups[0].second[1], [4.0, 5.0, 6.0]);
}

#[test]
fn t_00ab97d0_write_records() {
    // init → header(2) → 各 record: header(2), +4 payload(count*12), +0x64 payload(count*12)。offset は戻り値累算
    let lg = log(); let l2 = lg.clone();
    let mut w = RecordWriter { offset: 0 };
    w.write_all(1, &[2], &mut || {}, &mut move |tag, len| { l2.borrow_mut().push(format!("{tag}:{len}")); len as i32 });
    assert_eq!(*lg.borrow(), vec!["hdr:2", "rec:2", "body4:24", "body64:24"]);
    assert_eq!(w.offset, 2 + 2 + 24 + 24);
}

#[test]
fn t_00aa5000_paged_set() {
    let lg = log(); let l2 = lg.clone();
    let p = PagedSet::new(&mut move |a, b, c| l2.borrow_mut().push(format!("base{a},{b},{c}")),
                          &mut |a, b, c| a + b + c, &mut |i| 1000 + i);
    assert_eq!(*lg.borrow(), vec!["base10,1,24"]);
    assert_eq!(p.unk40, 6); assert_eq!(p.unk44, 0); assert_eq!(p.unk48, 0);
    assert_eq!(p.helper, 21); assert_eq!(p.first_data, 1000);
}

#[test]
fn t_00aa54e0_load_resource() {
    let o = ResourceOwner { name: None, handle: Some(9) };
    assert_eq!(o.load(1, 2, &mut |a, h, _, _| a as u32 + h, &mut |_| panic!(), &mut |_, _| panic!()), 10);
    let o = ResourceOwner { name: Some("x".into()), handle: None };
    // arg1==0 → build_path、else copy。どちらも open(path, arg2)
    assert_eq!(o.load(0, 3, &mut |_, _, _, _| panic!(), &mut |s| format!("built:{s}"), &mut |p, a| if p == "built:x" && a == 3 { 77 } else { 0 }), 77);
    assert_eq!(o.load(1, 3, &mut |_, _, _, _| panic!(), &mut |s| format!("built:{s}"), &mut |p, a| if p == "x" && a == 3 { 78 } else { 0 }), 78);
    let o = ResourceOwner { name: None, handle: None };
    assert_eq!(o.load(0, 0, &mut |_, _, _, _| panic!(), &mut |_| panic!(), &mut |_, _| panic!()), 0);
}

#[test]
fn t_00aa9a50_flag_node() {
    let owner = FlagNode { table: 0, flag_ac: 0, flag_ad: 5, flag_ae: 6, flag_af: 7 };
    let n = owner.create(3, 999, &mut |_, _| {}, &mut |node, f| node.flag_ad = f);
    assert_eq!(n.table, 999);
    assert_eq!(n.flag_ae, 6); assert_eq!(n.flag_af, 7); assert_eq!(n.flag_ad, 5);
    // 生成直後デフォルト: ae=0, af=0xff, ad=0, ac=1
    let d = FlagNode::new_default(999, &mut || {});
    assert_eq!(d.flag_ae, 0); assert_eq!(d.flag_af, 0xff); assert_eq!(d.flag_ad, 0); assert_eq!(d.flag_ac, 1);
}
