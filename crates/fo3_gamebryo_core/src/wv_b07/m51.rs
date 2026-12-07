//! m51: reference update loop, animation update, holder update.
use crate::common::*;

// ---- 00559900: per-reference update ----

/// Controller and node come from the reference (a special global
/// reference uses the global node). The player runs two passes; on
/// the second, the controller and node are re-fetched in player mode.
/// Each pass runs the animation update, the controller call with 0,
/// and the node update with a zeroed context.
pub fn update_reference(is_special: bool, is_player: bool, has_node: bool, trace: &mut Trace) {
    let count = if is_player { 2 } else { 1 };
    let _ = is_special;
    for pass in 0..count {
        if is_player && pass == 1 {
            ev(trace, "refetch-player-controller-node".into());
        }
        ev(trace, format!("anim-update:{}", pass));
        ev(trace, "controller-call:0".into());
        if has_node {
            ev(trace, "node-update".into());
        }
    }
}

// ---- 00559740: animation update ----

pub struct AnimUpdate {
    pub has_controller: bool,
    pub force: bool,
    pub any_slot_set: bool,
    pub has_animator: bool,
    pub has_node: bool,
    pub attach_result: bool,
    pub is_player_form: bool,
    pub package_entry_found: bool,
    pub flags_bit21: bool,
    pub globals_ready: bool,
    pub controller_is_player_default: bool,
}

/// With a controller and no force, any set slot among the twenty
/// returns the whole function early. The controller setup call runs
/// (field 110, flag bit 0). A cast base with an animator gets the
/// v464(1) call. Without a node (or forced): compute doIt from the
/// attach callee OR force; the player-form package scan frees the
/// first found entry and skips ahead; otherwise a set bit 21 in the
/// base flags clears doIt and the attach call runs. Finally the two
/// tail calls run when either global is missing, and the visibility
/// update runs when the controller is not the player's default.
pub fn update_animation(input: &AnimUpdate, trace: &mut Trace) {
    if input.has_controller {
        if !input.force && input.any_slot_set {
            return;
        }
        ev(trace, "controller-setup".into());
    }
    if input.has_animator {
        ev(trace, "animator-call:1".into());
    }
    if !input.has_node || input.force {
        let mut do_it = input.attach_result || input.force;
        if input.is_player_form && input.package_entry_found {
            ev(trace, "free-package-entry".into());
            do_it = false;
            // canon jumps to the tail here
            tail(input, trace);
            return;
        }
        if do_it {
            if input.flags_bit21 {
                do_it = false;
            }
            ev(trace, format!("attach-call:{}", do_it));
        }
    }
    tail(input, trace);
}

fn tail(input: &AnimUpdate, trace: &mut Trace) {
    if !input.globals_ready {
        ev(trace, "global-init-call".into());
    }
    ev(trace, "update-call-b".into());
    if !input.controller_is_player_default {
        ev(trace, "visibility-update".into());
    }
}

// ---- 00557ad0: holder update ----

/// Context setup; the ref's slot gets s281(1); every list item goes
/// through the per-item call; the visibility update runs; the slot
/// gets s283(); the context call with 1; the ref's scene object
/// updates with a zeroed update block.
pub fn update_holder(has_ref: bool, has_slot: bool, items: usize, has_object: bool, trace: &mut Trace) {
    ev(trace, "context-setup".into());
    if has_ref && has_slot {
        ev(trace, "slot-call:281".into());
    }
    for i in 0..items {
        ev(trace, format!("item-call:{}", i));
    }
    ev(trace, "visibility-update".into());
    if has_ref && has_slot {
        ev(trace, "slot-call:283".into());
    }
    ev(trace, "context-call:1".into());
    if has_ref && has_object {
        ev(trace, "object-update".into());
    }
}
