//! Wave-2 blocker callees, part B: smaller bodies drafted from their canon
//! bodies. Calls into functions that are not themselves drafted here are
//! seams; each drafted body keeps the canon order of evaluation, stores
//! and calls exactly.

use crate::wave2_callees_a::ChunkStreamState;

/// Remap a form id's top byte through the owning file.
///
/// Trace: read the id; only when it is zero or greater than 0x7ff, and a
/// file is present, look up the master file at index (id >> 24) + 1: when
/// found, the id becomes (master index << 24) | (id & 0xffffff); when not
/// found, the id becomes (file index << 24) | (id & 0xffffff), re-reading
/// the id for the low bits.
pub fn remap_form_id(
    form_id: &mut u32,
    file: Option<*mut u8>,
    master_at: impl Fn(*mut u8, u32) -> *mut u8,
    file_index: impl Fn(*mut u8) -> u8,
) {
    let id = *form_id;
    if id == 0 || id > 0x7ff {
        if let Some(file) = file {
            let master = master_at(file, (id >> 24) + 1);
            if !master.is_null() {
                *form_id = ((file_index(master) as u32) << 24) | (*form_id & 0x00ff_ffff);
            } else {
                *form_id = ((file_index(file) as u32) << 24) | (*form_id & 0x00ff_ffff);
            }
        }
    }
}

/// A stream state for the masked-field loader: the flag byte lives at
/// offset 0x17.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct LoaderStreamState {
    _pad_00: [u8; 0x17],
    pub flags: u8,
}

impl Default for LoaderStreamState {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

/// Owner of the masked-field loader: a virtual table word and the masked
/// word at offset 8.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct MaskedFieldOwner {
    pub virtual_table: *const u8,
    pub unk_04: i32,
    pub masked_word: u32,
}

impl Default for MaskedFieldOwner {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl MaskedFieldOwner {
    /// Load a word from the stream into the masked field.
    ///
    /// Trace: only when the stream flag byte's bit 0 is set, read a word
    /// (starting from zero) from the stream; then keep the field bits
    /// outside a mask and take the loaded bits inside it: the mask is
    /// 0x912860 when the virtual predicate (slot 15) is true, and
    /// 0x40000c20 when it is false.
    pub fn load_masked_field(
        &mut self,
        stream: &LoaderStreamState,
        read_word: impl FnMut(&mut u32),
        virtual_predicate: impl Fn(&MaskedFieldOwner) -> bool,
    ) {
        if stream.flags & 1 != 0 {
            let mut value: u32 = 0;
            let mut read_word = read_word;
            read_word(&mut value);
            if virtual_predicate(self) {
                self.masked_word = (self.masked_word & !0x0091_2860u32) | (value & 0x0091_2860u32);
            } else {
                self.masked_word = (self.masked_word & !0x4000_0c20u32) | (value & 0x4000_0c20u32);
            }
        }
    }
}

/// The sub-object used by the equality preparation body, at offset 4 of
/// its owner block (the block is 0x98 bytes in total).
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct EqualitySubState {
    pub bytes: [u8; 0x94],
}

impl Default for EqualitySubState {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

/// Compare two owners through prepared sub-objects.
///
/// Trace: a null other pointer returns true at once. Otherwise two owner
/// blocks are prepared: the first block's sub-object is initialised from
/// this owner, the second's from the other owner, and the result is the
/// sub-object comparison of the first against the second.
pub fn prepared_equality(
    owner: *const u8,
    other: *const u8,
    initialise: impl Fn(&mut EqualitySubState, *const u8),
    equals: impl Fn(&EqualitySubState, &EqualitySubState) -> bool,
) -> bool {
    if other.is_null() {
        return true;
    }
    let mut first = EqualitySubState::default();
    let mut second = EqualitySubState::default();
    initialise(&mut first, owner);
    initialise(&mut second, other);
    equals(&first, &second)
}

/// A list node with an item word and a next pointer.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct SimpleListNode {
    pub item: *mut u8,
    pub next: *mut SimpleListNode,
}

impl Default for SimpleListNode {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

/// Whether the list node is empty: 1 when it has neither a next node nor
/// an item, 0 otherwise.
pub fn list_node_is_empty(node: &SimpleListNode) -> i32 {
    if node.next.is_null() && node.item.is_null() {
        1
    } else {
        0
    }
}

/// Get the item at an index in the list.
///
/// Trace: walk from the head with a counter starting at zero; at each
/// node, first return null when the node is a tail with no item, then
/// return the item when the counter equals the index, otherwise advance
/// and increment. A null node ends the walk with null.
pub fn list_item_at(head: *const SimpleListNode, index: u32) -> *mut u8 {
    unsafe {
        let mut i: u32 = 0;
        let mut current = head;
        while !current.is_null() {
            if (*current).next.is_null() && (*current).item.is_null() {
                return std::ptr::null_mut();
            }
            if i == index {
                return (*current).item;
            }
            current = (*current).next;
            i += 1;
        }
        std::ptr::null_mut()
    }
}

/// Forward two arguments to the inner worker, passing the address of the
/// second argument as the output pointer and zero as the last argument.
pub fn forward_with_output_pointer(
    a: i32,
    mut b: i32,
    inner: impl FnMut(i32, i32, &mut i32, i32) -> i32,
) -> i32 {
    let mut inner = inner;
    inner(a, b, &mut b, 0)
}

/// A stream state for the conditional writer: the flag byte lives at
/// offset 0x17.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct WriterStreamState {
    _pad_00: [u8; 0x17],
    pub flags: u8,
}

impl Default for WriterStreamState {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

/// Owner of the conditional writer: the written value is at offset 8.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ConditionalWriterOwner {
    pub unk_00: i32,
    pub unk_04: i32,
    pub value: u32,
}

impl Default for ConditionalWriterOwner {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl ConditionalWriterOwner {
    /// Write the value to the stream when the stream's flag bit 0 is set:
    /// the write receives the value's address, a size of 4 and a mode of
    /// zero. Otherwise nothing happens.
    pub fn write_value_if_flagged(
        &self,
        stream: &WriterStreamState,
        write: impl FnMut(&u32, u32, i32),
    ) {
        if stream.flags & 1 != 0 {
            let mut write = write;
            write(&self.value, 4, 0);
        }
    }
}

/// Run the per-index step exactly twelve times, for indices 0 through 11:
/// a do-while whose remaining counter starts at 12 and is decremented
/// after each step until it reaches zero.
pub fn run_twelve_steps(step: impl FnMut(u32)) {
    let mut step = step;
    let mut i: u32 = 0;
    let mut remaining: u32 = 12;
    loop {
        step(i);
        i += 1;
        remaining -= 1;
        if remaining == 0 {
            break;
        }
    }
}

/// An owner with a flags word at offset 8.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct FlagWordOwner {
    pub word_00: i32,
    pub word_04: i32,
    pub flags: i32,
}

impl Default for FlagWordOwner {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl FlagWordOwner {
    /// Set or clear flag bit 3 (value 8): set when the argument is true,
    /// cleared when it is false. Other bits are preserved.
    pub fn set_flag_bit3(&mut self, enable: bool) {
        if enable {
            self.flags |= 8;
        } else {
            self.flags &= !8;
        }
    }
}

/// Map a flags word to a result code: 4 when bit 0 is set, 0 otherwise.
pub fn flag_bit_to_code(flags: u32) -> i32 {
    let mut result: i32 = 0;
    if flags & 1 != 0 {
        result = 4;
    }
    result
}

/// A version context: the version byte is at offset 0x80.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct VersionContext {
    _pad_00: [u8; 0x80],
    pub version: u8,
}

impl Default for VersionContext {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

/// Whether the global version context is in the supported range: true
/// when the version is at least 31 and below 90.
pub fn version_in_supported_range(context: &VersionContext) -> bool {
    if context.version >= 31 {
        if context.version < 90 {
            return true;
        }
    }
    false
}

/// The lazy-id owner: the id word is at offset 0x240, and two scratch
/// words are at offsets 0x258 and 0x25c.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct LazyIdOwner {
    _pad_00: [u8; 0x240],
    pub id: u32,
    _pad_244: [u8; 0x14],
    pub scratch_258: i32,
    pub scratch_25c: i32,
}

impl Default for LazyIdOwner {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl LazyIdOwner {
    /// Get the object for this owner's id, creating the id on first use.
    ///
    /// Trace: when the id is zero, run the availability check; when it
    /// fails, return null. Otherwise zero both scratch words and run the
    /// initialisation step. In all cases where the id is (now) nonzero,
    /// return the lookup of the id.
    pub fn get_or_create_id(
        &mut self,
        check_available: impl Fn() -> bool,
        initialise: impl FnMut(),
        lookup: impl Fn(u32) -> *mut u8,
    ) -> *mut u8 {
        if self.id == 0 {
            if !check_available() {
                return std::ptr::null_mut();
            }
            self.scratch_258 = 0;
            self.scratch_25c = 0;
            let mut initialise = initialise;
            initialise();
        }
        lookup(self.id)
    }
}

/// Append a fixed-size record (a word and a short, plus one trailing
/// byte) to the chunk stream.
///
/// Trace: read the pending offset; the record offset is that value; the
/// pending offset grows by 7 and is stored back. The buffer is grown
/// through the manager with the new pending size and becomes the current
/// buffer. At the record offset: store the word argument, store the
/// short constant 1 at offset 4, run the byte-swap step on the record
/// when the stream's byte-swap flag is set, perform the two volatile
/// self-stores (the word at the record start and the short at offset 4
/// are each loaded and stored back), and store the byte argument at
/// offset + 6 in the buffer.
pub fn append_small_record(
    stream: &mut ChunkStreamState,
    word: i32,
    byte: u8,
    grow_buffer: impl FnMut(*mut u8, u32) -> *mut u8,
    byte_swap_record: impl FnMut(*mut u8),
) {
    let next = stream.next_offset;
    let offset = next;
    let new_next = next + 7;
    stream.next_offset = new_next;
    let mut grow_buffer = grow_buffer;
    let base = grow_buffer(stream.buffer, new_next);
    stream.buffer = base;
    unsafe {
        let record = base.add(offset as usize);
        *(record as *mut i32) = word;
        *(record.add(4) as *mut u16) = 1;
        if stream.byte_swap {
            let mut byte_swap_record = byte_swap_record;
            byte_swap_record(record);
        }
        let word_ptr = record as *mut i32;
        let word_value = std::ptr::read_volatile(word_ptr);
        std::ptr::write_volatile(word_ptr, word_value);
        let short_ptr = record.add(4) as *mut u16;
        let short_value = std::ptr::read_volatile(short_ptr);
        std::ptr::write_volatile(short_ptr, short_value);
        *base.add((offset + 6) as usize) = byte;
    }
}

/// Write a data chunk to the chunk stream.
///
/// Trace: the stored size is the size truncated to a short. When the size
/// exceeds 0xffff, first write a marker chunk recursively: type
/// 0x58585858, the full size as its 4-byte data (byte-swapped first when
/// the stream's byte-swap flag is set), and the stored size becomes zero.
/// Then the pending offset is read, the pending offset grows by size + 6,
/// the buffer is grown through the manager to the new pending size and
/// becomes current, and the header is written at the old offset: the type
/// word, then the stored size short, then the byte-swap step on the
/// header when the flag is set, then the two volatile self-stores of the
/// header fields, and finally the data is copied to offset + 6.
#[allow(clippy::too_many_arguments)]
pub fn write_data_chunk(
    stream: &mut ChunkStreamState,
    chunk_type: u32,
    data: *const u8,
    size: u32,
    grow_buffer: &mut impl FnMut(*mut u8, u32) -> *mut u8,
    byte_swap_header: &mut impl FnMut(*mut u8),
) {
    let mut size16 = (size & 0xffff) as u16;
    if size > 0xffff {
        let mut value = size;
        if stream.byte_swap {
            value = value.swap_bytes();
        }
        write_data_chunk(
            stream,
            0x5858_5858,
            &value as *const u32 as *const u8,
            4,
            grow_buffer,
            byte_swap_header,
        );
        size16 = 0;
    }
    let offset = stream.next_offset;
    stream.next_offset = offset + size + 6;
    let new_size = stream.next_offset;
    let base = grow_buffer(stream.buffer, new_size);
    stream.buffer = base;
    unsafe {
        let header = base.add(offset as usize);
        *(header as *mut u32) = chunk_type;
        *(header.add(4) as *mut u16) = size16;
        if stream.byte_swap {
            byte_swap_header(header);
        }
        let type_ptr = header as *mut u32;
        let type_value = std::ptr::read_volatile(type_ptr);
        std::ptr::write_volatile(type_ptr, type_value);
        let size_ptr = header.add(4) as *mut u16;
        let size_value = std::ptr::read_volatile(size_ptr);
        std::ptr::write_volatile(size_ptr, size_value);
        std::ptr::copy_nonoverlapping(data, base.add((offset + 6) as usize), size as usize);
    }
}

/// The push-list owner: two words, the current item at offset 0 and the
/// previous head word at offset 4.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct PushListOwner {
    pub current: *mut u8,
    pub previous: *mut u8,
}

impl Default for PushListOwner {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl PushListOwner {
    /// Push an item onto the list.
    ///
    /// Trace: the item is read from the caller's pointer cell. When it is
    /// non-null and the current word is non-null, an 8-byte node is
    /// allocated: on success its first word becomes the old current word
    /// and its second word is zeroed (on failure the node stays null);
    /// then, unconditionally, the node's second word becomes the old
    /// previous word, the previous word becomes the node, and the item is
    /// re-read from the cell. Finally the current word becomes the item.
    /// (The unconditional second-word store through a possibly null node
    /// matches the canon body; it is only reachable when allocation
    /// succeeded in practice.)
    pub fn push_item(&mut self, item_cell: &*mut u8, allocate: impl Fn(u32) -> *mut u8) {
        let mut item = *item_cell;
        if !item.is_null() {
            if !self.current.is_null() {
                let mut node = allocate(8) as *mut *mut u8;
                if !node.is_null() {
                    unsafe {
                        *node = self.current;
                        *node.add(1) = std::ptr::null_mut();
                    }
                } else {
                    node = std::ptr::null_mut();
                }
                unsafe {
                    *node.add(1) = self.previous;
                }
                self.previous = node as *mut u8;
                item = *item_cell;
            }
            self.current = item;
        }
    }
}

/// Validate a record against expectations.
///
/// Trace: the kind must equal the expected kind, and the global table
/// entry for the kind must equal the expected count, or the result is
/// false. Then every entry up to the count must be non-null. Finally,
/// when an object is present and its status (virtual slot 1) differs
/// from the expected status byte, the status is called a second time
/// and the result is false. Otherwise the result is true.
#[allow(clippy::too_many_arguments)]
pub fn validate_record(
    kind: u32,
    status: u8,
    expected_kind: u32,
    count: u8,
    entries: &[*mut u8],
    object: *mut u8,
    table_count: impl Fn(u32) -> u8,
    object_status: impl Fn(*mut u8) -> u32,
) -> bool {
    if kind != expected_kind {
        return false;
    }
    if table_count(kind) != count {
        return false;
    }
    for i in 0..count as usize {
        if entries[i].is_null() {
            return false;
        }
    }
    if !object.is_null() && object_status(object) != status as u32 {
        object_status(object);
        return false;
    }
    true
}

/// A run-time type node: a name pointer and a base node pointer.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct TypeNode {
    pub name: *const u8,
    pub base: *const TypeNode,
}

impl Default for TypeNode {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

/// Cast an object to a type when its type chain contains the target.
///
/// Trace: a null object returns null. Otherwise walk the object's type
/// chain (obtained through its virtual slot 2) through base links: when
/// a node equals the target, return the object; when the chain ends,
/// return null.
pub fn cast_if_kind_of(
    target: *const TypeNode,
    object: *mut u8,
    object_type: impl Fn(*mut u8) -> *const TypeNode,
) -> *mut u8 {
    if object.is_null() {
        return std::ptr::null_mut();
    }
    let mut node = object_type(object);
    while !node.is_null() {
        if node == target {
            return object;
        }
        node = unsafe { (*node).base };
    }
    std::ptr::null_mut()
}

/// Look up the data pointer for a map node reference.
///
/// Trace: a null reference returns null. Otherwise the node's name is
/// normalised into a 260-byte buffer; when the buffer is non-empty, the
/// map is queried with it: when the query succeeds and yields a node,
/// the result is the node pointer advanced by 0x18; otherwise the
/// result stays null.
pub fn map_data_for_reference(
    reference: *mut u8,
    name_of: impl Fn(*mut u8) -> *const u8,
    normalise: impl Fn(*const u8, &mut [u8; 260]),
    map_lookup: impl Fn(&[u8; 260], &mut *mut u8) -> bool,
) -> *mut u8 {
    let mut result: *mut u8 = std::ptr::null_mut();
    if !reference.is_null() {
        let mut buffer = [0u8; 260];
        normalise(name_of(reference), &mut buffer);
        let mut found: *mut u8 = std::ptr::null_mut();
        if buffer[0] != 0 && map_lookup(&buffer, &mut found) && !found.is_null() {
            result = unsafe { found.add(0x18) };
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static ORDER: AtomicUsize = AtomicUsize::new(0);

    #[test]
    fn remap_only_out_of_range() {
        let mut id = 0x500u32;
        remap_form_id(&mut id, Some(0x10 as *mut u8), |_, _| std::ptr::null_mut(), |_| 3);
        assert_eq!(id, 0x500);
        let mut id2 = 0x800u32;
        remap_form_id(&mut id2, Some(0x10 as *mut u8), |_, _| 0x20 as *mut u8, |f| {
            if f == 0x20 as *mut u8 {
                0xab
            } else {
                1
            }
        });
        assert_eq!(id2, 0xab00_0800);
        let mut id3 = 0x800u32;
        remap_form_id(&mut id3, Some(0x10 as *mut u8), |_, _| std::ptr::null_mut(), |_| 7);
        assert_eq!(id3, 0x0700_0800);
    }

    #[test]
    fn masked_field_load_masks_by_predicate() {
        let mut owner = MaskedFieldOwner::default();
        owner.masked_word = 0xffff_ffff;
        let mut stream = LoaderStreamState::default();
        stream.flags = 1;
        owner.load_masked_field(&stream, |v| *v = 0xffff_ffff, |_| true);
        assert_eq!(owner.masked_word, 0xffff_ffff);
        owner.masked_word = 0;
        owner.load_masked_field(&stream, |v| *v = 0xffff_ffff, |_| false);
        assert_eq!(owner.masked_word, 0x4000_0c20);
        // flag clear: no read
        stream.flags = 0;
        owner.masked_word = 5;
        owner.load_masked_field(
            &stream,
            |_| panic!("must not read"),
            |_| panic!("must not call"),
        );
        assert_eq!(owner.masked_word, 5);
    }

    #[test]
    fn prepared_equality_null_other_is_true() {
        assert!(prepared_equality(0x10 as *const u8, std::ptr::null(), |_, _| {}, |_, _| false));
        let r = prepared_equality(
            0x10 as *const u8,
            0x20 as *const u8,
            |sub, src| sub.bytes[0] = src as u8,
            |a, b| a.bytes[0] + 0x10 == b.bytes[0],
        );
        assert!(r);
    }

    #[test]
    fn list_helpers_follow_trace() {
        let mut n3 = SimpleListNode::default();
        let mut n2 = SimpleListNode { item: 0x22 as *mut u8, next: &mut n3 };
        let mut n1 = SimpleListNode { item: 0x11 as *mut u8, next: &mut n2 };
        assert_eq!(list_node_is_empty(&n3), 1);
        assert_eq!(list_node_is_empty(&n1), 0);
        assert_eq!(list_item_at(&n1, 0), 0x11 as *mut u8);
        assert_eq!(list_item_at(&n1, 1), 0x22 as *mut u8);
        // index 2 reaches the empty tail node: null before the index check
        assert!(list_item_at(&n1, 2).is_null());
    }

    #[test]
    fn forward_passes_b_address_and_zero() {
        let r = forward_with_output_pointer(3, 4, |a, b, out, zero| {
            assert_eq!((a, b, zero), (3, 4, 0));
            *out = 9;
            a + *out
        });
        assert_eq!(r, 12);
    }

    #[test]
    fn conditional_write_only_when_flagged() {
        let mut owner = ConditionalWriterOwner::default();
        owner.value = 0xfeed;
        let mut stream = WriterStreamState::default();
        ORDER.store(0, Ordering::SeqCst);
        owner.write_value_if_flagged(&stream, |v, size, mode| {
            assert_eq!((*v, size, mode), (0xfeed, 4, 0));
            ORDER.fetch_add(1, Ordering::SeqCst);
        });
        assert_eq!(ORDER.load(Ordering::SeqCst), 0);
        stream.flags = 1;
        owner.write_value_if_flagged(&stream, |_, _, _| {
            ORDER.fetch_add(1, Ordering::SeqCst);
        });
        assert_eq!(ORDER.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn twelve_steps_run_in_order() {
        let mut seen = Vec::new();
        run_twelve_steps(|i| seen.push(i));
        assert_eq!(seen, (0..12).collect::<Vec<u32>>());
    }

    #[test]
    fn flag_bit3_and_code() {
        let mut owner = FlagWordOwner::default();
        owner.flags = 0b101;
        owner.set_flag_bit3(true);
        assert_eq!(owner.flags, 0b1101);
        owner.set_flag_bit3(false);
        assert_eq!(owner.flags, 0b101);
        assert_eq!(flag_bit_to_code(0), 0);
        assert_eq!(flag_bit_to_code(1), 4);
        assert_eq!(flag_bit_to_code(2), 0);
    }

    #[test]
    fn version_range_bounds() {
        let mut ctx = VersionContext::default();
        ctx.version = 30;
        assert!(!version_in_supported_range(&ctx));
        ctx.version = 31;
        assert!(version_in_supported_range(&ctx));
        ctx.version = 89;
        assert!(version_in_supported_range(&ctx));
        ctx.version = 90;
        assert!(!version_in_supported_range(&ctx));
    }

    #[test]
    fn lazy_id_paths() {
        let mut owner = LazyIdOwner::default();
        // check fails -> null, no initialise
        let r = owner.get_or_create_id(|| false, || panic!("no init"), |_| 0x99 as *mut u8);
        assert!(r.is_null());
        // check passes -> scratch zeroed, init runs, lookup by (still zero) id
        owner.scratch_258 = 5;
        let r2 = owner.get_or_create_id(|| true, || {}, |id| {
            assert_eq!(id, 0);
            0x88 as *mut u8
        });
        assert_eq!(r2, 0x88 as *mut u8);
        assert_eq!(owner.scratch_258, 0);
        // existing id -> no check
        owner.id = 42;
        let r3 = owner.get_or_create_id(|| panic!("no check"), || {}, |id| id as *mut u8);
        assert_eq!(r3, 42 as *mut u8);
    }

    #[test]
    fn append_small_record_layout() {
        let mut stream = ChunkStreamState::default();
        stream.next_offset = 0;
        let mut backing = [0u8; 64];
        let base = backing.as_mut_ptr();
        append_small_record(
            &mut stream,
            0x1122_3344,
            0x5a,
            |_, size| {
                assert_eq!(size, 7);
                base
            },
            |_| panic!("no swap"),
        );
        assert_eq!(stream.next_offset, 7);
        assert_eq!(&backing[..4], &0x1122_3344i32.to_ne_bytes());
        assert_eq!(&backing[4..6], &1u16.to_ne_bytes());
        assert_eq!(backing[6], 0x5a);
    }

    #[test]
    fn write_data_chunk_small() {
        let mut stream = ChunkStreamState::default();
        let mut backing = [0u8; 64];
        let base = backing.as_mut_ptr();
        let data = [1u8, 2, 3];
        let mut grow = |_: *mut u8, size: u32| {
            assert_eq!(size, 9);
            base
        };
        let mut swap = |_: *mut u8| panic!("no swap");
        write_data_chunk(&mut stream, 0x4444, data.as_ptr(), 3, &mut grow, &mut swap);
        assert_eq!(stream.next_offset, 9);
        assert_eq!(&backing[..4], &0x4444u32.to_ne_bytes());
        assert_eq!(&backing[4..6], &3u16.to_ne_bytes());
        assert_eq!(&backing[6..9], &[1, 2, 3]);
    }

    #[test]
    fn push_item_first_and_second() {
        let mut owner = PushListOwner::default();
        let item1 = 0x11 as *mut u8;
        owner.push_item(&item1, |_| panic!("no alloc for first"));
        assert_eq!(owner.current, item1);
        // second push allocates a node
        let mut node = [0usize; 2];
        let node_ptr = node.as_mut_ptr() as *mut u8;
        let item2 = 0x22 as *mut u8;
        owner.push_item(&item2, |size| {
            assert_eq!(size, 8);
            node_ptr
        });
        assert_eq!(owner.current, item2);
        assert_eq!(owner.previous, node_ptr);
        assert_eq!(node[0], item1 as usize);
        assert_eq!(node[1], 0);
    }

    #[test]
    fn validate_record_paths() {
        let entries = [0x11 as *mut u8, 0x22 as *mut u8];
        assert!(validate_record(5, 3, 5, 2, &entries, std::ptr::null_mut(), |_| 2, |_| 3));
        assert!(!validate_record(5, 3, 6, 2, &entries, std::ptr::null_mut(), |_| 2, |_| 3));
        assert!(!validate_record(5, 3, 5, 2, &entries, std::ptr::null_mut(), |_| 9, |_| 3));
        let bad = [0x11 as *mut u8, std::ptr::null_mut()];
        assert!(!validate_record(5, 3, 5, 2, &bad, std::ptr::null_mut(), |_| 2, |_| 3));
        // status mismatch: status called twice, result false
        ORDER.store(0, Ordering::SeqCst);
        let r = validate_record(5, 3, 5, 2, &entries, 0x33 as *mut u8, |_| 2, |_| {
            ORDER.fetch_add(1, Ordering::SeqCst);
            4
        });
        assert!(!r);
        assert_eq!(ORDER.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn cast_walks_type_chain() {
        let base = TypeNode { name: std::ptr::null(), base: std::ptr::null() };
        let mid = TypeNode { name: std::ptr::null(), base: &base };
        let obj = 0x44 as *mut u8;
        assert_eq!(cast_if_kind_of(&base, obj, |_| &mid), obj);
        assert!(cast_if_kind_of(&mid, std::ptr::null_mut(), |_| &mid).is_null());
        let other = TypeNode { name: std::ptr::null(), base: std::ptr::null() };
        assert!(cast_if_kind_of(&other, obj, |_| &mid).is_null());
    }

    #[test]
    fn map_lookup_offsets_node() {
        let node = 0x100 as *mut u8;
        let r = map_data_for_reference(
            0x55 as *mut u8,
            |_| b"x\0".as_ptr(),
            |_name, buf| buf[0] = b'x',
            |_buf, out| {
                *out = node;
                true
            },
        );
        assert_eq!(r, 0x118 as *mut u8);
        assert!(map_data_for_reference(std::ptr::null_mut(), |_| std::ptr::null(), |_, _| {}, |_, _| true).is_null());
    }
}
