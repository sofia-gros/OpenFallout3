// Group J4: 0x0072dac0 dialogue package. Derivation: MAPPING.md 2.5.
// Tags (MAPPING section 3): 23=GetAssignedPackage 24=SetTarget
// 25=CheckInteraction 26=CheckActor 27=Finish 28=CheckPair 29=GetState
// 30=ResetState 31=Approach 32=ClearState 33=SetInteractionTarget
// 34=StartPackage 35=SetPackage 36=IsDead 37=ClearPackage
// 38=GetCurrentPackage 39=GetSecondaryPackage 40=ByteC0 41=ByteBD
// 42=SetByteC2 43=Dispatch 44=PerformAction 45=UpdatePackage 46=PointLengthSq.

use crate::process_model::{seam_call, Obj, Seam};
use crate::process_named_seams::tagged;

pub struct DialogInputs {
    pub has_target: bool,
    pub target_token: i64,
    pub player_token: i64,
    pub target_is_actor: bool,
    pub flag_3c80: bool,       // package predicate seam result
    pub check_interaction: bool,
    pub has_4020: bool,        // package capability seam result
    pub check_actor_ok: bool,
    pub check_pair_ok: bool,
    pub proc_range_raw: i64,   // procedure range seam result (int)
    pub has_proc: bool,
    pub distance: f32,         // actor-to-target distance seam result
    pub actor_has_state: bool,
    pub pkg_flag_a480: bool,
    pub pkg_flag_a4f0: bool,
    pub actor_state_code: i64, // GetState result where the canon reads it
    pub fallback_token: i64,   // 0: use the global factory seam
    pub pkg_flag_3ce0: bool,
    pub package_kind: i64,     // kind seam result (0041ca90)
    pub set_target_ok: bool,
    pub target_dead: bool,
    pub recovery_token: i64,
    pub speaker_token: i64,
    pub recipient_token: i64,
    pub dlg_flag_9620: bool,
    pub dlg_flag_5b980: bool,
    pub dlg_flag_95c0: bool,
    pub secondary_kind: i64,   // secondary package kind, -1 when absent
    pub has_secondary: bool,
    pub byte_bd: bool,
    pub speaker_is_player_branch: bool, // speaker == player token
    pub actor_is_player_pkg6: bool,     // combined actor-state gate of the canon
    pub dlg_pair_speaker_actor: bool,
    pub dlg_flag_3cc0: bool,
    pub speaker_mgr_is_dialog: bool,
    pub update_ok: bool,
    pub updated_kind28: bool,
    pub point_len_sq: f64,     // squared point distance for the far branch
    pub updated_token: i64,    // package after update, 0 when none
    pub updated_kind: i64,
    pub other_current_kind: i64, // -1 when the other process has none
    pub proc_chain_ok: bool,     // procedure chain predicate of the canon
    pub actor_flag_a5d0: bool,
}

pub struct DialogState {
    pub target_token: i64,
    pub has_target: bool,
}

/// 0x0072dac0: dialogue package (MAPPING 2.5). Returns the canon result.
pub fn dialogue_package(seam: Seam, obj: &mut Obj, actor: &mut Obj, target: &mut Obj, package: &mut Obj, inp: &DialogInputs, st: &mut DialogState) -> bool {
    let package_token = tagged(seam, obj, 23, &[]);
    let _ = package_token;
    if !st.has_target {
        tagged(seam, obj, 24, &[]);
        st.has_target = inp.set_target_ok || inp.has_target;
    }
    if inp.flag_3c80 && st.target_token == inp.player_token {
        if inp.check_interaction {
            return true;
        }
        let contact: i64 = if inp.target_is_actor { st.target_token } else { 0 };
        if inp.has_4020 && !inp.check_actor_ok {
            tagged(seam, obj, 27, &[-1]);
            return false;
        }
        if !inp.has_4020 || inp.check_pair_ok {
            let mut range: f32 = if inp.has_proc { inp.proc_range_raw as f32 } else { 0.0 };
            if range <= 0.0 {
                range = 120.0;
            }
            if inp.distance > range {
                if inp.actor_has_state {
                    tagged(seam, actor, 30, &[]);
                    return true;
                }
                if seam_call(seam, 0x006f8d70, actor, &[]) != 0 {
                    if inp.pkg_flag_a480 {
                        seam_call(seam, 0x006f8ca0, actor, &[0x200]);
                    }
                    if inp.pkg_flag_a4f0 {
                        if seam_call(seam, 0x0045c200, actor, &[]) == 0 {
                            seam_call(seam, 0x006f5b30, actor, &[]);
                        }
                        seam_call(seam, 0x006f8ca0, actor, &[0x400]);
                    }
                    seam_call(seam, 0x006f8ab0, actor, &[st.target_token, range.to_bits() as i64, 0]);
                }
                return true;
            } else {
                tagged(seam, actor, 31, &[]);
            }
            if (seam_call(seam, 0x006f8d80, actor, &[]) != 0 && seam_call(seam, 0x006f8da0, actor, &[]) == 0)
                || seam_call(seam, 0x00705930, actor, &[0, inp.player_token, 1, 0, 0]) == 0
            {
                return true;
            }
            let mut fallback = seam_call(seam, 0x005a3ca0, package, &[]);
            if fallback == 0 {
                fallback = seam_call(seam, 0x00563cf0, obj, &[1, 0]);
            }
            if contact != 0 && st.target_token != inp.player_token && !inp.pkg_flag_3ce0 {
                tagged(seam, target, 32, &[0]);
                tagged(seam, target, 33, &[inp.target_token]);
                seam_call(seam, 0x0057bd60, target, &[]);
            }
            tagged(seam, actor, 32, &[0]);
            tagged(seam, actor, 33, &[st.target_token]);
            seam_call(seam, 0x0057bd60, actor, &[contact]);
            tagged(seam, actor, 34, &[fallback, 0, 0, 1, 1]);
        }
        return true;
    }
    if inp.package_kind != 28 {
        if !st.has_target {
            if tagged(seam, obj, 24, &[]) == 0 && !inp.set_target_ok {
                tagged(seam, obj, 27, &[3]);
                return false;
            }
        } else if inp.actor_state_code == 9 {
            tagged(seam, target, 30, &[]);
            return true;
        } else if inp.actor_state_code != 4 && inp.actor_state_code != 0 {
            return false;
        }
        tagged(seam, actor, 35, &[package_token]);
        return true;
    }
    // kind 28 dialogue body
    if st.has_target && inp.target_dead {
        if inp.recovery_token != 0 {
            tagged(seam, actor, 37, &[]);
            seam_call(seam, 0x005a4a30, package, &[st.target_token, 1]);
            return false;
        }
    }
    let dialog = tagged(seam, obj, 23, &[]);
    let speaker = seam_call(seam, 0x007eb090, package, &[]);
    let recipient = seam_call(seam, 0x007eb080, package, &[]);
    let _ = (speaker, recipient);
    if (!inp.dlg_flag_9620 || seam_call(seam, 0x006f8d80, actor, &[]) == 0)
        && inp.dlg_flag_5b980 && inp.has_4020 && !inp.check_actor_ok && !inp.check_pair_ok
    {
        tagged(seam, obj, 27, &[-1]);
        return false;
    }
    if dialog == tagged(seam, obj, 38, &[]) && inp.has_secondary && inp.secondary_kind == 37
        && inp.has_4020 && inp.dlg_flag_95c0 && tagged(seam, package, 40, &[]) == 0 && !inp.check_pair_ok
    {
        seam_call(seam, 0x00704050, actor, &[0]);
        return false;
    }
    if !inp.byte_bd {
        if !inp.speaker_is_player_branch {
            if inp.speaker_token == inp.target_token {
                // speaker == actor branch (tokens coincide in this model)
                if inp.actor_is_player_pkg6 {
                    if !inp.dlg_flag_3cc0 && inp.has_4020 && !inp.dlg_pair_speaker_actor {
                        tagged(seam, actor, 43, &[0, 0, -1, 1]);
                    } else {
                        tagged(seam, obj, 27, &[1]);
                        tagged(seam, package, 42, &[1]);
                    }
                } else {
                    tagged(seam, obj, 27, &[1]);
                    tagged(seam, package, 42, &[1]);
                }
            } else {
                if !inp.has_4020 || inp.dlg_pair_speaker_actor {
                    if inp.has_4020 && !inp.dlg_flag_3cc0 && !inp.speaker_mgr_is_dialog {
                        tagged(seam, actor, 44, &[0, 1]);
                        seam_call(seam, 0x0057bd60, actor, &[]);
                    }
                    if tagged(seam, obj, 45, &[1]) != 0 {
                        let _p = tagged(seam, obj, 23, &[]);
                        if inp.updated_kind28 {
                            if inp.actor_state_code == 1 {
                                tagged(seam, obj, 27, &[1]);
                            }
                            tagged(seam, package, 42, &[1]);
                        }
                    }
                }
            }
        } else {
            if inp.actor_is_player_pkg6 {
                if inp.actor_state_code == 9 {
                    tagged(seam, actor, 30, &[]);
                }
                return true;
            }
            if !inp.has_4020 || (inp.dlg_pair_speaker_actor && !inp.proc_chain_ok) {
                tagged(seam, package, 42, &[1]);
                if tagged(seam, obj, 45, &[1]) != 0 {
                    let _p = tagged(seam, obj, 23, &[]);
                    if inp.updated_kind28 {
                        tagged(seam, obj, 27, &[1]);
                    }
                }
            } else if inp.has_4020 && inp.dlg_pair_speaker_actor {
                seam_call(seam, 0x006f8ce0, actor, &[]);
                tagged(seam, package, 42, &[1]);
                tagged(seam, actor, 32, &[4, inp.player_token]);
                seam_call(seam, 0x007af430, target, &[]);
            }
        }
        return true;
    }
    // byte_bd set
    if inp.speaker_token == inp.target_token {
        if inp.dlg_flag_95c0 {
            let mut distance: f32 = if inp.has_proc { inp.proc_range_raw as f32 } else { 0.0 };
            if distance <= 0.0 {
                distance = 400.0;
            }
            let within = if seam_call(seam, 0x006f8d70, actor, &[]) != 0 {
                inp.distance > distance
            } else {
                inp.point_len_sq > 10000.0
            };
            if within {
                seam_call(seam, 0x006f8ab0, actor, &[inp.recipient_token, distance.to_bits() as i64, 0]);
            }
        } else {
            tagged(seam, obj, 27, &[1]);
        }
    } else {
        if inp.speaker_is_player_branch && inp.actor_is_player_pkg6 {
            return true;
        }
        let package_before = tagged(seam, obj, 23, &[]);
        if tagged(seam, obj, 45, &[1]) != 0 {
            if inp.updated_token == 0 || inp.updated_token != package_before || inp.updated_kind != 10 {
                return false;
            }
            if inp.other_current_kind != 10 {
                tagged(seam, actor, 44, &[dialog, 1, 1]);
                if inp.updated_kind == 10 {
                    tagged(seam, actor, 27, &[2]);
                }
            }
            let _p = tagged(seam, obj, 23, &[]);
            if inp.updated_kind28 {
                tagged(seam, obj, 27, &[1]);
            }
        } else if inp.actor_state_code != 0 {
            if inp.actor_state_code == 4 && inp.proc_chain_ok {
                tagged(seam, obj, 27, &[2]);
                return false;
            } else if inp.actor_state_code == 4 || inp.actor_state_code == 9 || inp.actor_flag_a5d0 {
                tagged(seam, obj, 27, &[2]);
                return false;
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::process_model::Obj;

    fn base() -> DialogInputs {
        DialogInputs {
            has_target: true, target_token: 5, player_token: 99, target_is_actor: false,
            flag_3c80: false, check_interaction: false, has_4020: false, check_actor_ok: true,
            check_pair_ok: true, proc_range_raw: 0, has_proc: false, distance: 0.0,
            actor_has_state: false, pkg_flag_a480: false, pkg_flag_a4f0: false,
            actor_state_code: 0, fallback_token: 0, pkg_flag_3ce0: false,
            package_kind: 0, set_target_ok: false, target_dead: false, recovery_token: 0,
            speaker_token: 7, recipient_token: 8, dlg_flag_9620: false, dlg_flag_5b980: false,
            dlg_flag_95c0: false, secondary_kind: -1, has_secondary: false, byte_bd: false,
            speaker_is_player_branch: false, actor_is_player_pkg6: false,
            dlg_pair_speaker_actor: false, dlg_flag_3cc0: false, speaker_mgr_is_dialog: false,
            update_ok: false, updated_kind28: false, point_len_sq: 0.0, updated_token: 0,
            updated_kind: 0, other_current_kind: -1, proc_chain_ok: false, actor_flag_a5d0: false,
        }
    }

    fn run(inp: &DialogInputs) -> (bool, Vec<Vec<i64>>) {
        let mut logs: Vec<Vec<i64>> = Vec::new();
        let mut o = Obj::new(None); let mut a = Obj::new(None); let mut t = Obj::new(None); let mut p = Obj::new(None);
        let mut st = DialogState { target_token: inp.target_token, has_target: inp.has_target };
        let r = {
            let mut seam = |c: u32, _o: &mut Obj, args: &[i64]| -> i64 {
                if c == 0 { logs.push(args.to_vec()); }
                0
            };
            dialogue_package(&mut seam, &mut o, &mut a, &mut t, &mut p, inp, &mut st)
        };
        (r, logs)
    }

    #[test]
    fn kind28_gate() {
        // kind != 28 with state 0: SetPackage path returns true
        let (r, logs) = run(&base());
        assert!(r);
        assert!(logs.iter().any(|a| a[0] == 35));
        // state 1 (not 0/4/9) returns false
        let mut i = base(); i.actor_state_code = 1;
        let (r, _) = run(&i);
        assert!(!r);
        // state 9: reset path returns true
        let mut i = base(); i.actor_state_code = 9;
        let (r, logs) = run(&i);
        assert!(r);
        assert!(logs.iter().any(|a| a[0] == 30));
    }

    #[test]
    fn range_default_120() {
        // flag branch with distance 130 > default range 120 and no actor
        // state and seam 0x006f8d70 == 0: returns true without approach tag
        let mut i = base();
        i.flag_3c80 = true; i.target_token = 99; i.distance = 130.0;
        let (r, logs) = run(&i);
        assert!(r);
        assert!(!logs.iter().any(|a| a[0] == 31));
        // distance 100 <= 120: approach tag 31 fires
        i.distance = 100.0;
        let (r, logs) = run(&i);
        assert!(r);
        assert!(logs.iter().any(|a| a[0] == 31));
    }
}
