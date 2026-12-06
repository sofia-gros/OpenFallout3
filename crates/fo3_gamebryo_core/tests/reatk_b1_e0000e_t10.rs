// Tests derived from canon traces BEFORE implementation.
// m10: create_water_body (0x004fa540), reset_sequences_v2 (0x004e9c50)
use fo3_gamebryo_core::reatk_b1_e0000e::m10::*;

fn water_base() -> WaterCtx {
    WaterCtx {
        cell_present: true,
        world_present: true,
        is_box: false,
        cell_x: 2,
        cell_y: 3,
        cell_height: 1500.0,
        radius_const: 0.5,
        extra_present: true,
        extra_bits: 0,
        coll_present: true,
        shape_present: true,
        shape_type: 0x10,
        quat: (0.0, 0.0, 0.0, 1.0),
        ref_pos: (100.0, 200.0, 300.0),
        ref_id: 0x1234,
        log: Vec::new(),
    }
}

const K: f32 = 0.14287673;

#[test]
fn water_no_world_returns() {
    let mut c = water_base();
    c.world_present = false;
    create_water_body(&mut c);
    assert!(c.log.is_empty());
}

#[test]
fn water_box_branch() {
    let mut c = water_base();
    c.is_box = true;
    create_water_body(&mut c);
    // centre: x=(2<<12)+0x800=10240, y=(3<<12)+0x800=14336, z=1500-500=1000; scaled by K
    let t = (10240.0 * K, 14336.0 * K, 1000.0 * K);
    let box_size = (2048.0 * K, 2048.0 * K, 500.0 * K);
    assert_eq!(
        c.log,
        vec![
            Ev10::ReadLow,
            Ev10::ReadHigh,
            Ev10::CreateBoxShape(box_size, 0.5),
            Ev10::CreateFilter,
            Ev10::CreateList,
            Ev10::CreateBody(t, (0.0, 0.0, 0.0, 1.0), 0x5000b, 7),
            Ev10::CreateWrapper,
            Ev10::WrapperAttach,
            Ev10::BodyAttachNode,
            Ev10::BodySetFlag(1),
            Ev10::InsertBody,
        ]
    );
    assert_eq!(c.extra_bits, 2);
}

#[test]
fn water_box_creates_extra_when_missing() {
    let mut c = water_base();
    c.is_box = true;
    c.extra_present = false;
    create_water_body(&mut c);
    assert!(c.log.contains(&Ev10::CreateExtra));
    assert!(c.log.contains(&Ev10::NodeAddExtra));
}

#[test]
fn water_no_collision_error() {
    let mut c = water_base();
    c.coll_present = false;
    create_water_body(&mut c);
    assert_eq!(c.log, vec![Ev10::ErrorNoColl(0x1234)]);
}

#[test]
fn water_no_shape_error() {
    let mut c = water_base();
    c.shape_present = false;
    create_water_body(&mut c);
    assert_eq!(c.log, vec![Ev10::ErrorNoShape(0x1234)]);
}

#[test]
fn water_shape_type1a_silent_return() {
    let mut c = water_base();
    c.shape_type = 0x1a;
    create_water_body(&mut c);
    assert!(c.log.is_empty());
}

#[test]
fn water_shape_branch() {
    let mut c = water_base();
    create_water_body(&mut c);
    let t = (100.0 * K, 200.0 * K, 300.0 * K);
    assert_eq!(
        c.log,
        vec![
            Ev10::CreateFilter,
            Ev10::CreateList,
            Ev10::CreateBody(t, (0.0, 0.0, 0.0, 1.0), 0x5000b, 7),
            Ev10::CreateWrapper,
            Ev10::WrapperAttach,
            Ev10::BodyAttachNode,
            Ev10::InsertBody,
        ]
    );
}

// ---------- reset_sequences_v2 ----------
fn seq2_base() -> Seq2Ctx {
    Seq2Ctx {
        has_3d: true,
        extra_name_matches: false,
        has_controllers: true,
        manager_found: true,
        named_seq_found: false,
        named_seq_state: 0,
        ni_flag: false,
        idle: None,
        special: None,
        first: None,
        manager2_found: true,
        mgr_flags: 0,
        log: Vec::new(),
    }
}

#[test]
fn seq2_reset_by_name() {
    let mut c = seq2_base();
    c.extra_name_matches = true;
    c.has_controllers = false;
    c.manager2_found = false;
    reset_sequences_v2(&mut c);
    assert_eq!(c.log, vec![Ev10::ResetModel, Ev10::PostReset]);
}

#[test]
fn seq2_idle_branch() {
    let mut c = seq2_base();
    c.idle = Some(SeqS { state: 0, last_scaled: 1.5 });
    reset_sequences_v2(&mut c);
    // MgrUpdate0 first, SetActive(true), idle state 0 -> MgrActivate, offset, update; final cast MgrUpdate0
    assert_eq!(
        c.log,
        vec![
            Ev10::MgrUpdate0,
            Ev10::ManagerActive(true),
            Ev10::MgrActivateIdle,
            Ev10::IdleSetOffset,
            Ev10::ObjUpdate(1.5),
            Ev10::MgrUpdate0,
        ]
    );
}

#[test]
fn seq2_first_branch_when_no_idle_special() {
    let mut c = seq2_base();
    c.first = Some(SeqS { state: 3, last_scaled: 2.5 });
    reset_sequences_v2(&mut c);
    // else branch: MgrUpdate0 (initial), SetActive(true), first activate (unconditional), offset, update,
    // MgrUpdate0, SetActive(false), final MgrUpdate0
    assert_eq!(
        c.log,
        vec![
            Ev10::MgrUpdate0,
            Ev10::ManagerActive(true),
            Ev10::MgrActivateFirst,
            Ev10::FirstSetOffset,
            Ev10::ObjUpdate(2.5),
            Ev10::MgrUpdate0,
            Ev10::ManagerActive(false),
            Ev10::MgrUpdate0,
        ]
    );
    assert_eq!(c.mgr_flags & 8, 0);
}

#[test]
fn seq2_special_active_skips_activate() {
    let mut c = seq2_base();
    c.special = Some(SeqS { state: 1, last_scaled: 4.0 });
    reset_sequences_v2(&mut c);
    assert!(!c.log.contains(&Ev10::MgrActivateSpecial));
    assert!(c.log.contains(&Ev10::SpecialSetOffset));
    assert!(c.log.contains(&Ev10::ObjUpdate(4.0)));
}
