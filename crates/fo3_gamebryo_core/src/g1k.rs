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
        && ((inp.knocked_flag && !inp.knocked_fun) || (!inp.teammate))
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
        if inp.dialogue_item && inp.say_once {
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
            ev(&mut t, "dialogue:menu-chain".into());
            ev(&mut t, "item:delete".into());
        } else {
            ev(&mut t, "item:delete".into());
        }
    }
    (true, t)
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
        if !inp.has_health {
            if inp.knock != 5 && !inp.paralysed {
                if !inp.activator_is_player && inp.should_attack {
                    ev(&mut t, "attack:should".into());
                    return (true, t);
                }
            }
            if inp.activator_is_player && inp.knocked_flag && inp.knocked_fun {
                return (false, t);
            }
            if inp.activator_is_player || inp.target_is_player {
                if inp.activator_is_player
                    && (inp.knocked_flag || !inp.teammate)
                    && !inp.fun3
                {
                    if !inp.knocked_flag && inp.caught_pickpocket {
                        ev(&mut t, "msg:pickpocket".into());
                        return (false, t);
                    }
                    ev(&mut t, "menu:1:target:2".into());
                    return (true, t);
                }
            }
        }
        // dialogue construction (healthy or dead-but-passed)
        if inp.activator_is_player || inp.detected {
            ev(&mut t, "topic:get".into());
        }
        if inp.dialogue_item && inp.say_once {
            if inp.sit_state == 9 {
                ev(&mut t, "combat-state:set".into());
                return (true, t);
            }
            if inp.target_is_player {
                ev(&mut t, "topic:remove:activator".into());
            } else {
                ev(&mut t, "topic:remove:target".into());
            }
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
        ev(&mut t, "dialogue:menu-chain".into());
    }
    (true, t)
}
