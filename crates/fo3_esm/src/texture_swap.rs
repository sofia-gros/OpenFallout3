//! Model name-set and texture-swap rows: the packed string
//! write, the owned entry array clear and copy, the name-set
//! load and copy, the reference-counted string assignment, the
//! texture-swap serialization, its loader and the chunk-load
//! dispatch.
//!
//! Casts, virtual calls and collaborator results appear as
//! optional views or host traits, as in the other w01 modules:
//! each carries exactly the result the original branches on.
//! Releasing a held pointer through the original's allocator is
//! modelled by dropping the held value; the allocator itself is
//! not modelled.

use crate::form_core::RecordSaveBuffer;
use crate::model_component::{DwordArray, ModelNameList, SoundName};

/// The length of a C string stored as characters: the count of
/// bytes before the first zero byte.
fn c_string_length(characters: &[u8]) -> usize {
    characters
        .iter()
        .position(|byte| *byte == 0)
        .unwrap_or(characters.len())
}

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

impl ModelNameList {
    /// Add a name to the list when it is not already present:
    /// the membership test runs first; a new name is copied into
    /// a fresh allocation of length + 1 and appended. The name
    /// is dereferenced unconditionally, as in the original.
    pub fn add_name(&mut self, name: &[u8]) {
        if self.contains_name(Some(name)) {
            return;
        }
        let length = c_string_length(name);
        let copy = name[..length].to_vec();
        if self.names.len() == 1 && self.names[0].is_none() {
            self.names[0] = Some(copy);
        } else {
            self.names.push(Some(copy));
        }
    }
}

/// A list of strings packed into one chunk on save.
pub struct PackedStringList {
    /// The strings in list order; a node may hold no string.
    pub strings: Vec<Option<Vec<u8>>>,
}

impl PackedStringList {
    /// Whether the list is empty: the head node holds no string
    /// and has no successor.
    fn is_empty(&self) -> bool {
        self.strings.is_empty()
            || (self.strings.len() == 1 && self.strings[0].is_none())
    }

    /// Write the list as one packed chunk under the given tag:
    /// an empty list writes nothing. The total size is 1 plus,
    /// for every node holding a string, its length + 1; each
    /// string is copied in with the bounded copy, a final zero
    /// byte closes the buffer, the chunk is written with the
    /// total size and the buffer is released.
    pub fn write_packed_strings(&self, buffer: &mut RecordSaveBuffer, tag: u32) {
        if self.is_empty() {
            return;
        }
        let mut total: u32 = 1;
        for node in &self.strings {
            if let Some(string) = node {
                total += c_string_length(string) as u32 + 1;
            }
        }
        let mut packed: Vec<u8> = Vec::with_capacity(total as usize);
        for node in &self.strings {
            if let Some(string) = node {
                let length = c_string_length(string);
                packed.extend_from_slice(&string[..length]);
                packed.push(0);
            }
        }
        packed.push(0);
        buffer.write_chunk(tag, &packed);
    }
}

/// An owned array of dword-array entries: a count and the array
/// pointer.
pub struct OwnedDwordArrays {
    /// The entries in array order.
    pub entries: Vec<DwordArray>,
}

impl OwnedDwordArrays {
    /// Clear the array: every non-null entry is released through
    /// the held-pointer release and freed, the array itself is
    /// freed and its pointer zeroed, and the count is zeroed
    /// unconditionally after.
    pub fn clear_entries(&mut self) {
        for entry in &mut self.entries {
            entry.data = Vec::new();
            entry.count = 0;
        }
        self.entries = Vec::new();
    }

    /// Copy from a source array: the clear runs first; when the
    /// source count is zero nothing more happens. Otherwise the
    /// count is copied, a new array is allocated, and each
    /// element is default-constructed (zero count byte, zero
    /// array pointer) and then filled by the dword-array copy
    /// from the source element.
    pub fn copy_from(&mut self, source: &OwnedDwordArrays) {
        self.clear_entries();
        if source.entries.is_empty() {
            return;
        }
        self.entries = source
            .entries
            .iter()
            .map(|source_entry| {
                let mut entry = DwordArray {
                    count: 0,
                    data: Vec::new(),
                };
                entry.copy_from(source_entry);
                entry
            })
            .collect();
    }
}

/// A view of a chunk file for the load rows: its current chunk
/// type, the chunk size dword, the version word and the chunk
/// read.
pub trait ChunkFileView {
    /// The current chunk type (the chunk-type call).
    fn chunk_type(&self) -> u32;
    /// The chunk size stored in the file.
    fn chunk_size(&self) -> u32;
    /// The file version word.
    fn version(&self) -> u32;
    /// Read the current chunk into the buffer; the second
    /// argument is passed through as given by the caller.
    fn read_chunk(&mut self, buffer: &mut [u8], size_argument: u32);
}

/// The entries load seam for the name set's entries member.
pub trait EntriesLoader {
    /// Load the entries from the chunk file for the owner.
    fn load_entries(
        &mut self,
        entries: &mut OwnedDwordArrays,
        owner: usize,
        file: &mut dyn ChunkFileView,
    );
}

/// A model name set: the name list and the owned entries.
pub struct ModelNameSet {
    /// The name list (at +0x04).
    pub names: ModelNameList,
    /// The owned entries (at +0x0C).
    pub entries: OwnedDwordArrays,
}

impl ModelNameSet {
    /// Load the name set from a chunk file: a null file or a
    /// null owner does nothing. The 'TFIN' chunk delegates to
    /// the entries load; the 'ZFIN' chunk is read into a fresh
    /// buffer of the chunk size and each zero-terminated name in
    /// it is added until a zero byte ends the sequence; the
    /// buffer is freed after.
    pub fn load_from_file(
        &mut self,
        owner: usize,
        file: Option<&mut dyn ChunkFileView>,
        loader: &mut dyn EntriesLoader,
    ) {
        let Some(file) = file else {
            return;
        };
        if owner == 0 {
            return;
        }
        match file.chunk_type() {
            0x5446_494e => {
                loader.load_entries(&mut self.entries, owner, file);
            }
            0x5a46_494e => {
                let size = file.chunk_size() as usize;
                let mut buffer = vec![0u8; size];
                file.read_chunk(&mut buffer, 0);
                let mut start = 0usize;
                while buffer.get(start).copied().unwrap_or(0) != 0 {
                    let length = c_string_length(&buffer[start..]);
                    self.names.add_name(&buffer[start..start + length]);
                    start += length + 1;
                }
            }
            _ => {}
        }
    }
}

/// A model list viewed as a copy source: its name list and its
/// owned entries.
pub struct ModelListSource<'a> {
    /// The source's name list.
    pub names: &'a ModelNameList,
    /// The source's owned entries.
    pub entries: &'a OwnedDwordArrays,
}

/// A copy target for the model-list copy: the original calls
/// this object's virtual slot +0x04 (its clear operation) before
/// copying.
pub trait ModelListCopyTarget {
    /// Clear through the virtual slot +0x04 call.
    fn clear_through_virtual_slot(&mut self);
    /// The target's name set.
    fn name_set(&mut self) -> &mut ModelNameSet;
}

/// Copy from a model list component: a failed cast does
/// nothing. On success the target is cleared through its
/// virtual slot, every source name not already present is
/// copied in and appended, and the owned entries are copied.
pub fn copy_from_model_list(
    target: &mut dyn ModelListCopyTarget,
    source: Option<&ModelListSource>,
) {
    let Some(source) = source else {
        return;
    };
    target.clear_through_virtual_slot();
    let set = target.name_set();
    for node in &source.names.names {
        if let Some(name) = node {
            if !set.names.contains_name(Some(name)) {
                set.names.add_name(name);
            }
        }
    }
    set.entries.copy_from(source.entries);
}

/// The host side of the reference-counted string: the shared
/// empty string's value and the count increment.
pub trait SharedStringHost {
    /// The shared empty string's value (the stored global).
    fn empty_string_value(&self) -> usize;
    /// Increment the reference count stored before the value.
    fn increment_ref_count(&self, value: usize);
}

/// A reference-counted string value.
pub struct SharedString {
    /// The string value (at +0x00).
    pub value: usize,
}

impl SharedString {
    /// Assign from a source string: unless the source's value
    /// is the shared empty string's value, its reference count
    /// is incremented; then this value takes the source's value.
    /// The old value's count is not decremented.
    pub fn assign_from(&mut self, source: &SharedString, host: &dyn SharedStringHost) {
        if source.value != host.empty_string_value() {
            host.increment_ref_count(source.value);
        }
        self.value = source.value;
    }
}

/// A stored string pointer, or none for a null pointer.
pub struct StoredString {
    /// The string characters (at +0x00), or none for null.
    pub characters: Option<Vec<u8>>,
}

impl StoredString {
    /// The string equality test: identical pointers are equal;
    /// when either side is null the result is false; otherwise
    /// the case-insensitive compare decides.
    pub fn equals(&self, other: Option<&[u8]>) -> bool {
        match (self.characters.as_deref(), other) {
            (None, None) => true,
            (Some(mine), Some(theirs)) => {
                std::ptr::eq(mine, theirs) || c_strings_equal_case_insensitive(mine, theirs)
            }
            _ => false,
        }
    }
}

/// A texture set viewed for serialization: the ID dword stored
/// in it.
pub struct TextureSetView {
    /// The ID dword (at the texture set +0x0C).
    pub id_dword: u32,
}

/// One texture-swap entry.
pub struct TextureSwapEntry {
    /// The texture set (at +0x00), when one is held.
    pub texture_set: Option<TextureSetView>,
    /// The index (at +0x04).
    pub index: u32,
    /// The name characters (at +0x08).
    pub name: Vec<u8>,
}

/// A texture-swap list.
pub struct TextureSwapList {
    /// The entries in list order.
    pub entries: Vec<TextureSwapEntry>,
}

impl TextureSwapList {
    /// Whether the list is empty: its head holds no entry and
    /// has no successor.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Serialize the list: the outputs are zeroed first, and an
    /// empty list leaves them zero and returns false. Otherwise
    /// the size is 4 plus, per entry, 4 and the name length + 8;
    /// the buffer holds the entry count (byte-swapped when the
    /// swap mode is on), then per entry the name length, the
    /// name bytes, the texture set's ID dword (or zero when no
    /// texture set is held) and the index — the length, ID and
    /// index themselves unswapped. The result is whether a
    /// buffer was produced.
    pub fn serialize(&self, swap_bytes: bool) -> (Option<Vec<u8>>, u32) {
        let mut out_data: Option<Vec<u8>> = None;
        let mut out_size: u32 = 0;
        if !self.entries.is_empty() {
            out_size = 4;
            let mut count: u32 = 0;
            for entry in &self.entries {
                out_size += 4;
                out_size += c_string_length(&entry.name) as u32 + 8;
                count += 1;
            }
            let mut bytes: Vec<u8> = Vec::with_capacity(out_size as usize);
            let stored_count = if swap_bytes {
                count.swap_bytes()
            } else {
                count
            };
            bytes.extend_from_slice(&stored_count.to_le_bytes());
            for entry in &self.entries {
                let length = c_string_length(&entry.name);
                bytes.extend_from_slice(&(length as u32).to_le_bytes());
                bytes.extend_from_slice(&entry.name[..length]);
                let id = entry
                    .texture_set
                    .as_ref()
                    .map(|texture_set| texture_set.id_dword)
                    .unwrap_or(0);
                bytes.extend_from_slice(&id.to_le_bytes());
                bytes.extend_from_slice(&entry.index.to_le_bytes());
            }
            out_data = Some(bytes);
        }
        (out_data, out_size)
    }
}

/// A form viewed for the texture-swap test: the resolver result
/// and the direct cast result, each a texture-swap list when
/// present.
pub struct TextureSwapLookup<'a> {
    /// The resolver's texture-swap list, when it resolves.
    pub resolved: Option<&'a TextureSwapList>,
    /// The cast's texture-swap list, when the cast succeeds.
    pub cast: Option<&'a TextureSwapList>,
}

/// Whether a form has a texture swap: the resolver is consulted
/// first and the cast only when it resolves nothing; the
/// result is whether the found list is non-empty.
pub fn form_has_texture_swap(lookup: &TextureSwapLookup) -> bool {
    let list = lookup.resolved.or(lookup.cast);
    match list {
        Some(list) => !list.is_empty(),
        None => false,
    }
}

/// A texture-swap model: its sound name and its swap list.
pub struct TextureSwapModel {
    /// The sound name component.
    pub sound_name: SoundName,
    /// The texture-swap list (at +0x18).
    pub swaps: TextureSwapList,
}

impl TextureSwapModel {
    /// Save the model: the sound-name save runs with the first
    /// two tags; then the swap list is serialized and, when a
    /// buffer was produced, written under the third tag through
    /// the chunk writer and freed.
    pub fn save_texture_swap(
        &self,
        buffer: &mut RecordSaveBuffer,
        first_tag: u32,
        second_tag: u32,
        chunk_tag: u32,
        path_getter: &dyn Fn(),
    ) {
        self.sound_name
            .save_sound_name(buffer, first_tag, second_tag, path_getter);
        let (data, size) = self.swaps.serialize(buffer.swap_bytes);
        if let Some(data) = data {
            buffer.write_chunk(chunk_tag, &data[..size as usize]);
        }
    }
}

/// The registration seam of the texture-swap loader: a found
/// swap is registered under its name with its geometry index
/// and texture.
pub trait TextureSwapRegistry {
    /// Register one swap (name, geometry index, texture).
    fn register_swap(&mut self, name: &[u8], geometry_index: i32, texture: u32);
}

/// Read one dword from a byte slice at the cursor.
fn read_dword(data: &[u8], position: usize) -> u32 {
    u32::from_le_bytes([
        data[position],
        data[position + 1],
        data[position + 2],
        data[position + 3],
    ])
}

/// Load serialized texture swaps into the registry: a null
/// buffer or a size of at most 4 succeeds at once. The first
/// dword is the entry count; per entry the name length, the
/// name, the texture dword and — only for version 15 or
/// later — the geometry index are read, and any short read
/// fails the whole load. An entry is registered only when its
/// name is non-empty and its texture is non-zero.
pub fn load_serialized_swaps(
    registry: &mut dyn TextureSwapRegistry,
    data: Option<&[u8]>,
    version: u32,
) -> bool {
    let Some(data) = data else {
        return true;
    };
    if data.len() <= 4 {
        return true;
    }
    let mut position = 0usize;
    let mut remaining = data.len();
    let mut count = read_dword(data, position);
    position += 4;
    remaining -= 4;
    while count != 0 {
        count -= 1;
        let mut name = [0u8; 0x104];
        let name_length: usize;
        if 4 <= remaining {
            name_length = read_dword(data, position) as usize;
            position += 4;
            remaining -= 4;
        } else {
            return false;
        }
        if name_length <= remaining && name_length < 0x104 {
            name[..name_length].copy_from_slice(&data[position..position + name_length]);
            name[name_length] = 0;
            position += name_length;
            remaining -= name_length;
        } else {
            return false;
        }
        let texture: u32;
        if 4 <= remaining {
            texture = read_dword(data, position);
            position += 4;
            remaining -= 4;
        } else {
            return false;
        }
        let mut geometry_index: i32 = -1;
        if version >= 15 {
            if 4 <= remaining {
                geometry_index = read_dword(data, position) as i32;
                position += 4;
                remaining -= 4;
            } else {
                return false;
            }
        }
        if name[0] != 0 && texture != 0 {
            let length = c_string_length(&name);
            registry.register_swap(&name[..length], geometry_index, texture);
        }
    }
    true
}

/// A model viewed for the chunk-load dispatch: it can load
/// serialized texture swaps and load itself from a chunk file.
pub trait SwapModelLoader {
    /// Load serialized texture swaps (the serialized loader).
    fn load_serialized(&mut self, data: &[u8], version: u32) -> bool;
    /// Load the model from the chunk file (the model loader).
    fn load_model_from_file(&mut self, file: &mut dyn ChunkFileView);
}

/// Dispatch a model chunk load: a null file or a null model
/// does nothing. The four 'MODxS' chunk types read the chunk
/// into a fresh buffer and run the serialized loader with the
/// file's version; otherwise a model record type delegates to
/// the model loader; anything else does nothing.
pub fn dispatch_model_chunk_load(
    model: Option<&mut dyn SwapModelLoader>,
    file: Option<&mut dyn ChunkFileView>,
) {
    let (Some(model), Some(file)) = (model, file) else {
        return;
    };
    let chunk = file.chunk_type();
    match chunk {
        0x5332_4f4d | 0x5333_4f4d | 0x5334_4f4d | 0x5344_4f4d => {
            let size = file.chunk_size();
            let mut buffer = vec![0u8; size as usize];
            file.read_chunk(&mut buffer, size);
            model.load_serialized(&buffer, file.version());
        }
        _ => {
            if crate::model_component::is_model_record_type(chunk) {
                model.load_model_from_file(file);
            }
        }
    }
}
