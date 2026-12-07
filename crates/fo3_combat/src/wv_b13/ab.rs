//! Batch AB drafts (250-600-line bodies).
use crate::Log;

// 0x007c74a0: create process (free function): result = null. If form
// present and (form flags60 & 0xf0000) == 0x20000: allocate and
// construct the process (form, ref, d, zero point, 0, 0); if
// constructed: if ref and ref virtual (0x100): process set controller
// (virtual 0x164) with a new controller (ref). process flags |= 0x400;
// process field f8 = c; process virtual (0x308); process field dc =
// shared float constant. result = process. Return result.
pub fn create_process(has_form: bool, form_flags: u32, constructed: bool, has_ref: bool, ref_virtual: bool, c: i32, shared_float: f32, log: &mut Log) -> bool {
    if has_form && (form_flags & 0xf0000) == 0x20000 {
        log.rec("process_construct(form,ref,d,zero,0,0)");
        if constructed {
            if has_ref && ref_virtual {
                log.rec("process_set_controller(new_controller(ref))");
            }
            log.rec("process_flags_or(0x400)");
            log.rec("process_field_f8(c)");
            log.rec("process_virtual_308()");
            let _ = shared_float;
            log.rec("process_field_dc(shared)");
            return true;
        }
    }
    false
}

// 0x007c7660: timed trigger: if bit10 of flags clear, return. If
// !(timer > global threshold), return. If bit11 set, return. flags |=
// 0x800. Manager register (this). If ref present and ref is actor:
// process = ref process; if present: process call A (1); x = random
// in (2, 5) helper; process call B (ref, x, 0, 0, 0, 0); process call
// C (ref, 0, 2, 1, 1, 1).
pub fn timed_trigger(flags: &mut u32, timer: f32, threshold: f32, has_ref_actor: bool, has_process: bool, random_value: i32, log: &mut Log) {
    if (*flags >> 10) & 1 == 0 {
        return;
    }
    if !(timer > threshold) {
        return;
    }
    if (*flags >> 11) & 1 == 1 {
        return;
    }
    *flags |= 0x800;
    log.rec("manager_register(this)");
    if has_ref_actor && has_process {
        log.rec("process_call_a(1)");
        let _ = random_value;
        log.rec("random(2,5)");
        log.rec("process_call_b(ref,x,0,0,0,0)");
        log.rec("process_call_c(ref,0,2,1,1,1)");
    }
}

// 0x007c7870: detection forward (a, b): if actor present and actor
// ready check: target = actor; if target active check or !(state
// byte (flags >> 19) & 1) or target contains check (a): target forward
// (a, b, this).
pub fn detection_forward(has_actor: bool, ready: bool, active: bool, flags: u32, contains: bool, log: &mut Log) {
    if has_actor && ready {
        let state = ((flags >> 19) as u8) & 1;
        if active || state == 0 || contains {
            log.rec("target_forward(a,b,this)");
        }
    }
}

// 0x007c8e70: find target in range: range = base value at 0x7c; if
// field3c present and !(its flags & 1): range *= global factor.
// rangeSq = range^2. found = false; allowed = null; tagged = null. If
// field f4 present and its virtual (0x100): allowed = field f4; else:
// t = tagged lookup; if t and t type == 8: tagged = t. Loop over the
// global actor array (count from the global): act = array[i]; if act
// and act virtual (0x100) and !act check A and !act virtual (0x1a0)(0)
// and !act check B: dist = squared distance between act position and
// own position; if dist < rangeSq and the can-take sibling (act,
// allowed, tagged): found = true; break. If bit14 of flags_c0 clear
// and !found: act = player global; dist likewise; if dist < rangeSq
// and can-take (player, allowed, tagged): chance = 100; modifier call
// (4, player, base, &chance); if random % 100 < (unsigned)chance:
// found = true; else flags_c0 |= 0x4000. If found and act: if !act
// virtual (0x218) and act != player: field dc = global value; else:
// f = base value at 0x80; field dc = act value (0x23) * f / 100 +
// global value. Return found.
pub struct SearchState {
    pub flags_c0: u32,
    pub field_dc: f32,
}
pub fn find_target_in_range(
    s: &mut SearchState,
    base_range: f32,
    has_field3c: bool,
    field3c_flags: u32,
    global_factor: f32,
    has_allowed: bool,
    tagged_type: Option<i32>,
    candidates: &[(bool, bool, bool, bool, f32, bool)],
    own_pos: [f32; 3],
    player_dist_sq: f32,
    player_can_take: bool,
    chance_after_mod: f32,
    random_roll: u32,
    act_v218: bool,
    act_is_player: bool,
    global_value: f32,
    base_f80: f32,
    act_value23: f32,
    log: &mut Log,
) -> bool {
    let _ = own_pos;
    let mut range = base_range;
    if has_field3c && (field3c_flags & 1) == 0 {
        range *= global_factor;
    }
    let range_sq = range * range;
    let mut found = false;
    if !has_allowed && tagged_type == Some(8) {
        log.rec("tagged_lookup()");
    }
    let mut act_found = false;
    for (present, v100, check_a, v1a0, dist_sq, can_take) in candidates {
        if *present && *v100 && !*check_a && !*v1a0 {
            log.rec("act_check_b()");
            if *dist_sq < range_sq && *can_take {
                log.rec("can_take_sibling(act,allowed,tagged)");
                found = true;
                act_found = true;
                break;
            }
        }
    }
    if (s.flags_c0 >> 14) & 1 == 0 && !found {
        if player_dist_sq < range_sq && player_can_take {
            log.rec("can_take_sibling(player,allowed,tagged)");
            log.rec("modifier(4,player,base,&chance)");
            if (random_roll % 100) < chance_after_mod as u32 {
                found = true;
                act_found = true;
            } else {
                s.flags_c0 |= 0x4000;
            }
        }
    }
    if found && act_found {
        if !act_v218 && !act_is_player {
            s.field_dc = global_value;
        } else {
            s.field_dc = act_value23 * base_f80 / 100.0 + global_value;
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_gates() {
        let mut log = Log::default();
        assert!(create_process(true, 0x20000, true, false, false, 3, 1.0, &mut log));
        assert!(!create_process(true, 0x30000, true, false, false, 3, 1.0, &mut log));
        assert!(!create_process(true, 0x20000, false, false, false, 3, 1.0, &mut log));
    }

    #[test]
    fn trigger_flags() {
        let mut log = Log::default();
        let mut flags = 1 << 10;
        timed_trigger(&mut flags, 10.0, 5.0, true, true, 3, &mut log);
        assert!((flags & 0x800) != 0);
        let mut flags2 = (1 << 10) | (1 << 11);
        timed_trigger(&mut flags2, 10.0, 5.0, true, true, 3, &mut log);
        assert_eq!(flags2, (1 << 10) | (1 << 11));
    }

    #[test]
    fn find_player_fallback() {
        let mut log = Log::default();
        let mut s = SearchState { flags_c0: 0, field_dc: 0.0 };
        let found = find_target_in_range(&mut s, 10.0, false, 0, 1.0, false, None, &[], [0.0; 3], 50.0, true, 100.0, 3, false, true, 7.0, 50.0, 10.0, &mut log);
        assert!(found);
        assert_eq!(s.field_dc, 12.0);
    }
}
