// Tests derived from canon traces BEFORE implementation.
// m09: on_physics_move (0x004f31a0), add_item (0x004ee8a0)
use fo3_gamebryo_core::reatk_b1_e0000e::m09::*;

fn move_base() -> Move2Ctx {
    Move2Ctx {
        ref_present: true,
        cell_present: true,
        cell_interior: false,
        src_pos: (0.0, 0.0, 100.0),
        ref_pos: (0.0, 0.0, 100.0),
        finite_ok: (true, true, true),
        nan_extra: (false, false, false),
        node3_present: false,
        bound_center: (0.0, 0.0, 0.0),
        bound_radius: 0.0,
        world_present: false,
        world_height_x: 0.0,
        center_out: (1.0, 2.0, 3.0),
        node_present: true,
        body_present: false,
        body_val: 0.0,
        param_flags: 0,
        toggle_bit: false,
        base_type: 0,
        flag7: false,
        threshold_z: 0.0,
        light_present: false,
        tes_unk34: true,
        is_actor: false,
        current_kind: 0,
        dyn_present: false,
        queue_mode: false,
        src_euler: (0.0, 0.0, 0.0),
        log: Vec::new(),
    }
}

#[test]
fn mv_no_ref_nothing() {
    let mut c = move_base();
    c.ref_present = false;
    on_physics_move(&mut c, 3);
    assert!(c.log.is_empty());
}

#[test]
fn mv_flags0_only_attach_and_remove() {
    let mut c = move_base();
    on_physics_move(&mut c, 0);
    assert_eq!(c.log, vec![Ev9::AttachNode, Ev9::RemoveSceneObject]);
}

#[test]
fn mv_nan_triggers_j_without_p() {
    let mut c = move_base();
    c.finite_ok = (false, true, true);
    c.node_present = true;
    on_physics_move(&mut c, 1);
    // j=true, p=false: no SetPosition; node translate/rotate; NodeFlag; NodeUpdate;
    // then move-to-source block: SetPosEeae0, Notify4; tes_unk34 -> skip cell block; RemoveSceneObject
    assert_eq!(
        c.log,
        vec![
            Ev9::AttachNode,
            Ev9::NodeSetTranslate((0.0, 0.0, 100.0)),
            Ev9::NodeSetRotate,
            Ev9::NodeFlag,
            Ev9::NodeUpdate,
            Ev9::SetPosEeae0((0.0, 0.0, 100.0)),
            Ev9::Notify4,
            Ev9::RemoveSceneObject,
        ]
    );
    assert_eq!(c.ref_pos, (0.0, 0.0, 100.0));
    assert!(!c.toggle_bit); // restored: Set(false)->bit=1, Set(old=true)->bit=0
}

#[test]
fn mv_interior_bound_triggers_p() {
    let mut c = move_base();
    c.cell_interior = true;
    c.node3_present = true;
    c.bound_center = (0.0, 0.0, 500.0);
    c.bound_radius = 10.0;
    c.src_pos = (0.0, 0.0, 100.0);
    c.ref_pos = (0.0, 0.0, 100.0);
    on_physics_move(&mut c, 1);
    // center.z - src.z = 400 > 10 -> j; center.z - ref.z = 400 > 10 -> p
    assert!(c.log.contains(&Ev9::SetPosition((1.0, 2.0, 3.0))));
    assert_eq!(c.ref_pos, (0.0, 0.0, 100.0)); // after SetPosition, ee ae0 moves to src_pos
}

#[test]
fn mv_body_slow_disables_with_warning() {
    let mut c = move_base();
    c.finite_ok = (false, true, true);
    c.body_present = true;
    c.body_val = 10.0; // *0.25 = 2.5 <= 5 -> disable path
    on_physics_move(&mut c, 1);
    assert!(c.log.contains(&Ev9::Signal(6)));
    assert!(c.log.contains(&Ev9::WarnDisable));
    assert_eq!(c.param_flags & 4, 0);
}

#[test]
fn mv_body_fast_sets_value() {
    let mut c = move_base();
    c.finite_ok = (false, true, true);
    c.body_present = true;
    c.body_val = 30.0; // *0.25 = 7.5 > 5
    on_physics_move(&mut c, 1);
    assert!(c.log.contains(&Ev9::BodySet(7.5)));
}

#[test]
fn mv_cell_change_other_moves() {
    let mut c = move_base();
    c.tes_unk34 = false;
    c.current_kind = 2;
    on_physics_move(&mut c, 1);
    assert!(c.log.contains(&Ev9::MoveCell));
}

#[test]
fn mv_cell_change_none_restores() {
    let mut c = move_base();
    c.tes_unk34 = false;
    c.current_kind = 1;
    c.src_pos = (5.0, 6.0, 7.0);
    on_physics_move(&mut c, 1);
    // restore: SetPosEeae0(oldPosition = ref_pos before move = (0,0,100)), SrcSetTranslate, Signal
    assert!(c.log.contains(&Ev9::SetPosEeae0((0.0, 0.0, 100.0))));
    assert!(c.log.contains(&Ev9::SrcSetTranslate((0.0, 0.0, 100.0))));
    assert!(c.log.contains(&Ev9::Signal(6)));
}

#[test]
fn mv_flags2_rotation() {
    let mut c = move_base();
    c.src_euler = (0.1, 0.2, 0.3);
    on_physics_move(&mut c, 2);
    assert_eq!(
        c.log,
        vec![Ev9::AttachNode, Ev9::SetRotation((0.1, 0.2, 0.3)), Ev9::RemoveSceneObject]
    );
}

#[test]
fn mv_underwater_type1e() {
    let mut c = move_base();
    c.base_type = 0x1e;
    c.src_pos = (0.0, 0.0, 5.0);
    c.threshold_z = 10.0;
    c.light_present = true;
    on_physics_move(&mut c, 1);
    assert!(c.log.contains(&Ev9::SetFlag220));
    assert!(c.log.contains(&Ev9::NodeEvent270));
    assert!(c.log.contains(&Ev9::LightEvent));
}

// ---------- add_item ----------
fn add_base() -> AddCtx {
    AddCtx {
        arg_present: true,
        base_type: Some(0x1b),
        is_actor: false,
        cell_present: false,
        be0_first: false,
        be0_second: false,
        inv_result: 0,
        check: false,
        arg_type: 0,
        part_is55: false,
        pred8650: false,
        process_present: false,
        dead: false,
        is_player_ref: false,
        global_b30: false,
        flag_f8: false,
        entry_present: false,
        global_9160: false,
        flag181: false,
        log: Vec::new(),
    }
}

#[test]
fn add_no_arg_zero() {
    let mut c = add_base();
    c.arg_present = false;
    assert_eq!(add_item(&mut c, 1), 0);
    assert!(c.log.is_empty());
}

#[test]
fn add_no_container_zero() {
    let mut c = add_base();
    c.base_type = Some(0x30);
    assert_eq!(add_item(&mut c, 1), 0);
    assert!(c.log.is_empty());
}

#[test]
fn add_basic_returns_inv_result() {
    let mut c = add_base();
    c.inv_result = 7;
    assert_eq!(add_item(&mut c, 3), 7);
    assert_eq!(c.log, vec![Ev9::CheckEvent(4), Ev9::InvAdd(3)]);
}

#[test]
fn add_cell_detach_when_flag_clears() {
    let mut c = add_base();
    c.cell_present = true;
    c.be0_first = true;
    c.be0_second = false;
    add_item(&mut c, 1);
    assert!(c.log.contains(&Ev9::CellDetach));
}

#[test]
fn add_actor_weapon_player_event() {
    let mut c = add_base();
    c.is_actor = true;
    c.check = true;
    c.arg_type = 40;
    c.part_is55 = true;
    c.pred8650 = false;
    add_item(&mut c, 1);
    assert!(c.log.contains(&Ev9::PlayerEvent));
}

#[test]
fn add_actor_process_update_and_equip() {
    let mut c = add_base();
    c.is_actor = true;
    c.process_present = true;
    c.arg_type = 40;
    c.entry_present = true;
    c.global_9160 = true;
    c.flag181 = true;
    add_item(&mut c, 1);
    assert_eq!(
        c.log,
        vec![Ev9::CheckEvent(4), Ev9::InvAdd(1), Ev9::ProcUpdate, Ev9::EquipA]
    );
}

#[test]
fn add_actor_equip_b_when_not_9160() {
    let mut c = add_base();
    c.is_actor = true;
    c.process_present = true;
    c.arg_type = 40;
    c.entry_present = true;
    add_item(&mut c, 1);
    assert!(c.log.contains(&Ev9::EquipB));
}
