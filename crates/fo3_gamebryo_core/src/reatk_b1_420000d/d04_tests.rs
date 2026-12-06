// Tests for d04, written from the trace before the implementation.
// 0x00433a30: with flag set, a busy engine consults the other form: missing
// or bit-3-clear returns false. Flags 0x51/0x52 set return false. Then the
// self clear and mode 0x14 set run. Node kind 0x41 selects proc = node;
// 0x39 selects second = node, replaced by its resolve (and proc = resolve,
// second cleared) when its bit 0 is clear; kinds 0x3a..0x40 select
// second = child, resolved the same way, or proc = expand when no child.
// When the global byte is 0 and the checker is false, proc (else second) is
// position-checked and poked when valid. Then begin(node), the app mode
// 2 -> 1, the v30 call, 1 -> 2, and true. With flag clear: the reset call,
// false when the menus form value is 0x17, else the mode event 2 and false.
// 0x00439300: the shutdown sequence runs in the exact recorded order; the
// item activation is skipped for a blocked item, the resource release only
// runs when a resource exists, and each present array element (of four) is
// called and freed in order.
use super::*;

fn trans_seams() -> TransSeams {
    TransSeams {
        busy: Box::new(move || false),
        other_form: None,
        node_info: Box::new(move |_id| NodeInfo {
            kind: 0,
            flags24: 0,
            child: 0,
            resolve: 0,
            expand: 0,
        }),
        global_byte: 0,
        checker: Box::new(move || true),
        proc_pos: Box::new(move |id| id),
        second_pos: Box::new(move |id| id),
        valid: Box::new(move |_p| false),
        menus_value: None,
    }
}

fn run(flag: i8, node: Option<u32>, seams: &mut TransSeams) -> (bool, Vec<String>, AppModel) {
    let mut st = TransState {
        flag51: 0,
        flag52: 0,
    };
    let mut app = AppModel { mode: 0 };
    let mut ev = Vec::new();
    let r = process_transition(&mut st, flag, node, &mut app, seams, &mut ev);
    (r, ev, app)
}

#[test]
fn kind41_proc_path_pokes_and_cycles_app() {
    let mut seams = trans_seams();
    seams.node_info = Box::new(move |_id| NodeInfo {
        kind: 0x41,
        flags24: 0,
        child: 0,
        resolve: 0,
        expand: 0,
    });
    seams.checker = Box::new(move || false);
    seams.valid = Box::new(move |_p| true);
    let (r, ev, app) = {
        let mut st = TransState {
            flag51: 0,
            flag52: 0,
        };
        let mut app = AppModel { mode: 2 };
        let mut ev = Vec::new();
        let r = process_transition(&mut st, 1, Some(10), &mut app, &mut seams, &mut ev);
        (r, ev, app)
    };
    assert!(r);
    assert_eq!(
        ev,
        vec!["clear_self", "set:0x14", "poke", "begin:10", "app_v30"]
    );
    assert_eq!(app.mode, 2);
}

#[test]
fn kind39_with_bit_set_uses_second() {
    let mut seams = trans_seams();
    seams.node_info = Box::new(move |_id| NodeInfo {
        kind: 0x39,
        flags24: 1,
        child: 0,
        resolve: 55,
        expand: 0,
    });
    seams.checker = Box::new(move || false);
    seams.valid = Box::new(move |_p| true);
    seams.second_pos = Box::new(move |id| id + 100);
    let (r, ev, _app) = run(1, Some(10), &mut seams);
    assert!(r);
    assert!(ev.contains(&"poke".to_string()));
}

#[test]
fn kind3a_child_resolved_becomes_proc() {
    let mut seams = trans_seams();
    seams.node_info = Box::new(move |id| {
        if id == 10 {
            NodeInfo {
                kind: 0x3a,
                flags24: 0,
                child: 20,
                resolve: 0,
                expand: 0,
            }
        } else {
            NodeInfo {
                kind: 0,
                flags24: 0,
                child: 0,
                resolve: 66,
                expand: 0,
            }
        }
    });
    seams.checker = Box::new(move || false);
    let mut seen = Vec::new();
    seams.valid = Box::new(move |p| {
        seen.push(p);
        false
    });
    let (r, ev, _app) = run(1, Some(10), &mut seams);
    assert!(r);
    assert!(!ev.contains(&"poke".to_string()));
}

#[test]
fn flag51_blocks_before_clear() {
    let mut seams = trans_seams();
    let mut st = TransState {
        flag51: 1,
        flag52: 0,
    };
    let mut app = AppModel { mode: 0 };
    let mut ev = Vec::new();
    let r = process_transition(&mut st, 1, None, &mut app, &mut seams, &mut ev);
    assert!(!r);
    assert!(ev.is_empty());
}

#[test]
fn busy_without_other_form_returns_false() {
    let mut seams = trans_seams();
    seams.busy = Box::new(move || true);
    seams.other_form = None;
    let (r, ev, _app) = run(1, None, &mut seams);
    assert!(!r);
    assert!(ev.is_empty());
}

#[test]
fn flag_clear_menus_value_17() {
    let mut seams = trans_seams();
    let mut st = TransState {
        flag51: 0,
        flag52: 0,
    };
    let mut app = AppModel { mode: 0 };
    let mut ev = Vec::new();
    let r = process_transition_menus(&mut st, Some(0x17), &mut app, &mut seams, &mut ev);
    assert!(!r);
    assert_eq!(ev, vec!["reset_a".to_string()]);
    let mut ev = Vec::new();
    let r = process_transition_menus(&mut st, Some(3), &mut app, &mut seams, &mut ev);
    assert!(!r);
    assert_eq!(ev, vec!["reset_a".to_string(), "event:2".to_string()]);
}

#[test]
fn destructor_full_sequence() {
    let mut st = DtorState {
        mgr_present: true,
        item: Some(42),
        item_blocked: false,
        resource: true,
        elems: [true, false, true, false],
        field20: 1,
        field1c: 1,
        field68: 1,
        item_field: 42,
        flag_b4: 0,
    };
    let mut ev = Vec::new();
    tes_destructor(&mut st, &mut ev);
    assert_eq!(
        ev,
        vec![
            "vtable",
            "global_zero",
            "player_flag:1",
            "save_all",
            "call:004c1d70",
            "ref_reset:0,0",
            "sky_zero",
            "fields_zero",
            "process_clear",
            "list8c_clear",
            "unk08_v8",
            "saved_ref_clear",
            "out_flag:1",
            "call:00435070:0,0",
            "activate_item:42",
            "call:00433630:0",
            "list94_clear",
            "call:00436190",
            "call:0058c1e0",
            "call:0059ace0:0",
            "call:004391f0",
            "call:004368e0",
            "ref_a4_clear",
            "ref_ac_clear",
            "call:005b5f90",
            "call:0048c5c0",
            "call:007d06c0",
            "mgr_finalize",
            "res_release",
            "res_free",
            "player_flag:1",
            "call:00aaae80",
            "delete:0106ca70",
            "delete:0116d138",
            "delete:0116d714",
            "delete:unk08",
            "delete:01079ca4",
            "call:006d0870",
            "call:006d5ea0",
            "ref_c0_clear",
            "delete:0106cdcc",
            "free_buf:38",
            "free_buf:3c",
            "list8c_clear",
            "call:00494150",
            "elem_call:0",
            "elem_free:0",
            "elem_call:2",
            "elem_free:2",
            "call:0056b350",
            "container_clear",
        ]
    );
    assert_eq!(st.field20, 0);
    assert_eq!(st.item_field, 0);
    assert_eq!(st.flag_b4, 1);
}

#[test]
fn destructor_blocked_item_and_no_resource() {
    let mut st = DtorState {
        mgr_present: false,
        item: Some(42),
        item_blocked: true,
        resource: false,
        elems: [false; 4],
        field20: 0,
        field1c: 0,
        field68: 0,
        item_field: 42,
        flag_b4: 0,
    };
    let mut ev = Vec::new();
    tes_destructor(&mut st, &mut ev);
    assert!(!ev.iter().any(|e| e.starts_with("activate_item")));
    assert!(!ev.iter().any(|e| e.starts_with("res_")));
    assert!(!ev.iter().any(|e| e == "unk08_v8"));
}
