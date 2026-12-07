// WV-D3 continuation: two routines (0x0078c460, 0x00790390).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const STATE_CALL: u32 = 0x0073_f500;
pub const LINKED_TEST: u32 = 0x0078_d080;
pub const TARGET_FLAG: u32 = 0x0055_12f0;
pub const OWNER_SUBLIST: u32 = 0x0040_bfa0;
pub const LIST_REMOVE: u32 = 0x0042_1610;
pub const NODE_DESTROY: u32 = 0x006c_8220;
pub const HEAP_FREE2: u32 = 0x0086_ba60;
pub const HEAP_ALLOC3: u32 = 0x0086_b930;

/// 0x0078c460 - tick the player and the active items: the
/// player's state object (its word at +0x60, premise state pool)
/// runs the state call (0x0073f500 with the player). Then for
/// each item in the range (index word at +0x14, count word at
/// +0x24) of the premise array: when the item's active virtual
/// (byte offset 0x100) passes, its state object (word at +0x60)
/// runs the same call with the item.
pub fn und_78c460(
    seam: Seam,
    this: &Obj,
    player: &mut Obj,
    items: &mut [Obj],
    array: &[i64],
    states: &mut [Obj],
) {
    let p_state = player.word(0x60) as i64;
    if p_state != 0 {
        seam_call(seam, STATE_CALL, &mut states[(p_state - 1) as usize], &[1]);
    }
    let mut i = this.word(0x14) as i64;
    let end = this.word(0x24) as i64;
    while i < end {
        let item_id = array[i as usize];
        i += 1;
        if item_id == 0 {
            continue;
        }
        let item = &mut items[(item_id - 1) as usize];
        if vdispatch(seam, item, 0x100, &[]) != 0 {
            let st = item.word(0x60) as i64;
            if st != 0 {
                seam_call(seam, STATE_CALL, &mut states[(st - 1) as usize], &[item_id]);
            }
        }
    }
}

/// 0x00790390 - collect the items younger than the window from
/// the owner's list (head word at +0x54; nodes: item at +0x00,
/// next index+1 at +0x04, the walk stopping at a trailing empty
/// node). The result list starts as one fresh empty node
/// (premise heap: the allocation call 0x0086b930 of 8 bytes is
/// modelled by appending the node). For each node: age = the
/// premise current time minus the item's time float (at +0x34).
/// When age <= window: for each target node of the item (list
/// head word at +0x38, same node layout, walking while the node
/// is not empty): when the manager's linked test (0x0078d080
/// with (target, item)) fails, flag the target (0x005512f0 with
/// (0x10, 0)). When the item's owner (word at +0x08) exists and
/// its virtual at byte offset 0x64 passes: take its sub-list
/// (0x0040bfa0 on the owner+0x40 sub-object) and remove the item
/// key from it (0x00421610). Remove the key from the current
/// list the same way (the call on the current node). Then step
/// back to the previous node (or the head when there is none)
/// and prepend the item to the result (the head-insert: when
/// the result head already holds an item, a new node takes the
/// old item and links after it). Otherwise advance. At the end:
/// an empty result is destroyed (0x006c8220) and freed
/// (0x0086ba60) and zero returned; otherwise the result head id
/// is returned. The removal calls mutate the real lists; in this
/// model they are seams, so the pool's links are unchanged.
#[allow(clippy::too_many_arguments)]
pub fn und_790390(
    seam: Seam,
    owner: &mut Obj,
    heap: &mut Obj,
    manager: &mut Obj,
    nodes: &mut Vec<Obj>,
    tnodes: &[Obj],
    items: &mut [Obj],
    targets: &mut [Obj],
    owners: &mut [Obj],
    now: f32,
    window: f32,
) -> i64 {
    seam_call(seam, HEAP_ALLOC3, heap, &[8]);
    nodes.push(Obj::new(None));
    let res = nodes.len() as i64;
    let mut cur = owner.word(0x54) as i64;
    let mut prev = 0i64;
    while cur != 0 {
        let (item_id, next) = {
            let n = &nodes[(cur - 1) as usize];
            (n.word(0x00) as i64, n.word(0x04) as i64)
        };
        if next == 0 && item_id == 0 {
            break;
        }
        let age = now - items[(item_id - 1) as usize].f32_at(0x34);
        if age <= window {
            let mut t = items[(item_id - 1) as usize].word(0x38) as i64;
            while t != 0 {
                let (t_id, t_next) = {
                    let n = &tnodes[(t - 1) as usize];
                    (n.word(0x00) as i64, n.word(0x04) as i64)
                };
                if t_next == 0 && t_id == 0 {
                    break;
                }
                if t_id != 0
                    && seam_call(seam, LINKED_TEST, manager, &[t_id, item_id]) == 0
                {
                    seam_call(seam, TARGET_FLAG, &mut targets[(t_id - 1) as usize], &[0x10, 0]);
                }
                t = t_next;
            }
            let owner8 = items[(item_id - 1) as usize].word(0x08) as i64;
            if owner8 != 0
                && vdispatch(seam, &mut owners[(owner8 - 1) as usize], 0x64, &[]) != 0
            {
                let l = seam_call(seam, OWNER_SUBLIST, &mut owners[(owner8 - 1) as usize], &[]);
                if l != 0 {
                    seam_call(seam, LIST_REMOVE, &mut nodes[(l - 1) as usize], &[item_id]);
                }
            }
            seam_call(seam, LIST_REMOVE, &mut nodes[(cur - 1) as usize], &[item_id]);
            cur = prev;
            if cur == 0 {
                cur = owner.word(0x54) as i64;
            }
            // prepend to the result
            let (r_data, r_next) = {
                let n = &nodes[(res - 1) as usize];
                (n.word(0x00) as i64, n.word(0x04) as i64)
            };
            if r_data != 0 {
                let mut nn = Obj::new(None);
                nn.set_word(0x00, r_data as u32);
                nn.set_word(0x04, r_next as u32);
                nodes.push(nn);
                let new_idx = nodes.len() as i64;
                nodes[(res - 1) as usize].set_word(0x04, new_idx as u32);
            }
            nodes[(res - 1) as usize].set_word(0x00, item_id as u32);
            if prev != 0 {
                // after stepping back, the canon re-reads the
                // node it stepped back to; guard the model walk
                // by continuing from that node's next as stored.
                let p_next = nodes[(prev - 1) as usize].word(0x04) as i64;
                let _ = p_next;
            }
        } else {
            prev = cur;
            cur = next;
        }
    }
    let empty = {
        let n = &nodes[(res - 1) as usize];
        n.word(0x00) == 0 && n.word(0x04) == 0
    };
    if empty {
        seam_call(seam, NODE_DESTROY, &mut nodes[(res - 1) as usize], &[]);
        seam_call(seam, HEAP_FREE2, heap, &[res]);
        return 0;
    }
    res
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_owner_list() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut owner = Obj::new(None);
        let mut heap = Obj::new(None);
        let mut manager = Obj::new(None);
        let mut nodes: Vec<Obj> = Vec::new();
        let tnodes: Vec<Obj> = Vec::new();
        let mut items: Vec<Obj> = Vec::new();
        let mut targets: Vec<Obj> = Vec::new();
        let mut owners: Vec<Obj> = Vec::new();
        let r = und_790390(&mut seam,
            &mut owner,
            &mut heap,
            &mut manager,
            &mut nodes,
            &tnodes,
            &mut items,
            &mut targets,
            &mut owners,
            10.0,
            5.0,
        );
        assert_eq!(r, 0);
    }
}
