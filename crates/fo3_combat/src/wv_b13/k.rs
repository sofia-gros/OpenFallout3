//! Batch K drafts (medium bodies).
use super::Log;

// 0x007c7f40: fill update record: dst = the record at 0x12c; if its empty
// query fails: src = middle.field98; if src present: id = src.field0c;
// build a temp record via the factory (id, 0, 0x40000102, 1); copy the
// temp's three fields (00, 04 byte, 08) into dst.
pub fn fill_update_record(
    dst: &mut (i32, u8, i32),
    dst_empty: bool,
    src_id: Option<i32>,
    factory: impl Fn(i32) -> (i32, u8, i32),
    log: &mut Log,
) {
    log.rec("record_empty_query()");
    if !dst_empty {
        if let Some(id) = src_id {
            log.rec("record_factory(id,0,0x40000102,1)");
            *dst = factory(id);
        }
    }
}

// 0x007c7fa0: sound restart: if sound.playing(): sound.restart_a(); if
// sound.playing() (queried again): sound.restart_b().
pub fn sound_restart(playing_first: bool, playing_second: bool, log: &mut Log) {
    log.rec("sound_playing()");
    if playing_first {
        log.rec("sound_restart_a()");
        log.rec("sound_playing()");
        if playing_second {
            log.rec("sound_restart_b()");
        }
    }
}

// 0x007c8ac0: eligibility gate: base = effect ? effect.base_at_offset
// (only when kind == 2) : null; if base: shape = base.shape; if shape: if
// shape is of the special kind OR shape form type != 0x1e OR the ref has
// an owner, return false. Then if target && effect: type = effect type
// (7-bit); if type == 0x1a or 0x1c: if target mode != 0x20000: if target
// mode != 0x10000 return false; if target bit0 return false; if target
// bit9 return false. Return true.
pub struct GateInputs {
    pub effect_kind2_base: bool,
    pub has_shape: bool,
    pub shape_special_kind: bool,
    pub shape_form_type: u32,
    pub ref_has_owner: bool,
    pub has_target: bool,
    pub effect_type: u32,
    pub target_mode: u32,
    pub target_bit0: bool,
    pub target_bit9: bool,
}
pub fn eligibility_gate(g: &GateInputs) -> bool {
    if g.effect_kind2_base && g.has_shape {
        if g.shape_special_kind || g.shape_form_type != 0x1e || g.ref_has_owner {
            return false;
        }
    }
    if g.has_target {
        let t = g.effect_type & 0x7f;
        if t == 0x1a || t == 0x1c {
            if g.target_mode != 0x20000 {
                if g.target_mode != 0x10000 {
                    return false;
                }
                if g.target_bit0 {
                    return false;
                }
                if g.target_bit9 {
                    return false;
                }
            }
        }
    }
    true
}

// 0x007c9630: cell rebind: call the sibling with the argument; rebind
// field_f4 and field_f8 through the form lookup (each only if present);
// if the inserter at 0x13c is present, call it with the argument; if
// arg.version() >= 0xe: walk the ref list from its head node: for each
// node with a slot: ref = *slot; rebind it through the lookup; store it
// back; if the result is present, call ref.set_flag(true).
pub fn cell_rebind(
    has_inserter: bool,
    arg_version: u8,
    slots: &mut [Option<bool>],
    has_field_f4: bool,
    has_field_f8: bool,
    log: &mut Log,
) {
    log.rec("sibling(arg)");
    if has_field_f4 {
        log.rec("rebind(field_f4)");
    }
    if has_field_f8 {
        log.rec("rebind(field_f8)");
    }
    if has_inserter {
        log.rec("inserter(arg)");
    }
    if arg_version >= 0xe {
        for slot in slots.iter_mut() {
            if slot.is_some() {
                log.rec("rebind(slot_ref)");
                if *slot == Some(true) {
                    log.rec("ref_set_flag(true)");
                }
            }
        }
    }
}

// 0x007c9cd0: recursive world-position search: null object returns false;
// found = false; if the object is of the target kind: found = true, out =
// object world translate; node = object as node; if node: for i in
// 0..child_count while !found: found |= recurse(child_i, out). Return
// found. (The recursion is this same function.)
pub struct SearchNode {
    pub is_target_kind: bool,
    pub world_translate: [f32; 3],
    pub children: Vec<SearchNode>,
    pub is_node: bool,
}
pub fn find_world_position(obj: Option<&SearchNode>, out: &mut [f32; 3]) -> bool {
    let obj = match obj {
        None => return false,
        Some(o) => o,
    };
    let mut found = false;
    if obj.is_target_kind {
        found = true;
        *out = obj.world_translate;
    }
    if obj.is_node {
        let mut i = 0;
        while !found && i < obj.children.len() {
            let child_found = find_world_position(Some(&obj.children[i]), out);
            found |= child_found;
            i += 1;
        }
    }
    found
}

// 0x007ca820: actor tick: delta = clock global; if mode == 4 and flag bit2
// clear: if owner is the player, delta *= scale_query_a(); else if owner
// is the other special owner, delta *= scale_query_b(). If flag bit5 set:
// alpha = field_d8 - delta / form.field90; store; if alpha <= 0 store 0;
// if a 3d object exists, call the fade helper with the stored alpha. Call
// the update slot with delta; field_d0 += delta; call the alpha push
// sibling; if field110 is false: allowed = (owner present and
// owner.query100()) ? owner : null; manager.register(allowed, this);
// field110 = true.
pub struct ActorTick {
    pub field_d8: f32,
    pub field_d0: f32,
    pub field110: bool,
}
pub fn actor_tick(
    t: &mut ActorTick,
    clock_delta: f32,
    mode: i32,
    flag2_clear: bool,
    owner_kind: u8,
    scale_a: f32,
    scale_b: f32,
    flag5_set: bool,
    form_field90: f32,
    has_3d: bool,
    owner_query_ok: bool,
    log: &mut Log,
) {
    let mut delta = clock_delta;
    if mode == 4 && flag2_clear {
        if owner_kind == 1 {
            delta *= scale_a;
        } else if owner_kind == 2 {
            delta *= scale_b;
        }
    }
    if flag5_set {
        let alpha = t.field_d8 - delta / form_field90;
        t.field_d8 = alpha;
        if alpha <= 0.0 {
            t.field_d8 = 0.0;
        }
        if has_3d {
            log.rec("fade_helper(3d,alpha)");
        }
    }
    log.rec("update_slot(delta)");
    t.field_d0 += delta;
    log.rec("alpha_push()");
    if !t.field110 {
        log.rec("manager_register(allowed,this)");
        let _ = owner_query_ok;
        t.field110 = true;
    }
}

// 0x007cb5d0: teardown: while the list at 0x80 is not empty: delete the
// head item; remove the head (the remove step frees the node shell). If
// field118 present: call its cleanup, clear it. If field138 present:
// delete it, clear it.
pub fn teardown_list(items: &mut Vec<u32>, has_118: &mut bool, has_138: &mut bool, log: &mut Log) {
    while !items.is_empty() {
        log.rec("delete(head_item)");
        items.remove(0);
        log.rec("remove_head()");
    }
    if *has_118 {
        log.rec("field118_cleanup()");
        *has_118 = false;
    }
    if *has_138 {
        log.rec("delete(field138)");
        *has_138 = false;
    }
}

// 0x007cbc10: crossing fraction: a = field3c; if !a return false; if
// !(a.flags24 & 2) return false; v1 = a.level_query(); start_z =
// ref.field08 * shared double constant; get ref position; if start_z > v1
// and pos_z <= v1: out = (v1 - start_z) / (pos_z - start_z); return true.
// Else return false.
pub fn crossing_fraction(
    has_a: bool,
    a_flags24: u8,
    level: f32,
    ref_field08: f32,
    constant: f64,
    pos_z: f32,
) -> Option<f32> {
    if !has_a {
        return None;
    }
    if a_flags24 & 2 == 0 {
        return None;
    }
    let start_z = (ref_field08 as f64 * constant) as f32;
    if start_z > level && pos_z <= level {
        return Some((level - start_z) / (pos_z - start_z));
    }
    None
}

// 0x007cf2a0: outer constructor: the inner big object's own constructor has
// already run (it zeroed its fields, cleared the shared global, and its
// pointer starts null — so the release branch below normally sees null;
// the trace is preserved): obj = big.pointer; if obj: decref it, on zero
// call its release, clear the pointer. Then byte38 = 1, fields 3c/40/44 =
// 0. The inner constructor also writes the shared global to 0.
pub struct OuterState {
    pub byte38: u8,
    pub field3c: i32,
    pub field40: i32,
    pub field44: i32,
    pub global: i32,
}
pub fn outer_state_new(big_pointer_refs: Option<i32>, log: &mut Log) -> OuterState {
    if let Some(refs) = big_pointer_refs {
        if refs - 1 == 0 {
            log.rec("big_pointer_release()");
        }
    }
    OuterState { byte38: 1, field3c: 0, field40: 0, field44: 0, global: 0 }
}

// 0x007cf4a0: advance task: result = false; walk the node list from the
// head until the node whose item == current (barrier each step); if such a
// node exists and it has a next: if current present, release it and clear;
// current = next.item; if current and current.field58 > field18, field18 =
// current.field58; if current and current.flag3, player notify(1), else
// the shared byte = 1; result = true. After: if !result and current
// present and its predicate fails: release it, clear it. Return result.
pub struct TaskList {
    pub items: Vec<Option<(f32, bool)>>,
    pub current: Option<usize>,
    pub field18: f32,
}
pub fn advance_task(
    list: &mut TaskList,
    current_predicate_ok: bool,
    log: &mut Log,
) -> bool {
    let mut result = false;
    // find the node index whose item identity equals current (modelled by
    // index identity: current is an index into items).
    let found_idx = list.current;
    if let Some(idx) = found_idx {
        if idx + 1 < list.items.len() {
            if list.current.is_some() {
                log.rec("current_release()");
                list.current = None;
            }
            list.current = Some(idx + 1);
            if let Some((value58, _)) = list.items[idx + 1] {
                if value58 > list.field18 {
                    list.field18 = value58;
                }
            }
            match list.items[idx + 1] {
                Some((_, flag3)) if flag3 => log.rec("player_notify(1)"),
                _ => log.rec("shared_byte_set()"),
            }
            result = true;
        }
    }
    if !result {
        if let Some(ci) = list.current {
            if list.items[ci].is_some() && !current_predicate_ok {
                log.rec("current_release()");
                list.current = None;
            }
        }
    }
    result
}

// 0x007cf550: assign visited object: if the flag is set and the stored ref
// is present, clear it (smart-pointer assign null). If the object is
// present: new = visitor.build(object, true); store it; visitor.visit(
// object, true).
pub fn assign_visited(flag: bool, stored: &mut bool, has_object: bool, log: &mut Log) {
    if flag && *stored {
        log.rec("stored_clear()");
        *stored = false;
    }
    if has_object {
        log.rec("visitor_build(object,true)");
        *stored = true;
        log.rec("visitor_visit(object,true)");
    }
}

// 0x007d0060: pop tail entry: walk nodes from this: a node with no next and
// no item ends the walk (return, outputs untouched); the first node with
// no next (and an item): entry = its item; out_value = entry.field00;
// out_flag = entry.byte05; if entry.field14 present, free it and clear;
// free the entry; run the unlink helper on the entry key (its side effect
// clears the node's next when the item was present); return.
pub struct TailEntry {
    pub value: i32,
    pub flag: u8,
    pub has_extra: bool,
}
pub fn pop_tail(nodes: &[Option<TailEntry>]) -> Option<(i32, u8, Log)> {
    let mut log = Log::default();
    for (i, node) in nodes.iter().enumerate() {
        let is_last = i + 1 == nodes.len();
        if is_last && node.is_none() {
            return None;
        }
        if is_last {
            let entry = node.as_ref().unwrap();
            let out = (entry.value, entry.flag);
            if entry.has_extra {
                log.rec("free(entry_extra)");
            }
            log.rec("free(entry)");
            log.rec("unlink(key)");
            return Some((out.0, out.1, log));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gate_cases() {
        let base = GateInputs {
            effect_kind2_base: true, has_shape: true, shape_special_kind: false,
            shape_form_type: 0x1e, ref_has_owner: false, has_target: true,
            effect_type: 0x1a, target_mode: 0x20000, target_bit0: false, target_bit9: false,
        };
        assert!(eligibility_gate(&base));
        let bad = GateInputs { shape_form_type: 0x10, ..base };
        assert!(!eligibility_gate(&bad));
        let bad2 = GateInputs { target_mode: 0x10000, target_bit0: true, ..base };
        assert!(!eligibility_gate(&bad2));
        let ok2 = GateInputs { target_mode: 0x30000, ..base };
        assert!(!eligibility_gate(&ok2));
    }

    #[test]
    fn search_recursion() {
        let child = SearchNode { is_target_kind: true, world_translate: [1.0, 2.0, 3.0], children: vec![], is_node: false };
        let root = SearchNode { is_target_kind: false, world_translate: [0.0; 3], children: vec![child], is_node: true };
        let mut out = [0.0; 3];
        assert!(find_world_position(Some(&root), &mut out));
        assert_eq!(out, [1.0, 2.0, 3.0]);
        assert!(!find_world_position(None, &mut out));
    }

    #[test]
    fn crossing_and_tick() {
        assert_eq!(crossing_fraction(true, 2, 5.0, 10.0, 1.0, 3.0), Some((5.0 - 10.0) / (3.0 - 10.0)));
        assert_eq!(crossing_fraction(true, 0, 5.0, 10.0, 1.0, 3.0), None);
        let mut log = Log::default();
        let mut t = ActorTick { field_d8: 1.0, field_d0: 0.0, field110: false };
        actor_tick(&mut t, 0.5, 0, false, 0, 1.0, 1.0, true, 2.0, false, false, &mut log);
        assert_eq!(t.field_d8, 0.75);
        assert!(t.field110);
    }

    #[test]
    fn task_and_tail() {
        let mut log = Log::default();
        let mut list = TaskList { items: vec![Some((1.0, false)), Some((5.0, true)), Some((2.0, false))], current: Some(0), field18: 0.0 };
        assert!(advance_task(&mut list, true, &mut log));
        assert_eq!(list.current, Some(1));
        assert_eq!(list.field18, 5.0);
        let nodes = vec![Some(TailEntry { value: 1, flag: 0, has_extra: false }), Some(TailEntry { value: 9, flag: 3, has_extra: true })];
        let (v, f, log2) = pop_tail(&nodes).unwrap();
        assert_eq!((v, f), (9, 3));
        assert_eq!(log2.0.len(), 3);
        assert!(pop_tail(&[None]).is_none());
    }
}
