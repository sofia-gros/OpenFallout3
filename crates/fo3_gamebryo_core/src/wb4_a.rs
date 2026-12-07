//! WB4 core bundle, part A: render state dispatch, the endian swap
//! wrapper, and the world entry add with its pending flush logic.
//!
//! Every function follows the original computation trace. Calls into
//! not-yet-ported code are seam closures; undecoded global constants arrive
//! as parameters.

/// Render state dispatch: the known states route to their dedicated
/// setters (identified here by target codes 0-14 in order of first
/// appearance: the seven single states, the two paired states, and the
/// remaining singles, with states 53-55 and 56-58 sharing one setter
/// each); every other state goes to the manager's generic setter with
/// the state's saved value.
pub fn render_state_dispatch(
    state: i32,
    value: i32,
    saved_value: i32,
    call: &mut dyn FnMut(i32, i32),
    set_render_state: &mut dyn FnMut(i32, i32),
) {
    match state {
        7 => call(0, value),
        14 => call(1, value),
        23 => call(2, value),
        15 => call(3, value),
        25 | 24 => call(4, value),
        27 => call(5, value),
        19 | 20 => call(6, value),
        168 => call(7, value),
        190 => call(8, value),
        52 => call(9, value),
        59 => call(10, value),
        152 => call(11, value),
        53 | 54 | 55 => call(12, value),
        56 | 57 | 58 => call(13, value),
        195 => call(14, value),
        _ => set_render_state(state, saved_value),
    }
}

/// Endian swap wrapper: when the endian flag is not 1, the block's
/// words 4 through 15 are byte-swapped; the base call runs; and the
/// identical swap block repeats. A missing block skips each swap.
pub fn block_endian_swap_wrap(
    endian_flag: i32,
    get_block: &mut dyn FnMut() -> Option<[u32; 16]>,
    store_block: &mut dyn FnMut(&[u32; 16]),
    base_call: &mut dyn FnMut(),
) {
    if endian_flag != 1 {
        if let Some(mut p) = get_block() {
            for i in 4..16 {
                p[i] = p[i].swap_bytes();
            }
            store_block(&p);
        }
    }
    base_call();
    if endian_flag != 1 {
        if let Some(mut p) = get_block() {
            for i in 4..16 {
                p[i] = p[i].swap_bytes();
            }
            store_block(&p);
        }
    }
}

/// World pending state.
#[derive(Default)]
pub struct WorldPendingState {
    pub unk18: i32,
    pub pending_count: i32,
    pub unk30: i32,
    pub flag: bool,
}

/// World entry add: with a target present and the gate field positive,
/// a pending count of 100 first flushes — when the backlog is positive
/// and the global done flag (held in the state) is clear, the backlog
/// clamps to 3000, the flush count is the smaller of the global count
/// and the backlog, the flush runs at the backlog remainder offset, the
/// backlog becomes the remainder and the flag sets; the three steps run
/// either way — then the entry is prepared and queued. With the gate
/// non-positive the entry is added directly. Afterwards, a non-null
/// entry with a non-null referenced object inserts the reference.
#[allow(clippy::too_many_arguments)]
pub fn world_entry_add(
    state: &mut WorldPendingState,
    entry: usize,
    entry_obj: usize,
    global_count: u32,
    has_target: bool,
    flush: &mut dyn FnMut(u32, u32),
    steps: &mut dyn FnMut(),
    prepare: &mut dyn FnMut(usize),
    push_pending: &mut dyn FnMut(usize),
    add_direct: &mut dyn FnMut(usize),
    insert_ref: &mut dyn FnMut(usize),
) {
    if !has_target {
        return;
    }
    if state.unk18 > 0 {
        if state.pending_count >= 100 {
            if state.unk30 > 0 && !state.flag {
                if state.unk30 >= 3000 {
                    state.unk30 = 3000;
                }
                let total = state.unk30 as u32;
                let mut count = global_count;
                if total < count {
                    count = total;
                }
                let rest = total - count;
                flush(rest, count);
                state.unk30 = rest as i32;
                state.flag = true;
            }
            steps();
        }
        prepare(entry);
        push_pending(entry);
        state.pending_count += 1;
    } else {
        add_direct(entry);
    }
    if entry != 0 && entry_obj != 0 {
        insert_ref(entry_obj);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dispatch_routes() {
        let calls = std::cell::RefCell::new(Vec::new());
        render_state_dispatch(53, 9, 4, &mut |t, v| calls.borrow_mut().push((t, v)), &mut |_, _| {});
        render_state_dispatch(999, 9, 4, &mut |t, v| calls.borrow_mut().push((t, v)), &mut |s, v| {
            calls.borrow_mut().push((s, v))
        });
        assert_eq!(*calls.borrow(), vec![(12, 9), (999, 4)]);
    }

    #[test]
    fn swap_wrap_double() {
        let mut block = [0u32; 16];
        block[4] = 0x01020304;
        let stored = std::cell::RefCell::new(block);
        block_endian_swap_wrap(
            0,
            &mut || Some(*stored.borrow()),
            &mut |p| *stored.borrow_mut() = *p,
            &mut || {},
        );
        // two swaps cancel out
        assert_eq!(stored.borrow()[4], 0x01020304);
    }
}
