// Tests derived from canon traces BEFORE implementation.
// m04: attach_node (0x004fafd0), destroy_ref (0x004f6570)
use fo3_gamebryo_core::reatk_b1_e0000e::m04::*;

fn att_base() -> AttCtx {
    AttCtx {
        cell_present: true,
        cell_state: 6,
        node_present: true,
        flag5c_present: true,
        flag5c_done: false,
        flag5c_word: 0,
        base_type: 0x23,
        base_bit30: false,
        base_is_special: false,
        base_is_98: false,
        base_is_9c: false,
        list_count: 0,
        unk40: true,
        lookup_found: false,
        root_present: true,
        scene_present: true,
        extra_present: true,
        inner_present: true,
        inner_id: 1,
        scene_id: 2,
        bound_val: (0.0, 0.0, 0.0, 0.0),
        const_bound: (0.0, 0.0, 0.0, 0.0),
        global_bit1: false,
        self_bit21: false,
        pred: false,
        owner_d8: 7,
        ref_flags: 0x100,
        rtti_match: false,
        log: Vec::new(),
    }
}

#[test]
fn att_cell_state_blocks() {
    let mut c = att_base();
    c.cell_state = 3;
    attach_node(&mut c);
    assert!(c.log.is_empty());
    assert_eq!(c.flag5c_word, 0); // early return: final |= 1 not reached? trace: return before it
}

#[test]
fn att_no_node_still_sets_done() {
    let mut c = att_base();
    c.node_present = false;
    attach_node(&mut c);
    assert!(c.log.is_empty());
    assert_eq!(c.flag5c_word, 1);
}

#[test]
fn att_type23_not_bit30_dispatch_a() {
    let mut c = att_base();
    c.unk40 = true; // root = node path skipped lookup
    c.inner_id = 2; // inner == scene -> no attach block
    attach_node(&mut c);
    assert_eq!(
        c.log,
        vec![Ev4::TesFlag(true), Ev4::DispatchA, Ev4::TesFlag(false)]
    );
    assert_eq!(c.flag5c_word, 1);
}

#[test]
fn att_done_skips_dispatch() {
    let mut c = att_base();
    c.flag5c_done = true;
    c.flag5c_word = 1;
    c.inner_id = 2;
    attach_node(&mut c);
    assert!(!c.log.contains(&Ev4::DispatchA));
}

#[test]
fn att_attach_and_type20_refresh() {
    let mut c = att_base();
    c.base_type = 0x20;
    c.flag5c_done = true;
    c.flag5c_word = 1;
    attach_node(&mut c);
    // scene != inner id -> AttachRoot; type 0x20 -> RefreshNode
    assert_eq!(
        c.log,
        vec![Ev4::TesFlag(true), Ev4::AttachRoot, Ev4::RefreshNode, Ev4::TesFlag(false)]
    );
}

#[test]
fn att_default_type_pred_clears_flag() {
    let mut c = att_base();
    c.base_type = 0x30;
    c.flag5c_done = true;
    c.flag5c_word = 1;
    c.pred = true;
    c.owner_d8 = 7; // blocks PushDown
    attach_node(&mut c);
    assert!(c.log.contains(&Ev4::AttachRoot));
    assert!(!c.log.contains(&Ev4::RefreshNode));
    assert_eq!(c.ref_flags & 0x100, 0); // type != 0x1c -> cleared
}

#[test]
fn att_push_down_when_owner_ok() {
    let mut c = att_base();
    c.base_type = 0x1c;
    c.flag5c_done = true;
    c.flag5c_word = 1;
    c.pred = true;
    c.owner_d8 = 3;
    attach_node(&mut c);
    assert!(c.log.contains(&Ev4::PushDown));
    assert_eq!(c.ref_flags & 0x100, 0x100); // type 0x1c -> not cleared
}

#[test]
fn att_root_absent_rtti_attach() {
    let mut c = att_base();
    c.root_present = false;
    c.rtti_match = true;
    c.flag5c_done = true;
    c.flag5c_word = 1;
    attach_node(&mut c);
    assert_eq!(
        c.log,
        vec![Ev4::TesFlag(true), Ev4::AttachNode, Ev4::TesFlag(false)]
    );
}

#[test]
fn att_bound_close_refreshes_via_mask() {
    let mut c = att_base();
    c.base_is_98 = true;
    c.base_type = 0x30;
    c.flag5c_done = true;
    c.flag5c_word = 1;
    c.global_bit1 = true;
    c.pred = true; // pred true would block refresh in the !pred check, but mask goto fires first
    c.bound_val = (0.0005, 0.0, 0.0, 5.0);
    c.const_bound = (0.0, 0.0, 0.0, 0.0);
    attach_node(&mut c);
    // mask: x<=.001 ->8, y->4, z->2, w->0 => 0xe & 0xe == 0xe -> RefreshNode
    assert!(c.log.contains(&Ev4::RefreshNode));
}

// ---------- destroy_ref ----------
fn dst_base() -> DstCtx {
    DstCtx {
        base_present: false,
        base_flag6: false,
        world_present: false,
        parent_world_present: false,
        loaded_present: false,
        parent_cell_present: false,
        water_present: false,
        temporary: true,
        loading: true,
        parent_extra: false,
        enable_children: 0,
        walk_present: false,
        linked_nodes: 0,
        obj_present: false,
        holder_entries: 0,
        flag40000: false,
        form_type: 0,
        projectile: false,
        flag400000: false,
        base_type27: false,
        flag1000000: false,
        child_present: false,
        iter_nodes: 0,
        temp_a: 0,
        temp_b: 0,
        handler_has: false,
        sl_flag1: false,
        listed: false,
        persist_cell_present: false,
        base_b0: false,
        base_type: 0,
        is_global_ref: false,
        current_is_self: false,
        player_present: false,
        ref598_is_self: false,
        g_flag: true,
        log: Vec::new(),
    }
}

#[test]
fn dst_minimal_temporary_loading() {
    let mut c = dst_base();
    destroy_ref(&mut c);
    // pre events, SetDeleted block (loading -> no save notify; BaseSetDeleted still runs), CleanupD, CleanupE; flag restored
    assert_eq!(
        c.log,
        vec![Ev4::MapErase, Ev4::CleanupPre, Ev4::BaseSetDeleted, Ev4::CleanupD, Ev4::CleanupE]
    );
    assert!(c.g_flag); // restored to saved=true
}

#[test]
fn dst_world_remove_when_flag6() {
    let mut c = dst_base();
    c.base_present = true;
    c.base_flag6 = true;
    c.world_present = true;
    c.parent_world_present = true;
    destroy_ref(&mut c);
    assert!(c.log.contains(&Ev4::WorldRemove));
}

#[test]
fn dst_water_remove() {
    let mut c = dst_base();
    c.loaded_present = true;
    c.parent_cell_present = true;
    c.water_present = true;
    destroy_ref(&mut c);
    assert!(c.log.contains(&Ev4::WaterRemove));
}

#[test]
fn dst_full_non_temporary() {
    let mut c = dst_base();
    c.temporary = false;
    c.loading = false;
    c.parent_extra = true;
    c.enable_children = 2;
    c.walk_present = true;
    c.linked_nodes = 1;
    c.obj_present = true;
    c.holder_entries = 1;
    c.flag40000 = true;
    c.form_type = 0x30;
    destroy_ref(&mut c);
    assert_eq!(
        c.log,
        vec![
            Ev4::MapErase,
            Ev4::CleanupPre,
            Ev4::CleanupA,
            Ev4::CleanupB,
            Ev4::SaveRemove,
            Ev4::ParentUnlink,
            Ev4::ChildClearParent,
            Ev4::ChildClearParent,
            Ev4::WalkUnlink,
            Ev4::LinkClear,
            Ev4::ObjUnlink,
            Ev4::HolderClearA,
            Ev4::HolderClearB,
            Ev4::CleanupC,
            Ev4::MapRemoveA,
            Ev4::MapRemoveB,
            Ev4::ProcRemove1,
            Ev4::PlayerRemove,
            Ev4::ProcRemove2,
            Ev4::ProcRemove3,
            Ev4::ProcRemove4,
            Ev4::ProcRemove5,
            Ev4::BaseSetDeleted,
            Ev4::CleanupD,
            Ev4::CleanupE,
        ]
    );
}

#[test]
fn dst_flag40000_exempt_types() {
    let mut c = dst_base();
    c.temporary = false;
    c.loading = false;
    c.flag40000 = true;
    c.form_type = 0x3b;
    c.projectile = true;
    destroy_ref(&mut c);
    assert!(!c.log.contains(&Ev4::ProcRemove1));
    assert!(!c.log.contains(&Ev4::ProcRemove5)); // projectile -> skipped
}

#[test]
fn dst_set_deleted_save_notify() {
    let mut c = dst_base();
    c.temporary = false;
    c.loading = false;
    c.handler_has = true;
    c.sl_flag1 = false;
    destroy_ref(&mut c);
    let p1 = c.log.iter().position(|e| *e == Ev4::SaveNotify).unwrap();
    let p2 = c.log.iter().position(|e| *e == Ev4::BaseSetDeleted).unwrap();
    assert!(p1 < p2);
}

#[test]
fn dst_tail_events() {
    let mut c = dst_base();
    c.child_present = true;
    c.iter_nodes = 1;
    c.temp_a = 1;
    c.temp_b = 1;
    c.parent_cell_present = true;
    c.is_global_ref = true;
    c.ref598_is_self = true;
    destroy_ref(&mut c);
    assert!(c.log.contains(&Ev4::ChildUnlink));
    assert!(c.log.contains(&Ev4::LinkedClear));
    assert!(c.log.contains(&Ev4::TempClearA));
    assert!(c.log.contains(&Ev4::TempClearB));
    assert!(c.log.contains(&Ev4::CellRemove));
    assert!(c.log.contains(&Ev4::ClearGlobalRef));
    assert!(c.log.contains(&Ev4::ClearRef598));
}
