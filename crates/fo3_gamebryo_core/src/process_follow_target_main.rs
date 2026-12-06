// Module M2: 0x00734b00. Derivations: MAPPING.md 2.2.
// Tags: 9=SetUseSoft 10=ReleaseData.
// Self virtual calls go through vdispatch with the canon byte offsets;
// addressed calls go through seam_call; global values are supplied inputs.
// Object tokens are i64 state values (0 = none); comparisons against the
// player token are supplied booleans.

use crate::process_follow_target_branches::{flag_b_branch, no_flag_b_branch};
use crate::process_model::{seam_call, vdispatch, Obj, Seam};
use crate::process_named_seams::tagged;

pub struct FollowTargetInputs {
    pub time_pred: f32, // global clock predicate result
    pub self_state: i64, // v4bc()
    pub pkg_data_present: bool,
    pub target_dead80: bool,
    pub target_dead_a0: bool,
    pub target_v22c: bool,
    pub package_is_current: bool,
    pub package_type: i64,
    pub package_subtype: i64,
    pub target_is_player: bool,
    pub self_v2d8: bool,
    pub player_distance: f32,
    pub player_dist_threshold: f32,
    pub player_moving: bool,
    pub pkg_ref_present: bool,
    pub ref_present: bool,
    pub ref_is_furniture: bool,
    pub actor_state: i64, // actor v214()
    pub form_special_a: bool,
    pub form_special_b: bool,
    pub cover_ref_present: bool,
    pub package_radius: f32,
    pub target_is_furniture: bool,
    pub marker_pred: bool, // target marker predicate 0x004e6e30(marker, 1)
    pub marker_cell_match: bool,
    pub marker_search_ok: bool,
    pub marker_index: i64,
    pub marker_move_ok: bool,
    pub cover_delta_len: f32,
    pub cover_limit: i64,
    pub package_v144_result: bool,
    pub follow: bool,
    pub current_pkg_present: bool,
    pub current_pkg_type: i64,
    pub loc_ref_is_furniture: bool,
    pub package_pred_9620: bool,
    pub delta2_len: f32,
    pub actor_moving: bool,
    pub threshold_value: f32, // min-seam result
    pub move_ok: bool,
    pub pos_search_ok: bool,
    pub pos_index: i64,
    pub path_ok: bool,
    pub target_v100: bool,
    pub target_actor_state: i64,
    pub target_pos_ptr_present: bool,
    pub actor_pred_8220: bool,
    pub package_pred_a480: bool,
    pub actor_pred_3bb0: bool,
    pub self_v22c_present: bool,
    pub self_v22c_type: i64,
    pub actor_pred_e8f0: bool,
    pub actor_pred_6950: bool,
    pub player_pred_c200: bool,
    pub actor_pred_c200: bool,
    pub actor_blocked60: bool,
    pub target_heading_z: f32,
    pub target_differs_actor: bool,
    pub actor_flags_low: bool,
    pub actor_pred_8da0: bool,
    pub actor_pred_8d80: bool,
    pub setup_result: bool, // setup call 0x0072ff10
    pub frame_delta: f32,
    pub anim_present: bool,
    pub anim_ready: bool,
    pub data_unk4: i64,
    pub data_unkc: i64,
    pub table_value: i64,
    pub target_v0fc: bool,
    pub actor_v218: bool,
    pub target_v218: bool,
    pub target_actor_pred: bool, // 0x006fa5d0
    pub package_pred_3bb0: bool,
    pub package_ref_present: bool,
    pub package_ref_pred_zero: bool,
    pub package_pred_49a0: bool,
    pub package_pred_efd0: bool,
    pub target_process_present: bool,
    pub target_process_type: i64,
    pub current_time: f32,
}

pub struct FollowTargetState {
    pub target: i64,
    pub data: i64,
    pub furniture: i64,
    pub marker: u8,
    pub flag22a: bool,
    pub f44: i64,
    pub count58: i64,
    pub timer334: f32,
    pub flag375: bool,
    pub f294: f32,
    pub f68: i64,
    pub self_pos_set: bool,
}

/// 0x00734b00: follow / interact with the current target (MAPPING 2.2).
pub fn follow_target(seam: Seam, obj: &mut Obj, actor: &mut Obj, flag_b: bool, inp: &FollowTargetInputs, st: &mut FollowTargetState) -> bool {
    seam_call(seam, 0x00617c50, obj, &[1]);
    if inp.time_pred > 0.0 || (inp.self_state != 4 && inp.self_state != 0) {
        return false;
    }
    vdispatch(seam, obj, 0x27c, &[]); // package
    let _ = inp.pkg_data_present;
    if st.target == 0 || inp.target_dead80 {
        vdispatch(seam, obj, 0x08c, &[]);
    }
    if st.target == 0 {
        if flag_b {
            vdispatch(seam, obj, 0x288, &[1]);
        }
        return false;
    }
    if inp.target_dead80 || inp.target_dead_a0 {
        if inp.target_dead80 {
            seam_call(seam, 0x005a4a30, obj, &[st.target, 1]);
        }
        if flag_b {
            vdispatch(seam, obj, 0x288, &[1]);
        }
        return false;
    }
    if inp.target_v22c && st.data == 0 {
        if inp.package_is_current {
            seam_call(seam, 0x00704050, actor, &[0]);
        } else {
            seam_call(seam, 0x005a4a30, obj, &[st.target, 1]);
        }
        return false;
    }
    let _old_target = st.target; // canon local: target captured before the reference block
    if inp.package_type == 0x1c {
        if inp.target_is_player && inp.self_v2d8 && inp.player_distance > inp.player_dist_threshold && inp.player_moving {
            if inp.pkg_data_present {
                let d = seam_call(seam, 0x004e7e00, actor, &[]);
                let d = if d != 0 { f32::from_bits(d as u32) } else { inp.player_distance };
                if d > 600.0 {
                    seam_call(seam, 0x00704050, actor, &[0]);
                    return false;
                }
            }
        } else if inp.pkg_ref_present {
            vdispatch(seam, obj, 0x12c, &[]);
        }
    }
    if (inp.ref_present && inp.ref_is_furniture) || inp.actor_state == 4 {
        if inp.form_special_a || inp.form_special_b {
            vdispatch(seam, obj, 0x628, &[]);
            return true;
        }
    }
    let mut present = false;
    if inp.target_is_furniture {
        if st.furniture == 0 || st.furniture != st.target {
            if st.furniture != 0 && (inp.actor_state == 4 || inp.actor_state == 9) {
                vdispatch(seam, actor, 0x418, &[]);
            } else {
                st.furniture = st.target;
                seam_call(seam, 0x00756470, obj, &[]);
            }
        }
        if inp.actor_state != 0 {
            present = true;
        }
        if st.furniture != 0 && inp.actor_state == 0 && inp.marker_pred && !inp.actor_moving {
            st.furniture = 0;
            vdispatch(seam, obj, 0x294, &[]);
            vdispatch(seam, obj, 0x12c, &[0]);
            return false;
        }
        if st.marker == 0x7f && inp.marker_cell_match {
            if inp.marker_search_ok {
                st.furniture = st.target;
                seam_call(seam, 0x006f8af0, actor, &[]);
                if !inp.marker_move_ok {
                    return false;
                }
                st.marker = inp.marker_index as u8;
            } else {
                st.furniture = 0;
                vdispatch(seam, obj, 0x12c, &[0]);
                if flag_b {
                    if inp.package_subtype == 2 {
                        vdispatch(seam, obj, 0x288, &[-1]);
                    } else {
                        vdispatch(seam, obj, 0x288, &[1]);
                    }
                }
                return false;
            }
        }
    }
    if inp.cover_ref_present {
        if inp.cover_delta_len <= inp.cover_limit as f32 {
            present = true;
        }
    } else if !present {
        vdispatch(seam, obj, 0x144, &[0]);
        present = inp.package_v144_result;
    }
    let follow = inp.follow;
    if !present && !follow {
        approach(seam, obj, actor, flag_b, inp, st)
    } else {
        interact(seam, obj, actor, flag_b, inp, st)
    }
}

fn approach(seam: Seam, obj: &mut Obj, actor: &mut Obj, flag_b: bool, inp: &FollowTargetInputs, st: &mut FollowTargetState) -> bool {
    if (!inp.current_pkg_present || inp.current_pkg_type != 0x1c) && (inp.actor_state == 4 || inp.self_state == 9) {
        if inp.package_type == 0x1c && inp.loc_ref_is_furniture && inp.package_pred_9620 {
            return false;
        }
        vdispatch(seam, actor, 0x418, &[]);
        return false;
    }
    if inp.actor_moving || inp.delta2_len > inp.threshold_value {
        if inp.cover_ref_present {
            seam_call(seam, 0x006f8a70, actor, &[(inp.package_radius.to_bits()) as i64, 0]);
            if !inp.move_ok {
                return false;
            }
        } else if inp.target_is_furniture {
            if inp.pos_search_ok {
                seam_call(seam, 0x006f8ba0, actor, &[5]);
                tagged(seam, obj, 9, &[]);
                seam_call(seam, 0x00702d60, actor, &[]);
                if !inp.path_ok {
                    return false;
                }
                st.marker = inp.pos_index as u8;
            } else {
                st.furniture = 0;
                vdispatch(seam, obj, 0x294, &[]);
                vdispatch(seam, obj, 0x12c, &[0]);
                if flag_b {
                    vdispatch(seam, obj, 0x288, &[1]);
                }
                return false;
            }
        } else if inp.target_v100 && inp.target_actor_state == 4 {
            seam_call(seam, 0x006f8a70, actor, &[5, 0]);
            if !inp.move_ok {
                return false;
            }
        } else {
            seam_call(seam, 0x006f8a70, actor, &[(inp.package_radius.to_bits()) as i64, 0]);
            if !inp.move_ok {
                return false;
            }
        }
        st.self_pos_set = true;
    }
    if !inp.actor_moving {
        let _flags13c: i64 = 0x100; // canon local, kept
        if inp.actor_pred_8220 || inp.package_pred_a480 || inp.actor_pred_3bb0 || inp.package_type == 0x15
            || (inp.self_v22c_present && inp.self_v22c_type == 0x12) {
            seam_call(seam, 0x006f8ca0, actor, &[0x200]);
        }
        if inp.actor_pred_e8f0 || (inp.actor_pred_6950 && inp.player_pred_c200) {
            if !inp.actor_pred_c200 {
                seam_call(seam, 0x006f5b30, actor, &[]);
            }
            seam_call(seam, 0x006f8ca0, actor, &[0x400]);
        }
    }
    false
}

fn interact(seam: Seam, obj: &mut Obj, actor: &mut Obj, flag_b: bool, inp: &FollowTargetInputs, st: &mut FollowTargetState) -> bool {
    vdispatch(seam, obj, 0x12c, &[st.target]);
    let mut acted = true;
    if !inp.actor_blocked60 {
        if inp.form_special_a && !inp.follow {
            seam_call(seam, 0x00703490, actor, &[(inp.target_heading_z.to_bits()) as i64, 0]);
        }
        if inp.target_differs_actor && inp.target_v100 && inp.actor_state != 4 {
            if inp.actor_state == 9 {
                vdispatch(seam, actor, 0x418, &[]);
                return true;
            }
            seam_call(seam, 0x00703430, actor, &[0]);
        }
    }
    let early = if flag_b {
        flag_b_branch(seam, obj, actor, inp, st, &mut acted)
    } else {
        no_flag_b_branch(seam, obj, actor, inp, st)
    };
    if let Some(r) = early {
        return r;
    }
    if (!inp.anim_present || inp.anim_ready) && st.data != 0 && (st.target == 0 || !inp.target_is_furniture)
        && (acted || !inp.actor_pred_8d80) {
        tagged(seam, obj, 10, &[st.data]);
        st.data = 0;
        vdispatch(seam, obj, 0x12c, &[0]);
        st.f68 = 0;
        return true;
    }
    false
}
