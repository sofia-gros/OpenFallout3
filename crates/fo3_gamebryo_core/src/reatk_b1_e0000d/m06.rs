//! Group 6: light rebuild (0x004f2a30), usability predicate (0x004f3b80),
//! save size (0x004f4af0), scene client release (0x004f5a00).

#[derive(Default, Clone, Copy)]
pub struct LightInfo {
    pub has_data: bool,
    pub radius_min: f32,
    pub radius_max: f32,
    pub fade_min: f32,
    pub fade_max: f32,
    pub color: u32,
    pub v10: f32,
    pub v14: f32,
    pub flag4: bool,
    pub flag2: bool,
    pub flag1: bool,
    pub v18: f32,
    pub v1c: bool,
    pub rand_radius: f32,
    pub rand_fade: f32,
}

#[derive(Default, Clone, Copy)]
pub struct LightEntry {
    pub scale: f32,
    pub geom_ratio: f32,
    pub light: LightInfo,
    pub m48_preset: Option<i32>,
}

#[derive(Default)]
pub struct LightsState {
    pub global_const: f32,
    pub global_f40: f32,
    pub cell_id: i32,
    pub entries: Vec<LightEntry>,
}

/// 0x004f2a30: rebuild light descriptors from the extra list. With data,
/// radius/fade are random-in-range seam results and colour/flags come
/// from the data record; without data they derive from the geometry
/// ratio times the global constant seam times entry scale. Every
/// descriptor gets distance 90, alpha 0xff and the parent cell default.
pub fn rebuild_lights(s: &mut LightsState, log: &mut Vec<String>) {
    log.push("pre_call".to_string());
    for e in &s.entries {
        let li = &e.light;
        let (m38, m3c, m40);
        if li.has_data {
            m38 = li.rand_radius;
            m3c = li.rand_fade;
            m40 = li.v10;
            log.push(format!(
                "color:{}:{}:{}",
                li.color & 0xff,
                (li.color >> 8) & 0xff,
                (li.color >> 16) & 0xff
            ));
            log.push(format!("data:{}:{}:{}:{}:{}", li.v14, li.flag4, li.flag2, li.flag1, li.v1c));
            if li.flag1 {
                log.push(format!("data18:{}", li.v18));
            }
        } else {
            m38 = li.geom_ratio_f(e) * s.global_const * e.scale;
            m3c = m38;
            m40 = s.global_f40;
        }
        let m48 = e.m48_preset.unwrap_or(s.cell_id);
        log.push(format!("submit:{}:{}:{}:255:90:{}", m38, m3c, m40, m48));
    }
}

impl LightInfo {
    fn geom_ratio_f(&self, e: &LightEntry) -> f32 {
        e.geom_ratio
    }
}

#[derive(Default)]
pub struct PredState {
    pub extra_present: bool,
    pub extra_flags: u8,
    pub node_present: bool,
    pub next_present: bool,
    pub next_extra_present: bool,
    pub base_present: bool,
    pub base_type: u8,
    pub pred_3990: bool,
    pub pred_26c0: bool,
    pub pred_b7ce0: bool,
    pub check_node_result: bool,
    pub check_owner_result: bool,
    pub proc_pred: bool,
    pub add40_result: bool,
    pub player_check2a: bool,
    pub vf22c: bool,
}

/// 0x004f3b80: usability predicate by base type. The extra is resolved
/// directly or through the node chain (the chain getter is called twice
/// in canon, preserved in the seam reads). Type 0x1c takes the container
/// branch, 0x27 the add-check branch, 0x2a the player branch, 0x2b is
/// excluded, everything else uses the generic pair of predicates.
pub fn check_ref_pred(s: &mut PredState) -> bool {
    let mut extra = s.extra_present;
    if !extra && s.node_present && s.next_present {
        // canon calls the chain getter a second time before reading extra
        extra = s.next_extra_present;
    }
    let mut result = false;
    match s.base_type {
        0x1c => {
            if s.base_present && !s.pred_3990 && s.pred_26c0 {
                if s.pred_b7ce0 {
                    return false;
                }
                if extra && s.extra_flags & 1 != 0 {
                    result = true;
                } else if s.node_present {
                    result = s.check_node_result;
                }
            } else {
                result = s.check_owner_result && !s.proc_pred;
            }
        }
        0x27 => {
            result = s.add40_result && s.pred_26c0 && !s.pred_3990;
        }
        _ => {
            if s.base_type == 0x2a && s.player_check2a && !s.vf22c {
                result = true;
            } else if s.base_type != 0x2b && s.pred_26c0 && !s.pred_3990 {
                result = true;
            }
        }
    }
    result
}

#[derive(Default)]
pub struct SizeState {
    pub base_size: u16,
    pub stream_flag: bool,
    pub inv_size: u16,
    pub actor_size: u16,
    pub size_1dc0: u16,
    pub size_1e90: u16,
    pub version: u32,
    pub is_actor: bool,
    pub debug_global: bool,
    pub record_present: bool,
}

/// 0x004f4af0: total save size (u16 wrapping arithmetic as in canon).
/// Each flag/version gate adds its seam-sized component in canon order;
/// the debug branch logs the delta since the snapshot when enabled.
pub fn save_size(s: &mut SizeState, flags: u32, log: &mut Vec<String>) -> u16 {
    let mut total: u16 = 0;
    total = total.wrapping_add(s.base_size);
    let snapshot = total;
    if s.stream_flag {
        total = total.wrapping_add(4);
        total = total.wrapping_add(2);
    }
    if flags & 0x20 != 0 {
        total = total.wrapping_add(s.inv_size);
    }
    if flags & 0 != 0 || s.is_actor {
        total = total.wrapping_add(s.actor_size);
    }
    if flags & 0x10000000 != 0 && !s.is_actor {
        total = total.wrapping_add(2);
        total = total.wrapping_add(s.size_1dc0);
    }
    if flags & 4 != 0 {
        total = total.wrapping_add(2);
        total = total.wrapping_add(s.size_1e90);
    }
    if s.version >= 0x43 && flags & 0x10 != 0 {
        total = total.wrapping_add(4);
    }
    if s.debug_global && s.record_present {
        log.push(format!("debug:{}", total.wrapping_sub(snapshot)));
    }
    total
}

#[derive(Default, Clone, Copy)]
pub struct HolderState {
    pub node_present: bool,
    pub node_refs_after: i32,
    pub flags: u32,
}

#[derive(Default)]
pub struct SceneState {
    pub object_present: bool,
    pub holder: Option<HolderState>,
    pub thing_type: u8,
    pub entry_present: bool,
    pub entry_flags: u8,
}

/// 0x004f5a00: release the scene client: bracket with the manager flag
/// calls, detach the object when present (result true), drop the holder
/// node on refcount zero, notify the stage target for type-0xe things,
/// and clear the holder flag bit0.
pub fn release_scene_client(s: &mut SceneState, log: &mut Vec<String>) -> bool {
    let mut result = false;
    log.push("mgr_cf0:1".to_string());
    if s.object_present {
        log.push("client_call".to_string());
        log.push("global_call".to_string());
        result = true;
    }
    if let Some(h) = &mut s.holder {
        if h.node_present {
            if h.node_refs_after == 0 {
                log.push("delete_node".to_string());
            }
            h.node_present = false;
        }
    }
    if s.thing_type == 0xe && s.entry_present {
        if s.entry_flags & 1 != 0 {
            log.push("stage_target:source".to_string());
        } else {
            log.push("stage_target:global".to_string());
        }
    }
    if let Some(h) = &mut s.holder {
        h.flags &= !1;
        log.push("holder_flags_clear".to_string());
    }
    log.push("mgr_cf0:0".to_string());
    result
}
