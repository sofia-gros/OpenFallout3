//! m20: conditional read blob, owned replacement, map refresh, idle unlink/clone.
use crate::common::*;

// ---- 005555f0: owner apply (read side) with conditional blob ----

/// Base apply with flags and the argument; with flag 0x200 the member
/// at 0x114 is read as a 14-byte blob.
pub fn apply_read_with_blob(flags: u32, trace: &mut Trace) {
    ev(trace, format!("base-apply-arg:{}", flags));
    if flags & 0x200 != 0 {
        ev(trace, "read-blob:0x114:14".into());
    }
}

// ---- 0054ded0: owned item replacement ----

/// Owning state (flag bit 8): only a non-null replacement acts — the
/// old item is destroyed and freed, the flags call (0x100, 0, 1) runs,
/// then the replacement is stored. Non-owning state stores the
/// replacement directly, even null.
pub fn replace_owned_item(
    owns: bool,
    current: &mut Option<u32>,
    replacement: Option<u32>,
    trace: &mut Trace,
) {
    if owns {
        if replacement.is_some() {
            if let Some(old) = *current {
                ev(trace, format!("destroy-item:{}", old));
                ev(trace, format!("heap-free-item:{}", old));
            }
            ev(trace, "flags-call:0x100:0:1".into());
            *current = replacement;
        }
    } else {
        *current = replacement;
    }
}

// ---- 005543b0: map value refresh ----

/// Iterate the map: for each value, drain its twelve lists (freeing
/// each node's data, deleting each head, nulling the slot), then
/// re-attach the value with the loader's fresh load for its key.
pub fn refresh_map_values(values: &[Vec<bool>], trace: &mut Trace) {
    for (vi, lists) in values.iter().enumerate() {
        for (li, present) in lists.iter().enumerate() {
            if *present {
                ev(trace, format!("drain-list:{}:{}", vi, li));
            }
        }
        ev(trace, format!("reattach-value:{}", vi));
    }
}

// ---- 00552d40: idle unlink ----

pub struct IdleUnlink {
    pub flags38: u8,
    pub has_parent: bool,
    pub list_found: bool,
    pub index: i32,
    pub next_has_flag: bool,
    pub next_exists: bool,
    pub own_prev: Option<u32>,
    pub prev_form_id: u32,
}

/// Flag 0x40 set: take the manager's second list, remove this idle at
/// its index when found, compact, clear the flag, and return. Otherwise
/// the list is the parent's children or the manager's first list; on a
/// found index: erase-at, compact, clear the parent, then fix the
/// successor's previous pointer — to this idle's previous when the
/// successor has its flag, else to the previous idle's form id (or
/// null) — and clear this idle's previous.
pub fn unlink_idle(input: &IdleUnlink, flags38: &mut u8, trace: &mut Trace) {
    if input.flags38 & 0x40 != 0 {
        if input.index != -1 {
            ev(trace, format!("remove-at:{}", input.index));
            ev(trace, "compact-list".into());
        }
        *flags38 = input.flags38 & !0x40;
        return;
    }
    if !input.list_found {
        return;
    }
    if input.index == -1 {
        return;
    }
    ev(trace, format!("erase-at:{}", input.index));
    ev(trace, "compact-list".into());
    ev(trace, "clear-parent".into());
    if input.next_exists {
        let new_prev = if input.next_has_flag {
            input.own_prev
        } else {
            input.own_prev.map(|_| input.prev_form_id)
        };
        ev(trace, format!("fix-successor-prev:{:?}", new_prev));
        ev(trace, "clear-own-prev".into());
    }
}

// ---- 005535e0: idle form clone ----

/// Clone the base form and cast it. Parent and previous are remapped
/// through the process map (a hit with a non-null mapping wins, else
/// the original). With children: compact the source array, reserve the
/// clone's array to its size, and clone each child through its vtable
/// clone slot, setting it at the same index.
pub fn clone_idle_form(
    parent_map: Option<Option<u32>>,
    previous_map: Option<Option<u32>>,
    orig_parent: Option<u32>,
    orig_previous: Option<u32>,
    children: Option<usize>,
    trace: &mut Trace,
) -> (Option<u32>, Option<u32>) {
    ev(trace, "clone-base".into());
    let parent = match parent_map {
        Some(Some(mapped)) => Some(mapped),
        _ => orig_parent,
    };
    let previous = match previous_map {
        Some(Some(mapped)) => Some(mapped),
        _ => orig_previous,
    };
    if let Some(count) = children {
        ev(trace, "compact-source".into());
        ev(trace, format!("reserve-children:{}", count));
        for i in 0..count {
            ev(trace, format!("clone-child:{}", i));
        }
    }
    (parent, previous)
}
