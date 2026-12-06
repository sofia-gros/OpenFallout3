//! 0x004f5750: equip a weapon on an actor.
//! Trace notes: no root -> immediate return. The process reset runs only
//! when the game is not paused and the process is ready; the canon
//! dereferences the actor there without a null check, so a non-actor
//! self in that branch is undefined behaviour in the canon (out of
//! scope) and this draft skips the reset when there is no actor.
//! The player branch equips slot 1, plays the weapon sound, then
//! re-reads slot 0 as the equipped item for the tail. The state branch
//! short-circuits: the busy check is only reached when the state check
//! fails. In the tail, the mode-5 model attach notifies with a flag that
//! the weapon bit 0x20 can force on.

pub struct EquipState {
    pub has_root: bool,
    pub is_actor: bool,
    pub paused: bool,
    pub process_ready: bool,
    pub is_player: bool,
    pub equipped: bool,
    pub slot1: bool,
    pub slot0: bool,
    pub state_present: bool,
    pub state_active: bool,
    pub state_check: bool,
    pub busy: bool,
    pub weapon_flags: u32,
    pub actor_check: bool,
    pub extra: Option<bool>,
    pub events: Vec<&'static str>,
}

pub fn equip_weapon(s: &mut EquipState) {
    if !s.has_root {
        return;
    }
    let actor = s.is_actor;
    if !s.paused && actor && s.process_ready {
        s.events.push("reset_process");
    }
    let mut equipped: bool;
    if s.is_player {
        equipped = s.slot1;
    } else {
        equipped = s.equipped;
    }
    if s.is_player {
        if equipped {
            s.events.push("equip");
        }
        equipped = s.slot0;
        s.events.push("sound");
    } else if s.state_present && s.state_active {
        if !s.state_check && !s.busy {
            s.events.push("state_activate");
        }
    }
    if equipped {
        s.events.push("equip");
    } else {
        s.events.push("attach_model");
        if !s.paused {
            let mut flag = s.actor_check;
            if !flag && (s.weapon_flags & 0x20) != 0 {
                flag = true;
            }
            s.events.push(if flag { "notify_true" } else { "notify_false" });
        }
    }
    if actor {
        if !equipped {
            s.events.push("actor_tail1");
        }
        s.events.push("actor_tail2");
        s.events.push("actor_tail3");
        s.events.push("actor_tail4");
        if let Some(value) = s.extra {
            if value {
                s.events.push("refresh");
            }
        }
    }
}
