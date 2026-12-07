//! m28: owner reset with notifications, perk difference, idle search, face reset.
use crate::common::*;

// ---- 0055cac0: owner reset ----

/// For every bucket: mark inactive and release each entry's resource
/// (detach, save call, heap free). The owner active flag clears; every
/// item gets its call with 0. An existing cache is destroyed, freed
/// and replaced from the source. The global refresh call runs. Flag
/// bit 0x10 sets bit 1, else clears it. Notify(2); bit 2 clears with
/// another Notify(2) and the (0, -1) call; bit 0x40 clears with
/// Notify(2); bit 0x20 always clears last.
pub fn reset_owner_full(
    buckets: &[Vec<bool>],
    item_count: usize,
    has_cache: bool,
    flags: &mut u8,
    trace: &mut Trace,
) {
    for (bi, entries) in buckets.iter().enumerate() {
        ev(trace, format!("bucket-inactive:{}", bi));
        for (ei, has_resource) in entries.iter().enumerate() {
            if *has_resource {
                ev(trace, format!("release-resource:{}:{}", bi, ei));
            }
        }
    }
    ev(trace, "clear-active".into());
    for i in 0..item_count {
        ev(trace, format!("item-call0:{}", i));
    }
    if has_cache {
        ev(trace, "destroy-cache".into());
        ev(trace, "heap-free-cache".into());
        ev(trace, "new-cache".into());
    }
    ev(trace, "global-refresh".into());
    if *flags & 0x10 != 0 {
        *flags |= 1;
    } else {
        *flags &= !1;
    }
    ev(trace, "notify:2".into());
    if *flags & 2 != 0 {
        *flags &= !2;
        ev(trace, "notify:2".into());
        ev(trace, "call:0:-1".into());
    }
    if *flags & 0x40 != 0 {
        *flags &= !0x40;
        ev(trace, "notify:2".into());
    }
    *flags &= !0x20;
}

// ---- 00547010: perk difference ----

pub struct PerkView {
    pub playable: u8,
    pub trait_: u8,
    pub min_level: u8,
    pub num_ranks: u8,
    pub hidden: u8,
}

/// Cast failure returns 1. Byte compares run playable, trait, min
/// level, ranks, hidden — before the base comparison; then conditions;
/// then entry counts; then the pairwise entry walk where a one-sided
/// null differs (both null passes) and present pairs use the virtual
/// compare. Returns 1/0.
pub fn perk_differs(
    own: &PerkView,
    cast: Option<(&PerkView, bool, bool, Vec<(bool, bool, bool)>, u32, u32)>,
) -> u8 {
    let (other, base_differs, conditions_differ, pairs, own_count, other_count) = match cast {
        None => return 1,
        Some(p) => p,
    };
    if own.playable != other.playable {
        return 1;
    }
    if own.trait_ != other.trait_ {
        return 1;
    }
    if own.min_level != other.min_level {
        return 1;
    }
    if own.num_ranks != other.num_ranks {
        return 1;
    }
    if own.hidden != other.hidden {
        return 1;
    }
    if base_differs {
        return 1;
    }
    if conditions_differ {
        return 1;
    }
    if own_count != other_count {
        return 1;
    }
    for (own_present, other_present, compare_differs) in &pairs {
        let differs = match (own_present, other_present) {
            (true, false) => return 1,
            (false, true) => true,
            (true, true) => *compare_differs,
            (false, false) => false,
        };
        if differs {
            return 1;
        }
    }
    0
}

// ---- 00552b80: idle search (recursive) ----

/// When not disabled and the condition passes: a KF file makes self
/// the result only when no list entry already owns it; otherwise flag
/// 0x80 makes self the result. Children are then searched in order
/// (recursively) and the first hit replaces the result.
pub fn find_idle(
    disabled: bool,
    condition_ok: bool,
    is_kf: bool,
    flag80: bool,
    list_has_self: bool,
    child_hits: &[bool],
) -> bool {
    if disabled || !condition_ok {
        return false;
    }
    let mut result = false;
    if is_kf {
        if !list_has_self {
            result = true;
        }
    } else if flag80 {
        result = true;
    }
    for hit in child_hits {
        if *hit {
            result = true;
            break;
        }
    }
    result
}

// ---- 00557fd0: NPC face-data reset ----

/// Zero weight, glyph extent, hair, hair length and eyes. When the
/// save manager predicate fails, the three face smart pointers clear.
/// Race word becomes 255; class and combat style clear; hair colour
/// becomes 0x19324B; the offset pointer clears; the global copy fills
/// the offset coordinates; data-bearing matrices clear; the fourteen
/// skills become 5 with zero offsets; impact material 6; race and
/// template clear; the flags call (0x200, 0, 0) runs; health is 50.
pub fn reset_face_data(save_mgr_ok: bool, matrix_has_data: [bool; 4], trace: &mut Trace) {
    ev(trace, "zero-weight-glyph-hair-eyes".into());
    if !save_mgr_ok {
        ev(trace, "clear-face-pointers".into());
    }
    ev(trace, "last-race:255".into());
    ev(trace, "hair-color:0x19324b".into());
    ev(trace, "copy-offset-coords".into());
    for (i, has) in matrix_has_data.iter().enumerate() {
        if *has {
            ev(trace, format!("clear-matrix:{}", i));
        }
    }
    ev(trace, "skills:5:offsets:0".into());
    ev(trace, "impact-material:6".into());
    ev(trace, "flags-call:0x200:0:0".into());
    ev(trace, "health:50".into());
}
