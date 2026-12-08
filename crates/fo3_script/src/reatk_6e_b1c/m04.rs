// Package / item forwarding. Evidence: bodies 006fd170, 006f7540,
// 006f55c0, 006fdea0, 006f5430.

/// 0x006fd170: process reset seam first; create package kind 0x1d, init it
/// with 0x1d, set flags |= 6; build a descriptor bound to self, attach it,
/// drop the descriptor, clear the package field via seam, then attach with
/// (1, 1).
pub fn attach_package(log: &mut Vec<String>) {
    log.push("process_reset".to_string());
    log.push("create_package:29".to_string());
    log.push("package_init:29".to_string());
    log.push("package_flags_or:6".to_string());
    log.push("descriptor_new".to_string());
    log.push("descriptor_bind:self".to_string());
    log.push("package_set_descriptor".to_string());
    log.push("descriptor_drop".to_string());
    log.push("package_clear_field".to_string());
    log.push("attach:1:1".to_string());
}

/// 0x006f7540: only when the state count is below 2: create item kind 27,
/// flags |= 4, init with 0, add with (1, 1). The count is a signed int in
/// the original (binary: `cmpl $2` + `jge`, a signed comparison), so
/// negative counts also enter the block (VV-143).
pub fn ensure_package_item(state_count: i32, log: &mut Vec<String>) {
    if state_count < 2 {
        log.push("create:27".to_string());
        log.push("flags_or:4".to_string());
        log.push("init:0".to_string());
        log.push("add:1:1".to_string());
    }
}

/// 0x006f55c0: invoke the action stored in the inner object's table with
/// the inner object itself. Modelled as a single log event.
pub fn inner_table_action(log: &mut Vec<String>) {
    log.push("table_action:inner".to_string());
}

/// 0x006f5430: forward (a, b converted to float) to the virtual slot.
pub fn forward_pair(a: i32, b: i32, log: &mut Vec<String>) {
    log.push(format!("slot_call:{a}:{}", b as f32));
}

/// 0x006fdea0: compute the head world position. Start from the zero
/// constant; if a process exists, ask it for the head node (bone 0). If no
/// head, walk root -> named object -> skeleton -> named node. If a head was
/// found, add its world translation and, when a controller exists and its
/// ground query succeeds, replace z with the ground z. Otherwise add
/// (height seam * scale constant) to z and add the actor position.
pub struct HeadPosEnv {
    pub process_present: bool,
    pub head_from_process: Option<[f32; 3]>,
    pub root_present: bool,
    pub named_object_present: bool,
    pub skeleton_present: bool,
    pub head_from_skeleton: Option<[f32; 3]>,
    pub controller_present: bool,
    pub ground: Option<[f32; 3]>,
    pub height_value: f32,
    pub height_scale: f32,
    pub actor_pos: [f32; 3],
}

pub fn head_position(env: &HeadPosEnv) -> [f32; 3] {
    let mut result = [0.0f32; 3];
    let mut head: Option<[f32; 3]> = None;
    if env.process_present {
        head = env.head_from_process;
    }
    if head.is_none() {
        if env.root_present && env.named_object_present && env.skeleton_present {
            head = env.head_from_skeleton;
        }
    }
    if let Some(h) = head {
        result = [result[0] + h[0], result[1] + h[1], result[2] + h[2]];
        if env.controller_present {
            if let Some(g) = env.ground {
                result[2] = g[2];
            }
        }
    } else {
        result[2] += env.height_value * env.height_scale;
        result = [
            result[0] + env.actor_pos[0],
            result[1] + env.actor_pos[1],
            result[2] + env.actor_pos[2],
        ];
    }
    result
}