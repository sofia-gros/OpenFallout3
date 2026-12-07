// WV-D3 bundle A continued: small constructors, table and list rows
// (0x00567xxx-0x00569xxx).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const HEAP_FREE: u32 = 0x0086_ba60;
/// Zone entry cleanup run by its destructor.
pub const ZONE_CLEANUP: u32 = 0x0056_7f20;
/// Named seam: the member initialisation called by 0x00569250 (its
/// address is truncated in the canon body, so it is not invented).
pub const SEAM_INIT_MEMBER: u32 = 0xFFFF_0052;

/// 0x00567ea0 - constructor: the base construction stores a1 at
/// +0x1c, a2 at +0x18, 0 at +0x10 and 0 at +0x14 (in that order);
/// the two four-float members at +0x20 and +0x30 are zeroed by their
/// own constructions (premise), and the word at +0x40 is set to 0x20.
pub fn und_567ea0(obj: &mut Obj, a1: i64, a2: i64) {
    obj.set_word(0x1c, a1 as u32);
    obj.set_word(0x18, a2 as u32);
    obj.set_word(0x10, 0);
    obj.set_word(0x14, 0);
    for base in [0x20usize, 0x30] {
        for k in 0..4 {
            obj.set_f32(base + k * 4, 0.0);
        }
    }
    obj.set_word(0x40, 0x20);
}

/// 0x00567fd0 - table get-or-create: walk the item list from the
/// head (table +0x04; item next at +0x04, key at +0x08) for the key;
/// when found, return it. Otherwise create through the table's
/// virtual at byte offset 0x00 with (owner, key), link the new item
/// at the head and return it.
pub fn und_567fd0(seam: Seam, table: &mut Obj, items: &mut [Obj], owner_id: i64, key: i64) -> i64 {
    let mut cur = table.word(0x04) as i64;
    while cur != 0 {
        let item = &items[(cur - 1) as usize];
        if item.word(0x08) as i64 == key {
            return cur;
        }
        cur = item.word(0x04) as i64;
    }
    let created = vdispatch(seam, table, 0x00, &[owner_id, key]);
    if created != 0 {
        let head = table.word(0x04);
        items[(created - 1) as usize].set_word(0x04, head);
        table.set_word(0x04, created as u32);
    }
    created
}

/// 0x005683f0 - unlink and destroy a zone entry: when the entry is
/// null, do nothing. When it is the head (owner +0x04), the head
/// becomes its next (node next at +0x04); otherwise walk predecessors
/// and splice it out when found. Store the head back, then run the
/// entry cleanup (0x00567f20) and free the entry.
pub fn und_5683f0(seam: Seam, owner: &mut Obj, nodes: &mut [Obj], entry_id: i64) {
    if entry_id == 0 {
        return;
    }
    let mut first = owner.word(0x04) as i64;
    if entry_id == first {
        first = nodes[(entry_id - 1) as usize].word(0x04) as i64;
    } else {
        let mut prev = first;
        while prev != 0 {
            let next = nodes[(prev - 1) as usize].word(0x04) as i64;
            if entry_id == next {
                let nn = nodes[(next - 1) as usize].word(0x04);
                nodes[(prev - 1) as usize].set_word(0x04, nn);
                break;
            }
            prev = next;
        }
    }
    owner.set_word(0x04, first as u32);
    seam_call(seam, ZONE_CLEANUP, &mut nodes[(entry_id - 1) as usize], &[]);
    seam_call(seam, HEAP_FREE, owner, &[entry_id]);
}

/// 0x00569250 - constructor: the two smart-pointer members start
/// null (premise), then the member initialisation runs with (f, x)
/// through the named seam.
pub fn und_569250(seam: Seam, obj: &mut Obj, f: f32, x: i64) {
    obj.set_word(0x00, 0);
    obj.set_word(0x04, 0);
    seam_call(seam, SEAM_INIT_MEMBER, obj, &[f.to_bits() as i64, x]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_get_or_create() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 2 };
        let mut table = Obj::new(None);
        let mut items = vec![Obj::new(None), Obj::new(None)];
        items[0].set_word(0x08, 7);
        items[1].set_word(0x08, 9);
        table.set_word(0x04, 1);
        items[0].set_word(0x04, 0);
        // key 7 found at head
        assert_eq!(und_567fd0(&mut seam, &mut table, &mut items, 0, 7), 1);
        // key 9 not in list (item 2 unlinked): create returns 2, linked
        assert_eq!(und_567fd0(&mut seam, &mut table, &mut items, 0, 9), 2);
        assert_eq!(table.word(0x04), 2);
        assert_eq!(items[1].word(0x04), 1);
    }

    #[test]
    fn ctor_567ea0_fields() {
        let mut obj = Obj::new(None);
        und_567ea0(&mut obj, 3, 4);
        assert_eq!(obj.word(0x1c), 3);
        assert_eq!(obj.word(0x18), 4);
        assert_eq!(obj.word(0x40), 0x20);
    }
}
