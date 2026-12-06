//! m52: full script run, head attach, global item getter.
use crate::common::*;

// ---- 00540c50: full script run ----

pub struct FullRunStep {
    pub parse_ok: bool,
    pub output: u16,
    pub exec_ok: bool,
    pub advance: u32,
    pub skip_after: u32,
}

/// Profiling wraps the run when enabled. The execution flag clears;
/// null/uninitialised or nested runs return it (nested logs). Locals
/// come from the argument or are created from the script (and deleted
/// at the end). Effect scripts ensure the event-data block and store
/// the two flags and the float. The loop mirrors the compact runner
/// with two differences: output 0x1E breaks before executing, the exec
/// call's last flag is false, and an exec failure marks failed. The
/// finish call runs when not skipped and not failed. The current
/// script clears; profile time accumulates; the execution flag
/// returns.
#[allow(clippy::too_many_arguments)]
pub fn run_script_full(
    profile: bool,
    has_script: bool,
    initialized: bool,
    nested: bool,
    is_effect: bool,
    has_locals_arg: bool,
    has_event_data: bool,
    skip_finish: bool,
    data_size: u32,
    steps: &[FullRunStep],
    exec_flag: bool,
    trace: &mut Trace,
) -> bool {
    if profile {
        ev(trace, "profile-start".into());
    }
    if !has_script || !initialized {
        return false;
    }
    if nested {
        ev(trace, "log:nested-run".into());
        return false;
    }
    ev(trace, "set-current-script".into());
    if !has_locals_arg {
        ev(trace, "create-own-locals".into());
    }
    if is_effect {
        if !has_event_data {
            ev(trace, "create-event-data".into());
        }
        ev(trace, "store-event-flags".into());
    }
    let mut offset = 0u32;
    let mut skip = 0u32;
    let mut failed = false;
    for step in steps {
        if offset >= data_size {
            break;
        }
        if !step.parse_ok {
            ev(trace, "zero-data-size".into());
            break;
        }
        if skip != 0 {
            skip -= 1;
        } else {
            if step.output == 0x1e {
                break;
            }
            if !step.exec_ok {
                failed = true;
                break;
            }
            skip = step.skip_after;
        }
        offset += step.advance;
    }
    if !skip_finish && !failed {
        ev(trace, "finish-locals".into());
    }
    if !has_locals_arg {
        ev(trace, "delete-own-locals".into());
    }
    ev(trace, "clear-current-script".into());
    if profile {
        ev(trace, "profile-accumulate".into());
    }
    exec_flag
}

// ---- 005564a0: head attach ----

pub struct HeadAttach {
    pub has_base_parent: bool,
    pub has_first: bool,
    pub first_anim: bool,
    pub actor_speed_le_zero: bool,
    pub has_second: bool,
    pub second_anim: bool,
    pub actor_active_controller: bool,
}

/// Resolve root, parent and base; the context comes from the actor's
/// process state when present. With base and parent: the first node
/// (anim mode/enable when its anim exists and the actor is slow) gets
/// both flags true, the global position/rotation, attaches to base
/// and updates; the second gets flags (first == null), the global
/// position, attaches to the parent, updates and binds. The chosen
/// anim (first's, else second's) sets up; an active actor with a
/// controller receives the computed blend/speed and the controller
/// call. The pair is stored and the parent updates. Without base or
/// parent the MODELS log fires. The visibility call closes either
/// way.
pub fn attach_head(input: &HeadAttach, trace: &mut Trace) {
    if input.has_base_parent {
        if input.has_first {
            if input.first_anim && input.actor_speed_le_zero {
                ev(trace, "anim-mode-enable".into());
            }
            ev(trace, "first-flags-true".into());
            ev(trace, "attach-first-to-base".into());
        }
        if input.has_second {
            ev(trace, format!("second-flags:{}", !input.has_first));
            ev(trace, "attach-second-to-parent".into());
            ev(trace, "bind-second".into());
        }
        if input.first_anim || input.second_anim {
            ev(trace, "anim-setup".into());
            if input.actor_active_controller {
                ev(trace, "controller-blend-speed".into());
            }
        }
        ev(trace, "store-pair".into());
        ev(trace, "parent-update".into());
    } else {
        ev(trace, "log:cannot-create-head".into());
    }
    ev(trace, "visibility-update".into());
}

// ---- 00555920: global item getter ----

/// The global holder's item when the holder exists, else a null
/// smart pointer.
pub fn global_item(holder: Option<u32>) -> Option<u32> {
    holder
}
