// Tests for d12 (0x0042ea50), written from the trace before implementation.
// Special actors (IsSpecial(1)) whose idle path ends in the skeleton seam
// name take the special arm: the path is rebuilt from the base seam (the
// directory seam is appended only when the idle path does not start with
// it), the tail is replaced, and list scans are submitted and deleted in
// order: base tail, then per-race-type tails A and B when the actor's race
// name is non-empty, then the final tail. Non-special: a skeleton-named
// weapon (or forced) with skeleton use loads through the skeleton loader
// with the race context; a character replaces the last path component with
// the child/male/female suffix and loads through the checker; both submit
// and delete the list, then the tail arm copies every animation file name
// (prepending) and submits that list with the model path whose tail was
// replaced. String constants are seams; nothing is invented for them.
use super::*;
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;

fn seams(log: &Log) -> AnimSeams {
    let l = log.clone();
    let l2 = log.clone();
    AnimSeams {
        skeleton_name: "skeleton".to_string(),
        special_base: "BASE\\".to_string(),
        special_dir: "SPECIAL".to_string(),
        tail_a: "\\tailA".to_string(),
        tail_c: "\\tailC".to_string(),
        tail_d: "\\tailD".to_string(),
        child_suffix: "\\child".to_string(),
        male_suffix: "\\male".to_string(),
        female_suffix: "\\female".to_string(),
        race_name: Box::new(move |_t| None),
        fmt_a: Box::new(move |p| format!("\\{p}A")),
        fmt_b: Box::new(move |p| format!("\\{p}B")),
        scan: Box::new(move |path, _idle| {
            l.borrow_mut().push(format!("scan:{path}"));
            100
        }),
        load_skeleton: Box::new(move |_idle, _ctx| 200),
        make_list: Box::new({
            let mut n = 300;
            move || {
                let v = n;
                n += 100;
                v
            }
        }),
        anim_files: Box::new(move |_m| Vec::new()),
        record: Box::new(move |e| l2.borrow_mut().push(e.to_string())),
    }
}

fn actor() -> ActorInfo {
    ActorInfo {
        special: false,
        is_actor: false,
        is_character: false,
        is_child: false,
        gender: 0,
        race_type: None,
        race_ctx: 0,
    }
}

#[test]
fn special_arm_scan_sequence() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let mut s = seams(&log);
    s.race_name = Box::new(move |_t| Some("RaceX".to_string()));
    let mut a = actor();
    a.special = true;
    a.is_actor = true;
    a.race_type = Some(3);
    load_animation_files(
        &mut s,
        "chars\\skeleton.nif",
        1,
        55,
        Some(&a),
        false,
        false,
    );
    assert_eq!(
        *log.borrow(),
        vec![
            "scan:BASE\\SPECIALchars\\tailA",
            "submit:100:prio=1:queued=55:extra=null",
            "delete_list:100",
            "scan:BASE\\SPECIALchars\\RaceXA",
            "submit:100:prio=1:queued=55:extra=null",
            "delete_list:100",
            "scan:BASE\\SPECIALchars\\RaceXB",
            "submit:100:prio=1:queued=55:extra=null",
            "delete_list:100",
            "scan:BASE\\SPECIALchars\\tailC",
            "submit:100:prio=1:queued=55:extra=null",
            "delete_list:100",
        ]
    );
}

#[test]
fn skeleton_branch_uses_loader() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let mut s = seams(&log);
    let l = log.clone();
    s.load_skeleton = Box::new(move |idle, ctx| {
        l.borrow_mut().push(format!("load_skel:{idle}:{ctx}"));
        200
    });
    load_animation_files(&mut s, "chars\\skeleton.nif", 2, 0, None, true, false);
    assert_eq!(
        *log.borrow(),
        vec![
            "load_skel:chars\\skeleton.nif:0".to_string(),
            "submit:200:prio=2:queued=0:extra=null".to_string(),
            "delete_list:200".to_string(),
        ]
    );
}

#[test]
fn character_branch_and_tail() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let mut s = seams(&log);
    s.anim_files = Box::new(move |_m| vec!["a.kf".to_string(), "b.kf".to_string()]);
    let mut a = actor();
    a.is_character = true;
    a.is_child = true;
    load_animation_files(&mut s, "chars\\idle.nif", 1, 0, Some(&a), true, false);
    assert_eq!(
        *log.borrow(),
        vec![
            "new_list:300".to_string(),
            "char_load:chars\\child".to_string(),
            "submit:300:prio=1:queued=0:extra=null".to_string(),
            "delete_list:300".to_string(),
            "copy:a.kf".to_string(),
            "copy:b.kf".to_string(),
            "submit:400:prio=1:queued=0:extra=chars\\tailD".to_string(),
            "delete_list:400".to_string(),
        ]
    );
}
