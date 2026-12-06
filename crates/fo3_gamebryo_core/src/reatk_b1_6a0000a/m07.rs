//! Module m07: animation save, forward update, script-effect destroy,
//! value apply, small tick, process trigger, saved-form resolution and
//! field load.

use super::{ev, Events};

// 0x006ba030: save animation state. The base save runs first. At
// reader version >= 0x2a the state (the animation's state when an
// animation exists, else 0) is written as 2 bytes; below that version
// the state becomes 1 without a write. A non-zero state then applies
// through the animation.
pub fn save_anim(version: u8, has_anim: bool, anim_state: u16, events: &mut Events) {
    ev(events, "base");
    let mut state: u32 = 0;
    if version >= 0x2a {
        if has_anim {
            state = anim_state as u32;
        }
        ev(events, &format!("write_state:{state}:2"));
    }
    if version < 0x2a {
        state = 1;
    }
    if (state as u16) != 0 && has_anim {
        ev(events, "apply");
    }
}

// 0x006ba140: forward the update to the base, then update the child
// when one exists.
pub fn forward_update(argument: i64, has_child: bool, events: &mut Events) {
    ev(events, &format!("base:{argument}"));
    if has_child {
        ev(events, "child_update");
    }
}

// 0x006ba260: script-effect destruction. The cleanup guard sets the
// table tag on entry; deleting the script runs its destructor and its
// heap free; the guard's own cleanup runs last.
pub fn destroy_script_effect(has_script: bool, table_tag: u32, events: &mut Events) {
    ev(events, &format!("tag:{table_tag}"));
    if has_script {
        ev(events, "script_dtor");
        ev(events, "script_free");
    }
    ev(events, "base_cleanup");
}

// 0x006ba5e0: apply a value to an actor. Nothing happens without an
// actor or when the id is 0x49. Kind 4 uses the direct slot; other
// kinds use the first slot when the config flag's bit 1 is set and
// the second slot otherwise.
pub fn apply_value(
    has_actor: bool,
    id: i32,
    kind: i32,
    value: f32,
    config_first: bool,
    events: &mut Events,
) {
    if has_actor && id != 0x49 {
        if kind == 4 {
            ev(events, &format!("direct:{id}:{value}"));
        } else if config_first {
            ev(events, &format!("first:{id}:{value}:0"));
        } else {
            ev(events, &format!("second:{id}:{value}:0"));
        }
    }
}

// 0x006ba6a0: small effect tick. The base tick runs with the amount;
// when config flag bit 1 is clear and (progress > 0 or kind == 4), the
// amount is scaled by speed and applied to the resolved target.
pub fn small_tick(
    amount: f32,
    speed: f32,
    progress: f32,
    kind: i32,
    config_flags: u32,
    target: Option<i64>,
    events: &mut Events,
) {
    ev(events, &format!("tick:{amount}"));
    let bit = (config_flags >> 1) as u8;
    if (bit & 1) == 0 {
        if progress > 0.0 || kind == 4 {
            let scaled = amount * speed;
            if let Some(target) = target {
                ev(events, &format!("apply:{target}:{scaled}"));
            }
        }
    }
}

// 0x006ba7d0: process trigger. With both actor and resolved source
// value: an idle process queries first (applying zero when the query
// fails), runs the process and applies the penalty; otherwise the
// penalty applies and the actor flag is set. The actor is cleared
// afterwards. An active toggle is switched off at the very end.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ActorProc {
    pub process_state: Option<i32>,
    pub query_result: bool,
}

#[derive(Clone, Copy)]
pub struct TriggerState {
    pub actor: Option<ActorProc>,
    pub source_value: Option<i64>,
    pub active: bool,
    pub has_toggle: bool,
}

pub fn trigger_process(state: &mut TriggerState, events: &mut Events) {
    let value = state.source_value;
    if let (Some(actor), Some(value)) = (state.actor, value) {
        let idle = matches!(actor.process_state, Some(0));
        if idle {
            ev(events, "query:0");
            if !actor.query_result {
                ev(events, "apply_zero");
            }
            ev(events, "process_run");
            ev(events, &format!("penalty:{value}:1"));
        } else {
            ev(events, &format!("penalty:{value}:1"));
            ev(events, "set_flag:1");
        }
        state.actor = None;
    }
    if state.active && state.has_toggle {
        ev(events, "toggle_off");
        state.active = false;
    }
}

// 0x006ba9d0: resolve a saved form id. The base load runs first; a
// non-zero saved id is replaced by the looked-up actor (0 when the
// lookup fails), and a failed resolution fires the immediate event.
pub struct SavedForm {
    pub form_id: i64,
}

pub fn resolve_saved_form(
    state: &mut SavedForm,
    argument: i64,
    lookup: &mut dyn FnMut(u32) -> Option<i64>,
    events: &mut Events,
) {
    ev(events, &format!("base:{argument}"));
    let saved = state.form_id;
    if saved != 0 {
        state.form_id = lookup(saved as u32).unwrap_or(0);
        if state.form_id == 0 {
            ev(events, "immediate:true");
        }
    }
}

// 0x006bb780: load fields: base load, read 4 bytes into a local that
// becomes field 0x58, and at version >= 0x40 read fields 0x50 and 0x54.
#[derive(Debug, PartialEq)]
pub struct LoadedFields2 {
    pub field_58: u32,
    pub field_50: u32,
    pub field_54: u32,
}

pub fn load_fields2(
    version: u8,
    read: &mut dyn FnMut() -> u32,
    events: &mut Events,
) -> LoadedFields2 {
    ev(events, "base");
    ev(events, "read:4");
    let local = read();
    let mut out = LoadedFields2 { field_58: local, field_50: 0, field_54: 0 };
    if version >= 0x40 {
        ev(events, "read:4");
        out.field_50 = read();
        ev(events, "read:4");
        out.field_54 = read();
    }
    out
}
