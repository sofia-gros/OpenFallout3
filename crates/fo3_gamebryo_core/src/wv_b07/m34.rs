//! m34: derived field, global body-part init, item routing.
use crate::common::*;

// ---- 00554d90: derived field 198 ----

/// Start from field 198. When field 1CC is set and this is not the
/// player's form, the link object's mapping of the index-callee result
/// replaces it.
pub fn derived_198(field198: u32, field1cc: u32, is_player_form: bool, mapped: u32) -> u32 {
    let mut result = field198;
    if field1cc != 0 && !is_player_form {
        result = mapped;
    }
    result
}

// ---- 00543270: global body-part data init ----

/// Resolve global A from form 0x1D: when the cast fails, create the
/// object, set its ref id (0x1D, true), set its editor id, register it
/// with the data handler, and clear its altered flag. Global B does
/// the same for 0x1C — and is then nulled again at the end (canon
/// quirk).
pub fn init_body_part_globals(found_a: bool, found_b: bool, trace: &mut Trace) {
    if !found_a {
        ev(trace, "create-global-a".into());
        ev(trace, "set-ref-id:0x1d:true".into());
        ev(trace, "set-editor-id:a".into());
        ev(trace, "register:a".into());
        ev(trace, "set-altered:false".into());
    }
    if !found_b {
        ev(trace, "create-global-b".into());
        ev(trace, "set-ref-id:0x1c:true".into());
        ev(trace, "set-editor-id:b".into());
        ev(trace, "register:b".into());
        ev(trace, "set-altered:false".into());
        ev(trace, "null-global-b".into());
    }
}

// ---- 0054dcf0: item routing ----

/// When the sub-test passes, the item exists and its check fails: add
/// it to the sub and process it through its owner. Otherwise reject
/// with flag 0.
pub fn route_item(sub_test: bool, item: Option<bool>, trace: &mut Trace) {
    let accepted = sub_test && matches!(item, Some(false));
    if accepted {
        ev(trace, "sub-add".into());
        ev(trace, "owner-process".into());
    } else {
        ev(trace, "reject:0".into());
    }
}
