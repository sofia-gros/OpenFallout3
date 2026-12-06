//! Entry-flag tables, heap allocation size multipliers, and array
//! insertion with reindexing.

/// Canon: when index <= 28, clear bit 0 and set bit 1 of the entry and
/// return true; otherwise return false without touching the table.
pub fn mark_entry_state(entries: &mut [u32; 29], index: u32) -> bool {
    if index <= 28 {
        let i = index as usize;
        entries[i] = (entries[i] & !1u32) | 2u32;
        return true;
    }
    false
}

/// Canon: return 1 when index <= 28 and bit 1 of the entry is set,
/// otherwise 0.
pub fn entry_state_is_marked(entries: &[u32; 29], index: u32) -> i32 {
    if index <= 28 && (entries[index as usize] & 2) != 0 {
        1
    } else {
        0
    }
}

/// Canon: allocate count * 48 bytes from the shared heap (seam).
pub fn allocate_blocks_48<F: FnMut(u32) -> usize>(count: u32, mut alloc: F) -> usize {
    alloc(count * 48)
}

/// Canon: allocate count * 60 bytes from the shared heap (seam).
pub fn allocate_blocks_60<F: FnMut(u32) -> usize>(count: u32, mut alloc: F) -> usize {
    alloc(count * 60)
}

/// Canon: reallocate a block to count * 48 bytes (seam).
pub fn reallocate_blocks_48<F: FnMut(usize, u32) -> usize>(block: usize, count: u32, mut realloc: F) -> usize {
    realloc(block, count * 48)
}

/// Canon: reallocate a block to count * 60 bytes (seam).
pub fn reallocate_blocks_60<F: FnMut(usize, u32) -> usize>(block: usize, count: u32, mut realloc: F) -> usize {
    realloc(block, count * 60)
}

/// Canon: allocate count * 4 bytes through the owner's allocator with
/// the shared alignment constant (seam receives byte size and alignment).
pub fn allocate_words<F: FnMut(u32, u32) -> usize>(count: u32, alignment: u32, mut alloc: F) -> usize {
    alloc(count * 4, alignment)
}

/// One entry of the insert-and-reindex array.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct IndexedEntry {
    pub index: u32,
    pub payload: u32,
}

/// Canon: insert the value at the given position through the array's
/// insert operation (seam), then walk from that position to the end of
/// the array rewriting each entry's index field to its position.
pub fn insert_and_reindex<F: FnOnce(&mut Vec<IndexedEntry>, u32, IndexedEntry)>(
    entries: &mut Vec<IndexedEntry>,
    index: u32,
    value: IndexedEntry,
    insert: F,
) {
    insert(entries, index, value);
    let mut i = index as usize;
    while i < entries.len() {
        entries[i].index = i as u32;
        i += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn mark_and_query() {
        let mut e = [0u32; 29];
        e[3] = 1;
        assert!(mark_entry_state(&mut e, 3));
        assert_eq!(e[3], 2);
        assert!(!mark_entry_state(&mut e, 29));
        assert_eq!(entry_state_is_marked(&e, 3), 1);
        assert_eq!(entry_state_is_marked(&e, 4), 0);
        assert_eq!(entry_state_is_marked(&e, 29), 0);
    }

    #[test]
    fn allocation_multipliers() {
        let size = Cell::new(0u32);
        allocate_blocks_48(3, |n| { size.set(n); 1 });
        assert_eq!(size.get(), 144);
        allocate_blocks_60(3, |n| { size.set(n); 1 });
        assert_eq!(size.get(), 180);
        reallocate_blocks_48(9, 2, |_, n| { size.set(n); 1 });
        assert_eq!(size.get(), 96);
        reallocate_blocks_60(9, 2, |_, n| { size.set(n); 1 });
        assert_eq!(size.get(), 120);
        allocate_words(5, 16, |n, a| { assert_eq!(a, 16); size.set(n); 1 });
        assert_eq!(size.get(), 20);
    }

    #[test]
    fn insert_reindexes_tail() {
        let mut w: Vec<IndexedEntry> = (0..3).map(|i| IndexedEntry { index: i, payload: i * 10 }).collect();
        insert_and_reindex(&mut w, 1, IndexedEntry { index: 99, payload: 77 }, |entries, idx, val| {
            entries.insert(idx as usize, val);
        });
        assert_eq!(w.len(), 4);
        assert_eq!(w[0], IndexedEntry { index: 0, payload: 0 });
        assert_eq!(w[1], IndexedEntry { index: 1, payload: 77 });
        assert_eq!(w[2].index, 2);
        assert_eq!(w[3].index, 3);
    }
}
