//! Batch T drafts.
use super::Log;

// 0x007cb510: clear matching impacts: if field f8 == arg: flag =
// bit10 of flags_c0; field f8 = 0; if flag: call the debug sibling.
// Walk the sentinel list at 0x80: guarded by (head.next or head.item);
// loop: next = cur.next; if !next and no item: break; item = cur.item;
// cur = next; if item.key != arg: continue; call the debug sibling;
// break. If field f4 == arg: call the debug sibling. node = field138;
// if node and node.key == arg: ref = node.ref; if ref: decrement its
// count; on zero call delete-this. Heap-free the node; field138 = null.
pub struct ClearState {
    pub field_f8: i32,
    pub field_f4: i32,
    pub flags_c0: u32,
    pub has_node138: bool,
}
pub fn clear_matching(
    s: &mut ClearState,
    arg: i32,
    list_keys: &[Option<i32>],
    node_key: Option<i32>,
    node_ref_count: Option<i32>,
    log: &mut Log,
) {
    if s.field_f8 == arg {
        let flag = (s.flags_c0 >> 10) & 1 == 1;
        s.field_f8 = 0;
        if flag {
            log.rec("debug_sibling()");
        }
    }
    // sentinel walk over (item, next) pairs; the list is given as the
    // sequence of node items in order
    for key in list_keys {
        match key {
            None => break,
            Some(k) => {
                if *k != arg {
                    continue;
                }
                log.rec("debug_sibling()");
                break;
            }
        }
    }
    if s.field_f4 == arg {
        log.rec("debug_sibling()");
    }
    if s.has_node138 && node_key == Some(arg) {
        if let Some(count) = node_ref_count {
            if count - 1 == 0 {
                log.rec("ref_delete_this()");
            }
        }
        log.rec("heap_free(node)");
        s.has_node138 = false;
    }
}

// 0x007cf9b0: camera point (member, scale): if the global player equals
// the thread-local cached player: rec = thread-local rec; else rec =
// player.holder ? player.holder.rec : null. out = rec ? rec position
// pointer target : the shared default bound center (rec position falls
// back when the rec's pointer is null — modelled by the seam value).
// thing = this.thing; if (thing and thing.obj) or the global object:
// target starts as the zero point; the chosen object (thing.obj first,
// else the global) provides: if its rec (virtual) present: target =
// rec position; else target = its position (virtual). d = target -
// out; len = length (d); out += d * len * scale * 0.01 (component order
// in canon: ((d * len) * scale) * 0.01). Return out.
pub fn camera_point(
    same_player: bool,
    thread_rec_pos: [f32; 3],
    player_rec_pos: Option<[f32; 3]>,
    thing_obj: Option<Option<[f32; 3]>>,
    global_obj: Option<Option<[f32; 3]>>,
    scale: f32,
) -> [f32; 3] {
    let mut out = if same_player {
        thread_rec_pos
    } else {
        player_rec_pos.unwrap_or([0.0; 3])
    };
    let chosen = thing_obj.or(global_obj);
    if let Some(rec_or_pos) = chosen {
        let target = rec_or_pos.unwrap_or([0.0; 3]);
        let d = [target[0] - out[0], target[1] - out[1], target[2] - out[2]];
        let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
        out = [
            out[0] + ((d[0] * len) * scale) * 0.01,
            out[1] + ((d[1] * len) * scale) * 0.01,
            out[2] + ((d[2] * len) * scale) * 0.01,
        ];
    }
    out
}

// 0x007cff00: drain queue: empty returns. first = current (volatile
// read); null returns. Remove the head (delete item; promote the next
// node). If field24: manager lookup (1, 0) then its reset call;
// field24 = 0. Loop while the global check returns false: item =
// current; null returns. If item.target present and (target virtual
// (0) true or (item flag6 and target float > global threshold)):
// remove the head; else: if item flag6: swap the global manager to the
// alternate; call the global notify (0x19, 1); return.
pub struct QueueItem {
    pub has_target: bool,
    pub target_virtual: bool,
    pub flag6: bool,
    pub target_float: f32,
}
pub fn drain_queue(
    items: &[QueueItem],
    start: usize,
    field24: &mut i32,
    check_results: &[bool],
    threshold: i32,
    log: &mut Log,
) {
    if start >= items.len() {
        return;
    }
    log.rec("remove_head()");
    let mut idx = start + 1;
    if *field24 != 0 {
        log.rec("manager_lookup(1,0)_reset()");
        *field24 = 0;
    }
    let mut check_i = 0usize;
    loop {
        let check = check_results.get(check_i).copied().unwrap_or(true);
        check_i += 1;
        if check {
            break;
        }
        if idx >= items.len() {
            return;
        }
        let it = &items[idx];
        if it.has_target && (it.target_virtual || (it.flag6 && it.target_float > threshold as f32)) {
            log.rec("remove_head()");
            idx += 1;
        } else {
            if it.flag6 {
                log.rec("swap_global_manager()");
                log.rec("global_notify(0x19,1)");
            }
            return;
        }
    }
}

// 0x007d18a0: debug print state: switch on the signed anim state: -1
// prints text A; 0 prints nothing; 1 prints B; 2 prints C; 3 prints D
// (other values print nothing). If target present: pos = target
// position (virtual); the name resolution uses a global guard byte: if
// clear: set it; s = target virtual name; clear it; if s length > 0:
// name = target virtual name (called again); else name = target
// fallback name. If the guard was already set: name = target fallback
// name (volatile read of target). Print (format, name, target form id,
// pos x, y, z). The format strings are canon text resources, kept as
// seam tags.
pub fn debug_print_state(
    anim_state: i8,
    has_target: bool,
    guard_set: bool,
    name_len: usize,
    log: &mut Log,
) {
    match anim_state {
        -1 => log.rec("print(text_state_neg1)"),
        1 => log.rec("print(text_state_1)"),
        2 => log.rec("print(text_state_2)"),
        3 => log.rec("print(text_state_3)"),
        _ => {}
    }
    if has_target {
        log.rec("target_position()");
        if !guard_set {
            log.rec("guard_set()");
            log.rec("target_virtual_name()");
            log.rec("guard_clear()");
            if name_len > 0 {
                log.rec("target_virtual_name()");
            } else {
                log.rec("target_fallback_name()");
            }
        } else {
            log.rec("target_fallback_name()");
        }
        log.rec("print(fmt_target,name,form_id,pos)");
    }
}

// 0x007d1e40: compute point: if !flag14 and the target (sibling getter)
// is null: return the zero point. anim = owner.process.anim; scale =
// flag30 ? shared constant : 1; s = anim speed * scale. If !flag14:
// result = path helper A (context, target, 0, anim, s, flag30); else
// result = path helper B (context, &stored point, 0, anim, s, flag30).
// Return result. The two context/target getters are each called again
// inside the argument lists in canon (context twice in branch B: once
// per argument evaluation — order: context getter, then the rest).
pub fn compute_point(
    flag14: bool,
    has_target: bool,
    flag30: bool,
    anim_speed: f32,
    shared_const: f32,
    log: &mut Log,
) -> Option<f32> {
    if !flag14 && !has_target {
        return None;
    }
    let scale = if flag30 { shared_const } else { 1.0 };
    let s = anim_speed * scale;
    if !flag14 {
        log.rec("path_helper_a(ctx,target,0,anim,s,flag)");
    } else {
        log.rec("path_helper_b(ctx,&point,0,anim,s,flag)");
    }
    Some(s)
}

// 0x007d20c0: grenade procedure point: actor = getter A; target =
// getter B; manager = owner manager; item = manager select (actor);
// form = item sound pointer; result = false. If active: if the arc
// helper (actor, target, item, *input, origin, zero point, &category,
// &destination, -1) returns nonzero: output = destination; result =
// true. Else: if the direct helper (getter A again, getter B again,
// manager select (actor) again, input, &category, &destination, -1)
// nonzero: output = destination; result = true. If result and form
// present: position = active ? origin : (destination with z replaced
// by target position z); distance = the distance helper (item, *input,
// position, category, 0); if the validate sibling (form, &position,
// distance) fails: result = false. If !result and active: owner
// process set (true); reset (state = 2). Return result.
pub struct GrenadeState {
    pub active: bool,
    pub origin: [f32; 3],
    pub destination: [f32; 3],
    pub state: i32,
    pub process_flag: bool,
}
pub fn grenade_point(
    s: &mut GrenadeState,
    arc_ok: bool,
    direct_ok: bool,
    computed_destination: [f32; 3],
    has_form: bool,
    target_pos_z: f32,
    validate_ok: bool,
    log: &mut Log,
) -> (bool, Option<[f32; 3]>) {
    log.rec("manager_select(actor)");
    log.rec("item_sound()");
    let mut result = false;
    let mut output = None;
    if s.active {
        log.rec("arc_helper(actor,target,item,input,origin,zero,&cat,&dest,-1)");
        if arc_ok {
            s.destination = computed_destination;
            output = Some(s.destination);
            result = true;
        }
    } else {
        log.rec("direct_helper(actor,target,select_again,input,&cat,&dest,-1)");
        if direct_ok {
            s.destination = computed_destination;
            output = Some(s.destination);
            result = true;
        }
    }
    if result && has_form {
        let position = if s.active {
            s.origin
        } else {
            let mut p = s.destination;
            p[2] = target_pos_z;
            p
        };
        log.rec("distance_helper(item,input,position,cat,0)");
        let _ = position;
        if !validate_ok {
            log.rec("validate_sibling(form,&position,distance)");
            result = false;
        } else {
            log.rec("validate_sibling(form,&position,distance)");
        }
    }
    if !result && s.active {
        s.process_flag = true;
        s.state = 2;
        log.rec("process_set(true)");
        log.rec("reset_state_2()");
    }
    (result, output)
}

// 0x007d2c70: fail check: if the global byte set, return. p = context
// position (virtual); d = stored pos - *p; dist2 = squared length; if
// !(dist2 >= limit * limit) return (note the negated comparison: NaN
// distances also return). If the context check fails: failed = true.
pub fn fail_check(
    global_byte: bool,
    stored_pos: [f32; 3],
    ctx_pos: [f32; 3],
    limit: f32,
    ctx_check: bool,
    failed: &mut bool,
    log: &mut Log,
) {
    if global_byte {
        return;
    }
    log.rec("ctx_position()");
    let d = [stored_pos[0] - ctx_pos[0], stored_pos[1] - ctx_pos[1], stored_pos[2] - ctx_pos[2]];
    let dist2 = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
    if !(dist2 >= limit * limit) {
        return;
    }
    log.rec("ctx_check()");
    if !ctx_check {
        *failed = true;
    }
}

// 0x007d2d40: within-range check: offset = zero point. If the target
// getter returns non-null and (target flags query & 0xf) != 0: target
// offset virtual (&offset); offset.z = 0; p = target position + offset;
// if stored value < 0: stored = distance helper (actor, target, 0);
// r = stored; d = actor position - p; return squared length >= r * r.
// Else return false. The getters are called repeatedly in canon (target
// getter five times, actor getter three times).
pub fn within_range(
    has_target: bool,
    target_flags: u32,
    target_offset: [f32; 3],
    target_pos: [f32; 3],
    actor_pos: [f32; 3],
    stored: &mut f32,
    distance_value: f32,
    log: &mut Log,
) -> bool {
    if has_target && (target_flags & 0xf) != 0 {
        log.rec("target_offset_virtual(&off)");
        let mut off = target_offset;
        off[2] = 0.0;
        let p = [target_pos[0] + off[0], target_pos[1] + off[1], target_pos[2] + off[2]];
        if *stored < 0.0 {
            *stored = distance_value;
            log.rec("distance_helper(actor,target,0)");
        }
        let r = *stored;
        let d = [actor_pos[0] - p[0], actor_pos[1] - p[1], actor_pos[2] - p[2]];
        let len_sq = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
        return len_sq >= r * r;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clear_walk() {
        let mut log = Log::default();
        let mut s = ClearState { field_f8: 5, field_f4: 5, flags_c0: 1 << 10, has_node138: true };
        clear_matching(&mut s, 5, &[Some(1), Some(5), Some(5)], Some(5), Some(1), &mut log);
        assert_eq!(s.field_f8, 0);
        assert!(!s.has_node138);
        assert_eq!(log.0.iter().filter(|t| **t == "debug_sibling()").count(), 3);
        assert!(log.0.iter().any(|t| *t == "ref_delete_this()"));
    }

    #[test]
    fn camera_math() {
        let out = camera_point(true, [0.0; 3], None, Some(Some([10.0, 0.0, 0.0])), None, 1.0);
        assert!((out[0] - 1.0).abs() < 1e-6 && out[1] == 0.0 && out[2] == 0.0);
        let out2 = camera_point(false, [0.0; 3], Some([5.0, 0.0, 0.0]), None, None, 1.0);
        assert_eq!(out2, [5.0, 0.0, 0.0]);
    }

    #[test]
    fn grenade_fail_reset() {
        let mut log = Log::default();
        let mut s = GrenadeState { active: true, origin: [0.0; 3], destination: [0.0; 3], state: 0, process_flag: false };
        let (r, _o) = grenade_point(&mut s, false, false, [1.0; 3], false, 0.0, true, &mut log);
        assert!(!r);
        assert_eq!(s.state, 2);
        assert!(s.process_flag);
    }

    #[test]
    fn range_checks() {
        let mut stored = -1.0f32;
        let mut log = Log::default();
        assert!(within_range(true, 1, [0.0; 3], [0.0; 3], [10.0, 0.0, 0.0], &mut stored, 3.0, &mut log));
        assert_eq!(stored, 3.0);
        let mut failed = false;
        fail_check(false, [3.0, 0.0, 0.0], [0.0; 3], 2.0, false, &mut failed, &mut log);
        assert!(failed);
    }
}
