//! File chunk state, record list handling, and small cast
//! holders: a plugin file's chunk-position reset with its
//! gated seek, a copy of the file state into a destination
//! object, an intrusive record list that accepts copied
//! records at its head and pops its head item, a draining
//! entry list, a byte holder fixed at twelve, word and byte
//! loads through runtime casts, a stored-text length, and a
//! reference-counted object swap.
//!
//! Runtime casts, virtual slots, and already-ported
//! collaborator rows appear as supplied values, traits, or
//! closures, as in the other w01 modules: each carries
//! exactly the result the original branches on, the call is
//! declared and made, not re-implemented.

use crate::animation_state::{CountedObject, RefCountedObject};

/// The byte stream behind a file object: its two-argument
/// seek entry point (virtual slot +0x14).
pub trait SeekStream {
    /// Seek to `offset` under the given origin value.
    fn seek(&mut self, offset: u32, origin: u32);
}

/// The destination of a file-state copy: a state byte at
/// +4, a flags dword at +8, a value-set slot, and the
/// already-ported attach row that takes the source object.
pub trait CopyDestination {
    /// The flags dword at destination+8.
    fn flags(&self) -> u32;
    /// Store the state byte at destination+4.
    fn set_state_byte(&mut self, value: u8);
    /// Store the flags dword at destination+8.
    fn set_flags(&mut self, value: u32);
    /// The value-set slot, called with the source value
    /// and the constant one.
    fn set_value(&mut self, value: u32, flag: u32);
    /// The attach row, called with the source identity.
    fn attach_source(&mut self, source_identity: usize);
}

/// A file object's chunk state: the stream member at
/// +0x10, the data key at +0x240, the flags dword at
/// +0x248, the value dword at +0x24c, the position pair at
/// +0x258/+0x25c, the seek base at +0x264, and the reset
/// pair at +0x268/+0x26c.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FileChunkState<S> {
    /// The stream member, dereferenced unconditionally on
    /// the seek path.
    pub stream: S,
    /// This object's identity token, handed to the attach
    /// row.
    pub identity: usize,
    /// The data key dword at +0x240.
    pub data_key: u32,
    /// The flags dword at +0x248.
    pub flags: u32,
    /// The value dword at +0x24c.
    pub value: u32,
    /// The position pair at +0x258/+0x25c.
    pub position_pair: [u32; 2],
    /// The seek base dword at +0x264.
    pub seek_base: u32,
    /// The reset pair at +0x268/+0x26c.
    pub reset_pair: [u32; 2],
}

impl<S: SeekStream> FileChunkState<S> {
    /// Reset the chunk state: the reset pair is zeroed
    /// first; then, when the data key equals the sentinel
    /// value or the 0x40000 flag bit is clear, the stream
    /// seeks to the seek base plus 0x18 under the supplied
    /// origin value (the original loads it from a global
    /// that reads zero in the image); the position pair is
    /// zeroed; and the already-ported chunk advance runs
    /// as a tail call.
    pub fn reset_and_seek(
        &mut self,
        sentinel: u32,
        origin: u32,
        advance: &mut dyn FnMut(&mut Self),
    ) {
        self.reset_pair = [0, 0];
        let target = self.seek_base.wrapping_add(0x18);
        if self.data_key == sentinel || self.flags & 0x40000 == 0 {
            self.stream.seek(target, origin);
        }
        self.position_pair = [0, 0];
        advance(self);
    }

    /// Copy this file's state into a destination. The state
    /// value comes from the already-ported lookup of the
    /// data key; when the key is zero the header is loaded
    /// first through the already-ported load row — a failed
    /// load returns zero with the destination untouched —
    /// the position pair is zeroed, and the chunk advance
    /// runs before the lookup. The state byte is stored,
    /// the flags follow with 0x4000 OR-ed in only when the
    /// destination's own flags carry that bit, the value
    /// slot is called with the value and one, and the
    /// attach row runs last. Returns the state value.
    pub fn copy_to_destination<D: CopyDestination>(
        &mut self,
        destination: &mut D,
        load_header: &mut dyn FnMut(&mut Self) -> bool,
        advance: &mut dyn FnMut(&mut Self),
        lookup: &dyn Fn(u32) -> i32,
    ) -> i32 {
        if self.data_key == 0 {
            if !load_header(self) {
                return 0;
            }
            self.position_pair = [0, 0];
            advance(self);
        }
        let state = lookup(self.data_key);
        destination.set_state_byte(state as u8);
        if destination.flags() & 0x4000 != 0 {
            destination.set_flags(self.flags | 0x4000);
        } else {
            destination.set_flags(self.flags);
        }
        destination.set_value(self.value, 1);
        destination.attach_source(self.identity);
        state
    }
}

/// An owner of an intrusive record list whose head sits at
/// +0x290: the records in list order, head first. Each
/// record is six dwords; the seventh dword of the original
/// allocation is the list link itself.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RecordListOwner {
    /// The records, head first.
    pub records: Vec<[u32; 6]>,
}

impl RecordListOwner {
    /// Add a copy of the source record at the head of the
    /// list: the list push allocates the record, links it
    /// in at the head, and the source's six dwords are
    /// copied in that order. An absent source adds nothing.
    pub fn add_record(&mut self, source: Option<&[u32; 6]>) {
        if let Some(source) = source {
            self.records.insert(0, *source);
        }
    }

    /// Pop the head item: with a following record, that
    /// record's item becomes the head item; with none, the
    /// head item clears. The old head item is released
    /// either way. An empty list does nothing.
    pub fn pop_current(&mut self) {
        if !self.records.is_empty() {
            self.records.remove(0);
        }
    }
}

/// An owner of an entry list embedded at the owner itself:
/// the head carries the first item and the following link.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EntryDrainOwner {
    /// The entry tokens in list order.
    pub entries: Vec<u32>,
}

impl EntryDrainOwner {
    /// Drain the list: entries are popped and released one
    /// by one, in list order, until neither a following
    /// link nor a head item remains. Returns the released
    /// tokens in release order.
    pub fn drain_entries(&mut self) -> Vec<u32> {
        std::mem::take(&mut self.entries)
    }
}

/// A cast target carrying a byte field at offset +4.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ByteFieldTarget {
    /// The byte field read through the cast.
    pub byte: u8,
}

/// A holder carrying a byte field at offset +4 whose
/// default value is twelve.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ClipByteHolder {
    /// The byte field at +4.
    pub byte: u8,
}

impl ClipByteHolder {
    /// A new holder: the byte starts at twelve. (The
    /// original constructor also installs its type
    /// identity, which the port's own type system carries.)
    pub fn new() -> Self {
        ClipByteHolder { byte: 12 }
    }

    /// Set the byte to twelve.
    pub fn set_default(&mut self) {
        self.byte = 12;
    }

    /// Copy the byte field of a runtime-cast target into
    /// this holder's byte. A failed cast (no target) leaves
    /// the byte untouched.
    pub fn copy_byte_from(&mut self, target: Option<&ByteFieldTarget>) {
        if let Some(target) = target {
            self.byte = target.byte;
        }
    }
}

/// A holder carrying a word field at offset +4, loaded
/// through a runtime cast.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CastWordHolder {
    /// The word field at +4.
    pub word: u16,
}

impl CastWordHolder {
    /// Load the word from a runtime-cast target: the cast
    /// and the target's value slot are modelled together as
    /// the optional call; on success its unsigned-short
    /// result is stored, on failure nothing changes.
    pub fn load_from_cast(&mut self, value_call: Option<&mut dyn FnMut() -> u16>) {
        if let Some(value_call) = value_call {
            self.word = value_call();
        }
    }
}

/// Store a byte into a block at the one-based index (the
/// byte at block start + index - 1), then, only when the
/// notify flag is set, run the runtime cast of the block's
/// owner and, on success, its notify slot with argument
/// four. The cast and the slot are modelled together as
/// the optional call, which receives the argument.
pub fn set_byte_at_index(
    bytes: &mut [u8],
    index: i32,
    value: u8,
    notify: bool,
    cast_notify: Option<&mut dyn FnMut(u32)>,
) {
    bytes[(index - 1) as usize] = value;
    if notify {
        if let Some(cast_notify) = cast_notify {
            cast_notify(4);
        }
    }
}

/// A holder carrying a dword field at offset +4 that
/// announces stores through a runtime cast of itself.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DwordNotifyHolder {
    /// The dword field at +4.
    pub field: u32,
}

impl DwordNotifyHolder {
    /// Store the argument into the field first; then run
    /// the runtime cast and, on success, tail-call the
    /// notify slot with argument two. The cast and the slot
    /// are modelled together as the optional call, which
    /// receives the argument.
    pub fn set_field(&mut self, value: u32, cast_notify: Option<&mut dyn FnMut(u32)>) {
        self.field = value;
        if let Some(cast_notify) = cast_notify {
            cast_notify(2);
        }
    }
}

/// A stored text: the character pointer at +4 and the
/// stored length word at +8. The text is modelled as the
/// string the pointer names, so its byte length is the
/// NUL-scan length.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StoredText {
    /// The stored characters.
    pub text: String,
    /// The stored length word at +8.
    pub stored_len: u16,
}

impl StoredText {
    /// The text length: a stored length of 0xffff means
    /// the length is taken from the text itself; any other
    /// stored length is returned as-is.
    pub fn length(&self) -> u32 {
        if self.stored_len == 0xffff {
            self.text.len() as u32
        } else {
            self.stored_len as u32
        }
    }
}

/// An owner holding one reference-counted object at
/// +0xa4.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RefObjectOwner {
    /// The held object, when present.
    pub held: Option<Box<CountedObject>>,
}

impl RefObjectOwner {
    /// Replace the held object: the same object changes
    /// nothing. Otherwise the old object is decremented
    /// and destroyed when its count reaches zero, the new
    /// object is stored, and a present new object is
    /// incremented.
    pub fn set_object(&mut self, new: Option<Box<CountedObject>>) {
        let changed = match (&self.held, &new) {
            (Some(old), Some(new)) => old.identity != new.identity,
            (None, None) => false,
            _ => true,
        };
        if !changed {
            return;
        }
        if let Some(mut old) = self.held.take() {
            if old.decrement_ref_count() == 0 {
                old.destroy();
            }
        }
        self.held = new;
        if let Some(new_object) = &mut self.held {
            new_object.increment_ref_count();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[derive(Default)]
    struct FakeStream {
        seeks: Vec<(u32, u32)>,
    }
    impl SeekStream for FakeStream {
        fn seek(&mut self, offset: u32, origin: u32) {
            self.seeks.push((offset, origin));
        }
    }

    fn state() -> FileChunkState<FakeStream> {
        FileChunkState {
            data_key: 7,
            flags: 0x40000,
            value: 99,
            position_pair: [1, 2],
            seek_base: 0x100,
            reset_pair: [3, 4],
            identity: 42,
            ..Default::default()
        }
    }

    #[test]
    fn reset_seeks_only_when_the_gate_passes() {
        let advanced = Cell::new(0);
        let mut s = state();
        s.reset_and_seek(7, 0, &mut |_| advanced.set(advanced.get() + 1));
        assert_eq!(s.stream.seeks, [(0x118, 0)]);
        assert_eq!(s.reset_pair, [0, 0]);
        assert_eq!(s.position_pair, [0, 0]);
        assert_eq!(advanced.get(), 1);

        let mut s = state();
        s.data_key = 8;
        s.reset_and_seek(7, 0, &mut |_| {});
        assert!(s.stream.seeks.is_empty());
        assert_eq!(s.position_pair, [0, 0]);

        let mut s = state();
        s.data_key = 8;
        s.flags = 0;
        s.reset_and_seek(7, 5, &mut |_| {});
        assert_eq!(s.stream.seeks, [(0x118, 5)]);
    }

    #[derive(Default)]
    struct FakeDestination {
        flags: u32,
        state_byte: u8,
        values: Vec<(u32, u32)>,
        attached: Vec<usize>,
    }
    impl CopyDestination for FakeDestination {
        fn flags(&self) -> u32 {
            self.flags
        }
        fn set_state_byte(&mut self, value: u8) {
            self.state_byte = value;
        }
        fn set_flags(&mut self, value: u32) {
            self.flags = value;
        }
        fn set_value(&mut self, value: u32, flag: u32) {
            self.values.push((value, flag));
        }
        fn attach_source(&mut self, source_identity: usize) {
            self.attached.push(source_identity);
        }
    }

    #[test]
    fn copy_to_destination_uses_the_destination_flag_bit() {
        let mut s = state();
        let mut d = FakeDestination {
            flags: 0x4000,
            ..Default::default()
        };
        let result = s.copy_to_destination(&mut d, &mut |_| true, &mut |_| {}, &|key| {
            assert_eq!(key, 7);
            0x1_234
        });
        assert_eq!(result, 0x1234);
        assert_eq!(d.state_byte, 0x34);
        assert_eq!(d.flags, 0x40000 | 0x4000);
        assert_eq!(d.values, [(99, 1)]);
        assert_eq!(d.attached, [42]);

        let mut s = state();
        let mut d = FakeDestination::default();
        s.copy_to_destination(&mut d, &mut |_| true, &mut |_| {}, &|_| 3);
        assert_eq!(d.flags, 0x40000);
        assert_eq!(d.state_byte, 3);
    }

    #[test]
    fn copy_loads_the_header_first_when_the_key_is_zero() {
        let mut s = state();
        s.data_key = 0;
        s.position_pair = [9, 9];
        let mut d = FakeDestination::default();
        let result = s.copy_to_destination(
            &mut d,
            &mut |state| {
                state.data_key = 55;
                true
            },
            &mut |_| {},
            &|key| key as i32,
        );
        assert_eq!(result, 55);
        assert_eq!(s.position_pair, [0, 0]);
        assert_eq!(d.state_byte, 55);

        let mut s = state();
        s.data_key = 0;
        let mut d = FakeDestination::default();
        let result = s.copy_to_destination(&mut d, &mut |_| false, &mut |_| {}, &|_| 1);
        assert_eq!(result, 0);
        assert_eq!(d.values, []);
        assert_eq!(d.attached, []);
    }

    #[test]
    fn record_list_adds_at_the_head_and_pops_in_order() {
        let mut owner = RecordListOwner::default();
        owner.add_record(None);
        assert!(owner.records.is_empty());
        owner.add_record(Some(&[1, 2, 3, 4, 5, 6]));
        owner.add_record(Some(&[7, 8, 9, 10, 11, 12]));
        assert_eq!(owner.records, [[7, 8, 9, 10, 11, 12], [1, 2, 3, 4, 5, 6]]);
        owner.pop_current();
        assert_eq!(owner.records, [[1, 2, 3, 4, 5, 6]]);
        owner.pop_current();
        owner.pop_current();
        assert!(owner.records.is_empty());
    }

    #[test]
    fn drain_releases_every_entry_in_order() {
        let mut owner = EntryDrainOwner {
            entries: vec![10, 20, 30],
        };
        assert_eq!(owner.drain_entries(), [10, 20, 30]);
        assert!(owner.entries.is_empty());
        assert_eq!(owner.drain_entries(), Vec::<u32>::new());
    }

    #[test]
    fn clip_byte_defaults_to_twelve_and_copies_through_a_cast() {
        let mut holder = ClipByteHolder::new();
        assert_eq!(holder.byte, 12);
        holder.byte = 3;
        holder.set_default();
        assert_eq!(holder.byte, 12);
        holder.copy_byte_from(None);
        assert_eq!(holder.byte, 12);
        holder.copy_byte_from(Some(&ByteFieldTarget { byte: 8 }));
        assert_eq!(holder.byte, 8);
    }

    #[test]
    fn cast_word_loads_only_on_success() {
        let mut holder = CastWordHolder { word: 5 };
        holder.load_from_cast(None);
        assert_eq!(holder.word, 5);
        holder.load_from_cast(Some(&mut || 0xbeef));
        assert_eq!(holder.word, 0xbeef);
    }

    #[test]
    fn indexed_byte_store_precedes_the_optional_notify() {
        let mut bytes = [0u8; 4];
        let calls = Cell::new(0);
        set_byte_at_index(&mut bytes, 3, 9, false, Some(&mut |_| calls.set(1)));
        assert_eq!(bytes, [0, 0, 9, 0]);
        assert_eq!(calls.get(), 0);
        set_byte_at_index(&mut bytes, 1, 7, true, None);
        assert_eq!(bytes[0], 7);
        set_byte_at_index(&mut bytes, 2, 6, true, Some(&mut |arg| {
            assert_eq!(arg, 4);
            calls.set(2);
        }));
        assert_eq!(bytes[1], 6);
        assert_eq!(calls.get(), 2);
    }

    #[test]
    fn dword_store_precedes_the_optional_notify() {
        let mut holder = DwordNotifyHolder { field: 0 };
        holder.set_field(44, None);
        assert_eq!(holder.field, 44);
        let seen = Cell::new(0);
        holder.set_field(45, Some(&mut |arg| seen.set(arg)));
        assert_eq!(holder.field, 45);
        assert_eq!(seen.get(), 2);
    }

    #[test]
    fn stored_text_length_uses_the_text_only_for_the_sentinel() {
        let text = StoredText {
            text: "abcd".to_string(),
            stored_len: 0xffff,
        };
        assert_eq!(text.length(), 4);
        let text = StoredText {
            stored_len: 2,
            ..text
        };
        assert_eq!(text.length(), 2);
    }

    #[test]
    fn ref_object_swap_counts_and_destroys() {
        let mut owner = RefObjectOwner::default();
        owner.set_object(Some(Box::new(CountedObject {
            identity: 1,
            ref_count: 1,
            destroy_calls: 0,
        })));
        assert_eq!(owner.held.as_ref().unwrap().ref_count, 2);
        owner.set_object(Some(Box::new(CountedObject {
            identity: 1,
            ref_count: 9,
            destroy_calls: 0,
        })));
        assert_eq!(owner.held.as_ref().unwrap().ref_count, 2);
        owner.set_object(Some(Box::new(CountedObject {
            identity: 2,
            ref_count: 0,
            destroy_calls: 0,
        })));
        assert_eq!(owner.held.as_ref().unwrap().identity, 2);
        assert_eq!(owner.held.as_ref().unwrap().ref_count, 1);
        owner.set_object(None);
        assert!(owner.held.is_none());
    }
}
