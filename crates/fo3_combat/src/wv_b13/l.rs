//! Batch L drafts (medium bodies).
use super::Log;

// 0x007d0570: remove entries by id from a sentinel list: if id equals the
// shared current-id global, clear that global first. Walk with prev/cur:
// a node with no next and no item ends the walk. For an entry whose
// field0c == id: free its extra (if any) and clear it, free the entry;
// then if prev exists: the unlink helper sets prev.next = null when the
// key was non-null (truncating the list there) and the walk ends
// (cur = prev.next = null); else (head): if a next node exists, the head
// takes its item, that node is destroyed and freed, and the walk restarts
// at the head; else the head item = null. Non-matching entries advance
// prev/cur. Nodes are modelled as the item sequence (head first).
pub struct ListEntry {
    pub id: i32,
    pub has_extra: bool,
}
pub fn remove_by_id(
    nodes: &mut Vec<Option<ListEntry>>,
    id: i32,
    global_current: &mut i32,
    log: &mut Log,
) {
    if id == *global_current {
        *global_current = 0;
    }
    let mut prev: Option<usize> = None;
    let mut cur: Option<usize> = if nodes.is_empty() { None } else { Some(0) };
    while let Some(ci) = cur {
        let has_next = ci + 1 < nodes.len();
        let item_present = nodes[ci].is_some();
        if !has_next && !item_present {
            break;
        }
        let entry_id = nodes[ci].as_ref().map(|e| e.id);
        if entry_id == Some(id) {
            if nodes[ci].as_ref().map(|e| e.has_extra).unwrap_or(false) {
                log.rec("free(entry_extra)");
            }
            log.rec("free(entry)");
            if prev.is_some() {
                // unlink helper truncates after prev; walk ends.
                let p = prev.unwrap();
                nodes.truncate(p + 1);
                break;
            } else {
                // head removal
                if nodes.len() > 1 {
                    let next_item = nodes.remove(1);
                    log.rec("delete(next_node)");
                    nodes[0] = next_item;
                    cur = Some(0);
                } else {
                    nodes[0] = None;
                    break;
                }
            }
        } else {
            prev = Some(ci);
            cur = if has_next { Some(ci + 1) } else { None };
        }
    }
}

// 0x007d0630: drain a sentinel list: if the handle is set: release the
// manager resource (get(1,0) then its release call), handle = 0. While the
// list is not empty: delete the head item; n = next; if n: next = n.next,
// item = n.item, n.next = null, delete n; else item = null.
pub fn drain_list(nodes: &mut Vec<Option<u32>>, handle: &mut i32, log: &mut Log) {
    if *handle != 0 {
        log.rec("manager_get(1,0)");
        log.rec("resource_release()");
        *handle = 0;
    }
    while !(nodes.len() <= 1 && nodes.first().copied().flatten().is_none()) {
        if nodes.is_empty() {
            break;
        }
        if nodes[0].is_some() {
            log.rec("delete(head_item)");
        }
        if nodes.len() > 1 {
            let next_item = nodes.remove(1);
            log.rec("delete(next_node)");
            nodes[0] = next_item;
        } else {
            nodes[0] = None;
        }
    }
}

// 0x007d0710: list flush with two modes: if the gate field is 0, return.
// If the shared value != 0 and the list is empty, return. If !a and the
// list is non-empty and the head item type == 0xf, return. If b: if
// non-empty: it = head item; if it && it.byte8 > 1 { it.byte8 = 1;
// it.byte9 = 0 } if empty return; while a next node exists: it =
// next.item; key = it; if it: free its extra (clearing it), free it;
// remove_key(key) (which unlinks). Else (!b): call the drain sibling;
// shared value = the shared constant; sound global call (1.0, 0).
pub struct FlushItem {
    pub kind: i32,
    pub byte8: u8,
    pub byte9: u8,
    pub has_extra: bool,
}
pub fn flush_list(
    gate: i32,
    shared_nonzero: bool,
    a: bool,
    b: bool,
    nodes: &mut [Option<FlushItem>],
    shared_value: &mut f32,
    shared_constant: f32,
    log: &mut Log,
) -> Vec<&'static str> {
    let mut actions = Vec::new();
    if gate == 0 {
        return actions;
    }
    let is_empty = nodes.len() <= 1 && nodes.first().map(|n| n.is_none()).unwrap_or(true);
    if shared_nonzero && is_empty {
        return actions;
    }
    if !a && !is_empty {
        if let Some(Some(head)) = nodes.first() {
            if head.kind == 0xf {
                return actions;
            }
        }
    }
    if b {
        if !is_empty {
            if let Some(Some(head)) = nodes.first_mut() {
                if head.byte8 > 1 {
                    head.byte8 = 1;
                    head.byte9 = 0;
                    actions.push("head_clamp_bytes");
                }
            }
        }
        if is_empty {
            return actions;
        }
        for node in nodes.iter().skip(1) {
            if let Some(item) = node {
                if item.has_extra {
                    actions.push("free(item_extra)");
                }
                actions.push("free(item)");
            }
            actions.push("remove_key(item)");
        }
    } else {
        log.rec("drain_sibling()");
        *shared_value = shared_constant;
        log.rec("sound_global(1.0,0)");
    }
    actions
}

// 0x007d08a0: slow-motion command enqueue: if state != 0: if (shared time
// scale == 0 or list not empty) and (list empty or head item action !=
// 15): drain the list sibling; shared scale = setting_a value; sound
// call (1.0, 0). Then build a new command (its constructor runs the
// hit-data init), set action = 15, success = true, target = the player
// global; enqueue it. If state != 4: manager global = player; fields
// 3c/40/44 = 0; shared floats = 0; shared bools = false; if effect_a
// present, destroy it and clear; if effect_b present, destroy it and
// clear; effect_b = create effect (0, setting_b, setting_c, setting_d,
// setting_e, size (0.5, 0.5), 0); if effect_b, its flags |= 1; shared
// bool2 = false; state = 4. Finally call the mode setter with 4.
#[derive(Default)]
pub struct SlowmoState {
    pub state: i32,
    pub field3c: i32,
    pub field40: i32,
    pub field44: i32,
    pub has_effect_a: bool,
    pub has_effect_b: bool,
    pub shared_float_a: f32,
    pub shared_float_b: f32,
    pub shared_bool_a: bool,
    pub shared_bool_b: bool,
    pub shared_bool_c: bool,
}
pub fn slowmo_enqueue(
    s: &mut SlowmoState,
    time_scale: f32,
    list_empty: bool,
    head_action: Option<i32>,
    setting_a: f32,
    effect_b_created: bool,
    log: &mut Log,
) -> f32 {
    let mut scale_out = time_scale;
    if s.state != 0 {
        if (time_scale == 0.0 || !list_empty) && (list_empty || head_action != Some(15)) {
            log.rec("drain_sibling()");
            scale_out = setting_a;
            log.rec("sound_global(1.0,0)");
        }
    }
    log.rec("new_command()");
    log.rec("enqueue(command)");
    if s.state != 4 {
        log.rec("manager_global_set(player)");
        s.field40 = 0;
        s.field44 = 0;
        s.field3c = 0;
        s.shared_float_a = 0.0;
        s.shared_float_b = 0.0;
        s.shared_bool_a = false;
        if s.has_effect_a {
            log.rec("destroy(effect_a)");
            s.has_effect_a = false;
        }
        s.shared_bool_b = false;
        if s.has_effect_b {
            log.rec("destroy(effect_b)");
            s.has_effect_b = false;
        }
        log.rec("create_effect_b()");
        s.has_effect_b = effect_b_created;
        if effect_b_created {
            log.rec("effect_b_flags_or(1)");
        }
        s.shared_bool_c = false;
        s.state = 4;
    }
    log.rec("set_mode(4)");
    scale_out
}

// 0x007d2020: task attempt: actor = field04; bc = actor.field_bc; proc =
// actor.process; if the global query (bc, a, b, c) fails: if the timer
// limit == 0, start the timer with the shared default; else if the timer
// expired, proc.field70 = a; if field14: proc.byte6b = true; state = 2;
// return false. Else return true.
pub struct AttemptTask {
    pub state: i32,
    pub flag14: bool,
    pub timer_start: f32,
    pub timer_limit: f32,
    pub proc_field70: i32,
    pub proc_byte6b: bool,
}
pub fn attempt_task(
    t: &mut AttemptTask,
    a: i32,
    query_ok: bool,
    clock: f32,
    default_limit: f32,
) -> bool {
    if !query_ok {
        if t.timer_limit == 0.0 {
            t.timer_start = clock;
            t.timer_limit = default_limit;
        } else if clock - t.timer_start > t.timer_limit {
            t.proc_field70 = a;
        }
        if t.flag14 {
            t.proc_byte6b = true;
            t.state = 2;
        }
        return false;
    }
    true
}

// 0x007d22b0: debug log lines: switch on type: 0 -> log line A; 1 -> log
// line B; (others: none). Then log the values line with (f24, f28, f2c).
// If byte30, log line C. If f38 != 0: log the timer line with
// (clock - f34, f38). Text identities are seam tags.
pub struct LogState {
    pub kind: i32,
    pub f24: f32,
    pub f28: f32,
    pub f2c: f32,
    pub byte30: bool,
    pub f34: f32,
    pub f38: f32,
}
pub fn debug_log_lines(s: &LogState, clock: f32, log: &mut Log) -> Option<f32> {
    match s.kind {
        0 => log.rec("log(text_a)"),
        1 => log.rec("log(text_b)"),
        _ => {}
    }
    log.rec("log(values_line)");
    if s.byte30 {
        log.rec("log(text_c)");
    }
    if s.f38 != 0.0 {
        let remaining = clock - s.f34;
        log.rec("log(timer_line)");
        return Some(remaining);
    }
    None
}

// 0x007d2bb0: direction availability: run the owner query seam; ctx =
// holder.context; result = false; if (double)ctx.byte8c > epsilon: result
// = true; if ctx.byte_a8 & 1: switch on which: 0x5c..0x60 -> result =
// the corresponding signed byte (98..9c) > 0; other values keep true.
pub fn direction_available(
    ctx_byte8c: i8,
    ctx_bytes: [i8; 5],
    ctx_a8: u8,
    epsilon: f64,
    which: i32,
    log: &mut Log,
) -> bool {
    log.rec("owner_query()");
    let mut result = false;
    if (ctx_byte8c as f64) > epsilon {
        result = true;
        if ctx_a8 & 1 != 0 {
            match which {
                0x5c => result = ctx_bytes[0] > 0,
                0x5d => result = ctx_bytes[1] > 0,
                0x5e => result = ctx_bytes[2] > 0,
                0x5f => result = ctx_bytes[3] > 0,
                0x60 => result = ctx_bytes[4] > 0,
                _ => {}
            }
        }
    }
    result
}

// 0x007d3460: power-attack direction selection. Full canon trace:
// selected = 255; count = 0; weights[5] all false; actor = owner query;
// context = state.context; if state.blocked_query() return 255; if
// !state.ready, state.prepare(). special = state.special && !(input <=
// limit) (with a discarded extra owner-query call in canon). scale =
// special ? context.scale : 1.0. actor_rate = actor data rate, floored to
// 1.0 when <= 0. speed = speed_query(). base = scale * limit. skill =
// actor value29 > 0 && actor value30 > 0. For i in 0..5: weight =
// state.weight[i]; if weight > 1 and !skill, skip; threshold = max(
// weight * scale, base); time = state.time[i]; if time < 0 skip;
// direction = i + 92; if (context.flags & 1) and !context.allows(
// direction) skip; candidate = input + time * speed / actor_rate; if
// !(candidate <= threshold && (weight <= base || threshold * 0.66 <
// candidate)) skip; choices[count++] = direction; weights[i] = true.
// If count == 0 return 255. Fill choices[count..5] with 255. If count ==
// 1, selected = choices[0]. Else if count > 1 and special and
// !(context.flags & 1): selected = choices[random_below(count)]. If
// selected still 255: if !(context.flags & 1): preference: weights[2] &&
// input < shared_const -> 2; else weights[1] && input > limit * 1.25 ->
// 1; else actor flags: weights[3] && flags & 4 -> 3; weights[4] &&
// flags & 8 -> 4; weights[0] -> 0. If preference set, selected =
// shared_table[preference]. If still 255: chances[i] = context.allows(
// i + 92) as byte for all 5; total = sum over chosen of chances[choice -
// 92]; if total > 0: choice = static_rng.next(total); walk chosen
// accumulating chances; the first with choice <= sum wins (note: <=).
// Finally if the debug global is set, log the label line (selected mapped
// 92 NORMAL / 93 FORWARD / 94 BACKWARD / 95 LEFT / 96 RIGHT / else NO).
// Return selected.
pub struct AttackInputs {
    pub blocked: bool,
    pub ready: bool,
    pub special: bool,
    pub context_scale: f32,
    pub context_flags: u32,
    pub actor_rate: f32,
    pub speed: f32,
    pub skill: bool,
    pub weights: [f32; 5],
    pub times: [f32; 5],
    pub allows: [bool; 5],
    pub chances: [u8; 5],
    pub actor_flags: u16,
    pub shared_const: f32,
    pub shared_table: [u32; 5],
    pub random_pick: u32,
    pub weighted_roll: u32,
    pub debug: bool,
}
pub fn select_power_attack(input: f32, limit: f32, a: &AttackInputs, log: &mut Log) -> u32 {
    let mut selected: u32 = 255;
    let mut count = 0usize;
    let mut weights = [false; 5];
    let mut choices = [255u32; 5];
    log.rec("blocked_query()");
    if a.blocked {
        return 255;
    }
    if !a.ready {
        log.rec("prepare()");
    }
    let special = a.special && !(input <= limit);
    let scale = if special { a.context_scale } else { 1.0 };
    let mut actor_rate = a.actor_rate;
    if actor_rate <= 0.0 {
        actor_rate = 1.0;
    }
    let base = scale * limit;
    for i in 0..5 {
        let weight = a.weights[i];
        if weight > 1.0 && !a.skill {
            continue;
        }
        let threshold = (weight * scale).max(base);
        let time = a.times[i];
        if time < 0.0 {
            continue;
        }
        let direction = (i + 92) as u32;
        if (a.context_flags & 1) != 0 && !a.allows[i] {
            continue;
        }
        let candidate = input + time * a.speed / actor_rate;
        if !(candidate <= threshold
            && (weight <= base || (threshold as f64 * 0.66f32 as f64) < candidate as f64))
        {
            continue;
        }
        choices[count] = direction;
        count += 1;
        weights[i] = true;
    }
    if count == 0 {
        return 255;
    }
    if count == 1 {
        selected = choices[0];
    } else if special && (a.context_flags & 1) == 0 {
        selected = choices[(a.random_pick as usize) % count];
    }
    if selected == 255 {
        if (a.context_flags & 1) == 0 {
            let mut preference: Option<usize> = None;
            if weights[2] && input < a.shared_const {
                preference = Some(2);
            } else if weights[1] && input > limit * 1.25 {
                preference = Some(1);
            } else if weights[3] && (a.actor_flags & 4) != 0 {
                preference = Some(3);
            } else if weights[4] && (a.actor_flags & 8) != 0 {
                preference = Some(4);
            } else if weights[0] {
                preference = Some(0);
            }
            if let Some(p) = preference {
                selected = a.shared_table[p];
            }
        }
        if selected == 255 {
            let mut total: u32 = 0;
            for i in 0..count {
                total += a.chances[(choices[i] - 92) as usize] as u32;
            }
            if total > 0 {
                let choice = a.weighted_roll;
                let mut sum: u32 = 0;
                for i in 0..count {
                    sum += a.chances[(choices[i] - 92) as usize] as u32;
                    if choice <= sum {
                        selected = choices[i];
                        break;
                    }
                }
            }
        }
    }
    if a.debug {
        log.rec("debug_label_line()");
    }
    selected
}

// 0x007d5780: waiting-state tick: if field10 != 1 return. obj = owner
// query 2. If the clock expired: reset sibling, return. elapsed =
// clock elapsed; if elapsed > 0.5 and ready_check(value_a(), value_b())
// (the epsilon >= comparison of f.rs's family): reset sibling, return.
// If (obj present and obj.query()) or flag50: if field14 == 2: field18 =
// 2; field14 = 3; call the sibling at 0x70-offset family (advance); then
// call the sibling step (always inside the outer if).
pub struct WaitingState {
    pub field10: i32,
    pub field14: i32,
    pub field18: i32,
    pub flag50: bool,
}
pub fn waiting_tick(
    s: &mut WaitingState,
    expired: bool,
    elapsed: f32,
    ready: bool,
    obj_query: bool,
    has_obj: bool,
    log: &mut Log,
) {
    if s.field10 != 1 {
        return;
    }
    log.rec("owner_query2()");
    if expired {
        log.rec("reset_sibling()");
        return;
    }
    if elapsed > 0.5 {
        log.rec("ready_check()");
        if ready {
            log.rec("reset_sibling()");
            return;
        }
    }
    if (has_obj && obj_query) || s.flag50 {
        if s.field14 == 2 {
            s.field18 = 2;
            s.field14 = 3;
            log.rec("advance_sibling()");
        }
        log.rec("step_sibling()");
    }
}

// 0x007d6500: constructor: the three blocks default-construct (ints zero,
// point = zero point, floats zero); the body is empty.
pub fn block_state_new() -> ([i32; 4], [f32; 3], [f32; 10]) {
    ([0; 4], [0.0; 3], [0.0; 10])
}

// 0x007d65e0: get position: p = owner position query; if !p: out = zero
// point; return out. env = owner.holder.field118; compute the position
// via the helper (temp, owner object query, p, arg, env, 0.0, 0); out =
// temp; return out.
pub fn get_position(
    position_query: Option<[f32; 3]>,
    computed: [f32; 3],
    log: &mut Log,
) -> [f32; 3] {
    let p = match position_query {
        None => return [0.0; 3],
        Some(p) => p,
    };
    let _ = p;
    log.rec("compute_position(temp,owner,p,arg,env,0.0,0)");
    computed
}

// 0x007d6670: get vector by mode: mode 3: out = stored vector, true;
// modes 1 and 2: stored = recompute(arg) (the sibling above); out =
// stored; true; anything else: false (out untouched).
pub fn vector_by_mode(
    mode: i32,
    stored: &mut [u32; 3],
    recomputed: [u32; 3],
    log: &mut Log,
) -> Option<[u32; 3]> {
    match mode {
        3 => Some(*stored),
        1 | 2 => {
            log.rec("recompute(arg)");
            *stored = recomputed;
            Some(*stored)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remove_by_id_paths() {
        let mut log = Log::default();
        let mut nodes = vec![
            Some(ListEntry { id: 1, has_extra: false }),
            Some(ListEntry { id: 7, has_extra: true }),
            Some(ListEntry { id: 2, has_extra: false }),
        ];
        let mut global = 99;
        remove_by_id(&mut nodes, 7, &mut global, &mut log);
        // prev exists -> truncate after prev (nodes[0] kept, rest dropped)
        assert_eq!(nodes.len(), 1);
        let mut nodes2 = vec![
            Some(ListEntry { id: 7, has_extra: false }),
            Some(ListEntry { id: 7, has_extra: false }),
            Some(ListEntry { id: 3, has_extra: false }),
        ];
        remove_by_id(&mut nodes2, 7, &mut global, &mut log);
        assert_eq!(nodes2.len(), 1);
        assert_eq!(nodes2[0].as_ref().unwrap().id, 3);
    }

    #[test]
    fn drain_and_flush() {
        let mut log = Log::default();
        let mut nodes = vec![Some(1), Some(2)];
        let mut handle = 5;
        drain_list(&mut nodes, &mut handle, &mut log);
        assert_eq!(handle, 0);
        assert_eq!(nodes, vec![None]);
        let mut shared = 0.0;
        let mut items = vec![Some(FlushItem { kind: 1, byte8: 3, byte9: 1, has_extra: true })];
        let acts = flush_list(1, false, true, true, &mut items, &mut shared, 2.0, &mut log);
        assert_eq!(acts, vec!["head_clamp_bytes"]);
        let acts2 = flush_list(1, false, true, false, &mut items, &mut shared, 2.0, &mut log);
        assert!(acts2.is_empty());
        assert_eq!(shared, 2.0);
    }

    #[test]
    fn attack_selection() {
        let mut log = Log::default();
        let mut a = AttackInputs {
            blocked: false, ready: true, special: false, context_scale: 1.0,
            context_flags: 0, actor_rate: 1.0, speed: 1.0, skill: true,
            weights: [0.5; 5], times: [0.0; 5], allows: [true; 5],
            chances: [1; 5], actor_flags: 0, shared_const: 0.0,
            shared_table: [92, 93, 94, 95, 96], random_pick: 0, weighted_roll: 0,
            debug: false,
        };
        // all five qualify, not special -> preference: weights[0] -> table[0]
        assert_eq!(select_power_attack(0.0, 10.0, &a, &mut log), 92);
        a.weights = [0.0; 5];
        a.times = [-1.0; 5];
        assert_eq!(select_power_attack(0.0, 10.0, &a, &mut log), 255);
        a.blocked = true;
        assert_eq!(select_power_attack(0.0, 10.0, &a, &mut log), 255);
    }

    #[test]
    fn waiting_and_modes() {
        let mut log = Log::default();
        let mut s = WaitingState { field10: 1, field14: 2, field18: 0, flag50: false };
        waiting_tick(&mut s, false, 0.1, false, true, true, &mut log);
        assert_eq!((s.field14, s.field18), (3, 2));
        let mut s2 = WaitingState { field10: 2, field14: 2, field18: 0, flag50: false };
        waiting_tick(&mut s2, true, 0.0, false, false, false, &mut log);
        assert_eq!(s2.field14, 2);
        let mut stored = [1, 2, 3];
        assert_eq!(vector_by_mode(3, &mut stored, [9; 3], &mut log), Some([1, 2, 3]));
        assert_eq!(vector_by_mode(1, &mut stored, [9; 3], &mut log), Some([9; 3]));
        assert_eq!(vector_by_mode(0, &mut stored, [9; 3], &mut log), None);
    }
}
