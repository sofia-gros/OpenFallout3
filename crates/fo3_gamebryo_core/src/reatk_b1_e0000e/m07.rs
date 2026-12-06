// m07: load_chunks (0x004f4350), copy_from (0x004f6b40)
// Trace-faithful drafts; unidentified callees/globals are named seams.

#[derive(Clone, PartialEq, Debug)]
pub enum Ev7 {
    ClearA,
    LoadHeader,
    SelfEvent,
    ExtraSetTrue,
    ExtraSetCell,
    SetEditor,
    LoadBounds,
    ExtraLoad,
    ReadScale(u32),
    RemapId(u32),
    ErrorBase,
    Mark(i32),
    Reset3D,
    TransformFix,
    ErrorUnknown,
    WarnPatrol,
    // copy_from
    ParentUnlink,
    SetListed(bool),
    CopyBase,
    NodeSetPos,
    NodeSetRot,
    NodeFlag,
    NodeUpdate,
    SrcCellAdd,
    MgrEvent5,
    SelfCellRemove,
    LinkReset,
    LinkClear,
    ChildUnlinkA,
    SelfEvent7810,
    ItemUnlink50(usize),
    ActivateLines0,
    ItemClearA0(usize),
    ItemClearB0(usize),
    ListAppend(i32),
    ItemLink0(usize),
    CopyExtra,
    ItemSetA1(usize),
    ItemSetB1(usize),
    ListInsert(i32),
    MgrNotify(i32),
    ItemLink1(usize),
    ChildLink,
    SelfEvent2840,
    ItemUnlink60(usize),
    Ed080,
    ApplyScale(f32),
    NotifyChange(i32, i32),
    CreateNode,
    AttachToCell,
    NodeSetScale(f32),
    AttachChild,
    BaseEvent,
    FlagEvent(i32, i32),
    NodeRefresh,
    SelfEventFb30,
    SelfEvent7540,
    OwnerSetListed,
    LinkSetSelf,
    OwnerClear,
    OwnerEvent,
    WarnEvent,
    ParentLink,
}

// ================= load_chunks =================

#[derive(Clone)]
pub struct Chunk {
    pub id: u32,
    pub advance_ok: bool,
    pub scale_val: u32,
    pub base_id: u32,
    pub bound_present: bool,
    pub pos: (f32, f32, f32),
    pub rot: (f32, f32, f32),
}

pub struct LoadChunksCtx {
    pub deleted: bool,
    pub cell_present: bool,
    pub sl_present: bool,
    pub tls_flag2: bool,
    pub base_present: bool,
    pub chunks: Vec<Chunk>,
    pub special: bool,
    pub sl_check: bool,
    pub handler_has_old: bool,
    pub patrol_present: bool,
    pub script_present: bool,
    pub script_info8: i32,
    pub script_text: bool,
    pub script_compiled: bool,
    pub scale: u32,
    pub position: (f32, f32, f32),
    pub rotation: (f32, f32, f32),
    pub log: Vec<Ev7>,
}

// Chunk IDs routed to the extra-data loader in the canon switch.
const EXTRA_CHUNKS: &[u32] = &[
    0x41505058, 0x42475258, 0x424c4758, 0x424d4c58, 0x434d4158, 0x434f4c58, 0x43524d58,
    0x44415258, 0x44455358, 0x44475258, 0x444f4c58, 0x444f5058, 0x44504158, 0x44524f58,
    0x44525058, 0x45535558, 0x47484358, 0x47525458, 0x49435058, 0x494d4558, 0x49525458,
    0x4b4e5258, 0x4b524d58, 0x4c444558, 0x4c455458, 0x4c4f5358, 0x4c535058, 0x4c545058,
    0x4d414e52, 0x4d434358, 0x4d434c58, 0x4d494358, 0x4d495458, 0x4d4c4358, 0x4d525058,
    0x4d545258, 0x4e535058, 0x4e574f58, 0x4e5a4558, 0x4f424d58, 0x4f445258, 0x4f4d4358,
    0x4f4f5258, 0x50424d58, 0x50434f58, 0x50444e58, 0x504c4358, 0x504c4858, 0x50534558,
    0x50564e58, 0x52424d58, 0x52434158, 0x52434458, 0x524b4c58, 0x524c4358, 0x524d5258,
    0x52504158, 0x52575058, 0x53414358, 0x53424958, 0x53445258, 0x53524858, 0x54434158,
    0x54454358, 0x544c4858, 0x544c5758, 0x544d4158, 0x544d4358, 0x544e4358, 0x54574358,
    0x57544c58,
];

pub fn load_chunks(c: &mut LoadChunksCtx) -> bool {
    c.log.push(Ev7::ClearA);
    c.log.push(Ev7::LoadHeader);
    c.log.push(Ev7::ClearA);
    if c.deleted {
        if !c.sl_present || !c.tls_flag2 {
            c.log.push(Ev7::SelfEvent);
        }
        c.log.push(Ev7::ExtraSetTrue);
        if c.cell_present {
            c.log.push(Ev7::ExtraSetCell);
        }
        return c.base_present;
    }
    let mut failed = false;
    let mut idx = 0usize;
    while idx < c.chunks.len() {
        let ch = c.chunks[idx].clone();
        idx += 1;
        let mut data_case = false;
        match ch.id {
            0x44494445 => c.log.push(Ev7::SetEditor),
            0x444e424f => c.log.push(Ev7::LoadBounds),
            0x4c435358 => {
                c.scale = ch.scale_val;
                c.log.push(Ev7::ReadScale(ch.scale_val));
            }
            0x454d414e => {
                c.log.push(Ev7::RemapId(ch.base_id));
                let mut replace = true;
                if c.base_present && c.sl_check && c.handler_has_old {
                    replace = false;
                }
                if replace {
                    c.base_present = ch.bound_present;
                    if !c.base_present {
                        c.log.push(Ev7::ErrorBase);
                        failed = true;
                    }
                }
            }
            0x524c4352 => {}
            0x4d414e4f => c.log.push(Ev7::Mark(8)),
            0x41544144 => data_case = true,
            id if EXTRA_CHUNKS.contains(&id) => c.log.push(Ev7::ExtraLoad),
            _ => {
                c.log.push(Ev7::ErrorUnknown);
                // canon reassigns chunkID to DATA (0x41544144): shared body runs
                data_case = true;
            }
        }
        if data_case && !failed {
            c.log.push(Ev7::Reset3D);
            if c.special {
                c.log.push(Ev7::TransformFix);
            }
            c.position = ch.pos;
            c.rotation = ch.rot;
        }
        if !ch.advance_ok {
            break;
        }
    }
    if c.patrol_present
        && c.script_present
        && c.script_info8 == 0
        && c.script_text
        && !c.script_compiled
    {
        c.log.push(Ev7::WarnPatrol);
    }
    c.base_present
}

pub use crate::reatk_b1_e0000e::m13::{copy_from, CopyCtx};
