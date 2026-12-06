// Module M1: 0x00737460. Derivations: MAPPING.md 2.1.
// Tags: 1=DialogueRandom 2=FailCleanup 3=FormatMessage 4=GetAlwaysSneak
// 5=FaceTarget 6=FindEntry 7=ShootWeapon 8=PowerCheck. Self virtual calls
// use vdispatch (canon byte offsets); addressed calls use seam_call.

use crate::process_model::{seam_call, vdispatch, Obj, Seam};
use crate::process_use_weapon_pick::{pick_attack, total_weight};
use crate::process_named_seams::tagged;

#[derive(Clone, Copy)]
pub struct DetectNode {
    pub is_target_actor: bool,
    pub actor_hidden: bool, // target v22c(0)
    pub in_los: bool,
    pub state: i64,
    pub offset_len: f32,
    pub angle_abs: f32,
}

pub struct WeaponInputs {
    pub player_distance: f32,
    pub distance_threshold: f32,
    pub location_ref: bool,       // location reference resolved
    pub accepts_first: bool,      // package v13c first call
    pub accepts_second: bool,     // package v13c second call
    pub accepts_third: bool,      // package v13c in the not-fired tail
    pub locref_special_form: bool,
    pub actor_heading: f32, // actor v2bc(0)
    pub locref_rot_z: f32,
    pub angle_delta: f32, // heading-difference helper result
    pub max_angle_factor: i64,
    pub actor_flags_low: bool, // (actor flags & 0xf) != 0
    pub has_procedure: bool,
    pub procedure_has_target: bool,
    pub has_target: bool,
    pub target_kind: i64, // target kind accessor; -1 when no target
    pub p_target_present: bool,
    pub action_of_p_target: i64,
    pub action_of_target_form: i64, // kind-1 form action
    pub action_kind2: i64,
    pub reference44_action: i64,
    pub equipped_present: bool, // v148 entry
    pub equipped_is_weapon: bool,
    pub weapon_clip_rounds: i64,
    pub weapon_ammo_per_shot: i64,
    pub weapon_type: i64,
    pub weapon_burst_pred: bool, // weapon predicate 0x0047cb00
    pub has_kdata: bool,
    pub volley_fire: bool,
    pub repeat_fire: bool,
    pub burst_count: i64,
    pub volley_roll: i64,
    pub volley_wait: f32,
    pub crouch: bool,
    pub has_ammo_entry: bool,
    pub ammo_count: i64,
    pub actor_reloading: bool,
    pub anim_present: bool,
    pub reload_anim: i64,
    pub group4_type: i64,
    pub group0_idle: bool,
    pub sequence_present: bool,
    pub sequence_state: i64,
    pub has_combat_target: bool,
    pub combat_is_procedure_target: bool,
    pub use_ref_present: bool,
    pub weapon_differs_use_ref: bool,
    pub weapon_differs_target_form: bool,
    pub weapon_matches_kind2: bool,
    pub inventory_item_present: bool,
    pub entry_present: bool,
    pub entry_object_present: bool,
    pub combat_differs_locref: bool,
    pub face_target_result: bool,
    pub can_use_pred: bool, // v7f4(actor, true)
    pub package_location_pred: bool, // package 0x005a4020
    pub combat_vfc: bool,
    pub package_v140_result: bool,
    pub hold_fire: bool,
    pub combat_distance: f32,
    pub detect_nodes: Vec<DetectNode>,
    pub detect_angle_threshold: f32,
    pub alert_a: bool, // v450()
    pub alert_b: bool, // v448()
    pub actor_moving: bool, // actor 0x006f8d70
    pub combat_state: i64,  // v3e0()
    pub combat_is_actor: bool, // combat target v100()
    pub opponent_state: i64,   // opponent 0x006f7370
    pub attack_available: [bool; 6],
    pub power_ok: bool,
    pub power_delta_y: f32,
    pub actor_pred_c200: bool,
    pub pred_v1b0: bool,
    pub swimming: bool,
    pub actor_pred_cb00: bool,
    pub attack_allowed: bool, // actor 0x0070e560(group)
    pub anim_ready: bool,     // anim 0x0045e180
    pub actor_state: i64,     // actor 0x006f7370
    pub alert_timer_value: f32,
    pub frame_delta: f32,
    pub attack_roll_raw: i64,
    pub pick_raw: i64,
}
pub struct WeaponState {
    pub package_state_flag: bool,
    pub object_type: i64,
    pub first_index: i64,
    pub second_index: i64,
    pub third_index: i64,
    pub second_anim_value: f32,
    pub first_anim_value: f32,
    pub weapon_alert_drawn: bool,
    pub force_sneak: bool,
}

/// 0x00737460: use-weapon package (MAPPING 2.1).
pub fn use_weapon_package(seam: Seam, obj: &mut Obj, actor: &mut Obj, inp: &WeaponInputs, st: &mut WeaponState) -> bool {
    vdispatch(seam, obj, 0x278, &[]); // package
    seam_call(seam, 0x004edbf0, actor, &[0, 0]);
    if inp.player_distance > inp.distance_threshold {
        return true;
    }
    tagged(seam, obj, 1, &[]);
    vdispatch(seam, obj, 0x08c, &[]); // actor argument slot
    if !inp.accepts_first {
        tagged(seam, obj, 2, &[]);
        vdispatch(seam, obj, 0x284, &[-1]);
        return false;
    } else if inp.location_ref && inp.locref_special_form && !st.package_state_flag {
        let angle = seam_call(seam, 0x004759f0, actor, &[(inp.actor_heading.to_bits()) as i64, (inp.locref_rot_z.to_bits()) as i64]);
        let _ = angle;
        let max_angle = (inp.max_angle_factor as f64 * 0.01745329238474369) as f32;
        if inp.angle_delta.abs() > max_angle {
            seam_call(seam, 0x00703490, actor, &[(inp.locref_rot_z.to_bits()) as i64, 0]);
            vdispatch(seam, obj, 0x620, &[0]);
            return false;
        }
        seam_call(seam, 0x006f8ce0, actor, &[]);
        vdispatch(seam, obj, 0x63c, &[1]);
        vdispatch(seam, actor, 0x2c4, &[(inp.locref_rot_z.to_bits()) as i64]);
        vdispatch(seam, obj, 0x290, &[]);
    } else if inp.actor_flags_low {
        seam_call(seam, 0x006f8ce0, actor, &[]);
        vdispatch(seam, obj, 0x290, &[]);
    }
    let mut combat_target = inp.has_procedure && inp.procedure_has_target;
    if !combat_target {
        combat_target = inp.has_combat_target;
        if inp.has_target {
            match inp.target_kind {
                0 => {}
                3 => {}
                1 | 2 => {
                    tagged(seam, obj, 3, &[]);
                }
                _ => {}
            }
        }
    }
    if !inp.has_target {
        st.object_type = 0;
    } else {
        if inp.p_target_present && (inp.target_kind == 0 || inp.target_kind == 3) {
            st.object_type = seam_call(seam, 0x005a7160, obj, &[]);
            if st.object_type == 0 {
                st.object_type = inp.action_of_p_target;
            }
        } else if inp.target_kind == 1 {
            st.object_type = inp.action_of_target_form;
        } else if inp.target_kind == 2 {
            st.object_type = inp.action_kind2;
        }
        if inp.p_target_present && st.object_type == 0 {
            st.object_type = inp.action_of_p_target;
            vdispatch(seam, obj, 0x12c, &[]);
            st.object_type = inp.reference44_action;
        }
    }
    let mut weapon = inp.equipped_present && inp.equipped_is_weapon;
    match st.object_type {
        0xc | 0xd | 0x15 | 0x16 | 0x17 => {}
        _ => {
            tagged(seam, obj, 3, &[]);
            return false;
        }
    }
    if !inp.can_use_pred && st.object_type != 0x15 {
        tagged(seam, obj, 2, &[]);
        vdispatch(seam, obj, 0x284, &[2]);
        return false;
    }
    if weapon {
        match inp.target_kind {
            1 => {
                if inp.weapon_differs_target_form {
                    seam_call(seam, 0x007198e0, actor, &[1, 0, 1, 0, 1]);
                    return true;
                }
            }
            0 | 3 => {
                if inp.use_ref_present && inp.weapon_differs_use_ref {
                    seam_call(seam, 0x007198e0, actor, &[1, 0, 1, 0, 1]);
                    return true;
                }
            }
            2 => {
                if !inp.weapon_matches_kind2 && inp.inventory_item_present {
                    seam_call(seam, 0x007198e0, actor, &[1, 0, 1, 0, 1]);
                    return true;
                }
            }
            _ => {}
        }
    }
    if st.second_index <= 0 && weapon {
        let rounds = inp.weapon_clip_rounds;
        st.second_index = if rounds >= 1 { rounds } else { 1 };
        if inp.has_kdata && inp.volley_fire {
            let volley = seam_call(seam, 0x004d32a0, obj, &[]);
            let volley = if volley != 0 { volley } else { inp.volley_roll };
            if volley > 0 {
                st.second_index = volley;
            }
        }
    }
    if st.second_index > 0 && st.first_index >= st.second_index {
        st.third_index += 1;
        st.second_index = -1;
        st.first_index = 0;
        if weapon && inp.weapon_burst_pred && !inp.repeat_fire && st.third_index >= inp.burst_count {
            seam_call(seam, 0x006fef60, actor, &[0]);
            seam_call(seam, 0x007133e0, actor, &[1, 0, 0, 0, 1]);
            st.second_anim_value = 0.0;
        } else if inp.volley_fire {
            let w = seam_call(seam, 0x0044a330, obj, &[]);
            st.second_anim_value = if w != 0 { f32::from_bits(w as u32) } else { inp.volley_wait };
        }
    }
    if inp.has_kdata && inp.crouch && tagged(seam, obj, 4, &[]) == 0 {
        let need_reload = inp.has_ammo_entry && inp.ammo_count <= 1 && weapon && inp.weapon_ammo_per_shot > 0;
        let reloading = inp.actor_reloading || (inp.anim_present && inp.reload_anim != 0xff);
        let attacking = inp.group4_type >= 0x18 && inp.group4_type <= 0x8a;
        let crouch_tmp = !attacking && (need_reload || reloading);
        let idle = inp.group0_idle;
        st.force_sneak = crouch_tmp;
        if need_reload {
            if attacking {
                seam_call(seam, 0x0045e4c0, actor, &[4, 0]);
            } else if idle && !reloading && inp.sequence_present && inp.sequence_state == 1 {
                seam_call(seam, 0x006f7750, actor, &[]);
            }
        }
        if crouch_tmp || idle || (need_reload && attacking) {
            if combat_target {
                tagged(seam, obj, 5, &[0]);
            }
            if combat_target {
                vdispatch(seam, obj, 0x630, &[]);
            }
            return false;
        }
    }
    if !inp.accepts_second {
        seam_call(seam, 0x00756290, actor, &[]);
        vdispatch(seam, obj, 0x284, &[-1]);
        return false;
    }
    weapon = inp.equipped_present && inp.equipped_is_weapon;
    if st.object_type == 0x15 {
        if weapon {
            seam_call(seam, 0x007133e0, actor, &[1, 0, 0, 0, 1]);
            return true;
        }
    } else if !weapon {
        let entry = if inp.p_target_present || inp.has_target {
            tagged(seam, obj, 6, &[]) != 0 || inp.entry_present
        } else {
            inp.entry_present
        };
        let mut new_weapon = inp.inventory_item_present;
        if !new_weapon && entry {
            new_weapon = inp.entry_object_present;
        }
        if new_weapon {
            seam_call(seam, 0x007198e0, actor, &[1, 0, 1, 0, 1]);
        } else {
            tagged(seam, obj, 2, &[]);
            vdispatch(seam, obj, 0x284, &[2]);
        }
        if entry {
            seam_call(seam, 0x007198e0, actor, &[1, 0, 1, 0, 1]);
            seam_call(seam, 0x0047fd30, obj, &[]);
            seam_call(seam, 0x0086ba60, obj, &[]);
        }
        return true;
    }
    let mut can_fire = st.second_anim_value <= 0.0;
    if can_fire && !inp.repeat_fire && st.third_index >= inp.burst_count {
        tagged(seam, obj, 2, &[]);
        vdispatch(seam, obj, 0x284, &[2]);
        return true;
    }
    if can_fire && combat_target && inp.combat_differs_locref {
        tagged(seam, obj, 5, &[0]);
        can_fire = inp.face_target_result;
    }
    if can_fire && inp.package_location_pred && combat_target {
        if inp.combat_vfc {
            vdispatch(seam, obj, 0x140, &[0, -1]);
            can_fire = inp.package_v140_result;
        } else {
            can_fire = false;
        }
    }
    if can_fire && inp.hold_fire {
        let dist_sqr = inp.combat_distance * inp.combat_distance;
        for node in &inp.detect_nodes {
            if node.is_target_actor {
                continue;
            }
            if node.actor_hidden {
                continue;
            }
            if !node.in_los {
                continue;
            }
            if node.state <= 0 {
                continue;
            }
            if node.offset_len >= dist_sqr {
                continue;
            }
            if node.angle_abs < inp.detect_angle_threshold {
                can_fire = false;
                break;
            }
        }
    }
    if !inp.alert_a && !inp.alert_b {
        seam_call(seam, 0x006fef60, actor, &[1]);
        st.weapon_alert_drawn = true;
    } else if can_fire {
        let roll_raw = seam_call(seam, 0x00456900, obj, &[]);
        let roll_raw = if roll_raw != 0 { roll_raw } else { inp.attack_roll_raw };
        let attack_roll = roll_raw % 100;
        let firing_weapon = inp.equipped_present && inp.equipped_is_weapon;
        if firing_weapon && inp.weapon_type >= 3 {
            tagged(seam, obj, 7, &[]);
        } else if inp.actor_moving {
            if inp.combat_state == -1 {
                if combat_target && inp.combat_is_actor && attack_roll >= 40 && (inp.opponent_state == 2 || inp.opponent_state == 4) {
                    seam_call(seam, 0x00707830, actor, &[1]);
                    st.second_anim_value = inp.alert_timer_value;
                    return false;
                }
                let total = total_weight(&inp.attack_available);
                let mut attack_group: i64 = 0xff; // canon sentinel: starts at 0xff, compared against -1
                if total > 0 {
                    let pick_raw = seam_call(seam, 0x00456900, obj, &[]);
                    let pick_raw = if pick_raw != 0 { pick_raw } else { inp.pick_raw };
                    let pick = pick_raw % total;
                    attack_group = pick_attack(&inp.attack_available, pick);
                }
                if attack_group != -1 {
                    tagged(seam, obj, 8, &[attack_group]);
                    if inp.power_ok && inp.power_delta_y != 0.0 {
                        attack_group = if attack_roll <= 20 { 0x1a } else { 0x20 };
                    }
                }
                if inp.actor_pred_c200 && !inp.pred_v1b0 && !inp.swimming {
                    attack_group = 0x5c;
                }
                if !inp.actor_pred_cb00 {
                    if attack_group != -1 && inp.attack_allowed {
                        st.second_anim_value = 0.8;
                    }
                } else {
                    st.second_anim_value = 0.8;
                }
            } else if inp.actor_pred_cb00 {
                seam_call(seam, 0x00707830, actor, &[0]);
            }
        }
    } else {
        vdispatch(seam, obj, 0x390, &[]);
        vdispatch(seam, obj, 0x430, &[0]);
        if combat_target {
            tagged(seam, obj, 5, &[0]);
        }
        if !inp.accepts_third && inp.actor_state == -1 && inp.anim_ready {
            vdispatch(seam, obj, 0x284, &[-1]);
        }
        if st.first_anim_value <= 0.0 {
            st.second_anim_value -= inp.frame_delta;
        }
    }
    if combat_target {
        vdispatch(seam, obj, 0x630, &[]);
    }
    false
}