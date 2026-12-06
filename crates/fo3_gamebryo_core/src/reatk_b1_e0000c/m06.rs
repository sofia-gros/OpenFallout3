//! Group 6 drafts: health value, linked geometry update, room attach,
//! slot value, gated set, vector forward, data check, spawn.

pub struct HealthInput {
    pub is_actor: bool,
    pub life_state: i32,
    pub av_value: i32,
    pub is_health_form: bool,
    pub extra_health: Option<f32>,
    pub form_health: u32,
}

/// 0x004e7230: actors: life state 6 -> 100, else the actor value at 0x10.
/// Non-actors with a health form: the 0x25 extra health, else the form's
/// own health as a float. Anything else: -1.
pub fn health_value(inp: &HealthInput) -> f32 {
    let mut result = -1.0f32;
    if inp.is_actor {
        if inp.life_state == 6 {
            result = 100.0;
        } else {
            result = inp.av_value as f32;
        }
    } else if inp.is_health_form {
        if let Some(h) = inp.extra_health {
            result = h;
        } else {
            result = inp.form_health as f32;
        }
    }
    result
}

#[derive(Clone, Copy, PartialEq)]
pub enum BaseKind2 {
    BoundsA,
    BoundsB,
    LinkPortal,
    LinkDirect,
    Other,
}

#[derive(Clone, Copy)]
pub struct PrimInfo {
    pub position: (f32, f32, f32),
    pub origin: (f32, f32, f32),
    pub rotation: [f32; 9],
}

#[derive(Clone, Copy)]
pub struct TargetState {
    pub position: (f32, f32, f32),
    pub origin: (f32, f32, f32),
    pub rotation: [f32; 9],
    pub type_: i32,
}

pub struct LinkedInput {
    pub primitive: Option<PrimInfo>,
    pub kind: BaseKind2,
    pub bounds_present: bool,
    pub portal: Option<bool>,
    pub target: Option<TargetState>,
    pub self_position: (f32, f32, f32),
    pub offset_eq: bool,
}

fn fmt3(p: (f32, f32, f32)) -> String {
    format!("{}:{}:{}", p.0, p.1, p.2)
}

/// 0x004efb30: bounds forms copy extents/origin/rotation from the primitive;
/// linked forms retarget or create geometry depending on the offset match
/// and the target type; the scene update runs unless an early return hit.
pub fn update_linked(inp: &mut LinkedInput, log: &mut Vec<String>) {
    let prim = match &inp.primitive {
        Some(p) => *p,
        None => return,
    };
    match inp.kind {
        BaseKind2::BoundsA | BaseKind2::BoundsB => {
            if inp.bounds_present {
                log.push(format!("set_extents:{}:{}", prim.position.0, prim.position.2));
                log.push(format!("set_origin:{}", fmt3(prim.origin)));
                log.push("set_rotation".to_string());
            }
        }
        BaseKind2::LinkPortal => {
            if inp.portal.is_none() {
                return;
            }
            update_link_target(inp, prim, log);
        }
        BaseKind2::LinkDirect => {
            update_link_target(inp, prim, log);
        }
        BaseKind2::Other => {}
    }
    log.push("scene_update".to_string());
}

fn update_link_target(inp: &mut LinkedInput, prim: PrimInfo, log: &mut Vec<String>) {
    if let Some(t) = &mut inp.target {
        if inp.offset_eq {
            if t.type_ == 1 {
                t.position = prim.position;
                log.push(format!("target_pos:{}", fmt3(prim.position)));
                t.origin = prim.origin;
                log.push(format!("target_origin:{}", fmt3(prim.origin)));
            } else {
                log.push(format!("create_at:{}", fmt3(inp.self_position)));
            }
        } else if t.type_ == 1 {
            log.push(format!("create_at:{}", fmt3(inp.self_position)));
        } else {
            t.position = prim.position;
            log.push(format!("target_pos:{}", fmt3(prim.position)));
            t.origin = prim.origin;
            log.push(format!("target_origin:{}", fmt3(prim.origin)));
            t.rotation = prim.rotation;
            log.push("target_rotation".to_string());
        }
    }
}

#[derive(Clone)]
pub struct PlaneInfo {
    pub matches: bool,
    pub parent_token: i32,
}

#[derive(Clone)]
pub struct RoomInfo {
    pub is_scene: bool,
    pub test_point: bool,
    pub test_bound: bool,
    pub count: u32,
    pub planes: Vec<PlaneInfo>,
}

pub struct RoomInput {
    pub loc: Option<(f32, f32, f32)>,
    pub room: Option<RoomInfo>,
    pub force: bool,
    pub graph_flag: bool,
    pub is_actor: bool,
    pub node_has_parent: bool,
    pub check: bool,
    pub node_parent: i32,
    pub room_token: i32,
    pub special_token: i32,
    pub ref3d_parent: i32,
    pub attached_in: bool,
}

fn relocate(inp: &RoomInput, log: &mut Vec<String>) {
    if !inp.is_actor {
        log.push("graph_set".to_string());
        if inp.node_has_parent {
            if !inp.check {
                log.push("detach".to_string());
            } else {
                log.push("deferred:0".to_string());
            }
        }
    } else if !inp.check {
        log.push("attach_special".to_string());
    } else {
        log.push("deferred:1".to_string());
    }
}

/// 0x004e0e30: room attachment decision. The repeated relocation block is
/// factored here; its call sites and order match the canon trace.
pub fn room_attach(inp: &RoomInput, log: &mut Vec<String>) -> (bool, bool) {
    let mut attached = inp.attached_in;
    let room = match &inp.room {
        Some(r) if r.is_scene => r,
        _ => return (false, attached),
    };
    if inp.force && inp.graph_flag {
        relocate(inp, log);
        attached = true;
        return (true, attached);
    }
    let inside = room.test_point || (inp.force && room.test_bound);
    if !inside {
        return (false, attached);
    }
    log.push("ref_attach_key".to_string());
    if inp.force && attached {
        relocate(inp, log);
        return (true, attached);
    }
    if inp.loc.is_some() {
        log.push("room_add".to_string());
        return (true, attached);
    }
    let mut multiple = false;
    let mut found = false;
    let mut best: Option<&PlaneInfo> = None;
    if room.count > 0 {
        for item in &room.planes {
            if item.matches {
                if found {
                    multiple = true;
                    if inp.node_parent != inp.special_token && !inp.is_actor {
                        relocate(inp, log);
                    }
                    break;
                }
                best = Some(item);
                found = true;
            }
        }
        if found {
            if !multiple && inp.ref3d_parent != best.unwrap().parent_token {
                log.push("graph_set2".to_string());
                if !inp.check {
                    log.push("attach_best".to_string());
                } else {
                    log.push("deferred_best".to_string());
                }
            }
            attached = true;
            if inp.force && !multiple {
                return (false, attached);
            }
            return (true, attached);
        }
    }
    if inp.node_parent != inp.room_token {
        log.push("graph_set2".to_string());
        if !inp.check {
            log.push("attach_room".to_string());
        } else {
            log.push("deferred_room".to_string());
        }
    }
    attached = true;
    if inp.force && !multiple {
        return (false, attached);
    }
    (true, attached)
}

/// 0x004e8b90: the slot target's own slot value, or 0 without a target.
pub fn slot_value(target_value: Option<i32>) -> i32 {
    match target_value {
        Some(v) => v,
        None => 0,
    }
}

pub struct GateInput {
    pub ui_flag: bool,
    pub ui_lookup: i32,
    pub flag14: bool,
    pub global_flag1: bool,
}

/// 0x004e68e0: for a nonzero value, a chain of gates may fire the global
/// call; the value store always runs at the end.
pub fn gated_set(inp: &GateInput, value: u8, log: &mut Vec<String>) {
    if value != 0 {
        if !inp.ui_flag {
            if inp.ui_lookup != 0 {
                if !inp.flag14 {
                    if !inp.global_flag1 {
                        log.push("g_call".to_string());
                    }
                }
            }
        }
    }
    log.push(format!("set_value:{}", value));
}

/// 0x004e7790: copy the slot vector into the argument via its setter slot.
pub fn forward_vec(src: (f32, f32, f32), log: &mut Vec<String>) -> (f32, f32, f32) {
    let v = src;
    log.push(format!("arg_set:{}", fmt3(v)));
    v
}

/// 0x004ec7c0: no data, or data with a zero field, fails; otherwise the
/// other object's check must return exactly 2.
pub fn data_check(data: Option<f32>, check_result: i32) -> bool {
    match data {
        Some(v) => {
            if v == 0.0 {
                return false;
            }
            check_result == 2
        }
        None => false,
    }
}

pub struct SpawnInput {
    pub ref_parent: Option<i32>,
    pub ref_pos: (f32, f32, f32),
    pub player_parent: i32,
    pub player_pos: (f32, f32, f32),
    pub self_token: i32,
    pub computed_pos: (f32, f32, f32),
    pub global_token: i32,
    pub player_object: i32,
}

/// 0x004e5780: spawn a new object at the reference's position when it
/// belongs to this cell, else the player's, else a computed position;
/// then the fixed setup sequence runs.
pub fn spawn_at(inp: &SpawnInput, log: &mut Vec<String>) -> (f32, f32, f32) {
    let mut found = false;
    let mut position = inp.computed_pos;
    if let Some(rp) = inp.ref_parent {
        if rp == inp.self_token {
            position = inp.ref_pos;
            found = true;
        }
    }
    if !found && inp.player_parent == inp.self_token {
        position = inp.player_pos;
        found = true;
    }
    if !found {
        log.push("compute_pos".to_string());
    }
    log.push("create".to_string());
    log.push(format!("set_pos:{}", fmt3(position)));
    log.push(format!("set_field:{}", inp.global_token));
    log.push(format!("set_object:{}", inp.player_object));
    log.push("add".to_string());
    log.push("register:false".to_string());
    position
}
