// Tests derived from canon traces BEFORE implementation.
// m07: load_chunks (0x004f4350), copy_from (0x004f6b40)
use fo3_gamebryo_core::reatk_b1_e0000e::m07::*;

fn chunk(id: u32) -> Chunk {
    Chunk { id, advance_ok: true, scale_val: 0, base_id: 0, bound_present: false, pos: (0.0, 0.0, 0.0), rot: (0.0, 0.0, 0.0) }
}

fn load_base() -> LoadChunksCtx {
    LoadChunksCtx {
        deleted: false,
        cell_present: false,
        sl_present: true,
        tls_flag2: true,
        base_present: false,
        chunks: vec![],
        special: false,
        sl_check: false,
        handler_has_old: false,
        patrol_present: false,
        script_present: false,
        script_info8: 0,
        script_text: false,
        script_compiled: false,
        scale: 0,
        position: (0.0, 0.0, 0.0),
        rotation: (0.0, 0.0, 0.0),
        log: Vec::new(),
    }
}

#[test]
fn load_deleted_path() {
    let mut c = load_base();
    c.deleted = true;
    c.cell_present = true;
    c.base_present = true;
    let r = load_chunks(&mut c);
    assert!(r);
    assert_eq!(
        c.log,
        vec![Ev7::ClearA, Ev7::LoadHeader, Ev7::ClearA, Ev7::ExtraSetTrue, Ev7::ExtraSetCell]
    );
}

#[test]
fn load_deleted_self_event_when_no_sl() {
    let mut c = load_base();
    c.deleted = true;
    c.sl_present = false;
    let r = load_chunks(&mut c);
    assert!(!r);
    assert!(c.log.contains(&Ev7::SelfEvent));
}

#[test]
fn load_simple_chunks() {
    let mut c = load_base();
    c.chunks = vec![chunk(0x44494445), chunk(0x444e424f), chunk(0x4d414e4f), chunk(0x4c435358)];
    c.chunks[3].scale_val = 77;
    let r = load_chunks(&mut c);
    assert!(!r); // base never set
    assert_eq!(
        c.log,
        vec![
            Ev7::ClearA,
            Ev7::LoadHeader,
            Ev7::ClearA,
            Ev7::SetEditor,
            Ev7::LoadBounds,
            Ev7::Mark(8),
            Ev7::ReadScale(77),
        ]
    );
    assert_eq!(c.scale, 77);
}

#[test]
fn load_x_chunk_extra() {
    let mut c = load_base();
    c.chunks = vec![chunk(0x41505058)]; // XPPA
    load_chunks(&mut c);
    assert!(c.log.contains(&Ev7::ExtraLoad));
}

#[test]
fn load_name_chunk_sets_base() {
    let mut c = load_base();
    let mut ch = chunk(0x454d414e);
    ch.base_id = 0x1234;
    ch.bound_present = true;
    c.chunks = vec![ch];
    let r = load_chunks(&mut c);
    assert!(r);
    assert!(c.base_present);
    assert_eq!(
        c.log,
        vec![Ev7::ClearA, Ev7::LoadHeader, Ev7::ClearA, Ev7::RemapId(0x1234)]
    );
}

#[test]
fn load_name_chunk_missing_form_fails() {
    let mut c = load_base();
    let mut ch = chunk(0x454d414e);
    ch.base_id = 5;
    ch.bound_present = false;
    c.chunks = vec![ch, chunk(0x41544144)];
    let r = load_chunks(&mut c);
    assert!(!r);
    assert!(c.log.contains(&Ev7::ErrorBase));
    // failed -> DATA chunk does not apply transform
    assert!(!c.log.contains(&Ev7::Reset3D));
}

#[test]
fn load_name_chunk_no_replace_when_registered() {
    let mut c = load_base();
    c.base_present = true;
    c.sl_check = true;
    c.handler_has_old = true;
    let mut ch = chunk(0x454d414e);
    ch.base_id = 5;
    ch.bound_present = true;
    c.chunks = vec![ch];
    load_chunks(&mut c);
    // replace=false: base stays (still present), no error
    assert!(c.base_present);
    assert!(!c.log.contains(&Ev7::ErrorBase));
}

#[test]
fn load_data_chunk_transform() {
    let mut c = load_base();
    let mut ch = chunk(0x41544144);
    ch.pos = (1.0, 2.0, 3.0);
    ch.rot = (4.0, 5.0, 6.0);
    c.chunks = vec![ch];
    c.special = true;
    load_chunks(&mut c);
    assert!(c.log.contains(&Ev7::Reset3D));
    assert!(c.log.contains(&Ev7::TransformFix));
    assert_eq!(c.position, (1.0, 2.0, 3.0));
    assert_eq!(c.rotation, (4.0, 5.0, 6.0));
}

#[test]
fn load_unknown_chunk_error_and_data_fallthrough() {
    let mut c = load_base();
    let mut ch = chunk(0xdeadbeef);
    ch.pos = (7.0, 8.0, 9.0);
    c.chunks = vec![ch];
    load_chunks(&mut c);
    assert!(c.log.contains(&Ev7::ErrorUnknown));
    // default falls into DATA handling (chunkID reassigned to DATA in canon)
    assert!(c.log.contains(&Ev7::Reset3D));
    assert_eq!(c.position, (7.0, 8.0, 9.0));
}

#[test]
fn load_advance_fail_breaks() {
    let mut c = load_base();
    let mut ch = chunk(0x444e424f);
    ch.advance_ok = false;
    c.chunks = vec![ch, chunk(0x444e424f)];
    load_chunks(&mut c);
    assert_eq!(c.log.iter().filter(|e| **e == Ev7::LoadBounds).count(), 1);
}

#[test]
fn load_patrol_warning() {
    let mut c = load_base();
    c.patrol_present = true;
    c.script_present = true;
    c.script_info8 = 0;
    c.script_text = true;
    c.script_compiled = false;
    load_chunks(&mut c);
    assert!(c.log.contains(&Ev7::WarnPatrol));
}

// ---------- copy_from ----------
fn copy_base() -> CopyCtx {
    CopyCtx {
        src_is_ref: true,
        self_flag14: true,
        src_flag14: false,
        extra_parent: false,
        src_listed: false,
        base_present: false,
        base_id: 1,
        src_base_id: 1,
        base_type: 0,
        src_base_type: 0,
        self_scale: 1.0,
        src_scale: 1.0,
        self_v100: false,
        same_ac80: true,
        same_d890: true,
        val73_self: 0.0,
        val73_src: 0.0,
        has_3d: false,
        src_has_3d: false,
        src_cell: false,
        self_cell: false,
        link_present: false,
        other_link_present: false,
        link_target_eq: true,
        child_present: false,
        caa0_items: 0,
        cd20_self: vec![],
        cd60_self: vec![],
        cd20_src: vec![],
        cd60_src: vec![],
        e_present: false,
        e_val: 0,
        mgr_present: false,
        proc_c0_present: false,
        proc_c0_68: 0,
        list_vals: vec![],
        anim83: 0,
        v14c_val: 0,
        attach_check: false,
        scale_val: 1.0,
        src_parent_present: false,
        extra_type8: false,
        owner_present: false,
        owner_listed: false,
        self_a9f0: false,
        owner_a9f0: false,
        self_abc0: false,
        owner_abc0: false,
        log: Vec::new(),
    }
}

#[test]
fn copy_not_ref_returns() {
    let mut c = copy_base();
    c.src_is_ref = false;
    copy_from(&mut c);
    assert!(c.log.is_empty());
}

#[test]
fn copy_minimal_unchanged() {
    let mut c = copy_base();
    copy_from(&mut c);
    // no changes; src has no 3d -> NotifyChange(0,1) at the end block
    assert_eq!(
        c.log,
        vec![Ev7::SetListed(false), Ev7::CopyBase, Ev7::CopyExtra, Ev7::ApplyScale(1.0), Ev7::NotifyChange(0, 1)]
    );
}

#[test]
fn copy_base_differs_marks_changed() {
    let mut c = copy_base();
    c.base_present = true;
    c.base_id = 1;
    c.src_base_id = 2;
    copy_from(&mut c);
    // changed -> NotifyChange(0,1) from changed AND from no-3d tail: two occurrences
    assert_eq!(c.log.iter().filter(|e| **e == Ev7::NotifyChange(0, 1)).count(), 2);
    assert_eq!(c.base_id, 2);
}

#[test]
fn copy_scale_differs_marks_changed() {
    let mut c = copy_base();
    c.self_scale = 1.0;
    c.src_scale = 2.0;
    c.self_v100 = false;
    copy_from(&mut c);
    assert_eq!(c.log.iter().filter(|e| **e == Ev7::NotifyChange(0, 1)).count(), 2);
}

#[test]
fn copy_src_cell_adds() {
    let mut c = copy_base();
    c.src_cell = true;
    copy_from(&mut c);
    assert!(c.log.contains(&Ev7::SrcCellAdd));
    assert!(c.log.contains(&Ev7::MgrEvent5)); // no self 3d
}

#[test]
fn copy_self_cell_removes_when_src_none() {
    let mut c = copy_base();
    c.self_cell = true;
    copy_from(&mut c);
    assert!(c.log.contains(&Ev7::SelfCellRemove));
}

#[test]
fn copy_src_flag14_cd20_src_flags() {
    let mut c = copy_base();
    c.src_flag14 = true;
    c.cd20_src = vec![3, 0];
    copy_from(&mut c);
    assert!(c.log.contains(&Ev7::ItemSetA1(0)));
    assert!(c.log.contains(&Ev7::ItemSetB1(0)));
    assert!(!c.log.contains(&Ev7::ItemSetA1(1)));
    assert!(c.log.contains(&Ev7::SelfEventFb30));
}

#[test]
fn copy_owner_link_set() {
    let mut c = copy_base();
    c.self_flag14 = false;
    c.link_present = true;
    c.owner_present = true;
    c.owner_listed = false;
    copy_from(&mut c);
    assert!(c.log.contains(&Ev7::OwnerSetListed));
    assert!(c.log.contains(&Ev7::LinkSetSelf));
}

#[test]
fn copy_apply_scale_updates() {
    let mut c = copy_base();
    c.src_scale = 2.5;
    c.self_v100 = true; // bypass scale-diff change via v100? (scale==src || v100) true; values equal -> unchanged
    copy_from(&mut c);
    assert_eq!(c.self_scale, 2.5);
}
