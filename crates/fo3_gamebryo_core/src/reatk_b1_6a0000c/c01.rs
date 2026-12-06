//! Rows 0x006a0850, 0x006a1310, 0x006a1a10, 0x006a1e60.
//! Unidentified callees and globals are received as seams
//! (resolved values, closures, or event sinks); no values are invented.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NodeRef {
    pub id: i32,
    pub parent: Option<i32>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DetachState {
    pub flag_bit1: bool,
    pub sub_target: Option<i32>,
    pub value1c: f32,
    pub node: Option<NodeRef>,
    pub value58: i32,
}

/// 0x006a0850: reset first; when info flag bit1 is set, resolve the sub
/// target (or none), transform the stored value and apply it; then notify
/// with the held node and field 0x58; then detach the node from its
/// parent (when both exist) and drop the node reference.
pub fn detach_node(state: &mut DetachState, transform: impl Fn(f32) -> f32, mut event: impl FnMut(String)) {
    event("reset".to_string());
    if state.flag_bit1 {
        let target = state.sub_target.unwrap_or(0);
        let value = transform(state.value1c);
        event(format!("apply:{target}:{value}"));
    }
    let node_id = state.node.map(|n| n.id).unwrap_or(-1);
    event(format!("notify:{node_id}:{}", state.value58));
    if let Some(node) = state.node {
        if let Some(parent) = node.parent {
            event(format!("detach:{parent}:{}", node.id));
        }
        state.node = None;
    }
}

/// 0x006a1310: read a form reference, resolve it, read a flag byte and a
/// version word, in that order. Only when the resolved entry exists and
/// its stored version equals the read version: read one more word,
/// construct the result, load it with the buffer and return true.
/// Otherwise add one read word to the buffer cursor, log the read
/// values and return false.
pub fn load_form_entry(
    mut read_form: impl FnMut() -> Option<u32>,
    mut resolve: impl FnMut(u32) -> Option<Option<u32>>,
    mut read_flag: impl FnMut() -> bool,
    mut read_u32: impl FnMut() -> u32,
    mut event: impl FnMut(String),
) -> bool {
    let form_read = read_form();
    let form_id = form_read.unwrap_or(0);
    let entry = match form_read {
        Some(id) => resolve(id),
        None => None,
    };
    let flag = read_flag();
    let version = read_u32();
    if let Some(Some(entry_version)) = entry {
        if entry_version == version {
            let _ = read_u32();
            event("construct".to_string());
            event("load".to_string());
            return true;
        }
    }
    let skipped = read_u32();
    event(format!("skip:{skipped}"));
    event(format!("log:{form_id}:{flag}:{version}"));
    false
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PartEntry {
    pub has_next: bool,
    pub data: Option<u8>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SaveOwner {
    pub field04: i32,
    pub bytes10: [u8; 5],
    pub field1c: i32,
    pub field20: i32,
    pub first_id: Option<i32>,
    pub second_id: Option<i32>,
    pub third_id: Option<i32>,
    pub parts: Vec<PartEntry>,
    pub flags: u32,
}

/// 0x006a1a10: write fields in the original order (04, five bytes at
/// 0x10..0x14, 1c, 20), then three reference ids (0 when absent).
/// Version >= 0x2a: reserve a count byte, write each part's type byte
/// and save it (stopping at a node with neither next nor data), then
/// patch the count back. Version >= 0x48 writes flags as 4 bytes;
/// 0x41 <= version < 0x48 writes flags&1 as one byte.
pub fn save_owner(owner: &SaveOwner, version: u8, mut event: impl FnMut(String)) {
    event(format!("w4:{}", owner.field04));
    for byte in owner.bytes10 {
        event(format!("w1:{byte}"));
    }
    event(format!("w4:{}", owner.field1c));
    event(format!("w4:{}", owner.field20));
    event(format!("wid:{}", owner.first_id.unwrap_or(0)));
    event(format!("wid:{}", owner.second_id.unwrap_or(0)));
    event(format!("wid:{}", owner.third_id.unwrap_or(0)));
    if version >= 0x2a {
        event("w1:0".to_string());
        let mut count: u8 = 0;
        for part in &owner.parts {
            if !part.has_next && part.data.is_none() {
                break;
            }
            let kind = part.data.unwrap_or(0);
            event(format!("wtype:{kind}"));
            event(format!("save_part:{kind}"));
            count = count.wrapping_add(1);
        }
        event(format!("patch_count:{count}"));
    }
    if version >= 0x48 {
        event(format!("w4:{}", owner.flags));
    } else if version >= 0x41 {
        event(format!("w1:{}", owner.flags & 1));
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CbEntry {
    pub has_next: bool,
    pub data: Option<i32>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ResumeState {
    pub caster: Option<i32>,
    pub effect: Option<i32>,
    pub item: Option<i32>,
    pub callbacks: Vec<CbEntry>,
}

/// 0x006a1e60: resolve the caster (when present), remember the old
/// effect and resolve the effect (when present), remember the item and,
/// only when the old effect existed, replace the item through the cast
/// lookup. Version >= 42 resumes each callback in list order, stopping
/// at a node with neither next nor data.
pub fn resume_callbacks(
    state: &mut ResumeState,
    resolve_caster: impl Fn(i32) -> Option<i32>,
    resolve_effect: impl Fn(i32) -> Option<i32>,
    cast_lookup: impl Fn(i32) -> Option<i32>,
    version: u8,
    mut event: impl FnMut(String),
) {
    if let Some(caster) = state.caster {
        state.caster = resolve_caster(caster);
    }
    let previous = state.effect;
    if let Some(effect) = state.effect {
        state.effect = resolve_effect(effect);
    }
    let saved = state.item;
    if previous.is_some() {
        if let Some(item) = saved {
            state.item = cast_lookup(item);
        }
    }
    if version >= 42 {
        for node in &state.callbacks {
            if !node.has_next && node.data.is_none() {
                break;
            }
            if let Some(cb) = node.data {
                event(format!("resume:{cb}"));
            }
        }
    }
}
