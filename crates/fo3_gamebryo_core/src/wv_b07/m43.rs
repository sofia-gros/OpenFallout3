//! m43: creature copy with script ownership, visibility update, inventory transfer.
use crate::common::*;

// ---- 0054e3b0: creature copy (script-aware) ----

/// Cast failure returns. When the own sub-object owns its script: the
/// script is destroyed and freed first. Field 128 zeroes. Member
/// copies run 90, 7C, 70, 30, B0, B8, D0, DC, 114, F4, 64, C4, 104.
/// Fields copy: 12C, sub flags, 130, 134, 13C, 138, and the sub
/// virtual pair. Script: when the other owns and has one, take the
/// lazy bucket block and copy the other's script into it; otherwise
/// run the owned-replacement with (other owns ? null : other's
/// script). Fields 154, 14C, 158 and the two virtual setters close.
pub fn copy_creature_script(
    cast_ok: bool,
    own_owns: bool,
    own_has_script: bool,
    other_owns: bool,
    other_has_script: bool,
    trace: &mut Trace,
) {
    if !cast_ok {
        return;
    }
    if own_owns && own_has_script {
        ev(trace, "destroy-script".into());
        ev(trace, "heap-free-script".into());
    }
    ev(trace, "zero:128".into());
    for name in ["90", "7c", "70", "30", "b0", "b8", "d0", "dc", "114", "f4", "64", "c4", "104"] {
        ev(trace, format!("copy-member:{}", name));
    }
    ev(trace, "copy-fields".into());
    if other_owns && other_has_script {
        ev(trace, "lazy-script-block".into());
        ev(trace, "copy-script-into-block".into());
    } else {
        ev(trace, format!("replace-owned:{}", !other_owns && other_has_script));
    }
    ev(trace, "copy-fields:154:14c:158".into());
    ev(trace, "virtual-setters".into());
}

// ---- 00556210: node visibility update ----

pub struct Visibility {
    pub root_given: bool,
    pub source_is_thread: bool,
    pub part_root: bool,
    pub left_found: bool,
    pub right_found: bool,
    pub query0: bool,
    pub base_found: bool,
    pub parts_found: [bool; 2],
    pub query1: bool,
    pub query10: bool,
}

/// Resolve the root (argument, thread root for the thread source, or
/// the source part's root); missing root returns. Both named nodes
/// must exist. The scene query (0,0) hitting sets both nodes' flag bit
/// and frees the node, returning early. Otherwise both flags clear;
/// the base node and two generated part names resolve; query (1,0)
/// sets primary; with part 1 present, query (10,0) clears secondary
/// and sets primary. The base flag follows primary; part flags follow
/// primary (index 0) and secondary (index 1).
pub fn update_visibility(input: &Visibility, trace: &mut Trace) {
    if !input.root_given {
        let resolved = if input.source_is_thread { true } else { input.part_root };
        if !resolved {
            return;
        }
    }
    if !input.left_found || !input.right_found {
        return;
    }
    if input.query0 {
        ev(trace, "set-flags:left:right".into());
        ev(trace, "free-query-node".into());
        return;
    }
    ev(trace, "clear-flags:left:right".into());
    let mut primary = false;
    let mut secondary = true;
    if input.query1 {
        ev(trace, "free-query-node".into());
        primary = true;
    }
    if input.parts_found[1] && input.query10 {
        ev(trace, "free-query-node".into());
        secondary = false;
        primary = true;
    }
    if input.base_found {
        ev(trace, format!("base-flag:{}", primary));
    }
    for i in 0..2 {
        if input.parts_found[i] {
            let value = if i == 0 { primary } else { secondary };
            ev(trace, format!("part-flag:{}:{}", i, value));
        }
    }
}

// ---- 0054f680: inventory transfer ----

/// Without a4, the TLS bit is set saving its prior state for restore
/// at the end. Without a3, a passing ref predicate runs the ref call.
/// The inventory is fetched and primed. An actor with a process gets
/// its four zeroing setters. With a3: query the inventory entry; a hit
/// whose form type is 0x1E, in (0x27, 0x29], or 0x28 with flag 0x20 —
/// and which fails the ref's second predicate — is added back to the
/// ref; the entry is destroyed and freed either way. An actor with a
/// process gets the final call with 1.
pub fn transfer_inventory(
    a3: bool,
    a4: bool,
    tls_bit: bool,
    ref_pred: bool,
    has_actor_process: bool,
    entry: Option<(u8, bool, bool)>,
    trace: &mut Trace,
) {
    let saved = if !a4 {
        ev(trace, "tls-set".into());
        !tls_bit
    } else {
        true
    };
    if !a3 && ref_pred {
        ev(trace, "ref-call".into());
    }
    ev(trace, "prime-inventory".into());
    if has_actor_process {
        ev(trace, "process-zero-setters".into());
    }
    if a3 {
        if let Some((ty, flag20, pred2_ok)) = entry {
            let type_ok = ty == 0x1e || (ty > 0x27 && ty <= 0x29) || (ty == 0x28 && flag20);
            if type_ok && !pred2_ok {
                ev(trace, "add-back-to-ref".into());
            }
            ev(trace, "destroy-entry".into());
            ev(trace, "heap-free-entry".into());
        }
    }
    if !a4 {
        ev(trace, format!("tls-restore:{}", !saved));
    }
    if has_actor_process {
        ev(trace, "actor-call:1".into());
    }
}
