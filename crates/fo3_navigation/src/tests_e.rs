use crate::band_b::HermitePoint;
use crate::band_e::*;
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;
fn log() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}
fn pt(x: f32, y: f32, z: f32) -> HermitePoint {
    HermitePoint { x, y, z }
}

#[test]
fn query_setup_paths() {
    let lg = log();
    let mut q = QuerySetup::default();
    let a = QueryObject {
        reference: Some(5),
        base: None,
        position: pt(1.0, 0.0, 0.0),
    };
    let b = QueryObject {
        reference: None,
        base: Some(6),
        position: pt(2.0, 0.0, 0.0),
    };
    let mut out = (pt(0.0, 0.0, 0.0), pt(0.0, 0.0, 0.0));
    let l = lg.clone();
    let mut member_copy = move |_: u32| l.borrow_mut().push("copy".into());
    let l = lg.clone();
    let mut prepare = move |p: u32, is_ref: bool, _: Option<u32>, _: Option<u32>| {
        l.borrow_mut().push(format!("prep{p}:{is_ref}"))
    };
    let mut manager_check = |id: u32| id == 3;
    let mut thread_id = || 3u32;
    let l = lg.clone();
    let mut consume = move |r: u32| l.borrow_mut().push(format!("use{r}"));
    // mode 2 with a reference -> early false after mode stored.
    let r = path_query_setup(
        &mut q,
        &a,
        &b,
        &mut out,
        2,
        1.5,
        7,
        8,
        &mut member_copy,
        &mut prepare,
        &mut manager_check,
        &mut thread_id,
        &mut || Some(1),
        &mut consume,
    );
    assert!(!r);
    assert_eq!(q.mode_field, 2);
    assert_eq!(*lg.borrow(), vec!["copy"]);

    // Full run: mode 1, search succeeds.
    let lg2 = log();
    let l = lg2.clone();
    let mut member_copy2 = move |_: u32| l.borrow_mut().push("copy".into());
    let l = lg2.clone();
    let mut prepare2 = move |p: u32, is_ref: bool, _: Option<u32>, _: Option<u32>| {
        l.borrow_mut().push(format!("prep{p}:{is_ref}"))
    };
    let l = lg2.clone();
    let mut consume2 = move |r: u32| l.borrow_mut().push(format!("use{r}"));
    let mut q2 = QuerySetup::default();
    let r = path_query_setup(
        &mut q2,
        &a,
        &b,
        &mut out,
        1,
        1.5,
        7,
        8,
        &mut member_copy2,
        &mut prepare2,
        &mut |_| true,
        &mut || 3,
        &mut || Some(44),
        &mut consume2,
    );
    assert!(r);
    assert!(q2.thread_flag);
    assert_eq!(q2.t2.base, Some(6));
    assert!(!q2.t2.is_ref);
    assert_eq!(out.0, pt(1.0, 0.0, 0.0));
    assert_eq!(*lg2.borrow(), vec!["copy", "prep5:true", "use44"]);

    // Search fails, fallback present -> consume fallback, return false.
    let mut q3 = QuerySetup {
        fallback: Some(8),
        ..Default::default()
    };
    let lg3 = log();
    let l = lg3.clone();
    let mut consume3 = move |r: u32| l.borrow_mut().push(format!("use{r}"));
    let r = path_query_setup(
        &mut q3,
        &a,
        &b,
        &mut out,
        3,
        0.0,
        0,
        0,
        &mut |_| {},
        &mut |_, _, _, _| {},
        &mut |_| false,
        &mut || 0,
        &mut || None,
        &mut consume3,
    );
    assert!(!r);
    assert_eq!(*lg3.borrow(), vec!["use8"]);
    // mode 3: t2 untouched.
    assert_eq!(q3.t2.reference, None);
}

#[test]
fn signal_and_flag() {
    let lg = log();
    let l = lg.clone();
    let mut release = move |sem: u32, n: i32| l.borrow_mut().push(format!("rel{sem}:{n}"));
    assert_eq!(signal_event(None, &mut release), 0);
    let mut state = (41i32, 7u32);
    assert_eq!(signal_event(Some(&mut state), &mut release), 42);
    assert_eq!(*lg.borrow(), vec!["rel7:1"]);
    assert!(!flag_query(None));
    assert!(!flag_query(Some(&0u8)));
    assert!(flag_query(Some(&2u8)));
}

#[test]
fn alpha_cases() {
    // Trait 4011 set -> SetBool and return, no geometry work.
    let lg = log();
    let l = lg.clone();
    let mut scope_enter = move |t: i32| l.borrow_mut().push(format!("enter{t}"));
    let l = lg.clone();
    let mut scope_exit = move || l.borrow_mut().push("exit".into());
    let l = lg.clone();
    let mut tile_set_bool = move |_: u32, id: i32, v: bool| {
        l.borrow_mut().push(format!("bool{id}:{v}"))
    };
    alpha_apply(
        Some(1),
        0.5,
        1.0,
        0.001,
        &mut scope_enter,
        &mut scope_exit,
        &mut |n| Some(n),
        &mut |_| Some(50),
        &mut |_| None,
        &mut |_, id| id == 4011,
        &mut |_, _| 0.0,
        &mut tile_set_bool,
        &mut |_| panic!("no geom"),
        &mut |_, _| panic!("no blend"),
        &mut |_, _| panic!("no prop"),
        &mut |_, _| panic!("no alpha"),
        &mut |_| panic!("no children"),
    );
    assert_eq!(*lg.borrow(), vec!["enter13", "bool4003:false", "exit"]);

    // Geometry path with children: value 0.5, tile float 4009 = 255 -> scale 1.
    let lg = log();
    let l = lg.clone();
    let mut set_alpha = move |p: u32, a: f32| l.borrow_mut().push(format!("alpha{p}:{a}"));
    let mut scope_enter = |_: i32| {};
    let mut scope_exit = || {};
    alpha_apply(
        Some(1),
        0.5,
        0.25,
        0.001,
        &mut scope_enter,
        &mut scope_exit,
        &mut |n| Some(n),
        &mut |pn| if pn == Some(1) { Some(50) } else { None },
        &mut |_| None,
        &mut |_, _| false,
        &mut |_, id| if id == 4009 { 255.0 } else { 0.0 },
        &mut |_, _, _| panic!("no bool"),
        &mut |n| Some(n + 100),
        &mut |v, _s| v,
        &mut |g, _| Some(g + 1000),
        &mut set_alpha,
        &mut |n| if n == 1 { vec![2] } else { vec![] },
    );
    // Node 1: alpha = max(0, 0.5*1) = 0.5 -> prop 1101. Node 2: no tile found
    // upward (tile_for(None path) -> None), geometry 102, alpha uses scale 1
    // inherited from parent recursion (scale passed = 1.0).
    assert_eq!(*lg.borrow(), vec!["alpha1101:0.5", "alpha1102:0.5"]);
}

#[test]
fn key_repeat_cases() {
    // Negative initial delay disables everything.
    let mut k = KeyRepeat {
        key: 5,
        start: 0,
        last: 0,
    };
    let r = key_repeat(&mut k, 1.0, 100, -1.0, 10.0, &mut |_, _| panic!("no"));
    assert_eq!(r, 0);
    assert_eq!(k.key, 5);

    // Special key no longer pressed -> cleared.
    let mut k = KeyRepeat {
        key: 0x8000_0001u32 as i32,
        start: 0,
        last: 0,
    };
    let r = key_repeat(&mut k, 1.0, 100, 10.0, 10.0, &mut |dev, _| {
        assert_eq!(dev, 0xcb);
        false
    });
    assert_eq!(r, 0);
    assert_eq!(k.key, 0);

    // Initial delay elapsed -> returns key, last = now.
    let mut k = KeyRepeat {
        key: 42,
        start: 10,
        last: 0,
    };
    let r = key_repeat(&mut k, 1.0, 100, 50.0, 10.0, &mut |_, _| true);
    assert_eq!(r, 42);
    assert_eq!(k.last, 100);

    // Not yet elapsed -> 0.
    let mut k = KeyRepeat {
        key: 42,
        start: 10,
        last: 0,
    };
    let r = key_repeat(&mut k, 1.0, 30, 50.0, 10.0, &mut |_, _| true);
    assert_eq!(r, 0);
    assert_eq!(k.last, 0);

    // Repeat interval: delay = 100 / rate 2 = 50; elapsed 60 -> fire.
    let mut k = KeyRepeat {
        key: 42,
        start: 0,
        last: 40,
    };
    let r = key_repeat(&mut k, 2.0, 100, 50.0, 100.0, &mut |_, _| true);
    assert_eq!(r, 42);
    assert_eq!(k.last, 100);
}

#[test]
fn search_step_cases() {
    // Goal is the initial node.
    let mut s = SearchState {
        nodes: vec![SearchNode {
            heuristic: 1.0,
            parent: None,
            in_open: false,
        }],
        open: vec![],
        best: None,
        current: None,
        yield_flag: false,
    };
    let r = search_step(
        &mut s,
        &mut |_| Some(0),
        &mut |_| true,
        &mut |_, _| panic!("no"),
        &mut |_, _| panic!("no"),
        &mut |_| panic!("no"),
        &mut |_| panic!("no"),
    );
    assert_eq!(r, Some(0));
    assert_eq!(s.best, Some(0));

    // One neighbour with lower heuristic becomes best; then open empties.
    let mut s = SearchState {
        nodes: vec![
            SearchNode {
                heuristic: 5.0,
                parent: None,
                in_open: false,
            },
            SearchNode {
                heuristic: 2.0,
                parent: None,
                in_open: false,
            },
        ],
        open: vec![],
        best: None,
        current: None,
        yield_flag: false,
    };
    let r = search_step(
        &mut s,
        &mut |_| Some(0),
        &mut |_| false,
        &mut |cur, list| {
            if cur == 0 {
                list.push(1);
            }
        },
        &mut |st, n| {
            st.nodes[n].in_open = true;
            st.open.push(n);
        },
        &mut |st| {
            if st.open.is_empty() {
                None
            } else {
                let n = st.open.remove(0);
                st.nodes[n].in_open = false;
                Some(n)
            }
        },
        &mut |_| panic!("no sleep"),
    );
    assert_eq!(r, None);
    assert_eq!(s.best, Some(1));
    assert_eq!(s.nodes[1].parent, Some(0));
    assert_eq!(s.current, Some(1)); // restored to saved

    // Neighbour that is the current node's parent -> immediate None.
    let mut s = SearchState {
        nodes: vec![
            SearchNode {
                heuristic: 5.0,
                parent: Some(1),
                in_open: false,
            },
            SearchNode {
                heuristic: 2.0,
                parent: None,
                in_open: false,
            },
        ],
        open: vec![],
        best: None,
        current: None,
        yield_flag: false,
    };
    let r = search_step(
        &mut s,
        &mut |_| Some(0),
        &mut |_| false,
        &mut |_, list| list.push(1),
        &mut |_, _| panic!("no insert"),
        &mut |_| None,
        &mut |_| {},
    );
    assert_eq!(r, None);
}
