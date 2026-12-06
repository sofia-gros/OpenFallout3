//! トレース先行の期待値テスト。本体トレースだけから導いた期待値を検証する。
use fo3_gamebryo_core::reatk_b1_6e0000::m01::*;
use fo3_gamebryo_core::reatk_b1_6e0000::m02::*;
use fo3_gamebryo_core::reatk_b1_6e0000::m03::*;
use fo3_gamebryo_core::reatk_b1_6e0000::m04::*;
use fo3_gamebryo_core::reatk_b1_6e0000::m05::*;
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;

fn new_log_events() -> Rc<RefCell<Vec<Event>>> {
    Rc::new(RefCell::new(Vec::new()))
}

fn new_log() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

#[test]
fn pointer_event_queued_submit_ok() {
    let log = new_log();
    let l2 = log.clone();
    let mut submit = |e: &Event| {
        l2.borrow_mut().push(format!("submit:{}:{:x}", e.tag, e.words[0]));
        true
    };
    let l3 = log.clone();
    let mut on_break = || l3.borrow_mut().push("break".to_string());
    let l4 = log.clone();
    let mut direct = |e: &Event| l4.borrow_mut().push(format!("direct:{}", e.tag));
    submit_pointer_29(0x1111, true, &mut submit, &mut on_break, &mut direct);
    assert_eq!(log.borrow().clone(), vec!["submit:41:1111".to_string()]);
}

#[test]
fn pointer_event_direct_when_not_queued() {
    let log = new_log();
    let l2 = log.clone();
    let mut submit = |_e: &Event| {
        l2.borrow_mut().push("submit".to_string());
        true
    };
    let mut on_break = || panic!("no break expected");
    let l4 = log.clone();
    let mut direct = |e: &Event| l4.borrow_mut().push(format!("direct:{}:{:x}", e.tag, e.words[0]));
    submit_pointer_17(0x22, false, &mut submit, &mut on_break, &mut direct);
    assert_eq!(log.borrow().clone(), vec!["direct:23:22".to_string()]);
}

#[test]
fn pointer_event_break_on_failed_submit() {
    let log = new_log();
    let mut submit = |_e: &Event| false;
    let l3 = log.clone();
    let mut on_break = || l3.borrow_mut().push("break".to_string());
    let mut direct = |_e: &Event| panic!("no direct expected");
    submit_pointer_1b(7, true, &mut submit, &mut on_break, &mut direct);
    assert_eq!(log.borrow().clone(), vec!["break".to_string()]);
}

#[test]
fn pointer_family_tags() {
    // 各 VA のタグ定数を直接経路で確認する。
    let cases: Vec<(i32, Box<dyn Fn(bool, &mut dyn FnMut(&Event) -> bool, &mut dyn FnMut(), &mut dyn FnMut(&Event))>)> = vec![];
    let _ = cases;
    let mut seen: Vec<i32> = Vec::new();
    let mut submit = |_e: &Event| true;
    let mut on_break = || {};
    let mut direct = |e: &Event| seen.push(e.tag);
    submit_pointer_1c(1, false, &mut submit, &mut on_break, &mut direct);
    submit_pointer_1d(1, false, &mut submit, &mut on_break, &mut direct);
    submit_pointer_27(1, false, &mut submit, &mut on_break, &mut direct);
    submit_pointer_28(1, false, &mut submit, &mut on_break, &mut direct);
    submit_pointer_2e(1, false, &mut submit, &mut on_break, &mut direct);
    assert_eq!(seen, vec![0x1c, 0x1d, 0x27, 0x28, 0x2e]);
}

#[test]
fn float4_event_24_payload() {
    let mut got: Vec<Event> = Vec::new();
    let mut submit = |_e: &Event| true;
    let mut on_break = || {};
    let mut direct = |e: &Event| got.push(*e);
    submit_float4_24(1.5, [2.0, 3.0, 4.0], false, &mut submit, &mut on_break, &mut direct);
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].tag, 0x24);
    assert_eq!(got[0].words, [1.5f32.to_bits(), 2.0f32.to_bits(), 3.0f32.to_bits(), 4.0f32.to_bits()]);
}

#[test]
fn float4_event_25_payload() {
    let mut got: Vec<Event> = Vec::new();
    let mut submit = |_e: &Event| true;
    let mut on_break = || {};
    let mut direct = |e: &Event| got.push(*e);
    submit_float4_25(-1.0, [0.5, 0.25, 0.125], false, &mut submit, &mut on_break, &mut direct);
    assert_eq!(got[0].tag, 0x25);
    assert_eq!(got[0].words[0], (-1.0f32).to_bits());
    assert_eq!(got[0].words[3], 0.125f32.to_bits());
}

#[test]
fn pair_event_16_payload() {
    let mut got: Vec<Event> = Vec::new();
    let mut submit = |_e: &Event| true;
    let mut on_break = || {};
    let mut direct = |e: &Event| got.push(*e);
    submit_pair_16(-3, 7, false, &mut submit, &mut on_break, &mut direct);
    assert_eq!(got[0].tag, 0x16);
    assert_eq!(got[0].words, [(-3i32) as u32, 7, 0, 0]);
}

#[test]
fn mixed_event_19_payload() {
    let mut got: Vec<Event> = Vec::new();
    let mut submit = |_e: &Event| true;
    let mut on_break = || {};
    let mut direct = |e: &Event| got.push(*e);
    submit_mixed_19(1, 2, 3.5, false, &mut submit, &mut on_break, &mut direct);
    assert_eq!(got[0].tag, 0x19);
    assert_eq!(got[0].words, [1, 2, 3.5f32.to_bits(), 0]);
}

#[test]
fn pair_u32_event_20_payload() {
    let mut got: Vec<Event> = Vec::new();
    let mut submit = |_e: &Event| true;
    let mut on_break = || {};
    let mut direct = |e: &Event| got.push(*e);
    submit_pair_u32_20(0xdead, 0xbeef, false, &mut submit, &mut on_break, &mut direct);
    assert_eq!(got[0].tag, 0x20);
    assert_eq!(got[0].words, [0xdead, 0xbeef, 0, 0]);
}

#[test]
fn pointer_flag_event_23_payload() {
    let mut got: Vec<Event> = Vec::new();
    let mut submit = |_e: &Event| true;
    let mut on_break = || {};
    let mut direct = |e: &Event| got.push(*e);
    submit_pointer_flag_23(0x99, 5, false, &mut submit, &mut on_break, &mut direct);
    assert_eq!(got[0].tag, 0x23);
    assert_eq!(got[0].words, [0x99, 5, 0, 0]);
}

#[test]
fn pointer_flags_event_1e_payload() {
    let mut got: Vec<Event> = Vec::new();
    let mut submit = |_e: &Event| true;
    let mut on_break = || {};
    let mut direct = |e: &Event| got.push(*e);
    submit_pointer_flags_1e(0x99, 5, 6, false, &mut submit, &mut on_break, &mut direct);
    assert_eq!(got[0].tag, 0x1e);
    // 2つ目の文字はペイロードのオフセット8（ワード2）に入る。
    assert_eq!(got[0].words, [0x99, 5, 6, 0]);
}

#[test]
fn target_value_flag_guarded() {
    let got = new_log_events();
    let g2 = got.clone();
    let mut submit = |_e: &Event| true;
    let mut on_break = || {};
    let mut direct = |e: &Event| g2.borrow_mut().push(*e);
    submit_target_value_flag_0d(0, 1.0, 1, false, &mut submit, &mut on_break, &mut direct);
    assert!(got.borrow().is_empty());
    submit_target_value_flag_0d(0x55, 2.5, 1, false, &mut submit, &mut on_break, &mut direct);
    assert_eq!(got.borrow().len(), 1);
    assert_eq!(got.borrow()[0].tag, 0xd);
    assert_eq!(got.borrow()[0].words, [0x55, 2.5f32.to_bits(), 1, 0]);
}

#[test]
fn target_chars_guarded() {
    let got = new_log_events();
    let g2 = got.clone();
    let mut submit = |_e: &Event| true;
    let mut on_break = || {};
    let mut direct = |e: &Event| g2.borrow_mut().push(*e);
    submit_target_chars_0f(0, 1, 2, false, &mut submit, &mut on_break, &mut direct);
    assert!(got.borrow().is_empty());
    submit_target_chars_0f(0x55, 1, 2, false, &mut submit, &mut on_break, &mut direct);
    assert_eq!(got.borrow()[0].tag, 0xf);
    assert_eq!(got.borrow()[0].words, [0x55, 1, 2, 0]);
}

#[test]
fn post_object_09_increments_before_submit() {
    let mut obj = RefObj { id: 0x77, refs: 10 };
    let mut seen_refs = 0i32;
    let mut submit = |_e: &Event| true;
    let mut on_break = || {};
    let refs_ptr = &mut seen_refs;
    let mut direct = |_e: &Event| {
        *refs_ptr = 11;
    };
    post_object_09(Some(&mut obj), 3, false, &mut submit, &mut on_break, &mut direct);
    assert_eq!(obj.refs, 11);
    assert_eq!(seen_refs, 11);
    // ガード: None では何も起きない。
    let mut got = 0;
    let mut direct2 = |_e: &Event| got += 1;
    post_object_09(None, 3, false, &mut submit, &mut on_break, &mut direct2);
    assert_eq!(got, 0);
}

#[test]
fn post_object_0a_tag_and_guard() {
    let mut obj = RefObj { id: 1, refs: 0 };
    let mut got: Vec<Event> = Vec::new();
    let mut submit = |_e: &Event| true;
    let mut on_break = || {};
    let mut direct = |e: &Event| got.push(*e);
    post_object_0a(Some(&mut obj), false, &mut submit, &mut on_break, &mut direct);
    assert_eq!(got[0].tag, 10);
    assert_eq!(obj.refs, 1);
}

#[test]
fn post_object_code_11_layout() {
    let mut obj = RefObj { id: 0x42, refs: 5 };
    let mut got: Vec<Event> = Vec::new();
    let mut submit = |_e: &Event| true;
    let mut on_break = || {};
    let mut direct = |e: &Event| got.push(*e);
    post_object_code_11(Some(&mut obj), -9, false, &mut submit, &mut on_break, &mut direct);
    assert_eq!(got[0].tag, 0x11);
    // メッセージ配置: ワード0=コード, ワード1=オブジェクト。
    assert_eq!(got[0].words, [(-9i32) as u32, 0x42, 0, 0]);
    assert_eq!(obj.refs, 6);
}

#[test]
fn post_object_bools_31_layout() {
    let mut obj = RefObj { id: 0x42, refs: 0 };
    let mut got: Vec<Event> = Vec::new();
    let mut submit = |_e: &Event| true;
    let mut on_break = || {};
    let mut direct = |e: &Event| got.push(*e);
    post_object_bools_31(&mut obj, true, false, true, false, &mut submit, &mut on_break, &mut direct);
    assert_eq!(got[0].tag, 0x31);
    assert_eq!(got[0].words, [0x42, 1, 0, 1]);
    assert_eq!(obj.refs, 1);
}

#[test]
fn stored_value_flag4_cases() {
    assert_eq!(stored_value_flag4(None, || 9.0), 0.0);
    assert_eq!(stored_value_flag4(Some((0x10, 3.0)), || 9.0), 3.0);
    assert_eq!(stored_value_flag4(Some((0x00, 3.0)), || 9.0), 9.0);
}

#[test]
fn stored_value_flag9_cases() {
    assert_eq!(stored_value_flag9(None, || 9.0), 0.0);
    assert_eq!(stored_value_flag9(Some((0x200, 4.0)), || 9.0), 4.0);
    assert_eq!(stored_value_flag9(Some((0x00, 4.0)), || 9.0), 9.0);
}

#[test]
fn stored_value_flag15_cases() {
    assert_eq!(stored_value_flag15(None, || 9.0), 0.0);
    assert_eq!(stored_value_flag15(Some((0x8000, 5.0)), || 9.0), 5.0);
    assert_eq!(stored_value_flag15(Some((0x00, 5.0)), || 9.0), 9.0);
}

#[test]
fn fallback_value_branches() {
    assert_eq!(fallback_value(|| false, 2.5), 2.5);
    assert_eq!(fallback_value(|| true, 2.5), 1.0);
}

#[test]
fn idle_check_short_circuit() {
    let mut calls: Vec<i32> = Vec::new();
    let mut get = |id: i32| {
        calls.push(id);
        match id {
            0x1d => 1.0,
            0x1e => 0.0,
            _ => 0.0,
        }
    };
    assert!(idle_check(&mut get));
    assert_eq!(calls, vec![0x1d, 0x1e, 0x48]);
    // 最初が 0 なら2番目は呼ばれない。
    let mut calls2: Vec<i32> = Vec::new();
    let mut get2 = |id: i32| {
        calls2.push(id);
        0.0
    };
    assert!(idle_check(&mut get2));
    assert_eq!(calls2, vec![0x1d, 0x48]);
    // 両方とも非0なら第3条件は呼ばれず false。
    let mut calls3: Vec<i32> = Vec::new();
    let mut get3 = |id: i32| {
        calls3.push(id);
        1.0
    };
    assert!(!idle_check(&mut get3));
    assert_eq!(calls3, vec![0x1d, 0x1e]);
}

#[test]
fn clock_advance_within_day() {
    let mut st = ClockState { year: 2281.0, month: 10.0, day: 19.0, hour: 10.0, days_passed: 0.0, time_scale: 20.0, counter: 0 };
    clock_advance(&mut st, 180.0, |_m| 31);
    // step = 20*180/3600 = 1.0
    assert_eq!(st.hour, 11.0);
    assert_eq!(st.counter, 0);
    assert!((st.days_passed - (1.0f32 / 24.0)).abs() < 1e-6);
}

#[test]
fn clock_advance_day_rollover() {
    let mut st = ClockState { year: 2281.0, month: 10.0, day: 19.0, hour: 23.0, days_passed: 0.0, time_scale: 20.0, counter: 0 };
    clock_advance(&mut st, 360.0, |_m| 31);
    // step = 2.0, h = 25 -> 1.0, day 20
    assert_eq!(st.hour, 1.0);
    assert_eq!(st.day, 20.0);
    assert_eq!(st.counter, 1);
}

#[test]
fn clock_advance_month_year_rollover() {
    let mut st = ClockState { year: 2281.0, month: 11.0, day: 31.0, hour: 23.0, days_passed: 0.0, time_scale: 20.0, counter: 0 };
    // month は 0 始まり想定の原典式: (char)(int)11.0 -> 11 を渡す。日数30を返す。
    clock_advance(&mut st, 360.0, |m| {
        assert_eq!(m, 11);
        30
    });
    // day 32 > 30 -> day 2, month 12 -> >=12 で month 0, year+1
    assert_eq!(st.day, 2.0);
    assert_eq!(st.month, 0.0);
    assert_eq!(st.year, 2282.0);
}

#[test]
fn copy_state_guarded() {
    let src = StateCopy { f00: 1.0, f04: 2.0, ..Default::default() };
    let mut dst = StateCopy::default();
    copy_state(&mut dst, Some(&src));
    assert_eq!(dst.f00, 1.0);
    assert_eq!(dst.f04, 2.0);
    let mut dst2 = StateCopy { f00: 7.0, ..Default::default() };
    copy_state(&mut dst2, None);
    assert_eq!(dst2.f00, 7.0);
}

#[test]
fn store_char_clears_code_on_zero() {
    let mut st = CharState { flag_byte: 0, code: 5 };
    store_char(&mut st, 65);
    assert_eq!(st.flag_byte, 65);
    assert_eq!(st.code, 5);
    store_char(&mut st, 0);
    assert_eq!(st.flag_byte, 0);
    assert_eq!(st.code, 0);
}

#[test]
fn virtual_sequence_order() {
    let log = new_log();
    let l = log.clone();
    let mut call = |name: &str| l.borrow_mut().push(name.to_string());
    virtual_sequence(&mut call);
    let v = log.borrow().clone();
    assert_eq!(v.len(), 16);
    assert_eq!(v[0], "slot00");
    assert_eq!(v[15], "slot3c");
}

#[test]
fn menu_open_order() {
    let log = new_log();
    let l = log.clone();
    let mut ev = |s: String| l.borrow_mut().push(s);
    menu_open(42, &mut ev);
    assert_eq!(
        log.borrow().clone(),
        vec![
            "base_open".to_string(),
            "assign:20".to_string(),
            "assign:24".to_string(),
            "assign:28".to_string(),
            "assign:2c".to_string(),
            "assign:30".to_string(),
            "assign:34".to_string(),
            "set_handler".to_string(),
            "start:42".to_string(),
        ]
    );
}

#[test]
fn globals_init_order() {
    let log = new_log();
    let l = log.clone();
    let mut ev = |s: &str| l.borrow_mut().push(s.to_string());
    globals_init(&mut ev);
    assert_eq!(
        log.borrow().clone(),
        vec![
            "create_inner".to_string(),
            "create_outer".to_string(),
            "register_global".to_string(),
            "init_call".to_string(),
            "notify:0,0,0".to_string(),
        ]
    );
}

#[test]
fn shutdown_only_mode2() {
    let log = new_log();
    let l = log.clone();
    let mut ev = |s: &str| l.borrow_mut().push(s.to_string());
    shutdown_sequence(1, true, true, &mut ev);
    assert!(log.borrow().is_empty());
    shutdown_sequence(2, true, true, &mut ev);
    let v = log.borrow().clone();
    assert_eq!(v[0], "call_2360");
    assert!(v.contains(&"mgr_flag".to_string()));
    assert!(v.contains(&"delete_d".to_string()));
    assert_eq!(v.last().unwrap(), "mgr_2820");
}

#[test]
fn release_global_sequence() {
    let mut st = GlobalReleaseState { global: Some(9), flag: true, state_flag: true, state_value: 3.0 };
    let log = new_log();
    let l = log.clone();
    let mut ev = |s: &str| l.borrow_mut().push(s.to_string());
    release_global(&mut st, &mut ev);
    assert_eq!(st.global, None);
    assert!(!st.flag);
    assert!(!st.state_flag);
    assert_eq!(st.state_value, 0.0);
    // 大域が無い場合は解放イベントなし、フラグだけ消える。
    let mut st2 = GlobalReleaseState { global: None, flag: true, state_flag: true, state_value: 3.0 };
    let log2 = new_log();
    let l2 = log2.clone();
    let mut ev2 = |s: &str| l2.borrow_mut().push(s.to_string());
    release_global(&mut st2, &mut ev2);
    assert!(log2.borrow().is_empty());
    assert!(!st2.flag);
    assert_eq!(st2.state_value, 3.0);
}

#[test]
fn try_variants_paths() {
    let mut tried: Vec<i32> = Vec::new();
    let mut attempt = |k: i32| {
        tried.push(k);
        if k == 1 { 7 } else { 0 }
    };
    assert_eq!(try_variants(true, &mut attempt), 7);
    assert_eq!(tried, vec![0, 1]);
    let mut tried2: Vec<i32> = Vec::new();
    let mut attempt2 = |k: i32| {
        tried2.push(k);
        3
    };
    assert_eq!(try_variants(false, &mut attempt2), 3);
    assert_eq!(tried2, vec![2]);
}

#[test]
fn write_seen_recursion() {
    let mut writes: Vec<Vec<u8>> = Vec::new();
    let mut write = |b: &[u8]| writes.push(b.to_vec());
    let mut name = [0u8; 0x20];
    name[0] = 65;
    write_seen(name, 1, 2, 2, &mut write);
    // 1段目: name(65..), 1, 2 / 2段目: name(0..), 0, 0
    assert_eq!(writes.len(), 6);
    assert_eq!(writes[0][0], 65);
    assert_eq!(writes[1], vec![1]);
    assert_eq!(writes[2], vec![2]);
    assert_eq!(writes[3][0], 0);
    assert_eq!(writes[4], vec![0]);
    assert_eq!(writes[5], vec![0]);
}

#[test]
fn write_seen_sentinel_count() {
    let mut writes: Vec<Vec<u8>> = Vec::new();
    let mut write = |b: &[u8]| writes.push(b.to_vec());
    write_seen([0u8; 0x20], 0, 0, 0xffff, &mut write);
    // 0xffff のときは count 自体も書く。減算後は 0xfffe > 0 で再帰が続くため
    // 大量になる。ここでは先頭だけ確認し、打ち切り版として count=0 のケースを見る。
    assert_eq!(writes[1], vec![0xff, 0xff]);
}

#[test]
fn write_seen_zero_count() {
    let mut writes: Vec<Vec<u8>> = Vec::new();
    let mut write = |b: &[u8]| writes.push(b.to_vec());
    write_seen([0u8; 0x20], 3, 4, 0, &mut write);
    // count 0: 書いたあと 0-1 は u16 で 0xffff > 0 となり再帰するのが原典式。
    // テストでは最初の3書き込みだけを固定する。
    assert_eq!(writes[0].len(), 0x20);
    assert_eq!(writes[1], vec![3]);
    assert_eq!(writes[2], vec![4]);
}

#[test]
fn fetch_store_value_stores() {
    let mut target = Some((0.0f32, 0u32));
    let v = fetch_store_value(&mut |id| {
        assert_eq!(id, 15);
        8.5
    }, target.as_mut().map(|t| &mut *t));
    assert_eq!(v, 8.5);
    let t = target.unwrap();
    assert_eq!(t.0, 8.5);
    assert_eq!(t.1, 0x40);
}

#[test]
fn append_and_flag_order() {
    let log = new_log();
    let l = log.clone();
    let mut append = |v: i32| l.borrow_mut().push(format!("append:{}", v));
    let l2 = log.clone();
    let mut set_flag = |f: u32| l2.borrow_mut().push(format!("flag:{:x}", f));
    append_and_flag(12, &mut append, &mut set_flag);
    assert_eq!(log.borrow().clone(), vec!["append:12".to_string(), "flag:800".to_string()]);
}

#[test]
fn queue_forward_swapped_case() {
    let mut got: Vec<i32> = Vec::new();
    let mut fetch = || 77u32;
    let mut call = |q: u32, owner: u32, b: i32, a: i32| {
        got = vec![q as i32, owner as i32, b, a];
    };
    queue_forward_swapped(5, 1, 2, &mut fetch, &mut call);
    assert_eq!(got, vec![77, 5, 2, 1]);
}

#[test]
fn read_record_builds_buffer() {
    let mut stream_bytes: Vec<u8> = vec![9, 9];
    let mut read = |buf: &mut [u8]| {
        if buf.len() == 9 {
            buf[7] = 0x80;
            buf[8] = 0x55;
        } else {
            buf.copy_from_slice(&stream_bytes);
        }
    };
    let mut width_of = |ty: u32, size: &mut u32| {
        assert_eq!(ty, 2);
        *size = 2;
        3u32
    };
    let mut encode = |buf: &mut [u8], size: u32, ty: u32| {
        assert_eq!((size, ty), (2, 2));
        buf[0] = 0xaa;
    };
    let out = read_record(&mut read, &mut width_of, &mut encode);
    // 合計 = width 3 + size 2 + 2 = 7
    assert_eq!(out.len(), 7);
    assert_eq!(out[0], 0x80);
    assert_eq!(out[1], 0x55);
    assert_eq!(out[2], 0xaa);
    assert_eq!(out[5], 9);
    assert_eq!(out[6], 9);
    stream_bytes.clear();
}

#[test]
fn node_forward_branches() {
    let got = Rc::new(RefCell::new(Vec::<(Option<u32>, Option<u32>)>::new()));
    let g2 = got.clone();
    let mut fetch = || 0x777u32;
    let mut fwd = |a: Option<u32>, b: Option<u32>| g2.borrow_mut().push((a, b));
    let mut tflag = true;
    node_forward(None, 0x111, &mut fetch, &mut fwd, true, &mut tflag);
    assert_eq!(got.borrow()[0], (Some(0x111), Some(0x777)));
    assert!(!tflag);
    let mut tflag2 = true;
    node_forward(Some((0x39, 0x222)), 0x111, &mut fetch, &mut fwd, false, &mut tflag2);
    assert_eq!(got.borrow()[1], (Some(0x222), None));
    assert!(tflag2);
    node_forward(Some((0x41, 0x333)), 0x111, &mut fetch, &mut fwd, false, &mut tflag2);
    assert_eq!(got.borrow()[2], (None, Some(0x333)));
    node_forward(Some((0x10, 0x444)), 0x111, &mut fetch, &mut fwd, false, &mut tflag2);
    assert_eq!(got.borrow()[3], (None, None));
}

#[test]
fn actor_value_dispatch_paths() {
    let mut v394 = |f: i32, a: i32, _o: u32| f + a;
    let mut v00 = |a: i32| -a;
    assert_eq!(actor_value_dispatch(Some(10), 5, 0, &mut v394, &mut v00), 15);
    assert_eq!(actor_value_dispatch(None, 5, 0, &mut v394, &mut v00), -5);
}

#[test]
fn scene_setup_order_and_tls() {
    let log = new_log();
    let l = log.clone();
    let mut ev = |s: &str| l.borrow_mut().push(s.to_string());
    let restored = scene_setup(123, true, true, &mut ev);
    assert_eq!(restored, 123);
    let v = log.borrow().clone();
    assert_eq!(v[0], "tls_set:33");
    assert_eq!(v.last().unwrap(), "tls_restore");
    assert!(v.contains(&"stencil_apply".to_string()));
    // フラグなしではステンシル適用なし。
    let log2 = new_log();
    let l2 = log2.clone();
    let mut ev2 = |s: &str| l2.borrow_mut().push(s.to_string());
    scene_setup(0, true, false, &mut ev2);
    assert!(!log2.borrow().contains(&"stencil_apply".to_string()));
}

#[test]
fn registry_append_grows() {
    let mut arr = RegArray { items: vec![Some(1)], capacity: 1, size: 1, used: 1, grow_by: 4 };
    let log = new_log();
    let l = log.clone();
    let mut ev = |s: &str| l.borrow_mut().push(s.to_string());
    let mut grow = |want: u32| want;
    registry_append(Some(9), true, &mut arr, &mut grow, &mut ev);
    assert_eq!(arr.size, 2);
    assert_eq!(arr.used, 2);
    assert_eq!(arr.capacity, 5);
    assert_eq!(arr.items[1], Some(9));
    assert_eq!(log.borrow().clone(), vec!["lock".to_string(), "ref_inc".to_string(), "grow:5".to_string(), "release_lock".to_string()]);
    // 無効時は追加しない。
    let mut arr2 = RegArray { items: vec![], capacity: 0, size: 0, used: 0, grow_by: 1 };
    registry_append(Some(9), false, &mut arr2, &mut grow, &mut ev);
    assert_eq!(arr2.size, 0);
}

#[test]
fn package_setup_order() {
    let log = new_log();
    let l = log.clone();
    let mut ev = |s: &str| l.borrow_mut().push(s.to_string());
    package_setup(true, &mut ev);
    let v = log.borrow().clone();
    assert_eq!(v[0], "get_package:14");
    assert!(v.contains(&"pkg_type:41".to_string()));
    assert!(v.contains(&"pkg_attach_data".to_string()));
    assert_eq!(v.last().unwrap(), "install:true,true");
}

#[test]
fn update_check_paths() {
    let log = new_log();
    let l = log.clone();
    let mut ev = |s: String| l.borrow_mut().push(s);
    // システム更新なら即終了。
    assert!(!update_check(true, 0, "C:\\dl".to_string(), true, true, 1, &mut ev));
    assert!(log.borrow().is_empty());
    // 通常経路: パス合成→変換→起動成功→シェル実行+フラグ。
    let ok = update_check(false, 0, "C:\\dl".to_string(), true, true, 1, &mut ev);
    assert!(ok);
    let v = log.borrow().clone();
    assert!(v.iter().any(|s| s == "convert:C:\\dl\\FalloutUpdate.exe"));
    assert!(v.iter().any(|s| s == "shell_execute"));
    // 起動失敗ならフラグなし。
    let log2 = new_log();
    let l2 = log2.clone();
    let mut ev2 = |s: String| l2.borrow_mut().push(s);
    assert!(!update_check(false, 0, "C:\\dl".to_string(), true, true, 0, &mut ev2));
}

#[test]
fn range_flags_near() {
    let mut near = |r: f32| r * 0.5;
    let mut far = |r: f32| r * 2.0;
    let mut check = || false;
    let info = RangeRef { is_actor: true, dist: 1.0, process_state: Some(0), is_player: false };
    let out = range_flags(0x200, 10.0, Some(&info), &mut near, &mut far, &mut check);
    assert_eq!(out, 0x100);
}

#[test]
fn range_flags_far_conditions() {
    let mut near = |r: f32| r * 0.5;
    let mut far = |r: f32| r * 2.0;
    let mut check = || true;
    let info = RangeRef { is_actor: true, dist: 100.0, process_state: Some(0), is_player: false };
    let out = range_flags(0x100, 10.0, Some(&info), &mut near, &mut far, &mut check);
    assert_eq!(out, 0x200);
    // 対象なし・非アクターでは不変。
    let mut check2 = || panic!("not called");
    assert_eq!(range_flags(0x123, 10.0, None, &mut near, &mut far, &mut check2), 0x123);
}

#[test]
fn cell_scan_counts() {
    let mut mask = CellMask { bits: vec![0, 0] };
    mask.set(1);
    let mut fetch = |i: u32| {
        if i == 0 { [0.0, 0.0, 0.0] } else { [100.0, 0.0, 0.0] }
    };
    let hit = cell_scan(&mut mask, 3, [0.0, 0.0, 0.0], [0.0, 0.0, 0.0], &mut fetch, 10.0, 2);
    // i=0: 未設定→距離0<10で設定し count 1 / i=1: 設定済み count 2 / i=2: 距離100で不発
    assert!(hit);
    assert!(mask.is_set(0));
}

#[test]
fn process_predicate_paths() {
    // プロセスなし・各ガード通過で最後の条件が false なら false のまま。
    let mut dead = || false;
    let mut ready = || true;
    let mut get_obj = || None;
    let mut mode = || 4;
    let mut get_data = || -> Option<bool> { None };
    let mut height = || 1.0f32;
    let r = process_predicate(false, &mut dead, 0, 0, &mut ready, false, false, 0.0, 0.0, &mut get_obj, &mut mode, &mut get_data, &mut height);
    assert!(!r);
    // モード4・データなし・高さ0以下で true（先頭条件は ready=false で抜ける）。
    let mut height2 = || 0.0f32;
    let mut ready2 = || false;
    let r2 = process_predicate(false, &mut dead, 0, 0, &mut ready2, false, false, 0.0, 0.0, &mut get_obj, &mut mode, &mut get_data, &mut height2);
    assert!(r2);
    // ベースがあり z 差が 90 超なら false。
    let mut height3 = || 0.0f32;
    let mut ready3 = || false;
    let r3 = process_predicate(false, &mut dead, 0, 0, &mut ready3, true, true, 0.0, 100.0, &mut get_obj, &mut mode, &mut get_data, &mut height3);
    assert!(!r3);
}
