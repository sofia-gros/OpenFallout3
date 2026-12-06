//! Group 9: recursive teardown/rebuild (0x004f91e0) and container
//! transfer (0x004face0).

#[derive(Default, Clone)]
pub struct TNode {
    pub enabled: bool,
    pub cell_present: bool,
    pub cell_state6: bool,
    pub cell_check: bool,
    pub vf100: bool,
    pub vf0fc: bool,
    pub vf1d0: bool,
    pub process_present: bool,
    pub proc_unk28: bool,
    pub base_present: bool,
    pub suppress_link: bool,
    pub base_type: u8,
    pub is_bit5: bool,
    pub pred_24ee0: bool,
    pub mgr_pred: bool,
    pub radius: f32,
    pub extra_link: Option<usize>,
    pub light_present: bool,
    pub list: Vec<usize>,
    pub is510: bool,
    pub extra_c570: bool,
    pub extra_c550: bool,
}

/// 0x004f91e0: recursive teardown/rebuild pass over attached refs. Only
/// enabled refs run. Global base ids that suppress the extra-link
/// recursion are seams (-1/-2 placeholders never match real ids here;
/// callers set base_id accordingly).
pub fn teardown_rebuild(nodes: &mut Vec<TNode>, idx: usize, log: &mut Vec<String>) {
    if !nodes[idx].enabled {
        return;
    }
    let pfx = format!("{}:", idx);
    log.push(format!("{}vf0c8:true", pfx));
    log.push(format!("{}call_454260:0", pfx));
    let n = nodes[idx].clone();
    if n.cell_present && n.vf100 {
        log.push(format!("{}cell_de3f0", pfx));
    }
    if let Some(i) = n.extra_link {
        if !n.suppress_link {
            teardown_rebuild(nodes, i, log);
        }
    }
    if n.vf100 {
        log.push(format!("{}vf208:true", pfx));
    }
    let has_p = n.vf0fc;
    if has_p && !n.process_present {
        log.push(format!("{}new_process", pfx));
        log.push(format!("{}tbl_bce0:3", pfx));
        nodes[idx].process_present = true;
    }
    let mut h = false;
    if n.cell_present && n.cell_check && !n.vf1d0 && !n.mgr_pred {
        h = true;
        if has_p && n.vf100 {
            log.push(format!("{}tbl_ec70", pfx));
        }
        if n.cell_state6 {
            log.push(format!("{}call_f5f00:true", pfx));
        }
        if !n.is_bit5 && n.base_present && (n.base_type == 30 || n.base_type == 21 || !n.pred_24ee0) {
            log.push(format!("{}mgr_28e90", pfx));
        }
        if n.cell_state6 && n.vf1d0 && n.base_present && n.base_type == 30 && n.light_present {
            log.push(format!("{}light_call", pfx));
        }
    }
    if has_p {
        if !h {
            log.push(format!("{}vf260", pfx));
        }
        let proc_now = nodes[idx].process_present;
        if n.vf100 && proc_now {
            log.push(format!("{}proc_pf014:true", pfx));
            log.push(format!("{}call_709630", pfx));
            if n.proc_unk28 {
                log.push(format!("{}vf25c:0", pfx));
            }
        }
    }
    log.push(format!("{}player_call", pfx));
    if n.radius > 0.0 {
        log.push(format!("{}clear_radio", pfx));
    }
    for item_idx in n.list.clone() {
        let item = nodes[item_idx].clone();
        if item.is510 {
            log.push(format!("{}item_f9500:{}", pfx, item_idx));
        } else {
            if item.extra_c550 {
                log.push(format!("{}item_setbit27:{}", pfx, item_idx));
            }
            teardown_rebuild(nodes, item_idx, log);
        }
    }
}

#[derive(Default)]
pub struct TransferState {
    pub base_present: bool,
    pub container_pred: bool,
    pub actor_v100: bool,
    pub self_bit11: bool,
    pub cell_present: bool,
    pub self_pred_be0: bool,
}

#[derive(Default)]
pub struct ActorState {
    pub v100: bool,
    pub pred_be0: bool,
    pub pred_b8f0: bool,
    pub v224: bool,
    pub list_present: bool,
    pub list_items_present: bool,
    pub list_first_present: bool,
    pub item_present: bool,
    pub item_pred: bool,
    pub item_next_type: Option<u8>,
    pub owner_present: bool,
    pub extra_usable: bool,
}

/// 0x004face0: move the actor's container contents to this ref. Gates and
/// call order follow the canon trace: optional cell registration, the
/// extra collection, then either the list path, the single-item owner
/// path, or the direct inventory transfer, and finally the actor extra
/// bookkeeping when its predicate holds.
pub fn transfer_container(
    s: &mut TransferState,
    a: &mut ActorState,
    x: i32,
    y: i32,
    z: i32,
    log: &mut Vec<String>,
) {
    if !s.base_present || !s.container_pred {
        return;
    }
    if (!a.v100 || s.self_bit11) && s.cell_present && a.pred_be0 && !s.self_pred_be0 {
        log.push("cell_da6a0".to_string());
    }
    log.push("collect:actor_extra:1".to_string());
    log.push("get_inv".to_string());
    if a.v224 {
        if a.list_present {
            log.push("new_list".to_string());
            if a.list_items_present && a.list_first_present {
                log.push("collect:items:1".to_string());
            }
            log.push("inv_add_list:1".to_string());
        } else {
            let mut form = false;
            if a.item_present {
                if a.item_pred {
                    form = true;
                } else if a.item_next_type == Some(0x29) {
                    form = true;
                }
            }
            if form {
                if a.owner_present {
                    log.push("new_extra".to_string());
                    log.push("extra_init:1".to_string());
                    if !a.extra_usable {
                        log.push("extra_set_owner".to_string());
                        log.push("extra_set_count".to_string());
                        log.push("new_data".to_string());
                        log.push("owner_store".to_string());
                        log.push("data_destroy".to_string());
                    }
                    log.push("collect:extra:1".to_string());
                    log.push("inv_add:form:extra:1".to_string());
                } else {
                    log.push("inv_add:form:none:1".to_string());
                }
            }
        }
    } else {
        log.push(format!("inv_transfer:{}:{}:{}", x, y, z));
    }
    if a.pred_b8f0 {
        log.push("actor_extra_bca0".to_string());
        log.push("actor_setflag:1024".to_string());
    }
}
