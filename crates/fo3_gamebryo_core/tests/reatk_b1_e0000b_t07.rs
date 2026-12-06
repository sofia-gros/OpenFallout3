//! トレースだけから書いた期待値 (実装前作成)。
use fo3_gamebryo_core::reatk_b1_e0000b::m07::*;
use fo3_gamebryo_core::reatk_b1_e0000b::Log;

#[test]
fn f4970_debug() {
    let mut log = Log::new();
    let out = debug_output(Some("BASE"), Some("WORLD"), "celldesc", "REFTYPE", 42, &mut log);
    assert_eq!(log, ["fmt_base", "fmt_world", "get_desc", "output"]);
    assert_eq!(out.cell_text, "celldesc");
    assert_eq!(out.ref_id, 42);
    let mut log = Log::new();
    debug_output(None, None, "", "REFTYPE", 42, &mut log);
    assert_eq!(log, ["get_desc", "output"]);
}
#[test]
fn f4c30_save() {
    let inp = SaveIn { flags: 0x20 | 0x10000000 | 4 | 0x10, marker: true, version: 0x43, debug: false,
        is_actor: false, v1: 3, v2: 5, start: 0, size_pos: 10, end: 30 };
    let mut log = Log::new();
    let size = save_ref(&inp, &mut log);
    assert_eq!(size, Some(20));
    assert_eq!(log, ["header", "write_marker", "write_size0", "extra20", "value1_write", "value1_call",
        "data_call", "value2_write", "value2_call", "write_unk38", "write_size"]);
    // minimal: no flags, no marker
    let inp = SaveIn { flags: 0, marker: false, version: 0, debug: false, is_actor: false, v1: 0, v2: 0, start: 0, size_pos: 0, end: 0 };
    let mut log = Log::new();
    assert_eq!(save_ref(&inp, &mut log), None);
    assert_eq!(log, ["header"]);
    // debug with record -> debug line; oversize -> error log before write_size
    let inp = SaveIn { flags: 0, marker: true, version: 0, debug: true, is_actor: false, v1: 0, v2: 0, start: 0, size_pos: 0, end: 0x20000 };
    let mut log = Log::new();
    save_ref(&inp, &mut log);
    assert!(log.contains(&"debug_line"));
    assert!(log.contains(&"error_size"));
}
#[test]
fn f4e30_load() {
    let mut log = Log::new();
    let early = load_ref(0x10 | 0xa4021c40 | 0x8000020, false, false, true, &mut log);
    assert!(!early);
    assert_eq!(log, ["header", "read_unk38", "comp_load", "inv_load"]);
    // high bit path with holder and no object -> early return via holder load
    let mut log = Log::new();
    let early = load_ref(1 << 28, false, true, true, &mut log);
    assert!(early);
    assert_eq!(log, ["header", "holder_load"]);
    // high bit, object exists -> counted load
    let mut log = Log::new();
    let early = load_ref(1 << 28, false, false, false, &mut log);
    assert!(!early);
    assert_eq!(log, ["header", "counted_load"]);
    // actor mask differs: 0x400 is only in the non-actor mask
    let mut log = Log::new();
    load_ref(0x400, true, false, false, &mut log);
    assert_eq!(log, ["header"]);
    let mut log = Log::new();
    load_ref(0x400, false, false, false, &mut log);
    assert_eq!(log, ["header", "comp_load"]);
}
#[test]
fn f5280_named() {
    let seqs = vec![Some(SeqS { name: "open".into(), f44: false, f2c: 2.0, f30: 9.0 })];
    let mut log = Log::new();
    let (ok, range) = play_named(true, Some(&seqs), "open", 5.0, 99.0, &mut log);
    assert!(ok);
    assert_eq!(range, Some((5.0, 5.0, 5.0)));
    assert_eq!(log, ["mgr_zero", "flag8_set", "activate", "rec_flag", "rec_update", "after_call", "deactivate", "flag8_clear"]);
    // f between f2c and f30: start=end=f, f48=f
    let seqs = vec![Some(SeqS { name: "open".into(), f44: true, f2c: 2.0, f30: 9.0 })];
    let mut log = Log::new();
    let (ok, range) = play_named(true, Some(&seqs), "open", 5.0, 99.0, &mut log);
    assert!(ok);
    assert_eq!(range, Some((5.0, 5.0, 5.0)));
    assert!(!log.contains(&"activate"));
    // f below f2c: start=f2c, end=global
    let mut log = Log::new();
    let (_, range) = play_named(true, Some(&seqs), "open", 1.0, 99.0, &mut log);
    assert_eq!(range, Some((2.0, 99.0, 99.0)));
    // not found / no mgr / no rec
    let mut log = Log::new();
    assert!(!play_named(true, Some(&seqs), "nope", 1.0, 99.0, &mut log).0);
    assert!(!play_named(false, Some(&seqs), "open", 1.0, 99.0, &mut Log::new()).0);
    assert!(!play_named(true, None, "open", 1.0, 99.0, &mut Log::new()).0);
}
#[test]
fn f5ac0_attach() {
    assert_eq!(attach_new(true, 0, 7), Some((0x10000, 0)));
    assert_eq!(attach_new(true, 0x10000, 7), Some((0x10000, 7)));
    assert_eq!(attach_new(false, 0, 7), None);
}
#[test]
fn f6460_release() {
    let mut log = Log::new();
    release_holder(Some((Some(0), Some(3))), &mut log);
    assert_eq!(log, ["dec1", "cleanup1", "clear1", "dec2", "clear2", "clean_owner", "free_global", "clear_self"]);
    let mut log = Log::new();
    release_holder(Some((None, None)), &mut log);
    assert_eq!(log, ["clean_owner", "free_global", "clear_self"]);
    let mut log = Log::new();
    release_holder(None, &mut log);
    assert!(log.is_empty());
}
#[test]
fn f64e0_init() {
    let o = init_object();
    assert_eq!(o.unk14, i32::MIN);
    assert_eq!(o.unk08, 2);
    assert_eq!(o.floats[0], 1.0);
    assert_eq!(o.floats[5], 1.0);
    assert_eq!(o.floats[10], 1.0);
    assert_eq!(o.floats[1], 0.0);
    assert_eq!(o.floats[15], 0.0);
}
#[test]
fn f7570_toggle() {
    let mut log = Log::new();
    let (name, f) = toggle_sequence(Some(9), "Open", true, 111.0, -22.0, &mut log);
    assert_eq!(name, "Close");
    assert_eq!(f, Some(111.0));
    assert_eq!(log, ["add_name", "play_named", "load_pkgs"]);
    let mut log = Log::new();
    let (name, f) = toggle_sequence(Some(9), "close", true, 111.0, -22.0, &mut log);
    assert_eq!(name, "Open");
    assert_eq!(f, Some(111.0));
    // check fails -> default f
    let mut log = Log::new();
    let (_, f) = toggle_sequence(Some(9), "Open", false, 111.0, -22.0, &mut log);
    assert_eq!(f, Some(-22.0));
    // empty name -> no play, still load
    let mut log = Log::new();
    let (_, f) = toggle_sequence(Some(9), "", true, 111.0, -22.0, &mut log);
    assert_eq!(f, None);
    assert_eq!(log, ["load_pkgs"]);
    // unknown name with check -> default
    let mut log = Log::new();
    let (_, f) = toggle_sequence(None, "Jump", true, 111.0, -22.0, &mut log);
    assert_eq!(f, Some(-22.0));
}
