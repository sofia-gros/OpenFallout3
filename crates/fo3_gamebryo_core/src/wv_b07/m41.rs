//! m41: idle find, change-tracked apply, pair read.
use crate::common::*;

// ---- 00553d70: idle find through manager ----

/// Null source returns null. Derive the source's path; with a
/// non-empty path, look the array up in the map and try each item's
/// find (with the kind's list when a kind exists): the first non-null
/// result wins, except a result passing predicate A but not B is
/// discarded — and the loop breaks either way.
pub fn find_idle_via_manager(
    has_src: bool,
    path_empty: bool,
    items: &[Option<(bool, bool)>],
    trace: &mut Trace,
) -> bool {
    if !has_src {
        return false;
    }
    if path_empty {
        return false;
    }
    for item in items {
        if let Some((pred_a, pred_b)) = item {
            ev(trace, "try-item-find".into());
            if *pred_a && !*pred_b {
                return false;
            }
            return true;
        }
    }
    false
}

// ---- 00559a30: change-tracked apply ----

pub struct ChangeApply {
    pub value_now: f32,
    pub field1d4: f32,
    pub has_1cc: bool,
    pub has_194: bool,
    pub flags34_bit0: bool,
    pub bit25_new: bool,
    pub bit11_new: bool,
    pub bit24_new: bool,
}

/// Base apply first. `same` records whether field 1D4 equals the
/// current derived value. A newly-set bit 25 with field 1CC present
/// moves 1CC into 110, zeroes 1CC and sets changed = 0x1B. When same,
/// 1D4 re-reads the value. A newly-set bit 11 deletes field 194, sets
/// changed bit 8, zeroes 194 and destroys list 1BC. A newly-set bit 24
/// runs the sub-30 flags call (1, !bit0 of flags34, true) and ORs
/// 0x1B. Bit 8 of changed triggers the refresh call; any change
/// triggers the notify call with the mask.
pub fn apply_change_tracked(input: &ChangeApply, trace: &mut Trace) {
    ev(trace, "base-apply".into());
    let mut changed: u8 = 0;
    let same = input.field1d4 == input.value_now;
    if input.bit25_new && input.has_1cc {
        ev(trace, "move:1cc->110".into());
        changed = 0x1b;
    }
    if same {
        ev(trace, "reread:1d4".into());
    }
    if input.bit11_new {
        if input.has_194 {
            ev(trace, "delete:194".into());
        }
        changed |= 8;
        ev(trace, "zero:194".into());
        ev(trace, "destroy-list:1bc".into());
    }
    if input.bit24_new {
        ev(trace, format!("sub30-flags:1:{}:true", !input.flags34_bit0));
        changed |= 0x1b;
    }
    if changed & 8 != 0 {
        ev(trace, "refresh-call".into());
    }
    if changed != 0 {
        ev(trace, format!("notify-change:{}", changed));
    }
}

// ---- 00543a60: float pair read ----

/// The file size must be exactly 8. Read both words; byte-swap each
/// when the file is swapped; store them as the float pair.
pub fn read_float_pair(
    file_size: u32,
    raw: [u32; 2],
    swapped: bool,
    out: &mut [f32; 2],
) -> bool {
    if file_size != 8 {
        return false;
    }
    for i in 0..2 {
        let bits = if swapped { raw[i].swap_bytes() } else { raw[i] };
        out[i] = f32::from_bits(bits);
    }
    true
}
