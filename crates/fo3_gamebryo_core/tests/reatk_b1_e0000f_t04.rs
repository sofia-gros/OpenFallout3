//! 0x004f5750 trace-only expectations.
use fo3_gamebryo_core::reatk_b1_e0000f::m04::*;

fn st() -> EquipState {
    EquipState { has_root: true, is_actor: true, paused: false, process_ready: false, is_player: false,
        equipped: true, slot1: true, slot0: false, state_present: false, state_active: false,
        state_check: true, busy: false, weapon_flags: 0, actor_check: false,
        extra: None, events: Vec::new() }
}

#[test]
fn no_root_returns_immediately() {
    let mut s = st(); s.has_root = false;
    equip_weapon(&mut s);
    assert!(s.events.is_empty());
}

#[test]
fn ready_process_resets_then_equips() {
    let mut s = st(); s.process_ready = true; s.extra = Some(true);
    equip_weapon(&mut s);
    assert_eq!(s.events, vec!["reset_process", "equip", "actor_tail2", "actor_tail3", "actor_tail4", "refresh"]);
}

#[test]
fn paused_skips_reset_and_notify() {
    let mut s = st(); s.paused = true; s.equipped = false;
    equip_weapon(&mut s);
    assert_eq!(s.events, vec!["attach_model", "actor_tail1", "actor_tail2", "actor_tail3", "actor_tail4"]);
}

#[test]
fn unequipped_model_notify_flag_from_weapon_bit() {
    let mut s = st(); s.equipped = false; s.weapon_flags = 0x20; s.actor_check = false;
    equip_weapon(&mut s);
    assert_eq!(s.events, vec!["attach_model", "notify_true", "actor_tail1", "actor_tail2", "actor_tail3", "actor_tail4"]);
}

#[test]
fn unequipped_model_notify_false() {
    let mut s = st(); s.equipped = false;
    equip_weapon(&mut s);
    assert!(s.events.contains(&"notify_false"));
}

#[test]
fn player_path_equips_slot1_plays_sound_then_slot0() {
    let mut s = st(); s.is_player = true; s.slot1 = true; s.slot0 = false;
    equip_weapon(&mut s);
    assert_eq!(s.events, vec!["equip", "sound", "attach_model", "notify_false", "actor_tail1", "actor_tail2", "actor_tail3", "actor_tail4"]);
}

#[test]
fn nonplayer_active_state_activates_when_check_fails_and_not_busy() {
    let mut s = st(); s.state_present = true; s.state_active = true; s.state_check = false; s.busy = false;
    equip_weapon(&mut s);
    assert!(s.events.contains(&"state_activate"));
    assert!(!s.events.contains(&"sound"));
}

#[test]
fn nonplayer_state_check_pass_short_circuits_busy() {
    // trace: !check(...) && !IsBusy(1): check true -> no activate, busy never consulted (modeled as event absence)
    let mut s = st(); s.state_present = true; s.state_active = true; s.state_check = true; s.busy = false;
    equip_weapon(&mut s);
    assert!(!s.events.contains(&"state_activate"));
}

#[test]
fn extra_absent_or_false_no_refresh() {
    let mut s = st(); s.extra = Some(false);
    equip_weapon(&mut s);
    assert!(!s.events.contains(&"refresh"));
    let mut s2 = st(); s2.extra = None;
    equip_weapon(&mut s2);
    assert!(!s2.events.contains(&"refresh"));
}
