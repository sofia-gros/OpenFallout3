// Per-frame updates. Evidence: bodies 006f3f70 and 006ea9b0.

/// Environment seams for 0x006f3f70.
pub struct UpdateEnv {
    pub global_active: bool,
    /// The player/session object behind the difficulty block: the block
    /// runs only when the pending flag AND this object are both present.
    pub player_present: bool,
    pub mode_update_log: Vec<String>,
    pub pause_query: bool,
    pub interface_present: bool,
    pub interface_flag_bit0: bool,
    pub difficulty_valid: bool,
    pub difficulty: i32,
    pub setting_slot_value: i32,
    pub extra_check: bool,
    pub busy_query_1001: bool,
    pub log: Vec<String>,
}

/// Owner state for 0x006f3f70.
pub struct UpdateOwner {
    pub has_callback: bool,
    pub state: i32,
    pub pending_callback: bool,
    pub flag08: bool,
    pub flag09: bool,
    pub flag38: bool,
    /// Mode stack storage; the top is at index `mode_count` in the original.
    pub modes: Vec<i32>,
    pub mode_count: usize,
    pub counter34: i32,
    pub message_timer: i32,
    pub difficulty_pending: bool,
    pub pending_message1: bool,
    pub pending_message2: bool,
    pub player_difficulty: i32,
}

fn set_difficulty_clamped(owner: &mut UpdateOwner, v: i32) {
    if v < 0 {
        return;
    }
    if v <= 4 {
        owner.player_difficulty = v;
    }
}

/// 0x006f3f70: full per-frame owner update. Order is significant and kept:
/// global gate; heap-scope 13 (modelled as log); pending callback dispatch
/// (state=0 first, callback cleared before invocation); update check and
/// conditional sub-update; mode dispatch (top 1 -> mode A, 2 -> nothing,
/// 3 -> mode B, skipped when any of flag08/flag09/flag38 set or the stack
/// is empty); counter34 set/decay; timed message at timer==10; the
/// difficulty-apply block; then the two pending messages in order.
pub fn owner_update(
    owner: &mut UpdateOwner,
    env: &mut UpdateEnv,
    poll_notifications: &mut dyn FnMut() -> bool,
    run_followup: &mut dyn FnMut(),
) {
    if !env.global_active {
        return;
    }
    env.log.push("heap_scope:13".to_string());
    if owner.pending_callback {
        let action = owner.has_callback;
        owner.state = 0;
        if action {
            owner.has_callback = false;
            env.log.push("callback".to_string());
        }
        owner.pending_callback = false;
    }
    // The notification poll is executed here (not supplied as a boolean);
    // only when it returns true does the follow-up run (VV-143).
    let update = poll_notifications();
    env.log.push("poll_notifications".to_string());
    if update {
        run_followup();
        env.log.push("followup_call".to_string());
    }
    // UpdateMode: the stack top is the element at index `count` (0 when the
    // stack is empty); there is no clamping to the last element (VV-143).
    if !(owner.flag08 || owner.flag09 || owner.flag38 || owner.mode_count == 0) {
        let top = owner.modes.get(owner.mode_count).copied().unwrap_or(0);
        match top {
            1 => env.mode_update_log.push("mode_a".to_string()),
            2 => {}
            3 => env.mode_update_log.push("mode_b".to_string()),
            _ => {}
        }
    }
    if env.pause_query && (!env.interface_present || env.interface_flag_bit0) {
        owner.counter34 = 10;
    } else if owner.counter34 != -1 {
        owner.counter34 -= 1;
    }
    if owner.message_timer != -1 && !owner.flag08 && !env.pause_query && owner.message_timer == 10 {
        env.log.push("message:main:17".to_string());
        owner.message_timer = -1;
    }
    if owner.difficulty_pending && env.player_present {
        owner.difficulty_pending = false;
        // The original re-reads the settings object twice; modelled once
        // per read site would double side effects, values are inputs here.
        if env.difficulty_valid {
            match env.difficulty {
                0 => env.log.push("setting_write:2".to_string()),
                1 => env.log.push("setting_write:1".to_string()),
                2 => env.log.push("setting_write:3".to_string()),
                _ => {}
            }
        }
        set_difficulty_clamped(owner, env.setting_slot_value);
        env.log.push("renderer_refresh".to_string());
        env.log.push("loader_load:0".to_string());
        for name in ["reset_a", "reset_b", "reset_c", "reset_d", "reset_e", "reset_f"] {
            env.log.push(name.to_string());
        }
        env.log.push("apply_float_setting".to_string());
        env.log.push("apply_defaults".to_string());
        if env.extra_check {
            env.log.push("extra_apply".to_string());
        }
    }
    if owner.pending_message1 && !owner.flag08 && !owner.flag09 && !env.busy_query_1001 {
        env.log.push("message:msg1".to_string());
        owner.pending_message1 = false;
    }
    if owner.pending_message2 && !owner.flag08 && !owner.flag09 && !env.busy_query_1001 && !env.pause_query {
        env.log.push("message:msg2".to_string());
        owner.pending_message2 = false;
    }
}

/// A task in the 0x006ea9b0 frame list.
#[derive(Clone, Copy, PartialEq)]
pub struct TaskItem {
    pub id: u32,
    pub flag08: bool,
    pub done: bool,
    pub value0c: f32,
}

/// 0x006ea9b0: renderer pre-calls in order; optional time advance
/// (accumulator += step when `advance`); walk the node list: count items
/// with flag08; done items are removed (smart-pointer inc/dec modelled in
/// the log) and the same node is re-examined; when the global run flag is
/// set, update the item and count it active when value>0 and flag08.
/// After each node advance, when count reaches 4: if no active item, call
/// the idle seam, then the flush seam, and reset count to 0 (active is
/// NOT reset in the original). Final renderer calls in order.
pub fn task_frame(
    nodes: &mut Vec<Option<TaskItem>>,
    advance: bool,
    step: f32,
    accumulator: &mut f32,
    run_flag: bool,
    log: &mut Vec<String>,
) {
    log.push("renderer_pre_a".to_string());
    log.push("renderer_pre_b".to_string());
    if advance {
        *accumulator += step;
    }
    let mut count = 0i32;
    let mut active = 0i32;
    let mut idx = 0usize;
    while idx < nodes.len() {
        let item = nodes[idx];
        if let Some(task) = item {
            if task.flag08 {
                count += 1;
            }
            if task.done {
                log.push(format!("task_ref_inc:{}", task.id));
                remove_task(nodes, task.id, log);
                log.push(format!("task_ref_dec:{}", task.id));
                continue;
            }
            if run_flag {
                log.push(format!("task_update:{}", task.id));
                if task.value0c > 0.0 && task.flag08 {
                    active += 1;
                }
            }
        }
        idx += 1;
        if count == 4 {
            if active == 0 {
                log.push("renderer_idle".to_string());
            }
            log.push("renderer_flush".to_string());
            count = 0;
        }
    }
    log.push("renderer_post".to_string());
    log.push("renderer_final:0".to_string());
}

fn remove_task(nodes: &mut Vec<Option<TaskItem>>, target: u32, log: &mut Vec<String>) {
    // List removal: find the first node holding the target.
    let mut found: Option<usize> = None;
    for (i, n) in nodes.iter().enumerate() {
        if let Some(t) = n {
            if t.id == target {
                found = Some(i);
                break;
            }
        }
        if n.is_none() && i == 0 {
            return;
        }
    }
    let cur = match found {
        Some(v) => v,
        None => return,
    };
    if cur == 0 {
        if nodes.len() > 1 {
            // Move the second node's contents into the head, free the second.
            let second = nodes[1];
            nodes[0] = second;
            nodes.remove(1);
            log.push("node_move_second".to_string());
            log.push("node_free".to_string());
        } else {
            log.push("task_ref_dec_stored".to_string());
            nodes[0] = None;
        }
    } else {
        nodes.remove(cur);
        log.push("node_free".to_string());
    }
}