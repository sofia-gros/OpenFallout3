//! Group 7 drafts: cell teardown, remap copy, node reset, door collection.

#[derive(Default)]
pub struct TeardownState {
    pub flag14: bool,
    pub has_48: bool,
    pub has_60: bool,
    pub item: bool,
    pub gs_byte: bool,
    pub flags24: u32,
    pub has_c0: bool,
    pub is_g1: bool,
    pub is_g2: bool,
}

/// 0x004e2fc0: destructor body. The flag-14 block, the game-state gate for
/// the c0 call, and the two global clearings follow the canon order; the
/// union at 0x44 is freed the same way on both arms.
pub fn teardown(st: &mut TeardownState, log: &mut Vec<String>) {
    log.push("d51c0".to_string());
    if !st.flag14 {
        log.push("deac0".to_string());
        if st.has_48 {
            log.push("destroy48".to_string());
            st.has_48 = false;
        }
        if st.has_60 {
            log.push("call60".to_string());
            log.push("free60".to_string());
            st.has_60 = false;
        }
        if st.item {
            log.push("item_call".to_string());
            log.push("item_destroy".to_string());
        }
    }
    if !st.gs_byte && (st.flags24 & 1) == 0 && st.has_c0 {
        log.push("c0_call".to_string());
    }
    log.push("e0b30".to_string());
    if st.is_g1 {
        log.push("g1_clear".to_string());
    }
    if st.is_g2 {
        log.push("g2_clear".to_string());
    }
    log.push("list_clear".to_string());
    log.push("free44".to_string());
}

pub type Vec3 = (f32, f32, f32);

#[derive(Clone, Copy, PartialEq)]
pub enum RawMap {
    NotFound,
    FoundNull,
    FoundNoCast,
    Cast(i32),
}

pub struct TeleportIn {
    pub dest_form: Option<i32>,
    pub rotation: Vec3,
    pub offset_pos: Vec3,
    pub src_pos: Vec3,
    pub dest_pos: Vec3,
}

pub struct RemapInput {
    pub map_present: bool,
    pub copy: Option<i32>,
    pub parent_src: Option<i32>,
    pub flag510: bool,
    pub link_src: Option<i32>,
    pub target_src: Option<i32>,
    pub pair_old: [Option<i32>; 2],
    pub quad_src: [Option<i32>; 4],
    pub weighted: Vec<(i32, f32)>,
    pub cb10: bool,
    pub linked: Vec<(i32, Vec3, Vec3)>,
    pub last_src: Option<i32>,
    pub teleport: Option<TeleportIn>,
}

/// 0x004f0890: rebuild a reference's extra data through the form remap.
/// Every map operation is a seam; event order follows the canon trace,
/// including the pair loop's fall back to the old form when unmapped.
pub fn remap_copy(
    inp: &RemapInput,
    remap: &dyn Fn(i32) -> Option<i32>,
    raw_map: &dyn Fn(i32) -> RawMap,
    lookup: &dyn Fn(i32) -> Option<i32>,
    log: &mut Vec<String>,
) {
    if !inp.map_present {
        return;
    }
    if inp.copy.is_none() {
        return;
    }
    let remap_opt = |t: Option<i32>| -> Option<i32> { t.and_then(|v| remap(v)) };
    if let Some(parent) = remap_opt(inp.parent_src) {
        log.push(format!("set_parent:{}", parent));
        log.push(format!("copy_flag:{}", inp.flag510 as u8));
        log.push("parent_notify".to_string());
    }
    if let Some(link) = remap_opt(inp.link_src) {
        log.push(format!("set_link:{}", link));
    }
    if let Some(target) = remap_opt(inp.target_src) {
        log.push(format!("set_target:{}", target));
        log.push("target_notify".to_string());
    }
    for i in 0..2 {
        if let Some(old) = inp.pair_old[i] {
            match raw_map(old) {
                RawMap::Cast(mapped) => {
                    log.push(format!("set_pair:{}:{}", i, mapped));
                }
                RawMap::FoundNull | RawMap::NotFound => {
                    log.push(format!("set_pair:{}:{}", i, old));
                }
                RawMap::FoundNoCast => {}
            }
        }
    }
    for i in 0..4 {
        if let Some(mapped) = remap_opt(inp.quad_src[i]) {
            log.push(format!("set_quad:{}:{}", mapped, i));
        }
    }
    let mut changed = false;
    for (token, weight) in &inp.weighted {
        if let Some(mapped) = lookup(*token) {
            log.push(format!("w_add:{}", mapped));
            log.push(format!("w_weight:{}:{}", mapped, weight));
            changed = true;
            log.push(format!("w_notify:{}", mapped));
        }
    }
    if changed {
        log.push(format!("set_cb30:{}", inp.cb10));
    }
    for (token, _first, _second) in &inp.linked {
        if let Some(mapped) = lookup(*token) {
            log.push(format!("l_add:{}", mapped));
        }
    }
    if let Some(last) = remap_opt(inp.last_src) {
        log.push(format!("set_last:{}", last));
    }
    if let Some(tele) = &inp.teleport {
        if let Some(dest_form) = tele.dest_form {
            if let RawMap::Cast(dest) = raw_map(dest_form) {
                log.push(format!("tele_dest:{}", dest));
                let offset = (
                    tele.offset_pos.0 - tele.src_pos.0,
                    tele.offset_pos.1 - tele.src_pos.1,
                    tele.offset_pos.2 - tele.src_pos.2,
                );
                let position = (
                    offset.0 + tele.dest_pos.0,
                    offset.1 + tele.dest_pos.1,
                    offset.2 + tele.dest_pos.2,
                );
                log.push(format!(
                    "tele_pos:{}:{}:{}",
                    position.0, position.1, position.2
                ));
                log.push(format!(
                    "tele_rot:{}:{}:{}",
                    tele.rotation.0, tele.rotation.1, tele.rotation.2
                ));
            }
        }
    }
}

pub struct NodeInfo {
    pub child: bool,
    pub handle: i32,
}

/// 0x004ed7a0: reset a scene node: flags, parameter 0x14, child value,
/// handle release, refresh.
pub fn reset_node(node: Option<NodeInfo>, log: &mut Vec<String>) {
    if let Some(n) = node {
        log.push("set_flags:1:0".to_string());
        log.push("set_param:20:0".to_string());
        if n.child {
            log.push("child_set:0".to_string());
        }
        log.push(format!("release:{}", n.handle));
        log.push("refresh".to_string());
    }
}

#[derive(Clone, Copy)]
pub struct CellRef {
    pub flags: u32,
    pub base_type: u8,
    pub base_is_global: bool,
    pub check: bool,
    pub pos: Vec3,
    pub token: i32,
}

/// 0x004e1bc0: collect door-type (0x1c) refs within the radius under the
/// cell lock. The radius is squared first; the distance test is strict.
pub fn collect_doors(
    refs: &[Option<CellRef>],
    pos: Vec3,
    radius_in: f32,
    out: Option<&mut Vec<i32>>,
    log: &mut Vec<String>,
) -> usize {
    let out = match out {
        Some(o) => o,
        None => return 0,
    };
    let radius = radius_in * radius_in;
    log.push("lock".to_string());
    for node in refs {
        if let Some(r) = node {
            if (r.flags & 0x820) == 0
                && r.base_type == 0x1c
                && !r.base_is_global
                && r.check
            {
                let d = (
                    pos.0 - r.pos.0,
                    pos.1 - r.pos.1,
                    pos.2 - r.pos.2,
                );
                let dist2 = d.0 * d.0 + d.1 * d.1 + d.2 * d.2;
                if dist2 < radius {
                    out.push(r.token);
                }
            }
        }
    }
    log.push("unlock".to_string());
    out.len()
}
