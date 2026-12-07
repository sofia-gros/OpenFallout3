// WV-D3 bundle B batch 5: six routines (0x00790670, 0x00790c60,
// 0x00791020, 0x00794210, 0x00794370, 0x00794620).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};
use crate::wvd3_cq::list_remove;

pub const TARGET_CHECK: u32 = 0x0078_d080;
pub const TARGET_CALL: u32 = 0x0055_12f0;
pub const HOLDER_CALL: u32 = 0x0040_dd80;
pub const STATE_CALL: u32 = 0x0076_6020;
pub const OWNER_REF_CALL: u32 = 0x006f_55f0;
pub const HELPER_CHECK: u32 = 0x0045_f3e0;
pub const MANAGER_CALL: u32 = 0x00ae_4250;
pub const JOB_SUBMIT: u32 = 0x00aa_a030;
pub const TASK_CALL: u32 = 0x006e_3c00;
pub const NODE_REMOVE_AFTER: u32 = 0x004c_25a0;
pub const NODE_REMOVE_HEAD: u32 = 0x008f_a360;
pub const IS_TYPE_S: u32 = 0xFFFF_019d;
pub const LIST_ADD_S: u32 = 0xFFFF_019e;

/// Membership test for the modelled pointer list.
fn list_contains(members: &[i64], v: i64) -> bool {
    members.contains(&v)
}

/// 0x00790670 - clear a key from the five lists (head words at
/// +0x44): walk each list; an entry (key word at +0x0c) matching
/// the key has its target chain walked (nodes exist while they
/// have a next or an item): for each target, when the manager
/// check (0x0078d080 with (target, entry)) fails, call the
/// target (0x005512f0 with (0x10, 0)); then remove the entry
/// from the list head and restart at the head. Other entries
/// advance.
pub fn und_790670(
    seam: Seam,
    this: &Obj,
    mgr: &mut Obj,
    nodes: &mut [Obj],
    entries: &mut [Obj],
    tnodes: &[Obj],
    targets: &mut [Obj],
    key: i64,
) {
    for li in 0..5usize {
        let head = this.word(0x44 + 4 * li) as i64;
        if head == 0 {
            continue;
        }
        let mut node = head;
        while node != 0 && nodes[(node - 1) as usize].word(0x00) != 0 {
            let entry = nodes[(node - 1) as usize].word(0x00) as i64;
            if entries[(entry - 1) as usize].word(0x0c) as i64 == key {
                let mut tn = entries[(entry - 1) as usize].word(0x38) as i64;
                while tn != 0 {
                    let t_item = tnodes[(tn - 1) as usize].word(0x00) as i64;
                    let t_next = tnodes[(tn - 1) as usize].word(0x04) as i64;
                    if t_next == 0 && t_item == 0 {
                        break;
                    }
                    if t_item != 0
                        && seam_call(seam, TARGET_CHECK, mgr, &[t_item, entry]) == 0
                    {
                        seam_call(seam, TARGET_CALL, &mut targets[(t_item - 1) as usize], &[0x10, 0]);
                    }
                    tn = t_next;
                }
                list_remove(nodes, head, entry);
                node = head;
            } else {
                node = nodes[(node - 1) as usize].word(0x04) as i64;
            }
        }
    }
}

/// 0x00790c60 - collect the reference's group recursively: the
/// group comes from the holder call (0x0040dd80 on the
/// reference; the group id is a premise). Walk the group's
/// member list (nodes exist while they have a next or an item):
/// a member not yet in the list is added at the head (modelled)
/// and recursed into. Then scan the reference array (premise):
/// an active other reference (virtual at byte offset 0x100)
/// whose state call (0x00766020) yields a state with type word
/// (+0x00) 2 or 7 and whose owner call (0x006f55f0) returns
/// this reference is appended (modelled add) when missing, and
/// recursed into.
#[allow(clippy::too_many_arguments)]
pub fn und_790c60(
    seam: Seam,
    refs: &mut [Obj],
    states: &mut [Obj],
    group_nodes: &[Obj],
    groups: &[Obj],
    members: &mut Vec<i64>,
    array: &[i64],
    ref_id: i64,
    group_of: &[i64],
) {
    let group = seam_call(seam, HOLDER_CALL, &mut refs[(ref_id - 1) as usize], &[]);
    let _ = group_of;
    if group != 0 {
        let mut node = groups[(group - 1) as usize].word(0x00) as i64;
        while node != 0 {
            let item = group_nodes[(node - 1) as usize].word(0x00) as i64;
            let next = group_nodes[(node - 1) as usize].word(0x04) as i64;
            if next == 0 && item == 0 {
                break;
            }
            if item != 0 && !list_contains(members, item) {
                members.insert(0, item);
                und_790c60(seam, refs, states, group_nodes, groups, members, array, item, group_of);
            }
            node = next;
        }
    }
    for &other in array {
        if other == 0 {
            continue;
        }
        if vdispatch(seam, &mut refs[(other - 1) as usize], 0x100, &[]) == 0 {
            continue;
        }
        let state = seam_call(seam, STATE_CALL, &mut refs[(other - 1) as usize], &[]);
        if state == 0 {
            continue;
        }
        let ty = states[(state - 1) as usize].word(0x00) as i64;
        if ty != 2 && ty != 7 {
            continue;
        }
        if seam_call(seam, OWNER_REF_CALL, &mut refs[(other - 1) as usize], &[]) != ref_id {
            continue;
        }
        if !list_contains(members, other) {
            seam_call(seam, LIST_ADD_S, &mut refs[(other - 1) as usize], &[other]);
            members.push(other);
            und_790c60(seam, refs, states, group_nodes, groups, members, array, other, group_of);
        }
    }
}

/// 0x00791020 - mark matching items in the embedded list (head
/// node premise): when the list is empty, return. Walk all
/// nodes: an item of the target type (modelled RTTI seam) whose
/// key word (+0x1c) equals the key is updated (virtual at byte
/// offset 0x00) and marked (byte at +0x24 set).
pub fn und_791020(
    seam: Seam,
    nodes: &[Obj],
    items: &mut [Obj],
    head: i64,
    key: i64,
) {
    let h = &nodes[(head - 1) as usize];
    if h.word(0x04) == 0 && h.word(0x00) == 0 {
        return;
    }
    let mut node = head;
    while node != 0 {
        let item = nodes[(node - 1) as usize].word(0x00) as i64;
        if item != 0
            && seam_call(seam, IS_TYPE_S, &mut items[(item - 1) as usize], &[]) != 0
            && items[(item - 1) as usize].word(0x1c) as i64 == key
        {
            vdispatch(seam, &mut items[(item - 1) as usize], 0x00, &[]);
            items[(item - 1) as usize].set_byte(0x24, 1);
        }
        node = nodes[(node - 1) as usize].word(0x04) as i64;
    }
}

/// 0x00794210 - process a range of the actor array (premise
/// start/end indices and array): a special actor (virtual at
/// byte offset 0x100) with a helper (virtual at byte offset
/// 0x1e4) - when deferring (premise flag), the helper is queued
/// locally and counts as enabled; otherwise its check
/// (0x0045f3e0) decides. A flagged actor (byte at +0x142) that
/// is enabled is registered with the manager (0x00ae4250 with
/// (its object from the virtual at byte offset 0x1d0, 0)) and
/// unflagged. Queued helpers are submitted as one job (modelled
/// on the queue object: 0x00aaa030 with the callback id
/// 0x0078e990 and the count).
pub fn und_794210(
    seam: Seam,
    queue: &mut Obj,
    mgr: &mut Obj,
    actors: &mut [Obj],
    helpers: &mut [Obj],
    array: &[i64],
    start: i64,
    end: i64,
    defer: bool,
) {
    let number = end - start;
    if number == 0 {
        return;
    }
    let mut queued: Vec<i64> = Vec::new();
    let mut i = start;
    while i < end {
        let a = array[i as usize];
        i += 1;
        if a == 0 {
            continue;
        }
        if vdispatch(seam, &mut actors[(a - 1) as usize], 0x100, &[]) == 0 {
            continue;
        }
        let helper = vdispatch(seam, &mut actors[(a - 1) as usize], 0x1e4, &[]);
        if helper == 0 {
            continue;
        }
        let mut enabled = true;
        if defer {
            queued.push(helper);
        } else {
            enabled = seam_call(seam, HELPER_CHECK, &mut helpers[(helper - 1) as usize], &[]) != 0;
        }
        if actors[(a - 1) as usize].byte(0x142) != 0 && enabled {
            let obj = vdispatch(seam, &mut actors[(a - 1) as usize], 0x1d0, &[]);
            seam_call(seam, MANAGER_CALL, mgr, &[obj, 0]);
            actors[(a - 1) as usize].set_byte(0x142, 0);
        }
    }
    if !queued.is_empty() {
        seam_call(seam, JOB_SUBMIT, queue, &[0x0078_e990, queued.len() as i64]);
    }
}

/// 0x00794370 - process a range of the actor array (premise
/// start/end and array): skip actors failing the ready check
/// (virtual at byte offset 0x100) or the scene check (virtual
/// at byte offset 0x1d0), actors with flags (word at +0x08) bit
/// 5 or bit 11 set, and actors without a base form (word at
/// +0x3c) of kind 6 (byte at +0x26) or the eligible byte
/// (+0xb4). When deferring (premise flag), queue the actor;
/// otherwise process it now (virtual at byte offset 0x350).
/// Queued actors are submitted as one job (0x00aaa030 with the
/// callback id 0x0078e9b0 and the count).
pub fn und_794370(
    seam: Seam,
    queue: &mut Obj,
    actors: &mut [Obj],
    forms: &[Obj],
    array: &[i64],
    start: i64,
    end: i64,
    defer: bool,
) {
    let count = end - start;
    if count == 0 {
        return;
    }
    let mut queued: Vec<i64> = Vec::new();
    let mut i = start;
    while i < end {
        let a = array[i as usize];
        i += 1;
        if a == 0 {
            continue;
        }
        if vdispatch(seam, &mut actors[(a - 1) as usize], 0x100, &[]) == 0 {
            continue;
        }
        if vdispatch(seam, &mut actors[(a - 1) as usize], 0x1d0, &[]) == 0 {
            continue;
        }
        let flags = actors[(a - 1) as usize].word(0x08);
        if (flags >> 5) & 1 != 0 {
            continue;
        }
        if (flags >> 11) & 1 != 0 {
            continue;
        }
        let base = actors[(a - 1) as usize].word(0x3c) as i64;
        if base == 0 || forms[(base - 1) as usize].byte(0x26) != 6 {
            continue;
        }
        if actors[(a - 1) as usize].byte(0xb4) == 0 {
            continue;
        }
        if defer {
            queued.push(a);
        } else {
            vdispatch(seam, &mut actors[(a - 1) as usize], 0x350, &[]);
        }
    }
    if !queued.is_empty() {
        seam_call(seam, JOB_SUBMIT, queue, &[0x0078_e9b0, queued.len() as i64]);
    }
}

/// 0x00794620 - remove tasks by key from the queue (head node
/// premise): with a zero key or an empty queue, return. Walk
/// with a previous pointer: stop at an empty node (no item and
/// no next). An item of type 2 (virtual at byte offset 0x94)
/// that is a particle (premise cast flag) with a matching key
/// (word at +0x20): set its owner's flags word (+0x00) bit 0
/// (owner word at +0x18), zero its word at +0x0c, run the task
/// call (0x006e3c00 with the item), then remove the node - via
/// the previous node (0x004c25a0, and the walk continues at the
/// previous node's next) or, at the head, via the head removal
/// (0x008fa360, modelled by the shared remove) - and continue
/// without advancing the previous pointer. Other nodes advance
/// both pointers.
pub fn und_794620(
    seam: Seam,
    nodes: &mut [Obj],
    items: &mut [Obj],
    owners: &mut [Obj],
    head: i64,
    key: i64,
    cast_ok: &[bool],
) {
    if key == 0 {
        return;
    }
    let h = &nodes[(head - 1) as usize];
    if h.word(0x04) == 0 && h.word(0x00) == 0 {
        return;
    }
    let mut prev = 0i64;
    let mut cur = head;
    while cur != 0 {
        let item = nodes[(cur - 1) as usize].word(0x00) as i64;
        let next = nodes[(cur - 1) as usize].word(0x04) as i64;
        if next == 0 && item == 0 {
            break;
        }
        let mut removed = false;
        if item != 0 && vdispatch(seam, &mut items[(item - 1) as usize], 0x94, &[]) == 2 {
            if cast_ok[(item - 1) as usize] && items[(item - 1) as usize].word(0x20) as i64 == key {
                let owner = items[(item - 1) as usize].word(0x18) as i64;
                if owner != 0 {
                    let f = owners[(owner - 1) as usize].word(0x00);
                    owners[(owner - 1) as usize].set_word(0x00, f | 1);
                }
                items[(item - 1) as usize].set_word(0x0c, 0);
                seam_call(seam, TASK_CALL, &mut items[(item - 1) as usize], &[item]);
                if prev != 0 {
                    seam_call(seam, NODE_REMOVE_AFTER, &mut nodes[(prev - 1) as usize], &[item]);
                    let pn = nodes[(prev - 1) as usize].word(0x04) as i64;
                    cur = pn;
                } else {
                    seam_call(seam, NODE_REMOVE_HEAD, &mut nodes[(cur - 1) as usize], &[]);
                    list_remove(nodes, head, item);
                    cur = head;
                }
                removed = true;
            }
        }
        if removed {
            continue;
        }
        prev = cur;
        cur = next;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn q620_zero_key() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut nodes: Vec<Obj> = Vec::new();
        let mut items: Vec<Obj> = Vec::new();
        let mut owners: Vec<Obj> = Vec::new();
        und_794620(&mut seam, &mut nodes, &mut items, &mut owners, 1, 0, &[]);
    }
}
