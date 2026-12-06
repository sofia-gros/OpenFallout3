//! Group 9b drafts: inventory refresh, item dispatch, link-line attach,
//! cell attach, sound tree update.

#[derive(Clone, Copy)]
pub struct ItemState {
    pub is160: bool,
    pub token: i32,
}

pub struct InvInput {
    pub global_bit1: bool,
    pub has_comp: bool,
    pub inv_check: bool,
    pub is100: bool,
    pub pair: (bool, bool),
    pub items: Vec<ItemState>,
}

/// 0x004f2ef0: inventory refresh. The flag is forced when the global gate,
/// the component and the inventory check all pass; otherwise the argument
/// decides. The item list is drained head-first at the end.
pub fn refresh_inventory(inp: &InvInput, arg: bool, log: &mut Vec<String>) {
    let flag = if !inp.global_bit1 && inp.has_comp && inp.inv_check {
        true
    } else {
        arg
    };
    if !inp.has_comp {
        return;
    }
    if flag {
        log.push("inv85660".to_string());
    } else {
        log.push("extra_reset".to_string());
    }
    if inp.is100 {
        log.push("call6f7c30".to_string());
    }
    log.push("inv7f350".to_string());
    if !flag {
        log.push("inv854d0".to_string());
    }
    log.push("inv85790".to_string());
    if !inp.pair.1 && !inp.pair.0 {
        log.push("extra_reset".to_string());
    }
    for item in &inp.items {
        log.push(format!("item_c5f0:{}", item.token));
        if !item.is160 {
            log.push(format!("item_setc4:{}", item.token));
            log.push(format!("item_setc8:{}", item.token));
            log.push(format!("item_1cc:{}", item.token));
        }
    }
}

pub struct TargetInput {
    pub tls_owner: bool,
    pub tls_target: bool,
    pub inner_target: bool,
    pub list_item: Option<i32>,
}

/// 0x004eef20: with a current target, the item (or the list's current item)
/// is dispatched; without one, a given item is queued into the list.
pub fn dispatch_item(inp: &TargetInput, item: Option<i32>, log: &mut Vec<String>) {
    let has_target = if inp.tls_owner {
        inp.tls_target
    } else {
        inp.inner_target
    };
    if has_target {
        let it = item.or(inp.list_item);
        if let Some(it) = it {
            log.push(format!("item_call:{}", it));
        }
    } else if let Some(it) = item {
        log.push(format!("list_add:{}", it));
    }
}

/// 0x004e7810: holder -> node -> find the "LinkLine" object -> attach it.
pub fn attach_link_line(chain: Option<Option<Option<i32>>>, log: &mut Vec<String>) {
    let node = match chain {
        Some(Some(n)) => n,
        _ => return,
    };
    if let Some(obj) = node {
        log.push("find:LinkLine".to_string());
        log.push(format!("attach:{}", obj));
    }
}

pub struct AttachCellInput {
    pub cell_flag400: bool,
    pub global_byte: bool,
    pub old_cell: bool,
    pub list_has_item: bool,
    pub ref_bit14: bool,
    pub ref_check: bool,
}

#[derive(Default)]
pub struct AttachState {
    pub parent_set: bool,
}

/// 0x004e0d10: attach a reference to a cell. The 0x400-flag path only
/// registers and notifies; the move path detaches from the old cell,
/// re-parents, and finishes with the value call.
pub fn attach_to_cell(
    inp: &AttachCellInput,
    st: &mut AttachState,
    ref_present: bool,
    log: &mut Vec<String>,
) {
    if !ref_present {
        return;
    }
    if inp.cell_flag400 {
        log.push("lock".to_string());
        log.push("list_insert".to_string());
        log.push("unlock".to_string());
        log.push("extra_call".to_string());
        if !inp.global_byte {
            log.push("call0c8:1".to_string());
        }
    } else {
        if inp.old_cell {
            log.push("old_detach".to_string());
        }
        log.push("lock".to_string());
        log.push("list_insert".to_string());
        st.parent_set = true;
        log.push("set_parent".to_string());
        log.push("unlock".to_string());
        if !inp.ref_bit14 && !inp.ref_check && !inp.global_byte {
            log.push("call0c8:1".to_string());
        }
        log.push("call_edd10:0".to_string());
    }
}

pub struct Extra37 {
    pub has_x: bool,
}

pub struct Form37 {
    pub length: usize,
    pub flags5a: u8,
    pub extra: Option<Extra37>,
}

pub struct Child37 {
    pub name: String,
    pub name_is_global_empty: bool,
    pub node: Node37,
}

pub struct Node37 {
    pub is_kind: bool,
    pub children: Vec<Option<Child37>>,
    pub form: Option<Form37>,
    pub field30: u32,
}

/// 0x004f37d0: recursive sound-node update. Matching named children are
/// called first, then the form's extra is timed and attached, then the
/// children recurse; a successful subtree sets bits on field 0x30.
pub fn update_sound_tree(
    node: &mut Node37,
    prefix: &str,
    timer_raw: u32,
    log: &mut Vec<String>,
) -> bool {
    let mut bl = false;
    if node.is_kind {
        for (i, c) in node.children.iter().enumerate() {
            if let Some(c) = c {
                let ch = &c.node;
                let _ = ch;
                if !c.name_is_global_empty && name_prefix_match(&c.name, prefix) {
                    log.push(format!("child_call:{}", i));
                }
            }
        }
        if let Some(form) = &node.form {
            if form.length > 0 && (form.flags5a & 1) == 0 {
                if let Some(e) = &form.extra {
                    if e.has_x {
                        log.push("x_clear".to_string());
                    }
                    let t = timer_raw % 1000;
                    let v = (t as f32) / 100.0f32;
                    log.push(format!("apply_extra:{}", v));
                    log.push("attach_extra".to_string());
                    bl = true;
                }
            }
        }
    }
    for c in node.children.iter_mut() {
        if let Some(c) = c {
            let r = update_sound_tree(&mut c.node, prefix, timer_raw, log);
            bl |= r;
        }
    }
    if bl {
        node.field30 = (node.field30 & !0x10u32) | 2;
    }
    bl
}

fn name_prefix_match(name: &str, prefix: &str) -> bool {
    let nb = name.as_bytes();
    let pb = prefix.as_bytes();
    nb.len() >= 4 && pb.len() >= 4 && nb[..4] == pb[..4]
}
