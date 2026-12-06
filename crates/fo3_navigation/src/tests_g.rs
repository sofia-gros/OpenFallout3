use crate::band_b::HermitePoint;
use crate::band_g::*;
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
fn menu_transition_open() {
    let lg = log();
    let mut state = 3u32;
    let mut held = false;
    let mut flags = 0xffffu32;
    let mut pending = 9u32;
    let mut waiting = true;
    let mut refs = InputRefs {
        first: 0,
        second: 0,
    };
    let l = lg.clone();
    let mut scope_enter = move |c: i32| l.borrow_mut().push(format!("enter{c}"));
    let l = lg.clone();
    let mut scope_exit = move || l.borrow_mut().push("exit".into());
    let mut current_clip = || 5u32;
    let l = lg.clone();
    let mut pre_step = move || l.borrow_mut().push("pre".into());
    let l = lg.clone();
    let mut clip_reset = move |c: u32| l.borrow_mut().push(format!("reset{c}"));
    let l = lg.clone();
    let mut movie_float = move |id: i32, v: f32, p: bool| {
        l.borrow_mut().push(format!("mf{id}:{v}:{p}"))
    };
    let l = lg.clone();
    let mut movie_text = move |id: i32, s: &str, p: bool| {
        l.borrow_mut().push(format!("mt{id}:{s}:{p}"))
    };
    let l = lg.clone();
    let mut movie_enable = move |e: bool| l.borrow_mut().push(format!("me{e}"));
    let l = lg.clone();
    let mut global_call = move |a: i32, b: i32, c: i32| {
        l.borrow_mut().push(format!("g{a}:{b}:{c}"))
    };
    let mut secondary = |_: bool| Some(8u32);
    let l = lg.clone();
    let mut secondary_call = move |s: u32| l.borrow_mut().push(format!("sec{s}"));
    let l = lg.clone();
    let mut group_acquire = move |g: u32, e: bool| {
        l.borrow_mut().push(format!("acq{g}:{e}"))
    };
    let mut group_release = |_: u32, _: bool| panic!("no release");
    menu_input_transition(
        &mut state,
        &mut held,
        false,
        false,
        &mut flags,
        &mut pending,
        &mut waiting,
        &mut refs,
        true, // global_a set and global_b clear, show_movie false:
        false, // -> flags block skipped, waiting cleared
        false,
        false,
        &mut scope_enter,
        &mut scope_exit,
        &mut current_clip,
        &mut pre_step,
        &mut clip_reset,
        &mut movie_float,
        &mut movie_text,
        &mut movie_enable,
        &mut global_call,
        &mut secondary,
        &mut secondary_call,
        &mut group_acquire,
        &mut group_release,
        "CLIP",
    );
    assert_eq!(state, 5);
    assert_eq!(flags, 0xffff); // untouched because global_a && !global_b && !show
    assert_eq!(pending, 0);
    assert!(!waiting);
    assert_eq!((refs.first, refs.second), (1, 1));
    assert_eq!(
        *lg.borrow(),
        vec![
            "enter13", "pre", "reset5", "mt4044:CLIP:true", "metrue", "g0:0:0", "sec8",
            "acq1073741824:true", "acq6:true", "exit"
        ]
    );

    // state 5 -> 2.
    let mut state2 = 5u32;
    menu_input_transition(
        &mut state2,
        &mut held,
        false,
        false,
        &mut flags,
        &mut pending,
        &mut waiting,
        &mut refs,
        false,
        false,
        false,
        false,
        &mut |_| {},
        &mut || {},
        &mut || 0,
        &mut || {},
        &mut |_| panic!("no"),
        &mut |_, _, _| panic!("no"),
        &mut |_, _, _| panic!("no"),
        &mut |_| panic!("no"),
        &mut |_, _, _| panic!("no"),
        &mut |_| None,
        &mut |_| panic!("no"),
        &mut |_, _| panic!("no"),
        &mut |_, _| panic!("no"),
        "X",
    );
    assert_eq!(state2, 2);

    // state 1, held, active gone -> release in second, first order.
    let lg3 = log();
    let mut state3 = 1u32;
    let mut held3 = true;
    let mut refs3 = InputRefs {
        first: 2,
        second: 3,
    };
    let l = lg3.clone();
    let mut release3 = move |g: u32, e: bool| l.borrow_mut().push(format!("rel{g}:{e}"));
    menu_input_transition(
        &mut state3,
        &mut held3,
        false,
        false,
        &mut flags,
        &mut pending,
        &mut waiting,
        &mut refs3,
        false,
        false,
        false,
        false,
        &mut |_| {},
        &mut || {},
        &mut || 0,
        &mut || {},
        &mut |_| panic!("no"),
        &mut |_, _, _| panic!("no"),
        &mut |_, _, _| panic!("no"),
        &mut |_| panic!("no"),
        &mut |_, _, _| panic!("no"),
        &mut |_| None,
        &mut |_| panic!("no"),
        &mut |_, _| panic!("no"),
        &mut release3,
        "X",
    );
    assert!(!held3);
    assert_eq!((refs3.first, refs3.second), (1, 2));
    assert_eq!(*lg3.borrow(), vec!["rel6:true", "rel1073741824:true"]);
}

#[test]
fn detour_insert() {
    // Path passes straight through a sphere; both tangent crosses valid with
    // cross1 only: insert firstPoints[0] at j+1, secondPoints[1] at j+2.
    let mut entries: Vec<DetourEntry> = (0..5)
        .map(|i| DetourEntry {
            point: pt(i as f32 * 10.0, 0.0, 0.0),
            parent: 1,
        })
        .collect();
    let sphere = Sphere {
        point: pt(15.0, 0.0, 0.0),
        radius: 6.0,
    };
    let mut hit = |a: HermitePoint, _: HermitePoint, _: &Sphere| a.x == 10.0;
    let mut tangents = |_: &Sphere, p: HermitePoint| {
        Some((
            pt(p.x, 5.0, 0.0),
            pt(p.x, -5.0, 0.0),
        ))
    };
    let mut check_a = |_: HermitePoint| true;
    // cross1 = fv0 && sv1 ; make fv = [true, false], sv = [true, true].
    let mut check_b = |from: HermitePoint, to: HermitePoint| {
        !(from.x == 10.0 && to.y < 0.0)
    };
    sphere_detour(
        &mut entries,
        Some(&[sphere]),
        &mut hit,
        &mut tangents,
        &mut check_a,
        &mut check_b,
    );
    // j=1 (point 10): k scan: entry at 20 is inside (25 < 36); entry 30 is not
    // (225) -> k=3. Remove(j+1, k-j-1) drops the x=20 entry, then inserts at
    // 2: firstPoints[ib=0]=(10,5,0); at 3: secondPoints[ia=1]=(30,-5,0).
    assert_eq!(entries.len(), 6);
    assert_eq!(entries[2].point, pt(10.0, 5.0, 0.0));
    assert_eq!(entries[3].point, pt(30.0, -5.0, 0.0));
    assert_eq!(entries[4].point, pt(30.0, 0.0, 0.0));
    assert_eq!(entries[2].parent, 1);

    // No inputs -> untouched.
    let mut e2 = vec![DetourEntry {
        point: pt(0.0, 0.0, 0.0),
        parent: 0,
    }];
    sphere_detour(
        &mut e2,
        None,
        &mut |_, _, _| panic!("no"),
        &mut |_, _| panic!("no"),
        &mut |_| panic!("no"),
        &mut |_, _| panic!("no"),
    );
    assert_eq!(e2.len(), 1);
}

#[test]
fn hide_menus_cases() {
    let lg = log();
    let l = lg.clone();
    let mut lookup = move |id: i32| {
        l.borrow_mut().push(format!("lk{id}"));
        if id == 1002 {
            None
        } else {
            Some(id as u32)
        }
    };
    let l = lg.clone();
    let mut hide = move |el: u32| l.borrow_mut().push(format!("hide{el}"));
    let l = lg.clone();
    let mut global_call = move || l.borrow_mut().push("glob".into());
    let l = lg.clone();
    let mut other_call = move |a: i32| l.borrow_mut().push(format!("other{a}"));
    let l = lg.clone();
    let mut state_call = move |h: u32, a: i32| l.borrow_mut().push(format!("call{h}:{a}"));
    hide_menus(
        Some((true, 77)),
        &mut lookup,
        &mut hide,
        &mut global_call,
        Some((5, 1)),
        &mut other_call,
        &mut state_call,
    );
    assert_eq!(
        *lg.borrow(),
        vec![
            "lk1003", "hide1003", "lk1002", "lk1035", "hide1035", "lk1023", "hide1023",
            "glob", "other1", "call77:0"
        ]
    );
    // Inactive -> nothing.
    hide_menus(
        Some((false, 77)),
        &mut |_| panic!("no"),
        &mut |_| panic!("no"),
        &mut || panic!("no"),
        None,
        &mut |_| panic!("no"),
        &mut |_, _| panic!("no"),
    );
}

#[test]
fn item_release_cases() {
    let lg = log();
    let mut item = ReleaseItem {
        inner_table: (11, 22),
        guard_a: 1,
        guard_b: 0,
        resource_a: Some(31),
        target_a: Some(41),
        resource_b: Some(32),
        target_b: Some(42),
    };
    let l = lg.clone();
    let mut notify = move |sub: u32, res: u32, a: u32, b: u32| {
        l.borrow_mut().push(format!("ntf{sub}:{res}:{a}:{b}"))
    };
    let l = lg.clone();
    let mut controller_release = move |c: u32, t: u32| {
        l.borrow_mut().push(format!("crel{c}:{t}"))
    };
    let l = lg.clone();
    let mut resource_release = move |r: u32, v: i32| {
        l.borrow_mut().push(format!("rrel{r}:{v}"))
    };
    item_release(
        &mut item,
        1,
        false,
        Some(99),
        &mut notify,
        &mut controller_release,
        &mut resource_release,
    );
    // Only pair A (guard_b == 0).
    assert_eq!(*lg.borrow(), vec!["ntf99:31:11:22", "crel22:41", "rrel31:1"]);
    assert_eq!(item.resource_a, None);
    assert_eq!(item.resource_b, Some(32));

    // Gate closed: global 0 and flag false -> nothing.
    item_release(
        &mut item,
        0,
        false,
        Some(99),
        &mut |_, _, _, _| panic!("no"),
        &mut |_, _| panic!("no"),
        &mut |_, _| panic!("no"),
    );
}

#[test]
fn raycast_setup_cases() {
    let mut s = RaycastSetup {
        field78: 55,
        field7c: None,
        obj80_field24: 0,
        obj80_field_a0: 0,
        obj80_field_a4: None,
        obj80_field_a8: Some(1),
    };
    // No resource -> false.
    let r = raycast_setup(
        &mut s,
        3,
        Some(8),
        &mut |_| None,
        &mut |_| panic!("no"),
        &mut || panic!("no"),
        &mut || panic!("no"),
        &mut || panic!("no"),
    );
    assert!(!r);
    // Flagged resource -> sub ref.
    let lg = log();
    let l = lg.clone();
    let mut init = move || l.borrow_mut().push("init".into());
    let r = raycast_setup(
        &mut s,
        3,
        Some(8),
        &mut |_| Some((1u8, 20u32)),
        &mut |res| Some(res + 100),
        &mut init,
        &mut || 60,
        &mut || 61,
    );
    assert!(r);
    assert_eq!(s.field7c, Some(120));
    assert_eq!(s.obj80_field24, 0x30026);
    assert_eq!(s.obj80_field_a0, 55);
    assert_eq!(s.obj80_field_a4, Some(61));
    assert_eq!(s.obj80_field_a8, None);
    assert_eq!(*lg.borrow(), vec!["init"]);
    // Unflagged -> global ref; global missing -> false after storing None.
    let r = raycast_setup(
        &mut s,
        3,
        None,
        &mut |_| Some((0u8, 20u32)),
        &mut |_| panic!("no sub"),
        &mut || panic!("no init"),
        &mut || panic!("no"),
        &mut || panic!("no"),
    );
    assert!(!r);
    assert_eq!(s.field7c, None);
}

#[test]
fn request_read_versions() {
    let lg = log();
    let l = lg.clone();
    let mut read_location = move |n: &str| l.borrow_mut().push(format!("loc:{n}"));
    let l = lg.clone();
    let mut read = move |n: &str, sz: u32| l.borrow_mut().push(format!("{n}:{sz}"));
    let l = lg.clone();
    let mut create_array = move || l.borrow_mut().push("create".into());
    let l = lg.clone();
    let mut resize_array = move |c: u32, cl: bool| {
        l.borrow_mut().push(format!("resize{c}:{cl}"))
    };
    let l = lg.clone();
    let mut read_node = move |i: u32| l.borrow_mut().push(format!("node{i}"));
    request_read(
        &mut read_location,
        &mut read,
        &mut || 21u8,
        &mut || 2u32,
        &mut create_array,
        &mut resize_array,
        &mut read_node,
    );
    assert_eq!(
        *lg.borrow(),
        vec![
            "loc:start", "loc:goal", "f68:4", "f6c:4", "f70:4", "f74:4", "f78:4", "f88:4",
            "f8c:4", "f99:1", "f98:1", "f9a:1", "f9b:1", "f9c:1", "f9d:1", "f9f:1", "f90:4",
            "fa0:1", "fa1:1", "avoid_center:12", "fa2:1", "fa3:1", "fa4:1", "fa8:4",
            "f9e:1", "fac:1", "create", "resize2:true", "node0", "node1"
        ]
    );

    // Version 12: no gated reads, count 0 -> no array.
    let lg2 = log();
    let l = lg2.clone();
    let mut read2 = move |n: &str, sz: u32| l.borrow_mut().push(format!("{n}:{sz}"));
    request_read(
        &mut |_| {},
        &mut read2,
        &mut || 12u8,
        &mut || 0u32,
        &mut || panic!("no create"),
        &mut |_, _| panic!("no resize"),
        &mut |_| panic!("no node"),
    );
    assert_eq!(lg2.borrow().len(), 13);
}
