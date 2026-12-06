//! m50: state mode set, idle destruction, script runner loop.
use crate::common::*;

// ---- 00547860: state mode set ----

/// The actor mask 0x20000000 is set first, always. When mode is 1 or
/// the state is 0: mode 1 with actor flag 2 clear runs the actor call
/// and, when the player mode getter is false, the player call; the
/// announce call runs with the name (or default); actor flag 0x20
/// clear runs its call and sets the bit; the player registration call
/// follows. Mode 3 with state 1 and flag 2 clear announces with 1.
/// The state stores the mode last.
pub fn set_state_mode(
    mode: u32,
    state: &mut u32,
    actor_flags: &mut u32,
    player_mode: bool,
    name: Option<&str>,
    trace: &mut Trace,
) {
    ev(trace, "set-mask:0x20000000".into());
    if mode == 1 || *state == 0 {
        if mode == 1 {
            if *actor_flags & 2 == 0 {
                ev(trace, "actor-call:true".into());
                if !player_mode {
                    ev(trace, "player-call:actor".into());
                }
            }
            ev(trace, format!("announce:{}:0", name.unwrap_or("")));
            if *actor_flags & 0x20 == 0 {
                ev(trace, "actor-flag-call".into());
                *actor_flags |= 0x20;
            }
        }
        ev(trace, "player-register".into());
    }
    if mode == 3 && *state == 1 && *actor_flags & 2 == 0 {
        ev(trace, format!("announce:{}:1", name.unwrap_or("")));
    }
    *state = mode;
}

// ---- 005533f0: idle destruction ----

/// When the manager flags (5A6 set, 5A9 clear), the idle manager is
/// enabled and this idle has its flag: unlink it. The counter
/// destructs. When flag 5A9 is clear: with a parent, remove this from
/// the parent's children at its found index; without one, remove from
/// the manager's first list (splicing the successor's next pointer to
/// this idle's next) and from the second list. Children are orphaned
/// (parent nulled) and released, then the children array is deleted.
pub fn destroy_idle(
    unlink_precondition: bool,
    flag5a9: bool,
    has_parent: bool,
    parent_index: Option<i32>,
    list1_index: i32,
    has_successor: bool,
    list2_index: i32,
    children: usize,
    trace: &mut Trace,
) {
    if unlink_precondition {
        ev(trace, "unlink-idle".into());
    }
    ev(trace, "destroy-counter".into());
    if !flag5a9 {
        if has_parent {
            if let Some(index) = parent_index {
                ev(trace, format!("parent-remove:{}", index));
            }
        } else {
            if list1_index != -1 {
                if has_successor {
                    ev(trace, "splice-successor-next".into());
                }
                ev(trace, format!("list1-erase:{}", list1_index));
                ev(trace, "compact".into());
            }
            if list2_index != -1 {
                ev(trace, format!("list2-erase:{}", list2_index));
                ev(trace, "compact".into());
            }
        }
    }
    if children > 0 {
        for i in 0..children {
            ev(trace, format!("orphan-release-child:{}", i));
        }
        ev(trace, "delete-children".into());
    }
}

// ---- 00540f60: script runner main loop ----

pub struct ScriptStep {
    pub parse_ok: bool,
    pub has_block: bool,
    pub exec_ok: bool,
    pub advance: u32,
    pub skip_after: u32,
}

/// Null or uninitialised script returns false; a nested run logs and
/// returns false. The loop runs while the offset is below the data
/// size: each step zeroes the global slot, parses at the offset
/// (failure zeroes the script's data size and breaks); a nonzero skip
/// counter just decrements; otherwise the block defaults to the
/// reference and executes (failure breaks). The offset advances by
/// the parsed length each iteration. The current script clears and
/// true returns.
pub fn run_script_loop(
    has_script: bool,
    initialized: bool,
    nested: bool,
    data_size: u32,
    steps: &[ScriptStep],
    trace: &mut Trace,
) -> bool {
    if !has_script || !initialized {
        return false;
    }
    if nested {
        ev(trace, "log:nested-run".into());
        return false;
    }
    ev(trace, "set-current-script".into());
    let mut offset = 0u32;
    let mut skip = 0u32;
    for step in steps {
        if offset >= data_size {
            break;
        }
        ev(trace, "step".into());
        if !step.parse_ok {
            ev(trace, "zero-data-size".into());
            break;
        }
        if skip != 0 {
            skip -= 1;
        } else {
            if !step.exec_ok {
                break;
            }
            skip = step.skip_after;
        }
        offset += step.advance;
        let _ = step.has_block;
    }
    ev(trace, "clear-current-script".into());
    true
}
