// m12: load_ref (0x004f19a0) -- split from m01 for the 400-line module cap.
use crate::reatk_b1_e0000e::m01::Ev;

// ================= load_ref =================

#[derive(Clone, Copy)]
pub struct RecordInfo {
    pub id: u32,
    pub version: u8,
    pub flags_word: u32,
}

pub struct LoadCtx {
    pub is_actor: bool,
    pub form_flags: u32,
    pub buffer_active: bool,
    pub block_header: u32,
    pub record: Option<RecordInfo>,
    pub version: u8,
    pub pos_start: u32,
    pub pos_end: u32,
    pub length: u16,
    pub base_type: u8,
    pub actor_state: bool,
    pub count_a: u16,
    pub count_b: u16,
    pub scale_read: f32,
    pub extra_has8: bool,
    pub has_light: bool,
    pub light: (u32, u32, f32),
    pub light_default: f32,
    pub scale: f32,
    pub log: Vec<Ev>,
}

pub fn load_ref(c: &mut LoadCtx, flags: u32, more: u32) {
    c.log.push(Ev::BaseLoad(flags, more));
    if !c.is_actor && (flags & 0x200000) != 0 {
        c.log.push(Ev::SetTrue);
    }
    let mut start: u32 = 0;
    let mut length: u16 = 0;
    if c.buffer_active {
        c.log.push(Ev::ReadHeader);
        if c.block_header != 0x424c4f4b {
            if c.record.is_some() {
                c.log.push(Ev::HeaderBadRec);
            } else {
                c.log.push(Ev::HeaderBadNoRec);
            }
        }
        start = c.pos_start;
        length = c.length;
        c.log.push(Ev::ReadLen);
    }
    if (flags & 1) != 0 && ((c.form_flags >> 11) & 1 == 1 || (c.form_flags >> 5) & 1 == 1) {
        c.log.push(Ev::Reset01);
    }
    if (flags & 0x20) != 0 {
        let container = match c.base_type {
            27 | 42 | 43 => true,
            _ => false,
        };
        if container {
            if c.is_actor && c.actor_state {
                c.log.push(Ev::ActorLoadCell);
            }
            c.log.push(Ev::ExtraClear);
            if c.is_actor {
                c.log.push(Ev::ActorPost);
            }
            c.log.push(Ev::AuxLoad);
        }
    }
    c.log.push(Ev::ExtraLoad1(flags | more));
    let extra_flags: u32 = if c.version < 0x43 { 0x10 } else { 0 };
    if (flags & extra_flags) != 0 || c.is_actor {
        c.log.push(Ev::ExtraLoad2(flags, more));
    }
    if (flags & 0x10000000) != 0 && !c.is_actor && c.count_a != 0 {
        c.log.push(Ev::LoadRefsA(c.count_a));
    }
    if (flags & 4) != 0 && c.count_b != 0 {
        c.log.push(Ev::LoadRefsB(c.count_b));
    }
    if c.version >= 0x43 && (flags & 0x10) != 0 {
        c.scale = c.scale_read;
        c.log.push(Ev::ApplyScale(c.scale_read));
    }
    if (flags & 0x400000) != 0 {
        if c.extra_has8 {
            c.log.push(Ev::ExtraRemove8);
        } else {
            c.log.push(Ev::ExtraAdd8);
        }
    }
    if (flags & 0x800000) != 0 {
        c.log.push(Ev::ExtraClearBig);
    }
    if c.has_light {
        c.light.2 = c.light_default;
        c.light.1 = 0;
        c.light.0 = 0;
    }
    if c.buffer_active {
        let end = c.pos_end;
        let limit = start + length as u32;
        if c.record.is_some() {
            if end > limit {
                c.log.push(Ev::OverrunRec(end - limit));
            } else if end < limit {
                c.log.push(Ev::UnderrunRec(limit - end));
            }
        } else if end > limit {
            c.log.push(Ev::OverrunNoRec(end - limit));
        } else if end < limit {
            c.log.push(Ev::UnderrunNoRec(limit - end));
        }
    }
}
