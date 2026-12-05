//! Small entry-state helpers: a cast field read, a wide-offset
//! value copy, a resettable counted block and its save, two
//! flag-gated owner checks, and the snapshot merge / equality pair
//! built over per-side snapshots.

/// Read the dword at offset 4 of the object produced by casting
/// the given identifier; a failed cast yields 0. The cast itself is
/// the seam closure: it returns the field value when the cast
/// succeeds.
pub fn cast_field_value(cast: impl FnOnce() -> Option<i32>) -> i32 {
    cast().unwrap_or(0)
}

/// A target holding one dword at offset 4.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WideValueTarget {
    /// The stored dword.
    pub value: i32,
}

/// A source whose relevant dword sits at a wide offset (0x264).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WideValueSource {
    /// The dword read from the wide offset.
    pub wide_value: i32,
}

/// Copy the source's wide-offset dword into the target's dword.
/// Either side missing means nothing happens.
pub fn copy_wide_value(target: Option<&mut WideValueTarget>, source: Option<&WideValueSource>) {
    if let (Some(target), Some(source)) = (target, source) {
        target.value = source.wide_value;
    }
}

/// A counted block: a dword, a count word and a mode dword.
/// Construction and reset store the same triple: 0, 0 and 4.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CountedBlock {
    /// The dword at offset 4.
    pub first_value: i32,
    /// The word at offset 8.
    pub count_word: u16,
    /// The dword at offset 0x0c.
    pub mode: i32,
}

impl Default for CountedBlock {
    fn default() -> Self {
        Self::new()
    }
}

impl CountedBlock {
    /// Construct with the stored triple 0, 0, 4.
    pub fn new() -> Self {
        Self {
            first_value: 0,
            count_word: 0,
            mode: 4,
        }
    }

    /// Reset the three fields to 0, 0 and 4.
    pub fn reset(&mut self) {
        self.first_value = 0;
        self.count_word = 0;
        self.mode = 4;
    }
}

/// A saveable entry: an optional item (only its identifier, read
/// from the item's own offset 0x0c, matters here) and a word count.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EntrySaveBlock {
    /// The item identifier, when an item is present.
    pub item_id: Option<i32>,
    /// The word count.
    pub count: u16,
}

impl EntrySaveBlock {
    /// Save through the chunk-write seam: with an item present,
    /// write its identifier under the item tag; with a non-zero
    /// count, write the count under the count tag.
    pub fn save(&self, write: &mut dyn FnMut(u32, i32)) {
        if let Some(item_id) = self.item_id {
            write(0x4d544945, item_id);
        }
        if self.count != 0 {
            write(0x544d4145, self.count as i32);
        }
    }
}

/// An entry carrying a flag dword at offset 8; bit 14 marks it
/// blocked.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FlaggedEntry {
    /// The flag dword.
    pub flags: u32,
}

impl FlaggedEntry {
    fn blocked(&self) -> bool {
        (self.flags >> 14) & 1 != 0
    }

    /// Blocked entries fail at once. Otherwise the entry's own
    /// refresh slot runs (the seam), then the owner's check runs;
    /// the entry passes exactly when that check returns 0.
    pub fn passes_owner_check(
        &self,
        refresh: &mut dyn FnMut(),
        owner_check: impl FnOnce() -> i32,
    ) -> bool {
        if self.blocked() {
            return false;
        }
        refresh();
        owner_check() == 0
    }

    /// Blocked entries fail at once. When the active bit (bit 5)
    /// is set, the owner's activate and refresh calls run in order
    /// (the seams) and the entry passes. Otherwise the fallback
    /// virtual decides.
    pub fn activate_or_fallback(
        &self,
        activate: &mut dyn FnMut(),
        refresh: &mut dyn FnMut(),
        fallback: impl FnOnce() -> bool,
    ) -> bool {
        if self.blocked() {
            return false;
        }
        if (self.flags >> 5) & 1 != 0 {
            activate();
            refresh();
            return true;
        }
        fallback()
    }
}

/// Merge one side's snapshot into the other's: both snapshots are
/// built by the caller through the (still external) per-side
/// snapshot construction, then the merge seam folds the second
/// into the first, which is returned.
pub fn merge_snapshots<S>(mut mine: S, theirs: S, merge: impl FnOnce(&mut S, &S)) -> S {
    merge(&mut mine, &theirs);
    mine
}

/// Compare two sides through their snapshots: a missing other
/// side compares equal at once; otherwise the equality seam over
/// the two caller-built snapshots decides.
pub fn snapshots_equal<S>(
    other_present: bool,
    mine: &S,
    theirs: &S,
    equal: impl FnOnce(&S, &S) -> bool,
) -> bool {
    if !other_present {
        return true;
    }
    equal(mine, theirs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cast_field_value_reads_or_zeroes() {
        assert_eq!(cast_field_value(|| Some(-7)), -7);
        assert_eq!(cast_field_value(|| None), 0);
    }

    #[test]
    fn copy_wide_value_needs_both_sides() {
        let source = WideValueSource { wide_value: 42 };
        let mut target = WideValueTarget::default();
        copy_wide_value(Some(&mut target), Some(&source));
        assert_eq!(target.value, 42);
        copy_wide_value(None, Some(&source));
        copy_wide_value(Some(&mut target), None);
        assert_eq!(target.value, 42);
    }

    #[test]
    fn counted_block_new_and_reset() {
        let mut block = CountedBlock::new();
        assert_eq!(
            block,
            CountedBlock {
                first_value: 0,
                count_word: 0,
                mode: 4
            }
        );
        block.first_value = 9;
        block.count_word = 9;
        block.mode = 9;
        block.reset();
        assert_eq!(block.mode, 4);
        assert_eq!(block.count_word, 0);
        assert_eq!(block.first_value, 0);
    }

    #[test]
    fn entry_save_writes_in_order() {
        let mut written: Vec<(u32, i32)> = Vec::new();
        EntrySaveBlock {
            item_id: Some(0x1234),
            count: 3,
        }
        .save(&mut |tag, value| written.push((tag, value)));
        assert_eq!(written, vec![(0x4d544945, 0x1234), (0x544d4145, 3)]);
        written.clear();
        EntrySaveBlock {
            item_id: None,
            count: 0,
        }
        .save(&mut |tag, value| written.push((tag, value)));
        assert!(written.is_empty());
        EntrySaveBlock {
            item_id: None,
            count: 2,
        }
        .save(&mut |tag, value| written.push((tag, value)));
        assert_eq!(written, vec![(0x544d4145, 2)]);
    }

    #[test]
    fn flagged_entry_owner_check() {
        let blocked = FlaggedEntry { flags: 1 << 14 };
        let mut refreshed = false;
        assert!(!blocked.passes_owner_check(
            &mut || refreshed = true,
            || panic!("owner check must not run when blocked"),
        ));
        assert!(!refreshed);
        let open = FlaggedEntry { flags: 0 };
        assert!(open.passes_owner_check(&mut || refreshed = true, || 0));
        assert!(refreshed);
        assert!(!open.passes_owner_check(&mut || {}, || 5));
    }

    #[test]
    fn flagged_entry_activate_or_fallback() {
        let blocked = FlaggedEntry { flags: 1 << 14 };
        assert!(!blocked.activate_or_fallback(
            &mut || panic!("no activate when blocked"),
            &mut || panic!("no refresh when blocked"),
            || panic!("no fallback when blocked"),
        ));
        let active = FlaggedEntry { flags: 1 << 5 };
        let order = std::cell::RefCell::new(Vec::new());
        assert!(active.activate_or_fallback(
            &mut || order.borrow_mut().push(1),
            &mut || order.borrow_mut().push(2),
            || panic!("no fallback when active"),
        ));
        assert_eq!(*order.borrow(), vec![1, 2]);
        let idle = FlaggedEntry { flags: 0 };
        assert!(idle.activate_or_fallback(&mut || {}, &mut || {}, || true));
        assert!(!idle.activate_or_fallback(&mut || {}, &mut || {}, || false));
    }

    #[test]
    fn snapshot_merge_and_equality() {
        let merged = merge_snapshots(vec![1, 2], vec![3], |mine, theirs| mine.extend(theirs));
        assert_eq!(merged, vec![1, 2, 3]);
        assert!(snapshots_equal::<Vec<i32>>(false, &vec![], &vec![9], |_, _| panic!(
            "no compare without other"
        )));
        assert!(snapshots_equal(true, &vec![1], &vec![1], |a, b| a == b));
        assert!(!snapshots_equal(true, &vec![1], &vec![2], |a, b| a == b));
    }
}
