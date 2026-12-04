//! Idle-collection and small forwarding bodies: the idle form
//! collection (construction, copy, comparison, removal, scans,
//! entry resolution and chunk loading), the equip-type name
//! table lookup, the single-value components compared and copied
//! through runtime casts, the stored-text save and comparison,
//! and the small virtual / map / sequence forwarders.

use crate::form_core::RecordSaveBuffer;

/// A component holding one dword at +0x04, written on save as a
/// chunk value under the 'TYPE' tag.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TypedChunkComponent {
    /// The dword at +0x04.
    pub value_type: u32,
}

impl TypedChunkComponent {
    /// Save the held type: the chunk-value writer is called with
    /// the 'TYPE' tag and the held dword.
    pub fn save_type_chunk(&self, buffer: &mut RecordSaveBuffer) {
        buffer.write_chunk_value(0x5059_5445, self.value_type);
    }
}

/// A component holding one dword at +0x04, compared against the
/// same component reached through a runtime cast.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CastComparedValue {
    /// The dword at +0x04.
    pub value_04: u32,
}

impl CastComparedValue {
    /// Whether this value differs from a cast source's: a failed
    /// cast counts as differing; otherwise the two dwords at
    /// +0x04 are compared.
    pub fn value_differs_from_casted(&self, casted: Option<&CastComparedValue>) -> bool {
        match casted {
            None => true,
            Some(casted) => self.value_04 != casted.value_04,
        }
    }
}

/// A component holding one dword at +0x04, zeroed by its
/// constructor (the constructor also installs the class table,
/// which the port does not carry).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PlainValueComponent {
    /// The dword at +0x04.
    pub value_04: u32,
}

impl PlainValueComponent {
    /// Construct: the dword at +0x04 starts at zero.
    pub fn new() -> Self {
        Self { value_04: 0 }
    }
}

/// The name of an equip type by index: the global name table
/// holds up to fourteen entries; an index above thirteen, a
/// missing entry, or a missing name all read as the empty
/// string.
pub fn equip_type_name<'a>(table: &[Option<&'a str>], index: u32) -> &'a str {
    if index <= 13 {
        if let Some(entry) = table.get(index as usize) {
            if let Some(name) = entry {
                return name;
            }
        }
    }
    ""
}

/// A small field block: a flag byte at +0x04, a second flag byte
/// at +0x05, a dword at +0x08, and a float at +0x0c.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ResettableFields {
    /// The byte at +0x04.
    pub flag_04: u8,
    /// The byte at +0x05.
    pub flag_05: u8,
    /// The dword at +0x08.
    pub value_08: u32,
    /// The float at +0x0c.
    pub value_0c: f32,
}

impl ResettableFields {
    /// Reset every field, in the original order: the float at
    /// +0x0c, the bytes at +0x04 and +0x05, then the dword at
    /// +0x08.
    pub fn reset_fields(&mut self) {
        self.value_0c = 0.0;
        self.flag_04 = 0;
        self.flag_05 = 0;
        self.value_08 = 0;
    }
}

/// A field block holding one owned dword at +0x08, released
/// through the global allocator, with a flag byte at +0x05.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OwnedFieldHolder {
    /// The byte at +0x05.
    pub flag_05: u8,
    /// The owned dword at +0x08 (an allocation token in the
    /// port; zero is the null allocation).
    pub owned_08: u32,
}

impl OwnedFieldHolder {
    /// Release the held allocation: the allocator release runs
    /// on the held token unconditionally, then the byte at +0x05
    /// is cleared, then the dword at +0x08 is cleared.
    pub fn release_owned(&mut self, release: &dyn Fn(u32)) {
        release(self.owned_08);
        self.flag_05 = 0;
        self.owned_08 = 0;
    }
}

/// The host side of an idle-entry scan: the checks an actor and
/// an entry perform on each other.
pub trait IdleEntryScanner {
    /// The actor-side check, called with one entry.
    fn actor_accepts(&self, entry: u32) -> bool;
    /// The entry-side check, called with the target; the
    /// original always passes `true` for its last argument.
    fn entry_accepts(&self, entry: u32, target: usize) -> bool;
}

/// An append target for collected entries: entry storage at
/// +0x04 and the count of already-filled slots at +0x0c.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EntryArray {
    /// The entry storage.
    pub data: Vec<u32>,
    /// How many slots are already filled.
    pub size: usize,
}

impl EntryArray {
    /// Reserve the next append slot and return its index (the
    /// append-index call of the original).
    fn reserve(&mut self) -> usize {
        if self.size >= self.data.len() {
            self.data.push(0);
        }
        let index = self.size;
        self.size += 1;
        index
    }
}

/// The form an idle collection is resolved against: the file
/// value its file call returns for index -1, its name token, and
/// the form ID dword at +0x0c.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IdleOwnerForm {
    /// The form's file value.
    pub file: u32,
    /// The form's name token.
    pub name: usize,
    /// The form's form ID.
    pub form_id: u32,
}

/// One idle form as the resolution lookup returns it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResolvedIdle {
    /// The idle form's token (the value stored into the entry).
    pub token: u32,
    /// Whether the idle has an animation file.
    pub has_animation: bool,
    /// The idle form's name token.
    pub name: usize,
}

/// The host side of idle-entry resolution: form-ID resolution,
/// the form lookup plus cast, and the two master-file reports.
pub trait IdleResolveHost {
    /// Resolve a stored form ID against the owner's file (the
    /// resolved ID replaces the stored one for the lookup).
    fn resolve_form_id(&self, id: u32, file: u32) -> u32;
    /// Look a form up by its resolved ID and cast it to an idle
    /// form; `None` is a failed lookup or cast.
    fn lookup_idle(&self, id: u32) -> Option<ResolvedIdle>;
    /// Report an idle that has no animation file.
    fn report_idle_without_animation(&self, idle_name: usize, form_name: usize, form_id: u32);
    /// Report an idle that could not be found.
    fn report_idle_not_found(&self, id: u32, form_name: usize, form_id: u32);
}

/// A chunk file as the idle-collection load sees it.
pub trait IdleChunkFile {
    /// The current chunk's tag.
    fn chunk_tag(&mut self) -> u32;
    /// The current chunk's size (the file's stored size field).
    fn chunk_size(&self) -> u32;
    /// Read raw bytes into the given buffer.
    fn read_bytes(&mut self, out: &mut [u8]);
    /// Read one dword value.
    fn read_u32(&mut self) -> u32;
    /// Whether the file's byte-swap flag is set.
    fn needs_swap(&self) -> bool;
}

/// An idle form collection: a flag byte at +0x04, the entry
/// count as a byte at +0x05, the entry array at +0x08 (four-byte
/// entries, held here as the vector itself, whose length is the
/// count), and a timer float at +0x0c.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IdleCollection {
    /// The flag byte at +0x04.
    pub flag_byte: u8,
    /// The entries at +0x08.
    pub entries: Vec<u32>,
    /// The float at +0x0c.
    pub timer: f32,
}

impl IdleCollection {
    /// Construct an empty collection, in the original order:
    /// the float at +0x0c is zeroed first, then the flag byte,
    /// the count, and the entry array (the class table install
    /// is not carried).
    pub fn new() -> Self {
        Self {
            flag_byte: 0,
            entries: Vec::new(),
            timer: 0.0,
        }
    }

    /// Bit zero of the flag byte, as an unsigned value.
    pub fn first_flag_bit(&self) -> u32 {
        (self.flag_byte & 1) as u32
    }

    /// Copy from another collection reached through a runtime
    /// cast: a failed cast copies nothing. The flag byte is
    /// copied first, the old entry array is released and the
    /// count zeroed, a non-zero source count copies the source
    /// entries, and the timer is copied last.
    pub fn copy_from_component(&mut self, other: Option<&IdleCollection>) {
        let Some(other) = other else {
            return;
        };
        self.flag_byte = other.flag_byte;
        self.entries = Vec::new();
        if !other.entries.is_empty() {
            self.entries = other.entries.clone();
        }
        self.timer = other.timer;
    }

    /// Whether this collection differs from another reached
    /// through a runtime cast: a failed cast counts as
    /// differing; then the flag byte, the count byte, and the
    /// timer float are compared in order; finally, when both
    /// entry arrays are present, their bytes are compared over
    /// this collection's count.
    pub fn differs_from_component(&self, other: Option<&IdleCollection>) -> bool {
        let Some(other) = other else {
            return true;
        };
        if self.flag_byte != other.flag_byte {
            return true;
        }
        if self.entries.len() != other.entries.len() {
            return true;
        }
        if self.timer != other.timer {
            return true;
        }
        if !self.entries.is_empty()
            && !other.entries.is_empty()
            && self.entries != other.entries
        {
            return true;
        }
        false
    }

    /// Remove the entry at `index`: an index at or past the
    /// count changes nothing; a count of one empties the
    /// collection; otherwise the remaining entries are kept in
    /// order without the removed one and the count drops by
    /// one.
    pub fn remove_at(&mut self, index: u32) {
        let count = self.entries.len();
        if (index as usize) >= count {
            return;
        }
        if count == 1 {
            self.entries = Vec::new();
            return;
        }
        self.entries.remove(index as usize);
    }

    /// Whether any entry matches: a missing actor matches
    /// nothing; entries are scanned in order, null entries are
    /// skipped, and the first entry the actor accepts whose own
    /// check also passes ends the scan.
    pub fn any_entry_matches(
        &self,
        actor: Option<&dyn IdleEntryScanner>,
        target: usize,
    ) -> bool {
        let Some(actor) = actor else {
            return false;
        };
        for &entry in &self.entries {
            if entry != 0
                && actor.actor_accepts(entry)
                && actor.entry_accepts(entry, target)
            {
                return true;
            }
        }
        false
    }

    /// Collect every matching entry into an optional output
    /// array and return how many matched: matches are stored at
    /// the running match index while it is below the output's
    /// already-filled size, and through the output's
    /// append-index reservation from then on.
    pub fn collect_entries(
        &self,
        actor: Option<&dyn IdleEntryScanner>,
        target: usize,
        out: Option<&mut EntryArray>,
    ) -> u32 {
        let mut out = out;
        let mut found: u32 = 0;
        let Some(actor) = actor else {
            return 0;
        };
        let existing = out.as_ref().map_or(0, |array| array.size);
        for &entry in &self.entries {
            if entry != 0
                && actor.actor_accepts(entry)
                && actor.entry_accepts(entry, target)
            {
                if let Some(array) = out.as_deref_mut() {
                    if (found as usize) < existing {
                        array.data[found as usize] = entry;
                    } else {
                        let index = array.reserve();
                        array.data[index] = entry;
                    }
                }
                found += 1;
            }
        }
        found
    }

    /// Resolve every stored entry against an owner form: each
    /// entry's ID is resolved through the owner's file, looked
    /// up, and cast; a cast idle with an animation file replaces
    /// the entry. A cast idle without one, or a failed lookup,
    /// is reported and the entry is removed, and the same index
    /// is then retried with the entry that followed it.
    pub fn resolve_entries(&mut self, form: &IdleOwnerForm, host: &dyn IdleResolveHost) {
        let mut index = 0usize;
        while index < self.entries.len() {
            let id = self.entries[index];
            let resolved = host.resolve_form_id(id, form.file);
            match host.lookup_idle(resolved) {
                Some(idle) if idle.has_animation => {
                    self.entries[index] = idle.token;
                    index += 1;
                }
                Some(idle) => {
                    host.report_idle_without_animation(idle.name, form.name, form.form_id);
                    self.remove_at(index as u32);
                }
                None => {
                    host.report_idle_not_found(resolved, form.name, form.form_id);
                    self.remove_at(index as u32);
                }
            }
        }
    }

    /// Load one chunk into the collection. Only the six idle
    /// tags are handled; any other tag returns at once. The
    /// count chunk reads a single byte when the chunk size is
    /// one and a dword (whose low byte is the count) otherwise,
    /// then replaces the entry array with zeroed entries when
    /// the count is non-zero. The entries chunk reads the raw
    /// entries when the array is present and the chunk size is
    /// exactly the count times four, byte-swapping every entry
    /// when the file's swap flag is set. The flags chunk reads
    /// one byte into the flag byte; the timer chunk reads one
    /// dword into the timer field's bits. The remaining two
    /// accepted tags have no body.
    pub fn load_chunk(&mut self, file: &mut dyn IdleChunkFile) {
        let tag = file.chunk_tag();
        match tag {
            0x464c_4449 | 0x414c_4449 | 0x424c_4449 | 0x434c_4449 | 0x4e4c_4449
            | 0x544c_4449 => {}
            _ => return,
        }
        match tag {
            0x434c_4449 => {
                let count = if file.chunk_size() == 1 {
                    let mut byte = [0u8; 1];
                    file.read_bytes(&mut byte);
                    byte[0]
                } else {
                    file.read_u32() as u8
                };
                if count != 0 {
                    self.entries = vec![0; count as usize];
                } else {
                    self.entries = Vec::new();
                }
            }
            0x414c_4449 => {
                if !self.entries.is_empty()
                    && file.chunk_size() == (self.entries.len() as u32) * 4
                {
                    let mut bytes = vec![0u8; self.entries.len() * 4];
                    file.read_bytes(&mut bytes);
                    for (slot, raw) in self
                        .entries
                        .iter_mut()
                        .zip(bytes.chunks_exact(4))
                    {
                        *slot = u32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]);
                    }
                    if file.needs_swap() {
                        for entry in &mut self.entries {
                            *entry = entry.swap_bytes();
                        }
                    }
                }
            }
            0x464c_4449 => {
                let mut byte = [0u8; 1];
                file.read_bytes(&mut byte);
                self.flag_byte = byte[0];
            }
            0x544c_4449 => {
                self.timer = f32::from_bits(file.read_u32());
            }
            _ => {}
        }
    }
}

/// A target reached through the object at +0x04: its first
/// class-table slot.
pub trait FirstSlotTarget {
    /// The first class-table slot call.
    fn call_first_slot(&self);
}

/// A holder whose object at +0x04 receives a tail call to its
/// first class-table slot.
pub struct FirstSlotHolder {
    /// The object at +0x04.
    pub target: Box<dyn FirstSlotTarget>,
}

impl FirstSlotHolder {
    /// Call the held object's first class-table slot.
    pub fn call_target_first_slot(&self) {
        self.target.call_first_slot();
    }
}

/// A target reached through the object at +0x04: its
/// class-table slot at +0x04, returning an int.
pub trait SecondSlotTarget {
    /// The class-table slot call at +0x04.
    fn call_second_slot(&self) -> i32;
}

/// A holder returning its held object's second-slot result.
pub struct SecondSlotHolder {
    /// The object at +0x04.
    pub target: Box<dyn SecondSlotTarget>,
}

impl SecondSlotHolder {
    /// The held object's class-table slot at +0x04, called on
    /// the held object; its result is returned unchanged.
    pub fn target_second_slot_result(&self) -> i32 {
        self.target.call_second_slot()
    }
}

/// A stored text: its characters (a missing character pointer
/// reads as the empty string) and the length word at +0x0c,
/// where the word 0xffff means the length is taken from the
/// characters themselves.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StoredText {
    /// The character pointer at +0x08, as text.
    pub characters: Option<String>,
    /// The length word at +0x0c.
    pub length_word: u16,
}

impl StoredText {
    fn characters_or_empty(&self) -> &str {
        self.characters.as_deref().unwrap_or("")
    }

    fn length(&self) -> usize {
        if self.length_word == 0xffff {
            self.characters_or_empty().len()
        } else {
            self.length_word as usize
        }
    }

    /// Save the text through the stream writer: nothing is
    /// written when the length is zero; otherwise the writer is
    /// called with the stream, the characters (the empty string
    /// when there are none), and the length plus one.
    pub fn save_text(&self, stream: usize, write: &mut dyn FnMut(usize, &str, u32)) {
        let length = self.length();
        if length != 0 {
            write(stream, self.characters_or_empty(), length as u32 + 1);
        }
    }
}

/// Fold one byte the way the original compare does: only
/// 'A' through 'Z' gain 0x20.
fn fold_compare_byte(byte: u8) -> u8 {
    if (b'A'..=b'Z').contains(&byte) {
        byte + 0x20
    } else {
        byte
    }
}

/// Whether two texts are equal under the original's
/// case-insensitive compare.
fn texts_equal_case_insensitive(first: &str, second: &str) -> bool {
    first
        .bytes()
        .map(fold_compare_byte)
        .eq(second.bytes().map(fold_compare_byte))
}

/// A text-holding component: its character pointer at +0x08 (a
/// missing pointer reads as the empty string), compared and
/// copied through runtime casts to the same component.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TextComponent {
    /// The character pointer at +0x08, as text.
    pub characters: Option<String>,
}

impl TextComponent {
    fn characters_or_empty(&self) -> &str {
        self.characters.as_deref().unwrap_or("")
    }

    /// Whether this component's characters differ from a cast
    /// source's: a failed cast counts as differing; otherwise
    /// the two character strings (each reading as the empty
    /// string when missing) are compared with the
    /// case-insensitive compare, and a non-zero compare result
    /// means they differ.
    pub fn characters_differ_from_casted(&self, casted: Option<&TextComponent>) -> bool {
        let Some(casted) = casted else {
            return true;
        };
        !texts_equal_case_insensitive(
            self.characters_or_empty(),
            casted.characters_or_empty(),
        )
    }

    /// Copy the characters from a cast source: a failed cast
    /// changes nothing; on success this component's characters
    /// are set from the source's, a missing source pointer
    /// reading as the empty string.
    pub fn copy_characters_from_casted(&mut self, casted: Option<&TextComponent>) {
        if let Some(casted) = casted {
            self.characters = Some(casted.characters_or_empty().to_string());
        }
    }
}

/// A holder of one flag word at +0x0c.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FlagWordHolder {
    /// The word at +0x0c.
    pub flags: u16,
}

impl FlagWordHolder {
    /// The flag query: one when the word's 0x20 bit is set and
    /// its 0x40 bit is clear, zero otherwise.
    pub fn flag_query_result(&self) -> i32 {
        if (self.flags & 0x20) != 0 && (self.flags & 0x40) == 0 {
            1
        } else {
            0
        }
    }
}

/// A sequence receiver: the object the sequence forwarder
/// calls.
pub trait SequenceReceiver {
    /// The receiver's sequence call; the forwarder always
    /// passes `false` for the last argument.
    fn receive_sequence(
        &mut self,
        first: usize,
        second: i32,
        third: f32,
        fourth: f32,
        fifth: i32,
        immediate: bool,
    );
}

/// Forward a sequence event to a receiver: the receiver's
/// sequence call runs with the five forwarded values and a
/// trailing `false`.
pub fn forward_sequence(
    receiver: &mut dyn SequenceReceiver,
    first: usize,
    second: i32,
    third: f32,
    fourth: f32,
    fifth: i32,
) {
    receiver.receive_sequence(first, second, third, fourth, fifth, false);
}

/// An object with a set-value entry point (its class-table
/// slot at +0x8c).
pub trait SetValueTarget {
    /// Set the object's value; the forwarder always passes
    /// zero for the second argument.
    fn set_value(&mut self, value: f32, mode: u32);
}

/// Forward a value to an object: its set-value entry point is
/// called with the value and a trailing zero.
pub fn forward_set_value(target: &mut dyn SetValueTarget, value: f32) {
    target.set_value(value, 0);
}

/// A form record as the kind check sees it: its kind byte at
/// +0x04.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FormKindRecord {
    /// The kind byte at +0x04.
    pub kind: u8,
}

/// Whether a form record's kind is one of the accepted kinds:
/// a missing record is not accepted; kinds 21, 23, 27, and 28
/// are accepted and every other kind is not.
pub fn form_kind_is_accepted(record: Option<&FormKindRecord>) -> bool {
    let Some(record) = record else {
        return false;
    };
    matches!(record.kind, 21 | 23 | 27 | 28)
}

/// A key as the sequence-map lookup sees it: the key value is
/// its first dword.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SequenceKey {
    /// The dword at +0x00.
    pub key_value: u32,
}

/// A key-to-value map: a lookup reports the stored value for a
/// key, or nothing.
pub trait SequenceMap {
    /// Look a key up in the map.
    fn lookup(&self, key: u32) -> Option<usize>;
}

/// An owner of a sequence map at +0x50.
pub struct SequenceMapOwner {
    /// The map at +0x50.
    pub map: Box<dyn SequenceMap>,
}

impl SequenceMapOwner {
    /// The sequence stored for a key: the map is queried with
    /// the key's first dword; a hit returns the stored value
    /// and a miss returns zero.
    pub fn sequence_for_key(&self, key: &SequenceKey) -> usize {
        self.map.lookup(key.key_value).unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn save_type_chunk_writes_type_tag_and_held_value() {
        let component = TypedChunkComponent { value_type: 7 };
        let mut buffer = RecordSaveBuffer::default();
        component.save_type_chunk(&mut buffer);
        // Chunk header: tag then size word, then the value.
        assert_eq!(&buffer.data[0..4], &0x5059_5445u32.to_le_bytes());
        assert_eq!(&buffer.data[6..10], &7u32.to_le_bytes());
    }

    #[test]
    fn cast_compared_value_differs() {
        let value = CastComparedValue { value_04: 3 };
        assert!(value.value_differs_from_casted(None));
        assert!(!value.value_differs_from_casted(Some(&CastComparedValue {
            value_04: 3
        })));
        assert!(value.value_differs_from_casted(Some(&CastComparedValue {
            value_04: 4
        })));
    }

    #[test]
    fn plain_value_component_starts_zeroed() {
        assert_eq!(PlainValueComponent::new().value_04, 0);
    }

    #[test]
    fn equip_type_name_reads_table_with_empty_fallbacks() {
        let table: [Option<&str>; 14] = [
            Some("first"),
            None,
            Some("third"),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            Some("last"),
        ];
        assert_eq!(equip_type_name(&table, 0), "first");
        assert_eq!(equip_type_name(&table, 1), "");
        assert_eq!(equip_type_name(&table, 2), "third");
        assert_eq!(equip_type_name(&table, 13), "last");
        assert_eq!(equip_type_name(&table, 14), "");
        assert_eq!(equip_type_name(&table, u32::MAX), "");
    }

    #[test]
    fn resettable_fields_reset_to_zero() {
        let mut fields = ResettableFields {
            flag_04: 1,
            flag_05: 2,
            value_08: 3,
            value_0c: 4.5,
        };
        fields.reset_fields();
        assert_eq!(
            fields,
            ResettableFields {
                flag_04: 0,
                flag_05: 0,
                value_08: 0,
                value_0c: 0.0,
            }
        );
    }

    #[test]
    fn owned_field_holder_releases_then_clears() {
        let released = RefCell::new(Vec::new());
        let mut holder = OwnedFieldHolder {
            flag_05: 9,
            owned_08: 0x1234,
        };
        holder.release_owned(&|token| released.borrow_mut().push(token));
        assert_eq!(*released.borrow(), vec![0x1234]);
        assert_eq!(holder.flag_05, 0);
        assert_eq!(holder.owned_08, 0);
    }

    #[test]
    fn idle_collection_new_is_empty() {
        let collection = IdleCollection::new();
        assert_eq!(collection.flag_byte, 0);
        assert!(collection.entries.is_empty());
        assert_eq!(collection.timer, 0.0);
    }

    #[test]
    fn idle_collection_first_flag_bit() {
        let mut collection = IdleCollection::new();
        collection.flag_byte = 0b1010;
        assert_eq!(collection.first_flag_bit(), 0);
        collection.flag_byte = 0b0101;
        assert_eq!(collection.first_flag_bit(), 1);
    }

    #[test]
    fn idle_collection_copy_replaces_entries_and_timer() {
        let mut target = IdleCollection {
            flag_byte: 1,
            entries: vec![9, 9, 9],
            timer: 1.0,
        };
        let source = IdleCollection {
            flag_byte: 2,
            entries: vec![5, 6],
            timer: 2.5,
        };
        target.copy_from_component(Some(&source));
        assert_eq!(target.flag_byte, 2);
        assert_eq!(target.entries, vec![5, 6]);
        assert_eq!(target.timer, 2.5);
        // A failed cast copies nothing.
        target.copy_from_component(None);
        assert_eq!(target.entries, vec![5, 6]);
        // An empty source empties the target but still copies
        // the flag and the timer.
        let empty = IdleCollection {
            flag_byte: 3,
            entries: Vec::new(),
            timer: 7.0,
        };
        target.copy_from_component(Some(&empty));
        assert_eq!(target.flag_byte, 3);
        assert!(target.entries.is_empty());
        assert_eq!(target.timer, 7.0);
    }

    #[test]
    fn idle_collection_difference_checks_fields_in_order() {
        let base = IdleCollection {
            flag_byte: 1,
            entries: vec![4, 5],
            timer: 1.5,
        };
        assert!(base.differs_from_component(None));
        assert!(!base.differs_from_component(Some(&base.clone())));
        let mut other = base.clone();
        other.flag_byte = 2;
        assert!(base.differs_from_component(Some(&other)));
        let mut other = base.clone();
        other.entries = vec![4];
        assert!(base.differs_from_component(Some(&other)));
        let mut other = base.clone();
        other.timer = 2.5;
        assert!(base.differs_from_component(Some(&other)));
        let mut other = base.clone();
        other.entries = vec![4, 6];
        assert!(base.differs_from_component(Some(&other)));
        // NaN timers differ, as the unordered compare does.
        let mut nan = base.clone();
        nan.timer = f32::NAN;
        assert!(nan.differs_from_component(Some(&nan.clone())));
    }

    #[test]
    fn idle_collection_remove_at() {
        let mut collection = IdleCollection {
            flag_byte: 0,
            entries: vec![10, 20, 30],
            timer: 0.0,
        };
        collection.remove_at(3);
        assert_eq!(collection.entries, vec![10, 20, 30]);
        collection.remove_at(1);
        assert_eq!(collection.entries, vec![10, 30]);
        collection.remove_at(0);
        assert_eq!(collection.entries, vec![30]);
        collection.remove_at(0);
        assert!(collection.entries.is_empty());
        collection.remove_at(0);
        assert!(collection.entries.is_empty());
    }

    struct AcceptScanner {
        accepted: Vec<u32>,
        playable: Vec<u32>,
    }

    impl IdleEntryScanner for AcceptScanner {
        fn actor_accepts(&self, entry: u32) -> bool {
            self.accepted.contains(&entry)
        }
        fn entry_accepts(&self, entry: u32, _target: usize) -> bool {
            self.playable.contains(&entry)
        }
    }

    #[test]
    fn idle_collection_any_entry_matches() {
        let collection = IdleCollection {
            flag_byte: 0,
            entries: vec![0, 5, 6],
            timer: 0.0,
        };
        assert!(!collection.any_entry_matches(None, 0));
        let scanner = AcceptScanner {
            accepted: vec![5, 6],
            playable: vec![6],
        };
        assert!(collection.any_entry_matches(Some(&scanner), 0));
        let scanner = AcceptScanner {
            accepted: vec![5],
            playable: vec![6],
        };
        assert!(!collection.any_entry_matches(Some(&scanner), 0));
    }

    #[test]
    fn idle_collection_collect_entries_fills_then_reserves() {
        let collection = IdleCollection {
            flag_byte: 0,
            entries: vec![5, 6, 7],
            timer: 0.0,
        };
        let scanner = AcceptScanner {
            accepted: vec![5, 6, 7],
            playable: vec![5, 6, 7],
        };
        let mut out = EntryArray {
            data: vec![99],
            size: 1,
        };
        let found = collection.collect_entries(Some(&scanner), 0, Some(&mut out));
        assert_eq!(found, 3);
        assert_eq!(out.data, vec![5, 6, 7]);
        assert_eq!(out.size, 3);
        // Without an actor nothing is found; without an output
        // the matches are only counted.
        assert_eq!(collection.collect_entries(None, 0, None), 0);
        assert_eq!(collection.collect_entries(Some(&scanner), 0, None), 3);
    }

    struct ResolveHost {
        resolved: Vec<(u32, u32)>,
        idles: Vec<(u32, Option<ResolvedIdle>)>,
        reports: RefCell<Vec<String>>,
    }

    impl IdleResolveHost for ResolveHost {
        fn resolve_form_id(&self, id: u32, _file: u32) -> u32 {
            self.resolved
                .iter()
                .find(|(stored, _)| *stored == id)
                .map_or(id, |(_, resolved)| *resolved)
        }
        fn lookup_idle(&self, id: u32) -> Option<ResolvedIdle> {
            self.idles
                .iter()
                .find(|(stored, _)| *stored == id)
                .and_then(|(_, idle)| *idle)
        }
        fn report_idle_without_animation(
            &self,
            idle_name: usize,
            form_name: usize,
            form_id: u32,
        ) {
            self.reports.borrow_mut().push(format!(
                "without {idle_name} {form_name} {form_id:#x}"
            ));
        }
        fn report_idle_not_found(&self, id: u32, form_name: usize, form_id: u32) {
            self.reports
                .borrow_mut()
                .push(format!("missing {id} {form_name} {form_id:#x}"));
        }
    }

    #[test]
    fn idle_collection_resolve_entries() {
        let host = ResolveHost {
            resolved: vec![(10, 110), (20, 120), (30, 130)],
            idles: vec![
                (
                    110,
                    Some(ResolvedIdle {
                        token: 1001,
                        has_animation: true,
                        name: 501,
                    }),
                ),
                (
                    120,
                    Some(ResolvedIdle {
                        token: 1002,
                        has_animation: false,
                        name: 502,
                    }),
                ),
                (130, None),
            ],
            reports: RefCell::new(Vec::new()),
        };
        let form = IdleOwnerForm {
            file: 3,
            name: 900,
            form_id: 0xabc,
        };
        let mut collection = IdleCollection {
            flag_byte: 0,
            entries: vec![10, 20, 30],
            timer: 0.0,
        };
        collection.resolve_entries(&form, &host);
        assert_eq!(collection.entries, vec![1001]);
        assert_eq!(
            *host.reports.borrow(),
            vec![
                "without 502 900 0xabc".to_string(),
                "missing 130 900 0xabc".to_string(),
            ]
        );
    }

    struct ChunkFile {
        tag: u32,
        size: u32,
        bytes: Vec<u8>,
        dword: u32,
        swap: bool,
    }

    impl IdleChunkFile for ChunkFile {
        fn chunk_tag(&mut self) -> u32 {
            self.tag
        }
        fn chunk_size(&self) -> u32 {
            self.size
        }
        fn read_bytes(&mut self, out: &mut [u8]) {
            out.copy_from_slice(&self.bytes[..out.len()]);
        }
        fn read_u32(&mut self) -> u32 {
            self.dword
        }
        fn needs_swap(&self) -> bool {
            self.swap
        }
    }

    fn chunk_file(tag: u32) -> ChunkFile {
        ChunkFile {
            tag,
            size: 0,
            bytes: Vec::new(),
            dword: 0,
            swap: false,
        }
    }

    #[test]
    fn idle_collection_load_chunk_rejects_unknown_tags() {
        let mut collection = IdleCollection {
            flag_byte: 1,
            entries: vec![7],
            timer: 1.0,
        };
        collection.load_chunk(&mut chunk_file(0x1234_5678));
        assert_eq!(collection.flag_byte, 1);
        assert_eq!(collection.entries, vec![7]);
    }

    #[test]
    fn idle_collection_load_count_chunk() {
        let mut collection = IdleCollection::new();
        // Size one: the count is a single byte.
        let mut file = chunk_file(0x434c_4449);
        file.size = 1;
        file.bytes = vec![3];
        collection.load_chunk(&mut file);
        assert_eq!(collection.entries, vec![0, 0, 0]);
        // Otherwise the count is the low byte of a dword.
        let mut file = chunk_file(0x434c_4449);
        file.size = 4;
        file.dword = 0x1_0002;
        collection.load_chunk(&mut file);
        assert_eq!(collection.entries, vec![0, 0]);
        // A zero count empties the collection.
        let mut file = chunk_file(0x434c_4449);
        file.size = 1;
        file.bytes = vec![0];
        collection.load_chunk(&mut file);
        assert!(collection.entries.is_empty());
    }

    #[test]
    fn idle_collection_load_entries_chunk_and_swap() {
        let mut collection = IdleCollection {
            flag_byte: 0,
            entries: vec![0, 0],
            timer: 0.0,
        };
        let mut file = chunk_file(0x414c_4449);
        file.size = 8;
        file.bytes = vec![1, 0, 0, 0, 2, 0, 0, 0];
        collection.load_chunk(&mut file);
        assert_eq!(collection.entries, vec![1, 2]);
        // A mismatched size reads nothing.
        let mut file = chunk_file(0x414c_4449);
        file.size = 4;
        file.bytes = vec![9, 0, 0, 0, 9, 0, 0, 0];
        collection.load_chunk(&mut file);
        assert_eq!(collection.entries, vec![1, 2]);
        // The swap flag byte-swaps every entry after the read.
        let mut file = chunk_file(0x414c_4449);
        file.size = 8;
        file.bytes = vec![1, 0, 0, 0, 2, 0, 0, 0];
        file.swap = true;
        collection.load_chunk(&mut file);
        assert_eq!(collection.entries, vec![0x0100_0000, 0x0200_0000]);
    }

    #[test]
    fn idle_collection_load_flags_and_timer_chunks() {
        let mut collection = IdleCollection::new();
        let mut file = chunk_file(0x464c_4449);
        file.bytes = vec![0x5a];
        collection.load_chunk(&mut file);
        assert_eq!(collection.flag_byte, 0x5a);
        let mut file = chunk_file(0x544c_4449);
        file.dword = 1.5f32.to_bits();
        collection.load_chunk(&mut file);
        assert_eq!(collection.timer, 1.5);
        // The two body-less tags change nothing.
        collection.load_chunk(&mut chunk_file(0x424c_4449));
        collection.load_chunk(&mut chunk_file(0x4e4c_4449));
        assert_eq!(collection.flag_byte, 0x5a);
        assert_eq!(collection.timer, 1.5);
    }

    #[test]
    fn slot_holders_forward_to_their_targets() {
        struct First(RefCell<bool>);
        impl FirstSlotTarget for First {
            fn call_first_slot(&self) {
                *self.0.borrow_mut() = true;
            }
        }
        let holder = FirstSlotHolder {
            target: Box::new(First(RefCell::new(false))),
        };
        holder.call_target_first_slot();

        struct Second;
        impl SecondSlotTarget for Second {
            fn call_second_slot(&self) -> i32 {
                -7
            }
        }
        let holder = SecondSlotHolder {
            target: Box::new(Second),
        };
        assert_eq!(holder.target_second_slot_result(), -7);
    }

    #[test]
    fn stored_text_saves_with_length_plus_one() {
        let calls = RefCell::new(Vec::new());
        let text = StoredText {
            characters: Some("abc".to_string()),
            length_word: 0xffff,
        };
        text.save_text(77, &mut |stream, characters, count| {
            calls
                .borrow_mut()
                .push((stream, characters.to_string(), count));
        });
        assert_eq!(
            *calls.borrow(),
            vec![(77, "abc".to_string(), 4)]
        );
        // An explicit length word wins over the characters.
        let text = StoredText {
            characters: Some("abcdef".to_string()),
            length_word: 2,
        };
        text.save_text(78, &mut |stream, characters, count| {
            calls
                .borrow_mut()
                .push((stream, characters.to_string(), count));
        });
        assert_eq!(calls.borrow()[1], (78, "abcdef".to_string(), 3));
        // Zero length writes nothing.
        let text = StoredText {
            characters: None,
            length_word: 0,
        };
        text.save_text(79, &mut |_, _, _| panic!("must not write"));
    }

    #[test]
    fn text_component_compare_is_case_insensitive() {
        let component = TextComponent {
            characters: Some("IdleAnim".to_string()),
        };
        assert!(component.characters_differ_from_casted(None));
        assert!(!component.characters_differ_from_casted(Some(&TextComponent {
            characters: Some("idleanim".to_string()),
        })));
        assert!(component.characters_differ_from_casted(Some(&TextComponent {
            characters: Some("idleanim2".to_string()),
        })));
        // Missing characters read as the empty string.
        let empty = TextComponent { characters: None };
        assert!(!empty.characters_differ_from_casted(Some(&TextComponent {
            characters: Some(String::new()),
        })));
    }

    #[test]
    fn text_component_copy_from_casted() {
        let mut component = TextComponent {
            characters: Some("old".to_string()),
        };
        component.copy_characters_from_casted(None);
        assert_eq!(component.characters.as_deref(), Some("old"));
        component.copy_characters_from_casted(Some(&TextComponent {
            characters: None,
        }));
        assert_eq!(component.characters.as_deref(), Some(""));
        component.copy_characters_from_casted(Some(&TextComponent {
            characters: Some("new".to_string()),
        }));
        assert_eq!(component.characters.as_deref(), Some("new"));
    }

    #[test]
    fn flag_word_query() {
        let holder = |flags| FlagWordHolder { flags };
        assert_eq!(holder(0x20).flag_query_result(), 1);
        assert_eq!(holder(0x60).flag_query_result(), 0);
        assert_eq!(holder(0x00).flag_query_result(), 0);
        assert_eq!(holder(0x40).flag_query_result(), 0);
        assert_eq!(holder(0xffdf).flag_query_result(), 0);
        assert_eq!(holder(0xffe0).flag_query_result(), 0);
        assert_eq!(holder(0x0020 | 0x8000).flag_query_result(), 1);
    }

    #[test]
    fn sequence_forwarders_pass_trailing_values() {
        struct Receiver(Option<(usize, i32, f32, f32, i32, bool)>);
        impl SequenceReceiver for Receiver {
            fn receive_sequence(
                &mut self,
                first: usize,
                second: i32,
                third: f32,
                fourth: f32,
                fifth: i32,
                immediate: bool,
            ) {
                self.0 = Some((first, second, third, fourth, fifth, immediate));
            }
        }
        let mut receiver = Receiver(None);
        forward_sequence(&mut receiver, 11, -2, 0.5, 1.5, 3);
        assert_eq!(receiver.0, Some((11, -2, 0.5, 1.5, 3, false)));

        struct Value(Option<(f32, u32)>);
        impl SetValueTarget for Value {
            fn set_value(&mut self, value: f32, mode: u32) {
                self.0 = Some((value, mode));
            }
        }
        let mut value = Value(None);
        forward_set_value(&mut value, 2.25);
        assert_eq!(value.0, Some((2.25, 0)));
    }

    #[test]
    fn form_kind_acceptance() {
        assert!(!form_kind_is_accepted(None));
        for kind in [21u8, 23, 27, 28] {
            assert!(form_kind_is_accepted(Some(&FormKindRecord { kind })));
        }
        for kind in [0u8, 20, 22, 24, 26, 29, 38, 39, 255] {
            assert!(!form_kind_is_accepted(Some(&FormKindRecord { kind })));
        }
    }

    #[test]
    fn sequence_map_owner_returns_stored_or_zero() {
        struct Map;
        impl SequenceMap for Map {
            fn lookup(&self, key: u32) -> Option<usize> {
                if key == 42 {
                    Some(0xbeef)
                } else {
                    None
                }
            }
        }
        let owner = SequenceMapOwner {
            map: Box::new(Map),
        };
        assert_eq!(
            owner.sequence_for_key(&SequenceKey { key_value: 42 }),
            0xbeef
        );
        assert_eq!(owner.sequence_for_key(&SequenceKey { key_value: 1 }), 0);
    }
}
