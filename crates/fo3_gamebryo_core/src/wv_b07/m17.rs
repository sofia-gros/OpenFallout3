//! m17: group clearing, quest apply, copies and symmetry fixes.
use crate::common::*;

// ---- 00554a50: owner group clear ----

/// Iterate the bucket map: for each group, release every element of
/// its first array then its second (slot-10 call with true), clear its
/// twelve lists, run its cleanup, and free it. Afterwards release this
/// owner's own elements, null each pointer, zero count and grow, and
/// run the final member call.
pub fn clear_owner_groups(
    groups: &[(usize, usize, usize)],
    own_elements: usize,
    trace: &mut Trace,
) {
    for (gi, (a, b, _)) in groups.iter().enumerate() {
        for i in 0..*a {
            ev(trace, format!("release:g{}:a:{}", gi, i));
        }
        for i in 0..*b {
            ev(trace, format!("release:g{}:b:{}", gi, i));
        }
        ev(trace, format!("clear-lists:{}", gi));
        ev(trace, format!("group-cleanup:{}", gi));
        ev(trace, format!("heap-free-group:{}", gi));
    }
    for i in 0..own_elements {
        ev(trace, format!("release:own:{}", i));
    }
    ev(trace, "zero-count-grow".into());
    ev(trace, "final-call".into());
}

// ---- 0055d410: quest flag apply ----

/// Base apply first. With the sign flag: every stage is marked not
/// done and every item's log date is detached (pointer nulled first),
/// saved and freed; the enabled byte clears after the walk. With flag
/// 0x40000000 and present script locals, the locals init runs.
pub fn apply_quest_flags(
    flags: u32,
    stages: &[Vec<bool>],
    has_locals: bool,
    enabled: &mut bool,
    trace: &mut Trace,
) {
    ev(trace, format!("base-apply:{}", flags));
    if flags & 0x8000_0000 != 0 {
        for (si, items) in stages.iter().enumerate() {
            ev(trace, format!("stage-not-done:{}", si));
            for (ii, has_date) in items.iter().enumerate() {
                if *has_date {
                    ev(trace, format!("detach-date:{}:{}", si, ii));
                    ev(trace, format!("save-date:{}:{}", si, ii));
                    ev(trace, format!("heap-free-date:{}:{}", si, ii));
                }
            }
        }
        *enabled = false;
    }
    if flags & 0x4000_0000 != 0 && has_locals {
        ev(trace, "init-locals".into());
    }
}

// ---- 00552070: face-gen copy ----

/// Cast the form to the marker type; failure returns. Base load, copy
/// field 34, drain this object's own list, then walk the source list
/// to its terminal node, deep-copying each entry (name, description,
/// texture) and appending at the tail.
pub fn copy_face_gen(
    cast_ok: bool,
    source_field34: i32,
    source_entries: usize,
    own_field34: &mut i32,
    trace: &mut Trace,
) {
    if !cast_ok {
        return;
    }
    ev(trace, "base-load".into());
    *own_field34 = source_field34;
    ev(trace, "drain-own-list".into());
    for i in 0..source_entries {
        ev(trace, format!("copy-entry:{}", i));
        ev(trace, format!("append-tail:{}", i));
    }
}

// ---- 0055e560: guarded apply with error capture ----

/// The part apply runs first (its address is always non-null). Then
/// the TLS error dance: save the TLS error, bump the global counter
/// (clamped at 0 when negative), zero the TLS error, run the sub
/// apply, decrement and clamp again, read and restore the TLS error.
/// A captured error logs with the flag byte, context name and id.
/// Finally the stored form resolves like the sibling routines.
pub fn guarded_apply(
    sub_error: i32,
    flag_byte: u8,
    stored_form: Option<u32>,
    resolved_ok: bool,
    counter: &mut i32,
    trace: &mut Trace,
) {
    ev(trace, "part-apply".into());
    ev(trace, "save-tls-error".into());
    ev(trace, "inc-counter".into());
    *counter += 1;
    if *counter < 0 {
        *counter = 0;
        ev(trace, "clamp-counter".into());
    }
    ev(trace, "zero-tls-error".into());
    ev(trace, "sub-apply".into());
    ev(trace, "dec-counter".into());
    *counter -= 1;
    if *counter < 0 {
        *counter = 0;
        ev(trace, "clamp-counter".into());
    }
    ev(trace, "restore-tls-error".into());
    if sub_error != 0 {
        ev(trace, format!("log-apply-error:{}", flag_byte));
    }
    ev(trace, "cast-context".into());
    if stored_form.is_some() {
        ev(trace, "resolve-form".into());
        if !resolved_ok {
            ev(trace, "log-form-unresolved".into());
        }
    }
}

// ---- 005519a0: faction reaction symmetry fix ----

pub struct RelationIn {
    pub target: usize,
    pub target_type: u8,
    pub reaction: i32,
    pub reverse_reaction: i32,
}

/// Walk every faction's relations: a relation whose target is a
/// faction (type 8) with reaction 3 or 2 checks the reverse reaction;
/// when the reverse is neither 2 nor 3, log the asymmetry, set the
/// reverse reaction to 3, and set flags 4 on the target.
pub fn fix_reaction_symmetry(factions: &[Vec<RelationIn>], trace: &mut Trace) {
    for (fi, relations) in factions.iter().enumerate() {
        for rel in relations {
            if rel.target_type == 8 && (rel.reaction == 3 || rel.reaction == 2) {
                if rel.reverse_reaction != 2 && rel.reverse_reaction != 3 {
                    ev(trace, format!("log:reaction-asymmetry:{}:{}", fi, rel.target));
                    ev(trace, format!("set-reaction:{}:{}:3", rel.target, fi));
                    ev(trace, format!("set-flags:{}:4", rel.target));
                }
            }
        }
    }
}

// ---- 0055daa0: tagged flag lookup ----

/// Walk the links to the terminal: each item is asked for the object
/// matching the object's tag byte; pointer equality with the object
/// returns that item's flag byte. No match returns 0.
pub fn lookup_tagged_flag(links: &[Option<(bool, u8)>], trace: &mut Trace) -> u8 {
    for link in links {
        let (matches, flag) = match link {
            None => break,
            Some(p) => *p,
        };
        let _ = trace;
        if matches {
            return flag;
        }
    }
    0
}
