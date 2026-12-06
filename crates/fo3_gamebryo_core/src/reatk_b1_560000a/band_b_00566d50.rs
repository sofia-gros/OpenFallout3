// 0x00566d50: notify a record about a form.
pub struct NotifyState {
    pub unk22: u8,
    pub v48_arg: Option<i32>,
    pub attached: bool,
    pub applied: bool,
}
pub fn notify_record(
    form_present: bool,
    gate_open: bool,
    target: Option<bool>, // Some(target_field_nonnull)
    flags25: u32,
    flags26: u32,
    form_predicate: bool,
    state: &mut NotifyState,
) {
    if !form_present {
        return;
    }
    if gate_open {
        if let Some(field_nonnull) = target {
            if field_nonnull {
                state.applied = true;
            }
        }
    }
    if flags25 & 4 == 0 {
        state.unk22 = 1;
        state.v48_arg = Some(i32::MIN); // 0x80000000
    }
    if flags26 & 1 != 0 && form_predicate {
        state.attached = true;
    }
}
