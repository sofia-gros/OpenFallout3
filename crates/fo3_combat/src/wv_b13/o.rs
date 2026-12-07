//! Batch O drafts (medium bodies): the movement/state predicate family.
use crate::Log;

// 0x007ddad0: if byte70 != 0 return field34 & 0xff00; else return field3c.
pub fn masked_or_plain(byte70: u8, field34: i32, field3c: i32) -> i32 {
    if byte70 != 0 {
        field34 & 0xff00
    } else {
        field3c
    }
}

// 0x007ddaf0: take delta: valid = false; if has_delta: has_delta = false;
// out = stored delta; valid = true. Return valid.
pub fn take_delta(has_delta: &mut bool, stored: [f32; 3], out: &mut [f32; 3]) -> bool {
    let mut valid = false;
    if *has_delta {
        *has_delta = false;
        *out = stored;
        valid = true;
    }
    valid
}

// 0x007ddb20: flags &= ~mask at offset 0x34.
pub fn clear_flag_bits(flags: &mut u32, mask: u32) {
    *flags &= !mask;
}

// 0x007ddb30: byte71 = 1; field38 = x (in that order).
pub fn set_value_and_flag(field38: &mut i32, byte71: &mut u8, x: i32) {
    *byte71 = 1;
    *field38 = x;
}

// 0x007ddb40: byte71 = 0; field38 = 0.
pub fn clear_value_and_flag(field38: &mut i32, byte71: &mut u8) {
    *byte71 = 0;
    *field38 = 0;
}

// 0x007ddb50: if byte73: out = stored vector; return 1. Else return 0.
pub fn get_vector_if_set(byte73: u8, stored: [i32; 3], out: &mut [i32; 3]) -> u8 {
    if byte73 != 0 {
        *out = stored;
        return 1;
    }
    0
}

// 0x007ddb90: field2c = value ? value[3] : 0.
pub fn copy_fourth_word(field2c: &mut i32, value: Option<&[i32]>) {
    *field2c = value.map(|v| v[3]).unwrap_or(0);
}

// 0x007ddbb0: if !(byte6a & 2): return a pointer to field44; else return
// null. Modelled as Option.
pub fn field_pointer_if_clear(byte6a: u8) -> Option<()> {
    if (byte6a & 2) == 0 {
        Some(())
    } else {
        None
    }
}

// 0x007ddc70: predicate: if field10 == 0 return 0; if field18 == -1 or
// field1c == -1 or field28 != 0 return 1; return 0.
pub fn ready_predicate(field10: i32, field18: i32, field1c: i32, field28: i32) -> u8 {
    if field10 == 0 {
        return 0;
    }
    if field18 == -1 || field1c == -1 || field28 != 0 {
        return 1;
    }
    0
}

// 0x007dddb0: if the interface at 0x24 and the inner at 0x20 are present
// and inner.field10 != 0 and (inner.field18 == -1 or inner.field1c == -1
// or inner.field28 != 0): return interface.query15(). Else return true.
pub fn interface_query_or_true(
    has_interface: bool,
    inner: Option<(i32, i32, i32, i32)>,
    query_result: bool,
    log: &mut Log,
) -> bool {
    if has_interface {
        if let Some((f10, f18, f1c, f28)) = inner {
            if f10 != 0 && (f18 == -1 || f1c == -1 || f28 != 0) {
                log.rec("interface_query15()");
                return query_result;
            }
        }
    }
    true
}

// 0x007dddf0: if interface and state present and state.enabled and
// (state.first == -1 or state.second == -1 or state.last != 0): return
// interface.query(). Else return false.
pub fn state_query(
    has_interface: bool,
    state: Option<(bool, i32, i32, i32)>,
    query_result: bool,
    log: &mut Log,
) -> bool {
    if has_interface {
        if let Some((enabled, first, second, last)) = state {
            if enabled && (first == -1 || second == -1 || last != 0) {
                log.rec("interface_query()");
                return query_result;
            }
        }
    }
    false
}

// 0x007dde30: if inner present and inner.field10 != 0: if inner.field18
// == -1 or inner.field1c == -1 or inner.field28 != 0: return
// interface.query11(). Else (and in all other cases) return false.
// Note: unlike its sibling above, the fall-through is false and the
// interface presence is not checked before the call (canon dereferences
// field24 unconditionally inside the branch — seam requirement).
pub fn interface_query_or_false(
    inner: Option<(i32, i32, i32, i32)>,
    query_result: bool,
    log: &mut Log,
) -> bool {
    if let Some((f10, f18, f1c, f28)) = inner {
        if f10 != 0 && (f18 == -1 || f1c == -1 || f28 != 0) {
            log.rec("interface_query11()");
            return query_result;
        }
    }
    false
}

// 0x007ddea0: nested predicate: if byte71 == 0: if field6c == 4 return
// true; if byte74 != 0 return true; if the actor at 0x20 is present and
// its ready predicate (the 0x007ddc70 trace) passes and byte70 == 0,
// return true. Return false.
pub fn nested_ready(
    byte71: u8,
    field6c: i32,
    byte74: u8,
    actor_ready: Option<u8>,
    byte70: u8,
) -> bool {
    if byte71 == 0 {
        if field6c == 4 {
            return true;
        }
        if byte74 != 0 {
            return true;
        }
        if let Some(ready) = actor_ready {
            if ready != 0 && byte70 == 0 {
                return true;
            }
        }
    }
    false
}

// 0x007de110: apply flag halves: if flags & 0xff00: if the object is
// absent, create it (actor, this, null smart pointer, 0); field34 =
// (field34 & 0xf) | (flags & 0xff00). If flags & 0xf: field34 =
// (field34 & 0xff00) | (flags & 0xf).
pub fn apply_flag_halves(field34: &mut u32, has_object: &mut bool, flags: u32, log: &mut Log) {
    if flags & 0xff00 != 0 {
        if !*has_object {
            log.rec("new_movement_object(actor,this,null,0)");
            *has_object = true;
        }
        *field34 = (*field34 & 0xf) | (flags & 0xff00);
    }
    if flags & 0xf != 0 {
        *field34 = (*field34 & 0xff00) | (flags & 0xf);
    }
}

// 0x007de210: if field20 != 0 and the object at 0x24 is present, return
// object.query24(a, b); else return 0.
pub fn guarded_query(field20: i32, object_result: Option<i8>, log: &mut Log) -> i8 {
    if field20 != 0 {
        if let Some(r) = object_result {
            log.rec("object_query24(a,b)");
            return r;
        }
    }
    0
}

// 0x007de230: set position: position = value; active byte = 1; if the
// actor's query fails and the object is absent, create the object
// (actor, this, null smart pointer, 0).
pub fn set_position_active(
    position: &mut [f32; 3],
    value: [f32; 3],
    active: &mut u8,
    actor_query_ok: bool,
    has_object: &mut bool,
    log: &mut Log,
) {
    *position = value;
    *active = 1;
    if !actor_query_ok && !*has_object {
        log.rec("new_movement_object(actor,this,null,0)");
        *has_object = true;
    }
}

// 0x007de2e0: reset position fields: fields 04/08/0c = the shared default
// point's three words (as raw words); byte73 = 0.
pub fn reset_position_fields(default_words: [u32; 3]) -> ([u32; 3], u8) {
    (default_words, 0)
}

// 0x007de300: last record vector: s = state; if s present and s.count !=
// 0: if s.first == -1 or s.second == -1 or s.flag != 0: n = s.count
// (volatile read); r = s.data[n - 1]; if r present (the array slot is
// modelled present whenever count > 0): out = (r.field08, r.field0c,
// r.field10); return true. Return false.
pub fn last_record_vector(
    state: Option<(u32, i32, i32, u32, [u32; 3])>,
) -> Option<[u32; 3]> {
    let (count, first, second, flag, last) = state?;
    if count != 0 && (first == -1 || second == -1 || flag != 0) {
        return Some(last);
    }
    None
}

// 0x007de360: copy last entry value: t = track; if !t or entries empty
// return false; if t.field18 != -1 and t.field1c != -1 and !t.field28
// return false; last = entries last; if !last return false (unreachable
// when non-empty in the model); call out.copy_from(&last.value); return
// true.
pub fn copy_last_entry(
    track: Option<(i32, i32, i32, Vec<[i32; 3]>)>,
    log: &mut Log,
) -> Option<[i32; 3]> {
    let (f18, f1c, f28, entries) = track?;
    if entries.is_empty() {
        return None;
    }
    if f18 != -1 && f1c != -1 && f28 == 0 {
        return None;
    }
    let last = *entries.last().unwrap();
    log.rec("out_copy_from(last_value)");
    Some(last)
}

// 0x007de3b0: if inner present and inner.field10 != 0 and (inner.field18
// == -1 or inner.field1c == -1 or inner.field28 != 0) return 1; else 0.
pub fn inner_ready_byte(inner: Option<(i32, i32, i32, i32)>) -> u8 {
    if let Some((f10, f18, f1c, f28)) = inner {
        if f10 != 0 && (f18 == -1 || f1c == -1 || f28 != 0) {
            return 1;
        }
    }
    0
}

// 0x007de3e0: if inner present and its byte at 0x40 is set return 1; else
// 0.
pub fn inner_byte(inner: Option<u8>) -> u8 {
    match inner {
        Some(b) if b != 0 => 1,
        _ => 0,
    }
}

// 0x007df400: reset to state 6: state = 6; clear smart pointer a; clear
// smart pointer b; if owned present: destroy it (true), clear it; if
// pending: create a new resource into the res pointer; pending = false.
// Then call update.
pub struct ResetState {
    pub state: i32,
    pub has_a: bool,
    pub has_b: bool,
    pub has_owned: bool,
    pub pending: bool,
    pub has_res: bool,
}
pub fn reset_to_six(s: &mut ResetState, log: &mut Log) {
    s.state = 6;
    if s.has_a {
        log.rec("clear_a()");
        s.has_a = false;
    }
    if s.has_b {
        log.rec("clear_b()");
        s.has_b = false;
    }
    if s.has_owned {
        log.rec("owned_destroy(true)");
        s.has_owned = false;
    }
    if s.pending {
        log.rec("new_resource()");
        s.has_res = true;
        s.pending = false;
    }
    log.rec("update()");
}

// 0x007df5a0: start movement: call the mode setter (1); if the actor's
// current exists and its query passes, flag78 = true. ok = actor check
// and !actor slot214. If ok: package = actor.package; special = package
// present and package.type == 6 and !player query; if !special: state =
// 6; call actor slot (f); return true. If !ok: result = true. Else
// (ok but special): if object present and !object.valid: delete it,
// clear; if object absent, create it; if object.start(f, n): state = 4;
// return true; result = false. Then state = 6; return result.
pub struct StartState {
    pub state: i32,
    pub flag78: bool,
    pub has_object: bool,
}
pub fn start_movement(
    s: &mut StartState,
    current_ok: Option<bool>,
    actor_ok: bool,
    package_type: Option<u8>,
    player_query: bool,
    object_valid: bool,
    object_start_ok: bool,
    log: &mut Log,
) -> bool {
    log.rec("set_mode(1)");
    if current_ok == Some(true) {
        s.flag78 = true;
    }
    let result;
    if actor_ok {
        let special = package_type == Some(6) && !player_query;
        if !special {
            s.state = 6;
            log.rec("actor_apply(f)");
            return true;
        }
        if s.has_object && !object_valid {
            log.rec("delete(object)");
            s.has_object = false;
        }
        if !s.has_object {
            log.rec("new_movement_object(actor,this,null,0)");
            s.has_object = true;
        }
        if object_start_ok {
            log.rec("object_start(f,n)");
            s.state = 4;
            return true;
        }
        result = false;
    } else {
        result = true;
    }
    s.state = 6;
    result
}

// 0x007df740: refresh: if state != 6: if subject present and its query
// fails, state = 6; dirty = true. If active: dirty = true. active =
// false; flags6a |= 2. (dirty is set inside the state!=6 branch before
// the active check, in canon order.)
pub struct RefreshState {
    pub state: i32,
    pub active: bool,
    pub dirty: bool,
    pub flags6a: u8,
}
pub fn refresh_state(s: &mut RefreshState, subject_query: Option<bool>) {
    if s.state != 6 {
        if let Some(ok) = subject_query {
            if !ok {
                s.state = 6;
            }
        }
        s.dirty = true;
    }
    if s.active {
        s.dirty = true;
    }
    s.active = false;
    s.flags6a |= 2;
}

// 0x007df780: stop/reset: if mode < 7 or mode > 8, mode = 6; clear both
// smart pointers; if target present and stop argument set, call
// target.stop(); if flag74: create the helper object into the pointer at
// 0x30; flag74 = false. flag70 = false; flags6a |= 2.
pub struct StopState {
    pub mode: i32,
    pub has_target: bool,
    pub flag74: bool,
    pub flag70: bool,
    pub flags6a: u8,
    pub has_helper: bool,
}
pub fn stop_reset(s: &mut StopState, stop: bool, log: &mut Log) {
    if s.mode < 7 || s.mode > 8 {
        s.mode = 6;
    }
    log.rec("clear_pointers()");
    if s.has_target && stop {
        log.rec("target_stop()");
    }
    if s.flag74 {
        log.rec("new_helper()");
        s.has_helper = true;
        s.flag74 = false;
    }
    s.flag70 = false;
    s.flags6a |= 2;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn predicates_o() {
        assert_eq!(masked_or_plain(1, 0x1234, 9), 0x1200);
        assert_eq!(masked_or_plain(0, 0x1234, 9), 9);
        assert_eq!(ready_predicate(0, -1, 0, 0), 0);
        assert_eq!(ready_predicate(1, -1, 0, 0), 1);
        assert_eq!(ready_predicate(1, 0, 0, 0), 0);
        assert_eq!(inner_ready_byte(Some((1, -1, 0, 0))), 1);
        assert_eq!(inner_ready_byte(None), 0);
        assert!(nested_ready(0, 4, 0, None, 1));
        assert!(!nested_ready(1, 4, 0, None, 0));
        assert!(nested_ready(0, 0, 0, Some(1), 0));
    }

    #[test]
    fn flag_halves() {
        let mut log = Log::default();
        let mut f = 0u32;
        let mut has = false;
        apply_flag_halves(&mut f, &mut has, 0xab05, &mut log);
        assert_eq!(f, 0xab05);
        assert!(has);
        apply_flag_halves(&mut f, &mut has, 0x1200, &mut log);
        assert_eq!(f, 0x1205);
    }

    #[test]
    fn start_and_stop() {
        let mut log = Log::default();
        let mut s = StartState { state: 0, flag78: false, has_object: false };
        assert!(start_movement(&mut s, Some(true), true, Some(1), true, true, false, &mut log));
        assert_eq!(s.state, 6);
        assert!(s.flag78);
        let mut s2 = StartState { state: 0, flag78: false, has_object: false };
        assert!(start_movement(&mut s2, None, true, Some(6), false, true, true, &mut log));
        assert_eq!(s2.state, 4);
        let mut st = StopState { mode: 9, has_target: true, flag74: true, flag70: true, flags6a: 0, has_helper: false };
        stop_reset(&mut st, true, &mut log);
        assert_eq!(st.mode, 6);
        assert!(st.has_helper && !st.flag70 && st.flags6a & 2 != 0);
    }

    #[test]
    fn refresh_and_reset() {
        let mut s = RefreshState { state: 3, active: true, dirty: false, flags6a: 0 };
        refresh_state(&mut s, Some(false));
        assert_eq!(s.state, 6);
        assert!(s.dirty && !s.active);
        let mut log = Log::default();
        let mut r = ResetState { state: 0, has_a: true, has_b: false, has_owned: true, pending: true, has_res: false };
        reset_to_six(&mut r, &mut log);
        assert_eq!(r.state, 6);
        assert!(r.has_res && !r.pending);
    }
}
