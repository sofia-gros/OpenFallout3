//! Placement: crates/fo3_gamebryo_core/src/reatk_b1_420000c/c06.rs
use crate::reatk_b1_420000c::chain::Chain;

#[cfg(test)]
#[path = "c06_tests.rs"]
mod tests;

/// 0x00433bc0: forward to the explicit target when given, else the
/// owner's target; with neither, return false without calling.
pub fn forward_virtual(explicit: Option<u32>, owner_target: Option<u32>,
                       call: &mut dyn FnMut(u32) -> bool) -> bool {
    let t = match explicit.or(owner_target) { Some(t) => t, None => return false };
    call(t)
}

pub struct FormInfo {
    pub id: u32,
    pub type_: u8,
    pub is_player: bool,
    pub flags_c0: u32,
    pub v224: bool,
    pub script_check: bool,
    pub parent_present: bool,
}

/// 0x00428e90: global gate (bit1 set requires bit3), skip type 0x0d and
/// forms whose slot-0x224 check passes with flag bit1 set. When a task
/// already exists, only adjust its priority byte. Otherwise create the
/// task under context 0x31 (player: task A under 0x34; type 0x25: B;
/// 0x2a: C under 0x32; 0x2b: D under 0x32; else E), put it in the main
/// map; on success either queue it in the second map (queued, on the
/// main thread, unblocked) or call its slot 0x20, then bump the parent's
/// counters (script counter only when the form check passes). On put
/// failure the task is cleared.
#[allow(clippy::too_many_arguments)]
pub fn load_form_task(form: &FormInfo, priority: i32, queue: bool, global_flags: u32,
                      ctx: &mut i32,
                      map_get: &mut dyn FnMut(u32) -> Option<i64>,
                      map_put: &mut dyn FnMut(u32, i32) -> bool,
                      thread_is_main: bool, queue_blocked: bool,
                      event: &mut dyn FnMut(&str)) {
    let a = global_flags >> 1;
    if a & 1 != 0 {
        let b = global_flags >> 3;
        if b & 1 == 0 { return; }
    }
    if form.type_ == 0x0d { return; }
    if form.v224 && (form.flags_c0 >> 1) & 1 != 0 { return; }
    if let Some(flags10) = map_get(form.id) {
        let cur = ((flags10 >> 16) & 0xff) as i32;
        if cur != priority {
            event(&format!("set_priority:{priority}"));
        }
        return;
    }
    let saved = *ctx;
    *ctx = 0x31;
    if form.is_player {
        let saved2 = *ctx;
        *ctx = 0x34;
        event(&format!("make_task_a:{priority}"));
        *ctx = saved2;
    } else {
        match form.type_ {
            0x25 => event(&format!("make_task_b:{priority}")),
            0x2a => {
                let saved2 = *ctx;
                *ctx = 0x32;
                event(&format!("make_task_c:{priority}"));
                *ctx = saved2;
            }
            0x2b => {
                let saved2 = *ctx;
                *ctx = 0x32;
                event(&format!("make_task_d:{priority}"));
                *ctx = saved2;
            }
            _ => event(&format!("make_task_e:{priority}")),
        }
    }
    *ctx = saved;
    if map_put(form.id, 0) {
        event("put_main:0");
        if queue && thread_is_main && !queue_blocked {
            map_put(form.id, 1);
            event("put_queue:1");
        } else {
            event("task_slot20");
        }
        if form.parent_present {
            event("parent_inc_lock");
            if form.script_check {
                event("parent_inc_script");
            }
        }
    } else {
        event("task_clear");
    }
}

/// 0x00433df0: when the target exists, create a temp node with the
/// duration, attach it to the target (flag 1), attach the owner's node
/// to it (flag 1), and update it.
pub fn attach_temp(target_present: bool, duration: f32,
                   event: &mut dyn FnMut(&str)) {
    if target_present {
        event(&format!("make_node:{duration}"));
        event("attach_to_target:1");
        event("attach_to_owner:1");
        event("update");
    }
}

/// 0x0043c510: when the list is non-empty (head has a next or a value),
/// walk it; for each non-null item compare its slot-0x130 result with
/// `p` through the compare seam and return the item on equality.
pub fn find_by_slot(list_nonempty: bool, chain: &Chain, slot_values: &[i32], p: i32,
                    compare: &mut dyn FnMut(i32, i32) -> i32) -> Option<u32> {
    if !list_nonempty { return None; }
    for (idx, &item) in chain.items.iter().enumerate() {
        if item != 0 {
            let r = slot_values[idx];
            if compare(r, p) == 0 { return Some(item); }
        }
    }
    None
}
