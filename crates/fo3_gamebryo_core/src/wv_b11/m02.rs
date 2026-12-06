//! Flag setters gated on a manager check, byte-swap passes, stream
//! writers, mode switches and small list walks. Layouts, constants,
//! call order and side effects mirror the canon bodies one to one.

// ---- gated flag setter: manager accepts the id, then set/clear 0x800 ----

pub trait IdManager {
    fn accepts(&mut self, id: u32) -> bool;
}

pub struct ManagedFlagRecord {
    pub field_00: i32,
    pub field_04: i32,
    pub field_08: i32,
    pub id: u32,
    pub field_10: i32,
    pub field_14: i32,
    pub field_18: i32,
    pub flags: u32,
}

impl ManagedFlagRecord {
    pub fn set_managed_flag(&mut self, value: bool, manager: &mut dyn IdManager) {
        if manager.accepts(self.id) {
            if value {
                self.flags |= 0x800;
            } else {
                self.flags &= !0x800;
            }
        }
    }
}

// ---- kind byte at +0x20 gates the value at +0x28 (kind == 1) ----

pub struct Kind1At20Record {
    pub field_00: i32,
    pub field_04: i32,
    pub field_08: i32,
    pub field_0c: i32,
    pub field_10: i32,
    pub field_14: i32,
    pub field_18: i32,
    pub field_1c: i32,
    pub kind: u8,
    pub byte_21: i8,
    pub byte_22: i8,
    pub byte_23: i8,
    pub field_24: i32,
    pub value: i32,
}

impl Kind1At20Record {
    pub fn value_if_kind1(&self) -> i32 {
        if self.kind == 1 {
            return self.value;
        }
        0
    }
}

// ---- byte-swap the three words at +0x04, +0x08, +0x0c ----

pub struct EndianRecord {
    pub field_00: i32,
    pub word_04: u32,
    pub word_08: u32,
    pub word_0c: u32,
}

impl EndianRecord {
    pub fn byte_swap_words(&mut self) {
        self.word_04 = self.word_04.swap_bytes();
        self.word_08 = self.word_08.swap_bytes();
        self.word_0c = self.word_0c.swap_bytes();
    }
}

// ---- byte-swap four scattered words: +0x00, +0x04, +0x14, +0x0c ----

pub struct ScatteredEndianRecord {
    pub word_a: u32,
    pub word_b: u32,
    pub field_08: i32,
    pub word_d: u32,
    pub field_10: i32,
    pub word_c: u32,
}

impl ScatteredEndianRecord {
    pub fn byte_swap_words(&mut self) {
        self.word_a = self.word_a.swap_bytes();
        self.word_b = self.word_b.swap_bytes();
        self.word_c = self.word_c.swap_bytes();
        self.word_d = self.word_d.swap_bytes();
    }
}

// ---- stream writes of the two bytes at +0x04 and +0x05 ----

pub trait ByteStream {
    fn write_bytes(&mut self, bytes: &[u8]);
}

pub struct TwoByteRecord {
    pub field_00: i32,
    pub byte_04: u8,
    pub byte_05: u8,
}

impl TwoByteRecord {
    pub fn write_two_bytes(&self, stream: &mut dyn ByteStream) {
        stream.write_bytes(&self.byte_04.to_le_bytes());
        stream.write_bytes(&self.byte_05.to_le_bytes());
    }
}

// ---- tagged stream writes of the two bytes at +0x04 and +0x05 ----

pub trait TaggedStream {
    fn write_tagged(&mut self, bytes: &[u8], tag: i32);
}

impl TwoByteRecord {
    pub fn write_two_bytes_tagged(&self, stream: &mut dyn TaggedStream) {
        stream.write_tagged(&self.byte_04.to_le_bytes(), 0);
        stream.write_tagged(&self.byte_05.to_le_bytes(), 0);
    }
}

// ---- write first, second, then the flags byte ----

pub struct PairAndFlagsRecord {
    pub field_00: u32,
    pub field_04: u32,
    pub first: u32,
    pub field_0c: u32,
    pub second: u32,
    pub flags: u8,
}

impl PairAndFlagsRecord {
    pub fn write_pair_and_flags(&self, writer: &mut dyn TaggedStream) {
        writer.write_tagged(&self.first.to_le_bytes(), 0);
        writer.write_tagged(&self.second.to_le_bytes(), 0);
        writer.write_tagged(&self.flags.to_le_bytes(), 0);
    }
}

// ---- chunk lookup with an override child ----

pub trait ChunkChild {
    fn lookup_chunk(&mut self, chunk_id: i32) -> i32;
}

pub struct ChunkLookupOwner {
    pub field_00: i32,
    pub child: Option<Box<dyn ChunkChild>>,
}

impl ChunkLookupOwner {
    pub fn lookup_make_package(&mut self, global_lookup: &mut dyn FnMut(i32) -> i32) -> i32 {
        let mut result = global_lookup(0x4d41_4b50);
        if let Some(child) = self.child.as_mut() {
            result = child.lookup_chunk(0x3244_4c50);
        }
        result
    }
    pub fn lookup_decal_package(
        &mut self,
        global_lookup: &mut dyn FnMut(u32) -> u64,
    ) -> u64 {
        let result = global_lookup(0x4445_4b50);
        if let Some(child) = self.child.as_mut() {
            return child.lookup_chunk(0x3244_4c50) as u64;
        }
        result
    }
}

// ---- clear two fields, then notify the inner object with 1 ----

pub trait InnerNotifier {
    fn notify(&mut self, value: i32) -> i32;
}

pub struct NotifyingRecord {
    pub field_00: i32,
    pub inner: Option<Box<dyn InnerNotifier>>,
    pub field_08: i32,
}

impl NotifyingRecord {
    pub fn clear_and_notify(&mut self) {
        self.field_00 = 0;
        self.field_08 = 0;
        let inner = self.inner.as_mut();
        if let Some(inner) = inner {
            inner.notify(1);
        }
    }
}

// ---- constructor: first word 0, second word copied from source ----

pub struct SourceCopiedRecord {
    pub field_04: i32,
    pub field_08: i32,
}

impl SourceCopiedRecord {
    pub fn from_source(source: &i32) -> Self {
        Self {
            field_04: 0,
            field_08: *source,
        }
    }
}

// ---- probe with the stored pointer; on success set the byte at +0x14 ----

pub trait ProbeTarget {
    fn probe(&mut self, arg: u64) -> i32;
}

pub struct ProbingRecord {
    pub pad_00: [u8; 0x14],
    pub byte_14: u8,
    pub pad_15: [u8; 0xf7],
    pub stored: u64,
}

impl ProbingRecord {
    pub fn probe_and_mark(&mut self, target: &mut dyn ProbeTarget) -> i32 {
        let result = target.probe(self.stored);
        if result as u8 != 0 {
            self.byte_14 = 1;
        }
        result
    }
}

// ---- lazy object fetch, then a checked cast through two type tags ----

pub struct LazyCastRecord {
    pub field_00: u32,
    pub id: u32,
    pub field_08: u32,
    pub field_0c: u32,
    pub field_10: u32,
    pub field_14: u32,
    pub field_18: u32,
    pub object: Option<u64>,
}

impl LazyCastRecord {
    pub fn fetch_and_cast(
        &mut self,
        fetch: &mut dyn FnMut(u32) -> Option<u64>,
        cast: &mut dyn FnMut(Option<u64>, i32, u32, u32, i32) -> Option<u64>,
        tag_a: u32,
        tag_b: u32,
    ) -> Option<u64> {
        let mut value = self.object;
        if value.is_none() {
            value = fetch(self.id);
        }
        cast(value, 0, tag_a, tag_b, 0)
    }
}

// ---- mode switch: on change, store the mode and zero the value ----

pub struct ModeState {
    pub mode: u8,
    pub byte_01: u8,
    pub byte_02: u8,
    pub byte_03: u8,
    pub value: u32,
}

impl ModeState {
    pub fn set_mode(&mut self, requested: u32) {
        if self.mode as u32 != requested {
            self.mode = requested as u8;
            match self.mode {
                0 => self.value = 0,
                1 => self.value = 0,
                2 => self.value = 0,
                _ => {}
            }
        }
    }
}

// ---- bitfield byte at +0x1c: bit 6 of the byte (the flag field) ----

pub struct BitfieldByteRecord {
    pub field_00: i32,
    pub field_04: i32,
    pub field_08: i32,
    pub field_0c: i32,
    pub field_10: i32,
    pub field_14: i32,
    pub field_18: i32,
    pub byte_1c: u8,
}

impl BitfieldByteRecord {
    pub fn flag_bit(&self) -> u8 {
        (self.byte_1c >> 6) & 1
    }
}

// ---- clearing a global singleton pointer releases the old pointee ----

pub fn clear_singleton_pointer<T>(
    slot: &mut Option<T>,
    release: &mut dyn FnMut(T),
) {
    if let Some(old) = slot.take() {
        release(old);
    }
}

// ---- indexed walk over a linked list of optional items ----

pub struct ListNode<T> {
    pub item: Option<T>,
    pub next: Option<Box<ListNode<T>>>,
}

impl<T> ListNode<T> {
    pub fn item_at(&self, index: u32) -> Option<&T> {
        let mut i = 0u32;
        let mut cur = self;
        loop {
            if cur.next.is_none() && cur.item.is_none() {
                return None;
            }
            if i == index {
                return cur.item.as_ref();
            }
            match cur.next.as_deref() {
                Some(next) => cur = next,
                None => return None,
            }
            i += 1;
        }
    }
}

// ---- child probe: first non-null result wins, else the child itself ----

pub trait ProbeChild {
    fn probe(&mut self) -> Option<u64>;
}

pub struct ChildHolder {
    pub field_00: i32,
    pub field_04: i32,
    pub field_08: i32,
    pub field_0c: i32,
    pub field_10: i32,
    pub field_14: i32,
    pub field_18: i32,
    pub field_1c: i32,
    pub field_20: i32,
    pub child: Option<Box<dyn ProbeChild>>,
    pub child_id: u64,
}

impl ChildHolder {
    pub fn probed_child(&mut self) -> Option<u64> {
        if let Some(child) = self.child.as_mut() {
            if child.probe().is_some() {
                // canon calls the probe a second time and returns that
                return child.probe();
            }
            return Some(self.child_id);
        }
        None
    }
}

// ---- five-part inequality in field order second, first, third, fourth, value ----

pub struct FivePartValue {
    pub first: u8,
    pub second: u8,
    pub third: u8,
    pub fourth: u8,
    pub value: u32,
}

impl FivePartValue {
    pub fn differs_from(&self, other: Option<&Self>) -> bool {
        let other = match other {
            None => return true,
            Some(o) => o,
        };
        if self.second != other.second {
            return true;
        }
        if self.first != other.first {
            return true;
        }
        if self.third != other.third {
            return true;
        }
        if self.fourth != other.fourth {
            return true;
        }
        if self.value != other.value {
            return true;
        }
        false
    }
}

// ---- checked cast of the input, then copy the two bytes ----

#[derive(Clone, Copy)]
pub struct TwoByteValue {
    pub field_00: i32,
    pub first: u8,
    pub second: u8,
}

impl TwoByteValue {
    pub fn copy_bytes_from_cast(
        &mut self,
        input: u64,
        cast: &mut dyn FnMut(u64, i32, u32, u32, i32) -> Option<TwoByteValue>,
        tag_a: u32,
        tag_b: u32,
    ) {
        if let Some(other) = cast(input, 0, tag_a, tag_b, 0) {
            self.first = other.first;
            self.second = other.second;
        }
    }
}

// ---- stream record: write value08, value10, enabled ----

pub struct StreamRecord {
    pub field_00: u32,
    pub field_04: u32,
    pub value_08: u32,
    pub field_0c: u32,
    pub value_10: u32,
    pub enabled: u8,
}

impl StreamRecord {
    pub fn write_record(&self, stream: &mut dyn ByteStream) {
        stream.write_bytes(&self.value_08.to_le_bytes());
        stream.write_bytes(&self.value_10.to_le_bytes());
        stream.write_bytes(&self.enabled.to_le_bytes());
    }
}

// ---- table lookup: index <= 72, entry text or the fallback string ----

pub struct TextEntry {
    pub field_00: i32,
    pub field_04: i32,
    pub field_08: i32,
    pub field_0c: i32,
    pub field_10: i32,
    pub field_14: i32,
    pub field_18: i32,
    pub field_1c: i32,
    pub field_20: i32,
    pub field_24: i32,
    pub field_28: i32,
    pub field_2c: i32,
    pub text: Option<String>,
}

pub fn lookup_entry_text<'a>(
    table: &'a [Option<&'a TextEntry>],
    index: u32,
    fallback: &'a str,
) -> Option<&'a str> {
    if index <= 72 {
        if let Some(entry) = table.get(index as usize).copied().flatten() {
            let value = entry.text.as_deref();
            return Some(value.unwrap_or(fallback));
        }
    }
    None
}

// ---- table swap guard: swap in the first table, run, swap back ----

pub struct TableState<T> {
    pub table: T,
}

pub fn with_swapped_table<T: Clone>(
    state: &mut TableState<T>,
    first_table: T,
    second_table: T,
    body: &mut dyn FnMut(&mut TableState<T>),
) {
    state.table = first_table;
    body(state);
    state.table = second_table;
}

// ---- flagged union value: flag bit 2 selects the linked record's float ----

pub struct LinkedFloatRecord {
    pub field_00: i32,
    pub field_04: i32,
    pub field_08: i32,
    pub field_0c: i32,
    pub field_10: i32,
    pub field_14: i32,
    pub field_18: i32,
    pub field_1c: i32,
    pub field_20: i32,
    pub value: f32,
}

pub struct FlaggedFloat {
    pub flags: u32,
    pub own_value: f32,
    pub linked: Option<Box<LinkedFloatRecord>>,
}

impl FlaggedFloat {
    pub fn current_value(&self) -> f32 {
        let mut result = 0.0f32;
        if self.flags & 4 != 0 {
            if let Some(linked) = &self.linked {
                result = linked.value;
            }
        } else {
            result = self.own_value;
        }
        result
    }
}
