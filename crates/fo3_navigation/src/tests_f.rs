use crate::band_b::HermitePoint;
use crate::band_f::*;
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
fn block_attach_paths() {
    let lg = log();
    let mut b = AttachBlock {
        mesh: Some(1),
        node: Some(2),
        node_parent: Some(3),
        old_mesh: Some(4),
        attached: false,
        high_priority: true,
    };
    let (mut ca, mut cb) = (10, 20);
    let l = lg.clone();
    let mut remove_from_list = move || l.borrow_mut().push("rm".into());
    let l = lg.clone();
    let mut detach = move |o: Option<u32>| l.borrow_mut().push(format!("det{:?}", o));
    let l = lg.clone();
    let mut attach = move |o: Option<u32>, f: bool| {
        l.borrow_mut().push(format!("att{:?}:{f}", o))
    };
    let l = lg.clone();
    let mut prepare = move || l.borrow_mut().push("prep".into());
    let mut in_list = || false;
    let l = lg.clone();
    let mut add_to_list = move || l.borrow_mut().push("add".into());
    block_attach(
        &mut b,
        &mut ca,
        &mut cb,
        &mut remove_from_list,
        &mut detach,
        &mut attach,
        &mut prepare,
        &mut in_list,
        &mut add_to_list,
    );
    // old + node: rm, detach parent, attach node; high: cb-1, ca+1.
    assert_eq!(*lg.borrow(), vec!["rm", "detSome(3)", "attSome(2):true", "prep", "add"]);
    assert_eq!((ca, cb), (11, 19));
    assert!(b.attached);
    assert_eq!(b.old_mesh, None);

    // Already attached -> nothing.
    let lg2 = log();
    block_attach(
        &mut b,
        &mut ca,
        &mut cb,
        &mut || panic!("no"),
        &mut |_| panic!("no"),
        &mut |_, _| panic!("no"),
        &mut || panic!("no"),
        &mut || panic!("no"),
        &mut || panic!("no"),
    );
    assert!(lg2.borrow().is_empty());

    // No old, no node, low priority, in list already.
    let mut b2 = AttachBlock {
        mesh: Some(7),
        node: None,
        node_parent: None,
        old_mesh: None,
        attached: false,
        high_priority: false,
    };
    let lg3 = log();
    let l = lg3.clone();
    let mut attach3 = move |o: Option<u32>, _: bool| l.borrow_mut().push(format!("att{:?}", o));
    block_attach(
        &mut b2,
        &mut ca,
        &mut cb,
        &mut || panic!("no rm"),
        &mut |_| panic!("no det"),
        &mut attach3,
        &mut || {},
        &mut || true,
        &mut || panic!("no add"),
    );
    assert_eq!(*lg3.borrow(), vec!["attSome(7)"]);
    assert_eq!((ca, cb), (11, 20)); // low priority, no old: cb + 1
}

#[test]
fn terrain_chunk_ctor() {
    let lg = log();
    let l = lg.clone();
    let mut scope_enter = move |c: i32| l.borrow_mut().push(format!("enter{c}"));
    let l = lg.clone();
    let mut scope_exit = move || l.borrow_mut().push("exit".into());
    let mut root_world = |_: u32| 42;
    let l = lg.clone();
    let mut make_task = move |o: u32, w: u32, x: i32, y: i32, lc: u32| {
        l.borrow_mut().push(format!("task{o}:{w}:{x}:{y}:{lc}"));
        6
    };
    let l = lg.clone();
    let mut task_run = move |t: u32| l.borrow_mut().push(format!("run{t}"));
    let c = terrain_chunk_new(
        1,
        2,
        3,
        4,
        &mut scope_enter,
        &mut scope_exit,
        &mut root_world,
        &mut make_task,
        &mut task_run,
        9,
    );
    assert_eq!(*lg.borrow(), vec!["enter35", "task9:42:3:4:2", "run6", "exit"]);
    assert_eq!(c.task, Some(6));
    assert!(c.slots.iter().all(|s| s.is_none()));
    assert!(!c.flag1 && !c.flag2 && !c.flag3);
}

#[test]
fn record_update_paths() {
    let lg = log();
    let l = lg.clone();
    let mut apply = move |rec: u32, key: u32| l.borrow_mut().push(format!("apply{rec}:{key}"));
    record_update(
        Some(1),
        &mut || 10,
        &mut || 20,
        &mut |_, idx| if idx == 20 { Some(30) } else { None },
        &mut apply,
    );
    assert_eq!(*lg.borrow(), vec!["apply30:10"]);
    // No root -> key/index still read, no lookup.
    record_update(
        None,
        &mut || 10,
        &mut || 20,
        &mut |_, _| panic!("no lookup"),
        &mut |_, _| panic!("no apply"),
    );
}

#[test]
fn door_expand_cases() {
    let lg = log();
    let mut s = DoorSearch {
        selected: None,
        origin: pt(0.0, 0.0, 0.0),
        mode: 0,
        limit: 0.0,
        actor: Some(1),
        filter: 1,
        refs: vec![],
        output: vec![],
    };
    let input = DoorEntry {
        base: 10.0,
        weight: 0.0,
        owner: true,
        first: 100,
        second: 200,
        reference: 0,
        position: pt(0.0, 0.0, 0.0),
        use_position: 0,
    };
    let mut collect_a = |_: u32, refs: &mut Vec<DoorRef>| {
        refs.push(DoorRef {
            id: 1,
            base_form: 50,
            position: pt(3.0, 4.0, 0.0),
            entry_position: pt(3.0, 4.0, 0.0),
        });
        refs.push(DoorRef {
            id: 2,
            base_form: 51,
            position: pt(0.0, 0.0, 0.0),
            entry_position: pt(0.0, 0.0, 0.0),
        });
    };
    let mut disabled = |id: u32| id == 2;
    let mut owner_a = |_: u32| Some(300u32);
    let mut owner_b = |_: u32| Some(400u32);
    let l = lg.clone();
    let mut guard_new = move |id: u32| l.borrow_mut().push(format!("g{id}"));
    let l = lg.clone();
    let mut guard_drop = move || l.borrow_mut().push("gd".into());
    let mut access = |_: Option<u32>, _: u32, yes: &mut bool| {
        *yes = false;
        true
    };
    let mut door_form = |_: u32| false;
    let l = lg.clone();
    let mut hash_lookup = move |key: u32, score: f32, found: &mut Option<usize>| {
        l.borrow_mut().push(format!("hash{key}:{score}"));
        *found = Some(0);
        0
    };
    let mut entries = vec![DoorEntry::default()];
    let r = door_expand(
        &mut s,
        &input,
        &mut collect_a,
        &mut |_, _| panic!("no collect b"),
        &mut disabled,
        &mut owner_a,
        &mut owner_b,
        &mut guard_new,
        &mut guard_drop,
        &mut access,
        &mut door_form,
        &mut hash_lookup,
        &mut entries,
    );
    assert!(r);
    // distance from origin (0,0,0) to (3,4,0) = 5; score = 5 + 10 = 15.
    assert_eq!(*lg.borrow(), vec!["g1", "hash300:15", "gd"]);
    assert_eq!(s.output.len(), 1);
    assert!(s.output[0].owner);
    assert_eq!(s.output[0].first, 300);
    assert_eq!(s.output[0].weight, 1.0);
    assert_eq!(s.output[0].reference, 1);

    // Early return: filter not 1/3 and no actor.
    let mut s2 = DoorSearch {
        selected: None,
        origin: pt(0.0, 0.0, 0.0),
        mode: 0,
        limit: 0.0,
        actor: None,
        filter: 0,
        refs: vec![],
        output: vec![],
    };
    let r = door_expand(
        &mut s2,
        &input,
        &mut |_, refs: &mut Vec<DoorRef>| refs.clear(),
        &mut |_, _| {},
        &mut |_| false,
        &mut |_| None,
        &mut |_| None,
        &mut |_| panic!("no guard"),
        &mut || panic!("no drop"),
        &mut |_, _, _| panic!("no access"),
        &mut |_| false,
        &mut |_, _, _| panic!("no hash"),
        &mut vec![],
    );
    assert!(r);
    assert!(s2.output.is_empty());
}
