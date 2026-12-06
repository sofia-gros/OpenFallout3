// Tests derived from canon traces BEFORE implementation.
// m08: activate_cell (0x004e4670), create_phantom (0x004f7b70)
use fo3_gamebryo_core::reatk_b1_e0000e::m08::*;

fn refnode(special: bool) -> RefNode {
    RefNode {
        base_special: special,
        flags08: 0,
        vf100: false,
        vf224: false,
        vf1d0: false,
        actor_cast: false,
        base_type: 0,
        base_bit30: false,
    }
}

fn cell_base() -> CellCtx {
    CellCtx {
        controller_present: false,
        state5: false,
        mgr_check: false,
        settings_flag: true, // skip per-ref pre events by default
        mode_flag: false,
        nodes: vec![],
        state26: 0,
        count: 0,
        log: Vec::new(),
    }
}

#[test]
fn cell_mgr_path_with_controller() {
    let mut c = cell_base();
    c.mgr_check = true;
    c.controller_present = true;
    activate_cell(&mut c, true);
    assert_eq!(
        c.log,
        vec![Ev8::ResetRefs, Ev8::SetMode(false), Ev8::ControllerUpdate, Ev8::ActivateAll, Ev8::Cleanup]
    );
    assert_eq!(c.state26, 6);
}

#[test]
fn cell_two_pass_special_ordering() {
    let mut c = cell_base();
    // nodes: [special, normal]; traversal: read special (pass0, process: special ok),
    // read normal -> pass becomes 1 -> process normal @1 (ok),
    // re-read special @1 -> skipped (special at pass1),
    // re-read normal -> pass 2 -> process normal @2 (ok).
    c.nodes = vec![Some(refnode(true)), Some(refnode(false))];
    activate_cell(&mut c, false);
    let loads: Vec<usize> = c
        .log
        .iter()
        .filter_map(|e| if let Ev8::LoadRef(i) = e { Some(*i) } else { None })
        .collect();
    assert_eq!(loads, vec![0, 1, 1]);
    assert_eq!(c.count, 3);
    assert!(c.log.contains(&Ev8::LockEnter));
    assert!(c.log.contains(&Ev8::LockExit));
}

#[test]
fn cell_single_normal_processed_twice() {
    let mut c = cell_base();
    c.nodes = vec![Some(refnode(false))];
    activate_cell(&mut c, false);
    // read @pass->1: process; re-read @pass->2: process again
    assert_eq!(c.count, 2);
}

#[test]
fn cell_single_special_processed_once_at_pass2() {
    let mut c = cell_base();
    c.nodes = vec![Some(refnode(true))];
    activate_cell(&mut c, false);
    // @1: special skipped; @2: processed
    assert_eq!(c.count, 1);
}

#[test]
fn cell_disabled_ref_skips_body() {
    let mut c = cell_base();
    let mut r = refnode(false);
    r.flags08 = 0x800; // bit11
    r.vf1d0 = true;
    c.nodes = vec![Some(r)];
    activate_cell(&mut c, false);
    assert_eq!(c.count, 2); // counted before disabled check, twice per traversal quirk
    assert!(!c.log.iter().any(|e| matches!(e, Ev8::LoadRef(_))));
}

#[test]
fn cell_actor_branch_and_attach() {
    let mut c = cell_base();
    let mut r = refnode(false);
    r.vf100 = true;
    r.actor_cast = true;
    r.vf1d0 = true;
    r.base_type = 0x23;
    r.base_bit30 = true; // blocks AttachRef
    c.nodes = vec![Some(r)];
    activate_cell(&mut c, false);
    assert!(c.log.contains(&Ev8::Vf240(0)));
    assert!(c.log.contains(&Ev8::ProcAdd(0)));
    assert!(!c.log.contains(&Ev8::AttachRef(0)));
}

#[test]
fn cell_vf224_branch() {
    let mut c = cell_base();
    let mut r = refnode(false);
    r.vf224 = true;
    c.nodes = vec![Some(r)];
    activate_cell(&mut c, false);
    assert!(c.log.contains(&Ev8::Vf260(0)));
}

#[test]
fn cell_settings_flag_off_emits_pre_events() {
    let mut c = cell_base();
    c.settings_flag = false;
    c.nodes = vec![Some(refnode(false))];
    activate_cell(&mut c, false);
    assert!(c.log.contains(&Ev8::PreEvent(0)));
    assert!(c.log.contains(&Ev8::CheckEvent(0)));
}

// ---------- create_phantom ----------
fn phan_base() -> PhanCtx {
    PhanCtx {
        prim_type: 1,
        bounds: (10.0, 20.0, 30.0),
        cell_present: true,
        world_present: true,
        layer_present: false,
        layer_val: 0,
        rotate_is_identity: false,
        pos: (100.0, 200.0, 300.0),
        phantom_present: false,
        bsx_value: 0,
        log: Vec::new(),
    }
}

const K: f32 = 0.1428767293691635;

#[test]
fn phan_no_world_returns() {
    let mut c = phan_base();
    c.world_present = false;
    create_phantom(&mut c);
    assert!(c.log.is_empty());
}

#[test]
fn phan_aabb_path() {
    let mut c = phan_base();
    c.rotate_is_identity = true;
    create_phantom(&mut c);
    // max = (bounds+pos)*K ; min = (-bounds+pos)*K ; layer default 0x16 | 0x50000
    let expect_max = ((10.0 + 100.0) * K, (20.0 + 200.0) * K, (30.0 + 300.0) * K);
    let expect_min = ((-10.0 + 100.0) * K, (-20.0 + 200.0) * K, (-30.0 + 300.0) * K);
    assert!(c.log.contains(&Ev8::CreateAabb(expect_min, expect_max, 0x16 | 0x50000)));
    assert!(!c.log.iter().any(|e| matches!(e, Ev8::CreateBox(_))));
    assert!(c.phantom_present);
    assert_eq!(c.bsx_value, 2);
}

#[test]
fn phan_box_path() {
    let mut c = phan_base();
    create_phantom(&mut c);
    let half = (10.0 * K, 20.0 * K, 30.0 * K);
    assert_eq!(
        c.log,
        vec![
            Ev8::ApplyScale1,
            Ev8::NodeUpdate,
            Ev8::CreateBox(half),
            Ev8::CreateSimple(0x16 | 0x50000),
            Ev8::PhantomSetTransform,
            Ev8::CreateCollisionObj,
            Ev8::NodeAddExtra,
            Ev8::PhantomAttach,
            Ev8::PhantomSetWorld,
        ]
    );
}

#[test]
fn phan_sphere_path() {
    let mut c = phan_base();
    c.prim_type = 2;
    create_phantom(&mut c);
    assert!(c.log.contains(&Ev8::CreateSphere(10.0 * K)));
}

#[test]
fn phan_layer17_forces_simple() {
    let mut c = phan_base();
    c.rotate_is_identity = true;
    c.layer_present = true;
    c.layer_val = 0x17;
    create_phantom(&mut c);
    assert!(!c.log.iter().any(|e| matches!(e, Ev8::CreateAabb(..))));
    assert!(c.log.contains(&Ev8::CreateSimple(0x17 | 0x50000)));
}
