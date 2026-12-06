//! トレースだけから書いた期待値 (実装前作成)。
use fo3_gamebryo_core::reatk_b1_e0000b::m08::*;
use fo3_gamebryo_core::reatk_b1_e0000b::Log;

#[test]
fn fdb90_water() {
    let cells: Vec<Option<CellW>> = (0..25).map(|i| {
        if i == 12 { Some(CellW { dist: 50.0 }) } else if i == 0 { Some(CellW { dist: 999.0 }) } else { None }
    }).collect();
    let mk = |blocked: bool, base: f32| GWater { blocked, ready_1760: true, ready_1768: true, ac: true,
        base, extra_top: 10.0, other: 50.0, pos: (5000.0, -5000.0), cells: cells.clone() };
    let g = mk(false, 100.0);
    let mut log = Log::new();
    let (gx, gy) = water_update(&g, &mut log);
    assert_eq!((gx, gy), (1, -2));
    // center cell is interior and dist < top=110 -> detail call; corner is edge -> simple call
    assert_eq!(log.iter().filter(|e| **e == "cell_detail").count(), 1);
    assert_eq!(log.iter().filter(|e| **e == "cell_simple").count(), 1);
    assert_eq!(*log.last().unwrap(), "node_update2");
    // blocked -> early call only
    let mut log = Log::new();
    water_update(&mk(true, 100.0), &mut log);
    assert_eq!(log, ["early_call"]);
    // base < other + 0.5 -> stop after assign
    let mut log = Log::new();
    water_update(&mk(false, 50.0), &mut log);
    assert_eq!(log, ["assign_global"]);
}
#[test]
fn fdf00_swap() {
    let mut w = [0u32; 48];
    w[0] = 0x01020304;
    w[47] = 0xaabbccdd;
    swap_words(&mut w);
    assert_eq!(w[0], 0x04030201);
    assert_eq!(w[47], 0xddccbbaa);
}
#[test]
fn fe0f0_settings() {
    let s = water_settings();
    assert_eq!(s.unk00, 0.1);
    assert_eq!(s.unk04, 90.0);
    assert_eq!(s.unk94, 1000.0);
    assert_eq!(s.unk28, 0x808000);
    assert_eq!(s.unk2c, 0x190000);
    assert_eq!(s.unk30, 0xffffff);
    assert_eq!(s.unk40, 0.985);
    assert_eq!(s.unk58, 10.0);
    assert_eq!(s.unk88, 500.0);
    assert_eq!(s.unka4, 10000.0);
}
#[test]
fn fe240_water_obj() {
    let mut log = Log::new();
    assert!(!get_water(true, &mut log));
    assert!(log.is_empty());
    let mut log = Log::new();
    assert!(get_water(false, &mut log));
    assert_eq!(log, ["create", "init", "flag40000000", "flag400", "flag8", "flag10", "flag20", "set_name", "set_owner"]);
}
#[test]
fn fe5b0_owner() {
    let mut log = Log::new();
    assert_eq!(set_owner(true, 7, &mut log), None);
    assert_eq!(log, ["slot4c"]);
    let mut log = Log::new();
    assert_eq!(set_owner(false, 7, &mut log), Some(7));
    assert_eq!(log, ["slot48"]);
}
#[test]
fn fe8d0_save() {
    let mut log = Log::new();
    let ids = save_form(Some(3), Some(4), [Some(10), None, Some(12)], false, 5, 6, &mut log);
    assert_eq!(ids, [10, 0, 12]);
    assert_eq!(log, ["begin", "comp", "write_name", "write_a", "write_f", "write_model",
        "write_sound", "write_extra", "close1", "write_data", "write_groups", "close2"]);
    // no sound/extra, with swap
    let mut log = Log::new();
    save_form(None, None, [None, None, None], true, 5, 6, &mut log);
    assert_eq!(log, ["begin", "comp", "write_name", "write_a", "write_f", "write_model",
        "close1", "swap", "write_data", "swap", "write_groups", "close2"]);
}
#[test]
fn ff4a0_modifiers() {
    // slot0: cast succeeds -> stays; slot1: empty -> skip; slot2: cast fails, owner name non-empty -> error A; slot3: cast fails, no owner path
    let mut re = false;
    let mods = vec![Some(100), None, Some(102), Some(103)];
    let casts = vec![Some(200), None, None, None];
    let mut log = Log::new();
    let out = resolve_modifiers(Some(OwnerIn { name: Some("ed"), form_id: 55 }), &mut re, &mods, &casts, &mut log);
    assert_eq!(out, [Some(200), None, None, None]);
    assert_eq!(log, ["adjust", "cast", "adjust", "cast", "error_a", "adjust", "cast", "error_a"]);
    assert!(!re);
    // owner with empty editor name -> error B
    let mut log = Log::new();
    resolve_modifiers(Some(OwnerIn { name: Some(""), form_id: 55 }), &mut re, &[Some(1)], &[None], &mut log);
    assert_eq!(log, ["adjust", "cast", "error_b"]);
    // no owner: cast fail -> error C
    let mut log = Log::new();
    let out = resolve_modifiers(None, &mut re, &[Some(1)], &[None], &mut log);
    assert_eq!(out, [None]);
    assert_eq!(log, ["cast", "error_c"]);
}
