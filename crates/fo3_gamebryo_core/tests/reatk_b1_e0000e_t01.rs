// Tests derived from canon traces BEFORE implementation.
// m01: move_ref (0x004ee3e0), say_topic (0x004efec0), load_ref (0x004f19a0)
use fo3_gamebryo_core::reatk_b1_e0000e::m01::*;

fn move_base() -> MoveCtx {
    MoveCtx {
        node_present: true,
        coll_present: true,
        coll_active: true,
        coll_flags: 0x4,
        dest: None,
        world: None,
        old_world: None,
        old_cell: None,
        test_flag0: false,
        is_player: false,
        is_actor: false,
        extra_ptr: false,
        listed: false,
        queue_mode: false,
        controller_present: false,
        proc_level: None,
        proc_ready: true,
        target_state: 0,
        level_result: 0,
        is_player_ref: false,
        player_can: false,
        attach_dest: false,
        attach_target: false,
        attach_old: false,
        pos: (0.0, 0.0, 0.0),
        parent_cell: None,
        lookup_found: false,
        lookup_id: 0,
        log: Vec::new(),
    }
}

#[test]
fn move_no_dest_no_world_only_collision_cycle() {
    let mut c = move_base();
    move_ref(&mut c);
    // active collision disabled at entry, restored at end; nothing else
    assert_eq!(c.log, vec![Ev::DisableCollision, Ev::EnableCollision]);
    assert_eq!(c.coll_flags, 0xc); // Enable(false): &~4 -> 0; Enable(true): |=0xc
}

#[test]
fn move_inactive_collision_no_cycle() {
    let mut c = move_base();
    c.coll_active = false;
    c.coll_flags = 0;
    move_ref(&mut c);
    assert!(c.log.is_empty());
}

#[test]
fn move_exterior_dest_is_nulled() {
    let mut c = move_base();
    c.dest = Some(CellInfo { id: 7, interior: false });
    move_ref(&mut c);
    // dest treated as absent and world absent -> only collision cycle
    assert_eq!(c.log, vec![Ev::DisableCollision, Ev::EnableCollision]);
}

#[test]
fn move_same_cell_queue_mode() {
    let mut c = move_base();
    c.dest = Some(CellInfo { id: 7, interior: true });
    c.old_cell = Some(CellInfo { id: 7, interior: true });
    c.parent_cell = Some(7);
    c.queue_mode = true;
    c.is_actor = true;
    c.controller_present = true;
    c.attach_dest = false;
    move_ref(&mut c);
    // same cell: QueueUpdate; actor+controller -> SyncControllerPos;
    // not attached & actor -> ProcessListsAdd; parent unchanged -> no MarkChanged
    assert_eq!(
        c.log,
        vec![
            Ev::DisableCollision,
            Ev::QueueUpdate,
            Ev::SyncControllerPos,
            Ev::ProcessListsAdd,
            Ev::EnableCollision
        ]
    );
}

#[test]
fn move_different_cell_player_attached_loads() {
    let mut c = move_base();
    c.dest = Some(CellInfo { id: 9, interior: true });
    c.old_cell = Some(CellInfo { id: 7, interior: true });
    c.parent_cell = Some(7);
    c.is_player = true;
    c.is_player_ref = true;
    c.attach_dest = true;
    c.target_state = 6;
    c.is_actor = true;
    c.proc_level = Some(1);
    c.proc_ready = false;
    move_ref(&mut c);
    // moved: no ExtraTransfer (player), AddToCell(9); attached; moved -> QueueNotify;
    // attached + actor + node + state6 + level1 + !ready -> load -> QueueLoad? queue_mode=false -> Load3D
    assert_eq!(
        c.log,
        vec![
            Ev::DisableCollision,
            Ev::AddToCell(9),
            Ev::Notify,
            Ev::Load3D,
            Ev::EnableCollision
        ]
    );
}

#[test]
fn move_world_path_no_target_unload() {
    let mut c = move_base();
    c.world = Some(3);
    c.old_world = Some(3);
    c.old_cell = Some(CellInfo { id: 5, interior: false });
    c.parent_cell = Some(5);
    c.lookup_found = false;
    c.is_player = false;
    move_ref(&mut c);
    // same world: no transfer (extra_ptr false but oldWorld==world -> condition requires !=, so none since !player && !extra is true but first cond oldWorld!=world false) -- wait: (oldWorld != world && !IsPlayer && !extra) false.
    // listed false -> no world move. lookup fails -> RemoveFromCell(5), Unload (not player)
    assert_eq!(
        c.log,
        vec![Ev::DisableCollision, Ev::RemoveFromCell(5), Ev::Unload, Ev::EnableCollision]
    );
}

// ---------- say_topic ----------
fn say_base() -> SayCtx {
    SayCtx {
        is_actor_kind: true,
        has_process: true,
        blocked: false,
        dialog_found: true,
        v214: 1,
        proc_speaking: false,
        proc_dialog_found: true,
        response_text: "hello".into(),
        subtitle_on: false,
        name_text: "Bob".into(),
        model_present: true,
        is_creature: false,
        parent_model_present: false,
        self_id: 42,
        saved_global: 123,
        arg2: 5,
        log: Vec::new(),
    }
}

#[test]
fn say_actor_full_path_no_subtitle() {
    let mut c = say_base();
    c.proc_speaking = true;
    say_topic(&mut c);
    assert_eq!(c.saved_global, 123); // restored
    assert_eq!(
        c.log,
        vec![
            Ev::SetDialogFlag,
            Ev::SetTargetPlayer,
            Ev::ProcSay(5),
            Ev::DlgAdvance,
            Ev::DlgSet(0),
            Ev::DlgSet(1),
            Ev::CheckTopic(0x40000),
            Ev::SayLine("hello".into()),
            Ev::ProcSet0,
            Ev::SetFlagTrue,
            Ev::ManagerUpdate,
        ]
    );
}

#[test]
fn say_actor_subtitle_prefix() {
    let mut c = say_base();
    c.proc_speaking = true;
    c.subtitle_on = true;
    say_topic(&mut c);
    assert!(c.log.contains(&Ev::SayLine("'Bob' :hello".into())));
}

#[test]
fn say_actor_v214_zero_and_speaking_resets_first() {
    let mut c = say_base();
    c.v214 = 0;
    c.proc_speaking = true;
    say_topic(&mut c);
    // !v214 && speaking -> ClearUnk, ProcResetActor before ProcSay
    let pos = c.log.iter().position(|e| *e == Ev::ClearUnk).unwrap();
    let pos2 = c.log.iter().position(|e| *e == Ev::ProcSay(5)).unwrap();
    assert!(pos < pos2);
    assert!(c.log.contains(&Ev::ProcResetActor));
}

#[test]
fn say_blocked_process_skips_body() {
    let mut c = say_base();
    c.blocked = true;
    say_topic(&mut c);
    assert_eq!(c.log, vec![Ev::SetFlagTrue, Ev::ManagerUpdate]);
}

#[test]
fn say_non_actor_with_model_plays_sound() {
    let mut c = say_base();
    c.is_actor_kind = false;
    c.is_creature = true;
    c.model_present = true;
    say_topic(&mut c);
    assert_eq!(
        c.log,
        vec![Ev::PrepareTopic, Ev::RegisterDialog, Ev::PlayTopicSound, Ev::ReleaseHandle(42), Ev::SetFlagTrue, Ev::ManagerUpdate]
    );
}

#[test]
fn say_non_actor_no_model_no_creature() {
    let mut c = say_base();
    c.is_actor_kind = false;
    c.is_creature = false;
    say_topic(&mut c);
    assert_eq!(c.log, vec![Ev::SetFlagTrue, Ev::ManagerUpdate]);
}

// ---------- load_ref ----------
fn load_base() -> LoadCtx {
    LoadCtx {
        is_actor: false,
        form_flags: 0,
        buffer_active: false,
        block_header: 0x424c4f4b,
        record: None,
        version: 0x43,
        pos_start: 100,
        pos_end: 100,
        length: 0,
        base_type: 0,
        actor_state: false,
        count_a: 0,
        count_b: 0,
        scale_read: 1.0,
        extra_has8: false,
        has_light: false,
        light: (0, 0, 0.0),
        light_default: 2.5,
        scale: 1.0,
        log: Vec::new(),
    }
}

#[test]
fn load_minimal_flags() {
    let mut c = load_base();
    load_ref(&mut c, 0, 0);
    // only BaseLoad + ExtraLoad1(0)
    assert_eq!(c.log, vec![Ev::BaseLoad(0, 0), Ev::ExtraLoad1(0)]);
}

#[test]
fn load_flag200000_non_actor() {
    let mut c = load_base();
    load_ref(&mut c, 0x200000, 0);
    assert!(c.log.contains(&Ev::SetTrue));
    let mut c2 = load_base();
    c2.is_actor = true;
    load_ref(&mut c2, 0x200000, 0);
    assert!(!c2.log.contains(&Ev::SetTrue));
    // actor always gets ExtraLoad2
    assert!(c2.log.contains(&Ev::ExtraLoad2(0x200000, 0)));
}

#[test]
fn load_old_version_extraflags() {
    let mut c = load_base();
    c.version = 0x40;
    load_ref(&mut c, 0x10, 0);
    // version<0x43: extraFlags=0x10; flags&extraFlags !=0 -> ExtraLoad2; but scale block requires version>=0x43 so no ApplyScale
    assert!(c.log.contains(&Ev::ExtraLoad2(0x10, 0)));
    assert!(!c.log.iter().any(|e| matches!(e, Ev::ApplyScale(_))));
}

#[test]
fn load_scale_new_version() {
    let mut c = load_base();
    c.scale_read = 3.5;
    load_ref(&mut c, 0x10, 0);
    assert!(c.log.contains(&Ev::ApplyScale(3.5)));
    assert_eq!(c.scale, 3.5);
}

#[test]
fn load_counts_and_light() {
    let mut c = load_base();
    c.count_a = 2;
    c.count_b = 3;
    c.has_light = true;
    c.light = (9, 8, 7.0);
    load_ref(&mut c, 0x10000000 | 4, 0);
    assert!(c.log.contains(&Ev::LoadRefsA(2)));
    assert!(c.log.contains(&Ev::LoadRefsB(3)));
    assert_eq!(c.light, (0, 0, 2.5));
}

#[test]
fn load_flag400000_extra_paths() {
    let mut c = load_base();
    c.extra_has8 = true;
    load_ref(&mut c, 0x400000, 0);
    assert!(c.log.contains(&Ev::ExtraRemove8));
    let mut c2 = load_base();
    load_ref(&mut c2, 0x400000, 0);
    assert!(c2.log.contains(&Ev::ExtraAdd8));
}

#[test]
fn load_buffer_overrun_with_record() {
    let mut c = load_base();
    c.buffer_active = true;
    c.record = Some(RecordInfo { id: 0x1234, version: 7, flags_word: 0xaa });
    c.pos_start = 100;
    c.length = 10;
    c.pos_end = 115;
    load_ref(&mut c, 0, 0);
    assert!(c.log.contains(&Ev::OverrunRec(5)));
}

#[test]
fn load_buffer_bad_header_no_record() {
    let mut c = load_base();
    c.buffer_active = true;
    c.block_header = 0x11111111;
    load_ref(&mut c, 0, 0);
    assert!(c.log.contains(&Ev::HeaderBadNoRec));
}
