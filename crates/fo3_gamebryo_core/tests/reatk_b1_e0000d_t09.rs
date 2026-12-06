use fo3_gamebryo_core::reatk_b1_e0000d::m09::*;

fn node(enabled: bool) -> TNode {
    TNode { enabled, ..Default::default() }
}

#[test]
fn f91e0_disabled_noop() {
    let mut nodes = vec![node(false)];
    let mut log = Vec::new();
    teardown_rebuild(&mut nodes, 0, &mut log);
    assert!(log.is_empty());
}

#[test]
fn f91e0_basic_enabled() {
    let mut n = node(true);
    n.radius = 1.0;
    let mut nodes = vec![n];
    let mut log = Vec::new();
    teardown_rebuild(&mut nodes, 0, &mut log);
    assert_eq!(log, vec!["0:vf0c8:true", "0:call_454260:0", "0:player_call", "0:clear_radio"]);
}

#[test]
fn f91e0_recursion_via_list() {
    let mut a = node(true);
    a.list = vec![1];
    let b = node(true);
    let mut nodes = vec![a, b];
    let mut log = Vec::new();
    teardown_rebuild(&mut nodes, 0, &mut log);
    assert!(log.contains(&"1:vf0c8:true".to_string()));
    // item not 510 and no c550 -> straight recursion, order: parent entries before child
    let p0 = log.iter().position(|x| x == "0:vf0c8:true").unwrap();
    let p1 = log.iter().position(|x| x == "1:vf0c8:true").unwrap();
    assert!(p0 < p1);
}

#[test]
fn f91e0_item510_calls_f9500_not_recursion() {
    let mut a = node(true);
    let mut item = node(true);
    item.is510 = true;
    a.list = vec![1];
    let mut nodes = vec![a, item];
    let mut log = Vec::new();
    teardown_rebuild(&mut nodes, 0, &mut log);
    assert!(log.contains(&"0:item_f9500:1".to_string()));
    assert!(!log.contains(&"1:vf0c8:true".to_string()));
}

#[test]
fn f91e0_h_branch_and_process() {
    let mut n = node(true);
    n.cell_present = true;
    n.cell_check = true;
    n.vf1d0 = false;
    n.mgr_pred = false;
    n.vf0fc = true;
    n.vf100 = true;
    n.base_present = true;
    n.base_type = 30;
    n.cell_state6 = true;
    let mut nodes = vec![n];
    let mut log = Vec::new();
    teardown_rebuild(&mut nodes, 0, &mut log);
    assert!(log.contains(&"0:new_process".to_string()));
    assert!(log.contains(&"0:tbl_ec70".to_string()));
    assert!(log.contains(&"0:call_f5f00:true".to_string()));
    assert!(log.contains(&"0:mgr_28e90".to_string()));
    // h=true -> no vf260
    assert!(!log.contains(&"0:vf260".to_string()));
    // process now present and vf100 -> proc followups
    assert!(log.contains(&"0:proc_pf014:true".to_string()));
}

#[test]
fn face0_no_base_returns() {
    let mut s = TransferState::default();
    let mut a = ActorState::default();
    let mut log = Vec::new();
    transfer_container(&mut s, &mut a, 1, 2, 3, &mut log);
    assert!(log.is_empty());
}

#[test]
fn face0_simple_transfer() {
    let mut s = TransferState { base_present: true, container_pred: true, ..Default::default() };
    let mut a = ActorState::default();
    let mut log = Vec::new();
    transfer_container(&mut s, &mut a, 4, 5, 6, &mut log);
    assert_eq!(log, vec!["collect:actor_extra:1", "get_inv", "inv_transfer:4:5:6"]);
}

#[test]
fn face0_v224_list_path() {
    let mut s = TransferState { base_present: true, container_pred: true, ..Default::default() };
    let mut a = ActorState { v224: true, list_present: true, list_items_present: true, list_first_present: true, ..Default::default() };
    let mut log = Vec::new();
    transfer_container(&mut s, &mut a, 0, 0, 0, &mut log);
    assert_eq!(log, vec!["collect:actor_extra:1", "get_inv", "new_list", "collect:items:1", "inv_add_list:1"]);
}

#[test]
fn face0_v224_item_owner_path() {
    let mut s = TransferState { base_present: true, container_pred: true, ..Default::default() };
    let mut a = ActorState {
        v224: true,
        item_present: true,
        item_pred: true,
        owner_present: true,
        ..Default::default()
    };
    let mut log = Vec::new();
    transfer_container(&mut s, &mut a, 0, 0, 0, &mut log);
    assert!(log.contains(&"inv_add:form:extra:1".to_string()));
    assert!(log.contains(&"owner_store".to_string()));
}

#[test]
fn face0_cell_and_flag_tail() {
    let mut s = TransferState { base_present: true, container_pred: true, cell_present: true, self_pred_be0: false, ..Default::default() };
    let mut a = ActorState { pred_be0: true, pred_b8f0: true, ..Default::default() };
    let mut log = Vec::new();
    transfer_container(&mut s, &mut a, 0, 0, 0, &mut log);
    assert_eq!(log[0], "cell_da6a0");
    assert!(log.contains(&"actor_setflag:1024".to_string()));
}
