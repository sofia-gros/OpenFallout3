use reatk_b1_500000a::batch_a::*;
use reatk_b1_500000a::batch_b::*;
use reatk_b1_500000a::batch_c::*;
use reatk_b1_500000a::batch_d::*;

#[test]
fn d_weather_count() {
    // chunk 25 -> count 2 ; chunk 11 -> count 0 (no ops)
    let mut out: Vec<WeatherEntry> = Vec::new();
    let mut cleared = 0;
    {
        let mut ops = WeatherOps {
            clear: &mut || cleared += 1,
            read: &mut |_n| vec![WeatherData { weather: 1, chance: 5, global: 2 }, WeatherData { weather: 3, chance: 6, global: 4 }],
            resolve_id: &mut |_| {},
            lookup: &mut |id| id + 100,
            cast: &mut |id, _tag| id,
            push: &mut |v, e| v.push(e),
            sort: &mut |_| {},
        };
        load_weather_list(true, Some((25, false)), true, &mut out, &mut ops);
    }
    assert_eq!(cleared, 1);
    assert_eq!(out.len(), 2);
    assert_eq!(out[0].chance, 5);
    assert_eq!(out[0].weather, 101);
    let mut out2: Vec<WeatherEntry> = Vec::new();
    let mut cleared2 = 0;
    {
        let mut ops = WeatherOps {
            clear: &mut || cleared2 += 1,
            read: &mut |_n| vec![],
            resolve_id: &mut |_| {},
            lookup: &mut |id| id,
            cast: &mut |id, _| id,
            push: &mut |v, e| v.push(e),
            sort: &mut |_| {},
        };
        load_weather_list(true, Some((11, false)), true, &mut out2, &mut ops);
    }
    assert_eq!(cleared2, 0);
    assert!(out2.is_empty());
}

#[test]
fn d_form_list_acf0() {
    let mut list = FormListLoad { items: vec![], count20: 0 };
    let mut flags: Vec<u32> = Vec::new();
    let mut ids = vec![7u32, 7u32].into_iter();
    load_form_list(&mut list, true, &mut || {}, &mut |l| { l.items.clear(); }, &mut || 2, &mut || ids.next().unwrap(), &mut |id| Some(id), &mut |f| flags.push(f));
    assert_eq!(list.count20, 1);
    assert_eq!(list.items, vec![7]);
    assert_eq!(flags, vec![0x8000_0000]);
}

#[test]
fn d_set_at() {
    let mut a = CloneArray::default();
    a.data = vec![None, None]; a.count = 2;
    a.set_at(0, Some(9)); assert_eq!(a.live, 1);
    a.set_at(0, None); assert_eq!(a.live, 0);
    a.set_at(5, Some(1)); assert_eq!(a.count, 6); assert_eq!(a.live, 1);
}

#[test]
fn d_flags_b530() {
    let src = CopySelf { m2c: 3, flags38: 0b01, m3c: 4, list: vec![] };
    let mut dst = CopySelf::default();
    copy_form_b530(&mut dst, &src, &[], &mut || {}, &mut || {});
    assert_eq!(dst.flags38, 1);
    assert_eq!(dst.m2c, 3);
}

#[test]
fn d_eval_n_z_g() {
    let mut seams = EvalSeams {
        resolve: &mut |_| Some(EvalRef { object: Some(EvalObj { ty: 0, id: 1, value: 4.5, link: 0, list: None, extra: false }), value: 0 }),
        extra_lookup: &mut |_, _| None,
        lookup_cmd: &mut |_| None,
        parse_params: &mut |_, _| {},
        execute: &mut |_, _, _| true,
        list_eval: &mut |_, _| 9.0,
        free_obj: &mut |_| {},
    };
    let mut out = 0.0; let mut pos = 0;
    let data = [b'n', 0xfd, 0xff, 0xff, 0xff];
    assert!(eval_expr(&mut out, &data, &mut pos, None, Some(1), 0, false, &mut seams));
    assert_eq!(out, -3.0); assert_eq!(pos, 5);
    let mut out = 0.0; let mut pos = 0;
    let mut d2 = vec![b'z']; d2.extend_from_slice(&2.5f64.to_bits().to_le_bytes());
    assert!(eval_expr(&mut out, &d2, &mut pos, None, Some(1), 0, false, &mut seams));
    assert_eq!(out, 2.5); assert_eq!(pos, 9);
    let mut out = 0.0; let mut pos = 0;
    let data = [b'G', 0, 0];
    assert!(eval_expr(&mut out, &data, &mut pos, None, Some(1), 0, false, &mut seams));
    assert_eq!(out, 4.5);
    // unknown tag -> false
    let mut out = 0.0; let mut pos = 0;
    let data = [b'q', 0, 0];
    assert!(!eval_expr(&mut out, &data, &mut pos, None, Some(1), 0, false, &mut seams));
    // 'f' -> list eval 9.0
    let mut out = 0.0; let mut pos = 0;
    let data = [b'f', 0, 0];
    assert!(eval_expr(&mut out, &data, &mut pos, None, Some(7), 0, false, &mut seams));
    assert_eq!(out, 9.0);
}

#[test]
fn d_simple_evals() {
    let mut r = 0.0;
    assert!(eval_12f50(Some((true, true)), &mut r)); assert_eq!(r, 1.0);
    assert!(eval_12f50(Some((false, true)), &mut r)); assert_eq!(r, 0.0);
    let mut out = 99.0; let mut log = Vec::new();
    assert!(eval_f130(None, false, &mut log, &mut out)); assert_eq!(out, 99.0);
    let mut r = 0.0;
    assert!(eval_10880(None, None, false, false, &mut log, &mut r)); assert_eq!(r, -1.0);
    assert!(eval_10880(Some((true, 3)), Some(8), false, false, &mut log, &mut r)); assert_eq!(r, 3.0);
    let mut r = 0.0;
    assert!(eval_12420(Some((true, 5)), 5, false, &mut log, &mut r)); assert_eq!(r, 1.0);
    assert!(eval_12420(Some((true, 5)), 6, false, &mut log, &mut r)); assert_eq!(r, 0.0);
    let mut r = 0.0;
    assert!(eval_ec60(Some([1.0, 2.0, 3.0]), 0x59, false, &mut log, &mut r)); assert_eq!(r, 2.0);
}

#[test]
fn d_script_differs() {
    let a = ScriptCmp { byte_count: 2, ref_id: 1, compiled: 1, bytecode: vec![1, 2], source: Some("ab".into()), refs: vec![Some(3)] };
    assert!(!script_differs_17360(&a, Some(&a)));
    let mut b = a.clone(); b.bytecode[1] = 9;
    assert!(script_differs_17360(&a, Some(&b)));
    assert!(script_differs_17360(&a, None));
}

#[test]
fn d_var_cache() {
    let vars = vec![Some((5u32, 2.5f64)), None];
    let mut cache = VarCache { list: 0, id: 0, var: None };
    let mut log = Vec::new();
    assert_eq!(var_value_16810(1, &vars, 5, &mut cache, &mut log), 2.5);
    assert_eq!(var_value_16810(1, &vars, 9, &mut cache, &mut log), 0.0);
}

#[test]
fn d_read_line() {
    let mut buf = LineBuf { line: vec![], size: 0, value_before: 0, trailing: 0 };
    let n = read_line_9fb0(b"ab ;x\ncd", &mut buf, &mut || {});
    assert_eq!(n, 6);
    assert_eq!(&buf.line[..buf.size], b"ab");
    let mut buf2 = LineBuf { line: vec![], size: 0, value_before: 0, trailing: 0 };
    let n2 = read_line_9fb0(b"  ", &mut buf2, &mut || {});
    assert_eq!(n2, 0);
}

#[test]
fn d_postfix() {
    let table = OpTable { texts: vec!["(".into(), ")".into()], priorities: vec![0, 0] };
    let tokens: Vec<(String, i32)> = vec![("A".into(), 16), ("(".into(), 0), ("B".into(), 16), (")".into(), 1), ("".into(), 16)];
    let mut err = 0;
    let r = to_postfix_d7f0(&tokens, &table, false, &mut err, &mut |_| {});
    assert_eq!(r, Some((" A B".to_string(), 4)));
}

#[test]
fn d_pick_sound() {
    let files = vec!["a".to_string(), "b".to_string(), "c".to_string()];
    let mut sel = 0usize;
    let s = pick_sound_bb10(&files, "def", &mut sel, &mut |_| 0);
    assert_eq!(s, "b"); assert_eq!(sel, 1);
}

#[test]
fn d_arrange() {
    let data = vec![Some((10u32, None)), Some((11u32, None)), Some((12u32, Some(10u32)))];
    let mut log = Vec::new(); let mut ops: Vec<String> = Vec::new();
    arrange_6c90(10, &data, &mut log, &mut ops);
    assert!(ops.contains(&"insert:1:12".to_string()));
}

#[test]
fn d_timed() {
    let mut t = TimedCfg { timed: true, global_t: 8.0, counter: 0, table: [0.0; 8], config_interval: 0.0, remaining: 0.0 };
    timed_block_187a0(&mut t);
    assert_eq!(t.table, [4.0, 2.0, 1.0, 0.5, 0.25, 0.125, 0.0625, 0.03125]);
    assert_eq!(t.remaining, 8.0);
    assert_eq!(t.counter, 1);
}

#[test]
fn d_save_18520() {
    let mut buf = WriteBuf::default();
    save_18520(&[(5, 2.0)], &[5], None, false, &mut buf);
    assert_eq!(buf.ops[0], "u32:80000005");
    assert_eq!(buf.ops[1], "i32:0");
    assert_eq!(buf.patched, Some((1, 0)));
    assert_eq!(buf.ops[2], "bool:false");
    assert_eq!(buf.ops[3], "bool:false");
}

#[test]
fn d_token_a6b0() {
    let vars = vec![VarEntry { name: "Heal".into(), unk10: false, unk00: 7 }];
    let (mut local, mut ty) = (0u32, 0u8);
    assert!(resolve_token_a6b0("Heal", None, false, &vars, None, false, &|c: u8| c.is_ascii_alphanumeric(), &mut local, &mut ty));
    assert_eq!(ty, b'f'); assert_eq!(local, 7);
}

#[test]
fn d_weather_copy_and_node80() {
    let src = WeatherCopy { count: 2, f5c: 9, ..Default::default() };
    let mut dst = WeatherCopy::default();
    copy_weather(&mut dst, Some(&src), &mut || {});
    assert_eq!(dst.subs_copied, vec![0, 1]);
    assert_eq!(dst.f5c, 9);
    let mut dst2 = WeatherCopy::default();
    copy_weather(&mut dst2, None, &mut || {});
    assert!(dst2.subs_copied.is_empty());
    let mut owner = Owner80 { flag44: 1, slot: None, source_matrix: None };
    let mut g = 0u8;
    let node = Node80 { matrix: [0.0; 9], point: [1.0, 2.0, 3.0] };
    set_node_80b0(&mut owner, Some(&node), &mut g);
    assert_eq!(owner.slot, Some(node)); assert_eq!(g, 1);
    let mut owner2 = Owner80 { flag44: 0, slot: None, source_matrix: None };
    set_node_80b0(&mut owner2, None, &mut g);
    assert_eq!(owner2.slot, None); assert_eq!(g, 1);
}

#[test]
fn d_compile_line() {
    let mut st = CompileState { offset: 0, line: 0, error: 0, name: String::new() };
    let mut errors = Vec::new(); let mut pushed: Vec<u32> = Vec::new();
    let code = compile_line_cec0(&mut st, 100, 0, &mut |_| 10, &mut |_, _| Some(WordInfo { reference: 0, ty: b'X', opcode: 30, text: String::new(), cursor: 0 }), &mut || None, &mut |c| pushed.push(c), &mut errors);
    assert_eq!(code, 30);
    assert_eq!(st.offset, 10);
    assert_eq!(pushed, vec![30]);
    let mut st2 = CompileState { offset: 100, line: 0, error: 0, name: String::new() };
    let code2 = compile_line_cec0(&mut st2, 100, 0, &mut |_| 10, &mut |_, _| None, &mut || None, &mut |_| {}, &mut errors);
    assert_eq!(code2, 65535);
}

#[test]
fn d_11c30_13b90() {
    let mut log = Vec::new(); let mut r = 0.0;
    assert!(eval_11c30(Some((true, Some(0x49), None)), Some(0x49), false, &mut log, &mut r));
    assert_eq!(r, 1.0);
    assert!(eval_11c30(Some((true, Some(0x49), None)), Some(0x50), false, &mut log, &mut r));
    assert_eq!(r, 0.0);
    assert!(eval_13b90(Some((true, true)), true, false, &mut log, "x", &mut r));
    assert_eq!(r, 1.0);
    assert!(eval_13b90(Some((true, true)), false, false, &mut log, "x", &mut r));
    assert_eq!(r, 0.0);
}
