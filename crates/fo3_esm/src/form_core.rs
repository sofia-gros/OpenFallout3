//! Form core helpers: the small form-level operations that sit
//! between the flag setters and the record save system — the
//! small-identifier predicates, the global event manager dispatch,
//! the flags save/load pair, the no-copy / no-compare diagnostics,
//! the component copy and compare operations, and the record-save
//! buffer family (begin record, finish record, write chunk, grow
//! chunk, release buffer) together with the form-ID fixup.
//!
//! The form layout used throughout is the one proven for the flag
//! setters: form type byte first, then the stored flags word, then
//! the form ID. Collaborators that live outside the form — the
//! global event manager, the save streams, the form-type name and
//! tag table, and a file's master list — are reached through the
//! host traits below. The form-type tag values and the record
//! header tag are filled in at engine initialisation in the
//! original (they are zero in the executable's data), so the port
//! takes them as host-supplied values, never as constants.

/// A form's core stored fields, as this family sees them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FormCore {
    /// The form type byte.
    pub form_type: u8,
    /// The stored flags word.
    pub flags: u32,
    /// The form ID.
    pub form_id: u32,
}

/// Whether a value is a small identifier: non-zero and at most
/// 0x7ff.
pub fn is_small_identifier(value: u32) -> bool {
    value != 0 && value <= 0x7ff
}

/// The record-flags value for a flags word: 4 when bit 0 is set,
/// 0 otherwise.
pub fn record_flags_value(flags: u32) -> i32 {
    if flags & 1 != 0 {
        4
    } else {
        0
    }
}

/// The collaborators the form core family reaches outside itself.
pub trait FormCoreHost {
    /// The global event manager's dispatch entry point, called with
    /// the source form token, the event value, and the row's flag.
    fn dispatch_event(&mut self, source: u32, value: u32, flag: bool);
    /// The global event manager's queue entry point, called with
    /// the source form token and the handle to queue.
    fn queue_form(&mut self, source: u32, handle: u32);
    /// The form's virtual mask-predicate (vtable slot +0xF0) used
    /// by the flags load: true selects the wide mask, false the
    /// narrow one.
    fn load_mask_predicate(&mut self) -> bool;
    /// The form's virtual enabled setter (vtable slot +0xC8),
    /// called with the enabled bit taken from a copied source.
    fn set_enabled_virtual(&mut self, enabled: bool);
    /// The form's virtual component-save step (vtable slot +0xDC),
    /// tail-called at the end of the begin-record operation.
    fn save_form_components(&mut self);
    /// The name of a form type, from the form-type table (the name
    /// pointer at the type's table entry).
    fn form_type_name(&mut self, form_type: u8) -> String;
    /// Receives a diagnostic message formatted verbatim by the
    /// component.
    fn report_diagnostic(&mut self, message: &str);
}

/// A save/load stream as the flags pair sees it: a flag byte that
/// gates the transfer, plus word reads and writes.
pub trait FormFlagsStream {
    /// Whether the stream's gating flag byte is set.
    fn flag_is_set(&self) -> bool;
    /// Write one word to the stream.
    fn write_value(&mut self, value: u32);
    /// Read one word from the stream.
    fn read_value(&mut self) -> u32;
}

impl FormCore {
    /// Dispatch an event value through the global event manager
    /// with the flag clear.
    pub fn dispatch_event(&self, source: u32, value: u32, host: &mut dyn FormCoreHost) {
        host.dispatch_event(source, value, false);
    }

    /// Dispatch an event value through the global event manager
    /// with the flag set.
    pub fn dispatch_event_flagged(&self, source: u32, value: u32, host: &mut dyn FormCoreHost) {
        host.dispatch_event(source, value, true);
    }

    /// Queue this form with the global event manager under the
    /// given handle.
    pub fn queue_form(&self, source: u32, handle: u32, host: &mut dyn FormCoreHost) {
        host.queue_form(source, handle);
    }

    /// Save the stored flags word to the stream, when the stream's
    /// gating flag is set.
    pub fn save_flags(&self, stream: &mut dyn FormFlagsStream) {
        if stream.flag_is_set() {
            stream.write_value(self.flags);
        }
    }

    /// Load the stored flags word from the stream, when the
    /// stream's gating flag is set: only the bits in the selected
    /// mask are taken from the read value — the wide mask when the
    /// form's virtual predicate holds, the narrow mask otherwise.
    pub fn load_flags(&mut self, stream: &mut dyn FormFlagsStream, host: &mut dyn FormCoreHost) {
        if stream.flag_is_set() {
            let read = stream.read_value();
            let mask: u32 = if host.load_mask_predicate() {
                0x0091_2860
            } else {
                0x4000_0c20
            };
            self.flags = (self.flags & !mask) | (read & mask);
        }
    }

    /// Whether this form's own ID is a small identifier.
    pub fn has_small_identifier(&self) -> bool {
        is_small_identifier(self.form_id)
    }

    /// Whether this form's ID matches another ID in the low 24
    /// bits.
    pub fn identifier_matches(&self, other: u32) -> bool {
        (self.form_id ^ other) & 0x00ff_ffff == 0
    }

    /// Copy from another form component: a failed cast changes
    /// nothing. When the source's enabled bit (bit 1 of the flags)
    /// differs from this form's, the virtual enabled setter is
    /// called with the source's bit; then the type byte is copied;
    /// then the flags are taken from the source except bit 0x4000,
    /// which this form keeps.
    pub fn copy_from_component(
        &mut self,
        source: Option<&FormCore>,
        host: &mut dyn FormCoreHost,
    ) {
        if let Some(source) = source {
            let source_enabled = (source.flags >> 1) & 1 != 0;
            let own_enabled = (self.flags >> 1) & 1 != 0;
            if source_enabled != own_enabled {
                host.set_enabled_virtual(source_enabled);
            }
            self.form_type = source.form_type;
            self.flags = (source.flags & !0x4000) | (self.flags & 0x4000);
        }
    }

    /// Compare against another form component: a failed cast
    /// differs; differing type bytes differ; when either side has a
    /// name, the two has-name results must agree and the names must
    /// compare equal case-insensitively; finally the flags decide,
    /// ignoring the bits in 0x0000400b.
    pub fn differs_from_component(
        &self,
        own_name: &FormNameInfo,
        other: Option<&FormComponentView>,
    ) -> bool {
        let Some(other) = other else {
            return true;
        };
        if self.form_type != other.form_type {
            return true;
        }
        if own_name.has_name || other.name.has_name {
            if own_name.has_name != other.name.has_name {
                return true;
            }
            if !own_name.name.eq_ignore_ascii_case(&other.name.name) {
                return true;
            }
        }
        (other.flags ^ self.flags) & 0xffff_bff4 != 0
    }
}

/// A form's name state, as the component compare sees it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FormNameInfo {
    /// Whether the form has a name (the has-name test's result).
    pub has_name: bool,
    /// The form's name (through the name getter), when read.
    pub name: String,
}

/// Another form component as the compare sees it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FormComponentView {
    /// The other component's form type byte.
    pub form_type: u8,
    /// The other component's stored flags word.
    pub flags: u32,
    /// The other component's name state.
    pub name: FormNameInfo,
}

/// Report the no-copy-function diagnostic for a form: its name and
/// its type's name, in the original's verbatim format.
pub fn report_no_copy_function(name: &str, form_type: u8, host: &mut dyn FormCoreHost) {
    let type_name = host.form_type_name(form_type);
    host.report_diagnostic(&format!(
        "FORMS: Trying to copy form \"{name}\".\r\nNo copy function for {type_name} form types.\r\n"
    ));
}

/// Report the no-compare-function diagnostic for a form, in the
/// original's verbatim format; always returns false.
pub fn report_no_compare_function(name: &str, form_type: u8, host: &mut dyn FormCoreHost) -> bool {
    let type_name = host.form_type_name(form_type);
    host.report_diagnostic(&format!(
        "FORMS: Trying to compare form \"{name}\".\r\nNo compare function for {type_name} form types.\r\n"
    ));
    false
}

/// A saved record's 0x18-byte header.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RecordHeader {
    /// The record tag.
    pub tag: u32,
    /// The data size stored after the header.
    pub data_size: u32,
    /// The type-tag value for the record's form type.
    pub type_tag: u32,
    /// The ID field (a form ID in a form record; zero in a file
    /// header).
    pub id: u32,
    /// The stored dword at +0x10.
    pub field_10: u32,
    /// The stored word at +0x14 (15 in a form record begun by the
    /// begin-record operation).
    pub field_14: u16,
    /// The stored word at +0x16.
    pub field_16: u16,
}

impl FormCore {
    /// Whether a record header matches this form: the header must
    /// exist, its tag must equal the supplied header tag, its ID
    /// field must be zero, and its type-tag must equal the supplied
    /// expected value for this form's type.
    pub fn header_matches(
        &self,
        header: Option<&RecordHeader>,
        header_tag: u32,
        expected_type_tag: u32,
    ) -> bool {
        match header {
            None => false,
            Some(header) => {
                header.tag == header_tag && header.id == 0 && header.type_tag == expected_type_tag
            }
        }
    }

    /// Fill a record header for this form, when an output header is
    /// given and the mode is zero; otherwise nothing is written.
    pub fn write_header(
        &self,
        output: Option<&mut RecordHeader>,
        mode: i32,
        header_tag: u32,
        type_tag: u32,
    ) {
        if let Some(output) = output {
            if mode == 0 {
                output.tag = header_tag;
                output.id = 0;
                output.type_tag = type_tag;
                output.data_size = 0;
                output.field_10 = 0;
                output.field_14 = 0;
                output.field_16 = 0;
            }
        }
    }
}

fn read_u32_at(data: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes([data[offset], data[offset + 1], data[offset + 2], data[offset + 3]])
}

fn write_u32_at(data: &mut [u8], offset: usize, value: u32) {
    data[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
}

fn read_u16_at(data: &[u8], offset: usize) -> u16 {
    u16::from_le_bytes([data[offset], data[offset + 1]])
}

fn write_u16_at(data: &mut [u8], offset: usize, value: u16) {
    data[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
}

/// Byte-swap a record header in place: the dwords at +0x00, +0x04,
/// +0x08, +0x0C and +0x10 and the words at +0x14 and +0x16.
fn swap_record_header(data: &mut [u8]) {
    for offset in [0usize, 4, 8, 12, 16] {
        let value = read_u32_at(data, offset);
        write_u32_at(data, offset, value.swap_bytes());
    }
    for offset in [20usize, 22] {
        let value = read_u16_at(data, offset);
        write_u16_at(data, offset, value.swap_bytes());
    }
}

/// Byte-swap a chunk header in place: the dword at +0 and the word
/// at +4.
fn swap_chunk_header(data: &mut [u8]) {
    let tag = read_u32_at(data, 0);
    write_u32_at(data, 0, tag.swap_bytes());
    let size = read_u16_at(data, 4);
    write_u16_at(data, 4, size.swap_bytes());
}

/// The global record-save buffer: the allocation the form records
/// are assembled in, its used size, and the byte-swap mode the save
/// system is running in.
#[derive(Clone, Debug, Default)]
pub struct RecordSaveBuffer {
    /// The buffer's bytes (the allocation).
    pub data: Vec<u8>,
    /// The used size, tracked separately from the allocation
    /// because releasing the buffer does not reset it in the
    /// original.
    pub size: usize,
    /// Whether the save system byte-swaps stored values.
    pub swap_bytes: bool,
}

impl RecordSaveBuffer {
    /// Begin a form record: when the form's flags bit 14 is set,
    /// nothing happens. Otherwise the buffer is allocated at the
    /// header size and the header is written — the form's flags
    /// (masked to 0x30032fe0 when the form type is not 1), the type
    /// tag for the form's type, the form ID, and the constant word
    /// 15 — then the form's virtual component-save step runs.
    pub fn begin_form_record(
        &mut self,
        form: &FormCore,
        type_tag: u32,
        host: &mut dyn FormCoreHost,
    ) {
        if (form.flags >> 14) & 1 != 0 {
            return;
        }
        self.data = vec![0; 0x18];
        self.size = 0x18;
        let mut header_flags = form.flags;
        if form.form_type != 1 {
            header_flags &= 0x3003_2fe0;
        }
        write_u32_at(&mut self.data, 8, header_flags);
        write_u32_at(&mut self.data, 0, type_tag);
        write_u32_at(&mut self.data, 12, form.form_id);
        write_u32_at(&mut self.data, 4, 0);
        write_u16_at(&mut self.data, 0x14, 15);
        write_u32_at(&mut self.data, 0x10, 0);
        write_u16_at(&mut self.data, 0x16, 0);
        host.save_form_components();
    }

    /// Finish a form record: when the form's flags bit 14 is set,
    /// nothing happens. Otherwise the header's data size is set to
    /// the used size minus the header size, and the header is
    /// byte-swapped when the swap mode is on.
    pub fn finish_form_record(&mut self, form: &FormCore) {
        if (form.flags >> 14) & 1 != 0 {
            return;
        }
        if self.data.len() < 0x18 {
            return;
        }
        let data_size = (self.size - 0x18) as u32;
        write_u32_at(&mut self.data, 4, data_size);
        if self.swap_bytes {
            let (header, _) = self.data.split_at_mut(0x18);
            swap_record_header(header);
        }
    }

    /// Write a single-word chunk: the value is byte-swapped first
    /// when the swap mode is on, then written as a chunk of four
    /// bytes.
    pub fn write_chunk_value(&mut self, tag: u32, value: u32) {
        let value = if self.swap_bytes {
            value.swap_bytes()
        } else {
            value
        };
        self.write_chunk(tag, &value.to_le_bytes());
    }

    /// Write a chunk: a payload longer than 0xffff is preceded by
    /// an 'XXXX' chunk holding the full size (itself byte-swapped
    /// when the swap mode is on) and the chunk's own stored size
    /// becomes zero. The buffer grows by the payload size plus the
    /// six-byte chunk header; the header (tag, then size word) is
    /// written at the old end and byte-swapped when the swap mode
    /// is on; the payload follows the header.
    pub fn write_chunk(&mut self, tag: u32, payload: &[u8]) {
        let stored_size: u16 = if payload.len() > 0xffff {
            let full_size = payload.len() as u32;
            let stored = if self.swap_bytes {
                full_size.swap_bytes()
            } else {
                full_size
            };
            self.write_chunk(0x5858_5858, &stored.to_le_bytes());
            0
        } else {
            payload.len() as u16
        };
        let offset = self.size;
        self.size = offset + payload.len() + 6;
        if self.data.len() < self.size {
            self.data.resize(self.size, 0);
        }
        write_u32_at(&mut self.data, offset, tag);
        write_u16_at(&mut self.data, offset + 4, stored_size);
        if self.swap_bytes {
            let (rest, _) = self.data.split_at_mut(offset + 6);
            swap_chunk_header(&mut rest[offset..]);
        }
        self.data[offset + 6..offset + 6 + payload.len()].copy_from_slice(payload);
    }

    /// Grow a chunk that starts at the given offset in the buffer
    /// by the given count: the chunk header is un-swapped first
    /// when the swap mode is on. When the chunk is empty and the
    /// count word is zero, or the chunk size plus the count word
    /// would exceed 0xffff, the header is restored and false is
    /// returned. Otherwise the chunk's size grows by the full
    /// count, the header is restored, the used size grows by the
    /// count word, the buffer is reallocated to match, and true is
    /// returned.
    pub fn grow_chunk(&mut self, chunk_offset: usize, count: i32) -> bool {
        if self.swap_bytes {
            let (rest, _) = self.data.split_at_mut(chunk_offset + 6);
            swap_chunk_header(&mut rest[chunk_offset..]);
        }
        let size = read_u16_at(&self.data, chunk_offset + 4);
        let count_word = count as u16;
        if (size == 0 && count_word == 0) || (size as i32 + count_word as i32) > 0xffff {
            if self.swap_bytes {
                let (rest, _) = self.data.split_at_mut(chunk_offset + 6);
                swap_chunk_header(&mut rest[chunk_offset..]);
            }
            return false;
        }
        let new_size = (size as i32 + count) as u16;
        write_u16_at(&mut self.data, chunk_offset + 4, new_size);
        if self.swap_bytes {
            let (rest, _) = self.data.split_at_mut(chunk_offset + 6);
            swap_chunk_header(&mut rest[chunk_offset..]);
        }
        self.size += count_word as usize;
        if self.data.len() < self.size {
            self.data.resize(self.size, 0);
        }
        true
    }

    /// Release the buffer: the allocation is freed and the pointer
    /// cleared; the used size is not reset.
    pub fn release(&mut self) {
        self.data = Vec::new();
    }
}

/// A file as the form-ID fixup sees it: its master list and its own
/// file-index byte.
pub trait FormFileView {
    /// The file-index byte of the master at the given one-based
    /// index, when that master exists.
    fn master_file_index(&self, index: u32) -> Option<u8>;
    /// This file's own file-index byte.
    fn own_file_index(&self) -> u8;
}

/// Fix up a form ID against a file: an ID in the small-identifier
/// range (1..=0x7ff) is left alone, and a missing file changes
/// nothing. Otherwise the ID's top byte becomes the file-index
/// byte of the master at index (top byte + 1) — or the file's own
/// index byte when no such master exists — and the low 24 bits are
/// kept.
pub fn fixup_form_id(id: &mut u32, file: Option<&dyn FormFileView>) {
    if *id == 0 || *id > 0x7ff {
        if let Some(file) = file {
            let master_index = (*id >> 24) + 1;
            let top = match file.master_file_index(master_index) {
                Some(index) => index,
                None => file.own_file_index(),
            };
            *id = ((top as u32) << 24) | (*id & 0x00ff_ffff);
        }
    }
}

/// The global manager's stream, as the manager flags pair sees it:
/// a word write entry point and a word read entry point on the
/// manager object. Unlike the flags save/load pair above, there is
/// no gating flag byte on the stream itself — the rows' own
/// argument bit 0 gates the transfer.
pub trait ManagerFlagsStream {
    /// Write one word through the manager's write entry point.
    fn write_manager_value(&mut self, value: u32);
    /// Read one word through the manager's read entry point.
    fn read_manager_value(&mut self) -> u32;
}

impl FormCore {
    /// Save the stored flags word through the global manager's
    /// stream, when the argument's bit 0 is set.
    pub fn save_flags_to_manager(&self, argument: u32, stream: &mut dyn ManagerFlagsStream) {
        if argument & 1 != 0 {
            stream.write_manager_value(self.flags);
        }
    }

    /// Load the stored flags word through the global manager's
    /// stream, when the argument's bit 0 is set: a word is read,
    /// then only the bits in the selected mask are taken from it —
    /// the wide mask when this form's cast test succeeds, the
    /// narrow mask otherwise.
    pub fn load_flags_from_manager(
        &mut self,
        argument: u32,
        stream: &mut dyn ManagerFlagsStream,
        cast_succeeds: bool,
    ) {
        if argument & 1 != 0 {
            let read = stream.read_manager_value();
            let mask: u32 = if cast_succeeds {
                0x0091_2860
            } else {
                0x4000_0c20
            };
            self.flags = (self.flags & !mask) | (read & mask);
        }
    }
}

/// A form's save-data component values, as the save-data family
/// sees them: each field is present only when the form carries the
/// corresponding component (the original reaches each one through a
/// cast of the form). The stored field of each component sits at
/// the same offset in the original; the port keeps the values
/// themselves.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ComponentDataView {
    /// The uses component's byte.
    pub uses: Option<u8>,
    /// The value component's stored word.
    pub value: Option<i32>,
    /// The health component's stored word.
    pub health: Option<u32>,
    /// The weight component's stored float.
    pub weight: Option<f32>,
    /// The quality component's stored byte (written out as a
    /// float; see the save operation).
    pub quality: Option<u8>,
    /// The attack-damage component's damage word, already read
    /// through its getter.
    pub damage: Option<u16>,
    /// The attributes component's seven stored bytes.
    pub attributes: Option<[u8; 7]>,
    /// The clip-rounds component's byte.
    pub clip_rounds: Option<u8>,
}

impl ComponentDataView {
    /// The total size of the component values, in the original's
    /// accumulation order: uses sets the size to 1, then value,
    /// health, weight and quality add 4 each, damage adds 2,
    /// attributes add 7, and clip rounds add 1.
    pub fn total_size(&self) -> u16 {
        let mut size: u16 = 0;
        if self.uses.is_some() {
            size = 1;
        }
        if self.value.is_some() {
            size += 4;
        }
        if self.health.is_some() {
            size += 4;
        }
        if self.weight.is_some() {
            size += 4;
        }
        if self.quality.is_some() {
            size += 4;
        }
        if self.damage.is_some() {
            size += 2;
        }
        if self.attributes.is_some() {
            size += 7;
        }
        if self.clip_rounds.is_some() {
            size += 1;
        }
        size
    }
}

impl RecordSaveBuffer {
    /// Write a chunk header with no payload: the used size grows
    /// by the six header bytes and the header (tag, then a zero
    /// size word) is byte-swapped when the swap mode is on.
    pub fn write_empty_chunk(&mut self, tag: u32) {
        self.write_small_chunk(tag, &[]);
    }

    /// Write a chunk holding a single byte: the header's size word
    /// is 1 and the byte follows the header.
    pub fn write_byte_chunk(&mut self, tag: u32, value: u8) {
        self.write_small_chunk(tag, &[value]);
    }

    /// Write a chunk holding a single word: the value itself is
    /// byte-swapped first when the swap mode is on, then stored
    /// after a header whose size word is 2.
    pub fn write_word_chunk(&mut self, tag: u32, value: u16) {
        let value = if self.swap_bytes {
            value.swap_bytes()
        } else {
            value
        };
        self.write_small_chunk(tag, &value.to_le_bytes());
    }

    /// Write a chunk holding a single dword: the value itself is
    /// byte-swapped first when the swap mode is on, then stored
    /// after a header whose size word is 4.
    pub fn write_dword_chunk(&mut self, tag: u32, value: u32) {
        let value = if self.swap_bytes {
            value.swap_bytes()
        } else {
            value
        };
        self.write_small_chunk(tag, &value.to_le_bytes());
    }

    /// The shared body of the small chunk writers: the buffer
    /// grows by the payload size plus the six-byte header, the
    /// header (tag, then the payload size as a word) is written at
    /// the old end and byte-swapped when the swap mode is on, and
    /// the payload follows the header. Unlike the general chunk
    /// write, no oversize prefix chunk is ever produced — the
    /// original writes these headers directly.
    fn write_small_chunk(&mut self, tag: u32, payload: &[u8]) {
        let offset = self.size;
        self.size = offset + payload.len() + 6;
        if self.data.len() < self.size {
            self.data.resize(self.size, 0);
        }
        write_u32_at(&mut self.data, offset, tag);
        write_u16_at(&mut self.data, offset + 4, payload.len() as u16);
        if self.swap_bytes {
            let (rest, _) = self.data.split_at_mut(offset + 6);
            swap_chunk_header(&mut rest[offset..]);
        }
        self.data[offset + 6..offset + 6 + payload.len()].copy_from_slice(payload);
    }

    /// Write an array of dwords as one chunk: when the swap mode
    /// is on, a copy of the array is byte-swapped element by
    /// element first; otherwise the array is written as it is.
    pub fn write_dword_array(&mut self, tag: u32, values: &[u32]) {
        if self.swap_bytes {
            let swapped: Vec<u8> = values
                .iter()
                .flat_map(|value| value.swap_bytes().to_le_bytes())
                .collect();
            self.write_chunk(tag, &swapped);
        } else {
            let bytes: Vec<u8> = values
                .iter()
                .flat_map(|value| value.to_le_bytes())
                .collect();
            self.write_chunk(tag, &bytes);
        }
    }

    /// Write an array of words as one chunk: when the swap mode is
    /// on, a copy of the array is byte-swapped element by element
    /// first; otherwise the array is written as it is.
    pub fn write_word_array(&mut self, tag: u32, values: &[u16]) {
        if self.swap_bytes {
            let swapped: Vec<u8> = values
                .iter()
                .flat_map(|value| value.swap_bytes().to_le_bytes())
                .collect();
            self.write_chunk(tag, &swapped);
        } else {
            let bytes: Vec<u8> = values
                .iter()
                .flat_map(|value| value.to_le_bytes())
                .collect();
            self.write_chunk(tag, &bytes);
        }
    }

    /// Save a form's data block together with its component
    /// values: a payload longer than 0xffff is reported and
    /// nothing is written. Otherwise the payload is written as a
    /// 'DATA' chunk; when the form carries no component values,
    /// that is all. When it does, the DATA chunk is grown by the
    /// component total (giving up, with the chunk left at its
    /// original size, when the growth fails) and the values are
    /// appended inside the chunk in the order uses, value, health,
    /// weight, quality, damage, attributes, clip rounds — dwords
    /// and words byte-swapped when the swap mode is on, the
    /// quality byte written as the float it converts to, the
    /// attributes as their seven stored bytes.
    pub fn save_form_data(
        &mut self,
        payload: &[u8],
        components: &ComponentDataView,
        host: &mut dyn FormCoreHost,
    ) {
        if payload.len() > 0xffff {
            host.report_diagnostic("MASTERFILE: Trying to SaveData that's too large.");
            return;
        }
        let offset = self.size;
        self.write_chunk(0x4154_4144, payload);
        let total = components.total_size();
        if total == 0 {
            return;
        }
        if !self.grow_chunk(offset, total as i32) {
            return;
        }
        let mut cursor = offset + 6 + payload.len();
        if let Some(uses) = components.uses {
            self.data[cursor] = uses;
            cursor += 1;
        }
        if let Some(value) = components.value {
            let stored = if self.swap_bytes {
                value.swap_bytes()
            } else {
                value
            };
            write_u32_at(&mut self.data, cursor, stored as u32);
            cursor += 4;
        }
        if let Some(health) = components.health {
            let stored = if self.swap_bytes {
                health.swap_bytes()
            } else {
                health
            };
            write_u32_at(&mut self.data, cursor, stored);
            cursor += 4;
        }
        if let Some(weight) = components.weight {
            let bits = weight.to_bits();
            let stored = if self.swap_bytes {
                bits.swap_bytes()
            } else {
                bits
            };
            write_u32_at(&mut self.data, cursor, stored);
            cursor += 4;
        }
        if let Some(quality) = components.quality {
            let bits = (quality as f32).to_bits();
            let stored = if self.swap_bytes {
                bits.swap_bytes()
            } else {
                bits
            };
            write_u32_at(&mut self.data, cursor, stored);
            cursor += 4;
        }
        if let Some(damage) = components.damage {
            let stored = if self.swap_bytes {
                damage.swap_bytes()
            } else {
                damage
            };
            write_u16_at(&mut self.data, cursor, stored);
            cursor += 2;
        }
        if let Some(attributes) = components.attributes {
            self.data[cursor..cursor + 7].copy_from_slice(&attributes);
            cursor += 7;
        }
        if let Some(clip_rounds) = components.clip_rounds {
            self.data[cursor] = clip_rounds;
        }
    }

    /// Save a form's component values with an empty data payload:
    /// the save-data operation called with no payload bytes.
    pub fn save_empty_form_data(
        &mut self,
        components: &ComponentDataView,
        host: &mut dyn FormCoreHost,
    ) {
        self.save_form_data(&[], components, host);
    }
}

/// The collaborator the form-description row reaches outside
/// itself: the formatting entry point that renders a format
/// string with a type name, a name and a value into an output
/// buffer.
pub trait FormDescriptionHost {
    /// The name of a form type, from the form-type table (the name
    /// pointer at the type's table entry).
    fn form_type_name(&mut self, form_type: u8) -> String;
    /// Render the description with the given verbatim format
    /// string and arguments into the output buffer.
    fn format_description(&mut self, format: &str, type_name: &str, name: &str, value: u32);
}

impl FormCore {
    /// Format this form's description into an output buffer
    /// through the formatting entry point: the type's name from
    /// the form-type table, an empty name string, and this form's
    /// ID value, under the original's verbatim format.
    pub fn format_description(&self, host: &mut dyn FormDescriptionHost) {
        let type_name = host.form_type_name(self.form_type);
        host.format_description("%s Form '%s' (%08X)", &type_name, "", self.form_id);
    }
}
