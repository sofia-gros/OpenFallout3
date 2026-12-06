// m04: attach_node (0x004fafd0), destroy_ref (0x004f6570)
// Trace-faithful drafts; unidentified callees/globals are named seams.

#[derive(Clone, PartialEq, Debug)]
pub enum Ev4 {
    TesFlag(bool),
    DispatchA,
    DispatchB,
    DispatchC,
    DispatchD,
    AttachRoot,
    RefreshNode,
    PushDown,
    AttachNode,
    // destroy_ref
    MapErase,
    CleanupPre,
    WorldRemove,
    WaterRemove,
    CleanupA,
    CleanupB,
    SaveRemove,
    ParentUnlink,
    ChildClearParent,
    WalkUnlink,
    LinkClear,
    ObjUnlink,
    HolderClearA,
    HolderClearB,
    CleanupC,
    MapRemoveA,
    MapRemoveB,
    ProcRemove1,
    PlayerRemove,
    ProcRemove2,
    ProcRemove3,
    ProcRemove4,
    ProcRemove5,
    PlayerMapRemove,
    GlobalMapRemove,
    FlagEvent,
    ChildUnlink,
    LinkedClear,
    TempClearA,
    TempClearB,
    SaveNotify,
    BaseSetDeleted,
    CleanupD,
    CellRemove,
    CellRemove2,
    ObstacleA,
    ObstacleB,
    CleanupE,
    ClearGlobalRef,
    ClearCurrent,
    PlayerCleanup,
    ClearRef598,
}

// ================= attach_node =================

pub struct AttCtx {
    pub cell_present: bool,
    pub cell_state: u8,
    pub node_present: bool,
    pub flag5c_present: bool,
    pub flag5c_done: bool,
    pub flag5c_word: u32,
    pub base_type: u8,
    pub base_bit30: bool,
    pub base_is_special: bool,
    pub base_is_98: bool,
    pub base_is_9c: bool,
    pub list_count: i32,
    pub unk40: bool,
    pub lookup_found: bool,
    pub root_present: bool,
    pub scene_present: bool,
    pub extra_present: bool,
    pub inner_present: bool,
    pub inner_id: i32,
    pub scene_id: i32,
    pub bound_val: (f32, f32, f32, f32),
    pub const_bound: (f32, f32, f32, f32),
    pub global_bit1: bool,
    pub self_bit21: bool,
    pub pred: bool,
    pub owner_d8: u8,
    pub ref_flags: u32,
    pub rtti_match: bool,
    pub log: Vec<Ev4>,
}

pub fn attach_node(c: &mut AttCtx) {
    if c.cell_present && c.cell_state != 6 && c.cell_state != 5 {
        return;
    }
    if c.node_present {
        c.log.push(Ev4::TesFlag(true));
        let done = if c.flag5c_present { c.flag5c_done } else { false };
        if !done {
            if c.base_type == 0x23 {
                if !c.base_bit30 {
                    c.log.push(Ev4::DispatchA);
                }
            } else if c.base_is_special {
                c.log.push(Ev4::DispatchB);
            } else if c.base_type == 0xe {
                c.log.push(Ev4::DispatchC);
            } else if c.list_count != 0 && c.base_type == 0x15 {
                c.log.push(Ev4::DispatchD);
            }
        }
        if !c.unk40 {
            let _ = c.lookup_found; // root becomes lookup root or stays node
        }
        if c.root_present {
            if c.cell_present {
                let inner = if c.extra_present { c.inner_present } else { false };
                if c.scene_present && (!inner || c.inner_id != c.scene_id) {
                    c.log.push(Ev4::AttachRoot);
                    if c.base_is_98 || c.base_is_9c {
                        let mut refreshed = false;
                        if (c.global_bit1 || c.self_bit21) && inner {
                            let d = (
                                (c.bound_val.0 - c.const_bound.0).abs(),
                                (c.bound_val.1 - c.const_bound.1).abs(),
                                (c.bound_val.2 - c.const_bound.2).abs(),
                                (c.bound_val.3 - c.const_bound.3).abs(),
                            );
                            let mask: u32 = (if d.0 <= 0.001 { 8 } else { 0 })
                                | (if d.1 <= 0.001 { 4 } else { 0 })
                                | (if d.2 <= 0.001 { 2 } else { 0 })
                                | (if d.3 <= 0.001 { 1 } else { 0 });
                            if (mask & 0xe) == 0xe {
                                c.log.push(Ev4::RefreshNode);
                                refreshed = true;
                            }
                        }
                        if !refreshed && !c.pred {
                            c.log.push(Ev4::RefreshNode);
                        }
                    }
                    match c.base_type {
                        0x20 | 0x21 => {
                            c.log.push(Ev4::RefreshNode);
                        }
                        _ => {
                            if c.pred {
                                if c.extra_present
                                    && c.inner_present
                                    && c.owner_d8 != 7
                                    && c.owner_d8 != 6
                                {
                                    c.log.push(Ev4::PushDown);
                                }
                                if c.base_type != 0x1c {
                                    c.ref_flags &= !0x100;
                                }
                            }
                        }
                    }
                }
            }
        } else if c.rtti_match && c.cell_present && c.scene_present {
            c.log.push(Ev4::AttachNode);
        }
        c.log.push(Ev4::TesFlag(false));
    }
    if c.flag5c_present {
        c.flag5c_word |= 1;
    }
}

// ================= destroy_ref =================

pub struct DstCtx {
    pub base_present: bool,
    pub base_flag6: bool,
    pub world_present: bool,
    pub parent_world_present: bool,
    pub loaded_present: bool,
    pub parent_cell_present: bool,
    pub water_present: bool,
    pub temporary: bool,
    pub loading: bool,
    pub parent_extra: bool,
    pub enable_children: usize,
    pub walk_present: bool,
    pub linked_nodes: usize,
    pub obj_present: bool,
    pub holder_entries: usize,
    pub flag40000: bool,
    pub form_type: u8,
    pub projectile: bool,
    pub flag400000: bool,
    pub base_type27: bool,
    pub flag1000000: bool,
    pub child_present: bool,
    pub iter_nodes: usize,
    pub temp_a: usize,
    pub temp_b: usize,
    pub handler_has: bool,
    pub sl_flag1: bool,
    pub listed: bool,
    pub persist_cell_present: bool,
    pub base_b0: bool,
    pub base_type: u8,
    pub is_global_ref: bool,
    pub current_is_self: bool,
    pub player_present: bool,
    pub ref598_is_self: bool,
    pub g_flag: bool,
    pub log: Vec<Ev4>,
}

pub fn destroy_ref(c: &mut DstCtx) {
    c.log.push(Ev4::MapErase);
    c.log.push(Ev4::CleanupPre);
    if c.base_present && c.base_flag6 && c.world_present && c.parent_world_present {
        c.log.push(Ev4::WorldRemove);
    }
    if c.loaded_present {
        if c.parent_cell_present && c.water_present {
            c.log.push(Ev4::WaterRemove);
        }
    }
    let saved = c.g_flag;
    c.g_flag = false;
    if !c.temporary {
        c.log.push(Ev4::CleanupA);
        c.log.push(Ev4::CleanupB);
        c.log.push(Ev4::SaveRemove);
        if !c.loading {
            if c.parent_extra {
                c.log.push(Ev4::ParentUnlink);
            }
            for _ in 0..c.enable_children {
                c.log.push(Ev4::ChildClearParent);
            }
        }
        if c.walk_present {
            c.log.push(Ev4::WalkUnlink);
        }
        for _ in 0..c.linked_nodes {
            c.log.push(Ev4::LinkClear);
        }
        if !c.loading {
            if c.obj_present {
                c.log.push(Ev4::ObjUnlink);
            }
            for _ in 0..c.holder_entries {
                c.log.push(Ev4::HolderClearA);
                c.log.push(Ev4::HolderClearB);
            }
            c.log.push(Ev4::CleanupC);
            c.log.push(Ev4::MapRemoveA);
            c.log.push(Ev4::MapRemoveB);
            if c.flag40000 {
                match c.form_type {
                    0x3b | 0x3c => {}
                    _ => {
                        c.log.push(Ev4::ProcRemove1);
                        c.log.push(Ev4::PlayerRemove);
                        c.log.push(Ev4::ProcRemove2);
                        c.log.push(Ev4::ProcRemove3);
                        c.log.push(Ev4::ProcRemove4);
                    }
                }
            }
            if !c.projectile {
                c.log.push(Ev4::ProcRemove5);
            }
        }
        if c.flag400000 {
            c.log.push(Ev4::PlayerMapRemove);
        }
        if !c.loading && c.base_type27 {
            c.log.push(Ev4::GlobalMapRemove);
        }
        if c.flag1000000 {
            c.log.push(Ev4::FlagEvent);
        }
    }
    if c.child_present {
        c.log.push(Ev4::ChildUnlink);
    }
    for _ in 0..c.iter_nodes {
        c.log.push(Ev4::LinkedClear);
    }
    for _ in 0..c.temp_a {
        c.log.push(Ev4::TempClearA);
    }
    for _ in 0..c.temp_b {
        c.log.push(Ev4::TempClearB);
    }
    // SetDeleted(1)
    if !c.loading && c.handler_has && !c.temporary && !c.sl_flag1 {
        c.log.push(Ev4::SaveNotify);
    }
    c.log.push(Ev4::BaseSetDeleted);
    c.log.push(Ev4::CleanupD);
    if c.parent_cell_present {
        c.log.push(Ev4::CellRemove);
    }
    if c.listed && !c.loading && c.persist_cell_present {
        c.log.push(Ev4::CellRemove2);
    }
    if c.base_present && c.base_b0 {
        c.log.push(Ev4::ObstacleA);
    }
    if c.base_present && c.base_type == 0x1c {
        c.log.push(Ev4::ObstacleB);
    }
    c.log.push(Ev4::CleanupE);
    if c.is_global_ref {
        c.log.push(Ev4::ClearGlobalRef);
    }
    if !c.loading {
        if c.current_is_self {
            c.log.push(Ev4::ClearCurrent);
        }
        if c.player_present {
            c.log.push(Ev4::PlayerCleanup);
        }
    }
    if c.ref598_is_self {
        c.log.push(Ev4::ClearRef598);
    }
    c.g_flag = saved;
}
