//! Batch D drafts.
use super::Log;

// 0x007cf180: process item: if the item is present and the form-type check
// on its field00 passes: if its byte04 is set: p = item.field0c; if p is
// present and the busy check fails and the manager submit(1, p, 1, 0, 0)
// fails, clear byte04. Then if item.child14 is present, call the child's
// reset. Then call the register worker with (child14, item) regardless.
pub struct ProcessItem {
    pub field00: i32,
    pub byte04: u8,
    pub field0c: bool,
    pub has_child: bool,
}
pub fn process_item(
    item: Option<&mut ProcessItem>,
    type_check_ok: bool,
    busy: bool,
    submit_ok: bool,
    log: &mut Log,
) {
    let it = match item {
        None => return,
        Some(i) => i,
    };
    if !type_check_ok {
        return;
    }
    if it.byte04 != 0 {
        if it.field0c && !busy && !submit_ok {
            log.rec("manager_submit(1,p,1,0,0)");
            it.byte04 = 0;
        } else if it.field0c && !busy {
            log.rec("manager_submit(1,p,1,0,0)");
        }
    }
    if it.has_child {
        log.rec("child_reset()");
    }
    log.rec("register(child,item)");
}

// 0x007cf210: hit-data init: action = 0x10, success/flag5/flag6/flag7 =
// false, code8 = code9 = 0, target = null, value = 0x49, object = a newly
// constructed procedure-state object (its own constructor runs the reset),
// armor = 0.0, override = 0.0, health = 0.0, in that assignment order after
// the object construction point in the canon sequence (object is created
// between value and armor assignments).
#[derive(Default, Debug, PartialEq)]
pub struct HitDataInit {
    pub action: i32,
    pub success: bool,
    pub flag5: bool,
    pub flag6: bool,
    pub flag7: bool,
    pub code8: u8,
    pub code9: u8,
    pub has_target: bool,
    pub value: i32,
    pub has_object: bool,
    pub armor: f32,
    pub override_points: f32,
    pub health: f32,
}
pub fn hit_data_init(log: &mut Log) -> HitDataInit {
    let mut h = HitDataInit::default();
    h.action = 0x10;
    h.success = false;
    h.code8 = 0;
    h.code9 = 0;
    h.has_target = false;
    h.value = 0x49;
    log.rec("new_procedure_state()");
    h.has_object = true;
    h.armor = 0.0;
    h.override_points = 0.0;
    h.health = 0.0;
    h
}

// 0x007cfb80: constructor thunk: run the hit-data init above, return this.
pub fn hit_data_ctor(log: &mut Log) -> HitDataInit {
    hit_data_init(log)
}

// 0x007cf1f0: free field at 0x14: if it is non-null, free it through the
// shared heap and clear the field; if null, do nothing.
pub fn free_field14(field: &mut bool, log: &mut Log) {
    if *field {
        log.rec("heap_free(p)");
        *field = false;
    }
}

// 0x007cf350: return (field04 || field00) != 0 ? field00 : 0.
pub fn first_if_any(field00: i32, field04: i32) -> i32 {
    if field04 != 0 || field00 != 0 {
        field00
    } else {
        0
    }
}

// 0x007cf370: chain walk: null this -> null; if next is null and value is
// null -> null; if next is null -> value; else recurse into next. Modelled
// on a slice of (has_value, value) nodes in chain order.
pub fn chain_terminal(nodes: &[Option<i32>], start: Option<usize>) -> Option<i32> {
    // recursion reaches the last node and returns its stored value
    // (a null start returns null before any node is read).
    let start = start?;
    nodes[start..].last().copied().flatten()
}

// 0x007cf990: q = argument or (if null) the stored pointer; return 1 iff q
// is present and *q <= 2, else 0.
pub fn small_value_check(stored: Option<u32>, argument: Option<u32>) -> u8 {
    let q = argument.or(stored);
    match q {
        Some(v) if v <= 2 => 1,
        _ => 0,
    }
}

// 0x007d06c0: teardown: call the sibling teardown first; if sub10 present
// call its release; f14 = 0, f18 = 0, field0c = 0, sub10 = null; if field28
// present, free it and clear; if field2c present, free it and clear.
pub struct TeardownState {
    pub has_sub: bool,
    pub f14: f32,
    pub f18: f32,
    pub field0c: i32,
    pub has28: bool,
    pub has2c: bool,
}
pub fn teardown(state: &mut TeardownState, log: &mut Log) {
    log.rec("sibling_teardown()");
    if state.has_sub {
        log.rec("sub_release()");
    }
    state.f14 = 0.0;
    state.f18 = 0.0;
    state.field0c = 0;
    state.has_sub = false;
    if state.has28 {
        log.rec("free(field28)");
        state.has28 = false;
    }
    if state.has2c {
        log.rec("free(field2c)");
        state.has2c = false;
    }
}

// 0x007d0a60: destructor: run the teardown above (its body is that call
// alone, before the base destructor seam).
pub fn owner_destructor(state: &mut TeardownState, log: &mut Log) {
    teardown(state, log);
}

// 0x007d0800: store first at 0x40, second at 0x44, then call the refresh
// with (true, true).
pub fn store_pair_and_refresh(log: &mut Log) -> (bool, bool) {
    log.rec("store(first,0x40)");
    log.rec("store(second,0x44)");
    log.rec("refresh(true,true)");
    (true, true)
}

// 0x007d0830: task arm: field20 = p; if no timer, return; enqueue the item
// (or null when the task is empty); if field18 == 0.0: while a timer exists
// and more: if the shared clock value <= timer.field38 break; more =
// advance(). Modelled with the timer thresholds as a value list.
pub struct ArmTask {
    pub field20: i32,
    pub field18: f32,
    pub has_item: bool,
    pub has_next: bool,
}
pub fn arm_task(
    task: &mut ArmTask,
    p: i32,
    timer_thresholds: &[i32],
    clock: i32,
    advance_results: &[bool],
    log: &mut Log,
) {
    task.field20 = p;
    // canon: no timer pointer -> return before enqueue
    // (modelled by an empty thresholds slice meaning "no timer")
    if timer_thresholds.is_empty() {
        return;
    }
    log.rec(if !task.has_next && !task.has_item {
        "enqueue(null)"
    } else {
        "enqueue(item)"
    });
    if task.field18 == 0.0 {
        let mut more = true;
        let mut idx = 0;
        while idx < timer_thresholds.len() && more {
            if clock <= timer_thresholds[idx] {
                break;
            }
            more = advance_results.get(idx).copied().unwrap_or(false);
            idx += 1;
        }
    }
}

// 0x007d1800: constructor: base default-constructs (controller/status/name
// null); ref = r, bound = b, value byte = 0; if ref present, call
// ref.register(1).
pub struct BoundRef {
    pub has_ref: bool,
    pub has_bound: bool,
    pub value: u8,
}
pub fn bound_ref_new(has_ref: bool, has_bound: bool, log: &mut Log) -> BoundRef {
    let out = BoundRef { has_ref, has_bound, value: 0 };
    if has_ref {
        log.rec("ref_register(1)");
    }
    out
}

// 0x007d1870: if the stored target equals the argument reference: clear it,
// set the message to the cleared-target text, set state = 1.
pub struct TargetWatch {
    pub target_id: u32,
    pub has_target: bool,
    pub message: &'static str,
    pub state: i32,
}
pub fn clear_matching_target(watch: &mut TargetWatch, ref_id: u32, has_ref: bool) {
    let pointers_equal = match (watch.has_target, has_ref) {
        (false, false) => true,
        (true, true) => watch.target_id == ref_id,
        _ => false,
    };
    if pointers_equal {
        watch.has_target = false;
        watch.message = "Targeted reference pointer was cleared";
        watch.state = 1;
    }
}

// 0x007d19e0: save: call the base save with the buffer; write the reference
// (size-class 0), write the base object (size-class 0), write the flag byte
// (1 byte, flag 0), in that order.
pub fn save_procedure(log: &mut Log) {
    log.rec("base_save(buffer)");
    log.rec("write_ptr(reference,0)");
    log.rec("write_ptr(base_object,0)");
    log.rec("write(flag,1,0)");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hit_data_defaults() {
        let mut log = Log::default();
        let h = hit_data_init(&mut log);
        assert_eq!((h.action, h.value, h.has_object), (0x10, 0x49, true));
        let mut log = Log::default();
        let _ = hit_data_ctor(&mut log);
        assert_eq!(log.0, vec!["new_procedure_state()"]);
    }

    #[test]
    fn teardown_order() {
        let mut log = Log::default();
        let mut s = TeardownState { has_sub: true, f14: 1.0, f18: 2.0, field0c: 3, has28: true, has2c: false };
        teardown(&mut s, &mut log);
        assert_eq!(log.0, vec!["sibling_teardown()", "sub_release()", "free(field28)"]);
        assert!(!s.has_sub && s.f14 == 0.0);
    }

    #[test]
    fn small_queries() {
        assert_eq!(first_if_any(5, 0), 5);
        assert_eq!(first_if_any(0, 0), 0);
        assert_eq!(first_if_any(0, 3), 0);
        assert_eq!(small_value_check(Some(2), None), 1);
        assert_eq!(small_value_check(Some(2), Some(9)), 0);
        assert_eq!(small_value_check(None, None), 0);
        let mut log = Log::default();
        let mut field = false;
        free_field14(&mut field, &mut log);
        assert!(log.0.is_empty());
    }

    #[test]
    fn arm_task_loop() {
        let mut log = Log::default();
        let mut t = ArmTask { field20: 0, field18: 0.0, has_item: true, has_next: false };
        arm_task(&mut t, 7, &[10, 20], 30, &[true, false], &mut log);
        assert_eq!(t.field20, 7);
        assert_eq!(log.0, vec!["enqueue(item)"]);
        let mut t2 = ArmTask { field20: 0, field18: 1.0, has_item: false, has_next: false };
        arm_task(&mut t2, 1, &[], 0, &[], &mut log);
        assert_eq!(t2.field20, 1);
    }

    #[test]
    fn target_watch_text() {
        let mut w = TargetWatch { target_id: 4, has_target: true, message: "", state: 0 };
        clear_matching_target(&mut w, 4, true);
        assert_eq!(w.state, 1);
        assert_eq!(w.message, "Targeted reference pointer was cleared");
        let mut w2 = TargetWatch { target_id: 4, has_target: true, message: "", state: 0 };
        clear_matching_target(&mut w2, 5, true);
        assert_eq!(w2.state, 0);
    }
}
