//! Module m08: value adjustment, owner update, target apply, effect
//! refresh, sound range, music start and the audio globals family.

use super::{ev, Events};

// 0x006bc860: adjust a value against the parent's member query. Flag
// bit 7 returns the value unchanged. When the object type (queried
// through the seam, once per range test as in the original) lies in
// [5,11], [12,31] or [32,45] and the value is not positive, the query
// result is added; a negative sum refunds the difference. A missing
// parent dereferences null in the original (undefined behaviour, out
// of scope); here the value is returned unchanged.
fn in_range(t: u32, lo: u32, hi: u32) -> bool {
    t >= lo && t <= hi
}

pub fn adjust_value(
    value: f32,
    flags: u32,
    object_type: &mut dyn FnMut() -> u32,
    parent_query: Option<f32>,
) -> f32 {
    let mut result = value;
    if ((flags >> 7) as u8) & 1 == 1 {
        return value;
    }
    if (in_range(object_type(), 5, 11)
        || in_range(object_type(), 12, 31)
        || in_range(object_type(), 32, 45))
        && value <= 0.0
    {
        if let Some(query) = parent_query {
            let sum = value + query;
            if sum < 0.0 {
                result = value - sum;
            }
        }
    }
    result
}

// 0x006bcc80: owner update. The main gate (definition first flag, or
// zero context count with the owner disabled and mode outside 4/1)
// adjusts and applies the amount; kind 7 with a negative amount and a
// low value-16 stat pulls in the other target. Kind 54 with the
// definition second flag updates the actor process and refreshes the
// player. The finish call always runs.
#[derive(Clone)]
pub struct ActorUp {
    pub process: bool,
    pub values16: f32,
    pub is_player: bool,
}

#[derive(Clone)]
pub struct OwnerUpdate {
    pub amount: f32,
    pub mode: i32,
    pub kind: i32,
    pub enabled: bool,
    pub def_first: bool,
    pub def_second: bool,
    pub context_count: u32,
    pub actor: Option<ActorUp>,
    pub target: Option<i64>,
}

pub fn owner_update(state: &mut OwnerUpdate, events: &mut Events) {
    let gate = state.def_first
        || (state.context_count == 0 && !state.enabled && state.mode != 4 && state.mode != 1);
    if gate {
        ev(events, &format!("adjust:{}", state.amount));
        ev(events, &format!("apply:{}:-1", state.amount));
        if state.kind == 7 && state.amount < 0.0 {
            if let Some(actor) = &state.actor {
                if actor.values16 <= 1.0 {
                    if let Some(other) = state.target {
                        ev(events, &format!("apply_other:{other}:0"));
                    }
                }
            }
        }
    }
    if state.kind == 54 && state.def_second {
        if let Some(actor) = &state.actor {
            if actor.process {
                ev(events, &format!("process_update:{}", state.amount));
            }
            if actor.is_player {
                ev(events, "player_refresh");
            }
        }
    }
    ev(events, "finish");
}

// 0x006bd020: apply to a target. Kind -1 selects the default kind. A
// ready target with mode 4, flag 7 clear and data enabled takes slot
// 232 and returns. Data enabled takes slot 230 with the other target
// (zeroed when the marker check fails). Otherwise a combat call may
// fire for negative kind-16 amounts against a ready other target,
// slot 234 runs, and a negative kind-16 amount raises the global
// event with the negated amount.
#[derive(Clone, Copy)]
pub struct TargetState {
    pub ready: bool,
    pub combat: bool,
    pub combat_blocked: bool,
}

#[derive(Clone, Copy)]
pub struct ApplyCtx {
    pub mode: i32,
    pub flag7: bool,
    pub data_enabled: bool,
    pub marker: i32,
    pub marker_check: bool,
    /// The resolved other actor: (id, ready), both seam values.
    pub other: Option<(i64, bool)>,
    pub target_id: i64,
    pub default_kind: i32,
    pub player: i64,
    pub manager: i64,
}

pub fn apply_to_target(
    target: Option<&TargetState>,
    amount: f32,
    kind_arg: i32,
    ctx: &ApplyCtx,
    events: &mut Events,
) {
    if let Some(target) = target {
        let kind = if kind_arg == -1 { ctx.default_kind } else { kind_arg };
        let active = ctx.mode == 4 && !ctx.flag7;
        if target.ready && active && ctx.data_enabled {
            ev(events, &format!("slot232:{kind}:{amount}"));
            return;
        }
        // The other actor is cleared when the marker is absent or its
        // check fails.
        let other = if ctx.marker == 0 || !ctx.marker_check { None } else { ctx.other };
        let other_id = other.map(|o| o.0).unwrap_or(0);
        if ctx.data_enabled {
            ev(events, &format!("slot230:{kind}:{amount}:{other_id}"));
            return;
        }
        if let Some((other_id_value, other_ready)) = other {
            if amount < 0.0
                && kind == 16
                && other_ready
                && ctx.target_id != other_id_value
                && target.combat
                && !target.combat_blocked
            {
                ev(events, &format!("combat:{}:{}", ctx.player, -amount));
            }
        }
        ev(events, &format!("slot234:{kind}:{amount}:{other_id}"));
        if amount < 0.0 && kind == 16 {
            ev(events, &format!("event:{}:{}", 0x116c, -amount));
        }
    }
}

// 0x006bd1e0: effect refresh. The base runs first; only reader
// versions 0x5f..0x62 continue. With a resolved actor that validates
// and both enabled flags set, the direct slot receives the negated
// amount and the modify slot the amount with the resolved source; the
// id is queried separately for each call.
pub fn refresh_effect(
    version: u8,
    has_first: bool,
    actor_valid: bool,
    owner_enabled: bool,
    data_enabled: bool,
    amount: f32,
    source: Option<i64>,
    events: &mut Events,
) {
    ev(events, "base");
    if version >= 0x5f && version < 0x62 && has_first {
        if actor_valid && owner_enabled && data_enabled {
            ev(events, "id");
            ev(events, &format!("direct:{}", -amount));
            ev(events, "id");
            ev(events, &format!("modify:{}:{}", amount, source.unwrap_or(0)));
        }
    }
}

// 0x006bd800: sound range test: both sound and listener must exist;
// the per-axis distance must not exceed attenuation * 100.
pub fn sound_in_range(
    attenuation: Option<u8>,
    listener_pos: Option<[f32; 3]>,
    pos: [f32; 3],
) -> bool {
    if let (Some(att), Some(listener)) = (attenuation, listener_pos) {
        let max_dist = (att as f64 * 100.0) as f32;
        if (pos[0] - listener[0]).abs() > max_dist
            || (pos[1] - listener[1]).abs() > max_dist
            || (pos[2] - listener[2]).abs() > max_dist
        {
            return false;
        }
        return true;
    }
    false
}

// 0x006bdcd0: start music. The same track while playing fails; a
// missing default form fails; the active flag is set before a null
// track recurses into the default. The current track is stored before
// the stream starts; an empty path uses mode 3 without a path.
#[derive(Clone)]
pub struct Track {
    pub id: i64,
    pub path_len: u16,
    pub path: String,
    pub resolved: String,
}

pub struct MusicState {
    pub current: Option<i64>,
    pub playing: bool,
    pub active: u8,
}

pub fn start_music(
    state: &mut MusicState,
    track: Option<&Track>,
    default_form: &dyn Fn() -> Option<Track>,
    events: &mut Events,
) -> bool {
    if let Some(track) = track {
        if state.current == Some(track.id) && state.playing {
            return false;
        }
    }
    let default = default_form();
    if default.is_none() {
        return false;
    }
    state.active = 1;
    match track {
        None => start_music(state, Some(&default.unwrap()), default_form, events),
        Some(track) => {
            let len = if track.path_len == 0xffff {
                track.path.len()
            } else {
                track.path_len as usize
            };
            state.current = Some(track.id);
            if len == 0 {
                ev(events, "stream:3:none:0");
                true
            } else {
                ev(events, &format!("stream:0:{}:0", track.resolved));
                true
            }
        }
    }
}

// 0x006be890: name lookup for a type. A null destination fails; a type
// other than 5 clears the destination and fails; type 5 looks up index
// 10, stores the result globally and copies its name when found, and
// succeeds either way.
pub fn name_for_type(dest: &mut Option<String>, kind: u16, events: &mut Events) -> bool {
    let dest = match dest {
        Some(d) => d,
        None => return false,
    };
    if kind != 5 {
        dest.clear();
        return false;
    }
    ev(events, "lookup:10");
    ev(events, "set_global");
    ev(events, "copy_name");
    *dest = "resolved-name".to_string();
    true
}

