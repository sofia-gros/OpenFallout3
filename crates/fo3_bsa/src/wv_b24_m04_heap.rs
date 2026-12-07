//! Module m04: heap and sort helper bodies — sift-up, sift-down, the
//! median-of-three orderings, and the two ninther pivot selectors.
//! Entries are whole records; only the priority field is compared,
//! and entries move as wholes (the original moves pointers to
//! records, which is observationally the same arrangement).

use crate::Events;

/// One heap/sort entry: a priority plus an identity tag (the tag only
/// makes movement observable in tests; the original compares the
/// priority field at offset 0x2c and moves record pointers).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeapEntry {
    pub priority: f32,
    pub id: u32,
}

// 0x00baa3e0 (callee of the sift-down below, drafted in this lane
// because it was still unported): sift an item up from position i
// while the lower bound lo is not reached and the parent's priority
// exceeds the item's. Parent indices use truncating division, as in
// the original.
pub fn sift_up(heap: &mut [HeapEntry], mut i: i32, lo: i32, item: HeapEntry) {
    let mut parent = (i - 1) / 2;
    while lo < i && heap[parent as usize].priority > item.priority {
        heap[i as usize] = heap[parent as usize];
        i = parent;
        parent = (parent - 1) / 2;
    }
    heap[i as usize] = item;
}

// 0x00baabd0: sift a hole down from hole to bottom, choosing the
// greater-priority child at each level (the predicate tests
// first[idx] against first[idx-1] and steps back on true), then sift
// the saved value up from the final hole to the original top.
pub fn sift_down(entries: &mut [HeapEntry], hole: i32, bottom: i32, value: HeapEntry) {
    let top = hole;
    let mut hole = hole;
    let mut idx = 2 * hole + 2;
    loop {
        if idx >= bottom {
            break;
        }
        if entries[idx as usize].priority > entries[(idx - 1) as usize].priority {
            idx -= 1;
        }
        entries[hole as usize] = entries[idx as usize];
        hole = idx;
        idx = 2 * idx + 2;
    }
    if idx == bottom {
        entries[hole as usize] = entries[(bottom - 1) as usize];
        hole = bottom - 1;
    }
    sift_up(entries, hole, top, value);
}

// 0x00baab70 (callee of the ninther below, drafted in this lane
// because it was still unported): order three slots so the middle
// holds the median priority: three predicate tests in the original
// order, swapping whole entries on each true test.
pub fn median_of_three(entries: &mut [HeapEntry], first: usize, mid: usize, last: usize) {
    if entries[mid].priority > entries[first].priority {
        entries.swap(mid, first);
    }
    if entries[last].priority > entries[mid].priority {
        entries.swap(last, mid);
    }
    if entries[mid].priority > entries[first].priority {
        entries.swap(mid, first);
    }
}

// 0x00baac90: ninther pivot selection. With more than 40 slots
// between first and last, the step is (count)/8 in slot units and
// the median-of-three runs on four triples; otherwise it runs once
// on (first, mid, last). Here first is index 0 and last is the final
// index, matching the original's pointer difference of count-1.
pub fn ninther(entries: &mut [HeapEntry], mid: usize) {
    let last = entries.len() - 1;
    if 40 < last {
        let step = (last + 1) / 8;
        median_of_three(entries, 0, step, 2 * step);
        median_of_three(entries, mid - step, mid, mid + step);
        median_of_three(entries, last - 2 * step, last - step, last);
        median_of_three(entries, step, mid, last - step);
    } else {
        median_of_three(entries, 0, mid, last);
    }
}

// 0x00bb6e10: the same median-of-three ordering as 0x00baab70, but
// the swaps go through the swap callee at 0x00bb6600 (already drafted
// by an earlier lane), supplied here as the swap seam.
pub fn median_of_three_swapped(
    entries: &mut [HeapEntry],
    first: usize,
    mid: usize,
    last: usize,
    swap: &mut dyn FnMut(&mut [HeapEntry], usize, usize),
) {
    if entries[mid].priority > entries[first].priority {
        swap(entries, mid, first);
    }
    if entries[last].priority > entries[mid].priority {
        swap(entries, last, mid);
    }
    if entries[mid].priority > entries[first].priority {
        swap(entries, mid, first);
    }
}

// 0x00bb9080: the ninther selector twin of 0x00baac90, built on the
// swapped median above: same threshold, same step, same four triples.
pub fn ninther_swapped(
    entries: &mut [HeapEntry],
    mid: usize,
    swap: &mut dyn FnMut(&mut [HeapEntry], usize, usize),
    _events: &mut Events,
) {
    let last = entries.len() - 1;
    if 40 < last {
        let step = (last + 1) / 8;
        median_of_three_swapped(entries, 0, step, 2 * step, swap);
        median_of_three_swapped(entries, mid - step, mid, mid + step, swap);
        median_of_three_swapped(entries, last - 2 * step, last - step, last, swap);
        median_of_three_swapped(entries, step, mid, last - step, swap);
    } else {
        median_of_three_swapped(entries, 0, mid, last, swap);
    }
}
