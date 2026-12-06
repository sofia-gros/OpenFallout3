//! Group 9 drafts: load application, reference resolution, bound check,
//! animation update, render test, inventory refresh, item dispatch,
//! link-line attach, cell attach, sound tree update.

pub struct BufFlags {
    pub flags28: u32,
    pub flags2c: u32,
}

#[derive(Clone, Copy)]
pub struct StateInfo {
    pub u14: i32,
}

pub struct LoadInput {
    pub buf: BufFlags,
    pub flags08: u32,
    pub state: Option<StateInfo>,
    pub state_const: f32,
    pub is_actor: bool,
    pub extra_value: f32,
    pub checker: bool,
    pub process: Option<bool>,
    pub owner: bool,
    pub extra_bit8: bool,
}

/// 0x004f50a0: apply a load buffer. The actor predicate and the extra bit
/// are re-queried where the canon trace re-queries them (folded here to the
/// seam inputs, which are pure in the canon body).
pub fn load_apply(inp: &mut LoadInput, log: &mut Vec<String>) {
    log.push("apply_buf".to_string());
    if inp.state.is_some() {
        log.push(format!("state_f0c:{}", inp.state_const));
    }
    let is_actor = inp.is_actor;
    let f2c = inp.buf.flags2c;
    if !is_actor && (f2c >> 21) & 1 != 0 {
        log.push("set54050:0".to_string());
    }
    let changed = inp.extra_value != -1.0f32;
    let mask: u32 = if is_actor { 0xa4061840 } else { 0xa4021c40 };
    if f2c & mask != 0 {
        log.push("extra_apply".to_string());
    }
    if changed
        && (inp.flags08 >> 24) & 1 != 0
        && inp.state.map(|s| s.u14).unwrap_or(0) != 0
        && inp.checker
    {
        log.push("call3de0:0".to_string());
    }
    if (f2c >> 28) & 1 != 0 && !is_actor {
        log.push("call_eaeb0".to_string());
    }
    log.push("extra_e170".to_string());
    if f2c & 0x8000020 != 0 {
        if (inp.buf.flags28 >> 2) & 1 == 0 {
            if (f2c >> 5) & 1 != 0 {
                log.push("call2ef0:0".to_string());
            } else {
                log.push("call2ef0:1".to_string());
            }
        } else {
            log.push("vf208:0".to_string());
        }
    }
    if !is_actor {
        if (f2c >> 22) & 1 != 0 {
            if inp.extra_bit8 {
                log.push("extra_clear:8".to_string());
            } else {
                log.push("extra_set:8".to_string());
            }
        }
        log.push(format!("call_dc70:{}:1", inp.extra_bit8));
    }
    if let Some(check) = inp.process {
        if check && !is_actor {
            log.push("call_eef20:0".to_string());
        }
    }
    if inp.owner && (f2c >> 26) & 1 != 0 {
        log.push("owner_call".to_string());
    }
}

#[derive(Clone, Copy)]
pub struct EffectItemInfo {
    pub flag2: bool,
    pub av: i32,
    pub flag4: bool,
    pub magnitude: i32,
}

pub struct ResolveState2 {
    pub flag3: bool,
    pub sound_id: u32,
    pub spell_id: u32,
    pub spell_items: Vec<EffectItemInfo>,
    pub slots: [u32; 3],
    pub unk188: i32,
    pub unk18c: i32,
    pub resolved_sound: i32,
    pub resolved_spell: i32,
    pub resolved_slots: [i32; 3],
}

/// 0x004fe690: resolve sound / spell / water references through the remap
/// and lookup seams, harvest radiation and health magnitudes from the
/// spell's effect list, then enable the flag.
pub fn resolve_refs(
    st: &mut ResolveState2,
    remap: &dyn Fn(u32) -> u32,
    lookup: &dyn Fn(u32) -> i32,
    log: &mut Vec<String>,
) {
    if st.flag3 {
        return;
    }
    if st.sound_id != 0 {
        let id = remap(st.sound_id);
        st.resolved_sound = lookup(id);
        if st.resolved_sound == 0 {
            log.push(format!("err:sound:{}", id));
        }
    }
    if st.spell_id != 0 {
        let id = remap(st.spell_id);
        st.resolved_spell = lookup(id);
        if st.resolved_spell == 0 {
            log.push(format!("err:spell:{}", id));
        }
        if st.resolved_spell != 0 && !st.spell_items.is_empty() {
            let mut radiation = false;
            let mut health = false;
            for item in &st.spell_items {
                if radiation && health {
                    break;
                }
                if item.flag2 && item.av == 0x36 && item.flag4 {
                    radiation = true;
                    st.unk188 = item.magnitude;
                } else if item.flag2 && item.av == 0x10 && !item.flag4 {
                    health = true;
                    st.unk18c = item.magnitude;
                }
            }
        }
    }
    for i in 0..3 {
        let raw = st.slots[i];
        if raw != 0 {
            let id = remap(raw);
            st.resolved_slots[i] = lookup(id);
            if st.resolved_slots[i] == 0 {
                log.push(format!("err:water:{}", id));
            }
        }
    }
    log.push("set54240:1".to_string());
}

pub struct GeomInfo {
    pub lock_ok: bool,
    pub contains: Vec<bool>,
}

pub struct BoundObj {
    pub exact_skip: bool,
    pub geometry: Option<GeomInfo>,
    pub children: Option<Vec<BoundObj>>,
}

/// 0x004ec800: bound containment walk. Geometry nodes set the found flag,
/// lock the data, and test every vertex; node children recurse in order.
pub fn check_bounds(
    obj: &mut BoundObj,
    found: &mut bool,
    require_all: bool,
    log: &mut Vec<String>,
) -> bool {
    if obj.exact_skip {
        return *found;
    }
    if let Some(g) = &obj.geometry {
        *found = true;
        log.push("lock".to_string());
        if !g.lock_ok {
            return false;
        }
        for c in &g.contains {
            if !c && require_all {
                log.push("unlock".to_string());
                return false;
            }
        }
        log.push("unlock".to_string());
        if !require_all {
            return false;
        }
    }
    if let Some(children) = &mut obj.children {
        for child in children.iter_mut() {
            if !check_bounds(child, found, require_all, log) {
                return false;
            }
        }
    }
    *found
}

#[derive(Clone)]
pub struct SeqInfo {
    pub state: i32,
    pub name: String,
    pub check: bool,
}

#[derive(Clone)]
pub struct ManagerInfo {
    pub active: bool,
    pub sequences: Vec<Option<SeqInfo>>,
}

#[derive(Clone)]
pub struct Node3dInfo {
    pub manager: Option<ManagerInfo>,
}

#[derive(Clone, Copy)]
pub struct AnimNodeInfo {
    pub has_parent: bool,
}

pub struct AnimInput {
    pub deleted: bool,
    pub disabled: bool,
    pub base_type: u8,
    pub node3d: Option<Node3dInfo>,
    pub anim: Option<AnimNodeInfo>,
    pub global_mode: i32,
    pub is_global_ref: bool,
    pub vats_scale: f32,
    pub delta: f32,
}

/// 0x004f5430: per-frame animation update. Actor bases (0x2a/0x2b) skip the
/// sequence processing and go to the animation call; type 0x1e initialises
/// animation before falling into the shared sequence path.
pub fn update_animation(inp: &AnimInput, log: &mut Vec<String>) {
    let bdisabled = inp.disabled;
    if inp.deleted || bdisabled {
        return;
    }
    let mut bactor = false;
    match inp.base_type {
        0x2a | 0x2b => {
            bactor = true;
        }
        t => {
            if t == 0x1e {
                log.push("init_anim".to_string());
            }
            if let Some(n3d) = &inp.node3d {
                if let Some(mgr) = &n3d.manager {
                    if mgr.active {
                        let mut iactive = 0u32;
                        for seq in mgr.sequences.iter().flatten() {
                            if seq.state != 0 {
                                if seq.check {
                                    log.push(format!("refresh:{}", seq.name));
                                    log.push(format!("blend:{}:0", seq.name));
                                    log.push(format!("name_call:{}", seq.name));
                                    log.push(format!("call4e430:{}", seq.name));
                                } else {
                                    iactive += 1;
                                }
                            }
                        }
                        if iactive == 0 {
                            log.push("set_active:false".to_string());
                        }
                    }
                }
            }
        }
    }
    if bactor {
        if let Some(anim) = &inp.anim {
            if anim.has_parent {
                if inp.global_mode == 4 && inp.is_global_ref {
                    let d = inp.delta * inp.vats_scale;
                    log.push(format!("anim_call:{}:-1", d));
                } else {
                    log.push(format!("anim_call:{}:-1", inp.delta));
                }
            }
        }
    }
}

pub struct MeshInfo {
    pub centers: Vec<(f32, f32, f32)>,
}

#[derive(Clone, Copy)]
pub struct RenderRef {
    pub pos: (f32, f32, f32),
    pub bound_center: Option<(f32, f32, f32)>,
}

pub struct RenderInput {
    pub loaded: bool,
    pub all: bool,
    pub meshes: Option<Vec<MeshInfo>>,
    pub refs: Vec<Option<RenderRef>>,
    pub player_pos: (f32, f32, f32),
    pub options_a: Option<u32>,
}

/// 0x004e0160: render test over navmesh triangles or reference positions
/// (or just the player's position). The root transform is saved on entry
/// and restored before the final update; failures log the banner.
pub fn render_test(
    inp: &RenderInput,
    test: &dyn Fn((f32, f32, f32), u32) -> bool,
    log: &mut Vec<String>,
) -> bool {
    if !inp.loaded {
        return true;
    }
    let mut ok = true;
    let a = inp.options_a.unwrap_or(0x4b0);
    if inp.all {
        match &inp.meshes {
            Some(meshes) if !meshes.is_empty() => {
                let total: usize = meshes.iter().map(|m| m.centers.len()).sum();
                log.push(format!("Testing {} NavMesh triangles.", total));
                for mesh in meshes {
                    for center in &mesh.centers {
                        let pos = (center.0, center.1, center.2 + 118.0);
                        if !test(pos, a) {
                            ok = false;
                        }
                    }
                }
            }
            _ => {
                let count = inp.refs.iter().filter(|r| r.is_some()).count();
                log.push(format!("Testing {} reference positions.", count));
                for r in inp.refs.iter().flatten() {
                    let pos = r.bound_center.unwrap_or(r.pos);
                    if !test(pos, a) {
                        ok = false;
                    }
                }
            }
        }
    } else if !test(inp.player_pos, a) {
        ok = false;
    }
    log.push("restore_transform".to_string());
    log.push("root_update:0".to_string());
    if !ok {
        log.push("!!!RenderTestCell failed!!! (see file in RTF folder for more info)".to_string());
    }
    ok
}

pub use crate::reatk_b1_e0000c::m09b::*;
