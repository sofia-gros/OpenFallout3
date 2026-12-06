//! Indexed getters and predicate gates.

// VA 0x006f7640: -100 when there is no context or no result, else the result value.
pub fn indexed_value(has_context: bool, result_value: Option<i32>) -> i32 {
    if !has_context {
        return -100;
    }
    match result_value {
        None => -100,
        Some(v) => v,
    }
}

// VA 0x006f8020: actor value through the actor seam, or 0.0 without an actor.
pub fn actor_value_or_zero(actor_value: Option<f32>) -> f32 {
    actor_value.unwrap_or(0.0)
}

// VA 0x006f7ff0: context table value, or 0.0 without a context.
pub fn context_value(context_value: Option<f32>) -> f32 {
    context_value.unwrap_or(0.0)
}

// VA 0x006fa5d0: true exactly when state is non-zero and not 4 and not 9, and the other
// info exists with level <= 20. Short-circuit order matches the original conjunction.
pub fn state_gate(state: i32, info_level: Option<i32>) -> bool {
    state != 0 && state != 4 && state != 9 && matches!(info_level, Some(level) if level <= 20)
}

// VA 0x006f7060: restricted / type check. State seam supplies the type byte; the player
// identity, inner action, kind query and faction query are seams, evaluated in the
// original order (type 0x16 first, then the restricted early-out, then 10, then 0x13).
pub struct RestrictedSeams {
    pub is_self_player: bool,
    pub inner_kind: i32,
    pub faction_result: Option<bool>,
}

pub fn restricted_check(
    state_type: Option<u8>,
    restricted: bool,
    seams: &RestrictedSeams,
    log: &mut Vec<String>,
) -> bool {
    let Some(kind) = state_type else { return false };
    if kind == 0x16 {
        if seams.is_self_player {
            log.push("inner_action".to_string());
            return false;
        }
        return true;
    }
    if restricted {
        return false;
    }
    if kind == 10 {
        return true;
    }
    if kind == 0x13 && seams.inner_kind == 1 {
        return true;
    }
    seams.faction_result.unwrap_or(false)
}
