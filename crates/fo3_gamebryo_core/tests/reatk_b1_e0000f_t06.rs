//! 0x004e3dc0 trace-only expectations.
use fo3_gamebryo_core::reatk_b1_e0000f::m06::*;

fn st() -> CellState {
    CellState { ref_present: true, has_3d: true, base_flag40: false, has_cell_obj: false,
        base_type: 0, world_toggle: false, is_interior: false, cell_flag2: false, setting_false: false,
        base_kind: BaseKind::Other, is_v100: false, flag4000: false, check_24ee0: false, prim: false,
        v224: false, base_d3260: false, extra_flag_one: None, geom_check: false, setting: false,
        linked_key: false, cell_lookup: false, ref_ec740: false, is_player: false,
        player_fade0: false, loading: false, node_present: false, e6ad0: false,
        check_61a040: false, global_flag2: false, unk_aa: 0, counts_match: false, unk26: false,
        portal: PortalState::default(), events: Vec::new() }
}

#[test]
fn missing_ref_returns_none() {
    let mut s = st(); s.ref_present = false;
    assert_eq!(add_to_cell(&mut s), (Dir::None, false));
    assert!(s.events.is_empty());
}

#[test]
fn flag40_with_cell_obj_notifies() {
    let mut s = st(); s.base_flag40 = true; s.has_cell_obj = true; s.is_v100 = true;
    let (dir, _) = add_to_cell(&mut s);
    assert_eq!(dir, Dir::Child0);
    assert_eq!(s.events[0], "notify_obj");
}

#[test]
fn v100_dir_child0_and_attach_flow() {
    let mut s = st(); s.is_v100 = true; s.node_present = true;
    let (dir, _) = add_to_cell(&mut s);
    assert_eq!(dir, Dir::Child0);
    assert_eq!(s.events, vec!["attach_ref_dir", "node_init"]);
}

#[test]
fn water_type_interior_warns_and_returns_when_setting_false() {
    let mut s = st(); s.base_type = 0x23; s.is_interior = true; s.cell_flag2 = false; s.setting_false = true; s.is_v100 = true;
    let (dir, _) = add_to_cell(&mut s);
    assert_eq!(dir, Dir::None);
    assert!(s.events.contains(&"water_warn"));
}

#[test]
fn water_type_continues_when_setting_true() {
    let mut s = st(); s.base_type = 0x23; s.is_interior = true; s.setting_false = false; s.is_v100 = true;
    let (dir, _) = add_to_cell(&mut s);
    assert_eq!(dir, Dir::Child0);
    assert!(s.events.contains(&"add_head"));
    assert!(s.events.contains(&"unk64_notify"));
}

#[test]
fn base_kinds_map_to_named_dirs() {
    for (kind, expect) in [(BaseKind::G4c, Dir::Named(1)), (BaseKind::G5c, Dir::Named(8)), (BaseKind::G50, Dir::Named(5))] {
        let mut s = st(); s.base_kind = kind;
        assert_eq!(add_to_cell(&mut s).0, expect);
    }
    let mut s = st(); s.base_kind = BaseKind::G54;
    assert_eq!(add_to_cell(&mut s).0, Dir::Named(1));
    let mut s = st(); s.base_kind = BaseKind::G58;
    assert_eq!(add_to_cell(&mut s).0, Dir::Named(6));
}

#[test]
fn g58_flag4000_falls_through_to_default3() {
    let mut s = st(); s.base_kind = BaseKind::G58; s.flag4000 = true;
    assert_eq!(add_to_cell(&mut s).0, Dir::Named(3));
}

#[test]
fn type1e_with_check_gets_b4_and_da620_when_not_d3260() {
    let mut s = st(); s.check_24ee0 = true; s.base_type = 0x1e; s.base_d3260 = false;
    let (dir, _) = add_to_cell(&mut s);
    assert_eq!(dir, Dir::B4);
    assert!(s.events.contains(&"da620"));
}

#[test]
fn prim_type_e_gets_b8_other_named1() {
    let mut s = st(); s.prim = true; s.base_type = 0xe;
    assert_eq!(add_to_cell(&mut s).0, Dir::B8);
    let mut s = st(); s.prim = true; s.base_type = 0x9;
    assert_eq!(add_to_cell(&mut s).0, Dir::Named(1));
}

#[test]
fn type_d_gets_b8_and_type25_da620_then_default3() {
    let mut s = st(); s.base_type = 0xd;
    assert_eq!(add_to_cell(&mut s).0, Dir::B8);
    let mut s = st(); s.base_type = 0x25;
    let (dir, _) = add_to_cell(&mut s);
    assert_eq!(dir, Dir::Named(3));
    assert!(s.events.contains(&"da620"));
}

#[test]
fn v224_gets_named4() {
    let mut s = st(); s.v224 = true;
    assert_eq!(add_to_cell(&mut s).0, Dir::Named(4));
}

#[test]
fn fade_path_sets_fade_true() {
    let mut s = st(); s.extra_flag_one = Some(true); s.geom_check = true;
    let (_, fade) = add_to_cell(&mut s);
    assert!(fade);
    assert!(s.events.contains(&"da620"));
}

#[test]
fn linked_key_lookup_when_setting() {
    let mut s = st(); s.setting = true; s.linked_key = true; s.cell_lookup = true;
    assert_eq!(add_to_cell(&mut s).0, Dir::Lookup);
}

#[test]
fn player_attach_sequence() {
    let mut s = st(); s.is_v100 = true; s.is_player = true; s.player_fade0 = true;
    add_to_cell(&mut s);
    assert_eq!(s.events, vec!["player_attach0", "player_refresh0", "player_fade0", "player_attach1", "player_refresh1"]);
}

#[test]
fn node_flag40_sets_8000_and_fade_branch() {
    let mut s = st(); s.is_v100 = true; s.node_present = true; s.base_flag40 = true; s.check_61a040 = true;
    add_to_cell(&mut s);
    assert_eq!(s.events, vec!["attach_ref_dir", "node_flag8000", "node_fade", "node_set_fade_params"]);
}
