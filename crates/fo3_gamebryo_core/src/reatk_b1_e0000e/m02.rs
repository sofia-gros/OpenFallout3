// m02: reset_sequences (0x004eaeb0), ensure_body (0x004e2bd0)
// Trace-faithful drafts; unidentified callees/globals are named seams.

#[derive(Clone, PartialEq, Debug)]
pub enum Ev2 {
    ResetModel,
    PostReset,
    OwnerDetach,
    AudioSync,
    SeqProcess(usize),
    MgrUpdate0,
    ManagerActive(bool),
    SeqActivate(usize),
    SeqSetOffset(usize),
    ObjUpdate(f32),
    IdleActivate,
    IdleSetOffset,
    SpecialActivate,
    SpecialSetOffset,
    // ensure_body
    CtxPush(u32),
    CtxPop,
    CfgInit(f32),
    CreateBody,
    QueryBody,
    AttachA,
    AttachB,
    AttachC(f32),
    GetWorld,
    WorldInit,
    AttachD,
    CreateSingleton,
    SinkRegister(bool),
    ComputeVec,
    BodySetVec,
    BodySetFlag(bool),
    StoreHandle,
    Activate,
    CreateSecondary,
}

#[derive(Clone, Copy)]
pub struct Seq {
    pub present: bool,
    pub state: i32,
    pub last_scaled: f32,
}

pub struct SeqCtx {
    pub has_3d: bool,
    pub extra_name_matches: bool,
    pub has_controllers: bool,
    pub manager_found: bool,
    pub named_seq_found: bool,
    pub named_seq_state: i32,
    pub ni_flag: bool,
    pub has_owner: bool,
    pub owner_attached: bool,
    pub sequences: Vec<Seq>,
    pub idle: Option<Seq>,
    pub special: Option<Seq>,
    pub manager2_found: bool,
    pub mgr_flags: u16,
    pub seq_offset: f32,
    pub log: Vec<Ev2>,
}

fn set_active(c: &mut SeqCtx, b: bool) {
    if b {
        c.mgr_flags |= 8;
    } else {
        c.mgr_flags &= !8u16;
    }
    c.log.push(Ev2::ManagerActive(b));
}

pub fn reset_sequences(c: &mut SeqCtx) {
    let mut reset = false;
    if c.has_3d {
        let mut do_reset = false;
        if c.extra_name_matches {
            do_reset = true;
        }
        if !do_reset && c.has_controllers && c.manager_found {
            if c.named_seq_found && c.named_seq_state != 0 {
                do_reset = true;
            }
        }
        if !do_reset && c.ni_flag {
            do_reset = true;
        }
        if do_reset {
            reset = true;
            c.log.push(Ev2::ResetModel);
            c.log.push(Ev2::PostReset);
            if c.has_owner && c.owner_attached {
                c.log.push(Ev2::OwnerDetach);
            }
        }
    }
    if c.has_3d {
        if c.has_controllers && c.manager_found {
            for i in 0..c.sequences.len() {
                let s = c.sequences[i];
                if s.present && s.state != 0 {
                    c.log.push(Ev2::SeqProcess(i));
                }
            }
            c.log.push(Ev2::MgrUpdate0);
            set_active(c, true);
            if let Some(first) = c.sequences.first().copied() {
                if first.present {
                    c.log.push(Ev2::SeqActivate(0));
                    c.log.push(Ev2::SeqSetOffset(0));
                    c.log.push(Ev2::ObjUpdate(first.last_scaled));
                }
            }
            c.log.push(Ev2::MgrUpdate0);
            set_active(c, false);
            if c.idle.is_some() || c.special.is_some() {
                set_active(c, true);
                if let Some(idle) = c.idle {
                    if idle.state == 0 {
                        c.log.push(Ev2::IdleActivate);
                    }
                    c.log.push(Ev2::IdleSetOffset);
                    c.log.push(Ev2::ObjUpdate(idle.last_scaled));
                }
                if let Some(sp) = c.special {
                    if sp.state == 0 {
                        c.log.push(Ev2::SpecialActivate);
                    }
                    c.log.push(Ev2::SpecialSetOffset);
                    c.log.push(Ev2::ObjUpdate(sp.last_scaled));
                }
            }
        }
        if c.manager2_found {
            c.log.push(Ev2::MgrUpdate0);
        }
    }
    if reset && c.has_3d {
        c.log.push(Ev2::AudioSync);
    }
}

// ================= ensure_body =================

pub struct BodyCtx {
    pub flags: u32,
    pub handle_body: bool,
    pub secondary_present: bool,
    pub world_present: bool,
    pub sink_present: bool,
    pub c_value: f32,
    pub const_a: f32,
    pub const_b: f32,
    pub global_b1: bool,
    pub global_b2: bool,
    pub body_enabled: bool,
    pub log: Vec<Ev2>,
}

pub fn ensure_body(c: &mut BodyCtx) {
    let mut body = if (c.flags & 1) != 0 { c.handle_body } else { true };
    if (c.flags & 1) != 0 && !body {
        c.log.push(Ev2::CtxPush(16));
        // Config field writes f10=0, f14=0, f18=const_a, f1c=0 are plain state.
        c.log.push(Ev2::CfgInit(c.const_b));
        // cfg.f50 = 1 (plain state)
        c.log.push(Ev2::CreateBody);
        body = true;
        c.log.push(Ev2::QueryBody);
        c.log.push(Ev2::AttachA);
        c.log.push(Ev2::AttachB);
        if (c.flags & 2) != 0 {
            c.log.push(Ev2::AttachC(c.c_value));
        }
        c.log.push(Ev2::GetWorld);
        if c.world_present {
            c.log.push(Ev2::WorldInit);
        }
        c.log.push(Ev2::AttachD);
        if !c.sink_present {
            c.log.push(Ev2::CreateSingleton);
            c.sink_present = true;
        }
        c.log.push(Ev2::SinkRegister(body));
        c.log.push(Ev2::ComputeVec);
        c.log.push(Ev2::BodySetVec);
        c.log.push(Ev2::BodySetFlag(c.global_b1));
        c.log.push(Ev2::StoreHandle);
        c.handle_body = true;
        c.log.push(Ev2::QueryBody);
        c.log.push(Ev2::Activate);
        c.body_enabled = !c.global_b2;
        c.log.push(Ev2::CtxPop);
    }
    if !c.secondary_present {
        c.log.push(Ev2::CtxPush(16));
        c.log.push(Ev2::CreateSecondary);
        c.secondary_present = true;
        c.log.push(Ev2::CtxPop);
    }
}
