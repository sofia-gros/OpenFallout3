//! g1k: 0054f830 (creature Activate), 00556810 (NPC Activate).
//! Decision chains are exact; dialogue-menu construction tails are
//! ordered event traces (FIN items in PLACEMENT.md).
use crate::common::*;

#[derive(Default, Clone)]
pub struct ActIn {
    pub target_cast: bool,
    pub activator_cast: bool,
    pub dying: bool,
    pub process: bool,
    pub talk_target: bool,
    pub has_health: bool,
    pub fade_state: bool,
    pub activator_is_player: bool,
    pub target_is_player: bool,
    pub player_resting: bool,
    pub npc_unk_c1: bool,
    pub npc_fun6f6ff0: bool,
    pub clock: f32,
    pub package15: bool,
    pub package_vcall: bool,
    pub in_combat: bool,
    pub teammate: bool,
    pub knock: u32,
    pub creature_type: u32,
    pub paralysed: bool,
    pub paralysed_check: bool, // failure composite: no controller || !controller seam || player sneak seam
    pub object_to_get: bool,
    pub object_cast_ok: bool,
    pub should_attack: bool,
    pub knocked_flag: bool,
    pub knocked_fun: bool,
    pub essential: bool,
    pub caught_pickpocket: bool,
    pub fun3: bool,
    pub dialogue_item: bool,
    pub say_once: bool,
    pub sit_state: u32,
    pub furniture_marker: Option<u32>,
    pub idle_state: u32,
    pub target_is_player_target: bool,
    pub activator_aiming: bool,
    pub magic_number_ok: bool, // global seam != 0x3f1
    pub detected: bool,
    // --- dialogue-menu construction seams (gate interior) ---
    /// say-once extra conditions hold (both extra item checks pass)
    pub say_once_extra_ok: bool,
    /// target's first idle query blocks the stop-movement call
    pub target_idle_blocked: bool,
    /// target's second idle query (NPC branch P only)
    pub target_idle_blocked2: bool,
    /// target's package target is the player
    pub package_target_is_player: bool,
    /// target has a current package, and its type (0 = schedule type)
    pub target_package_present: bool,
    pub target_package_type: u32,
    /// a schedule exists, and whether it has a next entry
    pub schedule_present: bool,
    pub schedule_has_next: bool,
    /// activator's current package casts to a dialogue package
    pub activator_dialogue_topic: bool,
    pub activator_package_present: bool,
    pub activator_package_type: u32,
    /// activator's package passes the extra dialogue-entry query (NPC)
    pub activator_package_dialogue_ok: bool,
    /// activator is in combat (NPC branch Q topic gate)
    pub activator_in_combat: bool,
    /// target and activator are the same actor
    pub target_is_activator: bool,
    /// activator's package-presence query result (face / v-call gate)
    pub activator_package_query: bool,
    pub activator_vcall_ok: bool,
    pub activator_is_character: bool,
    pub target_is_character: bool,
    /// the two package queries that can suppress the NPC branch-R face call
    pub package_face_block_a: bool,
    pub package_face_block_b: bool,
    /// should-attack-target verdicts for the NPC dead-branch checks
    pub attack_verdict: bool,
    pub target_should_attack: bool,
    pub attack_verdict2: bool,
    /// activator passes the not-blocked query of the reverse attack check
    pub activator_not_blocked: bool,
    /// player-side queries of the NPC pickpocket path
    pub player_c200: bool,
    pub pickpocket_blocked: bool,
}

/// Schedule rule shared by the menu branches: a schedule with no next
/// entry sets the process target to (activator, 2); anything else sets
/// (activator, 1) on the activator's own process.
fn schedule_rule(t: &mut Trace, inp: &ActIn) {
    if inp.schedule_present && !inp.schedule_has_next {
        ev(t, "proc-target:activator:2".into());
    } else {
        ev(t, "proc-target:activator:1".into());
    }
}

/// The target-side package-target block shared by branch P of both
/// Activate functions.
fn package_target_block(t: &mut Trace, inp: &ActIn) {
    if inp.package_target_is_player && inp.target_package_present && inp.target_package_type == 0 {
        if inp.schedule_present && !inp.schedule_has_next {
            ev(t, "proc-target:activator:2".into());
        } else {
            ev(t, "proc-target:target:1".into());
        }
    }
}

/// Creature branch P (activator is the player). The menu topic is never
/// assigned in the creature version: it stays 0.
fn creature_branch_p(t: &mut Trace, inp: &ActIn) {
    if !inp.target_idle_blocked {
        ev(t, "move:stop-target".into());
    }
    ev(t, "clear:activator".into());
    ev(t, "clear:target".into());
    package_target_block(t, inp);
    ev(t, "ui:flag4".into());
    ev(t, "cast-art:remove-target".into());
    ev(t, "anim:target".into());
    ev(t, "anim:activator".into());
    if inp.idle_state != 9 {
        ev(t, "menu-hide".into());
        ev(t, "menu:4:target:0:1".into());
    } else {
        ev(t, "vcall:target:player".into());
    }
}

/// Creature branch Q (non-player activator, magic check passes, target
/// is the player). Returns false when the aim check fails; the caller
/// must NOT delete the dialogue item on that path.
fn creature_branch_q(t: &mut Trace, inp: &ActIn) -> bool {
    if !inp.activator_aiming {
        return false;
    }
    ev(t, "ui:flag4".into());
    ev(t, "clear:activator".into());
    ev(t, "clear:target".into());
    if inp.activator_dialogue_topic {
        ev(t, "menu-topic:activator-package".into());
    }
    schedule_rule(t, inp);
    ev(t, "cast-art:remove-target".into());
    ev(t, "anim:target".into());
    ev(t, "anim:activator".into());
    ev(t, "menu-hide".into());
    ev(t, "menu:4:activator:topic:1".into());
    true
}

/// Creature branch R (all other cases inside the gate).
fn creature_branch_r(t: &mut Trace, inp: &ActIn) {
    if !inp.target_is_activator
        && inp.target_package_present
        && inp.target_package_type != 1
        && inp.target_package_type != 2
    {
        ev(t, "proc-target:target:1".into());
    }
    if !inp.target_is_activator && inp.sit_state == 0 {
        ev(t, "face:activator".into());
    }
    if !inp.activator_package_query {
        schedule_rule(t, inp);
        ev(t, "vcall:activator:target".into());
        if inp.activator_vcall_ok {
            ev(t, "proc-target:activator:2".into());
            ev(t, "proc-target:target:2".into());
        }
    } else {
        ev(t, "proc-target:activator:1".into());
    }
}

fn sit_gate(inp: &ActIn) -> bool {
    !inp.activator_is_player
        || inp.sit_state == 0
        || inp.sit_state == 9
        || inp.sit_state == 4
        || matches!(inp.furniture_marker, Some(m) if m > 19)
}

pub fn activate_creature(inp: &ActIn) -> (bool, Trace) {
    let mut t = Vec::new();
    if !inp.target_cast || !inp.activator_cast || inp.dying {
        return (false, t);
    }
    if !inp.process {
        return (false, t);
    }
    if inp.talk_target && !inp.has_health {
        return (false, t);
    }
    if inp.fade_state {
        return (false, t);
    }
    if !inp.activator_is_player && inp.package15 {
        ev(&mut t, "package:move:0:0:0".into());
        ev(&mut t, "package:on-end".into());
        if inp.package_vcall {
            ev(&mut t, "package:vcall".into());
        }
        ev(&mut t, "mark:2147483648".into());
    }
    if inp.in_combat && inp.activator_is_player && inp.teammate {
        ev(&mut t, "ui:combat-end".into());
        ev(&mut t, "menu:4:target:1".into());
        return (true, t);
    }
    // canon if/else-if chain: entering the knock or paralysed branch
    // skips every later branch, including the dialogue branch.
    if inp.knock == 3 || inp.knock == 6 {
        if inp.creature_type != 6 {
            ev(&mut t, "msg:knocked".into());
            return (false, t);
        }
        return (true, t);
    }
    if inp.paralysed {
        if inp.paralysed_check {
            ev(&mut t, "msg:paralysed".into());
            return (false, t);
        }
        return (true, t);
    }
    if inp.has_health {
        if inp.activator_is_player {
            ev(&mut t, "menu:1:target:1".into());
        } else if inp.object_to_get && !inp.object_cast_ok {
            ev(&mut t, "remove-item".into());
        }
        return (true, t);
    }
    if !inp.activator_is_player && inp.should_attack {
        ev(&mut t, "attack:should".into());
        return (true, t);
    }
    if inp.activator_is_player && inp.knocked_flag && inp.knocked_fun {
        return (false, t);
    }
    if inp.essential
        && !inp.in_combat
        && inp.activator_is_player
        && ((inp.knocked_flag && !inp.knocked_fun) || (inp.player_c200 && !inp.teammate))
        && !inp.fun3
    {
        if !inp.knocked_flag && inp.caught_pickpocket {
            ev(&mut t, "msg:pickpocket".into());
            return (false, t);
        }
        ev(&mut t, "menu:1:target:2".into());
        return (true, t);
    }
    if inp.fun3 || !inp.activator_is_player {
        if inp.activator_is_player {
            ev(&mut t, "topic:get".into());
        }
        if inp.dialogue_item && inp.say_once && inp.say_once_extra_ok {
            ev(&mut t, "topic:remove".into());
            ev(&mut t, "item:delete".into());
            return (true, t);
        }
        if !inp.dialogue_item {
            return (false, t);
        }
        if inp.in_combat && inp.activator_is_player && inp.teammate {
            ev(&mut t, "menu:4:target:1".into());
            ev(&mut t, "item:delete".into());
            return (true, t);
        }
        if (!inp.in_combat || inp.knocked_flag) && sit_gate(inp) {
            if inp.activator_is_player {
                creature_branch_p(&mut t, inp);
            } else if inp.magic_number_ok && inp.target_is_player {
                if !creature_branch_q(&mut t, inp) {
                    // The aim check returns false WITHOUT deleting the
                    // dialogue item (an omission in the original,
                    // recorded as-is).
                    return (false, t);
                }
            } else {
                creature_branch_r(&mut t, inp);
            }
            ev(&mut t, "item:delete".into());
        } else {
            ev(&mut t, "item:delete".into());
        }
    }
    (true, t)
}

/// NPC branch P (activator is the player). Differences from the
/// creature version: the stop-movement call needs BOTH idle queries
/// clear, the menu topic comes from the ACTIVATOR's package cast, a
/// dialogue-reference assignment happens (and is never read again), and
/// neither actor gets the anim call after casting-art removal.
fn npc_branch_p(t: &mut Trace, inp: &ActIn) {
    if !inp.target_idle_blocked && !inp.target_idle_blocked2 {
        ev(t, "move:stop-target".into());
    }
    ev(t, "clear:activator".into());
    ev(t, "clear:target".into());
    if inp.activator_dialogue_topic {
        ev(t, "menu-topic:activator-package".into());
    }
    ev(t, "dialogue-ref:target".into()); // dead store in the original
    package_target_block(t, inp);
    ev(t, "ui:flag4".into());
    ev(t, "cast-art:remove-target".into());
    if inp.sit_state != 9 {
        ev(t, "menu-hide".into());
        ev(t, "menu:4:target:topic:1".into());
    } else {
        ev(t, "combat-state:set".into());
        ev(t, "target:unk106".into());
    }
}

/// NPC branch Q (non-player activator, magic check passes). Returns
/// false when the player's aim check fails; no item deletion then.
fn npc_branch_q(t: &mut Trace, inp: &ActIn) -> bool {
    if !inp.activator_aiming {
        return false;
    }
    ev(t, "ui:flag4".into());
    ev(t, "clear:activator".into());
    ev(t, "clear:target".into());
    ev(t, "dialogue-ref:activator".into());
    if !inp.activator_in_combat && inp.activator_dialogue_topic {
        ev(t, "menu-topic:activator-package".into());
    }
    schedule_rule(t, inp);
    ev(t, "cast-art:remove-target".into());
    if inp.target_is_player {
        ev(t, "anim:target".into());
    } else {
        ev(t, "post-anim:1024:target".into());
    }
    // The activator is not the player in this branch.
    ev(t, "post-anim:1024:activator".into());
    ev(t, "menu-hide".into());
    ev(t, "menu:4:activator:topic:1".into());
    true
}

/// NPC branch R (the dialogue-entry condition is FALSE). Returns
/// true when the object-to-get removal path ends the call early.
/// There is no dialogue-item deletion on this path.
fn npc_branch_r(t: &mut Trace, inp: &ActIn) -> bool {
    if inp.object_to_get && !inp.object_cast_ok {
        ev(t, "remove-item:1".into());
        ev(t, "take:activator".into());
        return true;
    }
    // Package type 2 short-circuits: only the process-target call
    // runs; the rest of the branch is the type != 2 else side.
    let type2 = inp.activator_package_present && inp.activator_package_type == 2;
    if type2 {
        ev(t, "proc-target:activator:2".into());
        return false;
    }
    if inp.activator_package_present && inp.activator_package_type != 1 {
        ev(t, "proc-target:activator:1".into());
    }
    // The target block, the face call and the v-call all sit inside
    // the target-is-not-the-player block.
    if !inp.target_is_player {
        if !inp.target_is_activator
            && inp.target_package_present
            && inp.target_package_type != 1
            && inp.target_package_type != 2
        {
            ev(t, "proc-target:target:1".into());
        }
        if !inp.target_is_activator && inp.sit_state == 0 {
            // With the package query set, the face call additionally needs
            // both package sub-queries clear; without it, it is unconditional.
            if !inp.activator_package_query
                || (!inp.package_face_block_a && !inp.package_face_block_b)
            {
                ev(t, "face:activator".into());
            }
        }
        if !inp.activator_package_query && inp.activator_is_character && inp.target_is_character {
            ev(t, "proc-target:activator:1".into());
            ev(t, "vcall:activator:target".into());
            if inp.activator_vcall_ok {
                ev(t, "proc-target:activator:2".into());
                ev(t, "proc-target:target:2".into());
            }
        }
    }
    false
}

pub fn activate_npc(inp: &ActIn) -> (bool, Trace) {
    let mut t = Vec::new();
    if !inp.target_cast || inp.dying {
        return (false, t);
    }
    if !inp.process {
        return (false, t);
    }
    if inp.talk_target && !inp.has_health {
        return (false, t);
    }
    if inp.fade_state {
        return (false, t);
    }
    if inp.target_is_player && inp.player_resting {
        if inp.npc_unk_c1 && inp.npc_fun6f6ff0 {
            ev(&mut t, format!("last-processed:{}", inp.clock - 1.0));
        }
        return (false, t);
    }
    if !inp.has_health || inp.knock == 6 {
        if inp.knock == 3 || inp.knock == 6 {
            ev(&mut t, "msg:knocked".into());
            return (false, t);
        }
        if inp.paralysed && inp.paralysed_check {
            ev(&mut t, "msg:paralysed".into());
            return (false, t);
        }
        // canon falls through when the paralysed check passes
    }
    if !inp.activator_is_player && inp.package15 {
        ev(&mut t, "package:move:1:1:0".into());
        if inp.package_vcall {
            ev(&mut t, "package:vcall".into());
        }
        ev(&mut t, "package:on-end".into());
        ev(&mut t, "mark:2147483648".into());
    }
    if !inp.activator_is_player && inp.process {
        ev(&mut t, "process:condition-met".into());
    }
    if inp.in_combat && inp.activator_is_player && inp.teammate {
        ev(&mut t, "ui:combat-end".into());
        ev(&mut t, "menu:4:target:1".into());
    } else if (!inp.in_combat || inp.knocked_flag) && sit_gate(inp) {
        if inp.knock == 4 {
            return (false, t);
        }
        if inp.has_health {
            // Healthy: there is NO dialogue construction at all. Only
            // the mode-1 menu for a player activator, or the item
            // removal when the object-to-get does not cast to this
            // form type (removal runs only when the cast FAILS).
            if inp.activator_is_player {
                ev(&mut t, "menu:1:target:1".into());
            } else if inp.object_to_get && !inp.object_cast_ok {
                ev(&mut t, "remove-item:0".into());
            }
            return (true, t);
        }
        // Dead target: two-direction attack checks first.
        if inp.knock != 5 && !inp.paralysed {
            if inp.should_attack {
                ev(&mut t, "attack:check:activator".into());
                if inp.attack_verdict {
                    ev(&mut t, "attack:should:activator".into());
                    return (true, t);
                }
            } else if !inp.npc_unk_c1 && inp.target_should_attack && inp.activator_not_blocked {
                ev(&mut t, "attack:check:target".into());
                if inp.attack_verdict2 {
                    ev(&mut t, "attack:should:target".into());
                    return (true, t);
                }
            }
        }
        if inp.activator_is_player && inp.knocked_flag && inp.knocked_fun {
            return (false, t);
        }
        // Dialogue construction is entered only for a player activator,
        // or when the target is the player and the activator's current
        // package passes one of its three checks.
        let dialogue_entry = inp.activator_is_player
            || (inp.target_is_player
                && (inp.activator_package_dialogue_ok
                    || inp.activator_package_type == 0
                    || inp.activator_package_type == 9));
        if dialogue_entry {
            // Pickpocket sub-path (player activator only).
            if inp.activator_is_player
                && (inp.knocked_flag || (inp.player_c200 && !inp.teammate))
                && !inp.pickpocket_blocked
            {
                if !inp.knocked_flag && inp.caught_pickpocket {
                    ev(&mut t, "msg:pickpocket".into());
                    return (false, t);
                }
                ev(&mut t, "menu:1:target:2".into());
                return (true, t);
            }
            // The topic is fetched only for a player activator or when
            // the activator's process currently detects the player; the
            // item fetch's first argument is the target for a player
            // activator and the activator itself otherwise.
            let fetch = inp.activator_is_player || inp.detected;
            if fetch {
                ev(&mut t, "topic:get".into());
                if inp.activator_is_player {
                    ev(&mut t, "item:fetch:target".into());
                } else {
                    ev(&mut t, "item:fetch:activator".into());
                }
            }
            if inp.dialogue_item && inp.say_once && inp.say_once_extra_ok {
                if inp.sit_state == 9 {
                    ev(&mut t, "combat-state:set".into());
                    ev(&mut t, "target:unk106".into());
                    // No item deletion on this path.
                    return (true, t);
                }
                if inp.target_is_player {
                    ev(&mut t, "topic:remove:activator".into());
                } else {
                    ev(&mut t, "topic:remove:target".into());
                }
                ev(&mut t, "item:delete".into());
                return (true, t);
            }
            if let Some(m) = inp.furniture_marker {
                if m > 19 {
                    ev(&mut t, "post-anim:512".into());
                }
            }
            if inp.sit_state == 0 {
                ev(&mut t, "face:activator".into());
            }
            if inp.activator_is_player {
                npc_branch_p(&mut t, inp);
            } else if inp.magic_number_ok {
                if !npc_branch_q(&mut t, inp) {
                    // Aim check failure: return false, no item deletion.
                    return (false, t);
                }
            }
            // Magic check failure inside the entry: neither branch P
            // nor branch Q runs; only the item deletion below remains.
            ev(&mut t, "item:delete".into());
        } else {
            // Branch R lives on the else side of the dialogue-entry
            // condition (entry false), not inside the entry. This path
            // has no item deletion.
            if npc_branch_r(&mut t, inp) {
                return (true, t);
            }
        }
    }
    (true, t)
}
