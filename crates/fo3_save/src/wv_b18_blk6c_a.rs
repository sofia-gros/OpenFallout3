//! Small self-contained bodies from the 0x6c0000 staging
//! block: flag updates, field assignments, table lookups,
//! comparisons and guarded forwards. Unlanded callees and
//! globals are reached through seam closures or modelled
//! state; evaluation order, constants and early returns match
//! the original bodies element for element.

/// Compares two bytes for equality, returning 1 or 0.
pub fn bytes_equal(first: u8, second: u8) -> i32 {
    (first == second) as i32
}

/// Updates the shared mode flags: bit 0 is cleared and bit 1
/// is set.
pub fn set_mode_flag_bit1(flags: &mut u32) {
    *flags = (*flags & !1u32) | 2u32;
}

/// Updates the shared mode flags the other way: bit 1 is
/// cleared and bit 0 is set, then the stored object is passed
/// to the follow-up call when one is stored.
pub fn set_mode_flag_bit0_and_notify(
    flags: &mut u32,
    stored_object: usize,
    notify: &mut dyn FnMut(usize),
) {
    *flags = (*flags & !2u32) | 1;
    if stored_object != 0 {
        notify(stored_object);
    }
}

/// Stores a byte and an integer into an item's two fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ByteIntItem {
    pub leading: i32,
    pub byte_field: u8,
    pub int_field: i32,
}

pub fn set_item_byte_and_int(item: &mut ByteIntItem, byte_value: u8, int_value: i32) {
    item.byte_field = byte_value;
    item.int_field = int_value;
}

/// Reads the integer behind an optional pointer field: the
/// pointed-to value, or 0 when the field is empty.
pub fn deref_optional_int(field: Option<&i32>) -> i32 {
    match field {
        Some(value) => *value,
        None => 0,
    }
}

/// Reads the pointer behind an optional reference field: the
/// pointed-to pointer, or 0 when the field is empty.
pub fn deref_optional_pointer(field: Option<&usize>) -> usize {
    match field {
        Some(value) => *value,
        None => 0,
    }
}

/// Reads the item of the node a handle points at, or 0 when
/// the handle has no node.
pub fn handle_node_item(node_item: Option<usize>) -> usize {
    match node_item {
        Some(item) => item,
        None => 0,
    }
}

/// A record table entry holding a single byte value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ByteRecord {
    pub value: u8,
}

/// Returns the indexed record's byte value plus one.
pub fn record_value_plus_one(records: &[ByteRecord], index: u32) -> u32 {
    records[index as usize].value as u32 + 1
}

/// Hash bucket for a byte key: the key modulo the bucket
/// count.
pub fn byte_key_bucket(key: u8, bucket_count: u32) -> u32 {
    key as u32 % bucket_count
}

/// Hash bucket for an integer key: the key modulo the entry
/// count. The second argument is unused.
pub fn int_key_bucket(key: u32, _unused: u32, entry_count: u32) -> u32 {
    key % entry_count
}

/// Sets a flag field to 1 unless the call is a skip call or
/// the object is absent.
pub fn set_flag_field_unless_skip(present: bool, field: &mut i32, skip: bool) {
    if !skip && present {
        *field = 1;
    }
}

/// Lazy readiness: an already-ready object reports true at
/// once; otherwise the initialise step runs and the readiness
/// flag is reported as it stands afterwards.
pub fn ensure_ready(ready: &mut bool, initialise: &mut dyn FnMut(&mut bool)) -> bool {
    if *ready {
        return true;
    }
    initialise(ready);
    *ready
}

/// Frees an entry through the heap seam after clearing its
/// value field.
pub fn clear_entry_value_and_free(entry_value: &mut usize, free: &mut dyn FnMut()) {
    *entry_value = 0;
    free();
}

/// Allocates a 24-byte block through the heap seam and
/// returns it.
pub fn allocate_24_byte_block(allocate: &mut dyn FnMut(u32) -> usize) -> usize {
    allocate(24)
}

/// Looks up a form by identifier through the seam and hands
/// it to the dispatch step.
pub fn dispatch_idle_by_id(id: u32, look_up: &mut dyn FnMut(u32) -> usize, dispatch: &mut dyn FnMut(usize)) {
    dispatch(look_up(id));
}

/// Calls the section writer twice, in order: first with the
/// section pair (0, 12), then with (1000, 1001), both with the
/// same value.
pub fn write_two_sections(value: i32, write_section: &mut dyn FnMut(i32, i32, i32)) {
    write_section(0, 0xc, value);
    write_section(1000, 1001, value);
}

/// Forwards an object's stored value to the manager seam.
pub fn forward_value_to_manager(value: i32, manager_call: &mut dyn FnMut(i32)) {
    manager_call(value);
}

/// Asks the manager seam about an object's stored value and
/// returns its answer.
pub fn query_manager_with_value(value: i32, manager_query: &mut dyn FnMut(i32) -> i32) -> i32 {
    manager_query(value)
}

/// Converts the inner call's integer result to a byte
/// boolean: nonzero becomes nonzero.
pub fn inner_result_as_byte_bool(value: i32, inner_call: &mut dyn FnMut(i32) -> i32) -> i8 {
    (inner_call(value) != 0) as i8
}

/// Material index lookup: materials 1 through 31 read the
/// index table at their own index; anything else yields 0.
pub fn material_index(table: &[i32], material: i32) -> i32 {
    if (material.wrapping_sub(1) as u32) <= 30 {
        return table[material as usize];
    }
    0
}

/// Count comparison: -1 when the first count is greater, 1
/// when it is smaller (as a boolean 0/1 in the original's
/// second comparison), 0 when equal — the original returns
/// the boolean of the less-than test in the second step.
pub fn compare_counts(first_count: u16, second_count: u16) -> i32 {
    if first_count > second_count {
        return -1;
    }
    (first_count < second_count) as i32
}

/// A three-part totalled entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TotalledEntry {
    pub first: u32,
    pub second: u32,
    pub third: u32,
}

impl TotalledEntry {
    pub fn total(&self) -> u32 {
        self.third + self.second + self.first
    }
}

/// Total comparison: -1 when the first total is greater, 1
/// when it is smaller, 0 when equal.
pub fn compare_totals(first: &TotalledEntry, second: &TotalledEntry) -> i32 {
    let a = first.total();
    let b = second.total();
    if a > b {
        return -1;
    }
    if a < b {
        1
    } else {
        0
    }
}

/// Cached table lookup: the primary table's entry is used
/// unless it is zero, in which case the fallback table's
/// entry at the same index is used.
pub fn cached_table_lookup(primary: &[i32], fallback: &[usize], index: i32) -> usize {
    let result = primary[index as usize];
    if result == 0 {
        return fallback[index as usize];
    }
    result as usize
}

/// Stores three values into a target's last three fields, in
/// argument order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TripleFieldTarget {
    pub first: i32,
    pub second: i32,
    pub third: i32,
    pub fourth: i32,
}

pub fn set_target_triple(target: &mut TripleFieldTarget, value2: i32, value3: i32, value4: i32) {
    target.second = value2;
    target.third = value3;
    target.fourth = value4;
}

/// Sanitises a text buffer in place: bytes with the high bit
/// set become spaces; control and punctuation bytes from the
/// forbidden set become spaces, except the double quote,
/// which becomes a single quote.
pub fn sanitise_text(text: &mut [u8]) {
    for byte in text.iter_mut() {
        if *byte >= 0x80 {
            *byte = b' ';
        } else if matches!(
            *byte,
            b'\t' | b'\\' | b'/' | b':' | b'*' | b'<' | b'>' | b'?' | b'|' | b'"'
        ) {
            *byte = if *byte == b'"' { b'\'' } else { b' ' };
        }
    }
}

/// Form classification: a form of type 65 is reported through
/// the first output, a form of type 57 through the second;
/// the call reports whether either matched.
pub fn classify_form_by_type(
    form_type: Option<u8>,
    form: usize,
    type65_out: &mut usize,
    type57_out: &mut usize,
) -> bool {
    if let Some(form_type) = form_type {
        if form_type == 65 {
            *type65_out = form;
            return true;
        }
        if form_type == 57 {
            *type57_out = form;
            return true;
        }
    }
    false
}

/// Form-kind size query: a reference form with flag bits 1 or
/// 2 set yields 0x1c; every other combination yields 0. A cell
/// form takes the empty middle branch and also yields 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormKind {
    Reference,
    Cell,
    Other,
}

pub fn form_kind_size(kind: FormKind, flags: u32) -> i16 {
    match kind {
        FormKind::Reference => {
            if flags & 6 != 0 {
                return 0x1c;
            }
        }
        FormKind::Cell => {}
        FormKind::Other => {}
    }
    0
}

/// A cursor over a byte buffer: reading copies bytes from the
/// cursor and advances it past them.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BufferCursor {
    pub data: Vec<u8>,
    pub position: usize,
}

pub fn read_from_cursor(cursor: &mut BufferCursor, output: &mut [u8]) {
    let count = output.len();
    output.copy_from_slice(&cursor.data[cursor.position..cursor.position + count]);
    cursor.position += count;
}

/// Frees every stored value through the heap seam, in index
/// order up to the count; afterwards, when a values array is
/// present, the count is reset to zero.
pub fn free_array_values(
    values: &[usize],
    count: u32,
    has_values: bool,
    count_out: &mut u32,
    free: &mut dyn FnMut(usize),
) {
    for index in 0..count {
        free(values[index as usize]);
    }
    if has_values {
        *count_out = 0;
    }
}

/// Clears an array holder: its buffer is freed through the
/// heap seam, then its three trailing fields are zeroed in
/// order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ArrayHolder {
    pub leading: i32,
    pub buffer: usize,
    pub second: i32,
    pub third: i32,
    pub fourth: i32,
}

pub fn clear_array_holder(holder: &mut ArrayHolder, free: &mut dyn FnMut(usize)) {
    free(holder.buffer);
    holder.buffer = 0;
    holder.second = 0;
    holder.third = 0;
}

/// Deletes the stored logger object through the seam and
/// clears the stored pointer.
pub fn delete_stored_logger(stored: &mut usize, delete: &mut dyn FnMut(usize)) {
    delete(*stored);
    *stored = 0;
}

/// Slot table read: the entry at the index masked to six
/// bits is returned.
pub fn slot_table_entry(table: &[usize], index: u8) -> usize {
    table[(index & 0x3f) as usize]
}

/// A probe that always fails: it zeroes a 260-byte scratch
/// buffer and returns false whatever the value.
pub fn probe_always_fails(_value: i32) -> bool {
    let mut buffer = [0u8; 260];
    for byte in buffer.iter_mut() {
        *byte = 0;
    }
    let _ = buffer;
    false
}

/// Clears a global byte flag, then returns the follow-up
/// call's result.
pub fn clear_flag_and_follow_up(flag: &mut u8, follow_up: &mut dyn FnMut() -> i32) -> i32 {
    *flag = 0;
    follow_up()
}

/// Serialise callback: the callback seam is invoked with both
/// arguments and the stored name token, and the call always
/// reports success.
pub fn serialise_callback(
    first: usize,
    second: usize,
    name_token: usize,
    callback: &mut dyn FnMut(usize, usize, usize),
) -> bool {
    callback(first, second, name_token);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_and_buckets_match() {
        let mut flags = 0b1111u32;
        set_mode_flag_bit1(&mut flags);
        assert_eq!(flags, 0b1110);
        let mut flags = 0b1111u32;
        let mut notified = 0;
        set_mode_flag_bit0_and_notify(&mut flags, 5, &mut |v| notified = v);
        assert_eq!(flags, 0b1101);
        assert_eq!(notified, 5);
        assert_eq!(byte_key_bucket(10, 3), 1);
        assert_eq!(int_key_bucket(10, 0, 4), 2);
        assert_eq!(material_index(&[0, 7, 8], 2), 8);
        assert_eq!(material_index(&[0, 7, 8], 0), 0);
        assert_eq!(material_index(&[0, 7, 8], 32), 0);
    }

    #[test]
    fn comparisons_match() {
        assert_eq!(compare_counts(3, 2), -1);
        assert_eq!(compare_counts(2, 3), 1);
        assert_eq!(compare_counts(2, 2), 0);
        let a = TotalledEntry { first: 1, second: 2, third: 3 };
        let b = TotalledEntry { first: 0, second: 2, third: 3 };
        assert_eq!(compare_totals(&a, &b), -1);
        assert_eq!(compare_totals(&b, &a), 1);
        assert_eq!(compare_totals(&a, &a), 0);
    }

    #[test]
    fn text_and_forms_match() {
        let mut text = b"a\tb\"c\x80d".to_vec();
        sanitise_text(&mut text);
        assert_eq!(&text, b"a b'c d");
        let (mut o65, mut o57) = (0, 0);
        assert!(classify_form_by_type(Some(57), 9, &mut o65, &mut o57));
        assert_eq!((o65, o57), (0, 9));
        assert_eq!(form_kind_size(FormKind::Reference, 2), 0x1c);
        assert_eq!(form_kind_size(FormKind::Reference, 1), 0);
        assert_eq!(form_kind_size(FormKind::Cell, 6), 0);
    }

    #[test]
    fn cursor_and_arrays_match() {
        let mut cursor = BufferCursor { data: vec![1, 2, 3, 4], position: 1 };
        let mut out = [0u8; 2];
        read_from_cursor(&mut cursor, &mut out);
        assert_eq!(out, [2, 3]);
        assert_eq!(cursor.position, 3);
        let mut freed = Vec::new();
        let mut count_out = 99;
        free_array_values(&[10, 20], 2, true, &mut count_out, &mut |v| freed.push(v));
        assert_eq!(freed, vec![10, 20]);
        assert_eq!(count_out, 0);
    }
}
