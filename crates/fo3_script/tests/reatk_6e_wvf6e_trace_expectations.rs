use fo3_script::reatk_6e_wvf6e::m01::*;
use fo3_script::reatk_6e_wvf6e::m02::*;
use fo3_script::reatk_6e_wvf6e::m03::*;
use fo3_script::reatk_6e_wvf6e::m05::*;
use fo3_script::reatk_6e_wvf6e::m06::*;

#[test]
fn value_queries_match_defaults() {
    assert_eq!(query_int_value(None), 77);
    assert_eq!(query_int_value(Some(3.9)), 3);
    assert_eq!(query_unsigned_value(None), 1);
    assert_eq!(query_unsigned_value_scaled(Some(2.5)), 60);
    assert_eq!(query_table_entry(None, &[Some(10), None, Some(30)]), 0);
    assert_eq!(query_table_entry(Some(8.0), &[Some(10), None, Some(30)]), 0);
    assert_eq!(query_table_entry(Some(9.0), &[Some(10), Some(11), Some(30)]), 30);
}

#[test]
fn stored_or_provider_branches() {
    let mut calls = 0;
    {
        let mut provider = || {
            calls += 1;
            42.0
        };
        assert_eq!(stored_or_provider(Some((5.0, 0)), 3, &mut provider), 42.0);
        assert_eq!(stored_or_provider(Some((5.0, 8)), 3, &mut provider), 5.0);
        assert_eq!(stored_or_provider(None, 3, &mut provider), 0.0);
    }
    assert_eq!(calls, 1);
    assert_eq!(floored_provider_value(-1.5), -2);
    assert_eq!(floored_provider_value(2.5), 2);
}

#[test]
fn buffer_read_requests() {
    assert_eq!(buffer_read_request(true, 0, 5), Some(ReadRequest::Discard(5)));
    assert_eq!(buffer_read_request(true, 9, 0), None);
    assert_eq!(
        buffer_read_request(false, 9, 5),
        Some(ReadRequest::Into(9, 5))
    );
    assert_eq!(buffer_read_request(false, 0, 5), None);
}

#[test]
fn dispatch_pair_refs_order() {
    struct Env {
        mode: bool,
        log: Vec<String>,
    }
    impl Dispatch for Env {
        fn queue_mode(&self) -> bool {
            self.mode
        }
        fn submit(&mut self, m: &Message) -> bool {
            self.log.push(format!("submit{}", m.kind));
            true
        }
        fn direct(&mut self, m: &Message) {
            self.log.push(format!("direct{}", m.kind));
        }
        fn break_hook(&mut self) {
            self.log.push("break".into());
        }
    }
    let mut env = Env {
        mode: true,
        log: vec![],
    };
    let mut a = RefObj { id: 7, refs: 0 };
    let mut b = RefObj { id: 9, refs: 0 };
    dispatch_pair_refs(&mut env, &mut a, &mut b, true, false);
    assert_eq!(a.refs, 1);
    assert_eq!(b.refs, 1);
    assert_eq!(env.log, vec!["submit7".to_string()]);
    let mut env2 = Env {
        mode: false,
        log: vec![],
    };
    dispatch_argument(&mut env2, 3);
    assert_eq!(env2.log, vec!["direct45".to_string()]);
}

#[test]
fn timer_and_bit_helpers() {
    let (mut total, mut started) = (10u32, 100u32);
    accumulate_timer(&mut total, &mut started, 130);
    assert_eq!((total, started), (40, 0));
    let mut flags = 0x80u32;
    assert!(test_and_clear_bit7(&mut flags));
    assert_eq!(flags, 0);
    assert!(!test_and_clear_bit7(&mut flags));
    assert!(ready_predicate(true, -1, [false, true, false]));
    assert!(!ready_predicate(true, 0, [true, true, true]));
    assert!(capacity_is_sane(0, 0x50_0000));
    assert!(!capacity_is_sane(0, 0x50_0001));
}

#[test]
fn grid_and_snap() {
    assert_eq!(grid_point(0x23, 100, 2.0, -1.0), [6.0, 4.0, 0.0]);
    assert_eq!(grid_point(200, 100, 2.0, -1.0), [-1.0, -1.0, -1.0]);
    let mut p = [5000.0, 9000.0, 3.0];
    snap_point(&mut p, 128.0);
    assert_eq!(p, [4096.0 + 7.0 * 128.0, 8192.0 + 6.0 * 128.0, 0.0]);
}

#[test]
fn state_machine_and_attempt() {
    struct Rec(Vec<String>);
    impl fo3_script::reatk_6e_wvf6e::m06::Events for Rec {
        fn record(&mut self, e: &'static str) {
            self.0.push(e.into());
        }
        fn record_value(&mut self, e: &'static str, _v: i64) {
            self.0.push(e.into());
        }
    }
    let mut rec = Rec(vec![]);
    let (mut count, mut enabled, mut word, mut pending_cb) = (1, false, 5, true);
    state_machine_step(
        &mut count,
        &[0, 2, 0, 0, 0, 0],
        true,
        &mut enabled,
        &mut word,
        false,
        &mut pending_cb,
        &mut || true,
        &mut rec,
    );
    assert_eq!(count, 0);
    assert!(!enabled);
    let (mut result, mut pending, mut state, mut trailing) = (0, false, 7, 9);
    let (mut context, mut callback) = (59, false);
    scoped_attempt_step(
        &mut context,
        &mut result,
        &mut pending,
        &mut state,
        &mut callback,
        &mut trailing,
        &mut || 1,
        &mut rec,
    );
    assert_eq!((result, state, trailing), (-1, 0, 0));
    // VV-143: the scope restores the previous context value (59) afterwards.
    assert_eq!(context, 59);
}

// VV-143 (006f3bc0): during the body the context reads 13; a stored callback
// is cleared from its slot when fired; the failure path also restores.
#[test]
fn scoped_attempt_step_scope_and_callback_clear() {
    struct Rec2(Vec<String>);
    impl fo3_script::reatk_6e_wvf6e::m06::Events for Rec2 {
        fn record(&mut self, event: &'static str) {
            self.0.push(event.to_string());
        }
        fn record_value(&mut self, event: &'static str, value: i64) {
            self.0.push(format!("{event}:{value}"));
        }
    }
    let mut rec = Rec2(vec![]);
    let (mut context, mut result, mut pending, mut state, mut trailing) = (7, 0, false, 3, 4);
    let mut callback = true;
    let mut seen_context = 0;
    let context_ptr = &context as *const i32;
    scoped_attempt_step(
        &mut context,
        &mut result,
        &mut pending,
        &mut state,
        &mut callback,
        &mut trailing,
        &mut || {
            // Test-only observation of the context cell while it is
            // mutably borrowed by the call.
            seen_context = unsafe { *context_ptr };
            1
        },
        &mut rec,
    );
    assert_eq!(seen_context, 13);
    assert_eq!(context, 7);
    assert!(!callback);
    let (mut context2, mut result2, mut pending2, mut state2, mut trailing2) = (7, 0, false, 3, 4);
    let mut callback2 = false;
    scoped_attempt_step(
        &mut context2,
        &mut result2,
        &mut pending2,
        &mut state2,
        &mut callback2,
        &mut trailing2,
        &mut || 0,
        &mut rec,
    );
    assert!(pending2);
    assert_eq!(context2, 7);
}

// VV-143 (006f4800): the dispatch call receives (thing, sub, value byte).
#[test]
fn thing_dispatch_passes_sub_and_value() {
    let mut got: Vec<(u32, u32, u8)> = vec![];
    thing_dispatch(Some(11), 22, 0xAB, &mut |t, s, v| got.push((t, s, v)));
    assert_eq!(got, vec![(11, 22, 0xAB)]);
    thing_dispatch(None, 22, 0xAB, &mut |t, s, v| got.push((t, s, v)));
    assert_eq!(got.len(), 1);
}

#[test]
fn change_actor_value_guards() {
    use std::cell::RefCell;
    use std::rc::Rc;
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    let applied = Rc::new(RefCell::new(Vec::<(u32, f32, f32, Option<u32>)>::new()));
    let log2 = log.clone();
    let mut events = move |name: &'static str, id: u32, delta: f32| {
        log2.borrow_mut().push(format!("{name}:{id}:{delta}"));
    };
    let applied2 = applied.clone();
    let mut apply = move |id: u32, prev: f32, delta: f32, src: Option<u32>| {
        applied2.borrow_mut().push((id, prev, delta, src));
    };
    change_actor_value(22, -1.0, &mut || false, false, true, &mut |_| 9.0, true, Some(555), &mut events, &mut apply);
    assert!(log.borrow().is_empty() && applied.borrow().is_empty());
    change_actor_value(16, -2.0, &mut || true, false, true, &mut |_| 9.0, true, Some(555), &mut events, &mut apply);
    // VV-143 (006f5330): the final apply receives the source values block.
    assert_eq!(*applied.borrow(), vec![(16, 9.0, -2.0, Some(555))]);
    assert_eq!(log.borrow().len(), 3);
    // VV-143 (006f5120): owner variant forwards the source values block too,
    // and null when there is no source.
    let applied_o = Rc::new(RefCell::new(Vec::<(u32, f32, f32, Option<u32>)>::new()));
    let ao = applied_o.clone();
    let mut apply_o = move |id: u32, prev: f32, delta: f32, src: Option<u32>| {
        ao.borrow_mut().push((id, prev, delta, src));
    };
    let mut ev_o = |_n: &'static str, _i: u32, _d: f32| {};
    change_actor_value_owner(5, 1.0, &mut || true, false, true, &mut |_| 3.0, false, None, &mut ev_o, &mut apply_o);
    assert_eq!(*applied_o.borrow(), vec![(5, 3.0, 1.0, None)]);
}

#[test]
fn header_write_layout() {
    let mut written: Vec<u8> = vec![];
    let mut forwards = vec![];
    let source: Vec<u8> = (0u8..40).collect();
    let mode = {
        let mut w = |bytes: &[u8]| written.extend_from_slice(bytes);
        let mut d = |_payload: &[u8]| (3u32, 4u32);
        let mut f = |decoded: u32, mode: u32| forwards.push((decoded, mode));
        write_header_and_payload(&source, 0x11223344, 0x556677, &mut w, &mut d, &mut f)
    };
    assert_eq!(mode, 0);
    assert_eq!(&written[0..3], &[0x77, 0x66, 0x55]);
    assert_eq!(&written[3..7], &[0x44, 0x33, 0x22, 0x11]);
    assert_eq!(written[7], 0);
    assert_eq!(written[8], 1);
    assert_eq!(forwards, vec![(4, 0)]);
    assert_eq!(&written[9..], &[5, 6, 7, 8]);
}

#[test]
fn queue_pop_and_map() {
    let nodes = [
        QueueNode {
            value: 10,
            next: 2,
            id: 1,
        },
        QueueNode {
            value: 20,
            next: 0,
            id: 2,
        },
    ];
    let mut head = Some(nodes[0]);
    let mut freed = vec![];
    let mut free = |id: usize| freed.push(id);
    assert_eq!(queue_pop(&mut head, &nodes, &mut free), Some(10));
    assert_eq!(head.unwrap().value, 20);
    assert_eq!(freed, vec![1]);
    let mut pos = 0;
    assert_eq!(map_step_key(&mut || (7, 42, 3), &mut pos), 42);
    assert_eq!(pos, 7);
}
