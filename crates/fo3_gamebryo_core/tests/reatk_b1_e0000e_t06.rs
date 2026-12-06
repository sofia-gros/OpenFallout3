// Tests derived from canon traces BEFORE implementation.
// m06: detach_from_parent (0x004f89a0), disable_ref (0x004f9500)
use fo3_gamebryo_core::reatk_b1_e0000e::m06::*;

fn det_base() -> DetCtx {
    DetCtx {
        pred74: true,
        base_present: true,
        base_type: 0,
        base_is_58: false,
        base_is_54: false,
        base_is_50: false,
        self_g: false,
        items: vec![],
        item0_present: false,
        item1_present: false,
        nodes_e: vec![],
        a1_present: false,
        a1_data: false,
        global_v_present: false,
        r_c0_present: false,
        r_c0_68: 0,
        parent_present: false,
        stage_present: false,
        ec_present: false,
        h_present: false,
        val_present: false,
        s_present: false,
        other_present: false,
        q_present: false,
        k_present: false,
        k_fc: 9,
        k_100: 9,
        d_items: vec![],
        log: Vec::new(),
    }
}

#[test]
fn det_pred74_false_returns() {
    let mut c = det_base();
    c.pred74 = false;
    detach_from_parent(&mut c);
    assert!(c.log.is_empty());
}

#[test]
fn det_minimal() {
    let mut c = det_base();
    detach_from_parent(&mut c);
    assert_eq!(c.log, vec![Ev6::MapErase, Ev6::SelfEvent0]);
}

#[test]
fn det_type23_global_notify() {
    let mut c = det_base();
    c.base_type = 0x23;
    detach_from_parent(&mut c);
    assert_eq!(c.log[0], Ev6::GlobalNotify);
}

#[test]
fn det_list_remove_when_both_g() {
    let mut c = det_base();
    c.self_g = true;
    c.items = vec![Some(true), Some(false), None, Some(true)];
    detach_from_parent(&mut c);
    // item0: both g -> remove; item1: item g false -> none; item2: null -> break (item3 never reached)
    assert_eq!(
        c.log,
        vec![Ev6::MapErase, Ev6::SelfEvent0, Ev6::RemoveFromItemList(0)]
    );
}

#[test]
fn det_base58_readd() {
    let mut c = det_base();
    c.base_is_58 = true;
    c.item0_present = true;
    c.item1_present = true;
    detach_from_parent(&mut c);
    assert!(c.log.contains(&Ev6::GetK));
    assert!(c.log.contains(&Ev6::AddToItemList(0)));
    assert!(c.log.contains(&Ev6::AddToItemList(1)));
}

#[test]
fn det_type1e_r2_append() {
    let mut c = det_base();
    c.base_type = 0x1e;
    c.nodes_e = vec![Some(NodeE { pred74: true }), None];
    c.a1_present = true;
    c.a1_data = true;
    c.global_v_present = true;
    c.r_c0_present = true;
    c.r_c0_68 = 0xd;
    detach_from_parent(&mut c);
    assert_eq!(
        c.log,
        vec![Ev6::MapErase, Ev6::SelfEvent0, Ev6::AddWithFlag(0), Ev6::AppendToR2]
    );
}

#[test]
fn det_parent_type23_block() {
    let mut c = det_base();
    c.parent_present = true;
    c.base_type = 0x23;
    c.ec_present = true;
    c.h_present = true;
    detach_from_parent(&mut c);
    assert_eq!(
        c.log,
        vec![
            Ev6::GlobalNotify,
            Ev6::MapErase,
            Ev6::SelfEvent0,
            Ev6::VNotify,
            Ev6::ParentRemoveA,
            Ev6::ParentRemoveB,
            Ev6::EcEvent,
            Ev6::ParentRemoveC,
            Ev6::EcEventB,
        ]
    );
}

#[test]
fn det_parent_no_h_returns() {
    let mut c = det_base();
    c.parent_present = true;
    c.h_present = false;
    detach_from_parent(&mut c);
    assert_eq!(
        c.log,
        vec![Ev6::MapErase, Ev6::SelfEvent0, Ev6::ParentRemoveA, Ev6::ParentRemoveB]
    );
}

#[test]
fn det_base54_hset() {
    let mut c = det_base();
    c.parent_present = true;
    c.h_present = true;
    c.base_is_54 = true;
    c.val_present = true;
    detach_from_parent(&mut c);
    assert!(c.log.contains(&Ev6::HSet));
}

#[test]
fn det_base50_q_path() {
    let mut c = det_base();
    c.parent_present = true;
    c.h_present = true;
    c.base_is_50 = true;
    c.s_present = true;
    c.other_present = true;
    c.q_present = true;
    detach_from_parent(&mut c);
    assert!(c.log.contains(&Ev6::QEvent));
    assert!(!c.log.contains(&Ev6::HSetS));
}

#[test]
fn det_base58_k_loop() {
    let mut c = det_base();
    c.parent_present = true;
    c.h_present = true;
    c.base_is_58 = true;
    c.k_present = true;
    c.d_items = vec![Some(true), None];
    detach_from_parent(&mut c);
    // i=0: d[0] has g -> AppendK, k_fc=0; i=1: d[1] none -> HSetK
    assert!(c.log.contains(&Ev6::AppendK));
    assert!(c.log.contains(&Ev6::HSetK));
    assert_eq!(c.k_fc, 0);
    assert_eq!(c.k_100, 9);
}

// ---------- disable_ref ----------
fn dis_base() -> DisCtx {
    DisCtx {
        flags: 0,
        is_player_ref: false,
        linked: None,
        base_is_98: false,
        base_is_9c: false,
        can_process: false,
        process_present: false,
        is_actor: false,
        global_counter: 0,
        cell_present: false,
        pred_be0: false,
        has2e8: false,
        level_value: 0,
        process_has228: false,
        special79: false,
        owner_present: false,
        owner_value: 0,
        base_flag6: false,
        loaded_present: false,
        loaded_flags: 1,
        children1: vec![],
        children2: vec![],
        log: Vec::new(),
    }
}

#[test]
fn dis_temporary_returns() {
    let mut c = dis_base();
    c.flags = 0x800; // bit11
    disable_ref(&mut c);
    assert!(c.log.is_empty());
}

#[test]
fn dis_player_returns() {
    let mut c = dis_base();
    c.is_player_ref = true;
    disable_ref(&mut c);
    assert!(c.log.is_empty());
}

#[test]
fn dis_minimal() {
    let mut c = dis_base();
    disable_ref(&mut c);
    assert_eq!(
        c.log,
        vec![Ev6::SelfReset, Ev6::Cleanup, Ev6::SetC8, Ev6::SetField1, Ev6::PlayerRemove, Ev6::SoundDisable]
    );
}

#[test]
fn dis_actor_process_full() {
    let mut c = dis_base();
    c.can_process = true;
    c.process_present = true;
    c.is_actor = true;
    c.global_counter = 2;
    c.cell_present = true;
    c.pred_be0 = true;
    c.has2e8 = true;
    c.level_value = 3;
    c.process_has228 = true;
    c.owner_present = true;
    c.flags = 0x40000;
    disable_ref(&mut c);
    assert_eq!(
        c.log,
        vec![
            Ev6::SelfReset,
            Ev6::Cleanup,
            Ev6::SetC8,
            Ev6::SetField1,
            Ev6::ActorInit,
            Ev6::ComponentInit,
            Ev6::GlobalEvent,
            Ev6::PlayerLinkA,
            Ev6::PlayerLinkB,
            Ev6::ProcListAdd,
            Ev6::CellEvent,
            Ev6::ActorEvent,
            Ev6::Reset2FC,
            Ev6::ProcListLevel(3),
            Ev6::ProcListFlag0,
            Ev6::Reset288,
            Ev6::ClearField0,
            Ev6::ClearFlags(0x100000),
            Ev6::ClearFlags(0x200000),
            Ev6::SelfEvent2,
            Ev6::DeleteProcess,
            Ev6::PlayerRemove,
            Ev6::SoundDisable,
            Ev6::ActorCleanup,
        ]
    );
    assert!(!c.process_present);
    assert_eq!(c.flags & 0x300000, 0);
}

#[test]
fn dis_non_actor_owner_value() {
    let mut c = dis_base();
    c.can_process = true;
    c.process_present = true;
    c.process_has228 = true;
    c.special79 = true;
    c.owner_present = true;
    c.owner_value = 42;
    disable_ref(&mut c);
    assert!(c.log.contains(&Ev6::Reset288));
    assert!(c.log.contains(&Ev6::OwnerSet(42)));
    assert!(!c.log.contains(&Ev6::ClearField0));
}

#[test]
fn dis_children1_paths() {
    let mut c = dis_base();
    c.children1 = vec![
        Child1 { pred510: true, pred550: true, flags: 0, sub: None },
        Child1 { pred510: false, pred550: false, flags: 0, sub: Some(Box::new(dis_base())) },
    ];
    disable_ref(&mut c);
    assert!(c.log.contains(&Ev6::ChildSetFlag(0)));
    assert!(c.log.contains(&Ev6::ChildRefresh(0)));
    // child 1 recursed: its own log has SelfReset
    let sub = c.children1[1].sub.as_ref().unwrap();
    assert!(sub.log.contains(&Ev6::SelfReset));
}

#[test]
fn dis_children2_remove_head() {
    let mut c = dis_base();
    c.children2 = vec![
        Node2 { item: 10, pred: false },
        Node2 { item: 20, pred: false },
        Node2 { item: 30, pred: true },
    ];
    disable_ref(&mut c);
    // head(10): process 10, RemoveHead adopts 20; head pred is node0's own pred (false) with item 20 -> process 20;
    // RemoveHead adopts 30 into node0 (pred still false) -> process 30; then no next -> item empty, stop.
    assert!(c.log.contains(&Ev6::ChildLinkClear(10)));
    assert!(c.log.contains(&Ev6::ChildLinkClear(20)));
    assert!(c.log.contains(&Ev6::ChildLinkClear(30)));
}

#[test]
fn dis_children2_pred_stops() {
    let mut c = dis_base();
    c.children2 = vec![Node2 { item: 10, pred: true }, Node2 { item: 20, pred: false }];
    disable_ref(&mut c);
    assert!(!c.log.contains(&Ev6::ChildLinkClear(10)));
}

#[test]
fn dis_loaded_and_world() {
    let mut c = dis_base();
    c.base_flag6 = true;
    c.loaded_present = true;
    c.loaded_flags = 3;
    disable_ref(&mut c);
    assert!(c.log.contains(&Ev6::WorldCleanup));
    assert_eq!(c.loaded_flags, 2);
}
