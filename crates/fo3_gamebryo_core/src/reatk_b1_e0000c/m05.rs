//! Group 5 drafts: owner refresh, mode application, midpoint, furniture
//! marker, argument application, sequence refresh, activation, busy check,
//! container add, parameter application.

#[derive(Default)]
pub struct RefreshState {
    pub flags08: u32,
    pub base_container: bool,
    pub record: Option<RecordSource>,
    pub is_actor: bool,
}

#[derive(Clone, Copy, PartialEq)]
pub enum RecordSource {
    Cached,
    Process,
}

/// 0x004e9b30: optional inventory refresh (bit 0x20 + container base), then
/// the record (thread-cached or via the process) gets position/rotation and
/// two calls; actors forward to the extra list; bit 0x200000 is cleared last.
pub fn refresh_owner(st: &mut RefreshState, a1: u32, a2: u32, log: &mut Vec<String>) {
    if a1 & 0x20 != 0 && st.base_container {
        log.push("inv_refresh".to_string());
    }
    if st.record.is_some() {
        log.push("set_pos".to_string());
        log.push("set_rot".to_string());
        log.push("record_call:1:0".to_string());
        log.push("record_update:0".to_string());
    }
    if st.is_actor {
        log.push(format!("extra_apply:{}:{}", a1, a2));
    }
    st.flags08 &= !0x200000;
}

#[derive(Clone, Copy)]
pub struct ObjFlags {
    pub flags: u32,
}

pub struct ModeInput {
    pub flags: u32,
    pub base_container: bool,
    pub obj: Option<ObjFlags>,
    pub obj_check: bool,
    pub vf100: bool,
}

/// 0x004e9a40: the extra object drives a flag call (inverted when its check
/// passes), then the mode gates, the container refresh, and the extra apply.
pub fn apply_mode(inp: &ModeInput, mode: u32, arg: i32, log: &mut Vec<String>) {
    if let Some(o) = &inp.obj {
        let bit = (o.flags >> 11) & 1 != 0;
        if inp.obj_check {
            log.push(format!("set_flag:{}", !bit));
        } else {
            log.push(format!("set_flag:{}", bit));
        }
    }
    let bit11 = (inp.flags >> 11) & 1 != 0;
    let bit5 = (inp.flags >> 5) & 1 != 0;
    if ((mode & 1 != 0) || inp.obj.is_some()) && (bit11 || bit5) {
        log.push("vf1cc:0:1".to_string());
    }
    if mode & 0x20 != 0 && inp.base_container {
        log.push("inv_call".to_string());
    }
    log.push("vf0fc".to_string());
    if inp.vf100 {
        log.push(format!("extra_apply:{}:{}", mode, arg));
    }
}

/// 0x004e8ad0: midpoint of the two slot points plus the third slot point.
/// Slot call order is 119, then 118, then 125; the halving is done in
/// double precision and truncated to float, as in the canon body.
pub fn midpoint(
    p119: (f32, f32, f32),
    p118: (f32, f32, f32),
    p125: (f32, f32, f32),
) -> (f32, f32, f32) {
    let sum = (p118.0 + p119.0, p118.1 + p119.1, p118.2 + p119.2);
    let half = (
        (sum.0 as f64 * 0.5) as f32,
        (sum.1 as f64 * 0.5) as f32,
        (sum.2 as f64 * 0.5) as f32,
    );
    (p125.0 + half.0, p125.1 + half.1, p125.2 + half.2)
}

#[derive(Clone, Copy)]
pub struct Marker {
    pub position: (f32, f32, f32),
    pub heading: u16,
    pub flags: u16,
}

pub struct MarkerDataSet {
    pub markers: Vec<Marker>,
}

#[derive(Default)]
pub struct MarkerOut {
    pub position: (f32, f32, f32),
    pub heading: u16,
    pub flags: u16,
    pub applied_angle: f32,
}

/// 0x004ec140: furniture (type 0x27) marker copy-out with the world
/// transform seam applied to the position and the heading converted by the
/// seam constant and offset by rotation Z.
pub fn furniture_marker(
    base_type: Option<u8>,
    node_present: bool,
    data: Option<&MarkerDataSet>,
    index: usize,
    transformed_pos: (f32, f32, f32),
    rotation_z: f32,
    heading_divisor: f64,
    out: &mut MarkerOut,
    log: &mut Vec<String>,
) -> bool {
    let mut result = false;
    if base_type == Some(0x27) && node_present {
        if let Some(data) = data {
            if data.markers.len() > index {
                let m = data.markers[index];
                out.position = m.position;
                out.heading = m.heading;
                out.flags = m.flags;
                result = true;
                log.push("transform".to_string());
                out.position = transformed_pos;
                let heading = (m.heading as f64 / heading_divisor) as f32;
                let heading = heading + rotation_z;
                out.applied_angle = heading;
                log.push(format!("apply_heading:{}", heading));
            }
        }
    }
    result
}

pub struct ArgInput {
    pub arg_flags: u32,
    pub is_player: bool,
    pub mgr_check: bool,
    pub bit8: bool,
    pub has_unk3c: bool,
    pub byte26: u8,
    pub mgr_flag1: bool,
    pub unk08: u32,
    pub vf116: bool,
}

/// 0x004ea9b0: apply a change argument. The player predicate is queried
/// twice (mask selection, then the bit-23 gate), as in the canon trace.
pub fn apply_arg(inp: &ArgInput, log: &mut Vec<String>) {
    log.push("apply_arg".to_string());
    let mask: u32 = if inp.is_player { 0xa4061840 } else { 0xa4021c40 };
    if inp.arg_flags & mask != 0 {
        log.push("extra_apply".to_string());
    }
    let bit23 = (inp.arg_flags >> 23) & 1 != 0;
    let bit26 = (inp.arg_flags >> 26) & 1 != 0;
    if !inp.is_player && bit23 {
        let set = if inp.mgr_check { !inp.bit8 } else { inp.bit8 };
        if set {
            log.push("set80c0:4".to_string());
            log.push("notify".to_string());
            log.push("r6670".to_string());
        } else {
            log.push("set8050:4".to_string());
            log.push("notify".to_string());
            log.push("r6560".to_string());
        }
    }
    if inp.has_unk3c && bit26 {
        log.push("unk3c_call".to_string());
    }
    if !inp.mgr_flag1 {
        if inp.unk08 & 0x820 != 0 {
            log.push("vf115:0:0".to_string());
            return;
        }
        if !inp.vf116 {
            if inp.has_unk3c && inp.byte26 == 6 {
                log.push("g_get".to_string());
                log.push("g_set".to_string());
            }
        }
    }
}

pub struct CellInfo {
    pub world: bool,
}

pub struct SeqRefInput {
    pub base_type: u8,
    pub name: String,
    pub target_name: String,
    pub cell: Option<CellInfo>,
    pub check: bool,
}

/// 0x004f25d0: only types 0x15/0x1c with the matching sequence name (case
/// insensitive) and a worlded cell refresh; then mark changed with 4.
pub fn refresh_sequence(inp: &SeqRefInput, log: &mut Vec<String>) {
    if inp.base_type != 0x15 && inp.base_type != 0x1c {
        return;
    }
    if !inp.name.eq_ignore_ascii_case(&inp.target_name) {
        return;
    }
    let cell = match &inp.cell {
        Some(c) => c,
        None => return,
    };
    if !cell.world {
        return;
    }
    log.push("call7ab0".to_string());
    if inp.check {
        log.push("mgr_call".to_string());
    } else {
        log.push("call7b90".to_string());
    }
    log.push("mark:4".to_string());
}

pub use crate::reatk_b1_e0000c::m05b::*;
