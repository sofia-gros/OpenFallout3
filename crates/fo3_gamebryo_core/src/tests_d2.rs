use crate::band_d2::*;
use std::cell::RefCell;

type Log = RefCell<Vec<String>>;
fn push(log: &Log, s: String) {
    log.borrow_mut().push(s);
}

fn run(log: &Log, name: &str, file: Option<usize>) -> TreeGlobals {
    let mut globals = TreeGlobals::default();
    let mut fmt = |template: &str, arg: &str| {
        push(log, format!("fmt:{template}|{arg}"));
        format!("{template}#{arg}")
    };
    let mut open = |_: &str, mode: i32, size: u32| {
        push(log, format!("open{mode},{size}"));
        file
    };
    let mut process = |f: usize| push(log, format!("process{f}"));
    let mut delete = |f: usize| push(log, format!("delete{f}"));
    let mut load_tex = |p: &str| {
        push(log, format!("tex:{p}"));
        55usize
    };
    let mut cs = || StencilProp::new();
    let mut ca = || AlphaProp::new();
    load_tree_lod(&mut globals, name, &mut fmt, &mut open, &mut process, &mut delete, &mut load_tex, &mut cs, &mut ca);
    globals
}

#[test]
fn tree_lod_dead_variant() {
    let log = Log::new(vec![]);
    let g = run(&log, "SomeWorld", Some(9));
    assert_eq!(g.texture, Some(55));
    assert_eq!(g.texture_mirror, Some(55));
    assert!(g.loaded_flag);
    assert_eq!(g.stencil.unwrap().flags, 0x4d80);
    let alpha = g.alpha.unwrap();
    assert_eq!(alpha.flags, 0x12ec);
    assert_eq!(alpha.test_ref, 0x80);
    let l = log.borrow();
    assert!(l.contains(&"process9".to_string()));
    assert!(l.contains(&"delete9".to_string()));
    assert!(l.iter().any(|s| s.contains("TreeDeadLOD.dds")));
}

#[test]
fn tree_lod_swamp_and_missing_file() {
    let log = Log::new(vec![]);
    let g = run(&log, "DLC4PointLookout", None);
    assert!(g.loaded_flag);
    let l = log.borrow();
    assert!(!l.iter().any(|s| s.starts_with("process")));
    assert!(l.iter().any(|s| s.contains("TreeSwampLOD.dds")));
}
