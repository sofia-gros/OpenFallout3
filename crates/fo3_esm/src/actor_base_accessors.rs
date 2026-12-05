//! Accessors around the actor base data block: the outer-offset
//! notify setters and whole-block load, the offset list copy, the
//! case-insensitive name set, and several small value holders (a
//! dword pair, a short value, a seven-byte block, an indexed byte
//! array and a cast short-value read).

/// A twenty-byte data block laid out like the actor base payload:
/// the four flag bytes first, then the gated level byte, three
/// padding bytes, the level/calc dword, four more bytes and the
/// karma dword. The owning form sits at a fixed negative offset
/// from the block; when a change notification is requested (or, for
/// the gated setter, unconditionally) the owner is told through its
/// change slot with the argument 8. The owner's presence is
/// modelled as the optional notify closure.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OuterDataBlock {
    /// The twenty payload bytes, in stored order.
    pub bytes: [u8; 20],
}

impl OuterDataBlock {
    /// Store a byte over the first flag byte; when `notify` is set
    /// and an owner is present, the owner is told with argument 8.
    pub fn set_first_flag_byte(
        &mut self,
        value: u8,
        notify: bool,
        owner_notify: Option<&mut dyn FnMut(i32)>,
    ) {
        self.bytes[0] = value;
        if notify {
            if let Some(owner_notify) = owner_notify {
                owner_notify(8);
            }
        }
    }

    /// Store a byte over the third flag byte; when `notify` is set
    /// and an owner is present, the owner is told with argument 8.
    pub fn set_third_flag_byte(
        &mut self,
        value: u8,
        notify: bool,
        owner_notify: Option<&mut dyn FnMut(i32)>,
    ) {
        self.bytes[2] = value;
        if notify {
            if let Some(owner_notify) = owner_notify {
                owner_notify(8);
            }
        }
    }

    /// Store a byte over the fourth flag byte; when `notify` is
    /// set and an owner is present, the owner is told with
    /// argument 8.
    pub fn set_fourth_flag_byte(
        &mut self,
        value: u8,
        notify: bool,
        owner_notify: Option<&mut dyn FnMut(i32)>,
    ) {
        self.bytes[3] = value;
        if notify {
            if let Some(owner_notify) = owner_notify {
                owner_notify(8);
            }
        }
    }

    /// Store the level byte when it is below 8, then tell the
    /// owner with argument 8. A value of 8 or more changes
    /// nothing and does not notify.
    pub fn set_level_byte(
        &mut self,
        value: u8,
        owner_notify: Option<&mut dyn FnMut(i32)>,
    ) {
        if value < 8 {
            self.bytes[4] = value;
            if let Some(owner_notify) = owner_notify {
                owner_notify(8);
            }
        }
    }

    /// Store a dword over the level/calc bytes (payload bytes
    /// 8..12); when `notify` is set and an owner is present, the
    /// owner is told with argument 8.
    pub fn set_level_dword(
        &mut self,
        value: u32,
        notify: bool,
        owner_notify: Option<&mut dyn FnMut(i32)>,
    ) {
        self.bytes[8..12].copy_from_slice(&value.to_le_bytes());
        if notify {
            if let Some(owner_notify) = owner_notify {
                owner_notify(8);
            }
        }
    }

    /// Load the whole block from a twenty-byte source block,
    /// telling the owner with argument 8 after each individual
    /// store, in the original store order: flag byte 0, the byte
    /// for offset 0x12, flag bytes 1..3, the level/calc dword, the
    /// level byte (only when the source byte is below 8), the
    /// byte for offset 0x13, and the karma dword. Two trailing
    /// byte stores (offsets 0x10 and 0x11) happen without
    /// notification, and at the very end a second flag byte of 5
    /// or more is reset to zero, also without notification. A
    /// missing source block changes nothing.
    pub fn load_data_block(
        &mut self,
        data: Option<&[u8; 20]>,
        mut owner_notify: Option<&mut dyn FnMut(i32)>,
    ) {
        let data = match data {
            Some(data) => data,
            None => return,
        };
        let tell = |owner_notify: &mut Option<&mut dyn FnMut(i32)>| {
            if let Some(notify) = owner_notify.as_deref_mut() {
                notify(8);
            }
        };
        self.bytes[0] = data[0];
        tell(&mut owner_notify);
        self.bytes[0x0e] = data[0x0e];
        tell(&mut owner_notify);
        self.bytes[1] = data[1];
        tell(&mut owner_notify);
        self.bytes[2] = data[2];
        tell(&mut owner_notify);
        self.bytes[3] = data[3];
        tell(&mut owner_notify);
        self.bytes[8..12].copy_from_slice(&data[8..12]);
        tell(&mut owner_notify);
        if data[4] < 8 {
            self.bytes[4] = data[4];
            tell(&mut owner_notify);
        }
        self.bytes[0x0f] = data[0x0f];
        tell(&mut owner_notify);
        self.bytes[0x10..0x14].copy_from_slice(&data[0x10..0x14]);
        tell(&mut owner_notify);
        self.bytes[0x0c] = data[0x0c];
        self.bytes[0x0d] = data[0x0d];
        if self.bytes[1] >= 5 {
            self.bytes[1] = 0;
        }
    }
}

/// An owner of a list held at a fixed inner offset; copying from
/// another owner replaces the held entries with the source's
/// entries (the list copy itself is the entries' clone).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ListCopyOwner {
    /// The held list entries.
    pub entries: Vec<u32>,
}

impl ListCopyOwner {
    /// Copy the other owner's list into this one.
    pub fn copy_list_from(&mut self, other: &ListCopyOwner) {
        self.entries.clone_from(&other.entries);
    }
}

/// A set of names held as an ordered list, compared
/// case-insensitively. New names are appended; a name already
/// present (in any letter case) is not added twice.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NameSet {
    /// The held names, in insertion order.
    pub names: Vec<String>,
}

impl NameSet {
    /// A new, empty name set.
    pub fn new() -> Self {
        NameSet { names: Vec::new() }
    }

    /// Whether the set already holds `name`, ignoring letter
    /// case.
    pub fn contains_name(&self, name: &str) -> bool {
        self.names
            .iter()
            .any(|held| held.eq_ignore_ascii_case(name))
    }

    /// Add `name` unless the set already holds it (in any letter
    /// case).
    pub fn add_name(&mut self, name: &str) {
        if self.contains_name(name) {
            return;
        }
        self.names.push(name.to_string());
    }

    /// Load names from a tagged block: both a context and a block
    /// must be present, and the block's tag must match the name
    /// block tag; the block's bytes are then read as a sequence
    /// of NUL-terminated names, each added in order, stopping at
    /// the first empty name.
    pub fn load_name_block(
        &mut self,
        context_present: bool,
        block: Option<NameBlock<'_>>,
    ) {
        if !context_present {
            return;
        }
        let block = match block {
            Some(block) => block,
            None => return,
        };
        if block.tag != NAME_BLOCK_TAG {
            return;
        }
        let mut start = 0;
        while start < block.data.len() && block.data[start] != 0 {
            let end = block.data[start..]
                .iter()
                .position(|&byte| byte == 0)
                .map(|offset| start + offset)
                .unwrap_or(block.data.len());
            let name = String::from_utf8_lossy(&block.data[start..end]);
            self.add_name(&name);
            start = end + 1;
        }
    }
}

/// A tagged block of name bytes for [`NameSet::load_name_block`]:
/// the tag read from the source, and the source's byte content.
#[derive(Clone, Copy, Debug)]
pub struct NameBlock<'a> {
    /// The source's tag value.
    pub tag: u32,
    /// The source's bytes.
    pub data: &'a [u8],
}

/// The tag a name block source must report to be loaded.
pub const NAME_BLOCK_TAG: u32 = 0x5a46_464b;

/// Two dwords side by side, read together as a state check.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PairState {
    /// The first dword.
    pub first: u32,
    /// The second dword.
    pub second: u32,
}

impl PairState {
    /// Whether either dword is non-zero.
    pub fn either_nonzero(&self) -> bool {
        self.second != 0 || self.first != 0
    }
}

/// Two dwords that start zeroed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TwinDwordBlock {
    /// The first dword.
    pub first: u32,
    /// The second dword.
    pub second: u32,
}

impl TwinDwordBlock {
    /// A new block with both dwords zero.
    pub fn new() -> Self {
        TwinDwordBlock {
            first: 0,
            second: 0,
        }
    }
}

/// A single short value with plain accessors.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShortValue {
    /// The held short value.
    pub value: i16,
}

impl ShortValue {
    /// A new holder with the value zero.
    pub fn new() -> Self {
        ShortValue { value: 0 }
    }

    /// Reset the value to zero.
    pub fn clear(&mut self) {
        self.value = 0;
    }

    /// The held value.
    pub fn get(&self) -> i16 {
        self.value
    }

    /// Store a new value.
    pub fn set(&mut self, value: i16) {
        self.value = value;
    }
}

/// Read a short value through a cast: when the cast produced an
/// object, its value call supplies the result; without an object
/// the result is zero. The cast result and the value call are
/// modelled together as the optional closure.
pub fn resolved_short_value(resolved: Option<&dyn Fn() -> u16>) -> u16 {
    match resolved {
        Some(value) => value(),
        None => 0,
    }
}

/// A seven-byte block, with byte-wise fill, copy in/out and
/// flag-gated reads from a source.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SevenByteBlock {
    /// The seven held bytes.
    pub bytes: [u8; 7],
}

impl SevenByteBlock {
    /// Fill every byte with 5.
    pub fn fill_with_fives(&mut self) {
        self.bytes = [5; 7];
    }

    /// Copy the seven bytes out; returns 7.
    pub fn write_to(&self, out: &mut [u8; 7]) -> usize {
        out.copy_from_slice(&self.bytes);
        7
    }

    /// Copy seven bytes in; returns 7.
    pub fn read_from(&mut self, source: &[u8; 7]) -> usize {
        self.bytes.copy_from_slice(source);
        7
    }

    /// Read the seven bytes from a source when the source's flag
    /// dword has bit 2 set; otherwise nothing happens. The read
    /// itself is the closure seam.
    pub fn load_from_source(
        &mut self,
        source_flags: u32,
        read: &mut dyn FnMut(&mut [u8; 7]),
    ) {
        if (source_flags >> 2) & 1 != 0 {
            read(&mut self.bytes);
        }
    }

    /// Read the seven bytes from a context when the context's
    /// flag dword has bit 2 set; otherwise nothing happens. The
    /// read itself is the closure seam.
    pub fn load_from_context(
        &mut self,
        context_flags: u32,
        read: &mut dyn FnMut(&mut [u8; 7]),
    ) {
        if (context_flags >> 2) & 1 != 0 {
            read(&mut self.bytes);
        }
    }
}

/// The byte at a one-based index into a byte array that starts at
/// the object itself: index 1 reads the first byte.
pub fn byte_at_one_based(bytes: &[u8], index: u32) -> u8 {
    bytes[(index - 1) as usize]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn flag_byte_setters_store_and_notify_with_8() {
        let mut block = OuterDataBlock::default();
        let calls = RefCell::new(Vec::new());
        {
            let mut notify = |arg: i32| calls.borrow_mut().push(arg);
            block.set_first_flag_byte(0xaa, true, Some(&mut notify));
            block.set_third_flag_byte(0xbb, false, Some(&mut notify));
            block.set_fourth_flag_byte(0xcc, true, None);
        }
        assert_eq!(block.bytes[0], 0xaa);
        assert_eq!(block.bytes[2], 0xbb);
        assert_eq!(block.bytes[3], 0xcc);
        assert_eq!(*calls.borrow(), vec![8]);
    }

    #[test]
    fn level_byte_setter_gates_at_8() {
        let mut block = OuterDataBlock::default();
        let calls = RefCell::new(Vec::new());
        {
            let mut notify = |arg: i32| calls.borrow_mut().push(arg);
            block.set_level_byte(7, Some(&mut notify));
            block.set_level_byte(8, Some(&mut notify));
            block.set_level_byte(200, Some(&mut notify));
        }
        assert_eq!(block.bytes[4], 7);
        assert_eq!(*calls.borrow(), vec![8]);
    }

    #[test]
    fn level_dword_setter_stores_little_endian() {
        let mut block = OuterDataBlock::default();
        block.set_level_dword(0x1122_3344, false, None);
        assert_eq!(&block.bytes[8..12], &[0x44, 0x33, 0x22, 0x11]);
    }

    #[test]
    fn data_block_load_notifies_per_store_and_clamps() {
        let mut data = [0u8; 20];
        data[0] = 1;
        data[1] = 9;
        data[2] = 2;
        data[3] = 3;
        data[4] = 5;
        data[8..12].copy_from_slice(&0xdead_beefu32.to_le_bytes());
        data[0x0c] = 0x0c;
        data[0x0d] = 0x0d;
        data[0x0e] = 0x0e;
        data[0x0f] = 0x0f;
        data[0x10..0x14].copy_from_slice(&42.5f32.to_le_bytes());
        let mut block = OuterDataBlock::default();
        let calls = RefCell::new(Vec::new());
        {
            let mut notify = |arg: i32| calls.borrow_mut().push(arg);
            block.load_data_block(Some(&data), Some(&mut notify));
        }
        // Nine notified stores; the gated level byte (5 < 8) is one
        // of them.
        assert_eq!(*calls.borrow(), vec![8; 9]);
        assert_eq!(block.bytes[0], 1);
        assert_eq!(block.bytes[1], 0, "second flag byte >= 5 resets to 0");
        assert_eq!(block.bytes[2], 2);
        assert_eq!(block.bytes[4], 5);
        assert_eq!(&block.bytes[8..12], &0xdead_beefu32.to_le_bytes());
        assert_eq!(block.bytes[0x0c], 0x0c);
        assert_eq!(block.bytes[0x0e], 0x0e);
        assert_eq!(block.bytes[0x0f], 0x0f);
        assert_eq!(&block.bytes[0x10..0x14], &42.5f32.to_le_bytes());
    }

    #[test]
    fn data_block_load_skips_gated_byte_and_missing_source() {
        let mut data = [0u8; 20];
        data[4] = 8;
        let mut block = OuterDataBlock::default();
        let calls = RefCell::new(Vec::new());
        {
            let mut notify = |arg: i32| calls.borrow_mut().push(arg);
            block.load_data_block(Some(&data), Some(&mut notify));
        }
        assert_eq!(*calls.borrow(), vec![8; 8], "gated byte skipped");
        assert_eq!(block.bytes[4], 0);
        let mut block = OuterDataBlock::default();
        block.load_data_block(None, None);
        assert_eq!(block, OuterDataBlock::default());
    }

    #[test]
    fn list_copy_replaces_entries() {
        let mut owner = ListCopyOwner {
            entries: vec![1, 2],
        };
        let other = ListCopyOwner {
            entries: vec![7, 8, 9],
        };
        owner.copy_list_from(&other);
        assert_eq!(owner.entries, vec![7, 8, 9]);
    }

    #[test]
    fn name_set_is_case_insensitive_and_dedupes() {
        let mut set = NameSet::new();
        assert!(!set.contains_name("Alpha"));
        set.add_name("Alpha");
        set.add_name("ALPHA");
        set.add_name("beta");
        assert!(set.contains_name("alpha"));
        assert!(set.contains_name("BETA"));
        assert_eq!(set.names, vec!["Alpha".to_string(), "beta".to_string()]);
    }

    #[test]
    fn name_block_load_requires_context_and_tag() {
        let mut set = NameSet::new();
        let data = b"One\0Two\0\0Three\0";
        set.load_name_block(false, Some(NameBlock { tag: NAME_BLOCK_TAG, data }));
        assert!(set.names.is_empty());
        set.load_name_block(true, None);
        assert!(set.names.is_empty());
        set.load_name_block(true, Some(NameBlock { tag: 0x1234, data }));
        assert!(set.names.is_empty());
        set.load_name_block(true, Some(NameBlock { tag: NAME_BLOCK_TAG, data }));
        assert_eq!(set.names, vec!["One".to_string(), "Two".to_string()]);
    }

    #[test]
    fn pair_state_checks_either_dword() {
        assert!(!PairState::default().either_nonzero());
        assert!(PairState { first: 1, second: 0 }.either_nonzero());
        assert!(PairState { first: 0, second: 2 }.either_nonzero());
    }

    #[test]
    fn twin_dword_block_starts_zeroed() {
        let block = TwinDwordBlock::new();
        assert_eq!(block.first, 0);
        assert_eq!(block.second, 0);
    }

    #[test]
    fn short_value_round_trips_and_clears() {
        let mut value = ShortValue::new();
        assert_eq!(value.get(), 0);
        value.set(-123);
        assert_eq!(value.get(), -123);
        value.clear();
        assert_eq!(value.get(), 0);
    }

    #[test]
    fn resolved_short_value_defaults_to_zero() {
        assert_eq!(resolved_short_value(None), 0);
        assert_eq!(resolved_short_value(Some(&|| 4321)), 4321);
    }

    #[test]
    fn seven_byte_block_fill_copy_and_gated_loads() {
        let mut block = SevenByteBlock::default();
        block.fill_with_fives();
        assert_eq!(block.bytes, [5; 7]);
        let mut out = [0u8; 7];
        assert_eq!(block.write_to(&mut out), 7);
        assert_eq!(out, [5; 7]);
        assert_eq!(block.read_from(&[9; 7]), 7);
        assert_eq!(block.bytes, [9; 7]);

        let mut block = SevenByteBlock::default();
        block.load_from_source(0, &mut |bytes| bytes.copy_from_slice(&[1; 7]));
        assert_eq!(block.bytes, [0; 7], "bit 2 clear: no load");
        block.load_from_source(4, &mut |bytes| bytes.copy_from_slice(&[1; 7]));
        assert_eq!(block.bytes, [1; 7], "bit 2 set: load");
        block.load_from_context(2, &mut |bytes| bytes.copy_from_slice(&[2; 7]));
        assert_eq!(block.bytes, [1; 7], "bit 1 is not the gate");
        block.load_from_context(4, &mut |bytes| bytes.copy_from_slice(&[2; 7]));
        assert_eq!(block.bytes, [2; 7]);
    }

    #[test]
    fn byte_at_one_based_reads_from_the_start() {
        let bytes = [10, 20, 30];
        assert_eq!(byte_at_one_based(&bytes, 1), 10);
        assert_eq!(byte_at_one_based(&bytes, 3), 30);
    }
}
