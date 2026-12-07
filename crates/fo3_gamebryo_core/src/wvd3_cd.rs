// WV-D3 continuation: two routines (0x00722f90, 0x0072edf0).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const FORM_MODE: u32 = 0x0045_c1c0;
pub const ITEM_CALL: u32 = 0x0072_2820;
pub const TARGET_LOCK: u32 = 0x00aa_ab30;
pub const SET_ACTIVE_S: u32 = 0xFFFF_013d;
pub const REC_LOOKUP: u32 = 0xFFFF_013e;
pub const PLAYER_BLOCKS: u32 = 0x0077_2c00;
pub const PLAYER_VALUE: u32 = 0x0078_0df0;
pub const STATE_CLEAR: u32 = 0x005a_4aa0;
pub const STATE_SET_ACTOR: u32 = 0x005a_4a30;
pub const STATE_READY: u32 = 0x005a_49a0;
pub const CRITERIA_LEVEL: u32 = 0x005a_cce0;
pub const STATE_SCORE: u32 = 0x005a_6550;
pub const STATE_ARG_A: u32 = 0x005a_53d0;
pub const STATE_ARG_B: u32 = 0x005a_52a0;
pub const STATE_ARG_C: u32 = 0x005a_5140;
pub const CONTEXT_CHECK: u32 = 0x004d_ab30;
pub const TARGET_PROBE: u32 = 0x0070_5930;
pub const TARGET_SCORE: u32 = 0x004e_dbf0;
pub const TARGET_CHECK3: u32 = 0x006f_8d80;
pub const TARGET_APPLY2: u32 = 0x006f_8a70;
pub const GET_STATE_S: u32 = 0xFFFF_0140;
pub const INIT_ACTOR_S: u32 = 0xFFFF_0141;
pub const CHECK_CURRENT_S: u32 = 0xFFFF_0142;
pub const CHECK_TARGET_S: u32 = 0xFFFF_0143;
pub const NOTIFY_TARGET_S: u32 = 0xFFFF_0144;
pub const RESET_TARGET_S: u32 = 0xFFFF_0145;
pub const APPLY_TARGET_S: u32 = 0xFFFF_0146;
pub const SELECT_TARGET_S: u32 = 0xFFFF_0147;
pub const GET_ALT_STATE_S: u32 = 0xFFFF_0148;

/// 0x00722f90 - refresh a sourced target: take the source's
/// target (virtual at byte offset 0x30; the source is an
/// embedded member, modelled on this); without one, deactivate
/// the listener (word at +0x60; modelled seam) and return. Take
/// the source item (virtual at byte offset 0x34). Compute the
/// flag: with a form (virtual at byte offset 0x1e4) - with an
/// item, the form's mode (0x0045c1c0 with 2); without, the
/// form's mode word at +0xe8 - the flag is set when the mode
/// exists and its word at +0x44 is 1. With an item: when the
/// target's active count (u16 at +0xa8) is 0 and the flag is
/// set, run the item call (0x00722820); return either way.
/// Without an item: when active > 0 - when the flag is clear,
/// release the target lock (0x00aaab30); for each entry (count
/// u16 at +0xa6; entries are a premise list) look the record up
/// (modelled seam) and when its word at +0x34 exceeds its word
/// at +0x30, set the slot (target virtual at byte offset
/// 0xf0). Finally, when active is 0, deactivate the listener.
pub fn und_722f90(
    seam: Seam,
    this: &mut Obj,
    targets: &mut [Obj],
    forms: &mut [Obj],
    modes: &[Obj],
    listeners: &mut [Obj],
    entries: &[i64],
    records: &[Obj],
    heap: &mut Obj,
) {
    let target = vdispatch(seam, this, 0x30, &[]);
    if target == 0 {
        let listener = this.word(0x60) as i64;
        if listener != 0 {
            seam_call(seam, SET_ACTIVE_S, &mut listeners[(listener - 1) as usize], &[0]);
        }
        return;
    }
    let item = vdispatch(seam, this, 0x34, &[]);
    let mut flag = false;
    let form = vdispatch(seam, this, 0x1e4, &[]);
    if form != 0 {
        if item != 0 {
            let mode = seam_call(seam, FORM_MODE, &mut forms[(form - 1) as usize], &[2]);
            if mode != 0 && modes[(mode - 1) as usize].word(0x44) == 1 {
                flag = true;
            }
        } else {
            let mode = forms[(form - 1) as usize].word(0xe8) as i64;
            if mode != 0 && modes[(mode - 1) as usize].word(0x44) == 1 {
                flag = true;
            }
        }
    }
    let active = targets[(target - 1) as usize].u16_at(0xa8) as i64;
    if item != 0 {
        if active == 0 && flag {
            seam_call(seam, ITEM_CALL, heap, &[item]);
        }
        return;
    }
    if active > 0 {
        if !flag {
            seam_call(seam, TARGET_LOCK, &mut targets[(target - 1) as usize], &[]);
        }
        let count = targets[(target - 1) as usize].u16_at(0xa6) as i64;
        let mut i = 0i64;
        while i < count {
            let e = entries[i as usize];
            let r = if e != 0 {
                seam_call(seam, REC_LOOKUP, this, &[e])
            } else {
                0
            };
            if r != 0 && records[(r - 1) as usize].word(0x34) > records[(r - 1) as usize].word(0x30) {
                vdispatch(seam, &mut targets[(target - 1) as usize], 0xf0, &[i]);
            }
            i += 1;
        }
    }
    if targets[(target - 1) as usize].u16_at(0xa8) == 0 {
        let listener = this.word(0x60) as i64;
        if listener != 0 {
            seam_call(seam, SET_ACTIVE_S, &mut listeners[(listener - 1) as usize], &[0]);
        }
    }
}

/// 0x0072edf0 - evaluate a target for the controller; every
/// path returns false. Take the state (modelled seam); without
/// one, return. When the state's flags word (+0x1c) has its
/// gated bit (bit 16): when the player blocks the target
/// (0x00772c00) or the player value (0x00780df0, an integer)
/// reaches the premise gate threshold, return; otherwise clear
/// the state (0x005a4aa0 with 0). When there is no current actor
/// (word at +0x40), initialise one (modelled seam). With a
/// current actor: read its flags word (+0x08); when bit 5 is 1
/// or bit 11 is set - setting the state actor first
/// (0x005a4a30 with (actor, true)) when bit 5 is set - jump to
/// the notify step. When the actor's current check (modelled
/// seam with true) passes, set the state actor (with the
/// current actor) and return. Without a current actor, jump to
/// the notify step. Otherwise: when there is no current actor,
/// or the state's criteria (word at +0x2c) exists with level
/// (0x005acce0) below 2 and the state target check (modelled
/// seam with (target, false, the premise string id, false))
/// passes: notify when asked (modelled seam with (target,
/// true)); when the state is ready (0x005a49a0), reset and
/// apply the target (modelled seams) and return. When the
/// state is ready and an alternate state exists (modelled
/// seam): when the alternate's flags have bit 9, its enabled
/// bit (bit 0 of the flags word) is set, the target's context
/// (word at +0x3c) exists and passes its check (0x004dab30 with
/// the target), and the target probe (0x00705930 with (0,
/// current, true, false, false)) passes: select the target
/// (modelled seam) and return. Finally compute the threshold
/// (0x005a6550 with (target, false)); when a current actor
/// exists, the target score (0x004edbf0 with (current, 0, 0))
/// exceeds it, and the current actor is not the player or the
/// target check (0x006f8d80) fails: apply the target
/// (0x006f8a70 with (the state's three argument calls
/// 0x005a53d0 / 0x005a52a0 / 0x005a5140 with the target, the
/// threshold, 0)). The notify step: when asked, notify
/// (modelled seam); return false.
#[allow(clippy::too_many_arguments)]
pub fn und_72edf0(
    seam: Seam,
    this: &mut Obj,
    states: &mut [Obj],
    actors: &mut [Obj],
    criteria: &mut [Obj],
    contexts: &mut [Obj],
    target: &mut Obj,
    player: &mut Obj,
    target_id: i64,
    notify: bool,
    gate_threshold: f32,
    check_string: i64,
    player_id: i64,
) -> bool {
    let state = seam_call(seam, GET_STATE_S, this, &[]);
    if state == 0 {
        return false;
    }
    let s = state as usize - 1;
    if (states[s].word(0x1c) >> 16) & 1 != 0 {
        if seam_call(seam, PLAYER_BLOCKS, player, &[target_id]) != 0 {
            return false;
        }
        let pv = seam_call(seam, PLAYER_VALUE, player, &[]) as f32;
        if pv >= gate_threshold {
            return false;
        }
        seam_call(seam, STATE_CLEAR, &mut states[s], &[0]);
    }
    if this.word(0x40) == 0 {
        seam_call(seam, INIT_ACTOR_S, this, &[target_id]);
    }
    let current = this.word(0x40) as i64;
    let mut goto_notify = false;
    if current != 0 {
        let flags = actors[(current - 1) as usize].word(0x08);
        let should_set = ((flags >> 5) & 1) as u8;
        if should_set == 1 || (flags >> 11) & 1 != 0 {
            if should_set != 0 {
                seam_call(seam, STATE_SET_ACTOR, &mut states[s], &[current, 1]);
            }
            goto_notify = true;
        } else if seam_call(seam, CHECK_CURRENT_S, &mut actors[(current - 1) as usize], &[1]) != 0 {
            seam_call(seam, STATE_SET_ACTOR, &mut states[s], &[current, 1]);
            return false;
        }
    } else {
        goto_notify = true;
    }
    if goto_notify {
        if notify {
            seam_call(seam, NOTIFY_TARGET_S, this, &[target_id, 1]);
        }
        return false;
    }
    let crit = states[s].word(0x2c) as i64;
    if current == 0
        || (crit != 0
            && seam_call(seam, CRITERIA_LEVEL, &mut criteria[(crit - 1) as usize], &[]) < 2
            && seam_call(seam, CHECK_TARGET_S, &mut states[s], &[target_id, 0, check_string, 0]) != 0)
    {
        if notify {
            seam_call(seam, NOTIFY_TARGET_S, this, &[target_id, 1]);
        }
        if seam_call(seam, STATE_READY, &mut states[s], &[]) != 0 {
            seam_call(seam, RESET_TARGET_S, this, &[]);
            seam_call(seam, APPLY_TARGET_S, this, &[target_id, 0]);
            return false;
        }
    }
    if seam_call(seam, STATE_READY, &mut states[s], &[]) != 0 {
        let alt = seam_call(seam, GET_ALT_STATE_S, this, &[]);
        if alt != 0 {
            let aflags = states[(alt - 1) as usize].word(0x1c);
            let context = target.word(0x3c) as i64;
            if (aflags >> 9) & 1 != 0
                && aflags & 1 != 0
                && context != 0
                && seam_call(seam, CONTEXT_CHECK, &mut contexts[(context - 1) as usize], &[target_id]) != 0
                && seam_call(seam, TARGET_PROBE, target, &[0, current, 1, 0, 0]) != 0
            {
                seam_call(seam, SELECT_TARGET_S, this, &[target_id]);
                return false;
            }
        }
    }
    let threshold_bits = seam_call(seam, STATE_SCORE, &mut states[s], &[target_id, 0]);
    let threshold = f32::from_bits(threshold_bits as u32);
    if current != 0 {
        let score = f32::from_bits(seam_call(seam, TARGET_SCORE, target, &[current, 0, 0]) as u32);
        if score > threshold
            && (current != player_id || seam_call(seam, TARGET_CHECK3, target, &[]) == 0)
        {
            let a1 = seam_call(seam, STATE_ARG_A, &mut states[s], &[target_id]);
            let a2 = seam_call(seam, STATE_ARG_B, &mut states[s], &[target_id]);
            let a3 = seam_call(seam, STATE_ARG_C, &mut states[s], &[target_id]);
            seam_call(seam, TARGET_APPLY2, target, &[a1, a2, a3, threshold_bits, 0]);
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edf0_no_state() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut this = Obj::new(None);
        let mut states: Vec<Obj> = Vec::new();
        let mut actors: Vec<Obj> = Vec::new();
        let mut criteria: Vec<Obj> = Vec::new();
        let mut contexts: Vec<Obj> = Vec::new();
        let mut target = Obj::new(None);
        let mut player = Obj::new(None);
        let r = und_72edf0(&mut seam, &mut this, &mut states, &mut actors, &mut criteria, &mut contexts, &mut target, &mut player, 1, false, 0.0, 0, 9);
        assert!(!r);
    }
}
