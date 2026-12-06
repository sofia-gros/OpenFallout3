//! トレース先行の期待値テスト（波B1-6 第一群62行・後半）。
use fo3_gamebryo_core::reatk_b1_aa0000::m01::{GrowList, TableState};
use fo3_gamebryo_core::reatk_b1_aa0000::m04::*;
use fo3_gamebryo_core::reatk_b1_aa0000::m05::*;
use fo3_gamebryo_core::reatk_b1_aa0000::m06::*;
use std::cell::RefCell;
use std::rc::Rc;

fn log() -> Rc<RefCell<Vec<&'static str>>> { Rc::new(RefCell::new(Vec::new())) }

// ---- m04 ----
#[test]
fn t_append_kind5_clears_first_byte() {
    // 0x00aa8740: 成長判定→先頭バイト0→kind=5→count増
    let mut l = GrowList { capacity: 1, kinds: vec![], dirty: true };
    let mut grows = Vec::new();
    l.append_kind5(&mut |c, b| grows.push((c, b)));
    assert_eq!(grows, vec![(11, true)]);
    assert!(!l.dirty); assert_eq!(l.kinds, vec![5]);
}
#[test]
fn t_decal_read_sequence() {
    // 0x00ab96c0: 基底→count読→[生成→count読→点列読→点列読]×count
    let lg = Rc::new(RefCell::new(Vec::new()));
    let (a, b, c, d) = (lg.clone(), lg.clone(), lg.clone(), lg.clone());
    let mut counts = vec![2u16, 3u16, 1u16].into_iter();
    let mut ops = DecalOps {
        base: &mut move || a.borrow_mut().push("base"),
        read_u16: &mut move || { b.borrow_mut().push("read"); counts.next().unwrap() },
        create_box: &mut move || { c.borrow_mut().push("create"); 0 },
        read_points: &mut move |second, n| d.borrow_mut().push(if second { "pts2" } else { "pts1" }),
    };
    let total = decal_read(&mut ops);
    assert_eq!(total, 2);
    assert_eq!(*lg.borrow(), vec!["base", "read", "create", "read", "pts1", "pts2", "create", "read", "pts1", "pts2"]);
}
#[test]
fn t_guarded_list_add() {
    let mut calls = 0;
    guarded_list_add(None, &mut |_| calls += 1);
    guarded_list_add(Some(4), &mut |_| calls += 1);
    assert_eq!(calls, 1);
}
#[test]
fn t_create_named_fixed_b() {
    let mut got = Vec::new();
    let id = create_named_fixed_b(0x6666, &mut || 22, &mut |v| got.push(v));
    assert_eq!(id, 22); assert_eq!(got, vec![0x6666]);
}
#[test]
fn t_save_value_write() {
    // 0x00ab9310: 基底→write(value,4,size=4,1)、position += 戻り値
    let mut buf = WriteBuffer { position: 10 };
    let seen = log(); let (a, b) = (seen.clone(), seen.clone());
    save_value(&mut buf, 0xDEAD, &mut move || a.borrow_mut().push("base"), &mut move |v, n| { b.borrow_mut().push("write"); assert_eq!((v, n), (0xDEAD, 4)); 4 });
    assert_eq!(buf.position, 14); assert_eq!(*seen.borrow(), vec!["base", "write"]);
}
#[test]
fn t_clear_ref_array() {
    // 0x00aaab30: 全スロットを順に空化（Someはrelease seam）、size/esize=0
    let mut released = Vec::new();
    let mut arr = RefArray { slots: vec![Some(1), None, Some(3)], effective_size: 9 };
    arr.clear(&mut |id| released.push(id));
    assert_eq!(released, vec![1, 3]);
    assert_eq!(arr.slots, vec![None, None, None]); assert_eq!(arr.effective_size, 0);
}
#[test]
fn t_load_value_read() {
    // 0x00aadaf0: 基底→ベクトルseam→read、position += 戻り値
    let mut buf = WriteBuffer { position: 0 };
    let order = log(); let (a, b, c) = (order.clone(), order.clone(), order.clone());
    let v = load_value(&mut buf, &mut move || a.borrow_mut().push("base"), &mut move || b.borrow_mut().push("vec"),
                       &mut move |n| { c.borrow_mut().push("read"); assert_eq!(n, 4); 4 });
    assert_eq!(*order.borrow(), vec!["base", "vec", "read"]); assert_eq!(buf.position, 4); assert_eq!(v, 4);
}
#[test]
fn t_scalar_deleting_dtor() {
    // 0x00ab5db0: table代入→基底→flags&1 のときだけ delete(0xac)
    let mut s = TableState { table: 0 };
    let mut dels = Vec::new();
    let r = s.scalar_deleting(0xDDDD, 0, &mut || {}, &mut |n| dels.push(n));
    assert_eq!(s.table, 0xDDDD); assert!(dels.is_empty()); assert_eq!(r, 0xDDDD);
    let mut s2 = TableState { table: 0 };
    s2.scalar_deleting(0xDDDD, 1, &mut || {}, &mut |n| dels.push(n));
    assert_eq!(dels, vec![0xac]);
    let mut s3 = TableState { table: 0 };
    s3.scalar_deleting(0xDDDD, 2, &mut || {}, &mut |n| dels.push(n));
    assert_eq!(dels, vec![0xac]);
}
#[test]
fn t_create_named_fixed_c() {
    let mut got = Vec::new();
    let id = create_named_fixed_c(0x7777, &mut || 23, &mut |v| got.push(v));
    assert_eq!(id, 23); assert_eq!(got, vec![0x7777]);
}
#[test]
fn t_flag_clear_forwards() {
    // 0x00aab2b0: flags&1==0 のときだけ転送
    let mut calls = 0;
    flag_clear_forward(1, 5, 6, &mut |a, b| { calls += 1; assert_eq!((a, b), (5, 6)); });
    assert_eq!(calls, 0);
    flag_clear_forward(0, 5, 6, &mut |_, _| calls += 1);
    flag_clear_forward(2, 5, 6, &mut |_, _| calls += 1);
    assert_eq!(calls, 2);
}

// ---- m05 ----
#[test]
fn t_slot_result_is_zero_check() {
    // 0x00aad330: mode=enabled?1:0、幅4で呼び、戻り0→true
    let mut modes = Vec::new();
    assert!(slot_call_is_zero(99, true, &mut |v, w, m| { modes.push((v, w, m)); 0 }));
    assert_eq!(modes, vec![(99, 4, 1)]);
    assert!(!slot_call_is_zero(99, false, &mut |_, _, m| { modes.push((0, 0, m)); 3 }));
    assert_eq!(modes[1].2, 0);
}
#[test]
fn t_create_object_b() { assert_eq!(create_object_b(&mut || 56), 56); }
#[test]
fn t_flag_clear_forward_b() {
    let mut calls = 0;
    flag_clear_forward_b(3, 1, 2, &mut |_, _| calls += 1);
    assert_eq!(calls, 0);
    flag_clear_forward_b(2, 1, 2, &mut |_, _| calls += 1);
    assert_eq!(calls, 1);
}
#[test]
fn t_clone_base_then_field() {
    // 0x00aad660: 基底seamの後に field08 をコピー
    let mut order = Vec::new();
    let src = CloneSrc { field08: 42 };
    let mut dst = CloneDst { field08: 0 };
    src.clone_into(&mut dst, &mut |d| { order.push(d.field08); });
    assert_eq!(order, vec![0]); // 基底呼び出し時点ではまだ未コピー
    assert_eq!(dst.field08, 42);
}
#[test]
fn t_create_object_c() { assert_eq!(create_object_c(&mut || 57), 57); }
#[test]
fn t_create_object_d() { assert_eq!(create_object_d(&mut || 58), 58); }
#[test]
fn t_create_object_e() { assert_eq!(create_object_e(&mut || 59), 59); }
#[test]
fn t_name_globals_texts() {
    // 0x00aa5f20 "BSX" / 0x00ab01f0 "FRN" / 0x00ab7b90 "BSW" / 0x00ab7e40 "PAP" / 0x00aba030 "TXD"
    for (init, text) in [(init_global_bsx as fn(&mut Option<NameHolder>, &mut dyn FnMut(&str) -> String), "BSX"),
                         (init_global_frn, "FRN"), (init_global_bsw, "BSW"), (init_global_pap, "PAP"), (init_global_txd, "TXD")] {
        let mut slot: Option<NameHolder> = None;
        let mut pooled = Vec::new();
        init(&mut slot, &mut |t| { pooled.push(t.to_string()); format!("P:{t}") });
        assert_eq!(pooled, vec![text.to_string()]);
        assert_eq!(slot.unwrap().name, format!("P:{text}"));
    }
}
#[test]
fn t_suffix_parse() {
    // 0x00aa70e0: 末尾の [0-9#@] を剥がし、残りがあれば found、値seamは常時呼ばれる
    let mut seen = Vec::new();
    let (found, value) = suffix_parse("abc123", &mut |s| { seen.push(s.to_string()); s.parse::<i64>().unwrap_or(-1) });
    assert!(found); assert_eq!(value, 123); assert_eq!(seen, vec!["123".to_string()]);
    let (found2, _) = suffix_parse("abc", &mut |s| { seen.push(s.to_string()); 0 });
    assert!(!found2); assert_eq!(seen[1], "");
    let (found3, _) = suffix_parse("a#@", &mut |s| { seen.push(s.to_string()); 7 });
    assert!(found3); assert_eq!(seen[2], "#@");
    let (found4, _) = suffix_parse("x9y", &mut |s| { seen.push(s.to_string()); 0 });
    assert!(!found4); assert_eq!(seen[3], "");
}
#[test]
fn t_info_lines() {
    // 0x00aaa790: 基底→2行追加→holder/object がある場合のみ view
    let mut lines: Vec<String> = Vec::new();
    let mut views = 0;
    info_lines(&mut lines, "G", 1, Some(Some(3)), &mut |l| l.push("base".into()),
               &mut |t| format!("dup:{t}"), &mut |l, id| { views += 1; assert_eq!(id, 3); l.push("view".into()); });
    assert_eq!(lines, vec!["base".to_string(), "dup:G".to_string(), "cull mode ALLPASS".to_string(), "view".to_string()]);
    assert_eq!(views, 1);
    let mut lines2: Vec<String> = Vec::new();
    info_lines(&mut lines2, "G", 0, None, &mut |_| {}, &mut |t| t.to_string(), &mut |_, _| views += 1);
    assert_eq!(lines2, vec!["G".to_string(), "cull mode NORMAL".to_string()]);
    let mut lines3: Vec<String> = Vec::new();
    info_lines(&mut lines3, "G", 5, Some(None), &mut |_| {}, &mut |t| t.to_string(), &mut |_, _| views += 1);
    assert_eq!(lines3[1], "cull mode ALLFAIL".to_string()); assert_eq!(views, 1);
}

// ---- m06 ----
#[test]
fn t_create_named_fixed_d() {
    let mut got = Vec::new();
    let id = create_named_fixed_d(0x8888, &mut || 24, &mut |v| got.push(v));
    assert_eq!(id, 24); assert_eq!(got, vec![0x8888]);
}
#[test]
fn t_data_compare() {
    // 0x00ab4ba0: 基底比較 && field5c && field60（短絡）
    let a = DataCmp { field5c: 1, field60: 2 };
    let b = DataCmp { field5c: 1, field60: 2 };
    assert_eq!(a.compare(&b, &mut |_| true), 1);
    assert_eq!(a.compare(&b, &mut |_| false), 0);
    let c = DataCmp { field5c: 9, field60: 2 };
    assert_eq!(a.compare(&c, &mut |_| true), 0);
    let d = DataCmp { field5c: 1, field60: 9 };
    assert_eq!(a.compare(&d, &mut |_| true), 0);
}
#[test]
fn t_emitter_update() {
    // 0x00ab7810: accepted>0 なら check seam 未呼出で実行。elapsed加算し time を差し替えて呼ぶ
    let mut e = Emitter { accepted: 1, elapsed: 0.5 };
    let mut time = 2.0f32; let mut checks = 0; let mut seen = Vec::new();
    e.update(&mut time, 9, &mut || {}, &mut || { checks += 1; false }, &mut |t, d| seen.push((*t, d)));
    assert_eq!(checks, 0); assert_eq!(e.elapsed, 2.5); assert_eq!(time, 2.0);
    assert_eq!(seen, vec![(2.5, 9)]);
    let mut e2 = Emitter { accepted: 0, elapsed: 0.0 };
    let mut time2 = 1.0f32;
    e2.update(&mut time2, 9, &mut || {}, &mut || false, &mut |_, _| seen.push((0.0, 0)));
    assert_eq!(e2.elapsed, 0.0); assert_eq!(time2, 1.0); assert_eq!(seen.len(), 1);
    let mut e3 = Emitter { accepted: -1, elapsed: 1.0 };
    let mut time3 = 1.0f32;
    e3.update(&mut time3, 9, &mut || {}, &mut || true, &mut |t, _| seen.push((*t, 1)));
    assert_eq!(e3.elapsed, 2.0); assert_eq!(seen[1], (2.0, 1));
}
#[test]
fn t_self_register() {
    // 0x00aa5c40: 基底→byte04=param→word00=0xe89930→大域へ自分を登録→自分を返す
    let mut global: u32 = 0; let mut calls = 0;
    let mut obj = SelfReg { word00: 0, byte04: 0 };
    let r = obj.self_register(0xAB, 1234, &mut global, &mut || calls += 1);
    assert_eq!(calls, 1); assert_eq!(obj.byte04, 0xAB); assert_eq!(obj.word00, 0xe89930);
    assert_eq!(global, 1234); assert_eq!(r, 1234);
}
#[test]
fn t_byte_compare() {
    // 0x00aa9880: 基底が false→0。true→ AE,AF,AD の順で全一致なら1
    let a = ByteCmp { ad: 1, ae: 2, af: 3 };
    let b = ByteCmp { ad: 1, ae: 2, af: 3 };
    assert_eq!(a.compare_bytes(&b, &mut |_| false), 0);
    assert_eq!(a.compare_bytes(&b, &mut |_| true), 1);
    let c = ByteCmp { ad: 9, ae: 2, af: 3 };
    assert_eq!(a.compare_bytes(&c, &mut |_| true), 0);
    let d = ByteCmp { ad: 1, ae: 2, af: 9 };
    assert_eq!(a.compare_bytes(&d, &mut |_| true), 0);
}
#[test]
fn t_buffer_deleting_dtor() {
    // 0x00aaac90: 要素破棄seam→flags&1 のときだけ free seam→自分を返す
    let mut frees = 0; let mut dtors = 0;
    let r = buffer_deleting(77, 0, &mut || dtors += 1, &mut || frees += 1);
    assert_eq!((dtors, frees, r), (1, 0, 77));
    buffer_deleting(77, 1, &mut || dtors += 1, &mut || frees += 1);
    assert_eq!((dtors, frees), (2, 1));
}
#[test]
fn t_name_compare() {
    // 0x00ab9c70: 基底 false→false。名前どちらか無し→false。大文字小文字無視で比較
    assert!(name_eq(Some("AbC"), Some("aBc"), &mut || true));
    assert!(!name_eq(Some("AbC"), Some("aBd"), &mut || true));
    assert!(!name_eq(None, Some("x"), &mut || true));
    assert!(!name_eq(Some("x"), None, &mut || true));
    assert!(!name_eq(Some("x"), Some("x"), &mut || false));
}
#[test]
fn t_create_with_context() {
    // 0x00aba3c0: 生成→初期化seam(result,context)→自分の配列を結果へコピー→返す
    let order = Rc::new(RefCell::new(Vec::new())); let (a, b) = (order.clone(), order.clone());
    let src = ArraySrc { values: vec![4, 5] };
    let out = src.create_with_context(31, &mut move |ctx| { a.borrow_mut().push(ctx); CreatedObj { values: Vec::new() } },
                                      &mut move |_o, ctx| b.borrow_mut().push(ctx + 100));
    assert_eq!(*order.borrow(), vec![31, 131]); assert_eq!(out.values, vec![4, 5]);
}
