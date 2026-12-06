// Module M2b: 0x00734b00 interaction branches (MAPPING.md 2.2 sections
// 13/14). Split from m2_follow_target.rs only for the module size rule;
// the call order is exactly the canon order.

use crate::process_follow_target_main::{FollowTargetInputs, FollowTargetState};
use crate::process_model::{seam_call, vdispatch, Obj, Seam};

fn setup_sequence(seam: Seam, obj: &mut Obj, _actor: &mut Obj, _inp: &FollowTargetInputs, st: &mut FollowTargetState) {
    st.flag375 = true;
    vdispatch(seam, obj, 0x394, &[]);
}

fn furniture_branch(seam: Seam, obj: &mut Obj, actor: &mut Obj, inp: &FollowTargetInputs, st: &mut FollowTargetState, with_v288: bool) -> Option<bool> {
    if inp.actor_state != 4 && inp.actor_state != 9 {
        if !st.flag22a {
            vdispatch(seam, obj, 0x288, &[1]);
            st.f44 = 0;
            vdispatch(seam, obj, 0x294, &[]);
            st.flag22a = true;
            return Some(true);
        }
        seam_call(seam, 0x00754750, actor, &[]);
        None
    } else {
        if with_v288 {
            vdispatch(seam, obj, 0x288, &[1]);
        }
        vdispatch(seam, obj, 0x4ec, &[1]);
        if inp.table_value == 0x35 && with_v288 {
            vdispatch(seam, obj, 0x118, &[1]);
        }
        Some(true)
    }
}

pub fn flag_b_branch(seam: Seam, obj: &mut Obj, actor: &mut Obj, inp: &FollowTargetInputs, st: &mut FollowTargetState, acted: &mut bool) -> Option<bool> {
    if !inp.follow {
        if st.data != 0 && !inp.target_is_furniture && !inp.target_v0fc {
            vdispatch(seam, obj, 0x628, &[st.data]);
            *acted = !inp.actor_flags_low && !inp.actor_pred_8da0;
            if *acted {
                if !st.flag375 {
                    setup_sequence(seam, obj, actor, inp, st);
                    vdispatch(seam, obj, 0x628, &[st.target]);
                    seam_call(seam, 0x0072ff10, actor, &[st.target]);
                    if inp.setup_result {
                        st.timer334 = 1.0;
                        return Some(false);
                    }
                    st.timer334 = 0.0;
                }
                if st.timer334 <= 0.0 {
                    seam_call(seam, 0x004ee000, obj, &[1, inp.data_unk4, inp.data_unkc]);
                    st.count58 -= 1;
                    st.flag375 = false;
                    vdispatch(seam, obj, 0x644, &[1]);
                    if st.count58 <= 0 {
                        vdispatch(seam, obj, 0x288, &[1]);
                        vdispatch(seam, obj, 0x4ec, &[1]);
                        vdispatch(seam, obj, 0x118, &[1]);
                        st.flag375 = false;
                    }
                } else {
                    st.timer334 -= inp.frame_delta;
                }
            }
            None
        } else if !inp.target_v0fc && !inp.target_is_furniture {
            if !st.flag375 {
                setup_sequence(seam, obj, actor, inp, st);
                vdispatch(seam, obj, 0x628, &[st.target]);
                seam_call(seam, 0x0072ff10, actor, &[st.target]);
                return Some(false);
            }
            if !inp.anim_present || inp.anim_ready {
                vdispatch(seam, obj, 0x288, &[1]);
                if st.data != 0 {
                    seam_call(seam, 0x004ee000, obj, &[1, inp.data_unk4, inp.data_unkc]);
                } else {
                    seam_call(seam, 0x004ee000, obj, &[1, 0, 1]);
                }
                vdispatch(seam, obj, 0x4ec, &[1]);
                if inp.table_value == 0x35 {
                    vdispatch(seam, obj, 0x118, &[1]);
                }
                vdispatch(seam, obj, 0x644, &[1]);
                st.flag375 = false;
            }
            None
        } else if inp.target_is_furniture {
            furniture_branch(seam, obj, actor, inp, st, true)
        } else {
            st.f294 = inp.current_time;
            if inp.actor_v218 || !inp.target_v218 {
                if inp.target_v100 && inp.target_actor_pred {
                    vdispatch(seam, obj, 0x2ac, &[st.target]);
                    return Some(false);
                }
                if inp.package_subtype == 0x16 && inp.package_pred_3bb0 && inp.package_ref_present && inp.package_ref_pred_zero {
                    vdispatch(seam, obj, 0x288, &[2]);
                    vdispatch(seam, actor, 0x28c, &[]);
                }
                if !inp.package_pred_49a0 && inp.target_v22c && st.data == 0 {
                    seam_call(seam, 0x005a4a30, obj, &[st.target, 1]);
                }
                seam_call(seam, 0x004ee000, obj, &[1, 0, 1]);
            } else {
                seam_call(seam, 0x004ee000, obj, &[0, 0, 1]);
            }
            Some(true)
        }
    } else if !inp.package_pred_efd0 {
        if inp.package_type == 2 {
            if inp.target_v100 {
                vdispatch(seam, obj, 0x288, &[1]);
            }
            None
        } else {
            st.flag375 = false;
            vdispatch(seam, obj, 0x644, &[1]);
            if inp.target_is_furniture {
                seam_call(seam, 0x006f8a70, actor, &[0, 0]);
            } else {
                if st.data != 0 && st.count58 <= 0 {
                    vdispatch(seam, obj, 0x284, &[-1]);
                } else if st.data != 0 {
                    vdispatch(seam, obj, 0x12c, &[0]);
                    crate::process_named_seams::tagged(seam, obj, 10, &[st.data]);
                    st.data = 0;
                }
                if st.target != 0 {
                    seam_call(seam, 0x006f8a70, actor, &[0, 0]);
                    return Some(false);
                }
            }
            None
        }
    } else {
        if inp.target_is_furniture {
            seam_call(seam, 0x006f8a70, actor, &[0, 0]);
        } else {
            seam_call(seam, 0x006f8a70, actor, &[(inp.package_radius.to_bits()) as i64, 0]);
        }
        Some(false)
    }
}

pub fn no_flag_b_branch(seam: Seam, obj: &mut Obj, actor: &mut Obj, inp: &FollowTargetInputs, st: &mut FollowTargetState) -> Option<bool> {
    if !inp.follow {
        if inp.target_is_furniture {
            furniture_branch(seam, obj, actor, inp, st, false)
        } else if st.data != 0 {
            if !st.flag375 {
                setup_sequence(seam, obj, actor, inp, st);
                seam_call(seam, 0x0072ff10, actor, &[st.target]);
                vdispatch(seam, obj, 0x628, &[st.target]);
                return Some(false);
            }
            if !inp.anim_present || inp.anim_ready {
                let ok = seam_call(seam, 0x004ee000, obj, &[0, inp.data_unk4, inp.data_unkc]);
                if ok == 0 && !inp.move_ok {
                    vdispatch(seam, obj, 0x12c, &[0]);
                } else {
                    if st.count58 <= inp.data_unkc {
                        vdispatch(seam, obj, 0x288, &[1]);
                    }
                    crate::process_named_seams::tagged(seam, obj, 10, &[st.data]);
                    st.data = 0;
                    vdispatch(seam, obj, 0x12c, &[0]);
                }
                st.flag375 = false;
                vdispatch(seam, obj, 0x644, &[1]);
            }
            None
        } else {
            if inp.package_type == 7 {
                vdispatch(seam, obj, 0x288, &[1]);
                vdispatch(seam, obj, 0x294, &[]);
                return Some(true);
            }
            if inp.target_v218 {
                if inp.actor_state == 0 || inp.actor_state == 4 || inp.actor_state == 9 {
                    seam_call(seam, 0x004ee000, obj, &[0, 0, 1]);
                }
            } else {
                if !st.flag375 {
                    setup_sequence(seam, obj, actor, inp, st);
                    seam_call(seam, 0x0072ff10, actor, &[st.target]);
                    vdispatch(seam, obj, 0x628, &[st.target]);
                    return Some(false);
                }
                if inp.anim_present && inp.anim_ready {
                    vdispatch(seam, obj, 0x644, &[1]);
                    seam_call(seam, 0x004ee000, obj, &[0, 0, 1]);
                    st.flag375 = false;
                }
            }
            None
        }
    } else if inp.package_pred_efd0 {
        seam_call(seam, 0x006f8a70, actor, &[(inp.package_radius.to_bits()) as i64, 0]);
        Some(false)
    } else if inp.package_type == 2 {
        if inp.target_v100 {
            if inp.target_process_present && inp.target_process_type == 6 {
                vdispatch(seam, obj, 0x288, &[1]);
            } else {
                vdispatch(seam, obj, 0x288, &[-1]);
                return Some(false);
            }
        }
        None
    } else {
        None
    }
}
