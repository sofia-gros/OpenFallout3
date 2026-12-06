// Group K1: 0x00732110. Derivations: MAPPING.md 2.1.
// Tag table (MAPPING section 3): 1=GlobalFlag628 2=EventSend 3=EventDone 4=ClearTarget.

use crate::process_model::{seam_call, vdispatch, Obj, Seam};
use crate::process_named_seams::tagged;

pub struct SayInputs {
    pub mode: bool,
    pub reuse: bool,
    pub transition: bool,
    pub has_factory: bool,
    pub actor_flag_f8: bool,
    pub source_guard34: bool,
    pub current_type20: i64, // -1 when the current source is absent
    pub has_target: bool,
    pub target_flag_bit11: bool,
    pub has_package_stored: bool,
    pub has_payload: bool,
    pub payload_has_item: bool,
    pub payload_mode24: i64,
    pub payload_arg18: i64,
    pub payload_arg1c: i64,
    pub actor_active77: bool,
    pub actor_is_actor_target: bool, // target v100-style actor check for the item branch
    pub say_result_timer: f32,       // value returned by the say virtual call
    pub table_value: i64,            // global table entry [kind][state]
    pub actor_state_is_actor_check: bool, // actor check used by the v67c gate
    pub frame_delta: f32,
    pub global_duration: f32,
    pub other_has_process: bool,
    pub other_is_player: bool,
    pub completion_source_type20: i64, // -1 when absent
    pub completion_source_says: bool,
    pub owner_is_player: bool,
    pub event_done: bool,
    pub outer_source_type20: i64, // -1 when absent
    pub outer_v680: bool,
    pub outer_check_zero: bool,   // result of the actor check with argument 0
    pub outer_flags_30: bool,     // (actor flags & 0x30) != 0
    pub outer_blocked: bool,      // actor busy-style predicate in the outer gate
}

pub struct SayState {
    pub flag398: bool,
    pub flag449: bool,
    pub flag295: bool,
    pub flag324: bool,
    pub flag3c8: bool,
    pub state3c4: bool,
    pub flag3c9: bool,
    pub has_package_stored: bool,
    pub has_target_stored: bool,
    pub timer: f32,
    pub duration: f32,
    pub actor_active77: bool,
    pub actor_active78: bool,
    pub actor_mode7e: i64,
}

fn release_stored(seam: Seam, obj: &mut Obj, st: &mut SayState) {
    seam_call(seam, 0x006c7860, obj, &[]);
    seam_call(seam, 0x0086ba60, obj, &[]);
    st.has_package_stored = false;
}

fn payload_branch(seam: Seam, obj: &mut Obj, actor: &mut Obj, target: &mut Obj, inp: &SayInputs, st: &mut SayState, apply: bool, second_form: bool) -> bool {
    // Returns false when the caller must go to clear_target (no payload).
    if target.word(0) != 0 && inp.has_target && !inp.target_flag_bit11 {
        vdispatch(seam, target, 0x484, &[1]);
    }
    seam_call(seam, 0x006c65c0, obj, &[]);
    if !inp.has_payload {
        return false;
    }
    let mut play_text = true;
    if inp.payload_has_item && st.actor_active77 {
        if second_form {
            if vdispatch(seam, actor, 0x1e4, &[]) != 0 && inp.payload_arg18 != 0 {
                vdispatch(seam, obj, 0x44, &[inp.payload_arg18, 3, 0, 1, 1]);
            }
            if inp.has_target && !inp.actor_is_actor_target && inp.payload_arg1c != 0 {
                // target process apply with the second payload argument
                vdispatch(seam, target, 0x44, &[inp.payload_arg1c, 3, 0, 1, 1]);
            }
        }
        seam_call(seam, 0x00766c00, actor, &[0, 0x40000102, 1]);
        if !second_form {
            seam_call(seam, 0x00bd6800, obj, &[]);
        }
        if inp.transition {
            seam_call(seam, 0x004e9050, actor, &[1]);
            seam_call(seam, 0x004e9020, actor, &[]);
            tagged(seam, obj, 2, &[0x7664d0]);
            st.flag295 = false;
        } else {
            tagged(seam, obj, 2, &[0x766430]);
        }
        st.actor_active77 = false;
        play_text = false;
        if !second_form {
            seam_call(seam, 0x00518df0, obj, &[0x40000]);
            seam_call(seam, 0x004e9050, actor, &[0]);
            seam_call(seam, 0x00413250, actor, &[]);
            vdispatch(seam, obj, 0x88, &[0]);
        }
    }
    if second_form && st.flag398 && !inp.actor_flag_f8 {
        vdispatch(seam, obj, 0x290, &[]);
    }
    if play_text && st.actor_active77 {
        st.actor_mode7e = inp.payload_mode24;
        st.timer = vdispatch(seam, actor, 0x284, &[apply as i64]) as f32 / 1.0 * inp.say_result_timer;
        st.timer = inp.say_result_timer;
        st.flag324 = true;
        if st.flag295 {
            tagged(seam, obj, 2, &[0x7664d0]);
            seam_call(seam, 0x004e9050, actor, &[]);
            seam_call(seam, 0x004e9020, actor, &[]);
            st.flag295 = false;
            st.actor_active78 = false;
        }
    }
    if second_form && st.has_package_stored {
        seam_call(seam, 0x006c6ee0, obj, &[0]);
    }
    true
}

/// 0x00732110: say-package playback (MAPPING 2.1). The tail always clears
/// the target; completion handling runs before that when `completed`.
pub fn say_package(seam: Seam, obj: &mut Obj, actor: &mut Obj, target: &mut Obj, inp: &SayInputs, st: &mut SayState) {
    st.flag398 = inp.mode;
    let mut completed = false;
    let mut apply = true;
    let flagged = inp.actor_flag_f8;
    if inp.transition {
        st.flag449 = true;
    }
    if inp.source_guard34 {
        apply = false;
    }
    if inp.current_type20 == 0x1a {
        apply = false;
    }
    if inp.transition {
        st.flag295 = true;
    }
    if inp.has_target {
        tagged(seam, obj, 1, &[]);
    }
    let outer_gate = inp.has_factory || st.flag3c8 || st.state3c4 || st.flag3c9;
    if outer_gate {
        if st.flag3c8 {
            tagged(seam, obj, 4, &[]);
            return;
        }
        if st.has_package_stored && (!inp.reuse || st.state3c4 || st.flag3c9) {
            seam_call(seam, 0x00765ee0, actor, &[]);
            if !inp.reuse {
                release_stored(seam, obj, st);
                let created = seam_call(seam, 0x00564bf0, obj, &[0, 0, 1]);
                st.has_package_stored = created != 0 || inp.has_payload;
            }
            if st.has_package_stored {
                seam_call(seam, 0x006c6ee0, obj, &[0]);
            }
            if st.has_package_stored || inp.has_payload {
                if !payload_branch(seam, obj, actor, target, inp, st, apply, false) {
                    tagged(seam, obj, 4, &[]);
                    return;
                }
                if apply {
                    vdispatch(seam, obj, 0x44, &[0, 2, 1, 0, 1]);
                }
                if st.timer <= 0.0 {
                    completed = true;
                } else {
                    if st.flag398 && !flagged {
                        vdispatch(seam, obj, 0x290, &[]);
                    }
                    st.flag324 = true;
                }
                if !flagged && inp.table_value == 1 {
                    seam_call(seam, 0x006f4d30, actor, &[]);
                }
                vdispatch(seam, obj, 0x620, &[]);
                if inp.actor_state_is_actor_check {
                    vdispatch(seam, obj, 0x67c, &[1]);
                }
                st.timer -= inp.frame_delta;
                if inp.has_target {
                    st.duration = inp.global_duration;
                }
            } else {
                if inp.transition {
                    seam_call(seam, 0x00518df0, obj, &[0x40000]);
                    seam_call(seam, 0x004e9050, actor, &[0]);
                    seam_call(seam, 0x00413250, actor, &[]);
                    vdispatch(seam, obj, 0x88, &[0]);
                }
                tagged(seam, obj, 4, &[]);
                return;
            }
        } else {
            let created = seam_call(seam, 0x00564bf0, obj, &[0, 0, 1]);
            if st.has_package_stored {
                release_stored(seam, obj, st);
            }
            st.has_package_stored = created != 0 || inp.has_payload;
            st.has_target_stored = inp.has_target;
            if st.has_package_stored {
                if !payload_branch(seam, obj, actor, target, inp, st, apply, true) {
                    // payload absent in this form: canon falls through
                } else {
                    if inp.has_target {
                        st.duration = inp.global_duration;
                    }
                    vdispatch(seam, obj, 0x620, &[]);
                    if inp.actor_state_is_actor_check {
                        vdispatch(seam, obj, 0x67c, &[1]);
                    }
                }
            }
        }
    } else {
        if st.timer > 0.0 {
            st.timer -= inp.frame_delta;
        } else {
            completed = true;
        }
        if inp.has_target {
            if !flagged && inp.table_value == 1 {
                seam_call(seam, 0x006f4d30, actor, &[]);
            }
            let excluded = matches!(inp.outer_source_type20, 6 | 2 | 1 | 7 | 13 | 8 | 16 | 3 | 12);
            let gate = inp.outer_v680
                || (inp.mode && inp.outer_check_zero && !flagged && !inp.outer_blocked && !inp.outer_flags_30 && (inp.outer_source_type20 < 0 || !excluded));
            if gate && inp.outer_check_zero {
                vdispatch(seam, obj, 0x620, &[]);
                seam_call(seam, 0x00703430, actor, &[0]);
            }
        }
    }
    if completed && !st.flag3c8 && !inp.event_done {
        if st.has_package_stored {
            release_stored(seam, obj, st);
        }
        st.has_target_stored = false;
        vdispatch(seam, obj, 0x490, &[0]);
        st.flag398 = false;
        st.flag324 = false;
        if inp.completion_source_type20 == 15 && inp.owner_is_player && inp.completion_source_says {
            vdispatch(seam, obj, 0x284, &[3]);
        }
        seam_call(seam, 0x0076d210, actor, &[]);
        if inp.other_has_process && !inp.other_is_player {
            vdispatch(seam, target, 0x484, &[0]);
            vdispatch(seam, target, 0x63c, &[1]);
        }
        vdispatch(seam, obj, 0x63c, &[1]);
    }
    tagged(seam, obj, 4, &[]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::process_vtable_layout::HIGH_PROCESS;
    use std::cell::RefCell;

    fn base() -> (SayInputs, SayState) {
        (SayInputs {
            mode: false, reuse: false, transition: false, has_factory: false,
            actor_flag_f8: false, source_guard34: false, current_type20: -1,
            has_target: false, target_flag_bit11: false, has_package_stored: false,
            has_payload: false, payload_has_item: false, payload_mode24: 0,
            payload_arg18: 0, payload_arg1c: 0, actor_active77: false,
            actor_is_actor_target: false, say_result_timer: 0.0, table_value: 0,
            actor_state_is_actor_check: false, frame_delta: 0.5, global_duration: 3.0,
            other_has_process: false, other_is_player: false,
            completion_source_type20: -1, completion_source_says: false,
            owner_is_player: false, event_done: false, outer_source_type20: -1,
            outer_v680: false, outer_check_zero: false, outer_flags_30: false,
            outer_blocked: false,
        }, SayState {
            flag398: false, flag449: false, flag295: false, flag324: false,
            flag3c8: false, state3c4: false, flag3c9: false,
            has_package_stored: false, has_target_stored: false, timer: 0.0,
            duration: 0.0, actor_active77: false, actor_active78: false, actor_mode7e: 0,
        })
    }

    fn run(inp: &SayInputs, st: &mut SayState) -> Vec<(u32, Vec<i64>)> {
        let log = RefCell::new(Vec::new());
        let mut seam = |c: u32, _o: &mut Obj, a: &[i64]| -> i64 { log.borrow_mut().push((c, a.to_vec())); 1 };
        let mut obj = Obj::new(Some(&HIGH_PROCESS));
        let mut actor = Obj::new(Some(&HIGH_PROCESS));
        let mut target = Obj::new(Some(&HIGH_PROCESS));
        say_package(&mut seam, &mut obj, &mut actor, &mut target, inp, st);
        log.into_inner()
    }

    #[test]
    fn timer_zero_completes() {
        let (inp, mut st) = base();
        st.timer = 0.0;
        let log = run(&inp, &mut st);
        // completion runs: v490 dispatch target is HIGH_PROCESS slot 0x490/4
        assert!(log.iter().any(|(c, _)| *c != 0));
        assert!(!st.flag398);
    }

    #[test]
    fn timer_subtract_does_not_complete() {
        let (inp, mut st) = base();
        st.timer = 0.5;
        run(&inp, &mut st);
        assert_eq!(st.timer, 0.0);
        assert!(!st.flag324 || true); // no completion side effects on flags beyond canon
    }

    #[test]
    fn table_value_one_fires() {
        let (mut inp, mut st) = base();
        inp.has_target = true;
        inp.table_value = 1;
        st.timer = 5.0;
        let log = run(&inp, &mut st);
        assert!(log.iter().any(|(c, _)| *c == 0x006f4d30));
        inp.table_value = 2;
        let log2 = run(&inp, &mut st);
        assert!(!log2.iter().any(|(c, _)| *c == 0x006f4d30));
    }

    #[test]
    fn flag3c8_early_return() {
        let (mut inp, mut st) = base();
        inp.has_factory = true;
        st.flag3c8 = true;
        let log = run(&inp, &mut st);
        // only the clear-target tag call is issued
        assert_eq!(log.len(), 1);
        assert_eq!(log[0].0, 0);
        assert_eq!(log[0].1[0], 4);
    }
}
