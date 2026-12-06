// m01: move_ref (0x004ee3e0), say_topic (0x004efec0), load_ref (0x004f19a0)
// Trace-faithful drafts. Unidentified callees/globals are named seams:
// return values arrive as Ctx fields, side effects are recorded as Ev events
// in exact call order.

// ================= move_ref =================

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct CellInfo {
    pub id: u32,
    pub interior: bool,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Ev {
    DisableCollision,
    EnableCollision,
    ExtraPre,
    ClearFlag0,
    ExtraTransfer,
    WorldRemove(u32),
    WorldAdd(u32),
    AddToCell(u32),
    RemoveFromCell(u32),
    QueueUpdate,
    Update0,
    SyncControllerPos,
    ProcessReset,
    QueueNotify,
    Notify,
    QueueLoad,
    Load3D,
    Unload,
    ProcessListsAdd,
    SetParentCell(Option<u32>),
    MarkChanged(u32),
    SaveForm,
    BgsSave,
    // say_topic
    SetDialogFlag,
    SetTargetPlayer,
    ClearUnk,
    ProcResetActor,
    ProcSay(u8),
    DlgAdvance,
    DlgSet(i32),
    CheckTopic(u32),
    SayLine(String),
    ProcSet0,
    PrepareTopic,
    RegisterDialog,
    PlayTopicSound,
    ReleaseHandle(u32),
    SetFlagTrue,
    ManagerUpdate,
    // load_ref
    BaseLoad(u32, u32),
    SetTrue,
    ReadHeader,
    HeaderBadRec,
    HeaderBadNoRec,
    ReadLen,
    Reset01,
    ActorLoadCell,
    ExtraClear,
    ActorPost,
    AuxLoad,
    ExtraLoad1(u32),
    ExtraLoad2(u32, u32),
    LoadRefsA(u16),
    LoadRefsB(u16),
    ApplyScale(f32),
    ExtraRemove8,
    ExtraAdd8,
    ExtraClearBig,
    OverrunRec(u32),
    UnderrunRec(u32),
    OverrunNoRec(u32),
    UnderrunNoRec(u32),
}

pub struct MoveCtx {
    pub node_present: bool,
    pub coll_present: bool,
    pub coll_active: bool,
    pub coll_flags: u16,
    pub dest: Option<CellInfo>,
    pub world: Option<u32>,
    pub old_world: Option<u32>,
    pub old_cell: Option<CellInfo>,
    pub test_flag0: bool,
    pub is_player: bool,
    pub is_actor: bool,
    pub extra_ptr: bool,
    pub listed: bool,
    pub queue_mode: bool,
    pub controller_present: bool,
    pub proc_level: Option<i32>,
    pub proc_ready: bool,
    pub target_state: u8,
    pub level_result: i32,
    pub is_player_ref: bool,
    pub player_can: bool,
    pub attach_dest: bool,
    pub attach_target: bool,
    pub attach_old: bool,
    pub pos: (f32, f32, f32),
    pub parent_cell: Option<u32>,
    pub lookup_found: bool,
    pub lookup_id: u32,
    pub log: Vec<Ev>,
}

pub fn move_ref(c: &mut MoveCtx) {
    let mut target: Option<u32> = None;
    let mut restore = false;
    if c.node_present && c.coll_present && c.coll_active {
        c.coll_flags &= !4u16;
        c.log.push(Ev::DisableCollision);
        restore = true;
    }
    let mut dest = c.dest;
    if let Some(d) = dest {
        if !d.interior {
            dest = None;
        }
    }
    if dest.is_some() || c.world.is_some() {
        let mut attached = false;
        let mut moved = false;
        let old_world = c.old_world;
        let old_cell = c.old_cell;
        if c.test_flag0 {
            c.log.push(Ev::ExtraPre);
            c.log.push(Ev::ClearFlag0);
        }
        if let Some(d) = dest {
            if old_cell.map(|o| o.id) != Some(d.id) {
                moved = true;
                if !c.is_player && !c.extra_ptr {
                    c.log.push(Ev::ExtraTransfer);
                }
                if let Some(ow) = old_world {
                    if c.listed {
                        c.log.push(Ev::WorldRemove(ow));
                    }
                }
                c.log.push(Ev::AddToCell(d.id));
                c.parent_cell = Some(d.id);
            } else {
                if c.queue_mode {
                    c.log.push(Ev::QueueUpdate);
                } else {
                    c.log.push(Ev::Update0);
                }
                if c.is_actor && c.controller_present {
                    c.log.push(Ev::SyncControllerPos);
                }
            }
            if c.attach_dest {
                attached = true;
            }
            target = Some(d.id);
        } else {
            let world = c.world.unwrap();
            if let Some(oc) = old_cell {
                if oc.interior {
                    moved = true;
                }
            }
            if old_world != Some(world) && !c.is_player && !c.extra_ptr {
                c.log.push(Ev::ExtraTransfer);
            }
            if c.listed && old_world != Some(world) {
                if let Some(ow) = old_world {
                    c.log.push(Ev::WorldRemove(ow));
                }
                c.log.push(Ev::WorldAdd(world));
            }
            let _cell_x = (c.pos.0.to_bits() as i32) >> 12;
            let _cell_y = (c.pos.1.to_bits() as i32) >> 12;
            let found = if c.lookup_found { Some(c.lookup_id) } else { None };
            if let Some(t) = found {
                target = Some(t);
                c.log.push(Ev::AddToCell(t));
                c.parent_cell = Some(t);
                if c.attach_target {
                    if old_world != Some(world) {
                        attached = true;
                        moved = true;
                        if c.is_player && c.proc_level.is_some() {
                            c.log.push(Ev::ProcessReset);
                        }
                    } else if moved && old_cell.is_some() && c.attach_old {
                        if c.queue_mode {
                            c.log.push(Ev::QueueUpdate);
                        } else {
                            c.log.push(Ev::Update0);
                        }
                    }
                }
            } else {
                if let Some(oc) = old_cell {
                    c.log.push(Ev::RemoveFromCell(oc.id));
                }
                if !c.is_player || !c.player_can {
                    c.log.push(Ev::Unload);
                }
            }
        }
        if c.is_actor && !attached {
            c.log.push(Ev::ProcessListsAdd);
            if target.is_none() && c.level_result == 3 && !c.listed {
                let oc = old_cell.map(|o| o.id);
                c.log.push(Ev::SetParentCell(oc));
                c.parent_cell = oc;
                c.log.push(Ev::MarkChanged(8));
                c.log.push(Ev::SaveForm);
                c.log.push(Ev::BgsSave);
                c.log.push(Ev::SetParentCell(None));
                c.parent_cell = None;
            }
        }
        if moved {
            if c.queue_mode {
                c.log.push(Ev::QueueNotify);
            } else {
                c.log.push(Ev::Notify);
            }
        }
        if attached {
            let mut load = false;
            if c.is_actor && c.node_present && c.target_state == 6 {
                if let Some(lv) = c.proc_level {
                    if (lv == 1 || lv == 0) && !c.proc_ready {
                        load = true;
                    }
                }
            }
            if load {
                if c.queue_mode {
                    c.log.push(Ev::QueueLoad);
                } else {
                    c.log.push(Ev::Load3D);
                }
            } else if c.queue_mode {
                c.log.push(Ev::QueueUpdate);
            } else {
                c.log.push(Ev::Update0);
            }
        }
        if c.parent_cell != old_cell.map(|o| o.id) && !c.listed && !c.is_player_ref {
            c.log.push(Ev::MarkChanged(8));
        }
    }
    if restore && c.node_present {
        c.coll_flags |= 0xc;
        c.log.push(Ev::EnableCollision);
    }
}

// ================= say_topic =================

pub struct SayCtx {
    pub is_actor_kind: bool,
    pub has_process: bool,
    pub blocked: bool,
    pub dialog_found: bool,
    pub v214: i32,
    pub proc_speaking: bool,
    pub proc_dialog_found: bool,
    pub response_text: String,
    pub subtitle_on: bool,
    pub name_text: String,
    pub model_present: bool,
    pub is_creature: bool,
    pub parent_model_present: bool,
    pub self_id: u32,
    pub saved_global: i32,
    pub arg2: u8,
    pub log: Vec<Ev>,
}

pub fn say_topic(c: &mut SayCtx) {
    let saved = c.saved_global;
    c.saved_global = 0x7fff_ffff;
    if c.is_actor_kind {
        if c.has_process && !c.blocked {
            let dlg = c.dialog_found;
            c.log.push(Ev::SetDialogFlag);
            c.log.push(Ev::SetTargetPlayer);
            if c.v214 == 0 && c.proc_speaking {
                c.log.push(Ev::ClearUnk);
                c.log.push(Ev::ProcResetActor);
            }
            c.log.push(Ev::ProcSay(c.arg2));
            if dlg {
                c.log.push(Ev::DlgAdvance);
                c.log.push(Ev::DlgSet(0));
                c.log.push(Ev::DlgSet(1));
                c.log.push(Ev::CheckTopic(0x40000));
            }
            if c.proc_speaking && c.proc_dialog_found {
                if c.subtitle_on {
                    c.log.push(Ev::SayLine(format!("'{}' :{}", c.name_text, c.response_text)));
                } else {
                    c.log.push(Ev::SayLine(c.response_text.clone()));
                }
                c.log.push(Ev::ProcSet0);
            }
        }
    } else if c.is_creature {
        if !c.model_present {
            let _parent_model = c.parent_model_present;
        } else {
            c.log.push(Ev::PrepareTopic);
            if c.dialog_found {
                c.log.push(Ev::RegisterDialog);
            }
            c.log.push(Ev::PlayTopicSound);
            c.log.push(Ev::ReleaseHandle(c.self_id));
        }
    }
    c.log.push(Ev::SetFlagTrue);
    c.saved_global = saved;
    c.log.push(Ev::ManagerUpdate);
}

pub use crate::reatk_b1_e0000e::m12::{load_ref, LoadCtx, RecordInfo};
