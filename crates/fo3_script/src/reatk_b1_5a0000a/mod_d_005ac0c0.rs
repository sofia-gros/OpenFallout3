//! Group D drafts: 0x005ac0c0, 0x005a0330, 0x005bf8e0.
use crate::mod_a::Point3;

// ---------- 0x005ac0c0 ----------
pub const TAG_SCDA: u32 = 0x4144_4353;
pub const TAG_INAM: u32 = 0x4D41_4E49;
pub const TAG_TNAM: u32 = 0x4D41_4E54;
pub const TAG_SCRO: u32 = 0x4F52_4353;
pub const TAG_SCRV: u32 = 0x5652_4353;
pub const TAG_SCHR: u32 = 0x5248_4353;
pub const TAG_SLSD: u32 = 0x4453_4C53;
pub const TAG_SCVR: u32 = 0x5256_4353;

#[derive(Default, PartialEq, Debug)]
pub struct ScriptState {
    pub form_id: u32,
    pub target: u32,
    pub data_present: bool,
    pub compiled: bool,
    pub refs: Vec<(u32, u32)>, // (form_id, variable)
    pub vars: Vec<String>,
    pub header_read: bool,
}

pub enum Chunk {
    Scda(Vec<u8>),
    Inam(u32),
    Tnam(u32),
    Scro(u32),
    Scrv(u32),
    Schr { convert_endian: bool },
    SlsdScvr { nested_is_slsd: bool, new_var: Option<String>, name: Option<String> },
    Other,
}

pub fn load_script_chunks(chunks: &[Chunk], events: &mut Vec<String>) -> ScriptState {
    let mut st = ScriptState { data_present: true, ..Default::default() };
    events.push("create_data".into());
    let mut pending_var: Option<usize> = None;
    for chunk in chunks {
        match chunk {
            Chunk::Scda(bytes) => {
                st.compiled = true;
                events.push(format!("set_compiled:{}", bytes.len()));
            }
            Chunk::Inam(v) => st.form_id = *v,
            Chunk::Tnam(v) => {
                st.target = *v;
                events.push("set_flag:0".into());
                if !st.compiled {
                    st.data_present = false;
                    events.push("drop_data".into());
                }
                return st;
            }
            Chunk::Scro(v) => st.refs.push((*v, 0)),
            Chunk::Scrv(v) => st.refs.push((0, *v)),
            Chunk::Schr { convert_endian } => {
                st.header_read = true;
                if *convert_endian {
                    events.push("endian_swap".into());
                }
            }
            Chunk::SlsdScvr { nested_is_slsd, new_var, name } => {
                if *nested_is_slsd {
                    if let Some(n) = new_var {
                        st.vars.push(n.clone());
                        pending_var = Some(st.vars.len() - 1);
                        events.push("var_load".into());
                    }
                } else if let Some(idx) = pending_var {
                    if let Some(n) = name {
                        st.vars[idx] = n.clone();
                    }
                }
            }
            Chunk::Other => {}
        }
        events.push("advance".into());
    }
    st
}

