// m06: detach_from_parent (0x004f89a0), disable_ref (0x004f9500)
// Trace-faithful drafts; unidentified callees/globals are named seams.

#[derive(Clone, PartialEq, Debug)]
pub enum Ev6 {
    GlobalNotify,
    MapErase,
    SelfEvent0,
    RemoveFromItemList(usize),
    GetK,
    AddToItemList(usize),
    AddWithFlag(usize),
    AppendToR2,
    StageEvent,
    VNotify,
    ParentRemoveA,
    ParentRemoveB,
    EcEvent,
    ParentRemoveC,
    EcEventB,
    HSet,
    QEvent,
    HSetS,
    AppendK,
    HSetK,
    // disable_ref
    SelfReset,
    Cleanup,
    SetC8,
    SetField1,
    ActorInit,
    ComponentInit,
    GlobalEvent,
    PlayerLinkA,
    PlayerLinkB,
    ProcListAdd,
    CellEvent,
    ActorEvent,
    Reset2FC,
    ProcListLevel(i32),
    ProcListFlag0,
    Reset288,
    ClearField0,
    ClearFlags(u32),
    SelfEvent2,
    OwnerSet(u32),
    DeleteProcess,
    WorldCleanup,
    PlayerRemove,
    ChildSetFlag(usize),
    ChildRefresh(usize),
    ChildLinkClear(usize),
    ChildSetC4(usize),
    ChildSetC8(usize),
    ChildReset(usize),
    SoundDisable,
    ActorCleanup,
}

// ================= detach_from_parent =================

#[derive(Clone, Copy)]
pub struct NodeE {
    pub pred74: bool,
}

pub struct DetCtx {
    pub pred74: bool,
    pub base_present: bool,
    pub base_type: u8,
    pub base_is_58: bool,
    pub base_is_54: bool,
    pub base_is_50: bool,
    pub self_g: bool,
    pub items: Vec<Option<bool>>,
    pub item0_present: bool,
    pub item1_present: bool,
    pub nodes_e: Vec<Option<NodeE>>,
    pub a1_present: bool,
    pub a1_data: bool,
    pub global_v_present: bool,
    pub r_c0_present: bool,
    pub r_c0_68: i32,
    pub parent_present: bool,
    pub stage_present: bool,
    pub ec_present: bool,
    pub h_present: bool,
    pub val_present: bool,
    pub s_present: bool,
    pub other_present: bool,
    pub q_present: bool,
    pub k_present: bool,
    pub k_fc: i32,
    pub k_100: i32,
    pub d_items: Vec<Option<bool>>,
    pub log: Vec<Ev6>,
}

pub fn detach_from_parent(c: &mut DetCtx) {
    if !c.pred74 {
        return;
    }
    if c.base_present && c.base_type == 0x23 {
        c.log.push(Ev6::GlobalNotify);
    }
    c.log.push(Ev6::MapErase);
    c.log.push(Ev6::SelfEvent0);
    for (i, it) in c.items.iter().enumerate() {
        match it {
            None => break,
            Some(g) => {
                if c.self_g && *g {
                    c.log.push(Ev6::RemoveFromItemList(i));
                }
            }
        }
    }
    if c.base_is_58 {
        c.log.push(Ev6::GetK);
        if c.base_is_58 {
            if c.item0_present {
                c.log.push(Ev6::AddToItemList(0));
            }
            if c.item1_present {
                c.log.push(Ev6::AddToItemList(1));
            }
        }
    }
    if c.base_present && c.base_type == 0x1e {
        for (i, e) in c.nodes_e.iter().enumerate() {
            match e {
                None => break,
                Some(node) => {
                    c.log.push(Ev6::AddWithFlag(i));
                    if c.a1_present && c.a1_data && node.pred74 && c.global_v_present {
                        if c.r_c0_present && c.r_c0_68 == 0xd {
                            c.log.push(Ev6::AppendToR2);
                        }
                    }
                }
            }
        }
    }
    if c.base_present && c.base_type == 0xe && c.parent_present && c.stage_present {
        c.log.push(Ev6::StageEvent);
    }
    if c.parent_present {
        if c.base_present && c.base_type == 0x23 {
            c.log.push(Ev6::VNotify);
        }
        c.log.push(Ev6::ParentRemoveA);
        c.log.push(Ev6::ParentRemoveB);
        if c.ec_present {
            c.log.push(Ev6::EcEvent);
        }
        if c.base_present && c.base_type == 0x23 {
            c.log.push(Ev6::ParentRemoveC);
            if c.ec_present {
                c.log.push(Ev6::EcEventB);
            }
        }
        if !c.h_present {
            return;
        }
        if !c.base_present {
            return;
        }
        if c.base_is_54 {
            if !c.val_present {
                return;
            }
            c.log.push(Ev6::HSet);
            return;
        }
        if c.base_is_50 {
            if !c.s_present {
                return;
            }
            if c.other_present {
                if c.q_present {
                    c.log.push(Ev6::QEvent);
                } else {
                    c.log.push(Ev6::HSetS);
                }
            } else {
                c.log.push(Ev6::HSetS);
            }
            return;
        }
        if c.base_is_58 {
            if !c.k_present {
                return;
            }
            for i in 0..2 {
                let d = c.d_items.get(i).copied().flatten();
                match d {
                    Some(g) => {
                        if g {
                            c.log.push(Ev6::AppendK);
                            if i == 0 {
                                c.k_fc = 0;
                            } else {
                                c.k_100 = 0;
                            }
                        }
                    }
                    None => {
                        c.log.push(Ev6::HSetK);
                    }
                }
            }
        }
    }
}

// ================= disable_ref =================

pub struct Child1 {
    pub pred510: bool,
    pub pred550: bool,
    pub flags: u32,
    pub sub: Option<Box<DisCtx>>,
}

#[derive(Clone, Copy)]
pub struct Node2 {
    pub item: usize,
    pub pred: bool,
}

pub struct DisCtx {
    pub flags: u32,
    pub is_player_ref: bool,
    pub linked: Option<Box<DisCtx>>,
    pub base_is_98: bool,
    pub base_is_9c: bool,
    pub can_process: bool,
    pub process_present: bool,
    pub is_actor: bool,
    pub global_counter: i32,
    pub cell_present: bool,
    pub pred_be0: bool,
    pub has2e8: bool,
    pub level_value: i32,
    pub process_has228: bool,
    pub special79: bool,
    pub owner_present: bool,
    pub owner_value: u32,
    pub base_flag6: bool,
    pub loaded_present: bool,
    pub loaded_flags: u32,
    pub children1: Vec<Child1>,
    pub children2: Vec<Node2>,
    pub log: Vec<Ev6>,
}

pub fn disable_ref(c: &mut DisCtx) {
    if (c.flags >> 11) & 1 == 1 || c.is_player_ref {
        return;
    }
    c.log.push(Ev6::SelfReset);
    if let Some(mut linked) = c.linked.take() {
        if !c.base_is_98 && !c.base_is_9c {
            disable_ref(&mut linked);
        }
        c.linked = Some(linked);
    }
    c.log.push(Ev6::Cleanup);
    c.log.push(Ev6::SetC8);
    c.log.push(Ev6::SetField1);
    if c.can_process && c.process_present {
        if c.is_actor {
            c.log.push(Ev6::ActorInit);
            c.log.push(Ev6::ComponentInit);
            if c.global_counter > 0 {
                c.log.push(Ev6::GlobalEvent);
            }
            c.log.push(Ev6::PlayerLinkA);
            c.log.push(Ev6::PlayerLinkB);
            c.log.push(Ev6::ProcListAdd);
            if c.cell_present && c.pred_be0 {
                c.log.push(Ev6::CellEvent);
            }
            if c.has2e8 {
                c.log.push(Ev6::ActorEvent);
            }
        }
        c.log.push(Ev6::Reset2FC);
        c.log.push(Ev6::ProcListLevel(c.level_value));
        if c.is_actor || (c.flags & 0x40000) != 0 {
            c.log.push(Ev6::ProcListFlag0);
        }
        if c.process_present && c.process_has228 {
            if c.is_actor {
                c.log.push(Ev6::Reset288);
                c.log.push(Ev6::ClearField0);
            } else if c.special79 {
                c.log.push(Ev6::Reset288);
            }
        }
        if c.is_actor {
            c.flags &= !0x100000;
            c.log.push(Ev6::ClearFlags(0x100000));
            c.flags &= !0x200000;
            c.log.push(Ev6::ClearFlags(0x200000));
        }
        if c.process_present {
            if c.owner_present {
                if c.is_actor {
                    c.log.push(Ev6::SelfEvent2);
                } else {
                    c.log.push(Ev6::OwnerSet(c.owner_value));
                }
            }
            c.log.push(Ev6::DeleteProcess);
            c.process_present = false;
        }
    }
    if (c.base_flag6) {
        c.log.push(Ev6::WorldCleanup);
    }
    if c.loaded_present {
        c.loaded_flags &= !1;
    }
    c.log.push(Ev6::PlayerRemove);
    for i in 0..c.children1.len() {
        if c.children1[i].pred510 {
            if c.children1[i].pred550 {
                c.children1[i].flags |= 0x8000000;
                c.log.push(Ev6::ChildSetFlag(i));
            }
            c.log.push(Ev6::ChildRefresh(i));
        } else if let Some(sub) = &mut c.children1[i].sub {
            disable_ref(sub);
        }
    }
    // children2: head node persists; RemoveHead adopts next node's item.
    {
        let nodes = c.children2.clone();
        if !nodes.is_empty() {
            let mut head_item: Option<usize> = Some(nodes[0].item);
            let head_pred = nodes[0].pred;
            let mut head_next: Option<usize> = if nodes.len() > 1 { Some(1) } else { None };
            while let Some(item) = head_item {
                if head_pred {
                    break;
                }
                c.log.push(Ev6::ChildLinkClear(item));
                c.log.push(Ev6::ChildSetC4(item));
                c.log.push(Ev6::ChildSetC8(item));
                c.log.push(Ev6::ChildReset(item));
                match head_next {
                    Some(nidx) => {
                        head_item = Some(nodes[nidx].item);
                        head_next = if nidx + 1 < nodes.len() { Some(nidx + 1) } else { None };
                    }
                    None => head_item = None,
                }
            }
        }
    }
    c.log.push(Ev6::SoundDisable);
    if c.is_actor {
        c.log.push(Ev6::ActorCleanup);
    }
}
