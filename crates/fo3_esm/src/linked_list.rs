//! Embedded linked-list helpers: three small walks over the
//! singly linked list embedded at an owner's +0x10 field, whose
//! nodes hold an item token and a next pointer. The port keeps
//! each list as the sequence of its node items (a 0 token marks a
//! null item); the sentinel tail node of the original (no next
//! pointer and no item) is the end of the sequence.
//!
//! The three owners are unrelated classes that happen to embed
//! the same list shape; each row below keeps its own item view,
//! with the item fields the row actually reads.

/// The item at a position in a file-style list: the walk keeps
/// the last non-null item seen, counting non-null items as it
/// goes, and stops as soon as the count exceeds the requested
/// index — unless the index is -1, which never stops early and
/// yields the last non-null item. A list with no non-null items
/// yields 0.
pub fn item_at_index(items: &[u32], index: i32) -> u32 {
    let mut result: u32 = 0;
    let mut count: i32 = 0;
    for item in items {
        let item = *item;
        if item != 0 {
            result = item;
            if index != -1 {
                count += 1;
                if count > index {
                    break;
                }
            }
        }
    }
    result
}

/// An item as the flagged-item search sees it: its token and the
/// bit-0 test of its flag byte (the byte at the item's +0x3e8 in
/// the original, read through the item's own test entry point).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FlaggedItem {
    /// The item token.
    pub token: u32,
    /// Whether the item's flag byte bit 0 is set.
    pub flag_bit_0: bool,
}

/// The last flagged item in a list: every item is tested in list
/// order and the last one whose flag bit 0 is set is returned; a
/// list where no item passes yields 0. (The original's sentinel
/// tail node ends the walk before its null item is tested, which
/// the sequence model reproduces: there is no item past the end.)
pub fn last_flagged_item(items: &[FlaggedItem]) -> u32 {
    let mut result: u32 = 0;
    for item in items {
        if item.flag_bit_0 {
            result = item.token;
        }
    }
    result
}

/// An item as the packed-reference computation sees it: its token
/// and the two dwords whose non-zero state forms the flag (at the
/// item's +0x3ec and +0x3f0 in the original).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PackedReferenceItem {
    /// The item token.
    pub token: u32,
    /// The item's first flag dword.
    pub field_3ec: u32,
    /// The item's second flag dword.
    pub field_3f0: u32,
}

/// Compute an owner's packed reference value: the first non-null
/// item in the owner's list decides the flag — set when either of
/// its two flag dwords is non-zero — and the result is the flag
/// in the top byte over the owner's ID's low 24 bits. When the
/// list holds no non-null item the original dereferences the null
/// item, so that case has no defined result here and yields the
/// ID with a clear flag rather than reproducing the fault.
pub fn packed_reference_value(owner_id: u32, items: &[PackedReferenceItem]) -> u32 {
    let id = owner_id & 0x00ff_ffff;
    let first = items.iter().find(|item| item.token != 0);
    let flag: u32 = match first {
        Some(item) if item.field_3f0 != 0 || item.field_3ec != 0 => 1,
        _ => 0,
    };
    (flag << 24) | id
}
