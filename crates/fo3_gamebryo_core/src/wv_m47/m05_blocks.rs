//! Byte-block, linked-list and bitset operations.

/// Reads an unsigned short at offset 0x26 and widens it.
pub fn read_ushort_at_26(block: &[u8]) -> u32 {
    u16::from_le_bytes([block[0x26], block[0x27]]) as u32
}

/// Reads an unsigned short at offset 0x40 of a block.
pub fn read_ushort_at_40(block: &[u8]) -> u16 {
    u16::from_le_bytes([block[0x40], block[0x41]])
}

/// Reads a float at offset 0x14 of a block.
pub fn read_float_at_14(block: &[u8]) -> f32 {
    f32::from_le_bytes([block[0x14], block[0x15], block[0x16], block[0x17]])
}

/// Writes an integer at offset 4 and a byte at offset 8.
pub fn write_int_and_byte(block: &mut [u8], value: i32, byte: i8) {
    block[4..8].copy_from_slice(&value.to_le_bytes());
    block[8] = byte as u8;
}

/// Sets the byte at offset 0x21 to one.
pub fn set_byte_at_21(block: &mut [u8]) {
    block[0x21] = 1;
}

/// Sets the same byte value at offsets 0x1c and 0x64.
pub fn set_two_bytes(block: &mut [u8], value: u8) {
    block[0x1c] = value;
    block[0x64] = value;
}

/// Sets a flag byte at offset 5 and stores an integer at 0x58.
pub fn set_flag_and_int(block: &mut [u8], value: i32) {
    block[5] = 1;
    block[0x58..0x5c].copy_from_slice(&value.to_le_bytes());
}

/// Copies the byte at 0x58 into offset 5 and stores an integer at
/// 0x5c.
pub fn copy_byte_and_store_int(block: &mut [u8], value: i32) {
    block[5] = block[0x58];
    block[0x5c..0x60].copy_from_slice(&value.to_le_bytes());
}

/// Stores a byte at 0x58, raising the flag at offset 5 when the value
/// changes.
pub fn set_byte_value(block: &mut [u8], value: i8) {
    if value != block[0x58] as i8 {
        block[5] = 1;
    }
    block[0x58] = value as u8;
}

/// Assigns through a short field and returns the assigned value.
pub fn assign_short_field(field: &mut u16, value: u16) -> u16 {
    *field = value;
    *field
}

/// Stores an integer state field.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StateField {
    pub state: u8,
}

impl StateField {
    pub fn set_state(&mut self, state: u8) {
        self.state = state;
    }
}

/// Stores an integer value field.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ValueField {
    pub value: i32,
}

impl ValueField {
    pub fn set_value(&mut self, value: i32) {
        self.value = value;
    }
}

/// Copies six unsigned integers from a source into offsets 8..28 of
/// a block.
pub fn assign_six_uints(block: &mut [u8], source: &[u32]) {
    for i in 0..6 {
        let offset = 8 + i * 4;
        block[offset..offset + 4].copy_from_slice(&source[i].to_le_bytes());
    }
}

/// Stores three integers at offsets 0x100, 0x104 and 0x108.
pub fn set_triple_ints(block: &mut [u8], first: i32, second: i32, third: i32) {
    block[0x100..0x104].copy_from_slice(&first.to_le_bytes());
    block[0x104..0x108].copy_from_slice(&second.to_le_bytes());
    block[0x108..0x10c].copy_from_slice(&third.to_le_bytes());
}

/// Compares the floats at offset 0xc of two blocks: the block with
/// the larger float sorts first.
pub fn compare_float_at_offset_c(left: &[u8], right: &[u8]) -> i32 {
    let x = f32::from_le_bytes([left[0xc], left[0xd], left[0xe], left[0xf]]);
    let y = f32::from_le_bytes([right[0xc], right[0xd], right[0xe], right[0xf]]);
    if x > y {
        return -1;
    }
    if x < y {
        return 1;
    }
    0
}

/// Rewrites a two-byte code at offsets 0xc and 0xd when it matches a
/// specific pair.
pub fn patch_data_code(block: &mut [u8]) {
    if block[0xc] == 0x14 && block[0xd] == 2 {
        block[0xc] = 0x1d;
        block[0xd] = 0;
    }
}

/// Updates state flags in a data block based on its state byte.
pub fn update_state_flags(block: &mut [u8]) {
    let read_flags = |block: &[u8]| u16::from_le_bytes([block[0x10], block[0x11]]);
    if block[0x0c] == 0x13 {
        let value = block[0x0d];
        let mask: u16 = 0x0400;
        block[0x0c] = value;
        block[0x0d] = 0;
        let flags = read_flags(block) | mask;
        block[0x10..0x12].copy_from_slice(&flags.to_le_bytes());
    }
    let state = block[0x0c];
    if state == 0x18 || state == 0x1f {
        let mask8: u8 = 8;
        if read_flags(block) & (mask8 as u16) != 0 {
            let mask: u16 = 0xfff7;
            block[0x0d] = 4;
            let flags = read_flags(block) & mask;
            block[0x10..0x12].copy_from_slice(&flags.to_le_bytes());
        }
        if read_flags(block) & 0x10 != 0 {
            let mask: u16 = 0xffef;
            block[0x0d] = 6;
            let flags = read_flags(block) & mask;
            block[0x10..0x12].copy_from_slice(&flags.to_le_bytes());
        }
        if read_flags(block) & 0x20 != 0 {
            block[0x0d] = mask8;
            let flags = read_flags(block) & 0xffdf;
            block[0x10..0x12].copy_from_slice(&flags.to_le_bytes());
        }
    }
}

/// Checks a flag word inside a pointed-to block: reads the integer at
/// offset 0x7c, then the integer at offset 0x20 of that target.
pub fn pointed_flag_check(outer: &[u8], target: &[u8]) -> i32 {
    let _ = outer;
    if i32::from_le_bytes([target[0x20], target[0x21], target[0x22], target[0x23]]) != 2 {
        0
    } else {
        256
    }
}

/// A pair of bitmask arrays plus an enable byte.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BitMaskFlags {
    pub enabled: u8,
    pub masks: [u32; 32],
}

impl BitMaskFlags {
    /// Sets mask bits crosswise between two bitsets.
    pub fn set_bitmask_flags(&mut self, a: i32, b: i32) {
        if a == 0 && b == 0 {
            self.enabled = 1;
            return;
        }
        for i in 0..32 {
            if a & (1i32 << i) != 0 {
                self.masks[i] |= b as u32;
            }
            if b & (1i32 << i) != 0 {
                self.masks[i] |= a as u32;
            }
        }
    }
    /// Clears mask bits crosswise between two bitsets.
    pub fn clear_flags(&mut self, a: i32, b: i32) {
        if a == 0 && b == 0 {
            self.enabled = 0;
            return;
        }
        for i in 0..32 {
            if a & (1i32 << i) != 0 {
                self.masks[i] &= !(b as u32);
            }
            if b & (1i32 << i) != 0 {
                self.masks[i] &= !(a as u32);
            }
        }
    }
}

/// Moves each referenced byte into the low byte of its entry and
/// zeroes the referenced byte.
pub fn clear_referenced_bytes(items: &mut [u32], base: &mut [u8]) {
    for i in 0..items.len() {
        let entry = items[i];
        let target_index = (entry >> 8) as usize;
        let value = base[target_index];
        items[i] = (entry & !0xff) | (value as u32);
        base[target_index] = 0;
    }
}

/// Scatters the low byte of each entry to the position given by its
/// shifted value.
pub fn scatter_bytes(items: &[u32], dest: &mut [u8]) {
    for &v in items {
        let b = v as u8;
        dest[(v >> 8) as usize] = b;
    }
}

/// Computes sign masks for a four-vector against zero and packs them
/// with flag bits.
pub fn sign_mask(vector: &[f32; 4], flags: u32) -> u32 {
    let mut signs: u32 = 0;
    for (i, lane) in vector.iter().enumerate() {
        if *lane < 0.0 {
            signs |= 1 << i;
        }
    }
    ((signs & 7) << 4) | ((flags >> 28) & 8)
}

/// Sets components of two vectors to one and derives two flag bytes
/// from their sign masks.
pub fn axis_flag_bytes(
    first: &mut [f32; 4],
    second: &mut [f32; 4],
    index_first: i32,
    index_second: i32,
    out: &mut [u8; 2],
) {
    first[index_first as usize] = 1.0;
    second[index_second as usize] = 1.0;
    let mask_first = sign_mask_of(first);
    let mask_second = sign_mask_of(second);
    out[0] = (((mask_first | 0xf8) << 4) | index_first as u32) as u8;
    out[1] = (((( !mask_second) & 7) << 4) + index_second as u32) as u8;
}

fn sign_mask_of(vector: &[f32; 4]) -> u32 {
    let mut signs: u32 = 0;
    for (i, lane) in vector.iter().enumerate() {
        if *lane < 0.0 {
            signs |= 1 << i;
        }
    }
    signs
}

/// A linked list node in an arena.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ListNode {
    pub key: i32,
    pub value: i16,
    pub next: Option<usize>,
}

/// A link in a search list pointing at a node.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SearchLink {
    pub node: Option<usize>,
    pub next: Option<usize>,
}

/// Searches a linked list of links for a key, returning the node's
/// value or zero.
pub fn search_linked_list(links: &[SearchLink], nodes: &[ListNode], head: usize, key: i32) -> i16 {
    let mut link = Some(head);
    while let Some(current) = link {
        let node_index = match links[current].node {
            Some(v) => v,
            None => break,
        };
        let node = &nodes[node_index];
        if node.key == key {
            return node.value;
        }
        link = links[current].next;
    }
    0
}

/// A hash map node in an arena.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HashNode {
    pub key: u32,
    pub entry: usize,
    pub next: Option<usize>,
}

/// A bucketed hash map with 1001 buckets keyed by a shifted hash.
#[derive(Clone, Debug)]
pub struct BucketHashMap {
    pub buckets: [Option<usize>; 1001],
    pub nodes: Vec<HashNode>,
    pub item_count: u32,
}

impl Default for BucketHashMap {
    fn default() -> Self {
        Self {
            buckets: [None; 1001],
            nodes: Vec::new(),
            item_count: 0,
        }
    }
}

impl BucketHashMap {
    /// Inserts an entry at the head of its bucket.
    pub fn insert(&mut self, key: u32, entry: usize) {
        let bucket = ((key >> 4) % 1001) as usize;
        let node = HashNode {
            key,
            entry,
            next: self.buckets[bucket],
        };
        self.nodes.push(node);
        self.buckets[bucket] = Some(self.nodes.len() - 1);
        self.item_count += 1;
    }
}

/// An iterator state over a bucketed map with 713 buckets.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MapIterator {
    pub item: Option<usize>,
    pub bucket: u32,
}

/// A map item in an arena holding a value and a next pointer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ArenaMapItem {
    pub value: usize,
    pub next: Option<usize>,
}

/// Advances a map iterator, returning whether an item remains and
/// writing the current value out first when present.
pub fn map_get_next(
    buckets: &[Option<usize>; 713],
    items: &[ArenaMapItem],
    iter: &mut MapIterator,
    out_value: &mut usize,
) -> bool {
    if let Some(item_index) = iter.item {
        *out_value = items[item_index].value;
        iter.item = items[item_index].next;
        if iter.item.is_none() {
            loop {
                iter.bucket += 1;
                if iter.bucket >= 713 {
                    break;
                }
                if buckets[iter.bucket as usize].is_some() {
                    iter.item = buckets[iter.bucket as usize];
                    break;
                }
            }
        }
    }
    iter.item.is_some()
}

/// A chain node with a kind field and a next pointer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ChainNode {
    pub kind: i32,
    pub next: Option<usize>,
}

/// Walks a chain while nodes are of the high kind, returning the last
/// such node.
pub fn find_chain_head(nodes: &[ChainNode], start: Option<usize>) -> Option<usize> {
    let mut p = start?;
    let mut n = nodes[p].next?;
    if nodes[n].kind < 0x17 {
        return Some(p);
    }
    loop {
        p = n;
        n = nodes[p].next?;
        if nodes[n].kind < 0x17 {
            break;
        }
    }
    Some(p)
}

/// A pair node whose entries encode their partner by XOR.
#[derive(Clone, Debug, Default)]
pub struct PairNode {
    pub entries: Vec<PairEntry>,
}

/// One XOR-linked pair entry.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PairEntry {
    pub link0: usize,
    pub link1: usize,
    pub agent: usize,
}

/// Finds the entry linking two nodes and returns its agent.
pub fn find_shared_entry_value(nodes: &[PairNode], ids: &[usize], a: usize, b: usize) -> usize {
    let pair = [a, b];
    for i in 0..2 {
        let itself = &nodes[pair[i]];
        let other = pair[1 - i];
        for entry in &itself.entries {
            if entry.link1 ^ entry.link0 ^ ids[pair[i]] == ids[other] {
                return entry.agent;
            }
        }
    }
    0
}

/// Initializes pointed-to entries: for each entry pointer, writes one
/// at an offset of twelve words and zero four words later.
pub fn init_array_entries(entries: &mut [&mut [u8]], count: i32) {
    let mut i = 0i32;
    if count > 0 {
        loop {
            let entry = &mut entries[i as usize];
            entry[48..52].copy_from_slice(&1i32.to_le_bytes());
            entry[64..68].copy_from_slice(&0i32.to_le_bytes());
            i += 1;
            if i >= count {
                break;
            }
        }
    }
}

/// Resets entries in a table whose base array and count live in a
/// holder block.
pub fn reset_table_entries(base: &mut [u8], entries_base: usize, count: i32) {
    for i in 0..count {
        let offset = entries_base + (i as usize) * 4;
        base[offset..offset + 4].copy_from_slice(&1u32.to_le_bytes());
    }
    base[0x24] = 0;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn block_cases() {
        let mut block = [0u8; 0x120];
        write_int_and_byte(&mut block, 0x11223344, 0x55);
        assert_eq!(block[4], 0x44);
        assert_eq!(block[8], 0x55);
        block[0x26] = 0x34;
        block[0x27] = 0x12;
        assert_eq!(read_ushort_at_26(&block), 0x1234);
        set_byte_at_21(&mut block);
        assert_eq!(block[0x21], 1);
        set_two_bytes(&mut block, 9);
        assert_eq!(block[0x1c], 9);
        assert_eq!(block[0x64], 9);
        set_flag_and_int(&mut block, -3);
        assert_eq!(block[5], 1);
        assert_eq!(i32::from_le_bytes(block[0x58..0x5c].try_into().unwrap()), -3);
        let mut block2 = [0u8; 0x20];
        block2[0xc] = 0x14;
        block2[0xd] = 2;
        patch_data_code(&mut block2);
        assert_eq!(block2[0xc], 0x1d);
        let mut flags = BitMaskFlags::default();
        flags.set_bitmask_flags(1, 2);
        assert_eq!(flags.masks[0], 2);
        assert_eq!(flags.masks[1], 1);
        flags.clear_flags(1, 2);
        assert_eq!(flags.masks[0], 0);
        let mut items = [0x0305u32, 0x0107];
        let mut base = [0u8; 16];
        base[3] = 0xaa;
        base[1] = 0xbb;
        clear_referenced_bytes(&mut items, &mut base);
        assert_eq!(items[0], 0x0300 | 0xaa);
        assert_eq!(base[3], 0);
        let mut dest = [0u8; 16];
        scatter_bytes(&[0x0305], &mut dest);
        assert_eq!(dest[3], 5);
        assert_eq!(sign_mask(&[-1.0, 2.0, -3.0, -4.0], 0x8000_0000), (0b101 << 4) | 8);
    }

    #[test]
    fn list_cases() {
        let nodes = [
            ListNode { key: 5, value: 50, next: None },
            ListNode { key: 7, value: 70, next: None },
        ];
        let links = [
            SearchLink { node: Some(0), next: Some(1) },
            SearchLink { node: Some(1), next: None },
        ];
        assert_eq!(search_linked_list(&links, &nodes, 0, 7), 70);
        assert_eq!(search_linked_list(&links, &nodes, 0, 9), 0);
        let mut map = BucketHashMap::default();
        map.insert(0x1234, 99);
        assert_eq!(map.item_count, 1);
        let bucket = ((0x1234u32 >> 4) % 1001) as usize;
        assert_eq!(map.nodes[map.buckets[bucket].unwrap()].entry, 99);
        let mut flat_entries: Vec<&mut [u8]> = Vec::new();
        let mut storage = vec![0u8; 256];
        {
            let (first, second) = storage.split_at_mut(128);
            flat_entries.push(first);
            flat_entries.push(second);
        }
        init_array_entries(&mut flat_entries, 2);
        assert_eq!(flat_entries[0][48], 1);
        assert_eq!(flat_entries[1][48], 1);
    }
}
