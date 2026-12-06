// トレース期待値テスト B（s03 / s04）— 実装前に原典トレースだけから記述。
use fo3_gamebryo_core::reatk_b1_aa0000a::s03::*;
use fo3_gamebryo_core::reatk_b1_aa0000a::s04::*;
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;
fn log() -> Log { Rc::new(RefCell::new(Vec::new())) }

#[test]
fn t_00aa5440_lookup() {
    let lg = log(); let l2 = lg.clone();
    let mut o = FileLookup { name: Some("dir/file".into()), handle: 0 };
    o.resolve(0, &mut |s| format!("built:{s}"), &mut |_| (7, 8), &mut |a, d, f, p| { l2.borrow_mut().push(format!("{a}:{d}:{f}:{p}")); 42 });
    assert_eq!(o.handle, 42);
    assert_eq!(*lg.borrow(), vec!["0:7:8:built:dir/file"]);
    let mut o = FileLookup { name: None, handle: 5 };
    o.resolve(0, &mut |_| panic!(), &mut |_| panic!(), &mut |_, _, _, _| panic!());
    assert_eq!(o.handle, 5);
}

#[test]
fn t_00aa7f70_compact() {
    // [4,6] ペアは読み飛ばし、7 は次要素ごとコピー
    let mut e = vec![[4, 0, 0], [6, 0, 0], [7, 1, 1], [9, 2, 2], [1, 3, 3]];
    let mut c = EntryCompactor { entries: e.clone(), count: 5 };
    c.compact();
    assert_eq!(c.count, 3);
    assert_eq!(c.entries[0], [7, 1, 1]);
    assert_eq!(c.entries[1], [9, 2, 2]);
    assert_eq!(c.entries[2], [1, 3, 3]);
    e = vec![[1, 0, 0], [2, 0, 0]];
    let mut c = EntryCompactor { entries: e, count: 2 };
    c.compact();
    assert_eq!(c.count, 2);
}

#[test]
fn t_00ab0630_resize() {
    let d = ColorEntry::default_entry();
    let mut a = EntryArray { entries: vec![ColorEntry { color: [1.0, 0.0, 0.0], value: 5, flag: 0 }, d], size: 2, count: 1, capacity: 2 };
    a.resize(2, &mut |_| panic!(), &mut |_| panic!()); // n==capacity は無動作
    assert_eq!(a.size, 2);
    // 縮小: 既定と異なる要素は既定へ戻し count--、size=n。その後再確保し free(old)
    let lg = log(); let l2 = lg.clone(); let l3 = lg.clone();
    a.resize(1, &mut move |cap| { l2.borrow_mut().push(format!("alloc{cap}")); vec![ColorEntry::default_entry(); cap as usize] },
               &mut move |n| l3.borrow_mut().push(format!("free{n}")));
    assert_eq!(a.size, 1); assert_eq!(a.capacity, 1); assert_eq!(a.count, 1);
    assert_eq!(*lg.borrow(), vec!["alloc1", "free2"]);
    // n=0: data は空、free は呼ばれる
    let lg = log(); let l2 = lg.clone();
    a.resize(0, &mut |_| panic!(), &mut move |n| l2.borrow_mut().push(format!("free{n}")));
    assert_eq!(a.capacity, 0); assert!(a.entries.is_empty());
    assert_eq!(*lg.borrow(), vec!["free1"]);
}

#[test]
fn t_00ab43a0_remove_value() {
    let lg = log(); let l2 = lg.clone();
    let mut o = ValueOwner { values: vec![5, 6, 7] };
    o.remove_value(6, &mut move |i, n| l2.borrow_mut().push(format!("erase{i}:{n}")));
    assert_eq!(*lg.borrow(), vec!["erase1:1"]);
    assert_eq!(o.values, vec![5, 7]);
    let mut o = ValueOwner { values: vec![5] };
    o.remove_value(9, &mut |_, _| panic!());
    assert_eq!(o.values, vec![5]);
}

#[test]
fn t_00ab5fe0_trail() {
    let lg = log(); let l2 = lg.clone();
    let o = TrailOwner { threshold: 1.0 };
    o.add_points(3.0, 3, &mut |i| [0.0, 1.5, 2.5][i as usize],
                 &mut move |i, v| l2.borrow_mut().push(format!("{i}={v}")));
    // d: 3.0, 1.5, 0.5 → 閾値 1.0 超えは i=0,1
    assert_eq!(*lg.borrow(), vec!["0=3", "1=3"]);
}

#[test]
fn t_00aa0130_create_attached() {
    let owner = BlockOwner { block: [1, 2, 3, 4, 5, 6, 7, 8, 9] };
    let out = owner.create(4, &mut || BlockObj { block: [0; 9] },
                           &mut |o, a| o.block[0] = a as u32);
    assert_eq!(out.block, [1, 2, 3, 4, 5, 6, 7, 8, 9]); // attach 後に block 全体コピー
}

#[test]
fn t_00ab6050_create_via_base() {
    let lg = log(); let l2 = lg.clone();
    let o = create_via_base(3, &mut || PlainObj { mark: 0 },
                            &mut move |o, a| { o.mark = a; l2.borrow_mut().push("base".into()); });
    assert_eq!(o.mark, 3); assert_eq!(*lg.borrow(), vec!["base"]);
}

#[test]
fn t_string_list_add() {
    let mut s = StringList::new(2, 3);
    s.add("a".into()); s.add("b".into());
    assert!(s.grow_calls.is_empty());
    s.add("c".into()); // index2 >= capacity2 → grow(2+3)
    assert_eq!(s.grow_calls, vec![5]);
    assert_eq!(s.items, vec!["a", "b", "c"]);
}

#[test]
fn t_00ab6110_describe() {
    let lg = log(); let l2 = lg.clone();
    let o = ValueDescriber { value: 0.25 };
    let mut s = StringList::new(8, 1);
    o.describe(&mut s, &mut move |_| l2.borrow_mut().push("base".into()),
               &mut || "LBL".to_string(), &mut |name, v| format!("{name}={v}"));
    assert_eq!(*lg.borrow(), vec!["base"]);
    assert_eq!(s.items, vec!["LBL", "fUpdateDeltaTime=0.25"]);
}

#[test]
fn t_00aaf8a0_clone_fields() {
    let src = FieldObj { field34: 10, field38: 20 };
    let out = src.clone_obj(1, &mut || FieldObj { field34: 0, field38: 0 },
                            &mut |o, _| { o.field34 = 99; o.field38 = 99; });
    assert_eq!(out.field34, 10); assert_eq!(out.field38, 20);
}

#[test]
fn t_00ab5bd0_reg_settings() {
    let mut s = StringList::new(8, 1);
    let total = describe_reg_settings(&mut s, &mut |_| 12,
        &mut |n| n.to_string(), &mut |n, v| format!("{n}={v}"));
    assert_eq!(total, 12);
    assert_eq!(s.items, vec!["RegSettings", "Total RegSettings=12"]);
}

#[test]
fn t_00aa1ea0_update() {
    // mode=0,kind=1: gate 通過。ctx.mode!=3 なので自 mode へ。token 差替時に touch 2 回。子訪問後 mode/token 復元
    let lg = log(); let l2 = lg.clone(); let l3 = lg.clone();
    let node = UpdateNode { active: 1, extra: 0, kind: 1, mode: 7, token: 50, children: vec![60, 0, 61] };
    let mut ctx = UpdateCtx { mode: 0, token: 9 };
    node.update(&mut ctx, &mut move |c, _| l2.borrow_mut().push(format!("visit{c}")),
                &mut move |t| l3.borrow_mut().push(format!("touch{t}")));
    assert_eq!(*lg.borrow(), vec!["touch50", "touch50", "visit60", "visit61"]);
    assert_eq!(ctx.mode, 0); assert_eq!(ctx.token, 9);
    // 非 active かつ extra なし → 何もしない
    let node = UpdateNode { active: 0, extra: 0, kind: 1, mode: 7, token: 50, children: vec![60] };
    let mut ctx = UpdateCtx { mode: 0, token: 9 };
    node.update(&mut ctx, &mut |_, _| panic!(), &mut |_| panic!());
    // kind!=1 で mode が 1/3 以外 → 何もしない
    let node = UpdateNode { active: 1, extra: 0, kind: 2, mode: 7, token: 50, children: vec![60] };
    node.update(&mut ctx, &mut |_, _| panic!(), &mut |_| panic!());
    // mode=3: token 差替なし、mode も変えない
    let lg = log(); let l2 = lg.clone();
    let node = UpdateNode { active: 1, extra: 0, kind: 1, mode: 7, token: 50, children: vec![60] };
    let mut ctx = UpdateCtx { mode: 3, token: 9 };
    node.update(&mut ctx, &mut move |c, _| l2.borrow_mut().push(format!("visit{c}")), &mut |_| panic!());
    assert_eq!(*lg.borrow(), vec!["visit60"]);
    assert_eq!(ctx.mode, 3); assert_eq!(ctx.token, 9);
}

#[test]
fn t_00aabed0_erase() {
    assert!(should_shrink(0x400, 0)); // cap<=0x400 分岐: count(0) <= cap>>2 で true
    assert!(!should_shrink(0x400, 0x101));
    assert!(should_shrink(0x1000, 0x800));
    assert!(!should_shrink(0x1000, 0x801));
    assert!(should_shrink(0x100, 0x40));
    assert!(!should_shrink(0x100, 0x41));
    assert_eq!(shrink_size(0x1000), 0x1000 - 0x400);
    assert_eq!(shrink_size(0x800), 0x400);
    // resize=false: その場で詰める
    let mut a = U16Array { data: vec![1, 2, 3], capacity: 3 };
    a.erase(0, false, &mut |_| panic!());
    assert_eq!(a.data, vec![2, 3]); assert_eq!(a.capacity, 3);
    // resize=true かつ shrink 条件: 新バッファへ index を除いてコピー
    let mut a = U16Array { data: vec![1, 2, 3], capacity: 0x1000 };
    a.erase(1, true, &mut |n| vec![0; n as usize]);
    assert_eq!(a.data, vec![1, 3]); assert_eq!(a.capacity, 0x1000 - 0x400);
}

#[test]
fn t_00ab51d0_destroy() {
    let lg = log(); let l2 = lg.clone(); let l3 = lg.clone();
    let mut s = DtorState { table: 0, value: 9 };
    let r = s.destroy(77, 55, 1, &mut move || l2.borrow_mut().push("base".into()),
                      &mut move |id, sz| l3.borrow_mut().push(format!("free{id}:{sz}")));
    assert_eq!(r, 55); assert_eq!(s.table, 77); assert_eq!(s.value, 0);
    assert_eq!(*lg.borrow(), vec!["base", "free55:100"]); // 0x64 = 100
}

#[test]
fn t_00aa0a00_describe_two() {
    let mut arr = PtrArray::new(1, 1);
    let o = AxisDescriber;
    o.describe(&mut arr, &mut |_| {}, &mut || 100, &mut |name| if name == "Axis" { 200 } else { 0 });
    assert_eq!(arr.items, vec![100, 200]);
    assert_eq!(arr.grow_calls, vec![2]); // 2件目: index1>=max1 → grow(1+grow1)
}

#[test]
fn t_00aa4730_lookup() {
    // TLS にノードがあればそれを使い、なければ確保 seam
    let r = map_lookup(5, &mut || Some(10), &mut || panic!(), &mut |k| (k * 2) as u32,
                       &mut |n, h, k| n == 10 && h == 10 && k == 5);
    assert!(r);
    let r = map_lookup(5, &mut || None, &mut || 20, &mut |k| (k * 2) as u32,
                       &mut |n, h, k| n == 20 && h == 10 && k == 5);
    assert!(r);
}

#[test]
fn t_00aa53e0_dispatch() {
    let lg = log(); let l2 = lg.clone(); let l3 = lg.clone();
    let o = SubDispatch { has_sub: true, sub_value: 33, packed: 0x1_0000, };
    o.dispatch(&mut || 0x1_2345, &mut || 8u8,
               &mut move |kind, v, b, id| l2.borrow_mut().push(format!("{kind},{v},{b},{id}")),
               &mut move || l3.borrow_mut().push("fallback".into()));
    // id=(u16)0x12345=0x2345=9029, b=(packed>>16) as i8 = 1
    assert_eq!(*lg.borrow(), vec!["8,33,1,9029"]);
    let o = SubDispatch { has_sub: false, sub_value: 33, packed: 0 };
    o.dispatch(&mut || panic!(), &mut || panic!(),
               &mut |_, _, _, _| panic!(), &mut || lg.borrow_mut().push("fallback".into()));
    assert_eq!(*lg.borrow(), vec!["8,33,1,9029", "fallback"]);
}

// ---------- s04 ----------

#[test]
fn t_00ab7d50_describe_size() {
    let mut s = StringList::new(8, 1);
    describe_size(&mut s, 42, &mut |_| {}, &mut || "GLBL".to_string(),
                  &mut |n, v| format!("{n}={v}"));
    assert_eq!(s.items, vec!["GLBL", "m_uiSize=42"]);
}

#[test]
fn t_00aa4cc0_pool() {
    let lg = log(); let l2 = lg.clone(); let l3 = lg.clone(); let l4 = lg.clone();
    let p = WorkerPool::new(1, 2, 3,
        &mut move |a, b, c| l2.borrow_mut().push(format!("base{a},{b},{c}")),
        &mut move |id| { l3.borrow_mut().push(format!("make{id}")); id * 100 },
        &mut move |w| l4.borrow_mut().push(format!("start{w}")));
    assert_eq!(*lg.borrow(), vec!["base3,3,12", "make2", "start200", "make3", "start300"]);
    assert_eq!(p.slots, vec![0, 0, 0]); assert_eq!(p.count34, 0); assert_eq!(p.threads, vec![200, 300]);
}

#[test]
fn t_00aabf90_cleanup() {
    let lg = log(); let l2 = lg.clone();
    let c = Cleanup { field28: 0, obj: 9 };
    c.destroy(&mut move |o, a| { l2.borrow_mut().push(format!("v0:{o}:{a}")); 0 });
    assert_eq!(*lg.borrow(), vec!["v0:9:1"]);
    let c = Cleanup { field28: 1, obj: 9 };
    c.destroy(&mut |_, _| panic!());
    let c = Cleanup { field28: 0, obj: 0 };
    c.destroy(&mut |_, _| panic!());
}

#[test]
fn t_00aa70b0_block_copy() {
    let mut s = BlockState { block: [0; 9], flags: 1 };
    s.apply(3, &mut |_| {}, [5; 9]);
    assert_eq!(s.block, [5; 9]);
    let mut s = BlockState { block: [1; 9], flags: 0 };
    s.apply(3, &mut |_| {}, [5; 9]);
    assert_eq!(s.block, [1; 9]);
}

#[test]
fn t_00aaa1d0_palette_swap() {
    let lg = log(); let l2 = lg.clone(); let l3 = lg.clone(); let l4 = lg.clone(); let l5 = lg.clone();
    let mut s = PaletteLink { palette: 10 };
    s.link(&mut move || l2.borrow_mut().push("base".into()), &mut || 20,
           &mut move |p| { l3.borrow_mut().push(format!("dec{p}")); 0 },
           &mut move |p| l4.borrow_mut().push(format!("del{p}")),
           &mut move |p| l5.borrow_mut().push(format!("inc{p}")));
    assert_eq!(s.palette, 20);
    assert_eq!(*lg.borrow(), vec!["base", "dec10", "del10", "inc20"]);
    // 同一 palette: 付け替えなし
    let mut s = PaletteLink { palette: 20 };
    s.link(&mut || {}, &mut || 20, &mut |_| panic!(), &mut |_| panic!(), &mut |_| panic!());
    assert_eq!(s.palette, 20);
    // 旧 rc が 0 でない: delete しない
    let lg = log(); let l2 = lg.clone();
    let mut s = PaletteLink { palette: 10 };
    s.link(&mut || {}, &mut || 20, &mut |_| 3, &mut |_| panic!(),
           &mut move |p| l2.borrow_mut().push(format!("inc{p}")));
    assert_eq!(*lg.borrow(), vec!["inc20"]);
}

#[test]
fn t_00aa7d20_unpack() {
    // m90=src[0]; i=1.. : buffer[25*i-1]=src[i]; i>=m10 で break; 終了後に dealloc
    let lg = log(); let l2 = lg.clone();
    let mut u = Unpacker { m24: 3, m10: 3, m90: 0, buffer: vec![0; 200] };
    u.unpack(&[10, 11, 12, 13], &mut move || l2.borrow_mut().push("dealloc".into()));
    assert_eq!(u.m90, 10);
    assert_eq!(u.buffer[24], 11); assert_eq!(u.buffer[49], 12);
    assert_eq!(u.buffer[74], 0); // i=3 は m10=3 で break
    assert_eq!(*lg.borrow(), vec!["dealloc"]);
    // m24=0: ループ入らず dealloc のみ
    let mut u = Unpacker { m24: 0, m10: 9, m90: 0, buffer: vec![0; 10] };
    u.unpack(&[7], &mut || {});
    assert_eq!(u.m90, 7);
}

#[test]
fn t_00ab5000_flag_clone() {
    let src = FlagClone { extra: 1, flags: 6 };
    let out = src.clone(0, &mut || FlagClone { extra: 0, flags: 0 },
                        &mut |o, _| { o.extra = 5; o.flags = 9; });
    assert_eq!(out.extra, 5); assert_eq!(out.flags, 6);
}

#[test]
fn t_00ab9350_describe_damping() {
    let mut s = StringList::new(8, 1);
    let o = DampingDescriber { damping: 0.5 };
    o.describe(&mut s, &mut |_| {}, &mut || "DLBL".to_string(),
               &mut |n, v| format!("{n}={v}"));
    assert_eq!(s.items, vec!["DLBL", "Damping=0.5"]);
}

#[test]
fn t_00aa39f0_locked_check() {
    let mut sh = Shared { x: 1, y: 2, z: 3 };
    let ok = locked_check(&mut sh, 1, 2, 3, 0x101, &mut |_, _, _| true, &mut |_| {}, &mut |_| 1);
    assert!(!ok); // node flags & 1 → false
    assert_eq!((sh.x, sh.y, sh.z), (0, 0, 0));
    let mut sh = Shared { x: 1, y: 2, z: 3 };
    let ok = locked_check(&mut sh, 1, 2, 3, 0x100, &mut |_, _, _| true, &mut |_| {}, &mut |_| 0);
    assert!(ok);
    let mut sh = Shared { x: 1, y: 2, z: 3 };
    let ok = locked_check(&mut sh, 1, 2, 3, 0x100, &mut |_, _, _| false, &mut |_| panic!(), &mut |_| panic!());
    assert!(!ok); assert_eq!((sh.x, sh.y, sh.z), (0, 0, 0)); // 失敗時も 0 クリアは実行
}

#[test]
fn t_00ab6580_equals() {
    let a = EqObj { floats: [1.0; 6], parts: [EqPart { v: [1, 2, 3, 4] }; 3] };
    let b = EqObj { floats: [1.0; 6], parts: [EqPart { v: [1, 2, 3, 4] }; 3] };
    assert!(a.equals(&b, &mut |_, _| true, &mut |x, y| x.v == y.v));
    let c = EqObj { floats: [1.0, 1.0, 1.0, 1.0, 1.0, 2.0], parts: [EqPart { v: [1, 2, 3, 4] }; 3] };
    assert!(!a.equals(&c, &mut |_, _| true, &mut |x, y| x.v == y.v));
    assert!(!a.equals(&b, &mut |_, _| false, &mut |x, y| x.v == y.v));
    // part 比較は other.part を receiver、self.part を引数として呼ばれる順序を記録
    let lg = log(); let l2 = lg.clone();
    let a2 = EqObj { floats: [0.0; 6], parts: [EqPart { v: [1, 0, 0, 0] }, EqPart { v: [2, 0, 0, 0] }, EqPart { v: [3, 0, 0, 0] }] };
    let b2 = EqObj { floats: [0.0; 6], parts: [EqPart { v: [10, 0, 0, 0] }, EqPart { v: [20, 0, 0, 0] }, EqPart { v: [30, 0, 0, 0] }] };
    let _ = a2.equals(&b2, &mut |_, _| true, &mut move |x, y| { l2.borrow_mut().push(format!("{}:{}", x.v[0], y.v[0])); true });
    assert_eq!(*lg.borrow(), vec!["10:1", "20:2", "30:3"]);
}

#[test]
fn t_init_global_strings() {
    let mut slot = None;
    init_global_bbx(&mut slot, &mut |s| if s == "BBX" { 11 } else { 0 });
    assert_eq!(slot, Some(11));
    let mut slot = None;
    init_global_atp(&mut slot, &mut |s| if s == "ATP" { 12 } else { 0 });
    assert_eq!(slot, Some(12));
}

#[test]
fn t_00ab8b10_create_item() {
    let o = create_item(4, &mut || ItemObj { mark: 0 }, &mut |o, a| o.mark = a);
    assert_eq!(o.mark, 4);
}

#[test]
fn t_00ab9a00_decal_clone() {
    let d = create_decal_clone(9, &mut || DecalNew::default(), &mut |d, p| d.count = p as u16);
    assert_eq!(d.count, 9);
    let d0 = DecalNew::default();
    assert_eq!(d0.count, 0); assert_eq!(d0.list_count, 0);
    assert_eq!(d0.groups, [0; 8]);
}

#[test]
fn t_00aa1f90_dispatch() {
    // primary が処理すれば終了。しなければ list を順に、処理した時点で終了
    let lg = log(); let l2 = lg.clone();
    dispatch_event(5, 100, &[200, 201, 202], 3,
        &mut move |h, _| { l2.borrow_mut().push(format!("h{h}")); h == 201 });
    assert_eq!(*lg.borrow(), vec!["h100", "h200", "h201"]);
    let lg = log(); let l2 = lg.clone();
    dispatch_event(5, 100, &[200], 1, &mut move |h, _| { l2.borrow_mut().push(format!("h{h}")); h == 100 });
    assert_eq!(*lg.borrow(), vec!["h100"]);
    // count=0 なら list を回らない
    let lg = log(); let l2 = lg.clone();
    dispatch_event(5, 100, &[200], 0, &mut move |h, _| { l2.borrow_mut().push(format!("h{h}")); false });
    assert_eq!(*lg.borrow(), vec!["h100"]);
}

#[test]
fn t_00ab0f60_describe_points() {
    let mut s = StringList::new(8, 1);
    describe_points(&mut s, &mut |_| {}, &mut || "PLBL".to_string(),
                    &mut |n| format!("<{n}>"));
    assert_eq!(s.items, vec!["PLBL", "<Center>", "<Extents>"]);
}
