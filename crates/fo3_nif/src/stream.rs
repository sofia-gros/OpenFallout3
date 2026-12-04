//! Gamebryo stream runtime: the binary stream, the memory stream, the
//! global object-loader / post-process registries, and the NIF load/save
//! pipeline (header, RTTI table, object size table, fixed strings, groups,
//! object bodies, linking, top-level objects).
//!
//! The pipeline operates on stream objects: plain data holders that know
//! how to read their own binary body, link themselves against the loaded
//! object table, and finish linking, mirroring the original virtual
//! LoadBinary / LinkObject / PostLinkObject sequence.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::{Mutex, OnceLock};

/// Highest NIF version the stream accepts and writes (20.2.0.7).
pub const MAX_NIF_VERSION: u32 = 0x1402_0007;
/// Lowest NIF version the stream accepts (4.2.1.0). Provenance: the original executable header reader compares the file version against this bound, stored in its data section, and rejects lower versions as too old; the adjacent maximum bound is 0x14020007.
pub const MIN_NIF_VERSION: u32 = 0x0402_0100;
/// Highest NIF user version the stream accepts and writes.
pub const MAX_USER_VERSION: u32 = 11;
/// Lowest NIF user version the stream accepts. Provenance: the original executable header reader compares the user version against a zero-initialised bound that is never written at runtime, so the minimum is 0 and this check never fires for an unsigned value.
pub const MIN_USER_VERSION: u32 = 0;
/// Lowest Bethesda stream version the header reader accepts.
pub const MIN_BS_VERSION: u32 = 0x15;
/// Header line written at the start of every saved file.
pub const HEADER_LINE: &str = "Gamebryo File Format, Version 20.2.0.7\n";
/// Link ID written / read for a null object reference.
pub const NULL_LINK_ID: u32 = 0xFFFF_FFFF;
/// Path buffers in the stream hold at most this many bytes plus terminator.
pub const MAX_PATH_BYTES: usize = 0x103;
/// Read buffer size used when a file is opened through the stream.
pub const FILE_READ_BUFFER_SIZE: u32 = 0x8000;

/// Stream error codes, stored alongside the error message text.
pub mod error_code {
    /// The file could not be opened.
    pub const CANNOT_OPEN_FILE: u32 = 1;
    /// The header line does not mark the data as a NIF file.
    pub const NOT_A_NIF_FILE: u32 = 2;
    /// The file (or one of its version fields) is below the minimum.
    pub const VERSION_TOO_OLD: u32 = 3;
    /// The file (or one of its version fields) is above the maximum.
    pub const UNKNOWN_VERSION: u32 = 4;
    /// A named object class has no registered create function.
    pub const NO_CREATE_FUNCTION: u32 = 5;
    /// The file endianness does not match the host.
    pub const ENDIAN_MISMATCH: u32 = 6;
}

/// Background load state of a stream.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThreadStatus {
    Idle = 0,
    Loading = 1,
    Cancelling = 2,
    Pausing = 3,
    Paused = 4,
}

/// Copies a path into a fixed-size path buffer: at most `MAX_PATH_BYTES`
/// bytes are taken from the source.
pub fn copy_file_path(source: &str) -> String {
    source.chars().take(MAX_PATH_BYTES).collect()
}

/// Standardizes a file path in place: every forward slash becomes a
/// backslash, and a separator is dropped when the previous character was
/// also a separator and its index is greater than 1. Returns whether
/// anything changed (a converted slash, or a dropped repeated separator).
pub fn standardize_file_path(path: &mut String) -> bool {
    let mut changed = false;
    let mut previous_was_separator = false;
    let mut output: Vec<u8> = Vec::with_capacity(path.len());
    for (index, byte) in path.bytes().enumerate() {
        let mut current = byte;
        if current == b'/' {
            changed = true;
            current = b'\\';
        }
        let is_separator = current == b'\\';
        if is_separator && previous_was_separator && index > 1 {
            changed = true;
        } else {
            output.push(current);
            previous_was_separator = is_separator;
        }
    }
    *path = String::from_utf8_lossy(&output).into_owned();
    changed
}

/// Packs a dotted version string ("20.2.0.7") into a 32-bit version word:
/// each token is converted to a number and shifted into successive bytes
/// starting at bit 24, using a 16-byte scratch buffer for the copy.
pub fn pack_version_string(text: &str) -> u32 {
    let mut buffer = [0u8; 16];
    let bytes = text.as_bytes();
    let count = bytes.len().min(15);
    buffer[..count].copy_from_slice(&bytes[..count]);
    let copied = std::str::from_utf8(&buffer[..count]).unwrap_or("");
    let mut shift: i32 = 24;
    let mut value: u32 = 0;
    for token in copied.split('.') {
        let number: i64 = token.parse().unwrap_or(0);
        if shift >= 0 {
            value |= (number as u32) << shift;
        }
        shift -= 8;
    }
    value
}

/// A byte stream with a position, an endian-swap flag, and a running total
/// of bytes transferred (every read/write adds its byte count to the total,
/// matching the underlying stream's accounting field).
#[derive(Clone, Debug)]
pub struct BinaryStream {
    data: Vec<u8>,
    position: usize,
    endian_swap: bool,
    pub bytes_transferred: u32,
    good: bool,
}

impl BinaryStream {
    /// Creates a read stream over an existing buffer.
    pub fn from_buffer(data: Vec<u8>) -> Self {
        BinaryStream {
            data,
            position: 0,
            endian_swap: false,
            bytes_transferred: 0,
            good: true,
        }
    }

    /// Creates an empty write stream.
    pub fn new_empty() -> Self {
        BinaryStream {
            data: Vec::new(),
            position: 0,
            endian_swap: false,
            bytes_transferred: 0,
            good: true,
        }
    }

    /// Whether the stream is usable (the check the load entry point makes
    /// before it accepts the stream).
    pub fn is_good(&self) -> bool {
        self.good
    }

    pub fn set_good(&mut self, good: bool) {
        self.good = good;
    }

    pub fn set_endian_swap(&mut self, swap: bool) {
        self.endian_swap = swap;
    }

    pub fn endian_swap(&self) -> bool {
        self.endian_swap
    }

    pub fn position(&self) -> u32 {
        self.position as u32
    }

    /// Moves the position by a signed byte offset.
    pub fn seek_relative(&mut self, offset: i32) {
        let next = self.position as i64 + offset as i64;
        self.position = next.clamp(0, self.data.len() as i64) as usize;
    }

    /// Reads raw bytes; returns how many bytes were actually read and adds
    /// that count to the transferred total.
    pub fn read_bytes(&mut self, out: &mut [u8]) -> u32 {
        let available = self.data.len().saturating_sub(self.position);
        let count = available.min(out.len());
        out[..count].copy_from_slice(&self.data[self.position..self.position + count]);
        self.position += count;
        self.bytes_transferred = self.bytes_transferred.wrapping_add(count as u32);
        count as u32
    }

    /// Writes raw bytes at the current position, growing the buffer.
    pub fn write_bytes(&mut self, bytes: &[u8]) -> u32 {
        let end = self.position + bytes.len();
        if end > self.data.len() {
            self.data.resize(end, 0);
        }
        self.data[self.position..end].copy_from_slice(bytes);
        self.position = end;
        self.bytes_transferred = self.bytes_transferred.wrapping_add(bytes.len() as u32);
        bytes.len() as u32
    }

    fn read_value(&mut self, size: usize) -> u32 {
        let mut buf = [0u8; 8];
        let read = self.read_bytes(&mut buf[..size]);
        if self.endian_swap {
            buf[..size].reverse();
        }
        let mut value: u32 = 0;
        for i in 0..size {
            value |= (buf[i] as u32) << (8 * i);
        }
        let _ = read;
        value
    }

    pub fn read_u8(&mut self) -> u8 {
        self.read_value(1) as u8
    }

    pub fn read_u16(&mut self) -> u16 {
        self.read_value(2) as u16
    }

    pub fn read_u32(&mut self) -> u32 {
        self.read_value(4)
    }

    pub fn read_i32(&mut self) -> i32 {
        self.read_u32() as i32
    }

    fn write_value(&mut self, value: u32, size: usize) -> u32 {
        let mut buf = [0u8; 8];
        for i in 0..size {
            buf[i] = ((value >> (8 * i)) & 0xFF) as u8;
        }
        if self.endian_swap {
            buf[..size].reverse();
        }
        self.write_bytes(&buf[..size])
    }

    pub fn write_u8(&mut self, value: u8) -> u32 {
        self.write_value(value as u32, 1)
    }

    pub fn write_u16(&mut self, value: u16) -> u32 {
        self.write_value(value as u32, 2)
    }

    pub fn write_u32(&mut self, value: u32) -> u32 {
        self.write_value(value, 4)
    }

    /// Reads one line (up to and including the newline, or to the end of
    /// the buffer) into a string of at most `max_len` bytes.
    pub fn read_line(&mut self, max_len: usize) -> String {
        let mut out = Vec::new();
        while out.len() < max_len {
            if self.position >= self.data.len() {
                break;
            }
            let byte = self.data[self.position];
            self.position += 1;
            self.bytes_transferred = self.bytes_transferred.wrapping_add(1);
            out.push(byte);
            if byte == b'\n' {
                break;
            }
        }
        String::from_utf8_lossy(&out).to_string()
    }

    /// Writes a text line (the header-line writer used by the save path).
    pub fn write_line(&mut self, text: &str) -> u32 {
        self.write_bytes(text.as_bytes())
    }

    /// The underlying bytes (read mode) or everything written so far.
    pub fn buffer(&self) -> &[u8] {
        &self.data
    }

    pub fn into_buffer(self) -> Vec<u8> {
        self.data
    }

    /// Logical size of a memory stream used for writing: the highest
    /// position reached.
    pub fn logical_size(&self) -> usize {
        self.data.len()
    }
}

/// A memory-backed binary stream: constructed either over a caller buffer
/// (load path) or empty (save path); the save path hands its buffer back
/// to the caller when the save finishes.
pub struct MemoryStream {
    stream: BinaryStream,
    /// Whether this stream owns its buffer (both flags clear in the
    /// original means the buffer is released with the stream).
    pub buffer_is_borrowed: bool,
}

impl MemoryStream {
    /// Wraps a caller buffer for reading.
    pub fn from_buffer(buffer: &[u8]) -> Self {
        MemoryStream {
            stream: BinaryStream::from_buffer(buffer.to_vec()),
            buffer_is_borrowed: false,
        }
    }

    /// Creates an empty memory stream for writing.
    pub fn new_empty() -> Self {
        MemoryStream {
            stream: BinaryStream::new_empty(),
            buffer_is_borrowed: false,
        }
    }

    pub fn as_binary_stream(&mut self) -> &mut BinaryStream {
        &mut self.stream
    }

    /// Detaches the written buffer and returns it with its logical size.
    pub fn take_buffer(self) -> (Vec<u8>, usize) {
        let size = self.stream.logical_size();
        (self.stream.into_buffer(), size)
    }
}

/// A large array with explicit size bookkeeping: `size` is the logical
/// extent, `effective_size` counts the non-empty slots, `max_size` is the
/// allocated capacity, and `grow_by` is the growth step. Slot emptiness is
/// tracked by the caller's `is_empty` predicate, exactly as the original
/// template tracks it per element type.
pub struct LargeArray<T> {
    pub base: Vec<Option<T>>,
    pub max_size: usize,
    pub size: usize,
    pub effective_size: usize,
    pub grow_by: usize,
}

impl<T> LargeArray<T> {
    pub fn new(grow_by: usize) -> Self {
        LargeArray {
            base: Vec::new(),
            max_size: 0,
            size: 0,
            effective_size: 0,
            grow_by,
        }
    }

    /// Resizes the allocation to `new_max_size`. When shrinking below the
    /// effective size, non-empty slots past the new size are cleared (and
    /// the logical size drops with each cleared slot) before the effective
    /// size is clamped; the surviving effective elements are copied into
    /// the new allocation and the rest are emptied.
    pub fn set_size(&mut self, new_max_size: usize) {
        if new_max_size == self.max_size {
            return;
        }
        if new_max_size < self.effective_size {
            for i in new_max_size..self.effective_size {
                if self.base.get(i).map_or(false, |slot| slot.is_some()) {
                    self.base[i] = None;
                    self.size -= 1;
                }
            }
            self.effective_size = new_max_size;
        }
        let keep = self.effective_size;
        let mut new_base: Vec<Option<T>> = Vec::new();
        new_base.resize_with(new_max_size, || None);
        for i in 0..keep {
            if i < self.base.len() {
                new_base[i] = self.base[i].take();
            }
        }
        self.base = new_base;
        self.max_size = new_max_size;
    }

    /// Stores an element at `index`, extending the logical size to
    /// `index + 1` when needed and adjusting the effective size when the
    /// slot's emptiness changes.
    pub fn set_at(&mut self, index: usize, element: Option<T>) {
        if index >= self.size {
            self.size = index + 1;
            if element.is_some() {
                self.effective_size += 1;
            }
        } else if element.is_some() {
            if self.base.get(index).map_or(true, |slot| slot.is_none()) {
                self.effective_size += 1;
            }
        } else if self.base.get(index).map_or(false, |slot| slot.is_some()) {
            self.effective_size -= 1;
        }
        if index >= self.base.len() {
            self.base.resize_with(index + 1, || None);
        }
        self.base[index] = element;
    }

    pub fn get(&self, index: usize) -> Option<&T> {
        self.base.get(index).and_then(|slot| slot.as_ref())
    }

    pub fn take(&mut self, index: usize) -> Option<T> {
        if index < self.base.len() {
            let taken = self.base[index].take();
            if taken.is_some() && index < self.size {
                self.effective_size = self.effective_size.saturating_sub(1);
            }
            taken
        } else {
            None
        }
    }

    /// Removes every element and resets all size counters.
    pub fn remove_all(&mut self) {
        self.base.clear();
        self.max_size = 0;
        self.size = 0;
        self.effective_size = 0;
    }

    /// The deleting-destructor form for an array holder: the stored base
    /// is released through `remove_all` (which drops every element and
    /// the storage with it), and the return value reports whether the
    /// caller deallocates the holder itself -- the original deallocates
    /// the holder through the memory manager only when bit 0 of `flags`
    /// is set, and returns the holder pointer either way.
    pub fn destroy_deleting(&mut self, flags: u32) -> bool {
        self.remove_all();
        flags & 1 != 0
    }
}

/// The fixed-string table: a large array of interned strings where the
/// empty string plays the role of the shared empty handle.
pub struct FixedStringTable {
    array: LargeArray<String>,
}

impl FixedStringTable {
    pub fn new() -> Self {
        FixedStringTable {
            array: LargeArray::new(128),
        }
    }

    pub fn set_size(&mut self, new_max_size: usize) {
        self.array.set_size(new_max_size);
    }

    /// Stores a string at `index` with the large-array set semantics;
    /// empty strings do not count toward the effective size.
    pub fn set_at(&mut self, index: usize, value: &str) {
        let element = if value.is_empty() {
            None
        } else {
            Some(value.to_string())
        };
        self.array.set_at(index, element);
    }

    pub fn get(&self, index: usize) -> &str {
        self.array.get(index).map(|s| s.as_str()).unwrap_or("")
    }

    pub fn size(&self) -> usize {
        self.array.size
    }

    pub fn effective_size(&self) -> usize {
        self.array.effective_size
    }

    /// Adds a string to the table: the empty string is rejected with
    /// `u32::MAX`; otherwise the first empty slot is reused, or the string
    /// is appended (growing the allocation by the grow step when full).
    /// Returns the slot index.
    pub fn add(&mut self, value: &str) -> u32 {
        if value.is_empty() {
            return u32::MAX;
        }
        for i in 0..self.array.size {
            if self.array.get(i).is_none() {
                self.array.set_at(i, Some(value.to_string()));
                return i as u32;
            }
        }
        let index = self.array.size;
        if index >= self.array.max_size {
            self.array.set_size(index + self.array.grow_by);
        }
        self.array.set_at(index, Some(value.to_string()));
        index as u32
    }

    /// Finds the index of `value` in the table, or -1: the empty string
    /// yields -1 before the scan starts, exactly as the shared empty
    /// handle never matches a stored slot.
    pub fn find(&self, value: &str) -> i32 {
        if value.is_empty() {
            return -1;
        }
        for i in 0..self.array.size {
            if self.get(i) == value {
                return i as i32;
            }
        }
        -1
    }

    /// Adds a name to the table only when it is not already present:
    /// the string is looked up first and stored through `add` only when
    /// the lookup misses. Returns true in all cases.
    pub fn add_name(&mut self, value: &str) -> bool {
        if self.find(value) == -1 {
            self.add(value);
        }
        true
    }

    pub fn remove_all(&mut self) {
        self.array.remove_all();
    }
}

impl Default for FixedStringTable {
    fn default() -> Self {
        Self::new()
    }
}

/// Finds the index of `value` in an integer table, or -1. A value equal
/// to the table's empty sentinel also yields -1 before the scan starts.
pub fn find_index_in_table(values: &[i32], value: i32, empty_sentinel: i32) -> i32 {
    if value == empty_sentinel {
        return -1;
    }
    for (i, entry) in values.iter().enumerate() {
        if *entry == value {
            return i as i32;
        }
    }
    -1
}

/// Finds the index of `value` in a stream's group table (the count is the
/// table's 16-bit size field); returns 0 when the value is not present.
pub fn find_index_in_group_table(values: &[i32], value: i32) -> u32 {
    let count = values.len().min(u16::MAX as usize);
    for i in 0..count {
        if values[i] == value {
            return i as u32;
        }
    }
    0
}

/// A set of link IDs with separate element-count and allocated-capacity
/// counters, grown by reallocation.
pub struct LinkIdSet {
    pub base: Vec<u32>,
    pub element_count: usize,
    pub allocated_capacity: usize,
}

impl LinkIdSet {
    pub fn new() -> Self {
        LinkIdSet {
            base: Vec::new(),
            element_count: 0,
            allocated_capacity: 0,
        }
    }

    pub fn realloc(&mut self, allocation_count: usize) {
        self.base.resize(allocation_count, 0);
    }

    pub fn get_at(&self, index: usize) -> u32 {
        self.base.get(index).copied().unwrap_or(0)
    }
}

impl Default for LinkIdSet {
    fn default() -> Self {
        Self::new()
    }
}

/// An object group: a sized allocation block owned by the stream's group
/// table (slot 0 of the table is always empty; real groups start at 1).
#[derive(Clone, Debug)]
pub struct ObjectGroup {
    pub size: u32,
}

impl ObjectGroup {
    pub fn new(size: u32) -> Self {
        ObjectGroup { size }
    }
}

/// One object that can be streamed: it reads its binary body, links, and
/// finishes linking against the stream that loaded it, registers its
/// sub-objects for saving, and writes its binary body.
pub trait StreamObject {
    /// The class name written in the RTTI header.
    fn rtti_name(&self) -> &str;
    /// Whether this instance was produced by cloning (sets the high bit of
    /// its RTTI index in the saved header).
    fn is_cloned(&self) -> bool {
        false
    }
    /// An integer payload used by holder objects that mirror another
    /// object's value.
    fn int_value(&self) -> i32 {
        0
    }
    fn load_binary(&mut self, stream: &mut NifStream);
    fn link_object(&mut self, _stream: &mut NifStream) {}
    fn post_link_object(&mut self, _stream: &mut NifStream) {}
    fn register_streamables(&mut self, _stream: &mut NifStream) {}
    fn save_binary(&mut self, _stream: &mut NifStream) {}
    /// Releases any buffer the object holds (used when a loaded object is
    /// adopted into a holder's slot).
    fn free_buffer(&mut self) {}
    /// The chain of linked flag holders used by the post-load flag pass;
    /// each entry is compared against the stream's sentinel link.
    fn flag_chain(&self) -> Vec<usize> {
        Vec::new()
    }
    /// This object's own flag word (the post-load pass recurses into the
    /// object only when this word is zero).
    fn flag_word(&self) -> u32 {
        0
    }
    /// Applies the recursive flag update: clears bit 0x10, sets mask 0xE,
    /// then recurses into every non-null child.
    fn set_flags_recursively(&mut self);
}

/// A shared, reference-counted stream object.
pub type SharedObject = Rc<RefCell<dyn StreamObject>>;

/// Factory that creates one empty stream object of a registered class.
pub type ObjectFactory = fn() -> SharedObject;

/// A post-process callback run over each top-level object after a load.
pub type PostProcessFn = fn(&mut NifStream, &SharedObject);

/// A single-object processing hook invoked with a null argument by the
/// free-standing object-processing entry point.
pub type ObjectHookFn = fn(&SharedObject);

/// Resolves a texture by name for the stream's texture getter.
pub type TextureResolverFn = fn(&str) -> Option<String>;

/// The global stream registries: the class-name → factory map, the
/// post-process callback list, the single-object hook, the texture
/// resolver, the "last loaded path is available" flag, and the two global
/// string slots cleared at shutdown.
pub struct StreamRegistry {
    pub loaders: HashMap<String, ObjectFactory>,
    pub named_indices: HashMap<String, u32>,
    pub post_process_functions: Vec<PostProcessFn>,
    pub object_hook: Option<ObjectHookFn>,
    pub texture_resolver: Option<TextureResolverFn>,
    pub last_path_available: bool,
    pub global_strings: [Option<String>; 2],
}

impl StreamRegistry {
    fn new() -> Self {
        StreamRegistry {
            loaders: HashMap::new(),
            named_indices: HashMap::new(),
            post_process_functions: Vec::new(),
            object_hook: None,
            texture_resolver: None,
            last_path_available: false,
            global_strings: [None, None],
        }
    }
}

/// Accesses the global stream registry, creating it on first use.
pub fn registry() -> &'static Mutex<StreamRegistry> {
    static REGISTRY: OnceLock<Mutex<StreamRegistry>> = OnceLock::new();
    REGISTRY.get_or_init(|| Mutex::new(StreamRegistry::new()))
}

/// Initializes the global registries: creates the loader map and the
/// post-process list and marks the last-loaded path as available.
pub fn initialize_stream_globals() {
    let mut reg = registry().lock().unwrap();
    reg.loaders = HashMap::new();
    reg.post_process_functions = Vec::new();
    reg.last_path_available = true;
}

/// Registers a class factory under a name; always returns 0.
pub fn register_object_loader(name: &str, factory: ObjectFactory) -> i32 {
    registry().lock().unwrap().loaders.insert(name.to_string(), factory);
    0
}

/// Looks up a named index in the registry's string-to-index map: a null
/// name yields u32::MAX immediately; a missing name also yields u32::MAX
/// (the map lookup leaves the initial value untouched).
pub fn lookup_named_index(name: Option<&str>) -> u32 {
    let name = match name {
        Some(name) => name,
        None => return u32::MAX,
    };
    let reg = registry().lock().unwrap();
    reg.named_indices.get(name).copied().unwrap_or(u32::MAX)
}

/// Removes a class factory by name.
pub fn remove_object_loader(name: &str) {
    registry().lock().unwrap().loaders.remove(name);
}

/// Looks a class name up in the loader map and calls its factory,
/// returning the created object, or None when no factory is registered.
pub fn invoke_named_factory(name: &str) -> Option<SharedObject> {
    let factory = registry().lock().unwrap().loaders.get(name).copied();
    factory.map(|f| f())
}

/// Adds a post-process callback to the global list.
pub fn register_post_process(function: PostProcessFn) {
    registry().lock().unwrap().post_process_functions.push(function);
}

/// Removes the first matching post-process callback from the global list.
pub fn remove_post_process(function: PostProcessFn) {
    let mut reg = registry().lock().unwrap();
    for i in 0..reg.post_process_functions.len() {
        if reg.post_process_functions[i] as usize == function as usize {
            reg.post_process_functions.remove(i);
            break;
        }
    }
}

/// Runs the registered single-object hook over one object (the hook
/// receives a null auxiliary argument in the original).
pub fn process_object_with_hook(object: &SharedObject) {
    let hook = registry().lock().unwrap().object_hook;
    if let Some(hook) = hook {
        hook(object);
    }
}

/// Clears the two global string slots: each occupied slot is replaced by
/// the empty string and its previous contents are released.
pub fn clear_global_strings() {
    let mut reg = registry().lock().unwrap();
    for slot in reg.global_strings.iter_mut() {
        if slot.is_some() {
            *slot = Some(String::new());
        }
    }
}

/// The stream itself: header fields, object groups, the loaded-object
/// table, the object size table, the top-level object list, the fixed
/// string table, the underlying (read) and backing (write) binary streams,
/// the link ID tables, the object-to-index map, the flag words, the
/// background-load state, and the error code / message pair.
pub struct NifStream {
    // Bethesda stream header fields.
    pub bs_version: u32,
    pub creator: String,
    pub export_info1: String,
    pub export_info2: String,
    pub object_groups: LargeArray<ObjectGroup>,
    pub nif_version: u32,
    pub user_version: u32,
    pub input_file_path: String,
    pub first_stream_flag: bool,
    pub second_stream_flag: bool,
    /// Objects created by the load pipeline, in file order.
    pub loaded_objects: LargeArray<SharedObject>,
    /// Per-object binary sizes (the object serialization stream).
    pub object_sizes: LargeArray<u32>,
    pub top_level_objects: LargeArray<SharedObject>,
    pub fixed_strings: FixedStringTable,
    underlying: Option<BinaryStream>,
    backing: Option<BinaryStream>,
    /// Link IDs consumed by the loaded-object getter, in order.
    pub link_ids: LinkIdSet,
    /// Cursor into the link ID table for the loaded-object getter.
    pub object_index: usize,
    /// Per-object link ID blocks recorded while saving.
    pub link_id_blocks: LinkIdSet,
    /// Post-incremented cursor into the link ID block table.
    pub object_index_count: usize,
    pub object_to_index: HashMap<usize, u32>,
    pub av_object_flags: u16,
    pub time_controller_flags: u16,
    pub property_flags: u16,
    pub thread_status: ThreadStatus,
    pub thread_active: bool,
    /// Index of the object currently being loaded (load pipeline cursor).
    pub load_object_cursor: usize,
    /// Index of the object currently being linked.
    pub link_object_cursor: usize,
    /// Index of the object currently being post-linked.
    pub post_link_cursor: usize,
    pub thread_priority: u32,
    pub load_path: String,
    /// Native thread id recorded by the file-open failure branch.
    pub native_thread_id: u32,
    /// Second path buffer: the file-open failure branch stores its
    /// message text here.
    pub second_path_buffer: String,
    pub error_code: u32,
    pub error_message: String,
    pub stream_path: String,
    little_endian: bool,
    /// Number of objects the save pipeline will write.
    pub save_object_count: usize,
    /// Objects staged for saving, in write order.
    pub save_objects: Vec<SharedObject>,
    /// Link IDs staged for the back-patch step of the save pipeline.
    pub save_link_ids: Vec<u32>,
    /// The most recently read link table.
    pub current_links: Vec<u32>,
    /// The sentinel link identity used by the post-load flag pass.
    pub sentinel_link: usize,
    /// Hook invoked when the load pipeline pauses (the pause semaphore
    /// wait in the original).
    pub pause_hook: Option<Box<dyn FnMut()>>,
}

impl Default for NifStream {
    fn default() -> Self {
        Self::new()
    }
}

impl NifStream {
    /// Creates a stream with the original default state: no underlying or
    /// backing stream, the maximum NIF and user versions, both stream
    /// flags set, the object-to-index map pre-sized for 37 entries, the
    /// background thread priority at below-normal (2), the per-array grow
    /// steps (groups 1, loaded objects 1024, object sizes 1, top-level
    /// objects 1, fixed strings 128), all cursors and the error code at
    /// zero, and the last-loaded-path flag raised in the registry.
    pub fn new() -> Self {
        {
            let mut reg = registry().lock().unwrap();
            reg.last_path_available = true;
        }
        let mut object_to_index = HashMap::new();
        object_to_index.reserve(37);
        NifStream {
            bs_version: 0,
            creator: String::new(),
            export_info1: String::new(),
            export_info2: String::new(),
            object_groups: LargeArray::new(1),
            nif_version: MAX_NIF_VERSION,
            user_version: MAX_USER_VERSION,
            input_file_path: String::new(),
            first_stream_flag: true,
            second_stream_flag: true,
            loaded_objects: LargeArray::new(1024),
            object_sizes: LargeArray::new(1),
            top_level_objects: LargeArray::new(1),
            fixed_strings: FixedStringTable::new(),
            underlying: None,
            backing: None,
            link_ids: LinkIdSet::new(),
            object_index: 0,
            link_id_blocks: LinkIdSet::new(),
            object_index_count: 0,
            object_to_index,
            av_object_flags: 0,
            time_controller_flags: 0,
            property_flags: 0,
            thread_status: ThreadStatus::Idle,
            thread_active: false,
            load_object_cursor: 0,
            link_object_cursor: 0,
            post_link_cursor: 0,
            thread_priority: 2,
            load_path: String::new(),
            native_thread_id: 0,
            second_path_buffer: String::new(),
            error_code: 0,
            error_message: String::new(),
            stream_path: String::new(),
            little_endian: true,
            save_object_count: 0,
            save_objects: Vec::new(),
            save_link_ids: Vec::new(),
            current_links: Vec::new(),
            sentinel_link: usize::MAX,
            pause_hook: None,
        }
    }

    fn set_error(&mut self, code: u32, message: &str) {
        self.error_code = code;
        self.error_message = message.chars().take(MAX_PATH_BYTES).collect();
    }

    /// The underlying (input) binary stream, when a load is in progress.
    pub fn input(&mut self) -> &mut BinaryStream {
        self.underlying.as_mut().expect("no underlying stream")
    }

    /// The backing (output) binary stream, when a save is in progress.
    pub fn output(&mut self) -> &mut BinaryStream {
        self.backing.as_mut().expect("no backing stream")
    }

    pub fn has_input(&self) -> bool {
        self.underlying.is_some()
    }

    // -- Entry points ----------------------------------------------------

    /// Loads from a caller memory buffer: builds a memory stream over the
    /// buffer and dispatches through the binary-stream load entry point.
    pub fn load_from_memory(&mut self, buffer: &[u8]) -> bool {
        let mut memory = MemoryStream::from_buffer(buffer);
        let binary = std::mem::replace(memory.as_binary_stream(), BinaryStream::new_empty());
        self.load_from_binary_stream(binary)
    }

    /// Loads from a binary stream: rejects an unusable stream (clearing
    /// the underlying stream slot), otherwise runs the load pipeline with
    /// the stream installed and clears the slot afterwards.
    pub fn load_from_binary_stream(&mut self, stream: BinaryStream) -> bool {
        if !stream.is_good() {
            self.underlying = None;
            return false;
        }
        self.underlying = Some(stream);
        let result = self.load_pipeline();
        self.underlying = None;
        result
    }

    /// Loads from a named file: copies and standardizes the path into the
    /// input path (and, when non-empty, into the load path), opens the
    /// file with an 0x8000-byte read buffer, and loads from it. When the
    /// file cannot be opened, the native thread id is set to 1 and the
    /// message "Cannot open file." is stored in the second path buffer;
    /// the error code / message pair is not touched.
    pub fn open_file(&mut self, file_path: &str) -> bool {
        self.input_file_path = copy_file_path(file_path);
        standardize_file_path(&mut self.input_file_path);
        if !self.input_file_path.is_empty() {
            self.load_path = copy_file_path(&self.input_file_path.clone());
            standardize_file_path(&mut self.load_path);
        } else {
            self.load_path.clear();
        }
        match std::fs::read(&self.input_file_path) {
            Ok(bytes) => {
                let stream = BinaryStream::from_buffer(bytes);
                self.load_from_binary_stream(stream)
            }
            Err(_) => {
                self.native_thread_id = 1;
                self.second_path_buffer = copy_file_path("Cannot open file.");
                false
            }
        }
    }

    /// The alternate file-load entry point: same path handling as
    /// `open_file`, but a file that cannot be opened simply fails without
    /// recording an error.
    pub fn load_from_file(&mut self, name: &str) -> bool {
        self.input_file_path = copy_file_path(name);
        standardize_file_path(&mut self.input_file_path);
        if !self.input_file_path.is_empty() {
            self.load_path = copy_file_path(&self.input_file_path.clone());
            standardize_file_path(&mut self.load_path);
        } else {
            self.load_path.clear();
        }
        match std::fs::read(&self.input_file_path) {
            Ok(bytes) => self.load_from_binary_stream(BinaryStream::from_buffer(bytes)),
            Err(_) => false,
        }
    }

    /// Saves into a caller memory buffer: installs an empty memory stream
    /// as the backing stream, runs the save pipeline, captures the written
    /// stream, and clears the backing slot before handing back the buffer
    /// and its logical size.
    pub fn save_to_memory(&mut self) -> (bool, Vec<u8>, usize) {
        let mut memory = MemoryStream::new_empty();
        let binary = std::mem::replace(memory.as_binary_stream(), BinaryStream::new_empty());
        self.backing = Some(binary);
        let result = self.save_pipeline();
        let written = self.backing.take();
        match written {
            Some(stream) => {
                let size = stream.logical_size();
                (result, stream.into_buffer(), size)
            }
            None => (result, Vec::new(), 0),
        }
    }

    /// Saves to a binary stream: installs it as the backing stream, runs
    /// the save pipeline, and clears the backing slot afterwards.
    pub fn save_to_binary_stream(&mut self, stream: BinaryStream) -> bool {
        self.backing = Some(stream);
        let result = self.save_pipeline();
        self.backing = None;
        result
    }

    // -- Path / misc accessors ------------------------------------------

    /// Sets the stream path used to resolve relative references: a
    /// non-empty path is copied into the path buffer and standardized; an
    /// empty or absent path clears the buffer.
    pub fn set_stream_path(&mut self, path: Option<&str>) {
        match path {
            Some(path) if !path.is_empty() => {
                self.stream_path = copy_file_path(path);
                standardize_file_path(&mut self.stream_path);
            }
            _ => {
                self.stream_path.clear();
            }
        }
    }

    /// Copies the last loaded file path out, once: succeeds only while
    /// the registry's last-path flag is raised, and lowers it.
    pub fn get_last_loaded_file_path(&mut self) -> Option<String> {
        let mut reg = registry().lock().unwrap();
        if reg.last_path_available {
            let path = copy_file_path(&self.stream_path);
            reg.last_path_available = false;
            Some(path)
        } else {
            None
        }
    }

    /// Resolves a texture by name through the registered texture resolver.
    pub fn get_texture(&self, texture_name: &str) -> Option<String> {
        let resolver = registry().lock().unwrap().texture_resolver;
        resolver.and_then(|resolve| resolve(texture_name))
    }

    /// Returns the object group stored at `group_id` in the group table:
    /// the group array is indexed directly, with no bounds or presence
    /// guard, so an out-of-range id panics.
    pub fn get_object_group(&self, group_id: usize) -> &ObjectGroup {
        self.object_groups.base[group_id]
            .as_ref()
            .expect("object group slot is empty")
    }

    // -- Loaded-object access -------------------------------------------

    /// Returns the next loaded object in link order: consumes one link ID
    /// from the link ID table; the null link ID yields no object.
    pub fn get_loaded_object(&mut self) -> Option<SharedObject> {
        let link_index = self.object_index;
        self.object_index = link_index + 1;
        let link_id = self.link_ids.get_at(link_index);
        if link_id == NULL_LINK_ID {
            return None;
        }
        self.loaded_objects.get(link_id as usize).cloned()
    }

    /// Reads one link ID from the input stream and returns the loaded
    /// object it names; the null link ID yields no object.
    pub fn read_object_link(&mut self) -> Option<SharedObject> {
        let link_id = self.input().read_u32();
        if link_id == NULL_LINK_ID {
            return None;
        }
        self.loaded_objects.get(link_id as usize).cloned()
    }

    /// Returns the next entry of the link ID block table, post-incrementing
    /// the block cursor.
    pub fn next_link_id_block(&mut self) -> u32 {
        let index = self.object_index_count;
        self.object_index_count += 1;
        self.link_id_blocks.get_at(index)
    }

    /// Records how many link IDs one saved object block holds: when the
    /// block table is full it is reallocated to twice its element count
    /// (or 1 when empty), then the count is stored at the allocated
    /// capacity index and the capacity counter advances.
    pub fn set_link_id_count(&mut self, number_of_link_ids: u32) {
        if self.link_id_blocks.allocated_capacity == self.link_id_blocks.element_count {
            let mut allocation_count = self.link_id_blocks.element_count;
            if allocation_count > 0 {
                allocation_count *= 2;
            } else {
                allocation_count = 1;
            }
            self.link_id_blocks.realloc(allocation_count);
        }
        let index = self.link_id_blocks.allocated_capacity;
        if index >= self.link_id_blocks.base.len() {
            self.link_id_blocks.base.resize(index + 1, 0);
        }
        self.link_id_blocks.base[index] = number_of_link_ids;
        self.link_id_blocks.allocated_capacity += 1;
    }

    /// Changes the loaded object at the current load cursor position.
    pub fn change_object(&mut self, object: Option<SharedObject>) {
        let index = self.load_object_cursor;
        self.loaded_objects.set_at(index, object);
    }

    /// Inserts an object at the end of the top-level object list, growing
    /// the list by its grow step when full.
    pub fn insert_object(&mut self, object: SharedObject) {
        let index = self.top_level_objects.size;
        if index >= self.top_level_objects.max_size {
            let grow = self.top_level_objects.grow_by;
            self.top_level_objects.set_size(index + grow);
        }
        self.top_level_objects.set_at(index, Some(object));
    }

    /// Adds an object to the save object table, keyed by identity: an
    /// object already present is rejected; a new object is recorded in the
    /// object-to-index map at the current count and appended.
    pub fn add_object(&mut self, object: &SharedObject) -> bool {
        let key = Rc::as_ptr(object) as *const () as usize;
        if self.object_to_index.contains_key(&key) {
            return false;
        }
        let count = self.save_objects.len() as u32;
        self.object_to_index.insert(key, count);
        self.save_objects.push(object.clone());
        true
    }

    /// Registers every top-level object with the stream: each slot in
    /// the top-level list is asked to register its streamables in order,
    /// with no presence guard on the slot.
    pub fn register_objects(&mut self) {
        let count = self.top_level_objects.size;
        for index in 0..count {
            let object = self.top_level_objects.base[index]
                .clone()
                .expect("top-level object slot is empty");
            object.borrow_mut().register_streamables(self);
        }
    }

    /// Clears the top-level object list and the fixed string table and
    /// zeroes every entry of the object size table, resetting its size
    /// counters.
    pub fn clear_top_level_objects(&mut self) {
        self.top_level_objects.remove_all();
        self.fixed_strings.remove_all();
        for index in 0..self.object_sizes.size {
            self.object_sizes.set_at(index, Some(0));
        }
        self.object_sizes.size = 0;
        self.object_sizes.effective_size = 0;
    }

    /// Clears the loaded-object table and resets the link ID cursor, the
    /// link ID block cursor, the object index, and the object index count.
    pub fn clear_loaded_objects(&mut self) {
        self.loaded_objects.remove_all();
        self.link_ids.element_count = 0;
        self.link_id_blocks.element_count = 0;
        self.object_index = 0;
        self.object_index_count = 0;
    }

    /// The stream destructor's teardown sequence, in the original's
    /// order: the underlying (input) stream is deleted when present, then
    /// the backing (output) stream is deleted when present, the
    /// top-level objects are cleared, the background-load task is deleted
    /// when present (this port keeps no such pointer, so there is nothing
    /// to delete at that step), the object-to-index map is emptied
    /// through both of its removal stages and its storage released, the
    /// two link ID sets' storage is released (the second set first, then
    /// the first), the fixed string table is released, the top-level
    /// object array is released, the object size table's storage is
    /// released, the loaded-object array is released, and finally the
    /// object group table's storage is released. Steps whose storage was
    /// already released by an earlier step in this sequence (the
    /// top-level list, the fixed strings, and the object size counters
    /// are all cleared by `clear_top_level_objects`) simply find nothing
    /// left to release when their turn comes.
    pub fn destroy(&mut self) {
        self.underlying = None;
        self.backing = None;
        self.clear_top_level_objects();
        self.object_to_index.clear();
        self.link_id_blocks.base.clear();
        self.link_id_blocks.element_count = 0;
        self.link_id_blocks.allocated_capacity = 0;
        self.link_ids.base.clear();
        self.link_ids.element_count = 0;
        self.link_ids.allocated_capacity = 0;
        self.fixed_strings.remove_all();
        self.top_level_objects.remove_all();
        self.object_sizes.remove_all();
        self.loaded_objects.remove_all();
        self.object_groups.remove_all();
    }

    /// The deleting-destructor form of the stream destructor: runs the
    /// full teardown sequence and reports whether the caller deallocates
    /// the stream itself -- the original deallocates the stream through
    /// the memory manager only when bit 0 of `flags` is set, and returns
    /// the stream pointer either way.
    pub fn destroy_deleting(&mut self, flags: u32) -> bool {
        self.destroy();
        flags & 1 != 0
    }

    // -- Save-side pieces -------------------------------------------------

    /// Writes the count of top-level objects followed by one link ID per
    /// top-level object to the backing stream.
    pub fn save_top_level_objects(&mut self) {
        let count = self.top_level_objects.size as u32;
        self.output().write_u32(count);
        for index in 0..count {
            let object = self.top_level_objects.get(index as usize).cloned();
            self.write_object_link(object.as_ref());
        }
    }

    /// Writes one object link: the null link ID for an empty reference,
    /// otherwise the object's index in the object-to-index map.
    pub fn write_object_link(&mut self, object: Option<&SharedObject>) {
        match object {
            None => {
                let id = NULL_LINK_ID;
                self.output().write_u32(id);
            }
            Some(object) => {
                let key = Rc::as_ptr(object) as *const () as usize;
                let id = self.object_to_index.get(&key).copied().unwrap_or(NULL_LINK_ID);
                self.output().write_u32(id);
            }
        }
    }

    /// Writes a length-prefixed string: the 32-bit length, then the bytes
    /// (nothing more when the length is zero).
    pub fn save_string(&mut self, text: Option<&str>) {
        let (len, bytes) = match text {
            Some(text) => (text.len() as u32, text.as_bytes()),
            None => (0, &[][..]),
        };
        self.output().write_u32(len);
        if len > 0 {
            self.output().write_bytes(bytes);
        }
    }

    /// Writes the fixed string table: its size, the maximum string length
    /// over all non-empty entries, then each entry's length and bytes
    /// (empty entries write only a zero length).
    pub fn save_fixed_strings(&mut self) {
        let count = self.fixed_strings.size() as u32;
        self.output().write_u32(count);
        let mut max_length = 0usize;
        for i in 0..self.fixed_strings.size() {
            let len = self.fixed_strings.get(i).len();
            if len > max_length {
                max_length = len;
            }
        }
        self.output().write_u32(max_length as u32);
        for i in 0..self.fixed_strings.size() {
            let text = self.fixed_strings.get(i).to_string();
            let len = text.len() as u32;
            self.output().write_u32(len);
            if len > 0 {
                self.output().write_bytes(text.as_bytes());
            }
        }
    }

    /// Writes the object group table to the backing stream: the group
    /// count minus one (the table's first slot is the empty placeholder),
    /// then the size word of each remaining group in order.
    pub fn write_data(&mut self) {
        let count = self.object_groups.size;
        self.output().write_u32((count as u32).wrapping_sub(1));
        for index in 1..count {
            let size = self
                .object_groups
                .get(index)
                .map(|group| group.size)
                .unwrap_or(0);
            self.output().write_u32(size);
        }
    }

    /// Back-patches the link IDs: seeks the backing stream back to
    /// `start_position` and rewrites each staged link ID in order.
    pub fn save_link_ids(&mut self, start_position: u32) -> bool {
        let delta = self.output().position() - start_position;
        self.output().seek_relative(-(delta as i32));
        let ids = std::mem::take(&mut self.save_link_ids);
        for id in &ids {
            self.output().write_u32(*id);
        }
        self.save_link_ids = ids;
        true
    }

    /// Writes the NIF header to the backing stream: no endian swap for the
    /// header itself, the header line, the maximum NIF version, the
    /// little-endian byte, the maximum user version, the object count, and
    /// — when the maximum user version is non-zero — the Bethesda version
    /// and the three length-prefixed export strings (each length includes
    /// the terminator). Endian swap is restored afterwards.
    pub fn write_header(&mut self) {
        let little = if self.little_endian { 1u8 } else { 0u8 };
        let bs_version = self.bs_version;
        let restore_swap = !self.little_endian;
        self.output().set_endian_swap(false);
        self.output().write_line(HEADER_LINE);
        self.output().write_u32(MAX_NIF_VERSION);
        self.output().write_u8(little);
        self.output().write_u32(MAX_USER_VERSION);
        let objects = self.save_object_count as u32;
        self.output().write_u32(objects);
        if MAX_USER_VERSION != 0 {
            self.output().write_u32(bs_version);
            let texts = [
                self.creator.clone(),
                self.export_info1.clone(),
                self.export_info2.clone(),
            ];
            for text in &texts {
                let len = (text.len() + 1) as u8;
                self.output().write_u8(len);
                let mut bytes = text.as_bytes().to_vec();
                bytes.push(0);
                self.output().write_bytes(&bytes);
            }
        }
        self.output().set_endian_swap(restore_swap);
    }

    /// Writes the RTTI header: builds the name → index map in first-seen
    /// order over the save objects, writes the name count, writes each
    /// name as a length-prefixed string in index order, then writes each
    /// object's RTTI index (with the high bit set for cloned objects).
    pub fn write_rtti_header(&mut self) {
        let mut name_to_id: HashMap<String, u16> = HashMap::new();
        let mut names: Vec<String> = Vec::new();
        for object in &self.save_objects {
            let name = object.borrow().rtti_name().to_string();
            if !name_to_id.contains_key(&name) {
                let id = names.len() as u16;
                name_to_id.insert(name.clone(), id);
                names.push(name);
            }
        }
        let num_rtti = names.len() as u16;
        self.output().write_u16(num_rtti);
        for name in &names {
            self.save_string(Some(name));
        }
        let entries: Vec<(u16, bool)> = self
            .save_objects
            .iter()
            .map(|object| {
                let borrowed = object.borrow();
                let id = name_to_id[borrowed.rtti_name()];
                (id, borrowed.is_cloned())
            })
            .collect();
        for (id, cloned) in entries {
            let value = if cloned { id | 0x8000 } else { id };
            self.output().write_u16(value);
        }
    }

    /// The full save pipeline: registers the save objects, sizes the
    /// object size table, writes the header and the RTTI header, records
    /// the starting offset, writes the fixed strings, updates the texture
    /// swap list (a no-op in this renderer), writes the object group
    /// table, writes each object's binary body while recording its size,
    /// writes the top-level objects, back-patches the link IDs, and
    /// clears the save object array and the object-to-index map.
    pub fn save_pipeline(&mut self) -> bool {
        self.register_save_objects();
        let count = self.save_object_count;
        self.object_sizes.set_size(count);
        self.write_header();
        self.write_rtti_header();
        let starting_offset = self.output().position();
        self.save_fixed_strings();
        self.update_texture_swap_list();
        self.write_data();
        for i in 0..count {
            let start = self.output().position();
            if let Some(object) = self.save_objects.get(i).cloned() {
                object.borrow_mut().save_binary(self);
            }
            let size = self.output().position() - start;
            self.object_sizes.set_at(i, Some(size));
        }
        self.save_top_level_objects();
        self.save_link_ids(starting_offset);
        self.save_objects.clear();
        self.object_to_index.clear();
        true
    }

    fn register_save_objects(&mut self) {
        self.save_object_count = self.save_objects.len();
    }

    fn update_texture_swap_list(&mut self) {
        // The original updates the image-space shader texture swap list at
        // this point; this port's renderer keeps no such list.
    }
}

impl Drop for NifStream {
    /// Dropping a stream runs the same teardown sequence as the
    /// original's destructor (`destroy`), in the same order.
    fn drop(&mut self) {
        self.destroy();
    }
}

/// Appends to a growable u32 array with the original reserve rule: when
/// full, reserve twice the capacity (or 1 when empty), then store at the
/// count index and advance the count.
fn push_u32_growing(array: &mut Vec<u32>, capacity: &mut usize, value: u32) {
    if array.len() == *capacity {
        *capacity = if *capacity > 0 { *capacity * 2 } else { 1 };
    }
    array.push(value);
}

impl NifStream {
    /// Reads the NIF header from the underlying stream. The first line
    /// (read into a 128-byte buffer) must contain "File Format"; the
    /// version must lie between the minimum and maximum NIF versions; the
    /// endian byte is read only for versions >= 0x14000003 and a non-little
    /// endian on a little-endian host is an error; the user version is
    /// read for versions >= 0x0A000108 (forced to 1 for exactly
    /// 0x0A000165) and range-checked; then the object count sizes the
    /// loaded-object table; finally, for versions in the Bethesda range
    /// (above 0x0A000100 and (at most 0x0A000108 or with a user version)),
    /// the Bethesda version and the three length-prefixed export strings
    /// are read, the version 0x0A000102 is rewritten to 0x0A000101, and a
    /// Bethesda version below 0x15 is an error. Failures set the error
    /// code (2/3/4/6) and message and return false.
    pub fn read_nif_header(&mut self) -> bool {
        let line = self.input().read_line(0x80);
        if !line.contains("File Format") {
            self.set_error(error_code::NOT_A_NIF_FILE, "Not a NIF file");
            return false;
        }
        self.input().set_endian_swap(false);
        self.nif_version = self.input().read_u32();
        if self.nif_version < MIN_NIF_VERSION {
            self.set_error(error_code::VERSION_TOO_OLD, "NIF version is too old.");
            return false;
        }
        if self.nif_version > MAX_NIF_VERSION {
            self.set_error(error_code::UNKNOWN_VERSION, "Unknown NIF version.");
            return false;
        }
        let mut endian: u8 = 1;
        if self.nif_version >= 0x1400_0003 {
            endian = self.input().read_u8();
        }
        self.little_endian = endian == 1;
        if endian != 1 && cfg!(target_endian = "little") {
            self.set_error(error_code::ENDIAN_MISMATCH, "Endian mismatch.");
            return false;
        }
        if self.nif_version >= 0x0A00_0108 {
            self.user_version = self.input().read_u32();
            if self.nif_version == 0x0A00_0165 {
                self.user_version = 1;
            }
        }
        if self.user_version < MIN_USER_VERSION {
            self.set_error(error_code::VERSION_TOO_OLD, "NIF user defined version is too old.");
            return false;
        }
        if self.user_version > MAX_USER_VERSION {
            self.set_error(error_code::UNKNOWN_VERSION, "Unknown NIF user defined version.");
            return false;
        }
        let object_count = self.input().read_u32();
        self.loaded_objects.set_size(object_count as usize);
        self.loaded_objects.size = object_count as usize;
        self.bs_version = 0;
        if self.nif_version > 0x0A00_0100
            && (self.nif_version <= 0x0A00_0108 || self.user_version != 0)
        {
            if self.nif_version > 0x0A00_0101 {
                self.bs_version = self.input().read_u32();
                if self.nif_version == 0x0A00_0102 {
                    self.nif_version = 0x0A00_0101;
                }
            }
            self.creator = self.read_export_string();
            self.export_info1 = self.read_export_string();
            self.export_info2 = self.read_export_string();
            if self.bs_version < MIN_BS_VERSION {
                self.set_error(error_code::VERSION_TOO_OLD, "NIF BSversion is too old");
                return false;
            }
        }
        let swap = endian != 1;
        self.input().set_endian_swap(swap);
        true
    }

    fn read_export_string(&mut self) -> String {
        let len = self.input().read_u8() as usize;
        let mut buf = vec![0u8; len];
        self.input().read_bytes(&mut buf);
        if buf.last() == Some(&0) {
            buf.pop();
        }
        String::from_utf8_lossy(&buf).to_string()
    }

    /// Reads a length-prefixed string from the input: a signed 32-bit
    /// length; a positive length reads that many bytes and terminates the
    /// string, otherwise the result is empty.
    pub fn read_length_prefixed_string(&mut self) -> Option<String> {
        let len = self.input().read_i32();
        if len > 0 {
            let mut buf = vec![0u8; len as usize];
            self.input().read_bytes(&mut buf);
            Some(String::from_utf8_lossy(&buf).to_string())
        } else {
            None
        }
    }

    /// Reads a length-prefixed string into an interned string slot: short
    /// strings (below 0x400 bytes) go through a stack buffer, longer ones
    /// through a heap buffer; a zero length stores the empty string. The
    /// previous slot contents are released when replaced.
    pub fn read_interned_string(&mut self) -> String {
        let len = self.input().read_u32();
        if (len as i32) >= 0x400 {
            let mut buf = vec![0u8; len as usize];
            self.input().read_bytes(&mut buf);
            String::from_utf8_lossy(&buf).to_string()
        } else if (len as i32) > 0 {
            let mut buf = vec![0u8; len as usize];
            self.input().read_bytes(&mut buf);
            String::from_utf8_lossy(&buf).to_string()
        } else {
            String::new()
        }
    }

    /// Reads a counted block: a 32-bit count followed by that many raw
    /// bytes into `out`, NUL-terminating the block.
    pub fn read_counted_block(&mut self, out: &mut [u8]) -> u32 {
        let count = self.input().read_u32() as usize;
        let read_len = count.min(out.len());
        let read = self.input().read_bytes(&mut out[..read_len]);
        if count < out.len() {
            out[count] = 0;
        }
        read
    }

    /// Reads a fixed string by ID: the null ID yields the empty string,
    /// otherwise the string table entry at that ID.
    pub fn read_fixed_string(&mut self) -> String {
        let id = self.input().read_u32();
        if id == NULL_LINK_ID {
            String::new()
        } else {
            self.fixed_strings.get(id as usize).to_string()
        }
    }

    /// Reads the link table: sizes the table to `link_count`, then reads
    /// one 32-bit link value per entry. Always succeeds.
    pub fn read_links(&mut self, link_count: usize) -> &[u32] {
        let mut links = vec![0u32; link_count];
        for entry in links.iter_mut() {
            *entry = self.input().read_u32();
        }
        self.current_links = links;
        &self.current_links
    }

    /// Reads the RTTI table and creates the loaded objects: reads the
    /// class name count, then each length-prefixed class name, resolving
    /// each to a registered factory (the name "NiControllerManager" in a
    /// file older than 0x14010001 fails with the re-export message; an
    /// unregistered name records error 5 with "<name>: cannot find create
    /// function." and leaves the slot empty; the name "bhkConvexListShape"
    /// — any name starting with "bh" that equals it — also leaves the slot
    /// empty). Then, for each loaded-object slot, reads its RTTI index:
    /// for versions >= 0x14020005 the high bit marks a failed creation
    /// (slot emptied, load continues); an uncreatable object without the
    /// failure mark aborts the load.
    pub fn load_rtti_and_objects(&mut self) -> bool {
        let num_rtti = self.input().read_u16() as usize;
        let mut factories: Vec<Option<ObjectFactory>> = Vec::with_capacity(num_rtti);
        for _ in 0..num_rtti {
            let length = self.input().read_u32() as usize;
            let mut buf = vec![0u8; length];
            self.input().read_bytes(&mut buf);
            let name = String::from_utf8_lossy(&buf).to_string();
            if self.nif_version < 0x1401_0001 && name == "NiControllerManager" {
                self.set_error(
                    error_code::VERSION_TOO_OLD,
                    "Older files may not contain animation data. Reexport required.",
                );
                return false;
            }
            let factory = registry().lock().unwrap().loaders.get(&name).copied();
            match factory {
                Some(factory) => factories.push(Some(factory)),
                None => {
                    self.set_error(
                        error_code::NO_CREATE_FUNCTION,
                        &format!("{}: cannot find create function.", name),
                    );
                    factories.push(None);
                }
            }
            if name.starts_with("bh") && name == "bhkConvexListShape" {
                let last = factories.len() - 1;
                factories[last] = None;
            }
        }
        let count = self.loaded_objects.size;
        for slot in 0..count {
            let mut index = self.input().read_u16();
            let mut failed = false;
            if self.nif_version >= 0x1402_0005 && (index & 0x8000) != 0 {
                index &= 0x7FFF;
                failed = true;
            }
            let factory = factories.get(index as usize).copied().flatten();
            match factory {
                None => {
                    if !failed {
                        return false;
                    }
                    self.loaded_objects.set_at(slot, None);
                }
                Some(factory) => {
                    let object = factory();
                    self.loaded_objects.set_at(slot, Some(object));
                }
            }
        }
        true
    }

    /// Reads the object size table: reads the entry count, appends the
    /// count to the link ID block table, then reads that many 32-bit sizes
    /// into the object size array (each read appends with the grow rule).
    pub fn load_object_size_table(&mut self) -> bool {
        let count = self.input().read_u32();
        let mut capacity = self.link_id_blocks.base.len();
        push_u32_growing(&mut self.link_id_blocks.base, &mut capacity, count);
        let mut sizes: Vec<u32> = Vec::new();
        let mut size_capacity = 0usize;
        for _ in 0..count {
            let value = self.input().read_u32();
            push_u32_growing(&mut sizes, &mut size_capacity, value);
        }
        for (i, value) in sizes.into_iter().enumerate() {
            self.object_sizes.set_at(i, Some(value));
        }
        true
    }

    /// Skips `skip_count` 32-bit values in the input stream and returns
    /// the stream position from before the skip.
    pub fn skip_stream_records(&mut self, skip_count: usize) -> u32 {
        let position = self.input().position();
        for _ in 0..skip_count {
            let _ = self.input().read_u32();
        }
        position
    }

    /// Reads the fixed string table: reads the string count and sizes the
    /// table, reads the maximum string length and allocates one scratch
    /// buffer of that length plus one, then for each string reads its
    /// length and bytes into the scratch buffer, terminates it, and stores
    /// the interned string at that index. Always succeeds.
    pub fn load_fixed_strings(&mut self) -> bool {
        let count = self.input().read_u32();
        self.fixed_strings.set_size(count as usize);
        let max_len = self.input().read_u32() as usize;
        let mut scratch = vec![0u8; max_len + 1];
        for i in 0..count {
            let len = self.input().read_u32() as usize;
            if len <= max_len {
                self.input().read_bytes(&mut scratch[..len]);
                scratch[len] = 0;
                let text = String::from_utf8_lossy(&scratch[..len]).to_string();
                self.fixed_strings.set_at(i as usize, &text);
            } else {
                // A length beyond the declared maximum cannot occur in a
                // well-formed file; read through a correctly sized buffer.
                let mut full = vec![0u8; len];
                self.input().read_bytes(&mut full);
                let text = String::from_utf8_lossy(&full).to_string();
                self.fixed_strings.set_at(i as usize, &text);
            }
        }
        true
    }

    /// Reads the object groups: reads the group count, sizes the group
    /// table to count + 1 with slot 0 left empty, then for each remaining
    /// slot reads a 32-bit size and creates a group of that size.
    pub fn load_groups(&mut self) {
        let mut num_groups = self.input().read_u32() as usize;
        num_groups += 1;
        self.object_groups.set_size(num_groups);
        self.object_groups.set_at(0, None);
        for index in 1..num_groups {
            let size = self.input().read_u32();
            self.object_groups.set_at(index, Some(ObjectGroup::new(size)));
        }
    }

    /// Reads the top-level object list: reads the count, sizes the loaded
    /// table accordingly, then for each entry reads an object index and
    /// stores the corresponding loaded object in the top-level list.
    pub fn load_top_level_objects(&mut self) {
        let count = self.input().read_u32() as usize;
        self.top_level_objects.set_size(count);
        self.top_level_objects.size = count;
        for i in 0..count {
            let id = self.input().read_u32();
            let object = if id == NULL_LINK_ID {
                None
            } else {
                self.loaded_objects.get(id as usize).cloned()
            };
            self.top_level_objects.set_at(i, object);
        }
    }

    /// The non-RTTI object load: reads a class name block, looks the name
    /// up in the loader map (an unknown name records error 5 with
    /// "<name>: cannot find create function." and fails), creates the
    /// object, appends it to the loaded-object table, and loads its body.
    pub fn load_object(&mut self) -> bool {
        let mut name_buffer = [0u8; 256];
        let name_len = {
            let len = self.input().read_u32() as usize;
            let read = len.min(255);
            self.input().read_bytes(&mut name_buffer[..read]);
            if len > read {
                let mut rest = vec![0u8; len - read];
                self.input().read_bytes(&mut rest);
            }
            read
        };
        let name = String::from_utf8_lossy(&name_buffer[..name_len]).to_string();
        let factory = registry().lock().unwrap().loaders.get(&name).copied();
        let factory = match factory {
            Some(factory) => factory,
            None => {
                self.set_error(
                    error_code::NO_CREATE_FUNCTION,
                    &format!("{}: cannot find create function.", name),
                );
                return false;
            }
        };
        let object = factory();
        let index = self.load_object_cursor;
        self.loaded_objects.set_at(index, Some(object.clone()));
        object.borrow_mut().load_binary(self);
        true
    }

    fn handle_pause_point(&mut self) {
        if self.thread_status == ThreadStatus::Pausing {
            self.thread_status = ThreadStatus::Paused;
            if let Some(mut hook) = self.pause_hook.take() {
                hook();
                self.pause_hook = Some(hook);
            }
        }
    }

    fn cleanup_after_load(&mut self) {
        self.loaded_objects.remove_all();
        self.link_ids.element_count = 0;
        self.link_id_blocks.element_count = 0;
        self.object_index = 0;
        self.object_index_count = 0;
    }

    /// The post-load flag pass: for each loaded object whose link chain
    /// contains the sentinel link, an object whose own flag word is zero
    /// receives the recursive flag update. Skipped entirely when the NIF
    /// version is at least 0x0401000C.
    pub fn apply_linked_object_flags(&mut self) {
        if self.nif_version >= 0x0401_000C {
            return;
        }
        let count = self.loaded_objects.size;
        for index in 0..count {
            let object = match self.loaded_objects.get(index).cloned() {
                Some(object) => object,
                None => continue,
            };
            let chain = object.borrow().flag_chain();
            for link in chain {
                if link == self.sentinel_link {
                    if object.borrow().flag_word() == 0 {
                        object.borrow_mut().set_flags_recursively();
                    }
                    break;
                }
            }
        }
    }

    /// The load pipeline: reads the header; resets the background-load
    /// cursors; clears the top-level objects, the fixed string table, and
    /// the object size table; when the version uses RTTI
    /// (>= 0x05000001) loads the RTTI table and creates the objects; for
    /// versions >= 0x14020005 loads the object size table; for versions
    /// >= 0x14010001 loads the fixed strings; for versions >= 0x05000006
    /// loads the groups; then loads each object's binary body (skipping
    /// the byte range of objects that failed creation, using the size
    /// table), or, without RTTI, loads objects one by one until the count
    /// is reached (clearing everything on failure); reads the top-level
    /// objects; links every object; post-links every object; runs the
    /// post-process callbacks over the top-level objects; and finishes
    /// with the flag pass and the loaded-table cleanup. A cancellation at
    /// any checkpoint runs the same cleanup and fails.
    pub fn load_pipeline(&mut self) -> bool {
        if !self.read_nif_header() {
            return false;
        }
        self.post_link_cursor = 0;
        self.link_object_cursor = 0;
        self.load_object_cursor = 0;
        self.clear_top_level_objects();
        let use_rtti = self.nif_version >= 0x0500_0001;
        if use_rtti && !self.load_rtti_and_objects() {
            return false;
        }
        if self.nif_version >= 0x1402_0005 && !self.load_object_size_table() {
            return false;
        }
        if self.nif_version >= 0x1401_0001 && !self.load_fixed_strings() {
            return false;
        }
        if self.nif_version >= 0x0500_0006 {
            self.load_groups();
        }
        let object_count = self.loaded_objects.size;
        while self.load_object_cursor < object_count {
            if self.thread_status == ThreadStatus::Cancelling {
                self.cleanup_after_load();
                return false;
            }
            self.handle_pause_point();
            if use_rtti {
                let index = self.load_object_cursor;
                match self.loaded_objects.take(index) {
                    Some(object) => {
                        object.borrow_mut().load_binary(self);
                        self.loaded_objects.set_at(index, Some(object));
                    }
                    None => {
                        let size = self.object_sizes.get(index).copied().unwrap_or(0);
                        self.input().seek_relative(size as i32);
                    }
                }
            } else if !self.load_object() {
                self.clear_loaded_objects();
                return false;
            }
            self.load_object_cursor += 1;
        }
        self.load_top_level_objects();
        while self.link_object_cursor < object_count {
            self.handle_pause_point();
            let index = self.link_object_cursor;
            if let Some(object) = self.loaded_objects.get(index).cloned() {
                object.borrow_mut().link_object(self);
            }
            self.link_object_cursor += 1;
        }
        while self.post_link_cursor < object_count {
            self.handle_pause_point();
            let index = self.post_link_cursor;
            if let Some(object) = self.loaded_objects.get(index).cloned() {
                object.borrow_mut().post_link_object(self);
            }
            self.post_link_cursor += 1;
        }
        if self.thread_status == ThreadStatus::Cancelling {
            self.cleanup_after_load();
            return false;
        }
        self.handle_pause_point();
        let post_process: Vec<PostProcessFn> = {
            let reg = registry().lock().unwrap();
            if reg.post_process_functions.is_empty() {
                Vec::new()
            } else {
                reg.post_process_functions.clone()
            }
        };
        if !post_process.is_empty() {
            let top_count = self.top_level_objects.size;
            for i in 0..top_count {
                if let Some(object) = self.top_level_objects.get(i).cloned() {
                    for function in &post_process {
                        function(self, &object);
                    }
                }
            }
        }
        if self.thread_status == ThreadStatus::Cancelling {
            self.cleanup_after_load();
            return false;
        }
        self.apply_linked_object_flags();
        self.cleanup_after_load();
        true
    }
}

/// A node in a flag tree: a flag word plus a (possibly absent) list of
/// child nodes.
pub struct FlagNode {
    pub flags: u32,
    pub children: Vec<FlagNode>,
}

/// The recursive flag update: clears bit 0x10 of the node's flag word,
/// sets the mask 0xE, then recurses into each non-null child of the
/// node's child holder.
pub fn set_flags_recursively(node: &mut FlagNode) {
    node.flags = (node.flags & !0x10) | 0xE;
    for child in node.children.iter_mut() {
        set_flags_recursively(child);
    }
}

/// A stream object that mirrors two linked objects' integer values: its
/// binary load consumes one link ID block entry, reads two loaded objects,
/// and — when the object itself resolves and the first linked object
/// exists — stores the first object's value and the second object's
/// value (0 when the second link is empty), then runs its base load.
pub struct LinkedPairObject {
    pub first_value: i32,
    pub second_value: i32,
    pub base_loaded: bool,
}

impl LinkedPairObject {
    pub fn new() -> Self {
        LinkedPairObject {
            first_value: 0,
            second_value: 0,
            base_loaded: false,
        }
    }
}

impl Default for LinkedPairObject {
    fn default() -> Self {
        Self::new()
    }
}

impl StreamObject for LinkedPairObject {
    fn rtti_name(&self) -> &str {
        "LinkedPairObject"
    }

    fn load_binary(&mut self, stream: &mut NifStream) {
        let _ = stream.next_link_id_block();
        let first = stream.get_loaded_object();
        let second = stream.get_loaded_object();
        if let Some(first) = &first {
            self.first_value = first.borrow().int_value();
            self.second_value = second.as_ref().map(|o| o.borrow().int_value()).unwrap_or(0);
        }
        self.base_loaded = true;
    }

    fn set_flags_recursively(&mut self) {}
}

/// A stream object holding an array of linked objects: its binary load
/// asks its holder for the array; when present, it takes the entry count
/// from the stream's link ID block table, and — for format versions below
/// 2 — resizes the array to the count and appends that many default
/// entries; then each of the first `count` slots is filled with the next
/// loaded object (whose buffer is freed on adoption), replacing the
/// previous occupant.
pub struct LinkedObjectArrayObject {
    pub slots: Vec<Option<SharedObject>>,
    pub holder_present: bool,
    pub format_version: u32,
}

impl LinkedObjectArrayObject {
    pub fn new() -> Self {
        LinkedObjectArrayObject {
            slots: Vec::new(),
            holder_present: true,
            format_version: 0,
        }
    }
}

impl Default for LinkedObjectArrayObject {
    fn default() -> Self {
        Self::new()
    }
}

impl StreamObject for LinkedObjectArrayObject {
    fn rtti_name(&self) -> &str {
        "LinkedObjectArrayObject"
    }

    fn load_binary(&mut self, stream: &mut NifStream) {
        if self.holder_present {
            let count = stream.next_link_id_block() as usize;
            if self.format_version < 2 {
                self.slots.resize(count, None);
                for _ in 0..count {
                    self.slots.push(None);
                }
            }
            for i in 0..count {
                let object = stream.get_loaded_object();
                if let Some(object) = &object {
                    object.borrow_mut().free_buffer();
                }
                if i >= self.slots.len() {
                    self.slots.resize(i + 1, None);
                }
                self.slots[i] = object;
            }
        }
    }

    fn set_flags_recursively(&mut self) {}
}

/// Creates a stream, opens `path` with it, and either loads a program
/// object through `load_program` (receiving the stream, the caller's
/// argument, and the reference slot) or — when the file cannot be opened —
/// releases the reference in the slot and clears it. The stream is
/// destroyed when the function returns, on both paths.
pub fn create_or_release_program_ref(
    path: &str,
    argument: i32,
    slot: &mut Option<SharedObject>,
    load_program: &mut dyn FnMut(&mut NifStream, i32, &mut Option<SharedObject>),
) -> bool {
    let mut stream = NifStream::new();
    if !stream.open_file(path) {
        *slot = None;
        return false;
    }
    load_program(&mut stream, argument, slot);
    true
}

/// A raw 24-byte stream helper record: allocated zero-filled, with its
/// word fields and trailing byte cleared by its constructor.
#[derive(Clone, Copy, Debug, Default)]
pub struct RawStreamRecord {
    pub words: [u32; 5],
    pub flag: u8,
}

/// Creates the raw stream helper record with all fields zeroed.
pub fn create_raw_stream_record() -> RawStreamRecord {
    RawStreamRecord {
        words: [0; 5],
        flag: 0,
    }
}
