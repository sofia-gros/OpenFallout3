//! g1b: 005423d0 (body-part chunk load), 0055dbc0 (quest record load).
use crate::common::*;

pub struct BodyPartIn {
    pub file_present: bool,
    pub version: u32,
    pub endian: bool,
    /// data fields in canon check order: [0x50, 0x28, 0x18]
    pub data: [f32; 3],
    pub stream: ChunkStream,
}

/// Returns (result, trace, adjusted data fields).
pub fn bodypart_load(mut inp: BodyPartIn) -> (bool, Trace, [f32; 3]) {
    let mut t = Vec::new();
    let mut data = inp.data;
    if !inp.file_present {
        return (false, t, data);
    }
    let s = &mut inp.stream;
    // optional BPTN
    if s.cur_id() == 0x4e545042 {
        ev(&mut t, "name:part".into());
        if !s.advance() {
            return (false, t, data);
        }
    }
    // optional PNAM (ragdoll model)
    if s.cur_id() == 0x4d414e50 {
        ev(&mut t, "load:ragdoll".into());
        if !s.advance() {
            return (false, t, data);
        }
    }
    if s.cur_id() != 0x4e4e5042 {
        return (false, t, data);
    }
    ev(&mut t, "name:node".into());
    if !s.advance() {
        return (false, t, data);
    }
    if s.cur_id() != 0x544e5042 {
        return (false, t, data);
    }
    ev(&mut t, "name:target".into());
    if !s.advance() {
        return (false, t, data);
    }
    if s.cur_id() == 0x494e5042 {
        ev(&mut t, "name:vats".into());
        if !s.advance() {
            return (false, t, data);
        }
    }
    if s.cur_id() != 0x444e5042 {
        return (false, t, data);
    }
    if inp.endian {
        ev(&mut t, "endian:data".into());
    }
    ev(&mut t, "read:data:84".into());
    if inp.endian {
        ev(&mut t, "endian:data".into());
    }
    for f in data.iter_mut() {
        if *f == 0.0 {
            *f = 0.1;
        }
    }
    if !s.advance() {
        return (false, t, data);
    }
    if s.cur_id() != 0x314d414e {
        return (false, t, data);
    }
    if s.cur().map(|c| c.size).unwrap_or(0) > 0 {
        ev(&mut t, "model:path".into());
    }
    if inp.version < 3 {
        // MAN2
        if !s.advance() || s.cur_id() != 0x324d414e {
            return (inp.version < 2, t, data);
        }
        if s.cur().map(|c| c.size).unwrap_or(0) > 0 {
            ev(&mut t, "read:man2".into());
        }
        if !s.advance() || s.cur_id() != 0x334d414e {
            return (inp.version < 2, t, data);
        }
        if s.cur().map(|c| c.size).unwrap_or(0) > 0 {
            ev(&mut t, "read:man3".into());
        }
    }
    if !s.advance() || s.cur_id() != 0x344d414e {
        return (inp.version < 2, t, data);
    }
    if s.cur().map(|c| c.size).unwrap_or(0) > 0 {
        ev(&mut t, "name:gore".into());
    }
    if !s.advance() || s.cur_id() != 0x354d414e {
        return (true, t, data);
    }
    if s.cur().map(|c| c.size).unwrap_or(0) > 0 {
        ev(&mut t, "load:gore-model".into());
    }
    (true, t, data)
}

// ---------------- 0055dbc0 ----------------

pub struct QuestLoadIn {
    pub form_type: u8,
    pub endian: bool,
    pub stream: ChunkStream,
}

#[derive(Default)]
pub struct QuestLoadState {
    /// Canon itemIndex is unsigned char: it wraps 255 -> 0 in SetIndex order.
    pub item_index: u8,
    pub objectives: u32,
    pub stages: u32,
}

pub fn quest_load(mut inp: QuestLoadIn) -> (bool, Trace, QuestLoadState) {
    let mut t = Vec::new();
    let mut st = QuestLoadState::default();
    if inp.form_type != 0x47 {
        return (false, t, st);
    }
    ev(&mut t, "load:header".into());
    ev(&mut t, "init-state:0".into());
    let mut stage = false;
    let mut item = false;
    let mut target = false;
    let mut objective = false;
    let s = &mut inp.stream;
    loop {
        let id = s.cur_id();
        if id == 0 {
            break;
        }
        let mut consumed = false;
        match id {
            0x44494445 => ev(&mut t, "editor-id".into()),
            0x444e424f => ev(&mut t, "load:obnd".into()),
            0x49524353 => {
                ev(&mut t, "script:set".into());
                ev(&mut t, "script:init".into());
            }
            0x4c4c5546 => ev(&mut t, "load:fullname".into()),
            0x4e4f4349 => ev(&mut t, "load:icon".into()),
            0x41544144 => ev(&mut t, "read:data".into()),
            0x4a424f51 => {
                st.objectives += 1;
                objective = true;
                ev(&mut t, "objective:new".into());
            }
            0x41545351 => {
                stage = false;
                item = false;
                target = true;
                ev(&mut t, "target:new".into());
                if !objective {
                    st.objectives += 1;
                    objective = true;
                    ev(&mut t, "objective:new".into());
                }
                ev(&mut t, "target:add".into());
            }
            0x58444e49 => {
                stage = true;
                st.stages += 1;
                ev(&mut t, "stage:new".into());
            }
            0x54445351 => {
                if stage {
                    item = true;
                    ev(&mut t, format!("item:new:{}", st.item_index));
                    st.item_index = st.item_index.wrapping_add(1);
                }
                consumed = true;
            }
            0x41444353 | 0x44534c53 | 0x52564353 | 0x4f524353 | 0x52484353 | 0x56524353 => {
                if item {
                    ev(&mut t, "item:load".into());
                }
                // Canon `continue`s (skips the advance call) ONLY when an
                // item exists; with no item it falls through to the advance
                // call, which can break the loop.
                consumed = item;
            }
            0x4d414e43 => {
                if item {
                    ev(&mut t, "item-log".into());
                }
            }
            0x41445443 => {
                if item {
                    ev(&mut t, "cond:item".into());
                } else if target {
                    ev(&mut t, "cond:target".into());
                } else {
                    ev(&mut t, "cond:quest".into());
                }
            }
            _ => {}
        }
        if consumed {
            s.consume();
        } else if !s.advance() {
            break;
        }
    }
    if inp.endian {
        ev(&mut t, "endian:data".into());
    }
    (true, t, st)
}
