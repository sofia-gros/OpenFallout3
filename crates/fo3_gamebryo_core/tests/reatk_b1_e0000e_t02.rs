// Tests derived from canon traces BEFORE implementation.
// m02: reset_sequences (0x004eaeb0), ensure_body (0x004e2bd0)
use fo3_gamebryo_core::reatk_b1_e0000e::m02::*;

fn seq_base() -> SeqCtx {
    SeqCtx {
        has_3d: true,
        extra_name_matches: false,
        has_controllers: true,
        manager_found: true,
        named_seq_found: false,
        named_seq_state: 0,
        ni_flag: false,
        has_owner: false,
        owner_attached: false,
        sequences: vec![],
        idle: None,
        special: None,
        manager2_found: true,
        mgr_flags: 0,
        seq_offset: 0.25,
        log: Vec::new(),
    }
}

#[test]
fn seq_no_3d_nothing() {
    let mut c = seq_base();
    c.has_3d = false;
    reset_sequences(&mut c);
    assert!(c.log.is_empty());
}

#[test]
fn seq_name_match_triggers_reset_without_owner() {
    let mut c = seq_base();
    c.extra_name_matches = true;
    c.has_controllers = false;
    c.manager2_found = false;
    reset_sequences(&mut c);
    // reset fires; no owner; second pass: no controllers -> nothing; bReset && 3d -> AudioSync
    assert_eq!(c.log, vec![Ev2::ResetModel, Ev2::PostReset, Ev2::AudioSync]);
}

#[test]
fn seq_reset_with_owner_attached_detaches() {
    let mut c = seq_base();
    c.ni_flag = true;
    c.has_owner = true;
    c.owner_attached = true;
    c.has_controllers = false;
    c.manager2_found = false;
    reset_sequences(&mut c);
    assert_eq!(
        c.log,
        vec![Ev2::ResetModel, Ev2::PostReset, Ev2::OwnerDetach, Ev2::AudioSync]
    );
}

#[test]
fn seq_named_seq_active_triggers_reset() {
    let mut c = seq_base();
    c.named_seq_found = true;
    c.named_seq_state = 2;
    // canon reaches the named-sequence lookup only when controllers exist
    c.manager2_found = false;
    reset_sequences(&mut c);
    assert!(c.log.contains(&Ev2::ResetModel));
}

#[test]
fn seq_playback_pass_order() {
    let mut c = seq_base();
    c.sequences = vec![
        Seq { present: true, state: 1, last_scaled: 1.5 },
        Seq { present: true, state: 0, last_scaled: 2.5 },
        Seq { present: false, state: 1, last_scaled: 0.0 },
    ];
    c.idle = Some(Seq { present: true, state: 0, last_scaled: 3.5 });
    c.special = None;
    reset_sequences(&mut c);
    // only seq0 has state!=0 -> SeqProcess(0); MgrUpdate0; active on; first seq activate+offset+update;
    // MgrUpdate0; active off; idle found -> active on, idle activate (state 0), offset, update;
    // final dynamic-cast manager -> MgrUpdate0. No AudioSync (no reset).
    assert_eq!(
        c.log,
        vec![
            Ev2::SeqProcess(0),
            Ev2::MgrUpdate0,
            Ev2::ManagerActive(true),
            Ev2::SeqActivate(0),
            Ev2::SeqSetOffset(0),
            Ev2::ObjUpdate(1.5),
            Ev2::MgrUpdate0,
            Ev2::ManagerActive(false),
            Ev2::ManagerActive(true),
            Ev2::IdleActivate,
            Ev2::IdleSetOffset,
            Ev2::ObjUpdate(3.5),
            Ev2::MgrUpdate0,
        ]
    );
    assert_eq!(c.mgr_flags & 8, 8); // SetActive(true) last for idle block leaves flag? trace: no SetActive(false) after idle block
}

#[test]
fn seq_special_already_active_skips_activate() {
    let mut c = seq_base();
    c.sequences = vec![];
    c.special = Some(Seq { present: true, state: 1, last_scaled: 4.5 });
    reset_sequences(&mut c);
    // empty seq list: GetSequenceAt(0) on empty -> trace would still call? count=0 loop none; pkFirst = GetSequenceAt(0) unchecked in canon; model: no first when empty.
    assert!(c.log.contains(&Ev2::SpecialSetOffset));
    assert!(!c.log.contains(&Ev2::SpecialActivate));
    assert!(c.log.contains(&Ev2::ObjUpdate(4.5)));
}

// ---------- ensure_body ----------
fn body_base() -> BodyCtx {
    BodyCtx {
        flags: 1,
        handle_body: false,
        secondary_present: true,
        world_present: true,
        sink_present: true,
        c_value: 9.5,
        const_a: 1.25,
        const_b: 2.5,
        global_b1: true,
        global_b2: false,
        body_enabled: false,
        log: Vec::new(),
    }
}

#[test]
fn body_existing_skips_creation() {
    let mut c = body_base();
    c.handle_body = true;
    ensure_body(&mut c);
    assert!(c.log.is_empty());
}

#[test]
fn body_create_full_with_c() {
    let mut c = body_base();
    c.flags = 3; // bit0 + bit1
    c.sink_present = false;
    ensure_body(&mut c);
    assert_eq!(
        c.log,
        vec![
            Ev2::CtxPush(16),
            Ev2::CfgInit(2.5),
            Ev2::CreateBody,
            Ev2::QueryBody,
            Ev2::AttachA,
            Ev2::AttachB,
            Ev2::AttachC(9.5),
            Ev2::GetWorld,
            Ev2::WorldInit,
            Ev2::AttachD,
            Ev2::CreateSingleton,
            Ev2::SinkRegister(true),
            Ev2::ComputeVec,
            Ev2::BodySetVec,
            Ev2::BodySetFlag(true),
            Ev2::StoreHandle,
            Ev2::QueryBody,
            Ev2::Activate,
            Ev2::CtxPop,
        ]
    );
    assert!(c.body_enabled); // !global_b2 = true
    assert!(c.sink_present);
}

#[test]
fn body_create_without_flag2_no_c() {
    let mut c = body_base();
    ensure_body(&mut c);
    assert!(!c.log.iter().any(|e| matches!(e, Ev2::AttachC(_))));
    assert!(c.log.contains(&Ev2::AttachD));
}

#[test]
fn body_secondary_created_when_missing() {
    let mut c = body_base();
    c.handle_body = true;
    c.secondary_present = false;
    ensure_body(&mut c);
    assert_eq!(c.log, vec![Ev2::CtxPush(16), Ev2::CreateSecondary, Ev2::CtxPop]);
}
