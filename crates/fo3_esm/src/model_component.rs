//! Model and texture component rows: the far-model name writer,
//! the model difference tests, the small held-pointer releases,
//! the dword-array copy, the name save and the name-list tests.
//!
//! Casts and virtual-slot results appear as optional views or
//! host traits, as in the other w01 modules: each carries exactly
//! the result the original branches on. Releasing a held pointer
//! through the original's allocator is modelled by dropping the
//! held value; the allocator itself is not modelled.

use crate::form_core::RecordSaveBuffer;

/// Case-insensitive comparison of two C strings, following the
/// original's compare entry point: equal only when every byte
/// matches case-insensitively and both end together.
fn c_strings_equal_case_insensitive(a: &[u8], b: &[u8]) -> bool {
    let mut index = 0;
    loop {
        let byte_a = a.get(index).copied().unwrap_or(0);
        let byte_b = b.get(index).copied().unwrap_or(0);
        if byte_a != byte_b {
            if byte_a == 0 || byte_b == 0 {
                return false;
            }
            if byte_a.to_ascii_lowercase() != byte_b.to_ascii_lowercase() {
                return false;
            }
        }
        if byte_a == 0 {
            return true;
        }
        index += 1;
    }
}

/// An object that can clear its entry list.
pub trait EntryListClear {
    /// Clear the entry list (the entry-clear operation).
    fn clear_entries(&mut self);
}

/// Clear the entry list when the source's flag dword (at the
/// source +0x2C) has bit 31 set.
pub fn update_from_source(owner: &mut dyn EntryListClear, source_flags: u32) {
    if source_flags & 0x8000_0000 != 0 {
        owner.clear_entries();
    }
}

/// An object with a name reachable through its virtual slot
/// +0x14.
pub trait VirtualName {
    /// The name characters (the slot +0x14 result).
    fn virtual_name(&self) -> &[u8];
}

/// A destination buffer of 0x104 bytes for a model name.
pub struct ModelNameBuffer {
    /// The buffer bytes; the name is stored as a C string.
    pub bytes: [u8; 0x104],
}

impl ModelNameBuffer {
    /// An empty buffer.
    pub fn new() -> Self {
        ModelNameBuffer { bytes: [0; 0x104] }
    }
}

impl Default for ModelNameBuffer {
    fn default() -> Self {
        Self::new()
    }
}

/// Write the far-model name into the destination: the virtual
/// name is copied in with the bounded copy (size 0x104), the last
/// '.' is found, and when one is found the bounded copy writes
/// "_far.NIF" over it with the remaining size.
pub fn write_far_model_name(model: &dyn VirtualName, destination: &mut ModelNameBuffer) {
    let source = model.virtual_name();
    let copy_len = source
        .iter()
        .position(|byte| *byte == 0)
        .unwrap_or(source.len());
    let written = copy_len.min(0x103);
    destination.bytes[..written].copy_from_slice(&source[..written]);
    destination.bytes[written] = 0;
    let stored_len = destination
        .bytes
        .iter()
        .position(|byte| *byte == 0)
        .unwrap_or(0x104);
    let mut dot: Option<usize> = None;
    for index in (0..stored_len).rev() {
        if destination.bytes[index] == b'.' {
            dot = Some(index);
            break;
        }
    }
    if let Some(dot_index) = dot {
        let replacement = b"_far.NIF";
        let remaining = 0x104 - dot_index;
        let written = replacement.len().min(remaining - 1);
        destination.bytes[dot_index..dot_index + written]
            .copy_from_slice(&replacement[..written]);
        destination.bytes[dot_index + written] = 0;
    }
}

/// Cast the second argument to a named model and write its
/// far-model name into the destination (the first argument); a
/// failed cast or a null source does nothing.
pub fn write_far_model_name_for(
    destination: &mut ModelNameBuffer,
    source: Option<&dyn VirtualName>,
) {
    if let Some(model) = source {
        write_far_model_name(model, destination);
    }
}

/// Save the stored byte through the byte-chunk writer when it is
/// non-zero.
pub struct ByteValueHolder {
    /// The stored byte at +0x14.
    pub value: u8,
}

impl ByteValueHolder {
    /// When the stored byte is non-zero, write it as a byte chunk
    /// under the given tag.
    pub fn save_byte(&self, buffer: &mut RecordSaveBuffer, tag: u32) {
        if self.value != 0 {
            buffer.write_byte_chunk(tag, self.value);
        }
    }
}

/// Whether the record type is one of the four model record
/// types: 'MODD', 'MODS', 'MODL' or 'MODT'.
pub fn is_model_record_type(record_type: u32) -> bool {
    matches!(
        record_type,
        0x4444_4f4d | 0x4453_4f4d | 0x4c44_4f4d | 0x5444_4f4d
    )
}

/// A source object exposing a value through its virtual slot
/// +0x14.
pub trait SlotValueSource {
    /// The slot +0x14 result.
    fn slot_value(&self) -> usize;
}

/// A target object receiving a value through its virtual slot
/// +0x18.
pub trait SlotValueTarget {
    /// Receive the value (the slot +0x18 call).
    fn receive_slot_value(&mut self, value: usize);
}

/// Cast the source and, on success, feed its slot +0x14 result
/// into this object's slot +0x18.
pub fn feed_slot_value(target: &mut dyn SlotValueTarget, source: Option<&dyn SlotValueSource>) {
    if let Some(source) = source {
        let value = source.slot_value();
        target.receive_slot_value(value);
    }
}

/// A model component: its model path, reachable through its
/// virtual slot +0x14, may be absent (a null pointer).
pub struct ModelComponent {
    /// The model path characters, or none for a null pointer.
    pub model_path: Option<Vec<u8>>,
}

impl ModelComponent {
    /// The model difference test: a failed cast differs;
    /// otherwise the two paths decide with the null and empty
    /// rules — a present path differs from an absent one only
    /// when it is non-empty, and two present paths differ when
    /// the case-insensitive compare finds a difference.
    pub fn differs_from_model(&self, other: Option<&ModelComponent>) -> bool {
        let Some(other) = other else {
            return true;
        };
        let mine = self.model_path.as_deref();
        let theirs = other.model_path.as_deref();
        if let Some(mine) = mine {
            if let Some(theirs) = theirs {
                if !c_strings_equal_case_insensitive(mine, theirs) {
                    return true;
                }
            } else if !mine.is_empty() && mine[0] != 0 {
                return true;
            }
        } else if let Some(theirs) = theirs {
            if !theirs.is_empty() && theirs[0] != 0 {
                return true;
            }
        }
        false
    }
}

/// A resolved model name object: its name characters and its
/// stored length word.
pub struct ModelNameObject {
    /// The name characters (at +0x04).
    pub characters: Vec<u8>,
    /// The stored length word (at +0x08); 0xffff means the length
    /// is computed by scanning for the terminating zero.
    pub length_word: u16,
}

impl ModelNameObject {
    /// The name length: the stored word, except the word 0xffff
    /// means the length is computed by scanning the characters
    /// for the terminating zero.
    pub fn name_length(&self) -> u32 {
        if self.length_word == 0xffff {
            let mut length = 0u32;
            while self.characters.get(length as usize).copied().unwrap_or(0) != 0 {
                length += 1;
            }
            length
        } else {
            self.length_word as u32
        }
    }
}

/// A form viewed for model resolution: the first cast result and
/// the second cast's subject.
pub struct ModelLookupForm<'a> {
    /// The first cast's model, when it succeeds.
    pub cast_model: Option<&'a ModelNameObject>,
    /// The second cast's subject, when it succeeds.
    pub cast_subject: Option<usize>,
}

/// The model resolver: given the form and the second cast's
/// subject, it returns the resolved model name object.
pub trait ModelResolver {
    /// Resolve the model for the subject.
    fn resolve_model(&self, subject: usize) -> Option<&ModelNameObject>;
}

/// Resolve the form's model name object through the two-step
/// cast and resolver sequence.
fn resolve_model_object<'a>(
    form: &ModelLookupForm<'a>,
    resolver: &'a (dyn ModelResolver + 'a),
) -> Option<&'a ModelNameObject> {
    let mut result = form.cast_model;
    if result.is_none() {
        if let Some(subject) = form.cast_subject {
            result = resolver.resolve_model(subject);
        } else {
            result = resolver.resolve_model(0);
        }
    }
    result
}

/// The model's name for a form: the resolved object's name,
/// returned through its virtual slot +0x14, or the empty string
/// when no model resolves.
pub fn model_name_for_form<'a>(
    form: &ModelLookupForm<'a>,
    resolver: &'a (dyn ModelResolver + 'a),
) -> &'a [u8] {
    match resolve_model_object(form, resolver) {
        Some(object) => &object.characters,
        None => &[],
    }
}

/// The model's name length for a form: the resolved object's
/// length, or 0 when no model resolves.
pub fn model_name_length_for_form<'a>(
    form: &ModelLookupForm<'a>,
    resolver: &'a (dyn ModelResolver + 'a),
) -> i32 {
    match resolve_model_object(form, resolver) {
        Some(object) => object.name_length() as i32,
        None => 0,
    }
}

/// A held pointer with an active byte.
pub struct HeldPointer {
    /// The active byte at +0x00.
    pub active: u8,
    /// The held pointer token at +0x04, when one is held.
    pub held: Option<u32>,
}

impl HeldPointer {
    /// Release the held pointer: when one is held it is freed and
    /// the field zeroed and the result is true; the active byte
    /// is zeroed regardless.
    pub fn release_held(&mut self) -> bool {
        let mut result = false;
        if self.held.is_some() {
            self.held = None;
            result = true;
        }
        self.active = 0;
        result
    }
}

/// A dword array with a count byte.
pub struct DwordArray {
    /// The count byte at +0x00.
    pub count: u8,
    /// The array at +0x04.
    pub data: Vec<u32>,
}

impl DwordArray {
    /// Copy from a source array: the old array is freed and its
    /// pointer zeroed, the count byte is zeroed and then copied
    /// from the source, a new array of count dwords is allocated
    /// (also when the count is zero) and the source's dwords are
    /// copied into it.
    pub fn copy_from(&mut self, source: &DwordArray) {
        self.data = Vec::new();
        self.count = 0;
        self.count = source.count;
        self.data = vec![0; source.count as usize];
        self.data.copy_from_slice(&source.data[..source.count as usize]);
    }
}

/// A held handle with a flag byte.
pub struct HeldHandle {
    /// The flag byte at +0x00.
    pub flag: u8,
    /// The held handle at +0x04, when one is held.
    pub handle: Option<u32>,
}

impl HeldHandle {
    /// Release the handle: when one is held it is freed and the
    /// field zeroed; the flag byte is zeroed after.
    pub fn release_handle(&mut self) {
        if self.handle.is_some() {
            self.handle = None;
        }
        self.flag = 0;
    }
}

/// A state with a byte at +0x0C and a pointer at +0x10.
pub struct PointerState {
    /// The byte at +0x0C.
    pub byte_c: u8,
    /// The pointer at +0x10, when one is held.
    pub pointer: Option<u32>,
}

impl PointerState {
    /// Release the pointer: when one is held it is freed and the
    /// field zeroed; the byte at +0x0C is zeroed after.
    pub fn release_pointer(&mut self) {
        if self.pointer.is_some() {
            self.pointer = None;
        }
        self.byte_c = 0;
    }
}

/// A sound name component: its name string, with the characters
/// at +0x04 and the length word at +0x08.
pub struct SoundName {
    /// The name characters, or none for a null pointer.
    pub characters: Option<Vec<u8>>,
    /// The stored length word; 0xffff means the length is
    /// computed by scanning for the terminating zero.
    pub length_word: u16,
}

impl SoundName {
    /// The name length: the stored word, except the word 0xffff
    /// means the length is computed by scanning the characters
    /// for the terminating zero.
    pub fn name_length(&self) -> u32 {
        if self.length_word == 0xffff {
            let mut length = 0u32;
            loop {
                let byte = self
                    .characters
                    .as_ref()
                    .and_then(|characters| characters.get(length as usize).copied())
                    .unwrap_or(0);
                if byte == 0 {
                    break;
                }
                length += 1;
            }
            length
        } else {
            self.length_word as u32
        }
    }

    /// Save the name under up to two tags: when the name length
    /// is non-zero, a non-zero first tag writes the name through
    /// the chunk writer with length + 1, and a non-zero second
    /// tag calls the path getter (its result is not used).
    pub fn save_sound_name(
        &self,
        buffer: &mut RecordSaveBuffer,
        first_tag: u32,
        second_tag: u32,
        path_getter: &dyn Fn(),
    ) {
        if self.name_length() != 0 {
            if first_tag != 0 {
                let empty: &[u8] = &[];
                let characters = self.characters.as_deref().unwrap_or(empty);
                let length = self.name_length() as usize;
                let mut payload = Vec::with_capacity(length + 1);
                for index in 0..length {
                    payload.push(characters.get(index).copied().unwrap_or(0));
                }
                payload.push(0);
                buffer.write_chunk(first_tag, &payload);
            }
            if second_tag != 0 {
                path_getter();
            }
        }
    }
}

/// A named object with a clearable name string.
pub struct ClearableName {
    /// The name characters, or none for a null pointer.
    pub characters: Option<Vec<u8>>,
    /// The flag byte at +0x14.
    pub flag: u8,
}

impl ClearableName {
    /// Clear the name: when its character pointer is non-null the
    /// string is set from (null, 0); the flag byte at +0x14 is
    /// zeroed regardless.
    pub fn clear_name(&mut self) {
        if self.characters.is_some() {
            self.characters = Some(Vec::new());
        }
        self.flag = 0;
    }
}

/// The model component in its constructed state: an empty name
/// string, a zero flag byte and a zero dword. (The original also
/// installs its vtable pointer, which the port does not model,
/// and its conditional string set can never fire because the
/// pointer was just zeroed.)
pub struct ModelComponentState {
    /// The name string at +0x04: no characters.
    pub name_characters: Option<Vec<u8>>,
    /// The flag byte at +0x0C.
    pub flag: u8,
    /// The dword at +0x10.
    pub stored_dword: u32,
}

impl ModelComponentState {
    /// Construct the component in its zero state.
    pub fn new() -> Self {
        ModelComponentState {
            name_characters: None,
            flag: 0,
            stored_dword: 0,
        }
    }
}

impl Default for ModelComponentState {
    fn default() -> Self {
        Self::new()
    }
}

/// A list of model names.
pub struct ModelNameList {
    /// The names in list order; a node may hold no name.
    pub names: Vec<Option<Vec<u8>>>,
}

impl ModelNameList {
    /// The model-list difference test: a failed cast differs;
    /// otherwise the two lists are compared pairwise — a present
    /// name differs from an absent one, two present names differ
    /// when the case-insensitive compare finds a difference, and
    /// a list with nodes left over differs.
    pub fn differs_from_model_list(&self, other: Option<&ModelNameList>) -> bool {
        let Some(other) = other else {
            return true;
        };
        let mut mine = self.names.iter();
        let mut theirs = other.names.iter();
        loop {
            let a = mine.next();
            let b = theirs.next();
            if a.is_none() && b.is_none() {
                break;
            }
            let (Some(a), Some(b)) = (a, b) else {
                return true;
            };
            let x = a.as_deref();
            let y = b.as_deref();
            if let Some(x) = x {
                if let Some(y) = y {
                    if !c_strings_equal_case_insensitive(x, y) {
                        return true;
                    }
                } else {
                    return true;
                }
            } else if y.is_some() {
                return true;
            }
        }
        false
    }

    /// The name-list membership test: an empty list or a null
    /// name finds nothing; otherwise the first name equal under
    /// the case-insensitive compare is found.
    pub fn contains_name(&self, name: Option<&[u8]>) -> bool {
        let empty = self.names.is_empty()
            || (self.names.len() == 1 && self.names[0].is_none());
        if empty {
            return false;
        }
        let Some(name) = name else {
            return false;
        };
        for node in &self.names {
            if let Some(stored) = node {
                if c_strings_equal_case_insensitive(stored, name) {
                    return true;
                }
            }
        }
        false
    }
}
