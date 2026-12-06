//! m31: quest construction, owner clear, grouped apply.
use crate::common::*;

// ---- 0055e240: quest construction ----

/// The member initialisers wire the four table pointers (form,
/// script, icon, name), set the form type byte to 0x47, set quest flag
/// bit 1, and zero the delay, flags, enabled byte and script locals.
/// The body then notifies with 2 and clears the runtime active byte.
pub fn construct_quest(trace: &mut Trace) {
    ev(trace, "wire-tables".into());
    ev(trace, "form-type:0x47".into());
    ev(trace, "quest-flags-or:1".into());
    ev(trace, "zero-delay-flags-enabled-locals".into());
    ev(trace, "notify:2".into());
    ev(trace, "is-active:0".into());
}

// ---- 00559ba0: owner clear ----

/// When the manager predicate fails: clear ref 1A4, assign it into ref
/// 1A8 (releasing 1A8's old target), and clear ref 1AC. The state word
/// becomes 255; the list is destroyed; the elements array is deleted
/// and nulled.
pub fn clear_owner_refs(mgr_ok: bool, has_elements: bool, state: &mut u16, trace: &mut Trace) {
    if !mgr_ok {
        ev(trace, "clear-ref:1a4".into());
        ev(trace, "assign-ref:1a8=1a4".into());
        ev(trace, "clear-ref:1ac".into());
    }
    *state = 255;
    ev(trace, "destroy-list".into());
    if has_elements {
        ev(trace, "delete-elements".into());
    }
}

// ---- 0055d930: grouped apply ----

/// Base apply first. With the sign flag: every group's dirty byte
/// clears and every element's model is deleted and nulled; the loaded
/// flag clears. Bit 30 with a child runs the child apply. Bit 29
/// zeroes every linked item's state.
pub fn apply_grouped(
    flags: u32,
    groups: &[Vec<bool>],
    has_child: bool,
    linked_count: usize,
    loaded: &mut bool,
    trace: &mut Trace,
) {
    ev(trace, "base-apply".into());
    if flags & 0x8000_0000 != 0 {
        for (gi, elements) in groups.iter().enumerate() {
            ev(trace, format!("group-dirty-clear:{}", gi));
            for (ei, has_model) in elements.iter().enumerate() {
                if *has_model {
                    ev(trace, format!("delete-model:{}:{}", gi, ei));
                }
            }
        }
        *loaded = false;
    }
    if (flags >> 30) & 1 == 1 && has_child {
        ev(trace, "child-apply".into());
    }
    if (flags >> 29) & 1 == 1 {
        for i in 0..linked_count {
            ev(trace, format!("linked-state-zero:{}", i));
        }
    }
}
