//! Group 3: add ref to cell (0x004e52d0), worldspace ref distribution
//! (0x004e5650), cell copy (0x004e5880).

#[derive(Default, Clone, Copy)]
pub struct AddRef {
    pub present: bool,
    pub has_1c: bool,
    pub pred_ad0: bool,
    pub flag800: bool,
    pub flags: u32,
    pub is_actor: bool,
    pub pred_be0: bool,
    pub pred_78c0: bool,
    pub parent_present: bool,
    pub vf1d0: bool,
    pub is_mobile: bool,
    pub global_76c8e0: bool,
    pub global_8257f0: bool,
    pub global_724400: bool,
    pub flag28: bool,
    pub flag29: bool,
    pub list588_contains: bool,
    pub list590_contains: bool,
}

#[derive(Default)]
pub struct AddRefState {
    pub flags: u32,
    pub unk24: u8,
    pub unk26: u8,
    pub unk_a8: u16,
    pub c0_present: bool,
    pub unk_c4: i32,
    pub global_5a6: bool,
    pub cell_check: bool,
}

/// 0x004e52d0: add a ref to this cell. The flags&0x400 path inserts under
/// the lock and returns early; the slow path re-parents, inserts, then runs
/// the conditional registration / AI / list bookkeeping in canon order.
/// All unidentified callees and globals are seams.
pub fn add_ref_to_cell(s: &mut AddRefState, r: &AddRef, p: i32, log: &mut Vec<String>) {
    if !r.present || !r.has_1c {
        return;
    }
    if r.pred_ad0 && !r.flag800 {
        s.unk_a8 += 1;
    }
    if s.flags & 0x400 != 0 {
        log.push("lock".to_string());
        log.push("list_add".to_string());
        log.push("unlock".to_string());
        log.push("extra_set_cell".to_string());
        if s.unk24 & 1 == 0 && s.c0_present {
            log.push("c0_call".to_string());
        }
        if !s.global_5a6 {
            log.push("vfc8:true".to_string());
        }
        return;
    }
    if r.parent_present {
        log.push("parent_remove".to_string());
    }
    log.push("lock".to_string());
    log.push("list_add".to_string());
    log.push("ref_vf228".to_string());
    log.push("unlock".to_string());
    if s.unk26 == 6 {
        log.push("mgr_c0260".to_string());
    }
    if s.unk_c4 != 0 {
        if (!r.is_actor || r.flag800) && r.pred_be0 {
            log.push("da6a0".to_string());
        }
        if r.pred_78c0 {
            log.push("da6c0".to_string());
        }
    }
    if !r.flag800 && r.vf1d0 && !r.is_mobile {
        log.push("ref_vf1c4".to_string());
    }
    if !s.global_5a6 && r.flags & 0x820 == 0 {
        let rr = r.vf1d0;
        if s.cell_check {
            if rr {
                log.push(format!("e3dc0:{}", p));
            }
            if rr || (r.is_actor && (r.global_76c8e0 || s.unk26 == 2)) {
                if r.is_actor {
                    log.push("tbl_ec70".to_string());
                }
            } else {
                if r.is_actor && !r.global_8257f0 {
                    if s.unk26 == 6 || s.unk26 == 5 {
                        log.push("vf240".to_string());
                    } else {
                        log.push("vf24c".to_string());
                    }
                }
                log.push("mgr_28e90".to_string());
            }
        } else {
            log.push(format!("tbl_99cf0:{}", rr as i32));
            if r.is_actor && !r.global_76c8e0 {
                if !r.global_724400 {
                    log.push("vf1cc".to_string());
                } else {
                    log.push("mgr_2fa0".to_string());
                }
            }
        }
    }
    log.push("ref_edd10:false".to_string());
    // After ref_vf228 the parent cell is this cell, so its flag byte is unk24.
    if s.unk24 & 1 == 0 {
        if r.flag28 && !r.list588_contains {
            log.push("list588_add".to_string());
        }
        if r.flag29 && !r.list590_contains {
            log.push("list590_add".to_string());
        }
    }
}

#[derive(Default, Clone, Copy)]
pub struct DistRef {
    pub id: i32,
    pub cell_x: i32,
    pub cell_y: i32,
    pub found: bool,
}

#[derive(Default)]
pub struct DistState {
    pub world_present: bool,
    pub flags: u32,
    pub refs: Vec<Option<DistRef>>,
}

/// 0x004e5650: for each ref in this cell, compute its world cell coords
/// (float-bits >> 12, seam-resolved) and add it to that cell; a missing
/// cell logs the canon error message.
pub fn distribute_refs(s: &mut DistState, log: &mut Vec<String>) {
    if !s.world_present || s.flags & 0x400 == 0 {
        return;
    }
    log.push("lock".to_string());
    for r in &s.refs {
        if let Some(r) = r {
            if r.found {
                log.push(format!("add_to_cell:{}", r.id));
            } else {
                log.push(format!("error_msg:{}:{}", r.cell_x, r.cell_y));
            }
        }
    }
    log.push("unlock".to_string());
}

#[derive(Default, Clone, Copy)]
pub struct MeshSrc {
    pub present: bool,
    pub flag5: bool,
    pub copy_present: bool,
    pub id: i32,
}

#[derive(Default, Clone, Copy)]
pub struct CopyRef {
    pub id: i32,
    pub flag14: bool,
    pub pred_b8f0: bool,
}

#[derive(Default)]
pub struct CopyCellState {
    pub cell_flags: u8,
    pub flags: u32,
    pub land_present: bool,
    pub new_land_present: bool,
    pub nav_present: bool,
    pub meshes: Vec<MeshSrc>,
    pub refs: Vec<CopyRef>,
    pub copies: Vec<bool>,
    pub cell_flag10: bool,
}

/// 0x004e5880: produce the placed copy of this cell. Flag bit0 set means
/// no copy (returns false). Land and navmeshes are copied first, then the
/// qualifying refs are collected under the lock (head-insert) and each
/// successful copy is flagged, added to the new cell and marked changed.
pub fn copy_cell(s: &mut CopyCellState, log: &mut Vec<String>) -> bool {
    if s.cell_flags & 1 != 0 {
        return false;
    }
    log.push("create_cell".to_string());
    if s.land_present {
        log.push("land_copy".to_string());
        if s.new_land_present {
            log.push("set_land".to_string());
            log.push("land_set_cell".to_string());
            log.push("land_mark".to_string());
        }
    }
    if s.nav_present {
        log.push("nav_new".to_string());
        for m in &s.meshes {
            if m.present && !m.flag5 && m.copy_present {
                log.push(format!("mesh_add:{}", m.id));
            }
        }
    }
    log.push("lock".to_string());
    let mut list: Vec<i32> = Vec::new();
    for r in &s.refs {
        if !r.flag14 && (s.cell_flags & 1 != 0 || s.flags & 0x400 != 0 || !r.pred_b8f0) {
            list.insert(0, r.id);
        }
    }
    log.push("unlock".to_string());
    for (idx, id) in list.iter().enumerate() {
        if s.copies.get(idx).copied().unwrap_or(false) {
            log.push(format!("ref_flag:{}", s.cell_flag10));
            log.push(format!("ref_add:{}", id));
            log.push("ref_mark".to_string());
        }
    }
    log.push("clear_list".to_string());
    true
}
