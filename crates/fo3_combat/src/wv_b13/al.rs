//! Batch AL drafts (250-600-line bodies).
use crate::Log;

// 0x007db110: build and submit flee request (output): a = getter A;
// getter B (discarded). request float local; g = 0; point h = zero
// point (bit-copied components); combat state k = controller state; b
// = 3. Mode switch: 3: h = actor position; g = global const. 0: if the
// capability check (0x18): b = 4. item = k item; if item and item type
// byte == 1 and bit8 of k flags clear and mode != 8: if item space ==
// actor parent cell: h = item position; g = k value helper; delta =
// h - actor position; if delta squared length > (double)g * g: g = 0.
// request = 0; if move state == 1: request = rate. If mode == 1 and
// move state == 1 and target38 present: compute point into pos (a,
// target, &start pos, -1); location construct (&pos, a); if location
// validate (a cell id) and direct helper (a, target, &pos, &start, 0,
// -1): current pos = pos; if output value null: output set (new
// object); output array add (computed point from target position and
// two global settings). Build the request object choice: if the
// global table flag set and the mode-table byte nonzero and bit1 of k
// field88 and !actor check: k init (&f); f mode = mode; e = &f; else
// e = &j (default). d = false; if request < 0: request = -request; d
// = true. a build (e, &current pos, field30, request, output value);
// e field78 = g; e point fields = h components (bit copies). If d: e
// byte at 0x9c = 0. If actor submit (e) fails: fail message = canon
// string; field08 = 1; return false. field60 = -1; new ref = actor
// submitted ref; old = stored ref; refcount swap if different. State
// sibling (b). Return true.
pub struct FleeState {
    pub field60: i32,
    pub field08: i32,
    pub current_pos: [f32; 3],
    pub has_ref: bool,
    pub failure: Option<&'static str>,
}
#[allow(clippy::too_many_arguments)]
pub fn build_flee_request(
    s: &mut FleeState,
    mode: i32,
    capability_check: bool,
    item: Option<(u8, bool, [f32; 3], f32)>,
    flags_k: u32,
    actor_pos: [f32; 3],
    move_state: i32,
    rate: f32,
    has_target38: bool,
    direct_ok: bool,
    computed_pos: [f32; 3],
    output_has_value: bool,
    use_alt_request: bool,
    submit_ok: bool,
    new_ref: bool,
    global_const: f32,
    log: &mut Log,
) -> bool {
    let mut g = 0.0f32;
    let mut h = [0.0f32; 3];
    let mut b = 3;
    match mode {
        3 => {
            h = actor_pos;
            g = global_const;
        }
        0 => {
            if capability_check {
                b = 4;
            }
        }
        _ => {}
    }
    if let Some((ty, same_space, ipos, kval)) = item {
        if ty == 1 && ((flags_k >> 8) & 1) == 0 && mode != 8 && same_space {
            h = ipos;
            g = kval;
            let delta = [h[0] - actor_pos[0], h[1] - actor_pos[1], h[2] - actor_pos[2]];
            let sq = delta[0] * delta[0] + delta[1] * delta[1] + delta[2] * delta[2];
            if (sq as f64) > (g as f64) * (g as f64) {
                g = 0.0;
            }
        }
    }
    let mut request = 0.0f32;
    if move_state == 1 {
        request = rate;
    }
    if mode == 1 && move_state == 1 && has_target38 {
        log.rec("point_helper(a,target,&start,-1)");
        log.rec("location_construct(&pos,a)");
        if direct_ok {
            log.rec("direct_helper(a,target,&pos,&start,0,-1)");
            s.current_pos = computed_pos;
            if !output_has_value {
                log.rec("output_set(new)");
            }
            log.rec("output_add(computed_point)");
        }
    }
    if use_alt_request {
        log.rec("state_init_request(&f)");
        log.rec("f_mode_assign(mode)");
    }
    let mut d = false;
    if request < 0.0 {
        request = -request;
        d = true;
    }
    log.rec("actor_build(e,&current,field30,request,output)");
    log.rec("e_fields_assign(g,h)");
    if d {
        log.rec("e_byte9c_clear()");
    }
    if !submit_ok {
        log.rec("actor_submit(e)");
        s.failure = Some("Cannot setup flee path");
        s.field08 = 1;
        return false;
    }
    log.rec("actor_submit(e)");
    s.field60 = -1;
    if s.has_ref != new_ref {
        log.rec("ref_swap()");
        s.has_ref = new_ref;
    }
    log.rec(if b == 4 { "state_sibling(4)" } else { "state_sibling(3)" });
    true
}

// 0x007dd5d0: switch weapon update: if controller done check: set
// done; return. actor = getter; if actor stage != -1: return. entry =
// actor process weapon entry; weapon = entry ? entry form : null. If
// !weapon state and weapon != current weapon: if actor process weapon
// out: actor call (false); return. current = this weapon; if current:
// count = 1; if current count check: count = actor count (current);
// actor unequip (weapon, count, 0, true, false, true). Else: actor
// equip (weapon, entry extra, false, false, false, true). weapon
// state = true. Else if weapon == current weapon: if !weapon out:
// actor call (true). If !weapon or weapon is melee: controller call.
// Set done.
pub struct SwitchWeaponState {
    pub weapon_state: bool,
    pub done: bool,
    pub has_weapon: bool,
}
pub fn switch_weapon_update(
    s: &mut SwitchWeaponState,
    controller_done: bool,
    actor_stage: i32,
    entry_weapon: bool,
    weapon_out: bool,
    current_count_check: bool,
    actor_count: i32,
    weapon_is_melee: bool,
    log: &mut Log,
) {
    if controller_done {
        s.done = true;
        log.rec("set_done()");
        return;
    }
    if actor_stage != -1 {
        return;
    }
    log.rec("weapon_entry()");
    let weapon_differs = entry_weapon != s.has_weapon;
    if !s.weapon_state && weapon_differs {
        if weapon_out {
            log.rec("actor_call(false)");
            return;
        }
        if s.has_weapon {
            let count = if current_count_check { actor_count } else { 1 };
            let _ = count;
            log.rec("actor_unequip(weapon,count,0,true,false,true)");
        } else {
            log.rec("actor_equip(weapon,entry_extra,false,false,false,true)");
        }
        s.weapon_state = true;
    } else if !weapon_differs {
        if !weapon_out {
            log.rec("actor_call(true)");
        }
        if !entry_weapon || weapon_is_melee {
            log.rec("controller_call()");
        }
        s.done = true;
        log.rec("set_done()");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flee_mode3() {
        let mut log = Log::default();
        let mut s = FleeState { field60: 0, field08: 0, current_pos: [0.0; 3], has_ref: false, failure: None };
        let ok = build_flee_request(&mut s, 3, false, None, 0, [1.0, 2.0, 3.0], 0, 0.0, false, false, [0.0; 3], true, false, true, false, 9.0, &mut log);
        assert!(ok);
        assert_eq!(s.field60, -1);
    }

    #[test]
    fn switch_flow() {
        let mut log = Log::default();
        let mut s = SwitchWeaponState { weapon_state: false, done: false, has_weapon: false };
        switch_weapon_update(&mut s, false, -1, true, false, false, 0, false, &mut log);
        assert!(s.weapon_state);
        let mut s2 = SwitchWeaponState { weapon_state: true, done: false, has_weapon: true };
        switch_weapon_update(&mut s2, false, -1, true, true, false, 0, true, &mut log);
        assert!(s2.done);
    }
}
