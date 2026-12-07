// WV-D3 bundle B batch 2: five routines (0x007913c0, 0x00791440,
// 0x00791520, 0x007915b0, 0x007916d0).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};
use crate::wvd3_cq::list_remove;

pub const PROJ_CALL: u32 = 0x007c_7630;
pub const ITEM_UPDATE: u32 = 0x007e_aad0;
pub const ITEM_DTOR2: u32 = 0x007e_acc0;
pub const HEAP_FREE2: u32 = 0x0086_ba60;
pub const NODE_CLEAR: u32 = 0x006c_8220;
pub const READ_VALUE: u32 = 0x006e_0750;
pub const READ_COUNT: u32 = 0x006e_08a0;
pub const ENTRY_READ: u32 = 0x007e_a710;
pub const VERSION_S: u32 = 0xFFFF_0192;

/// 0x007913c0 - prune finished projectiles from the embedded
/// list (head node at +0x70): walk with a previous pointer;
/// stop at an empty node (neither item nor next). When the
/// item is a projectile (premise cast flag) whose call
/// (0x007c7630 with 0.0) passes, remove it from the head (the
/// shared remove); when the current node is not the previous
/// one, continue from the previous node's next; when it is
/// (the head), re-examine the head. Otherwise advance both.
pub fn und_7913c0(
    seam: Seam,
    nodes: &mut [Obj],
    items: &mut [Obj],
    is_projectile: &[bool],
    head: i64,
) {
    let mut prev = head;
    let mut cur = head;
    while cur != 0 {
        let item = nodes[(cur - 1) as usize].word(0x00) as i64;
        let next = nodes[(cur - 1) as usize].word(0x04) as i64;
        if item == 0 && next == 0 {
            break;
        }
        if item != 0
            && is_projectile[(item - 1) as usize]
            && seam_call(seam, PROJ_CALL, &mut items[(item - 1) as usize], &[0]) != 0
        {
            list_remove(nodes, head, item);
            if cur != prev {
                cur = nodes[(prev - 1) as usize].word(0x04) as i64;
            }
        } else {
            prev = cur;
            cur = nodes[(cur - 1) as usize].word(0x04) as i64;
        }
    }
}

/// 0x00791440 - update or remove links in five lists (head
/// words at +0x44): for each list, walk with a previous
/// pointer, stopping at a node with neither next nor item.
/// For each item: when either of its target words (+0x08,
/// +0x0c) is the target, remove the link (see below), destroy
/// the item (0x007eacc0) and free it (0x0086ba60); otherwise,
/// when the target is active (its virtual at byte offset
/// 0x100), update the item (0x007eaad0 with the target) and
/// advance. The link removal: with a previous node, remove
/// through it (the shared remove) and continue from its next;
/// else with a next node, the current node takes the next
/// node's item and next, the next node is cleared (0x006c8220)
/// and freed; else the current node's item is zeroed. The walk
/// then re-reads the current node, as written.
pub fn und_791440(
    seam: Seam,
    this: &Obj,
    heap: &mut Obj,
    nodes: &mut [Obj],
    items: &mut [Obj],
    targets: &mut [Obj],
    target: i64,
) {
    for li in 0..5usize {
        let mut previous = 0i64;
        let mut current = this.word(0x44 + 4 * li) as i64;
        while current != 0 {
            let next = nodes[(current - 1) as usize].word(0x04) as i64;
            let item = nodes[(current - 1) as usize].word(0x00) as i64;
            if next == 0 && item == 0 {
                break;
            }
            let remove = item != 0
                && (items[(item - 1) as usize].word(0x08) as i64 == target
                    || items[(item - 1) as usize].word(0x0c) as i64 == target);
            if item != 0 && !remove {
                if vdispatch(seam, &mut targets[(target - 1) as usize], 0x100, &[]) != 0 {
                    seam_call(seam, ITEM_UPDATE, &mut items[(item - 1) as usize], &[target]);
                }
                previous = current;
                current = next;
                continue;
            }
            if item == 0 {
                previous = current;
                current = next;
                continue;
            }
            // remove the link
            if previous != 0 {
                list_remove(nodes, previous, item);
                current = nodes[(previous - 1) as usize].word(0x04) as i64;
            } else if next != 0 {
                let n_item = nodes[(next - 1) as usize].word(0x00);
                let n_next = nodes[(next - 1) as usize].word(0x04);
                nodes[(current - 1) as usize].set_word(0x00, n_item);
                nodes[(current - 1) as usize].set_word(0x04, n_next);
                nodes[(next - 1) as usize].set_word(0x04, 0);
                seam_call(seam, NODE_CLEAR, &mut nodes[(next - 1) as usize], &[]);
                seam_call(seam, HEAP_FREE2, heap, &[next]);
            } else {
                nodes[(current - 1) as usize].set_word(0x00, 0);
            }
            seam_call(seam, ITEM_DTOR2, &mut items[(item - 1) as usize], &[]);
            seam_call(seam, HEAP_FREE2, heap, &[item]);
        }
    }
}

/// 0x00791520 - measure two embedded lists (head nodes at
/// +0x58 and +0x60): the size starts at 2; for each node with a
/// next or an item, when the item's virtual at byte offset 0xa0
/// passes, add its virtual at byte offset 0xa4 plus 1. (A node
/// with a next but no item would dereference null in the
/// original; it is skipped here.)
pub fn und_791520(seam: Seam, nodes: &[Obj], items: &mut [Obj], head1: i64, head2: i64) -> i64 {
    let mut size = 2i64;
    for head in [head1, head2] {
        let mut node = head;
        while node != 0 {
            let item = nodes[(node - 1) as usize].word(0x00) as i64;
            let next = nodes[(node - 1) as usize].word(0x04) as i64;
            if next == 0 && item == 0 {
                break;
            }
            if item != 0 && vdispatch(seam, &mut items[(item - 1) as usize], 0xa0, &[]) != 0 {
                size += vdispatch(seam, &mut items[(item - 1) as usize], 0xa4, &[]) + 1;
            }
            node = next;
        }
    }
    size
}

/// 0x007915b0 - serialise two embedded lists (head nodes at
/// +0x58 and +0x60; node data word at +0x00): write a two-byte
/// count placeholder to the premise output, then for each item
/// (stopping at a node with neither next nor data) whose test
/// virtual (byte offset 0xa0) passes: write its byte (virtual
/// at byte offset 0x9c), apply it (virtual at byte offset 0xac)
/// and count it. Finally store the count into the placeholder,
/// as written.
pub fn und_7915b0(
    seam: Seam,
    nodes: &[Obj],
    items: &mut [Obj],
    head1: i64,
    head2: i64,
    out: &mut Vec<u8>,
) {
    let mut count = 0i64;
    let slot = out.len();
    out.extend([0u8, 0u8]);
    for head in [head1, head2] {
        let mut node = head;
        while node != 0 {
            let item = nodes[(node - 1) as usize].word(0x00) as i64;
            let next = nodes[(node - 1) as usize].word(0x04) as i64;
            if next == 0 && item == 0 {
                break;
            }
            if item != 0 && vdispatch(seam, &mut items[(item - 1) as usize], 0xa0, &[]) != 0 {
                let b = vdispatch(seam, &mut items[(item - 1) as usize], 0x9c, &[]) as u8;
                out.push(b);
                vdispatch(seam, &mut items[(item - 1) as usize], 0xac, &[]);
                count += 1;
            }
            node = next;
        }
    }
    let bytes = (count as i16).to_le_bytes();
    out[slot] = bytes[0];
    out[slot + 1] = bytes[1];
}

/// 0x007916d0 - read the owner from a stream: read four bytes
/// into the word at +0x154 (0x006e0750), when the reader
/// version (modelled seam) is at least 18 also into +0x158,
/// then into +0x10358 and +0x1035c. For each of the five list
/// slots (head words at +0x44): read the count (0x006e08a0);
/// when it is positive, create the head node (premise fresh
/// node) and prepend that many entries (premise fresh entries,
/// each read through 0x007ea710): a prepend puts the entry into
/// an empty head, else a fresh node takes the old entry and
/// links after the head while the head takes the new entry.
pub fn und_7916d0(
    seam: Seam,
    this: &mut Obj,
    reader: &mut Obj,
    nodes: &mut [Obj],
    entries: &mut [Obj],
    mut next_node: i64,
    mut next_entry: i64,
) {
    let v = seam_call(seam, READ_VALUE, reader, &[4]);
    this.set_word(0x154, v as u32);
    if seam_call(seam, VERSION_S, reader, &[]) >= 18 {
        let v = seam_call(seam, READ_VALUE, reader, &[4]);
        this.set_word(0x158, v as u32);
    }
    let v = seam_call(seam, READ_VALUE, reader, &[4]);
    this.set_word(0x10358, v as u32);
    let v = seam_call(seam, READ_VALUE, reader, &[4]);
    this.set_word(0x1035c, v as u32);
    for li in 0..5usize {
        let count = seam_call(seam, READ_COUNT, reader, &[]);
        if count > 0 {
            let head = next_node;
            next_node += 1;
            nodes[(head - 1) as usize].set_word(0x00, 0);
            nodes[(head - 1) as usize].set_word(0x04, 0);
            this.set_word(0x44 + 4 * li, head as u32);
            let mut j = 0;
            while j < count {
                let entry = next_entry;
                next_entry += 1;
                seam_call(seam, ENTRY_READ, &mut entries[(entry - 1) as usize], &[0]);
                // prepend
                let old = nodes[(head - 1) as usize].word(0x00) as i64;
                if old == 0 && nodes[(head - 1) as usize].word(0x04) == 0 {
                    nodes[(head - 1) as usize].set_word(0x00, entry as u32);
                } else {
                    let nn = next_node;
                    next_node += 1;
                    nodes[(nn - 1) as usize].set_word(0x00, old as u32);
                    let old_next = nodes[(head - 1) as usize].word(0x04);
                    nodes[(nn - 1) as usize].set_word(0x04, old_next);
                    nodes[(head - 1) as usize].set_word(0x00, entry as u32);
                    nodes[(head - 1) as usize].set_word(0x04, nn as u32);
                }
                j += 1;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn b0_empty() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let nodes: Vec<Obj> = vec![Obj::new(None)];
        let mut items: Vec<Obj> = Vec::new();
        let mut out: Vec<u8> = Vec::new();
        und_7915b0(&mut seam, &nodes, &mut items, 1, 1, &mut out);
        assert_eq!(out, vec![0u8, 0u8]);
    }
}
