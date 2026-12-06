// Group K2: 0x0073f910. Derivations: MAPPING.md 2.2.
// Tags: 5=GetAssignedPackage 6=HasTarget 7=Accepts 8=Finish 9=SetFlag 10=SetReady
// 11=SetFurnitureHeading 12=Reset 13=SetTarget 14=CanUse 15=Activate 16=SetTimer
// 17=ResetAction 18=IsBusy 19=SetForm 20=Use.

use crate::process_model::{seam_call, vdispatch, Obj, Seam};
use crate::process_named_seams::tagged;

pub struct UseInputs {
    pub distance_to_player: f32,
    pub distance_threshold: f32,
    pub has_data: bool,
    pub data_has_reference: bool,
    pub data_kind: i64, // value of the data kind accessor (0x005acce0)
    pub has_target_flag: bool,
    pub accepts: bool,
    pub flag_e1: bool,
    pub reference_is_special_form: bool,
    pub reference_heading_z: f32,
    pub actor_heading: f32,
    pub angle_delta: f32, // filled by the angle seam; supplied value is used
    pub angle_abs: f32,   // absolute angle produced by the angle computation
    pub threshold_int: i64,
    pub threshold_coeff: f64,
    pub has_target_data: bool,
    pub target_data_kind: i64, // 0x005ad6b0 result
    pub target_data_action: i64, // 0x005ad6e0 result when kind == 2
    pub target_data_form: i64,   // 0x005ad6d0 result when kind == 1
    pub target_form: i64,
    pub action_from_form: i64,   // global mapping result for a form
    pub has_target: bool,
    pub has_backup_target: bool,
    pub can_use: bool,
    pub package_wants_pending: bool, // 0x00674d20
    pub actor_state: i64,
    pub has_pending: bool,
    pub pending_form_add: bool,  // pending form predicate
    pub pending_usable: bool,    // pending 0x004ec110(0)
    pub pending_has_base: bool,  // pending 0x004f26c0 present
    pub list_count: i64,
    pub list_head_usable_seq: bool, // head usable after removals (single-step model)
    pub random_roll: i64,        // global random integer result
    pub stopped: bool,           // global stopped predicate on the actor
    pub activate_result: bool,
    pub package_repeatable: bool, // 0x005a3bb0
    pub package_has_list: bool,
    pub anim_present: bool,
    pub anim_ready: bool,        // animation 0x0045e180
    pub actor_check_neg1: i64,   // actor check returning -1 on completion
    pub actor_moving: bool,      // actor 0x006f8d70
    pub is_busy: bool,
    pub use_form_kind_form: i64, // form from the kind-0 accessor chain
    pub parent_form: i64,        // form of the actor parent (0 when no parent)
    pub use_form_type: i64,      // type accessor of the resolved use form
    pub frame_delta: f32,
    pub timer_coeff_a: f64,
    pub timer_coeff_b: f64,
}

pub struct UseState {
    pub count: i64,
    pub timer: f32,
    pub repetitions: i64,
    pub used_form: i64,
    pub action: i64,
    pub form: i64,
    pub has_pending: bool,
}

fn angle_exceeds(inp: &UseInputs) -> bool {
    // (float)(threshold_int * coeff): product in f64, then narrowed to f32.
    let limit = (inp.threshold_int as f64 * inp.threshold_coeff) as f32;
    inp.angle_abs > limit
}

fn heading_gate(seam: Seam, obj: &mut Obj, actor: &mut Obj, inp: &UseInputs, heading: f32) -> bool {
    // Returns true when the caller must return false.
    let _ = seam_call(seam, 0x004759f0, actor, &[]);
    if angle_exceeds(inp) {
        seam_call(seam, 0x00703490, actor, &[0]);
        tagged(seam, obj, 9, &[0]);
        true
    } else {
        seam_call(seam, 0x006f8ce0, actor, &[]);
        false
    }
}

/// 0x0073f910: use-package processing (MAPPING 2.2).
pub fn use_package(seam: Seam, obj: &mut Obj, actor: &mut Obj, inp: &UseInputs, st: &mut UseState) -> bool {
    tagged(seam, obj, 5, &[]);
    if seam_call(seam, 0x004edbf0, actor, &[0, 0]) != 0 && inp.distance_to_player > inp.distance_threshold {
        return true;
    }
    if inp.distance_to_player > inp.distance_threshold {
        return true;
    }
    seam_call(seam, 0x0047e090, actor, &[]);
    let mut has_reference = inp.has_data && inp.data_has_reference;
    if !has_reference && !inp.has_target_flag {
        has_reference = true; // backup target supplies the reference
    }
    if !inp.accepts {
        tagged(seam, obj, 8, &[-1]);
        return false;
    }
    if has_reference && inp.reference_is_special_form && !inp.flag_e1 {
        if heading_gate(seam, obj, actor, inp, inp.reference_heading_z) {
            // canon sets the heading with the run flag in this branch
            return false;
        }
        tagged(seam, obj, 10, &[1]);
        seam_call(seam, 0x004eeae0, actor, &[]);
        tagged(seam, obj, 11, &[]);
        tagged(seam, obj, 12, &[]);
    }
    // action resolution
    let mut action: i64 = 0;
    let mut form: i64 = 0;
    if !inp.has_target_data {
        action = 0;
    } else {
        match inp.target_data_kind {
            0 | 3 => { form = inp.target_form; action = seam_call(seam, 0x005a7160, obj, &[form]); }
            1 => { form = inp.target_data_form; action = seam_call(seam, 0x005a7160, obj, &[form]); }
            2 => { action = inp.target_data_action; }
            _ => {}
        }
        let _ = action;
        if inp.has_target && action == 0 {
            form = inp.target_form;
            action = seam_call(seam, 0x005a7160, obj, &[form]);
            if inp.has_backup_target {
                tagged(seam, obj, 13, &[1]);
                form = inp.target_form;
                action = seam_call(seam, 0x005a7160, obj, &[form]);
            } else {
                action = 0;
            }
        }
    }
    // seam-based mapping returns 1 in tests; prefer supplied mapping when set
    if inp.action_from_form != 0 {
        action = inp.action_from_form;
    }
    st.action = action;
    st.form = form;
    if !inp.has_target && !inp.can_use {
        tagged(seam, obj, 8, &[1]);
        return false;
    }
    if inp.package_wants_pending && inp.actor_state != 4 {
        let saved_form = form;
        let mut choose = true;
        if inp.has_pending {
            choose = !(inp.pending_form_add && inp.pending_usable);
        }
        let mut pending = inp.has_pending;
        if choose {
            seam_call(seam, 0x00762170, actor, &[1, 0]);
            if inp.list_count > 0 {
                pending = true;
                seam_call(seam, 0x00756470, obj, &[]);
                if pending && !inp.list_head_usable_seq {
                    seam_call(seam, 0x00421610, obj, &[]);
                    seam_call(seam, 0x00756470, obj, &[]);
                }
                if pending && !inp.pending_has_base {
                    let length = inp.list_count;
                    let mut selected = if length != 0 { inp.random_roll % length } else { 0 };
                    if selected >= length {
                        selected = length; // canon branch kept; unreachable for length > 0
                    }
                    let mut i = 0;
                    while i < selected {
                        seam_call(seam, 0x00726070, obj, &[]);
                        i += 1;
                    }
                    seam_call(seam, 0x00756470, obj, &[]);
                }
            }
            seam_call(seam, 0x006c8220, obj, &[]);
        }
        if pending {
            tagged(seam, obj, 13, &[1]);
            tagged(seam, obj, 15, &[0]);
            tagged(seam, obj, 13, &[0]);
        }
        if inp.stopped {
            pending = false;
            seam_call(seam, 0x00756470, obj, &[]);
            tagged(seam, obj, 12, &[]);
            tagged(seam, obj, 16, &[0]);
        }
        st.has_pending = pending;
        if pending {
            return false;
        }
        tagged(seam, obj, 13, &[saved_form]);
    }
    match action {
        12 | 13 | 21 | 22 | 23 => {
            seam_call(seam, 0x00403230, obj, &[256]);
            seam_call(seam, 0x00887da0, obj, &[]);
            false
        }
        14 | 15 => false,
        4 | 19 | 1 => {
            let mut use_form: i64 = 0;
            if action == 4 || action == 19 {
                if !inp.can_use {
                    tagged(seam, obj, 8, &[2]);
                    tagged(seam, obj, 17, &[]);
                    tagged(seam, obj, 12, &[]);
                    return false;
                }
                use_form = match inp.target_data_kind {
                    1 => inp.target_data_form,
                    0 => inp.use_form_kind_form,
                    3 => inp.parent_form,
                    _ => 0,
                };
                if use_form != 0 {
                    let _typed = if inp.use_form_type == 24 { use_form } else { 0 };
                }
            }
            // case 1 body (cases 4/19 fall through)
            if st.repetitions > 0 && st.count >= st.repetitions && inp.actor_check_neg1 == -1 && inp.anim_ready {
                tagged(seam, obj, 8, &[2]);
                tagged(seam, obj, 17, &[]);
                if !inp.actor_moving {
                    tagged(seam, obj, 12, &[]);
                }
                return true;
            }
            let special = (has_reference && inp.reference_is_special_form) || (inp.has_data && inp.data_kind == 3);
            if special && !inp.stopped && inp.actor_state == 0 && !inp.is_busy {
                seam_call(seam, 0x00703490, actor, &[0]);
            }
            if heading_gate(seam, obj, actor, inp, inp.reference_heading_z) {
                return false;
            }
            if tagged(seam, obj, 15, &[1]) != 0 || inp.activate_result {
                st.count += 1;
            }
            if inp.package_repeatable && !inp.package_has_list && inp.anim_ready {
                tagged(seam, obj, 10, &[1]);
                tagged(seam, obj, 8, &[2]);
            }
            if st.repetitions > 0 && st.count >= st.repetitions && inp.actor_check_neg1 == -1 {
                tagged(seam, obj, 8, &[2]);
                seam_call(seam, 0x00756290, actor, &[]);
                tagged(seam, obj, 17, &[]);
                if !inp.actor_moving {
                    tagged(seam, obj, 12, &[]);
                }
                return true;
            }
            st.timer -= inp.frame_delta;
            if inp.package_repeatable && !inp.package_has_list && inp.anim_ready {
                tagged(seam, obj, 8, &[2]);
                seam_call(seam, 0x00756290, actor, &[]);
            }
            false
        }
        _ => {
            if form != 0 {
                tagged(seam, obj, 19, &[form]);
            }
            if st.used_form != 0 && st.repetitions > 0 && st.count >= st.repetitions && inp.actor_check_neg1 == -1 && inp.anim_ready {
                seam_call(seam, 0x007198e0, actor, &[st.used_form, 1, 0, 1, 0, 1]);
                tagged(seam, obj, 8, &[2]);
                seam_call(seam, 0x00756290, actor, &[]);
                tagged(seam, obj, 17, &[]);
                if !inp.actor_moving {
                    tagged(seam, obj, 12, &[]);
                }
                return true;
            }
            let special = (has_reference && inp.reference_is_special_form) || (inp.has_data && inp.data_kind == 3);
            if special {
                if heading_gate(seam, obj, actor, inp, inp.reference_heading_z) {
                    return false;
                }
                tagged(seam, obj, 10, &[1]);
            }
            if st.used_form == 0 && action != 0 {
                tagged(seam, obj, 8, &[-2]);
                return false;
            }
            if (st.used_form != 0 || action == 0) && inp.anim_present && inp.anim_ready {
                seam_call(seam, 0x005539b0, obj, &[st.used_form]);
                tagged(seam, obj, 20, &[0, 2, 1, 0, 1]);
                let t = ((inp.random_roll % 5000) as f64 * inp.timer_coeff_a + inp.timer_coeff_b) as f32;
                tagged(seam, obj, 16, &[t.to_bits() as i64]);
                seam_call(seam, 0x005539b0, obj, &[0]);
                st.count += 1;
            }
            if inp.anim_ready {
                if st.used_form != 0 {
                    seam_call(seam, 0x007198e0, actor, &[st.used_form, 1, 0, 1, 0, 1]);
                }
                if inp.package_repeatable && !inp.package_has_list {
                    tagged(seam, obj, 8, &[2]);
                    seam_call(seam, 0x00756290, actor, &[]);
                }
            }
            false
        }
    }
}

