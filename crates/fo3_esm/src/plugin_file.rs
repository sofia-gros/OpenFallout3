//! Plugin file rows: the sparse pointer array insertion, the
//! loaded-form list cleanup, the form-heap allocation
//! callbacks, the plugin file's own header byte swaps, flag
//! bits, packed byte field, endian detection and word read,
//! the intrusive chain tail walk and indexed list access, the
//! callback counter, the form registry lookups, the cached
//! value refresh, the typed form component field selection,
//! and the float rounding helper.
//!
//! Virtual slots and host collaborators appear as traits or
//! closures, as in the other w01 modules: each carries exactly
//! the result the original branches on, the call is declared
//! and made, not re-implemented. Global values the original
//! reads from writable data are supplied by the caller.

/// A sparse array of pointer-sized tokens: the data buffer
/// sits at array+4, its capacity at array+8, the used size at
/// array+0xc, the live count at array+0x10 and the grow step
/// at array+0x14. The buffer length models the capacity.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SparsePointerArray {
    /// The slot buffer; its length is the capacity.
    pub data: Vec<usize>,
    /// The used size: slots below this index are scanned.
    pub size: u32,
    /// The number of non-empty slots.
    pub count: u32,
    /// The grow step added to the index on growth.
    pub grow_by: u32,
}

impl SparsePointerArray {
    /// Insert a value into the first empty slot, or append it.
    /// A null value is rejected with the all-ones index. The
    /// grow collaborator receives the buffer and the requested
    /// capacity (index plus the grow step) and extends the
    /// buffer to at least that capacity.
    pub fn insert(
        &mut self,
        value: usize,
        grow: &mut dyn FnMut(&mut Vec<usize>, u32),
    ) -> u32 {
        if value == 0 {
            return u32::MAX;
        }
        for index in 0..self.size {
            if self.data[index as usize] == 0 {
                self.data[index as usize] = value;
                self.count = self.count.wrapping_add(1);
                return index;
            }
        }
        let index = self.size;
        if index >= self.data.len() as u32 {
            grow(&mut self.data, index.wrapping_add(self.grow_by));
        }
        if index < self.size {
            // The set-at path, reached only when the grow
            // collaborator changed the size: the count moves
            // only when the slot's emptiness changes.
            if value != 0 {
                if self.data[index as usize] == 0 {
                    self.count = self.count.wrapping_add(1);
                }
            } else if self.data[index as usize] != 0 {
                self.count = self.count.wrapping_sub(1);
            }
            self.data[index as usize] = value;
            return index;
        }
        self.size = index + 1;
        if value != 0 {
            self.count = self.count.wrapping_add(1);
        }
        self.data[index as usize] = value;
        index
    }
}

/// The owner of the loaded-form cleanup list: the pending
/// count sits at owner+0x190, the list head at owner+0x188
/// (item at node+8, next at node+0, modelled in traversal
/// order) and the guard flag byte at owner+0x5a9.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LoadedFormList {
    /// The pending invalid-form count.
    pub pending_count: u32,
    /// The list items in traversal order; an entry may be
    /// empty.
    pub items: Vec<Option<usize>>,
    /// The guard flag byte.
    pub guard_flag: bool,
}

impl LoadedFormList {
    /// Report invalid forms, or clear the list. When the
    /// pending count is non-zero and the global gate byte is
    /// set, the marker byte is set, the diagnostic is reported
    /// verbatim, and the list is left alone. Otherwise every
    /// present item is notified with the value 1 under the
    /// raised guard flag, the list is emptied, and the guard
    /// flag is restored to its saved value.
    pub fn report_or_clear(
        &mut self,
        gate_open: bool,
        marker: &mut bool,
        report: &mut dyn FnMut(&str),
        notify: &mut dyn FnMut(usize, i32),
    ) {
        if self.pending_count != 0 && gate_open {
            *marker = true;
            report("MASTERFILE: Invalid forms were encountered on load and need to be removed from the master file. Contact a programmer immediately to fix any problems in the file.");
            return;
        }
        let saved = self.guard_flag;
        self.guard_flag = true;
        for item in &self.items {
            if let Some(token) = item {
                notify(*token, 1);
            }
        }
        self.items.clear();
        self.guard_flag = saved;
    }
}

/// The form-heap allocation callback: the context argument of
/// the original is never read and is not carried. The heap
/// receives the wrapping product of count and size.
pub fn form_heap_allocate(
    allocate: &dyn Fn(u32) -> usize,
    count: u32,
    size: u32,
) -> usize {
    allocate(count.wrapping_mul(size))
}

/// The form-heap free callback: the context argument of the
/// original is never read and is not carried.
pub fn form_heap_free(free: &dyn Fn(usize), pointer: usize) {
    free(pointer);
}

/// The 24-byte plugin record header: five dwords followed by
/// two words, in offset order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PluginRecordHeader {
    /// The dwords at header+0x00..+0x14.
    pub dwords: [u32; 5],
    /// The words at header+0x14 and header+0x16.
    pub words: [u16; 2],
}

impl PluginRecordHeader {
    /// Byte-swap every field in offset order: the five dwords
    /// first, then the two words.
    pub fn swap_endian(&mut self) {
        for dword in &mut self.dwords {
            *dword = dword.swap_bytes();
        }
        for word in &mut self.words {
            *word = word.swap_bytes();
        }
    }

    /// The first dword: the record type tag.
    pub fn tag(&self) -> u32 {
        self.dwords[0]
    }
}

/// A six-byte swap header: one dword at +0 and one word at +4.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SmallSwapHeader {
    /// The dword at header+0.
    pub dword: u32,
    /// The word at header+4.
    pub word: u16,
}

impl SmallSwapHeader {
    /// Byte-swap the dword, then the word.
    pub fn swap_endian(&mut self) {
        self.dword = self.dword.swap_bytes();
        self.word = self.word.swap_bytes();
    }
}

/// The byte stream behind a plugin file: the seek entry point
/// (virtual slot +0x14) and the header read entry point.
pub trait PluginHeaderStream {
    /// Seek to `offset` under the given origin value.
    fn seek(&mut self, offset: u32, origin: u32);
    /// Read one record header; the result is tested non-zero
    /// by the caller, modelled here as a boolean.
    fn read_header(&mut self, header: &mut PluginRecordHeader) -> bool;
}

/// The buffered byte reader behind a plugin file: the chunk
/// data reader. It writes into the caller's buffer in place
/// and only the bytes it actually supplies: exactly the first
/// `count` bytes of the buffer are written, and the remaining
/// bytes keep their previous contents on every outcome,
/// including a short or failed read.
pub trait PluginByteReader {
    /// Read into `buffer`, returning the read count.
    fn read_into(&mut self, buffer: &mut [u8]) -> i32;
}

/// A plugin file object: the record header sits at file+0x240,
/// the big-endian byte at file+0x299, the packed dword at
/// file+0x3e4, the flags dword at file+0x3e8 and the stored
/// byte at file+0x40c. The byte stream at file+0x10 is passed
/// in per call.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PluginFile {
    /// The record header at file+0x240.
    pub header: PluginRecordHeader,
    /// The big-endian byte at file+0x299.
    pub big_endian: bool,
    /// The packed dword at file+0x3e4.
    pub packed: u32,
    /// The flags dword at file+0x3e8.
    pub flags: u32,
    /// The stored byte at file+0x40c.
    pub stored_byte: u8,
}

impl PluginFile {
    /// The plugin file version constant: 15.
    pub fn version() -> i16 {
        15
    }

    /// Flag bit 4 of the low byte of the flags dword.
    pub fn flag_bit_4(&self) -> bool {
        ((self.flags as u8) >> 4) & 1 != 0
    }

    /// Flag bit 2 of the low byte of the flags dword.
    pub fn flag_bit_2(&self) -> bool {
        ((self.flags as u8) >> 2) & 1 != 0
    }

    /// Set or clear the bit-2 flag group: setting ORs in the
    /// value 4; clearing ANDs with 0xfffffff3, which also
    /// clears bit 3.
    pub fn set_flag_bit_2(&mut self, value: bool) {
        if value {
            self.flags |= 4;
        } else {
            self.flags &= 0xffff_fff3;
        }
    }

    /// Flag bit 3 of the low byte of the flags dword.
    pub fn flag_bit_3(&self) -> bool {
        ((self.flags as u8) >> 3) & 1 != 0
    }

    /// Set or clear flag bit 3: setting ORs in the value 8;
    /// clearing ANDs with 0xfffffff7.
    pub fn set_flag_bit_3(&mut self, value: bool) {
        if value {
            self.flags |= 8;
        } else {
            self.flags &= 0xffff_fff7;
        }
    }

    /// Detect the header byte order. Without a stream nothing
    /// happens. The stream is rewound, the header is zeroed
    /// and read; a failed read changes nothing. When the tag
    /// already matches the expected value, flag bit 6 is set;
    /// otherwise the header is byte-swapped and, when the tag
    /// then matches, bit 6 is cleared. Finally the big-endian
    /// byte is set to whether bit 6 is clear.
    pub fn detect_big_endian(
        &mut self,
        stream: Option<&mut dyn PluginHeaderStream>,
        seek_origin: u32,
        expected_tag: u32,
    ) {
        if let Some(stream) = stream {
            stream.seek(0, seek_origin);
            self.header = PluginRecordHeader::default();
            if stream.read_header(&mut self.header) {
                if self.header.tag() == expected_tag {
                    self.flags |= 0x40;
                } else {
                    self.header.swap_endian();
                    if self.header.tag() == expected_tag {
                        self.flags &= !0x40;
                    }
                }
                let bit = (self.flags as u8 >> 6) & 1;
                self.big_endian = false;
                if bit ^ 1 != 0 {
                    self.big_endian = true;
                }
            }
        }
    }

    /// Store a byte into the top byte of the packed dword,
    /// keeping its low 24 bits, and into the stored byte.
    pub fn set_packed_byte(&mut self, value: u8) {
        self.packed = (self.packed & 0x00ff_ffff) | ((value as u32) << 24);
        self.stored_byte = value;
    }

    /// The stored byte.
    pub fn stored_byte(&self) -> u8 {
        self.stored_byte
    }

    /// Read one word through the byte reader. The reader
    /// writes in place into the word's own bytes, so bytes it
    /// does not supply keep the word's previous values: a
    /// one-byte read replaces only the first byte and a failed
    /// read replaces nothing. When the big-endian byte is
    /// set, the resulting word is byte-swapped after the
    /// read, whether the read succeeded or not. The read
    /// count is returned either way.
    pub fn read_word(
        &self,
        reader: &mut dyn PluginByteReader,
        output: &mut u16,
    ) -> i32 {
        let mut bytes = output.to_ne_bytes();
        let count = reader.read_into(&mut bytes);
        *output = u16::from_ne_bytes(bytes);
        if self.big_endian {
            *output = output.swap_bytes();
        }
        count
    }
}

/// One node of an intrusive chain: the next pointer sits at
/// node+4. Nodes are modelled in a vector and referenced by
/// index; the token is the node's identity value.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ChainNode {
    /// The node's identity token.
    pub token: usize,
    /// The next node index, when present.
    pub next: Option<usize>,
}

/// The owner of an intrusive chain: the head pointer sits at
/// owner+4.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChainOwner {
    /// The owner's own identity token.
    pub token: usize,
    /// The chain nodes.
    pub nodes: Vec<ChainNode>,
    /// The head node index, when present.
    pub head: Option<usize>,
}

impl ChainOwner {
    /// Walk the chain to its tail: the last node index, or
    /// none when the chain is empty.
    pub fn tail_node(&self) -> Option<usize> {
        let mut node = self.head?;
        while let Some(next) = self.nodes[node].next {
            node = next;
        }
        Some(node)
    }

    /// The base token: the tail node's token, or the owner's
    /// own token when the chain is empty.
    pub fn base_token(&self) -> usize {
        match self.tail_node() {
            Some(index) => self.nodes[index].token,
            None => self.token,
        }
    }
}

/// An owner whose field at +0x22c is reset from a global
/// value. The original's integer argument is never read and
/// is not carried.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GlobalStampedOwner {
    /// The stamped field at owner+0x22c.
    pub stamped_field: u32,
}

impl GlobalStampedOwner {
    /// Overwrite the stamped field with the supplied global
    /// value.
    pub fn reset_stamped_field(&mut self, global_value: u32) {
        self.stamped_field = global_value;
    }
}

/// The stored callback of the callback counter: it receives
/// the owner, the two call arguments, the status slot and the
/// constant 1, and returns the amount to accumulate.
pub type StoredCallback =
    fn(&CallbackCounter, usize, i32, &mut i32, i32) -> i32;

/// An owner with an accumulated count at +0x04 and a stored
/// callback pointer at +0x0c.
#[derive(Clone, Copy, Debug, Default)]
pub struct CallbackCounter {
    /// The accumulated count at owner+0x04.
    pub count: i32,
    /// The stored callback at owner+0x0c.
    pub callback: Option<StoredCallback>,
}

impl CallbackCounter {
    /// Invoke the stored callback with a status slot starting
    /// at 1 and the constant 1, then add its return value to
    /// the count. The callback pointer is dereferenced
    /// unconditionally: a missing callback panics, the crash
    /// equivalent.
    pub fn invoke(&mut self, first: usize, second: i32) {
        let mut status: i32 = 1;
        let callback = self.callback.unwrap();
        let result = callback(self, first, second, &mut status, 1);
        self.count = self.count.wrapping_add(result);
    }
}

/// One node of the embedded list: the item sits at node+0 and
/// the next pointer at node+4.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EmbeddedNode {
    /// The item token at node+0; zero is the empty item.
    pub item: usize,
    /// The next node index, when present.
    pub next: Option<usize>,
}

/// The owner of a list embedded at owner+0x3ec: the first
/// node is the embedded head itself.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EmbeddedListOwner {
    /// The list nodes; index 0 is the embedded head.
    pub nodes: Vec<EmbeddedNode>,
}

impl EmbeddedListOwner {
    /// Fetch the item at an index. An empty head item yields
    /// zero at once. The walk follows next pointers while the
    /// 1-based counter is below the index; a missing next
    /// yields zero. Indices 0 and 1 both return the head item.
    pub fn item_at(&self, index: u32) -> usize {
        if self.nodes.is_empty() || self.nodes[0].item == 0 {
            return 0;
        }
        let mut node = 0usize;
        let mut counter = 1u32;
        while counter < index {
            match self.nodes[node].next {
                Some(next) => node = next,
                None => return 0,
            }
            counter += 1;
        }
        self.nodes[node].item
    }
}

/// Look a key up in the form registry: the result slot starts
/// empty; a missing registry or a missed lookup yields zero,
/// a hit yields the slot value. The registry is the lookup
/// collaborator: it reports whether the key was found and
/// writes the found token into the slot.
pub fn registry_lookup(
    registry: Option<&dyn Fn(usize, &mut Option<usize>) -> bool>,
    key: usize,
) -> usize {
    let mut result: Option<usize> = None;
    if let Some(lookup) = registry {
        if lookup(key, &mut result) {
            return result.unwrap_or(0);
        }
    }
    0
}

/// Check a key against a form's base. The result stays true
/// unless the registry exists, the key is non-zero, the
/// lookup hits with a non-empty found value, and that value
/// differs from the form's base token.
pub fn key_matches_form_base(
    registry: Option<&dyn Fn(usize, &mut Option<usize>) -> bool>,
    key: usize,
    form: &ChainOwner,
) -> bool {
    let mut result = true;
    if let Some(lookup) = registry {
        if key != 0 {
            let mut found: Option<usize> = None;
            if lookup(key, &mut found) {
                if let Some(found_token) = found {
                    if found_token != form.base_token() {
                        result = false;
                    }
                }
            }
        }
    }
    result
}

/// An owner with a cached value at +0x258.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CachedValueOwner {
    /// The cached value at owner+0x258.
    pub cached: usize,
}

impl CachedValueOwner {
    /// Return the cached value, refreshing it first when it
    /// is zero: when the refresh reports false, zero is
    /// returned; otherwise the (possibly refreshed) cached
    /// value is returned.
    pub fn cached_value(
        &mut self,
        refresh: &mut dyn FnMut(&mut CachedValueOwner) -> bool,
    ) -> usize {
        if self.cached == 0 && !refresh(self) {
            return 0;
        }
        self.cached
    }
}

/// A form reference for the component field selection: its
/// address and the type byte at form+4.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TypedFormRef {
    /// The form's address value.
    pub address: usize,
    /// The type byte at form+4.
    pub form_type: u8,
}

/// Select a form's component field address: type 0x18 selects
/// the field at form+0x164, type 0x28 the field at form+0xe0;
/// a missing form or any other type yields zero.
pub fn component_field_address(form: Option<&TypedFormRef>) -> usize {
    let form = match form {
        Some(form) => form,
        None => return 0,
    };
    if form.form_type == 0x18 {
        return form.address + 0x164;
    }
    if form.form_type == 0x28 {
        return form.address + 0xe0;
    }
    0
}

/// Round a float up to an integral value: the value is first
/// converted to an integer with truncation toward zero (the
/// CRT conversion's SSE path, a cvttsd2si on the value
/// widened exactly from single to double precision, whose
/// overflow and NaN result is the indefinite integer value)
/// and back to float; exactly when the converted value minus
/// the input is not greater than or equal to zero, 1.0 is
/// added. The comparison and the addition are carried out in
/// single precision here; the original performs them in x87
/// extended precision before storing the result as a float.
/// A zero conversion result is positive zero: the integer
/// conversion yields the integer 0 for every input in
/// (-1, 0], and converting that integer back gives +0.0,
/// whereas truncation alone would keep the input's sign
/// and yield -0.0 for those inputs.
pub fn round_up_float(value: f32) -> f32 {
    let mut truncated = value.trunc();
    if truncated == 0.0 {
        // The comparison is true for -0.0 as well as +0.0, and
        // assigning the positive-zero literal replaces the
        // sign bit, so a -0.0 truncation becomes +0.0. No
        // non-zero result reaches this assignment.
        truncated = 0.0;
    }
    let converted = if (-2147483648.0..2147483648.0).contains(&truncated) {
        truncated
    } else {
        -2147483648.0
    };
    if !(converted - value >= 0.0) {
        converted + 1.0
    } else {
        converted
    }
}

#[cfg(test)]
mod tests {
    use super::round_up_float;

    #[test]
    fn round_up_float_zero_result_is_positive_zero() {
        // Inputs in (-1, 0] convert through the integer 0, so
        // the result must be +0.0 (bit pattern 0), not -0.0.
        assert_eq!(round_up_float(-0.5).to_bits(), 0x0000_0000);
        assert_eq!(round_up_float(-0.0).to_bits(), 0x0000_0000);
        assert_eq!(round_up_float(0.0).to_bits(), 0x0000_0000);
    }

    #[test]
    fn round_up_float_neighbouring_cases() {
        // The zero normalisation must not reach non-zero
        // results or the conditional addition.
        assert_eq!(round_up_float(-1.0), -1.0);
        assert_eq!(round_up_float(-1.5), -1.0);
        assert_eq!(round_up_float(0.5), 1.0);
        assert_eq!(round_up_float(1.5), 2.0);
    }
}
