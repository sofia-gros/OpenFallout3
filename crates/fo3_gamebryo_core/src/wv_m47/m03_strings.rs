//! String hashing, path handling and small table operations.

fn ascii_lower(byte: u8) -> u8 {
    if byte.is_ascii_uppercase() {
        byte + 32
    } else {
        byte
    }
}

/// Hashes a name into one of 713 buckets: characters are lowercased,
/// the hash multiplies by 33 per character, and a dot followed by
/// exactly three remaining characters ends the hash early.
pub fn hash_name_bucket(text: &[u8]) -> u32 {
    let mut hash: u32 = 0;
    let mut index = 0usize;
    while index < text.len() && text[index] != 0 {
        let c = ascii_lower(text[index]);
        index += 1;
        if c == b'.' && text.get(index + 3).copied().unwrap_or(0) == 0 {
            break;
        }
        hash = hash.wrapping_mul(33).wrapping_add(c as u32);
    }
    hash % 713
}

/// Case-insensitive name comparison with the same dot rule as the
/// bucket hash: after a dot, three remaining characters in the left
/// string end the comparison successfully.
pub fn names_match_case_insensitive(a: &[u8], b: &[u8]) -> bool {
    let mut ia = 0usize;
    let mut ib = 0usize;
    while ia < a.len() && a[ia] != 0 {
        let c1 = ascii_lower(a[ia]);
        ia += 1;
        let c2 = ascii_lower(b.get(ib).copied().unwrap_or(0));
        ib += 1;
        if c1 == b'.' {
            if c2 != c1 {
                return false;
            }
            if a.get(ia + 3).copied().unwrap_or(0) == 0 {
                break;
            }
        } else if c1 != c2 {
            return false;
        }
    }
    true
}

/// Holder carrying the byte used as the hash modulus.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ModuloByteHolder {
    pub modulus: u8,
}

impl ModuloByteHolder {
    /// Hashes a string with signed-byte accumulation, modulo the
    /// holder byte.
    pub fn hash_string_modulo(&self, text: &[u8]) -> u32 {
        let mut hash: u32 = 0;
        let mut index = 0usize;
        let mut c = text.get(index).copied().unwrap_or(0);
        while c != 0 {
            hash = hash
                .wrapping_mul(33)
                .wrapping_add((c as i8) as u32);
            index += 1;
            c = text.get(index).copied().unwrap_or(0);
        }
        hash % (self.modulus as u32)
    }
}

/// Hashes a string of a given length into one of 513 buckets: the
/// length is rounded down to a multiple of four, whole four-byte
/// groups are consumed first, then the remaining NUL-terminated tail.
pub fn hash_string_length_513(text: &[u8], length: u32) -> u32 {
    let mut hash: u32 = 0;
    let length = length & 0xffff_fffc;
    let mut index = 0usize;
    if length > 0 {
        let mut count = (length - 1) / 4 + 1;
        loop {
            for k in 0..4 {
                let byte = text.get(index + k).copied().unwrap_or(0);
                hash = hash.wrapping_mul(33).wrapping_add((byte as i8) as u32);
            }
            index += 4;
            count -= 1;
            if count == 0 {
                break;
            }
        }
    }
    while text.get(index).copied().unwrap_or(0) != 0 {
        let byte = text[index];
        hash = hash.wrapping_mul(33).wrapping_add((byte as i8) as u32);
        index += 1;
    }
    hash % 513
}

/// Decompresses signed shorts into floats around a base value.
pub fn decompress_shorts_to_floats(
    compressed: &[i16],
    base: f32,
    half_range: f32,
    values: &mut [f32],
    count: u32,
) {
    for i in 0..count as usize {
        values[i] = (compressed[i] as f64 / 32767.0 * half_range as f64 + base as f64) as f32;
    }
}

/// Normalizes path separators in place: forward slashes become
/// backslashes and repeated separators collapse, except that a
/// separator at position one is always kept. Returns the new length.
pub fn normalize_path_separators(path: &mut [u8]) -> usize {
    let length = path.iter().position(|&c| c == 0).unwrap_or(path.len());
    let mut last_was_separator = false;
    let mut dest = 0usize;
    for ui in 0..length {
        let mut c = path[ui];
        if c == b'/' {
            c = b'\\';
        }
        let is_separator = c == b'\\';
        if !is_separator || !last_was_separator || ui <= 1 {
            path[dest] = c;
            last_was_separator = is_separator;
            dest += 1;
        }
    }
    if dest < path.len() {
        path[dest] = 0;
    }
    dest
}

/// Removes the first matching key from a three-entry table, writing
/// the empty sentinel in its place.
pub fn remove_key_from_table(table: &mut [u16; 3], key: u16) {
    for i in 0..3 {
        if table[i] == key {
            table[i] = 0xffff;
            return;
        }
    }
}

/// Inserts a value into the first empty slot of a three-entry table.
pub fn insert_into_slot_array(slots: &mut [u16; 3], value: u16) {
    for i in 0..3 {
        if slots[i] == 0xffff {
            slots[i] = value;
            return;
        }
    }
}

/// A keyed entry in a claim table.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ClaimEntry {
    pub key: u16,
}

/// Finds the first entry with a matching claim, claiming the first
/// empty entry instead; returns the entry index either way.
pub fn find_or_claim_entry(entries: &mut [ClaimEntry], value: u16) -> i32 {
    let mut i = 0i32;
    let n = entries.len() as i32;
    if n > 0 {
        loop {
            if entries[i as usize].key == 0xffff {
                entries[i as usize].key = value;
                break;
            }
            i += 1;
            if i >= n {
                break;
            }
        }
    }
    i
}

/// A key record searched by its owner offset.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeyRecord {
    pub owner_offset: u16,
    pub payload: u32,
}

/// Finds a key record by owner offset, returning its index.
pub fn find_key_record(records: &[KeyRecord], key: u16) -> Option<usize> {
    for i in 0..records.len() {
        if records[i].owner_offset == key {
            return Some(i);
        }
    }
    None
}

/// A typed record in a record list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TypedRecord {
    pub kind: i16,
    pub value: i32,
}

/// Finds the occurrence-th record of a given type.
pub fn find_by_type_and_occurrence(
    records: &[TypedRecord],
    kind: i32,
    occurrence: i32,
) -> Option<usize> {
    let mut matched = 0i32;
    for (index, record) in records.iter().enumerate() {
        if record.kind == kind as i16 {
            if matched == occurrence {
                return Some(index);
            }
            matched += 1;
        }
    }
    None
}

/// Holder with the six fields selected by record type.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TypeFieldHolder {
    pub field_at_38: i32,
    pub field_at_2c: i32,
    pub field_at_20: i32,
    pub field_at_14: i32,
    pub field_at_08: i32,
}

impl TypeFieldHolder {
    /// Adds the record value to the field selected by its type.
    pub fn record_field_sum(&self, record: &TypedRecord) -> i32 {
        let field = match record.kind {
            1 => self.field_at_38,
            2 => self.field_at_2c,
            3 => self.field_at_20,
            4 | 5 => self.field_at_14,
            6 | 7 => self.field_at_08,
            _ => return 0,
        };
        record.value + field
    }
}

/// A slot in a timed ring: start, current value and limit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RingSlot {
    pub start: i32,
    pub value: i32,
    pub limit: i32,
}

/// Remaining distance in a ring slot: zero for an empty slot,
/// otherwise the forward distance to the limit, wrapping through the
/// start when the value has passed the limit.
pub fn ring_slot_remaining(slots: &[RingSlot], index: i32) -> i32 {
    let slot = &slots[index as usize];
    let value = slot.value;
    if value == -1 {
        return 0;
    }
    if (value as u32) >= (slot.limit as u32) {
        slot.start - value + slot.limit
    } else {
        slot.limit - value
    }
}

/// Compares vertices through a caller-supplied comparison seam and
/// returns the median index value of three positions.
pub fn median_of_three(
    indices: &[u16],
    context: u8,
    low: i32,
    high: i32,
    compare: impl Fn(u16, u16, u8) -> i32,
) -> u16 {
    let mid = (low + high) >> 1;
    let at = |i: i32| indices[i as usize];
    if compare(at(low), at(mid), context) < 0 {
        if compare(at(mid), at(high), context) < 0 {
            return at(mid);
        }
        if compare(at(low), at(high), context) < 0 {
            return at(high);
        }
        return at(low);
    }
    if compare(at(low), at(high), context) < 0 {
        return at(low);
    }
    if compare(at(mid), at(high), context) < 0 {
        return at(high);
    }
    at(mid)
}

/// Texture size classification from its width and height.
pub fn texture_size_level(width: u32, height: u32) -> u32 {
    let mut level = 0u32;
    let size = if height > width { height } else { width };
    if size >= 0x400 {
        level = 4;
    } else if size >= 0x200 {
        level = 3;
    } else if size >= 0x100 {
        level = 2;
    } else if size >= 0x80 {
        level = 1;
    }
    level
}

/// A sparse unsigned-short table with a size and an element count.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SparseShortTable {
    pub data: Vec<u16>,
    pub size: u16,
    pub element_count: u16,
}

impl SparseShortTable {
    /// Stores a value, maintaining size and element count following
    /// the original branch structure.
    pub fn set_entry(&mut self, index: u32, value: u16) {
        if index >= self.size as u32 {
            self.size = (index + 1) as u16;
            if value != 0 {
                self.element_count = self.element_count.wrapping_add(1);
            }
        } else if value != 0 {
            if self.data[index as usize] == 0 {
                self.element_count = self.element_count.wrapping_add(1);
            }
        } else if self.data[index as usize] != 0 {
            self.element_count = self.element_count.wrapping_add(0xffff);
        }
        self.data[index as usize] = value;
    }
}

/// Finds the last matching pair index in an item list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PairItem {
    pub key0: u32,
    pub key1: u32,
}

pub fn find_pair_index(items: &[PairItem], key0: u32, key1: u32) -> i32 {
    let mut result = -1i32;
    for (i, item) in items.iter().enumerate() {
        if item.key0 == key0 && item.key1 == key1 {
            result = i as i32;
        }
    }
    result
}

/// A byte decoder with an input cursor, a count and a bias.
#[derive(Clone, Copy, Debug)]
pub struct ByteDecoder<'a> {
    pub input: &'a [u8],
    pub count: u32,
    pub bias: u8,
}

impl<'a> ByteDecoder<'a> {
    /// Decodes half the count of bytes, subtracting the bias from
    /// each input byte.
    pub fn decode_bytes(&self, src: &[u8], dst: &mut [u8]) {
        let mut src_index = 0usize;
        let mut dst_index = 0usize;
        for _ in 0..(self.count >> 1) {
            let b = src[src_index].wrapping_sub(self.bias);
            src_index += 1;
            dst[dst_index] = b;
            dst_index += 1;
        }
        let _ = self.input;
    }
}

/// A pair-emitting decoder table entry.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DecodePair {
    pub first: u8,
    pub second: u8,
}

/// A decoder holding a 256-entry pair table and an input cursor.
#[derive(Clone, Debug)]
pub struct PairDecoder<'a> {
    pub table: [DecodePair; 256],
    pub input: &'a [u8],
}

impl<'a> PairDecoder<'a> {
    /// Emits eight input bytes as sixteen byte stores into successive
    /// word slots, touching only the low byte of each slot.
    pub fn decode_to_output(&self, output: &mut [u32]) {
        let mut input_index = 0usize;
        let mut output_index = 0usize;
        for _ in 0..8 {
            let pair = self.table[self.input[input_index] as usize];
            output[output_index] = (output[output_index] & !0xff) | pair.first as u32;
            output_index += 1;
            output[output_index] = (output[output_index] & !0xff) | pair.second as u32;
            output_index += 1;
            input_index += 1;
        }
    }
}

/// An item with two integer fields read by the item-data accessor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ItemData {
    pub first: i32,
    pub second: i32,
}

/// Reads an item's fields: the first field goes to the output, the
/// second is returned; missing items yield zero for both.
pub fn get_item_data(items: &[Option<ItemData>], count: u16, index: u32, out: &mut i32) -> i32 {
    *out = 0;
    if index >= count as u32 {
        return 0;
    }
    let item = match items[index as usize] {
        Some(v) => v,
        None => return 0,
    };
    *out = item.first;
    item.second
}

/// A stream entry updated in place when its format matches.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StreamEntry {
    pub resource: usize,
    pub count: u32,
    pub value_before_count: u32,
    pub elapsed_time: u32,
    pub stride: u32,
    pub size: u32,
}

/// Holder for stream entries.
#[derive(Clone, Debug, Default)]
pub struct StreamEntryHolder {
    pub format: u16,
    pub stream_index: u32,
    pub max_count: u16,
    pub entries: Vec<StreamEntry>,
}

impl StreamEntryHolder {
    #[allow(clippy::too_many_arguments)]
    pub fn update_entry(
        &mut self,
        index: u32,
        count: u32,
        start: u32,
        data: usize,
        format: u16,
        stride: u32,
        elapsed_milliseconds: u32,
    ) -> bool {
        if format != self.format {
            return false;
        }
        if index >= self.stream_index || self.entries.is_empty() {
            return false;
        }
        if count > self.max_count as u32 {
            return false;
        }
        let entry = &mut self.entries[index as usize];
        entry.resource = data;
        entry.count = count;
        entry.value_before_count = elapsed_milliseconds;
        entry.elapsed_time = start;
        entry.stride = stride;
        entry.size = format as u32 * stride;
        true
    }
}

/// Flattens a linked index array in place: every non-negative entry
/// is repeatedly replaced by the entry it indexes until it holds a
/// negative value.
pub fn flatten_linked_index_array(values: &mut [i32], count: usize) {
    for current in 0..count {
        if values[current] >= 0 {
            while values[values[current] as usize] >= 0 {
                values[current] = values[values[current] as usize];
            }
        }
    }
}

/// A union-find forest over a parent array with negative sizes at
/// roots; the root lookup is supplied by the caller.
pub fn union_nodes(
    parents: &mut [i32],
    mut node_a: i32,
    mut node_b: i32,
    find_root: impl Fn(i32) -> i32,
) {
    if node_a > node_b {
        std::mem::swap(&mut node_a, &mut node_b);
    }
    let root_a = find_root(node_a);
    let root_b = find_root(node_b);
    if root_a != root_b {
        let size_a = parents[root_a as usize];
        if root_a < root_b {
            parents[root_a as usize] += parents[root_b as usize];
            parents[root_b as usize] = root_a;
        } else {
            parents[root_b as usize] += size_a;
            parents[root_a as usize] = root_b;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn string_cases() {
        assert_eq!(hash_name_bucket(b"abc"), ((97u32 * 33 + 98) * 33 + 99) % 713);
        assert_eq!(hash_name_bucket(b"ab.txt"), hash_name_bucket(b"ab"));
        assert!(names_match_case_insensitive(b"Foo.txt", b"fOO.txt"));
        assert!(!names_match_case_insensitive(b"Foo.txt", b"fOx.txt"));
        let holder = ModuloByteHolder { modulus: 10 };
        assert_eq!(holder.hash_string_modulo(b"a"), 97 % 10);
        assert_eq!(hash_string_length_513(b"abcd", 4), {
            let mut h = 0u32;
            for byte in [97i8, 98, 99, 100] {
                h = h.wrapping_mul(33).wrapping_add(byte as u32);
            }
            h % 513
        });
        let mut values = [0.0f32; 1];
        decompress_shorts_to_floats(&[32767], 1.0, 2.0, &mut values, 1);
        assert_eq!(values[0], 3.0);
        let mut path = b"a//b/c".to_vec();
        let new_len = normalize_path_separators(&mut path);
        assert_eq!(&path[..new_len], b"a\\b\\c");
        let mut table = [5u16, 7, 9];
        remove_key_from_table(&mut table, 7);
        assert_eq!(table, [5, 0xffff, 9]);
        insert_into_slot_array(&mut table, 3);
        assert_eq!(table, [5, 3, 9]);
        let mut entries = [ClaimEntry { key: 1 }, ClaimEntry { key: 0xffff }];
        assert_eq!(find_or_claim_entry(&mut entries, 42), 1);
        assert_eq!(entries[1].key, 42);
        assert_eq!(texture_size_level(0x400, 1), 4);
        assert_eq!(texture_size_level(0x80, 1), 1);
        assert_eq!(texture_size_level(0x7f, 1), 0);
    }

    #[test]
    fn table_cases() {
        let items = [PairItem { key0: 1, key1: 2 }, PairItem { key0: 1, key1: 2 }];
        assert_eq!(find_pair_index(&items, 1, 2), 1);
        assert_eq!(find_pair_index(&items, 9, 9), -1);
        let mut sparse = SparseShortTable {
            data: vec![0; 4],
            size: 0,
            element_count: 0,
        };
        sparse.set_entry(2, 5);
        assert_eq!(sparse.size, 3);
        assert_eq!(sparse.element_count, 1);
        sparse.set_entry(2, 0);
        assert_eq!(sparse.element_count, 0);
        let records = [TypedRecord { kind: 2, value: 5 }, TypedRecord { kind: 2, value: 6 }];
        assert_eq!(find_by_type_and_occurrence(&records, 2, 1), Some(1));
        let holder = TypeFieldHolder {
            field_at_38: 10,
            field_at_2c: 20,
            field_at_20: 0,
            field_at_14: 0,
            field_at_08: 0,
        };
        assert_eq!(holder.record_field_sum(&records[0]), 25);
        let mut flat = [1, 2, -1];
        flatten_linked_index_array(&mut flat, 3);
        assert_eq!(flat, [2, 2, -1]);
        let mut out = 9i32;
        let items = [Some(ItemData { first: 3, second: 4 }), None];
        assert_eq!(get_item_data(&items, 2, 0, &mut out), 4);
        assert_eq!(out, 3);
        assert_eq!(get_item_data(&items, 2, 1, &mut out), 0);
    }
}
