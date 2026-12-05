//! Small component rows: the stored-state clear, the script
//! reference save, the cast copy and difference tests, the name
//! saves, the texture path builders, and the stream value
//! rows.
//!
//! Casts appear as optional views, as in the other w01 modules:
//! each carries exactly the result the original branches on.
//! The string model is the one in full_name.rs: the characters,
//! the stored length word with its 0xffff rule, and a missing
//! character pointer reading as the empty string.

use crate::form_core::RecordSaveBuffer;
use crate::full_name::FullName;

/// Compare two character strings case-insensitively, the way
/// the C case-insensitive compare does: byte by byte, folding
/// case, until a difference or the terminating zero of either
/// string. Returns true when the strings are equal.
fn c_strings_equal_case_insensitive(left: &[u8], right: &[u8]) -> bool {
    let mut index = 0;
    loop {
        let left_byte = left.get(index).copied().unwrap_or(0);
        let right_byte = right.get(index).copied().unwrap_or(0);
        if left_byte.to_ascii_lowercase() != right_byte.to_ascii_lowercase() {
            return false;
        }
        if left_byte == 0 {
            return true;
        }
        index += 1;
    }
}

/// The difference test shared by the sound-file and texture
/// rows: when either string has a length, unequal lengths
/// differ, and equal lengths are decided by the
/// case-insensitive compare. Two empty strings are the same.
fn stored_paths_differ(first: &FullName, second: &FullName) -> bool {
    if first.length() != 0 || second.length() != 0 {
        if first.length() != second.length() {
            return true;
        }
        if !c_strings_equal_case_insensitive(&first.characters, &second.characters) {
            return true;
        }
    }
    false
}

/// Write a stored name's characters, followed by the
/// terminating zero, as one chunk under the given tag (the
/// characters are the stored length's worth).
fn write_name_chunk(name: &FullName, buffer: &mut RecordSaveBuffer, tag: u32) {
    let length = name.length();
    let mut payload = Vec::with_capacity(length + 1);
    for index in 0..length {
        payload.push(name.characters.get(index).copied().unwrap_or(0));
    }
    payload.push(0);
    buffer.write_chunk(tag, &payload);
}

/// A state holding a dword and a byte: the dword at +0x04 and
/// the byte at +0x08.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StoredDwordAndByte {
    /// The dword at +0x04.
    pub value: u32,
    /// The byte at +0x08.
    pub byte: u8,
}

impl StoredDwordAndByte {
    /// Clear the state: the dword at +0x04 is zeroed and the
    /// byte at +0x08 is zeroed.
    pub fn clear_state(&mut self) {
        self.value = 0;
        self.byte = 0;
    }
}

/// A script reference component: the held script at +0x04.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ScriptReference {
    /// The held script's form ID (the script at +0x04, its ID
    /// read from it on save), when a script is held.
    pub script_form_id: Option<u32>,
}

impl ScriptReference {
    /// Save the script reference: when a script is held, its
    /// form ID is written through the chunk-value writer under
    /// the 'IRCS' tag.
    pub fn save_script_reference(&self, buffer: &mut RecordSaveBuffer) {
        if let Some(form_id) = self.script_form_id {
            buffer.write_chunk_value(0x4952_4353, form_id);
        }
    }
}

/// A component holding one dword at +0x04, copied and compared
/// through a cast.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CastDwordComponent {
    /// The dword at +0x04.
    pub value: u32,
}

impl CastDwordComponent {
    /// Copy from a cast source: a failed cast does nothing; on
    /// success the dword at the source +0x04 is copied.
    pub fn copy_value_from(&mut self, source: Option<&CastDwordComponent>) {
        if let Some(source) = source {
            self.value = source.value;
        }
    }

    /// The difference test: a failed cast differs; otherwise
    /// the two dwords at +0x04 decide.
    pub fn differs_from(&self, other: Option<&CastDwordComponent>) -> bool {
        let Some(other) = other else {
            return true;
        };
        self.value != other.value
    }
}

/// A component holding one dword at +0x04, compared through a
/// different cast than the cast dword component's.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HeldDwordComponent {
    /// The dword at +0x04.
    pub value: u32,
}

impl HeldDwordComponent {
    /// The difference test: a failed cast differs; otherwise
    /// the two dwords at +0x04 decide.
    pub fn differs_from(&self, other: Option<&HeldDwordComponent>) -> bool {
        let Some(other) = other else {
            return true;
        };
        self.value != other.value
    }
}

/// A component holding a name string, saved under a fixed tag
/// or under a caller-supplied tag.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NamedComponent {
    /// The name string (its characters at +0x04 and its length
    /// word at +0x08).
    pub name: FullName,
}

impl NamedComponent {
    /// Save the name under the 'MANF' tag: when the name's
    /// length is non-zero, the characters plus the terminating
    /// zero are written through the chunk writer.
    pub fn save_name(&self, buffer: &mut RecordSaveBuffer) {
        if self.name.length() != 0 {
            write_name_chunk(&self.name, buffer, 0x4d41_4e46);
        }
    }

    /// Save the name under a caller-supplied tag: the same
    /// length gate and payload as the fixed-tag save.
    pub fn save_name_with_tag(&self, buffer: &mut RecordSaveBuffer, tag: u32) {
        if self.name.length() != 0 {
            write_name_chunk(&self.name, buffer, tag);
        }
    }
}

/// An object whose text is set through its virtual set-text
/// slot (the slot at +0x10 of its table).
pub trait VirtualTextSetter {
    /// Set the object's text (the virtual slot call itself).
    fn set_text_through_virtual_slot(&mut self, text: &[u8]);

    /// Set the text from a cast source component: a failed cast
    /// does nothing; on success the source's characters (a
    /// missing character pointer reads as the empty string) are
    /// passed to the virtual set-text slot.
    fn set_text_from_component(&mut self, source: Option<&FullName>) {
        if let Some(source) = source {
            let text = source.characters.clone();
            self.set_text_through_virtual_slot(&text);
        }
    }
}

/// A sound file component: the path string (its characters at
/// +0x04 and its length word at +0x08).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SoundFileComponent {
    /// The path string.
    pub path: FullName,
}

impl SoundFileComponent {
    /// The difference test: a failed cast differs; otherwise
    /// the two path strings decide (see the shared test).
    pub fn differs_from_sound_file(&self, other: Option<&SoundFileComponent>) -> bool {
        let Some(other) = other else {
            return true;
        };
        stored_paths_differ(&self.path, &other.path)
    }
}

/// A texture component: the path string (its characters at
/// +0x04 and its length word at +0x08).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TextureComponent {
    /// The path string.
    pub path: FullName,
}

impl TextureComponent {
    /// The difference test: a failed cast differs; otherwise
    /// the two path strings decide (see the shared test).
    pub fn differs_from_texture(&self, other: Option<&TextureComponent>) -> bool {
        let Some(other) = other else {
            return true;
        };
        stored_paths_differ(&self.path, &other.path)
    }
}

/// A value list: its nodes in order, the head node first (the
/// list head is at the owner +0x04); each node holds its own
/// value at +0x00.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ValueList {
    /// The node values, in walk order.
    pub values: Vec<i32>,
}

impl ValueList {
    /// Whether the list holds the given value: the walk
    /// compares each node's own value in order.
    pub fn contains_value(&self, value: i32) -> bool {
        for node_value in &self.values {
            if *node_value == value {
                return true;
            }
        }
        false
    }
}

/// A component holding a text string at +0x04, set from a cast
/// source.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TextComponent {
    /// The text string.
    pub text: FullName,
}

impl TextComponent {
    /// Set the text from a cast source: a failed cast does
    /// nothing; on success the source's characters (a missing
    /// character pointer reads as the empty string) are set
    /// into this text.
    pub fn set_text_from(&mut self, source: Option<&FullName>) {
        if let Some(source) = source {
            let characters = source.characters.clone();
            self.text.set_from_characters(&characters);
        }
    }
}

/// Whether the given tag is the 'ICON' tag: the result is
/// exactly the equality test.
pub fn is_icon_tag(tag: u32) -> bool {
    tag == 0x4e4f_4349
}

/// Bounded-copy a source string into a destination buffer:
/// characters are copied up to the source's terminating zero
/// or the buffer's last byte, and a terminating zero is
/// written.
fn bounded_copy(destination: &mut [u8], source: &[u8]) {
    let mut index = 0;
    while index + 1 < destination.len() {
        let byte = source.get(index).copied().unwrap_or(0);
        destination[index] = byte;
        index += 1;
        if byte == 0 {
            return;
        }
    }
    if !destination.is_empty() {
        let last = destination.len() - 1;
        destination[last] = 0;
    }
}

/// Build a derived texture path in a 260-byte buffer: the
/// source is bounded-copied in, the last '.' is found, and the
/// text from the '.' on is replaced by the given suffix under
/// the remaining bound. With no '.', the buffer holds the
/// bounded copy unchanged.
fn build_derived_path(source: &[u8], suffix: &[u8]) -> [u8; 260] {
    let mut destination = [0u8; 260];
    bounded_copy(&mut destination, source);
    let text_end = destination
        .iter()
        .position(|byte| *byte == 0)
        .unwrap_or(destination.len());
    if let Some(dot) = destination[..text_end].iter().rposition(|byte| *byte == b'.') {
        let remaining = destination.len() - dot;
        let copied = suffix.len().min(remaining - 1);
        destination[dot..dot + copied].copy_from_slice(&suffix[..copied]);
        destination[dot + copied] = 0;
    }
    destination
}

/// Build the normal-map path for a texture path: the derived
/// path whose extension is replaced by "_n.dds".
pub fn normal_map_path(source: &[u8]) -> [u8; 260] {
    build_derived_path(source, b"_n.dds")
}

/// Build the specular-map path for a texture path: the derived
/// path whose extension is replaced by "_sk.dds".
pub fn specular_map_path(source: &[u8]) -> [u8; 260] {
    build_derived_path(source, b"_sk.dds")
}

/// A texture object whose text is loaded from a source path:
/// its text string and its stored text value (the object's
/// first dword, read back after the set).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TextureTextObject {
    /// The text string (set by the load).
    pub text: FullName,
    /// The stored text value (the first dword), which the host
    /// keeps pointing at the text's characters.
    pub text_value: usize,
}

/// Load a texture object's text from a source path: a missing
/// source returns zero at once. The source is bounded-copied
/// into a 260-byte buffer with bound 0x104; a missing last '.'
/// returns zero. The '.' is zeroed, the result is formatted
/// as the path plus "_n.dds" into a second 260-byte buffer,
/// set into the object, and the object's stored text value is
/// returned.
pub fn load_normal_map_text(object: &mut TextureTextObject, source: Option<&[u8]>) -> usize {
    let Some(source) = source else {
        return 0;
    };
    let mut path = [0u8; 260];
    bounded_copy(&mut path, source);
    let text_end = path
        .iter()
        .position(|byte| *byte == 0)
        .unwrap_or(path.len());
    let Some(dot) = path[..text_end].iter().rposition(|byte| *byte == b'.') else {
        return 0;
    };
    path[dot] = 0;
    let mut result = Vec::with_capacity(dot + 7);
    result.extend_from_slice(&path[..dot]);
    result.extend_from_slice(b"_n.dds");
    result.truncate(259);
    object.text.set_from_characters(&result);
    object.text_value
}

/// An object holding a source text at +0x04, loaded into a
/// texture object through the normal-map load.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SourceTextOwner {
    /// The source text's characters (an empty value stands for
    /// a missing character pointer, which the load reads as
    /// the empty string).
    pub source_characters: Vec<u8>,
}

impl SourceTextOwner {
    /// Load the held texture object's text from this object's
    /// source text (or the empty string when its pointer is
    /// missing), through the normal-map load; the load's
    /// return value is passed through.
    pub fn load_into(&self, object: &mut TextureTextObject) -> usize {
        load_normal_map_text(object, Some(&self.source_characters))
    }
}

/// The global byte stream the stream value rows use (the save
/// system's global stream object).
pub trait GlobalByteStream {
    /// Write one dword's bytes to the stream.
    fn write_dword(&mut self, value: u32);
    /// Read one dword's bytes from the stream.
    fn read_dword(&mut self, value: &mut u32);
}

/// A stream argument: its flag word (the dword at +0x17) and
/// its own stream write entry point.
pub trait StreamArgument {
    /// The flag word (the dword at the argument +0x17).
    fn flag_word(&self) -> u32;
    /// Write one dword through the argument's stream (the
    /// original passes the dword's bytes, a size of 4 and a
    /// zero argument).
    fn write_dword(&mut self, value: u32, argument: u32);
}

/// A stream context: its flag word (the dword at +0x17) and
/// its own stream read entry point.
pub trait StreamContext {
    /// The flag word (the dword at the context +0x17).
    fn flag_word(&self) -> u32;
    /// Read one dword through the context's stream (the
    /// original passes the dword's storage and a size of 4).
    fn read_dword(&mut self, value: &mut u32);
}

/// A component holding one dword at +0x04, saved and loaded
/// through byte streams under a flags gate.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StreamValueComponent {
    /// The dword at +0x04.
    pub value: u32,
}

impl StreamValueComponent {
    /// Save the value to the global stream: when flags & 2,
    /// the dword at +0x04 is written to the stream.
    pub fn save_value(&self, flags: u32, stream: &mut dyn GlobalByteStream) {
        if flags & 2 != 0 {
            stream.write_dword(self.value);
        }
    }

    /// Load the value from the global stream: when flags & 2,
    /// the dword at +0x04 is read from the stream. The second
    /// argument the original takes is never read.
    pub fn load_value(&mut self, flags: u32, stream: &mut dyn GlobalByteStream) {
        if flags & 2 != 0 {
            stream.read_dword(&mut self.value);
        }
    }

    /// Write the value through a stream argument: when the
    /// argument's flag word, shifted right by 1, has bit 0
    /// set, the argument's stream writes the dword at +0x04.
    pub fn write_value_through_argument(&self, argument: &mut dyn StreamArgument) {
        if (argument.flag_word() >> 1) & 1 != 0 {
            argument.write_dword(self.value, 0);
        }
    }

    /// Read the value through a stream context: when the
    /// context's flag word, shifted right by 1, has bit 0 set,
    /// the context's stream reads the dword at +0x04.
    pub fn read_value_through_context(&mut self, context: &mut dyn StreamContext) {
        if (context.flag_word() >> 1) & 1 != 0 {
            context.read_dword(&mut self.value);
        }
    }
}
