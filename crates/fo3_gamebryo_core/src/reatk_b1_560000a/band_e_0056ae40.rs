// 0x0056ae40: dispatch on a source's name/actor chain.
pub struct DispatchState {
    pub counter: i32,
    pub paired: bool,
    pub notified_code: Option<u32>,
    pub secondary_notified: bool,
}
pub fn dispatch_source(
    present: bool,
    name_nonempty: bool,
    type_flags: u32,
    id_present: bool,
    actor: Option<(bool, bool, Option<bool>, bool)>, // (blocked_pred, has_child, other_present, count_pred)
    gate: bool,
    secondary: Option<bool>, // member pred result when present
    state: &mut DispatchState,
) {
    if !present {
        return;
    }
    if name_nonempty {
        if !id_present {
            return;
        }
        let (blocked, has_child, other, count_pred) = match actor {
            None => return,
            Some(a) => a,
        };
        if blocked {
            return;
        }
        if has_child {
            if let Some(other_present) = other {
                if other_present {
                    if gate {
                        state.paired = true;
                    } else {
                        state.notified_code = Some(1);
                    }
                }
            }
        }
        if count_pred {
            state.counter += 1;
        }
    } else {
        if type_flags & 0x7f != 0x14 {
            return;
        }
        if !id_present {
            return;
        }
        match actor {
            None => return,
            Some((blocked, _, _, _)) => {
                if blocked {
                    return;
                }
            }
        }
        if let Some(member) = secondary {
            if member {
                state.secondary_notified = true;
            }
        }
    }
}
