//! Batch E drafts.
use super::Log;

// 0x007d1a20: load: base load; read field10 (id-sized); resolve the form id
// read from the buffer through the form lookup and store as the bound
// object; read field18 (1 byte).
pub fn load_record(log: &mut Log) {
    log.rec("base_load(buffer)");
    log.rec("read(field10)");
    log.rec("lookup_form(buffer_read_id())");
    log.rec("read(field18,1)");
}

// 0x007d1a80: rebind: run the sibling setter with the argument; reference =
// reference ? rebind(lookup(reference), 0, type_a, type_b, 0) : null; if the
// reference is present afterwards, call reference.register(1).
pub fn rebind_reference(has_ref: bool, rebind_succeeds: bool, log: &mut Log) -> bool {
    log.rec("sibling_set(arg)");
    let present = if has_ref {
        log.rec("rebind(lookup(reference),0,type_a,type_b,0)");
        rebind_succeeds
    } else {
        false
    };
    if present {
        log.rec("reference_register(1)");
    }
    present
}

// 0x007d1d70: constructor: base fields 04/08/0c = 0; member init in order:
// field10 = 0, flag14 = false, point_a = shared default, point_b = shared
// default, flag30 = false, tail pair both 0.0.
pub struct TwoPointState {
    pub field10: i32,
    pub flag14: bool,
    pub point_a: [f32; 3],
    pub point_b: [f32; 3],
    pub flag30: bool,
    pub tail: [f32; 2],
}
pub fn two_point_state_new(default_point: [f32; 3]) -> TwoPointState {
    TwoPointState {
        field10: 0,
        flag14: false,
        point_a: default_point,
        point_b: default_point,
        flag30: false,
        tail: [0.0, 0.0],
    }
}

// 0x007d1dd0: constructor(pos, flag): base fields a04..a10 = 0, flag14 =
// true; point18 = *pos; point24 = shared default; byte30 = flag; volatile
// floats f34 = 0.0 and f38 = 0.0.
pub struct PositionedState {
    pub flag14: bool,
    pub point18: [f32; 3],
    pub point24: [f32; 3],
    pub byte30: u8,
    pub f34: f32,
    pub f38: f32,
}
pub fn positioned_state_new(pos: [f32; 3], flag: u8, default_point: [f32; 3]) -> PositionedState {
    PositionedState { flag14: true, point18: pos, point24: default_point, byte30: flag, f34: 0.0, f38: 0.0 }
}

// 0x007d1f10: apply pending: if pending, target.value = the shared constant;
// pending = false (unconditionally); if flag14: actor.data.dirty = true;
// state = 2.
pub struct PendingState {
    pub pending: bool,
    pub flag14: bool,
    pub state: i32,
}
pub fn apply_pending(state: &mut PendingState, target_value: &mut f32, shared_constant: f32, actor_dirty: &mut bool) {
    if state.pending {
        *target_value = shared_constant;
    }
    state.pending = false;
    if state.flag14 {
        *actor_dirty = true;
        state.state = 2;
    }
}

// 0x007d1f50: save: base save; write field10 (4,0), field14 (1,0),
// field18 (0xc,0), field24 (0xc,0), field30 (1,0); then the tail sub-object
// at 0x34 saves itself.
pub fn save_procedure_full(log: &mut Log) {
    log.rec("base_save(buffer)");
    log.rec("write(0x10,4,0)");
    log.rec("write(0x14,1,0)");
    log.rec("write(0x18,0xc,0)");
    log.rec("write(0x24,0xc,0)");
    log.rec("write(0x30,1,0)");
    log.rec("tail_save(buffer)");
}

// 0x007d1fc0: load: base load; read field10 (4), field14 (1), field18 (12),
// field24 (12), field30 (1); then the sub-field at 0x34 loads itself.
pub fn load_procedure_full(log: &mut Log) {
    log.rec("base_load(buffer)");
    log.rec("read(0x10,4)");
    log.rec("read(0x14,1)");
    log.rec("read(0x18,12)");
    log.rec("read(0x24,12)");
    log.rec("read(0x30,1)");
    log.rec("subfield_load(buffer)");
}

// 0x007d2670: constructor: member init field10 = 0, value14 = 0.0,
// field1c = 0; body empty.
pub struct SparseState {
    pub field10: i32,
    pub value14: f32,
    pub field1c: i32,
}
pub fn sparse_state_new() -> SparseState {
    SparseState { field10: 0, value14: 0.0, field1c: 0 }
}

// 0x007d2690: save attack: base save; write field10 (4,0), field14 (4,0),
// field18 (4,0); write the weapon pointer (class 0).
pub fn save_attack(log: &mut Log) {
    log.rec("base_save(buffer)");
    log.rec("write(field10,4,0)");
    log.rec("write(field14,4,0)");
    log.rec("write(field18,4,0)");
    log.rec("write_ptr(weapon,0)");
}

// 0x007d26e0: load attack: base load; read value10 (4), value14 (4),
// value18 (4); resolve the form id through the lookup as the weapon.
pub fn load_attack(log: &mut Log) {
    log.rec("base_load(buffer)");
    log.rec("read(value10,4)");
    log.rec("read(value14,4)");
    log.rec("read(value18,4)");
    log.rec("lookup_form(buffer_read_id())");
}

// 0x007d2a50: debug display: switch on state: case 0 displays the first
// text; case 1 displays the second text, then a formatted line with the
// weapon's full name (weapon ? weapon name or its empty-name fallback :
// the shared no-weapon text) and the value; other states display nothing.
// Text identities are seam tags; the strings themselves live in canon data.
pub fn debug_display(state: i32, weapon_name: Option<Option<&'static str>>, log: &mut Log) {
    match state {
        0 => log.rec("display(text_state0)"),
        1 => {
            log.rec("display(text_state1_header)");
            let _name = match weapon_name {
                Some(Some(n)) => n,
                Some(None) => "empty_name_fallback",
                None => "no_weapon_text",
            };
            log.rec("display(text_state1_line(name,value))");
        }
        _ => {}
    }
}

// 0x007d2b10: cached value: v = owner value query; if field58 < 0.0:
// field58 = compute(v, inner.field_f0); return field58.
pub fn cached_value(field58: &mut f32, owner_value: i32, inner_field: i32, compute: impl Fn(i32, i32) -> f32) -> f32 {
    if *field58 < 0.0 {
        *field58 = compute(owner_value, inner_field);
    }
    *field58
}

// 0x007d2b50: run the owner value query seam; return 1 iff
// a <= b + epsilon (shared double constant), else 0.
pub fn within_epsilon(a: f32, b: f32, epsilon: f64, log: &mut Log) -> u8 {
    log.rec("owner_value_query()");
    if (a as f64) <= (b as f64) + epsilon {
        1
    } else {
        0
    }
}

// 0x007d2b80: run the owner value query seam; return true iff
// first >= second + epsilon (shared double constant).
pub fn at_least_epsilon(first: f32, second: f32, epsilon: f64, log: &mut Log) -> bool {
    log.rec("owner_value_query()");
    (first as f64) >= (second as f64) + epsilon
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_load_sequences() {
        let mut log = Log::default();
        save_procedure_full(&mut log);
        assert_eq!(log.0.len(), 7);
        let mut log = Log::default();
        load_procedure_full(&mut log);
        assert_eq!(log.0[5], "read(0x30,1)");
        let mut log = Log::default();
        save_attack(&mut log);
        load_attack(&mut log);
        assert_eq!(log.0.len(), 10);
    }

    #[test]
    fn pending_and_cache() {
        let mut s = PendingState { pending: true, flag14: true, state: 0 };
        let mut tv = 0.0;
        let mut dirty = false;
        apply_pending(&mut s, &mut tv, 42.0, &mut dirty);
        assert_eq!((tv, dirty, s.state, s.pending), (42.0, true, 2, false));
        let mut cached = -1.0f32;
        assert_eq!(cached_value(&mut cached, 3, 4, |a, b| (a + b) as f32), 7.0);
        assert_eq!(cached_value(&mut cached, 9, 9, |a, b| (a + b) as f32), 7.0);
    }

    #[test]
    fn epsilon_checks() {
        let mut log = Log::default();
        assert_eq!(within_epsilon(1.0, 1.0, 0.001, &mut log), 1);
        assert_eq!(within_epsilon(2.0, 1.0, 0.001, &mut log), 0);
        assert!(at_least_epsilon(2.0, 1.0, 0.001, &mut log));
        assert!(!at_least_epsilon(1.0, 1.0, 0.001, &mut log));
    }

    #[test]
    fn display_states() {
        let mut log = Log::default();
        debug_display(0, None, &mut log);
        debug_display(2, None, &mut log);
        assert_eq!(log.0.len(), 1);
        debug_display(1, Some(None), &mut log);
        assert_eq!(log.0.len(), 3);
    }
}
