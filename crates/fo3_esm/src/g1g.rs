//! 0x004b92b0 door activation. All callees/globals are seam inputs;
//! the event log records the canon call order.

#[derive(Default, Clone)]
pub struct DoorIn {
    pub ref_present: bool,
    pub ref_disabled: bool,
    pub has_teleport: bool,
    pub has_lock: bool,
    pub can_random: bool,
    pub random_found: bool,
    pub teleport_after_link: bool,
    pub has_actor: bool,
    pub actor_is_player: bool,
    pub process_check: bool,
    pub actor_flag214: bool,
    pub already_open: bool,
    pub lock_locked: bool,
    pub actor_flag218: bool,
    pub has_skeleton: bool,
    pub lock_has_key: bool,
    pub busy_ref_null: bool,
    pub has_lock_key: bool,
    pub state_present: bool,
    pub state_check5: bool,
    pub state_check_b: bool,
    pub player_blocked: bool,
    pub process_field28: bool,
    pub process_state608: i32,
    pub has_sound: bool,
    pub ref_flag1d0: bool,
    pub audio_busy: bool,
    pub player_flag8840: bool,
    pub cell_matches: bool,
    pub cast_again: bool,
    /// actor のアニメーションパート取得が非 null か（スケルトン解除
    /// アニメイベントのゲート）。
    pub has_anim_part: bool,
}

/// The duplicated canon lock-failure branch (key-object present or absent
/// share this tail when the key check fails / key is absent).
fn lock_fail_branch(inp: &DoorIn, ev: &mut Vec<String>) -> Option<bool> {
    if inp.actor_is_player {
        ev.push("skill:32".into());
        if inp.state_present && (inp.state_check5 || inp.state_check_b) {
            ev.push("msg:locked-special".into());
            ev.push("notify:18".into());
        } else {
            ev.push("pick-attempt".into());
        }
        return Some(false);
    }
    if !inp.has_skeleton {
        return Some(false);
    }
    if inp.has_anim_part {
        ev.push("anim:unlock".into());
    }
    ev.push("global-set:skeleton".into());
    ev.push("global-set:1".into());
    ev.push("global-set:1b".into());
    ev.push("process-call:actor,0,2,1,0,1".into());
    ev.push("global-set:none".into());
    ev.push("global-set:0".into());
    ev.push("global-set:-1".into());
    if inp.state_present {
        ev.push("state:clear".into());
        ev.push("state:refresh".into());
    }
    None
}

pub fn activate_door(inp: &DoorIn, ev: &mut Vec<String>) -> bool {
    if !inp.ref_present || inp.ref_disabled {
        return false;
    }
    let mut has_teleport = inp.has_teleport;
    if !has_teleport && inp.can_random {
        if !inp.random_found {
            ev.push("msg:no-destination".into());
            return false;
        }
        ev.push("link:random".into());
        has_teleport = inp.teleport_after_link;
        if !has_teleport {
            return false;
        }
    }
    if inp.has_actor {
        if inp.process_check && inp.actor_flag214 {
            return false;
        }
        if inp.actor_is_player {
            ev.push("player:interaction=0".into());
        }
        if inp.has_lock && inp.lock_locked && !inp.already_open {
            let has_skel = if inp.actor_flag218 { inp.has_skeleton } else { false };
            // local copy: canon recomputes hasSkeleton only under flag218
            let inp2 = &DoorIn { has_skeleton: has_skel, ..inp.clone() };
            if inp.lock_has_key {
                if inp.busy_ref_null && !inp.has_lock_key {
                    if let Some(r) = lock_fail_branch(inp2, ev) { return r; }
                } else if inp.actor_is_player && inp.busy_ref_null {
                    ev.push("busy-ref=set".into());
                    if inp.state_present {
                        ev.push("state:clear".into());
                        ev.push("state:refresh".into());
                    }
                    ev.push("sound:0x121".into());
                    ev.push("msg:key-used".into());
                    ev.push("activate-self".into());
                    ev.push("busy-ref=clear".into());
                    return true;
                }
            } else if let Some(r) = lock_fail_branch(inp2, ev) {
                return r;
            }
        }
    }
    if has_teleport && inp.has_actor {
        if !inp.player_blocked && !inp.process_field28 && inp.process_state608 != 4 {
            if inp.has_sound && inp.ref_flag1d0 {
                if inp.actor_is_player {
                    ev.push("sound:play:0x80000121".into());
                } else {
                    ev.push("sound:play:0x102".into());
                    ev.push("sound:set-pos".into());
                }
                ev.push("sound:start:0".into());
                if inp.actor_is_player && !inp.audio_busy {
                    for _ in 0..4 { ev.push("audio:flush".into()); }
                }
            }
            ev.push("process:move".into());
            return inp.actor_is_player;
        }
        ev.push("teleport:cell-world".into());
        ev.push("process:notify-ref".into());
        if inp.actor_is_player {
            if !inp.player_flag8840 {
                ev.push("player:last-door=set".into());
            }
            ev.push("player:activating=1".into());
            ev.push("player:door-load-call".into());
            ev.push("door:load-with-ref".into());
            ev.push("player:activating=0".into());
        } else {
            ev.push("activator:teleport-dest".into());
            if inp.cell_matches {
                ev.push("activator:set-z-cell".into());
            } else {
                ev.push("activator:set-z-default".into());
            }
            if inp.cast_again {
                ev.push("actor:clear-flag".into());
            }
            ev.push("move-actor".into());
        }
    } else {
        if inp.state_present {
            ev.push("state:clear".into());
            ev.push("state:refresh".into());
        }
        ev.push("link-activate".into());
    }
    true
}
