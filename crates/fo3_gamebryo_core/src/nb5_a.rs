//! NB5 core bundle, part A: empty destructors and the scope guard
//! from the actor variant file, the actor stop/move and world
//! activation helpers, the spectator package completion check, the
//! script name-table validation, the image-space modifier init, and
//! the matrix3 helpers (clamped acos, Euler decomposition, string
//! conversion).
//!
//! Every function follows the original computation trace. Calls into
//! not-yet-ported code are seam closures; undecoded global constants
//! and tables arrive as parameters. Rows whose canon body could not
//! be located carry a statement-level ledger trace; those drafts
//! follow the trace exactly and say so.

/// World activation: when the object count is positive, decrement
/// it; reaching zero runs the reset call, releases the bodies,
/// clears the references, and flushes (active) or clears (inactive)
/// the entries. Otherwise, when the pad count is positive and the
/// argument is false, the entries clear.
pub fn set_world_active(
    object_count: &mut u32,
    pad_count: u32,
    active: bool,
    reset_call: &mut dyn FnMut(),
    release_bodies: &mut dyn FnMut(),
    clear_references: &mut dyn FnMut(),
    flush_entries: &mut dyn FnMut(),
    clear_entries: &mut dyn FnMut(),
) {
    if *object_count > 0 {
        *object_count -= 1;
        if *object_count == 0 {
            reset_call();
            release_bodies();
            clear_references();
            if active {
                flush_entries();
            } else {
                clear_entries();
            }
        }
    } else if pad_count > 0 && !active {
        clear_entries();
    }
}

/// Spectator package completion check: for a different package, the
/// prepare seam runs and a negative comparison returns the error
/// code 0x8007000e; every other path returns zero.
pub fn spectator_is_complete(
    same_object: bool,
    prepare: &mut dyn FnMut(),
    compare: &mut dyn FnMut() -> i32,
) -> i32 {
    if !same_object {
        prepare();
        if compare() < 0 {
            return 0x8007_000eu32 as i32;
        }
    }
    0
}

/// Stop actor moving (per the ledger's binary-verified trace, which
/// wins over the decomp stand-in body): a non-null actor receives the
/// stop-moving call.
pub fn stop_actor_moving(actor: usize, stop_moving: &mut dyn FnMut()) {
    if actor != 0 {
        stop_moving();
    }
}

/// Script name-table validation: the function-name count must equal
/// 0x1238 and the console-command count 0x1cc; each mismatch reports
/// its message through the warning seam.
pub fn validate_script_name_tables(
    function_count: i32,
    command_count: i32,
    warn: &mut dyn FnMut(&str),
) {
    if function_count != 0x1238 {
        warn("The script function list doesn't have all the names filled in.\r\n");
    }
    if command_count != 0x1cc {
        warn("The script console-command list doesn't have all the names filled in.\r\n");
    }
}

/// Image-space modifier item init (per the ledger trace): an
/// already-initialized form returns at once. The form data resets;
/// each sound slot whose form id is nonzero remaps the id for the
/// current file, constructs the sound through the seam, and warns
/// when construction fails (the intro slot reports an item list, the
/// outro slot a created item). The initialized state is set at the
/// end.
#[allow(clippy::too_many_arguments)]
pub fn image_space_init_item(
    initialized: bool,
    intro_id: &mut u32,
    outro_id: &mut u32,
    reset_form_data: &mut dyn FnMut(),
    remap_form_id: &mut dyn FnMut(u32) -> u32,
    construct: &mut dyn FnMut(u32, bool) -> Option<usize>,
    warn: &mut dyn FnMut(bool, u32),
    set_initialized: &mut dyn FnMut(bool),
) {
    if initialized {
        return;
    }
    reset_form_data();
    if *intro_id != 0 {
        let id = remap_form_id(*intro_id);
        match construct(id, true) {
            Some(sound) => *intro_id = sound as u32,
            None => {
                *intro_id = 0;
                warn(true, id);
            }
        }
    }
    if *outro_id != 0 {
        let id = remap_form_id(*outro_id);
        match construct(id, false) {
            Some(sound) => *outro_id = sound as u32,
            None => {
                *outro_id = 0;
                warn(false, id);
            }
        }
    }
    set_initialized(true);
}

/// Clamped acos: inside (-1, 1) the library acos; at or above 1 the
/// result is zero; at or below -1 it is the pi constant.
pub fn acos_clamped(value: f32, pi: f32) -> f32 {
    if -1.0 < value {
        if value < 1.0 {
            value.acos()
        } else {
            0.0
        }
    } else {
        pi
    }
}

/// Matrix Euler decomposition: the Y angle is the negated clamped
/// asin of the [0][2] entry (the clamp bound is the pi/2 constant).
/// Strictly inside the bound, X and Z come from the negated atan2
/// seam over the remaining entries and the result is true. At the
/// negative bound, X is the atan2 of the second row minus zero; at
/// the positive bound, X is zero minus that atan2; both return
/// false with Z zeroed.
pub fn matrix_decompose_euler(
    entries: &[[f32; 3]; 3],
    asin_clamped: &dyn Fn(f32) -> f32,
    atan2_seam: &mut dyn FnMut(f32, f32) -> f32,
    angles: &mut [f32; 3],
    half_pi: f32,
) -> bool {
    angles[1] = -asin_clamped(entries[0][2]);
    if angles[1] < half_pi {
        if angles[1] > -half_pi {
            angles[0] = -atan2_seam(-entries[1][2], entries[2][2]);
            angles[2] = -atan2_seam(-entries[0][1], entries[0][0]);
            return true;
        }
        let r = atan2_seam(entries[1][0], entries[1][1]);
        angles[2] = 0.0;
        angles[0] = r - angles[2];
        return false;
    }
    let r = atan2_seam(entries[1][0], entries[1][1]);
    angles[2] = 0.0;
    angles[0] = angles[2] - r;
    false
}

/// Matrix string conversion: the buffer size is the name length
/// plus 128; the allocation seam reserves it and the format seam
/// renders the fixed matrix format into the output string. Returns
/// the allocation size.
pub fn matrix_to_string(
    name: &str,
    entries: &[f32; 9],
    allocate: &mut dyn FnMut(usize),
    format: &mut dyn FnMut(&str, &[f32; 9], &mut String),
    out: &mut String,
) -> usize {
    let size = name.len() + 128;
    allocate(size);
    format(name, entries, out);
    size
}

/// Empty destructor body (the actor variant class): no fields are
/// released by the body itself.
pub fn actor_variant_destructor_a() {}

/// Empty destructor body (the shape arrays holder): no fields are
/// released by the body itself.
pub fn shape_arrays_destructor() {}

/// Scope guard construction: the guard stores the owner pointer it
/// is given; the body is otherwise empty.
pub fn scope_guard_new(owner: usize) -> usize {
    owner
}

/// Empty destructor body (the second actor variant class): no
/// fields are released by the body itself.
pub fn actor_variant_destructor_b() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn world_active_decrements() {
        let mut count = 2u32;
        let calls = std::cell::RefCell::new(Vec::new());
        set_world_active(
            &mut count,
            0,
            true,
            &mut || calls.borrow_mut().push("reset"),
            &mut || calls.borrow_mut().push("release"),
            &mut || calls.borrow_mut().push("clearref"),
            &mut || calls.borrow_mut().push("flush"),
            &mut || calls.borrow_mut().push("clear"),
        );
        assert_eq!(count, 1);
        assert!(calls.borrow().is_empty());
        set_world_active(
            &mut count,
            0,
            false,
            &mut || calls.borrow_mut().push("reset"),
            &mut || calls.borrow_mut().push("release"),
            &mut || calls.borrow_mut().push("clearref"),
            &mut || calls.borrow_mut().push("flush"),
            &mut || calls.borrow_mut().push("clear"),
        );
        assert_eq!(count, 0);
        assert_eq!(*calls.borrow(), vec!["reset", "release", "clearref", "clear"]);
    }

    #[test]
    fn acos_bounds() {
        assert_eq!(acos_clamped(1.5, 3.1415927), 0.0);
        assert_eq!(acos_clamped(-1.5, 3.1415927), 3.1415927);
        assert!((acos_clamped(0.0, 3.1415927) - 1.5707963).abs() < 1e-6);
    }
}
