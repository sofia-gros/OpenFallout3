// m13: copy_from (0x004f6b40) -- split from m07 for the 400-line module cap.
use crate::reatk_b1_e0000e::m07::Ev7;

// ================= copy_from =================

pub struct CopyCtx {
    pub src_is_ref: bool,
    pub self_flag14: bool,
    pub src_flag14: bool,
    pub extra_parent: bool,
    pub src_listed: bool,
    pub base_present: bool,
    pub base_id: u32,
    pub src_base_id: u32,
    pub base_type: u8,
    pub src_base_type: u8,
    pub self_scale: f32,
    pub src_scale: f32,
    pub self_v100: bool,
    pub same_ac80: bool,
    pub same_d890: bool,
    pub val73_self: f32,
    pub val73_src: f32,
    pub has_3d: bool,
    pub src_has_3d: bool,
    pub src_cell: bool,
    pub self_cell: bool,
    pub link_present: bool,
    pub other_link_present: bool,
    pub link_target_eq: bool,
    pub child_present: bool,
    pub caa0_items: usize,
    pub cd20_self: Vec<u8>,
    pub cd60_self: Vec<bool>,
    pub cd20_src: Vec<u8>,
    pub cd60_src: Vec<bool>,
    pub e_present: bool,
    pub e_val: i32,
    pub mgr_present: bool,
    pub proc_c0_present: bool,
    pub proc_c0_68: i32,
    pub list_vals: Vec<i32>,
    pub anim83: u8,
    pub v14c_val: i32,
    pub attach_check: bool,
    pub scale_val: f32,
    pub src_parent_present: bool,
    pub extra_type8: bool,
    pub owner_present: bool,
    pub owner_listed: bool,
    pub self_a9f0: bool,
    pub owner_a9f0: bool,
    pub self_abc0: bool,
    pub owner_abc0: bool,
    pub log: Vec<Ev7>,
}

fn proc_block(c: &mut CopyCtx, item_3d: bool, insert: bool) {
    if c.e_present && c.e_val != 0 && item_3d && c.mgr_present {
        if c.proc_c0_present && c.proc_c0_68 == 0xd {
            if insert {
                if !c.list_vals.contains(&c.e_val) {
                    c.log.push(Ev7::ListInsert(c.e_val));
                    c.anim83 = 1;
                }
                c.log.push(Ev7::MgrNotify(c.e_val));
            } else {
                c.log.push(Ev7::ListAppend(c.e_val));
            }
        }
    }
}

pub fn copy_from(c: &mut CopyCtx) {
    if !c.src_is_ref {
        return;
    }
    let mut changed = false;
    if !c.self_flag14 && c.extra_parent {
        c.log.push(Ev7::ParentUnlink);
    }
    c.log.push(Ev7::SetListed(c.src_listed));
    c.log.push(Ev7::CopyBase);
    if c.base_present && c.base_id != c.src_base_id {
        changed = true;
    }
    c.base_id = c.src_base_id;
    c.base_type = c.src_base_type;
    if (c.self_scale == c.src_scale || c.self_v100)
        && (c.base_type != 0x29 || c.same_ac80)
    {
        let d = (c.val73_self as f64 - c.val73_src as f64).abs();
        if !(d < 0.0010000000474974513) || !c.same_d890 {
            changed = true;
        }
    } else {
        changed = true;
    }
    if c.has_3d {
        c.log.push(Ev7::NodeSetPos);
        c.log.push(Ev7::NodeSetRot);
        c.log.push(Ev7::NodeFlag);
        c.log.push(Ev7::NodeUpdate);
    }
    if c.src_cell {
        c.log.push(Ev7::SrcCellAdd);
        if !c.has_3d {
            c.log.push(Ev7::MgrEvent5);
        }
    } else if c.self_cell {
        c.log.push(Ev7::SelfCellRemove);
    }
    if c.link_present && (!c.other_link_present || !c.link_target_eq) {
        c.log.push(Ev7::LinkReset);
        c.log.push(Ev7::LinkClear);
    }
    if c.child_present {
        c.log.push(Ev7::ChildUnlinkA);
        c.log.push(Ev7::SelfEvent7810);
    }
    if c.caa0_items > 0 {
        for i in 0..c.caa0_items {
            c.log.push(Ev7::ItemUnlink50(i));
        }
        c.log.push(Ev7::ActivateLines0);
    }
    if c.src_flag14 {
        for i in 0..c.cd20_self.len() {
            c.log.push(Ev7::ItemClearA0(i));
            c.log.push(Ev7::ItemClearB0(i));
        }
        for (i, has3d) in c.cd60_self.clone().iter().enumerate() {
            proc_block(c, *has3d, false);
            c.log.push(Ev7::ItemLink0(i));
        }
    }
    c.log.push(Ev7::CopyExtra);
    if c.src_flag14 {
        for (i, fl) in c.cd20_src.clone().iter().enumerate() {
            if (fl & 1) != 0 {
                c.log.push(Ev7::ItemSetA1(i));
            }
            if (fl & 2) != 0 {
                c.log.push(Ev7::ItemSetB1(i));
            }
        }
        for (i, has3d) in c.cd60_src.clone().iter().enumerate() {
            proc_block(c, *has3d, true);
            c.log.push(Ev7::ItemLink1(i));
        }
    }
    if c.child_present {
        c.log.push(Ev7::ChildLink);
        c.log.push(Ev7::SelfEvent2840);
    }
    if !c.self_flag14 && c.caa0_items > 0 {
        for i in 0..c.caa0_items {
            c.log.push(Ev7::ItemUnlink60(i));
        }
        c.log.push(Ev7::Ed080);
    }
    c.log.push(Ev7::ApplyScale(c.src_scale));
    c.self_scale = c.src_scale;
    if changed {
        c.log.push(Ev7::NotifyChange(0, 1));
    }
    let mut node_created = false;
    if c.src_has_3d {
        if c.self_flag14 && c.base_present && c.base_type == 0x25 {
            c.log.push(Ev7::NotifyChange(c.v14c_val, 1));
        }
        if !c.has_3d && c.self_cell && c.attach_check {
            c.log.push(Ev7::AttachToCell);
        } else if !c.base_present || c.base_type != 0x25 {
            c.log.push(Ev7::CreateNode);
            node_created = true;
            c.log.push(Ev7::NodeSetPos);
            c.log.push(Ev7::NodeSetRot);
            c.log.push(Ev7::NodeSetScale(c.scale_val.abs()));
            if c.src_parent_present {
                c.log.push(Ev7::AttachChild);
            }
        }
        if c.has_3d && c.base_present && c.base_type == 0x1e {
            c.log.push(Ev7::BaseEvent);
        }
        if c.extra_type8 {
            c.log.push(Ev7::FlagEvent(1, 1));
        } else {
            c.log.push(Ev7::FlagEvent(0, 1));
        }
        if c.has_3d || node_created {
            c.log.push(Ev7::NodeFlag);
            c.log.push(Ev7::NodeUpdate);
            c.log.push(Ev7::NodeRefresh);
        }
    } else {
        c.log.push(Ev7::NotifyChange(0, 1));
    }
    if c.src_flag14 {
        c.log.push(Ev7::SelfEventFb30);
    }
    if c.link_present && !c.self_flag14 {
        if !c.owner_present {
            c.log.push(Ev7::SelfEvent7540);
        } else {
            if !c.owner_listed {
                c.log.push(Ev7::OwnerSetListed);
            }
            c.log.push(Ev7::LinkSetSelf);
            let mut notify = false;
            if c.self_a9f0 && c.owner_a9f0 {
                c.log.push(Ev7::OwnerClear);
                notify = true;
            }
            if c.self_abc0 && c.owner_abc0 {
                c.log.push(Ev7::OwnerEvent);
                notify = true;
            }
            if notify {
                c.log.push(Ev7::WarnEvent);
            }
        }
    }
    if !c.self_flag14 && c.extra_parent {
        c.log.push(Ev7::ParentLink);
    }
}
