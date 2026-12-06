//! Menu-manager gate helpers: each function mirrors the canon body that
//! first checks the shared menu manager pointer and its enabled/active
//! flag, then either forwards to a member operation (modelled here as an
//! injected seam closure) or reads/writes one field of the manager.

/// Shared menu manager state (only the fields these bodies touch).
#[derive(Default)]
pub struct MenuManagerState {
    pub enabled: bool,
    pub active: bool,
    pub toggled: bool,
    pub stored_value: Option<usize>,
    pub byte_at_b0: u8,
    pub byte_at_ec: u8,
    pub int_at_cc: i32,
    pub word_at_d0: u32,
    pub mode_is_default_kind: bool,
    pub kind: i32,
    pub mode: i32,
    pub level: u8,
}

/// Canon: if manager exists and is enabled, return its stored bool value;
/// otherwise return false.
pub fn query_manager_value(manager: Option<&MenuManagerState>, value: bool) -> bool {
    if let Some(m) = manager {
        if m.enabled {
            return value;
        }
    }
    false
}

/// Canon: if manager exists and is active, return the shared byte;
/// otherwise return 0.
pub fn query_active_byte(manager: Option<&MenuManagerState>, shared_byte: u8) -> u8 {
    if let Some(m) = manager {
        if m.active {
            return shared_byte;
        }
    }
    0
}

/// Canon: if manager exists and is enabled, flip its toggled flag.
pub fn toggle_manager_flag(manager: Option<&mut MenuManagerState>) {
    if let Some(m) = manager {
        if m.enabled {
            m.toggled = !m.toggled;
        }
    }
}

/// Canon: if manager exists and is enabled, run its refresh operation.
pub fn run_when_enabled<F: FnMut()>(manager: Option<&MenuManagerState>, mut seam: F) {
    if let Some(m) = manager {
        if m.enabled {
            seam();
        }
    }
}

/// Canon: if manager exists and is enabled, run its two-float operation
/// with the given arguments, in order.
pub fn run_pair_when_enabled<F: FnMut(f32, f32)>(
    manager: Option<&MenuManagerState>,
    first: f32,
    second: f32,
    mut seam: F,
) {
    if let Some(m) = manager {
        if m.enabled {
            seam(first, second);
        }
    }
}

/// Canon: if manager exists and is active, run its update operation.
pub fn run_when_active<F: FnMut()>(manager: Option<&MenuManagerState>, mut seam: F) {
    if let Some(m) = manager {
        if m.active {
            seam();
        }
    }
}

/// Canon: if manager exists and is enabled, return the handle produced by
/// the provider operation; otherwise return the null handle (0).
pub fn handle_when_enabled<F: FnMut() -> usize>(
    manager: Option<&MenuManagerState>,
    mut seam: F,
) -> usize {
    if let Some(m) = manager {
        if m.enabled {
            return seam();
        }
    }
    0
}

/// Canon: if manager exists and is enabled, return the provider's unsigned
/// result; otherwise return 0.
pub fn value_when_enabled<F: FnMut() -> u32>(
    manager: Option<&MenuManagerState>,
    mut seam: F,
) -> u32 {
    if let Some(m) = manager {
        if m.enabled {
            return seam();
        }
    }
    0
}

/// Canon: write the flag at offset 0xdc of the manager (no null check in
/// canon; the caller guarantees the manager exists).
pub fn set_manager_flag_at_dc(manager: &mut MenuManagerState, value: bool) {
    manager.mode_is_default_kind = value;
}

/// Canon: write the byte at offset 0xec of the shared state.
pub fn set_state_byte_at_ec(state: &mut MenuManagerState, value: u8) {
    state.byte_at_ec = value;
}

/// Canon: write the byte at offset 0xb0 of the shared state.
pub fn set_state_byte_at_b0(state: &mut MenuManagerState, value: u8) {
    state.byte_at_b0 = value;
}

/// Canon: write the signed word at offset 0xcc of the shared state.
pub fn set_state_int_at_cc(state: &mut MenuManagerState, value: i32) {
    state.int_at_cc = value;
}

/// Canon: write the unsigned word at offset 0xd0 of the shared state.
pub fn set_state_word_at_d0(state: &mut MenuManagerState, value: u32) {
    state.word_at_d0 = value;
}

/// Canon: return whether the shared state's kind field equals 0.
pub fn state_kind_is_zero(state: &MenuManagerState) -> bool {
    state.kind == 0
}

/// Canon: return whether the manager's mode field equals 2 (no null check
/// in canon; the caller guarantees the manager exists).
pub fn manager_mode_is_two(state: &MenuManagerState) -> bool {
    state.mode == 2
}

/// Canon: result starts at 8; if the manager's level is at least 93 the
/// result is 9 (no null check in canon).
pub fn difficulty_from_level(manager: &MenuManagerState) -> i32 {
    let mut result = 8;
    if manager.level >= 93 {
        result = 9;
    }
    result
}

/// Canon: return 1 when the manager exists and its enabled byte is set,
/// otherwise 0.
pub fn manager_enabled_as_int(manager: Option<&MenuManagerState>) -> i32 {
    (manager.is_some() && manager.unwrap().enabled) as i32
}

/// Canon: return the scale manager's scale when it exists, else 1.0.
pub fn manager_scale_or_one(manager: Option<&MenuManagerState>, scale: f32) -> f32 {
    if manager.is_some() {
        scale
    } else {
        1.0
    }
}

/// Canon: pick the first shared value when the predicate operation holds,
/// otherwise the second; the result is returned as a float.
pub fn pick_shared_value<F: FnMut() -> bool>(first: i32, second: i32, mut predicate: F) -> f32 {
    (if predicate() { first } else { second }) as f32
}

/// Canon: true when any of the four checked ids (in canon order 0x3eb,
/// 0x3ea, 0x40b, 0x3ff) passes the lookup, short-circuiting.
pub fn any_of_four_ids<F: FnMut(u32, i32) -> bool>(mut lookup: F) -> bool {
    if lookup(0x3eb, 0) || lookup(0x3ea, 0) || lookup(0x40b, 0) || lookup(0x3ff, 0) {
        return true;
    }
    false
}

/// Canon: if the manager exists and is enabled, store the value into it.
pub fn store_value_when_enabled(manager: Option<&mut MenuManagerState>, value: usize) {
    if let Some(m) = manager {
        if m.enabled {
            m.stored_value = Some(value);
        }
    }
}

/// Canon: if the object is enabled and its target exists, write the value
/// into the target.
pub fn write_through_when_enabled(
    enabled: bool,
    target: Option<&mut f32>,
    value: f32,
) {
    if enabled {
        if let Some(t) = target {
            *t = value;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn query_value_gates() {
        let m = MenuManagerState { enabled: true, ..Default::default() };
        assert!(query_manager_value(Some(&m), true));
        assert!(!query_manager_value(Some(&m), false));
        assert!(!query_manager_value(None, true));
        let off = MenuManagerState::default();
        assert!(!query_manager_value(Some(&off), true));
    }

    #[test]
    fn toggle_only_when_enabled() {
        let mut m = MenuManagerState { enabled: true, ..Default::default() };
        toggle_manager_flag(Some(&mut m));
        assert!(m.toggled);
        let mut off = MenuManagerState::default();
        toggle_manager_flag(Some(&mut off));
        assert!(!off.toggled);
    }

    #[test]
    fn seam_gates() {
        let calls = Cell::new(0);
        let m = MenuManagerState { enabled: true, active: true, ..Default::default() };
        run_when_enabled(Some(&m), || calls.set(calls.get() + 1));
        run_when_active(Some(&m), || calls.set(calls.get() + 1));
        assert_eq!(calls.get(), 2);
        run_when_enabled(None, || calls.set(calls.get() + 1));
        assert_eq!(calls.get(), 2);
        assert_eq!(handle_when_enabled(Some(&m), || 42), 42);
        assert_eq!(handle_when_enabled(None, || 42), 0);
        assert_eq!(value_when_enabled(Some(&m), || 7), 7);
    }

    #[test]
    fn field_writes_and_reads() {
        let mut s = MenuManagerState::default();
        set_state_byte_at_ec(&mut s, 9);
        set_state_byte_at_b0(&mut s, 3);
        set_state_int_at_cc(&mut s, -5);
        set_state_word_at_d0(&mut s, 11);
        assert_eq!((s.byte_at_ec, s.byte_at_b0, s.int_at_cc, s.word_at_d0), (9, 3, -5, 11));
        s.level = 93;
        assert_eq!(difficulty_from_level(&s), 9);
        s.level = 92;
        assert_eq!(difficulty_from_level(&s), 8);
        s.mode = 2;
        assert!(manager_mode_is_two(&s));
        assert_eq!(manager_enabled_as_int(Some(&s)), 0);
        s.enabled = true;
        assert_eq!(manager_enabled_as_int(Some(&s)), 1);
        assert_eq!(manager_scale_or_one(None, 2.5), 1.0);
        assert_eq!(manager_scale_or_one(Some(&s), 2.5), 2.5);
    }

    #[test]
    fn pick_and_any() {
        assert_eq!(pick_shared_value(10, 20, || true), 10.0);
        assert_eq!(pick_shared_value(10, 20, || false), 20.0);
        assert!(any_of_four_ids(|id, _| id == 0x40b));
        assert!(!any_of_four_ids(|_, _| false));
    }
}

/// Canon: if the manager exists and its enabled byte is set, run its
/// refresh-screen operation (distinct callee from the other gates).
pub fn refresh_when_enabled<F: FnMut()>(manager: Option<&MenuManagerState>, seam: F) {
    run_when_enabled(manager, seam);
}

/// Canon: if the manager exists and its enabled flag is set, run its
/// close operation (distinct callee from the other gates).
pub fn close_when_enabled<F: FnMut()>(manager: Option<&MenuManagerState>, seam: F) {
    run_when_enabled(manager, seam);
}

/// Canon: if the manager exists and its enabled flag is set, run its
/// advance operation (distinct callee from the other gates).
pub fn advance_when_enabled<F: FnMut()>(manager: Option<&MenuManagerState>, seam: F) {
    run_when_enabled(manager, seam);
}

/// Canon: when the shared object exists, return the signed word at
/// offset 0x6c of it; otherwise return 0.
pub fn shared_object_field_or_zero(shared: Option<i32>) -> i32 {
    if let Some(v) = shared {
        return v;
    }
    0
}
