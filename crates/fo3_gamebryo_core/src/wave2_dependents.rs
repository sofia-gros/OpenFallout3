//! Wave-2 dependent rows whose blocker callees were drafted in this wave.
//! Each body is drafted from its canon body; calls to the (now drafted)
//! blocker callees and to any other not-yet-drafted functions are seams,
//! and each body keeps the canon order of evaluation, stores and calls.

/// Set a component string and report success: the component at offset
/// 0x3c of the owner receives the text with a zero reserve argument, and
/// the result is always true.
pub fn set_component_text(
    component: *mut u8,
    text: *const u8,
    set_text: impl FnMut(*mut u8, *const u8, i32),
) -> bool {
    let mut set_text = set_text;
    set_text(component, text, 0);
    true
}

/// Owner word block used by several of these bodies: only the fields each
/// body touches are named.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct BlockOwner {
    pub words: [u32; 32],
}

impl Default for BlockOwner {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

/// Run the chunk record builder, then a member step, then the stream
/// finish step, in that order.
pub fn build_member_finish(
    build_record: impl FnMut(),
    member_step: impl FnMut(),
    finish: impl FnMut(),
) {
    let mut build_record = build_record;
    let mut member_step = member_step;
    let mut finish = finish;
    build_record();
    member_step();
    finish();
}

/// A file header view for the flag-checking loaders: the flag word is the
/// four bytes starting at offset 0x17.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct FileHeaderView {
    _pad_00: [u8; 0x17],
    pub flag_bytes: [u8; 4],
}

impl Default for FileHeaderView {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl FileHeaderView {
    pub fn flags(&self) -> u32 {
        u32::from_ne_bytes(self.flag_bytes)
    }
}

/// Load through the masked-field loader, then set the enabled byte (at
/// offset 0x7d of the owner) when the file's top flag bit is set.
pub fn load_then_enable(
    enabled: &mut bool,
    file: &FileHeaderView,
    load: impl FnMut(),
) {
    let mut load = load;
    load();
    if file.flags() & 0x8000_0000 != 0 {
        *enabled = true;
    }
}

/// Call the reset step with the input, then clear the state byte (at
/// offset 0x7d of the owner) when the input's top flag bit is set. The
/// input flag word is at offset 0x2c of the input.
pub fn reset_then_clear_state(
    state: &mut bool,
    input_flags: u32,
    reset: impl FnMut(),
) {
    let mut reset = reset;
    reset();
    if input_flags & 0x8000_0000 != 0 {
        *state = false;
    }
}

/// Call the reset step with the input, then zero both counter words (at
/// offsets 0x3c and 0x40 of the owner) when the input's top flag bit is
/// set.
pub fn reset_then_zero_counters(
    first: &mut i32,
    second: &mut i32,
    input_flags: u32,
    reset: impl FnMut(),
) {
    let mut reset = reset;
    reset();
    if input_flags & 0x8000_0000 != 0 {
        *first = 0;
        *second = 0;
    }
}

/// A scalar deleting destructor body: run the destructor, then release
/// the object through the manager free when flag bit 0 is set, and return
/// the object.
pub fn scalar_delete_with_manager_free(
    object: *mut u8,
    flags: u8,
    destroy: impl FnMut(*mut u8),
    manager_free: impl FnMut(*mut u8),
) -> *mut u8 {
    let mut destroy = destroy;
    destroy(object);
    if flags & 1 != 0 {
        let mut manager_free = manager_free;
        manager_free(object);
    }
    object
}

/// When a dynamic cast of the form yields a marker object, run the state
/// comparison preparation with the marker; otherwise do nothing.
pub fn compare_when_cast_succeeds(
    form: *mut u8,
    dynamic_cast: impl Fn(*mut u8) -> *mut u8,
    compare: impl FnMut(*mut u8),
) {
    let marker = dynamic_cast(form);
    if !marker.is_null() {
        let mut compare = compare;
        compare(marker);
    }
}

/// Compute a total size: the base code for the flags, plus the component
/// code for the same flags, plus 4 more when flag bit 1 is set. The
/// additions are short (16-bit) additions in this order.
pub fn total_size_code(
    flags: u32,
    base_code: impl Fn(u32) -> u16,
    component_code: impl Fn(u32) -> u16,
) -> u16 {
    let mut result = base_code(flags);
    result = result.wrapping_add(component_code(flags));
    if flags & 2 != 0 {
        result = result.wrapping_add(4);
    }
    result
}

/// Collect flagged items into a result list: when the list is present,
/// for each of the 15 item slots in order, when the item exists and its
/// flag byte (at offset 0x60 of the item) has bit 1 set, push the item
/// (the push receives the address of the local item copy).
pub fn collect_flagged_items(
    items: &[*mut u8; 15],
    list: *mut u8,
    item_flags: impl Fn(*mut u8) -> u8,
    push: impl FnMut(*mut u8, &*mut u8),
) {
    if !list.is_null() {
        let mut push = push;
        for i in 0..15 {
            let item = items[i];
            if !item.is_null() && item_flags(item) & 2 != 0 {
                push(list, &item);
            }
        }
    }
}

/// Apply a record operation to every record of the owner, then call the
/// provider's virtual slot 6 when a provider is present. The record count
/// is the byte at offset 0x0a of the owner; records are 8 bytes each.
pub fn apply_to_all_records(
    records: *mut u8,
    count: u8,
    argument: *mut u8,
    provider: *mut u8,
    apply_record: impl FnMut(*mut u8, *mut u8),
    provider_slot6: impl FnMut(*mut u8, *mut u8),
) {
    let mut apply_record = apply_record;
    for i in 0..count as usize {
        apply_record(unsafe { records.add(i * 8) }, argument);
    }
    if !provider.is_null() {
        let mut provider_slot6 = provider_slot6;
        provider_slot6(provider, argument);
    }
}

/// The value record compared by the difference check: id at 0, a double
/// at 8, a flag byte at 0x10, and the member sub-object at 0x18.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct DifferenceValue {
    pub id: i32,
    pub unk_04: i32,
    pub value: f64,
    pub flag: u8,
    _pad_11: [u8; 3],
    pub unk_14: i32,
    pub member: [u8; 8],
}

impl Default for DifferenceValue {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

/// Whether two value records differ, in canon evaluation order: a null
/// other means no difference (true is returned by this body — it reports
/// "stop" — matching the canon returns); flag, id and value mismatches
/// each report a difference at once; otherwise the member comparison
/// decides: a nonzero member result means no difference, zero means a
/// difference.
pub fn value_differs(
    value: &DifferenceValue,
    other: *const DifferenceValue,
    member_differs: impl Fn(&[u8; 8], &[u8; 8]) -> u8,
) -> bool {
    if other.is_null() {
        return true;
    }
    let other = unsafe { &*other };
    if value.flag != other.flag {
        return true;
    }
    if value.id != other.id {
        return true;
    }
    if value.value != other.value {
        return true;
    }
    if member_differs(&value.member, &other.member) != 0 {
        return false;
    }
    true
}

/// The single-value entry-point function data compared by the difference
/// check below: the table word at offset 0 and the float value at offset 4.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct EntryPointFunctionDataOneValue {
    pub table: usize,
    pub value: f32,
}

impl Default for EntryPointFunctionDataOneValue {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

/// Whether a single-value entry-point function data differs from another
/// object, in canon evaluation order: the other object is run through the
/// runtime type cast (source type: the entry-point function data base;
/// target type: the single-value subclass); a failed cast reports a
/// difference at once; otherwise the float values decide — unequal values
/// report a difference, equal values report none.
pub fn one_value_differs(
    data: &EntryPointFunctionDataOneValue,
    other: *mut u8,
    cast_to_one_value: impl Fn(*mut u8) -> *mut EntryPointFunctionDataOneValue,
) -> bool {
    let cast = cast_to_one_value(other);
    if cast.is_null() {
        return true;
    }
    let cast = unsafe { &*cast };
    if data.value != cast.value {
        return true;
    }
    false
}

/// Write the four owner values (at offsets 0x44..0x54) to the stream when
/// the stream has extra data. The conditional write step runs first; the
/// extra-data bit is bit 1 of the stream's flag word.
pub fn write_values_when_extra(
    values: &[i32; 4],
    stream_flag_word: u32,
    conditional_write: impl FnMut(),
    write_word: impl FnMut(&i32, i32, i32),
) {
    let mut conditional_write = conditional_write;
    conditional_write();
    if (stream_flag_word >> 1) & 1 != 0 {
        let mut write_word = write_word;
        let mut index = 0usize;
        let mut remaining = 4i32;
        while remaining != 0 {
            write_word(&values[index], 4, 0);
            index += 1;
            remaining -= 1;
        }
    }
}

/// Read the four owner values (at offsets 0x44..0x54) from the input when
/// the input has data. The masked load step runs first (with the input
/// re-read through a volatile pointer, as in the canon body); the data
/// bit is bit 1 of the flag word formed by the four bytes at offset 0x17
/// of the input.
pub fn read_values_when_data(
    values: &mut [u32; 4],
    input_flag_bytes: &[u8; 4],
    masked_load: impl FnMut(),
    read_word: impl FnMut(&mut u32),
) {
    let mut masked_load = masked_load;
    masked_load();
    let flags = u32::from_ne_bytes(*input_flag_bytes);
    if (flags >> 1) & 1 != 0 {
        let mut read_word = read_word;
        for i in 0..4 {
            read_word(&mut values[i]);
        }
    }
}

/// Emit the two fixed chunk records for an entry: first the small record
/// with type 0x54465045 carrying the entry's type byte (obtained through
/// virtual slot 1), then, when the entry has a form, the word record with
/// type 0x44465045 carrying the form's reference id (at offset 0x0c of
/// the form).
pub fn emit_entry_chunks(
    form: *mut u8,
    get_type: impl Fn() -> u8,
    append_small: impl FnMut(u32, u8),
    write_word_chunk: impl FnMut(u32, u32),
) {
    let mut append_small = append_small;
    append_small(0x5446_5045, get_type());
    if !form.is_null() {
        let ref_id = unsafe { std::ptr::read_unaligned(form.add(0x0c) as *const u32) };
        let mut write_word_chunk = write_word_chunk;
        write_word_chunk(0x4446_5045, ref_id);
    }
}

/// Emit the two chunk records for a sized value: the flag byte record
/// with type 0x54465045 first (the byte comes from the owner's virtual
/// getter), then the float record with type 0x44465045 carrying the
/// owner's float value.
pub fn emit_flag_and_float_chunks(
    value: f32,
    get_flag: impl Fn() -> u8,
    append_small: impl FnMut(u32, u8),
    append_float: impl FnMut(u32, f32),
) {
    let mut append_small = append_small;
    append_small(0x5446_5045, get_flag());
    let mut append_float = append_float;
    append_float(0x4446_5045, value);
}

/// Build a record, run two member steps, append a byte record and finish:
/// the member at offset 0x18 runs its step, the member at offset 0x24
/// runs its step with the constant 0x49434f4e, and the small record
/// carries type 0x44415441 with the owner's byte at offset 0x30.
pub fn build_two_members_and_append(
    build_record: impl FnMut(),
    member_a_step: impl FnMut(),
    member_b_step: impl FnMut(u32),
    append_small: impl FnMut(u32, u8),
    finish: impl FnMut(),
    owner_byte: u8,
) {
    let mut build_record = build_record;
    build_record();
    let mut member_a_step = member_a_step;
    member_a_step();
    let mut member_b_step = member_b_step;
    member_b_step(0x4943_4f4e);
    let mut append_small = append_small;
    append_small(0x4441_5441, owner_byte);
    let mut finish = finish;
    finish();
}

/// Walk a node list resetting each item, then release the list, then run
/// the member step. Each node's item (when present) is reset through its
/// virtual table with an argument of 1.
pub fn reset_items_release_and_member(
    head: *const SimpleNodeView,
    reset_item: impl FnMut(*mut u8, i32),
    release_list: impl FnMut(),
    member_step: impl FnMut(),
) {
    let mut reset_item = reset_item;
    let mut node = head;
    while !node.is_null() {
        let view = unsafe { &*node };
        if !view.item.is_null() {
            reset_item(view.item, 1);
        }
        node = view.next;
    }
    let mut release_list = release_list;
    release_list();
    let mut member_step = member_step;
    member_step();
}

/// A list node view with an item pointer and a next pointer.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct SimpleNodeView {
    pub item: *mut u8,
    pub next: *const SimpleNodeView,
}

impl Default for SimpleNodeView {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

/// Allocate and construct a copy of a perk entry.
///
/// Trace: allocate 12 bytes through the manager; when allocation
/// succeeds, placement-construct the entry in that memory (otherwise the
/// result stays null — the canon body then still stores through it,
/// which is the undefined path and is not exercised); store this entry's
/// ability pointer into the copy, run the copy-from step (virtual slot
/// 8) from this entry, and return the copy.
pub fn clone_perk_entry(
    ability: u32,
    owner: *const u8,
    allocate: impl Fn(u32) -> *mut u8,
    placement_construct: impl FnMut(*mut u8),
    copy_from: impl FnMut(*mut u8, *const u8),
) -> *mut u8 {
    let memory = allocate(12);
    let result = if !memory.is_null() {
        let mut placement_construct = placement_construct;
        placement_construct(memory);
        memory
    } else {
        std::ptr::null_mut()
    };
    if !result.is_null() {
        unsafe {
            std::ptr::write_unaligned(result.add(8) as *mut u32, ability);
        }
        let mut copy_from = copy_from;
        copy_from(result, owner);
    }
    result
}

/// Allocate an 8-byte pair (a table pointer and a float), initialise it
/// with the shared table address and zero, and finally overwrite its
/// float with the owner's float value. The final store happens even on
/// the allocation-failure path in the canon body (through the null
/// result); that path is undefined there and is not exercised here.
pub fn allocate_table_pair(
    owner_value: f32,
    table_address: u32,
    allocate: impl Fn(u32) -> *mut u8,
) -> *mut u8 {
    let result = allocate(8);
    if !result.is_null() {
        unsafe {
            std::ptr::write_unaligned(result as *mut u32, table_address);
            std::ptr::write_unaligned(result.add(4) as *mut f32, 0.0);
        }
    }
    if !result.is_null() {
        unsafe {
            std::ptr::write_unaligned(result.add(4) as *mut f32, owner_value);
        }
    }
    result
}

/// Copy form data from a cast source: when the dynamic cast of the input
/// yields a source form, run the comparison preparation with the input
/// (not the source), then copy the source's 9-word data block (at offset
/// 0x44 of the source) over the owner's.
pub fn copy_form_data_when_cast(
    owner_data: &mut [u32; 9],
    input: *mut u8,
    dynamic_cast: impl FnMut(*mut u8) -> *mut u8,
    compare: impl FnMut(*mut u8),
) {
    let mut dynamic_cast = dynamic_cast;
    let source = dynamic_cast(input);
    if !source.is_null() {
        let mut compare = compare;
        compare(input);
        unsafe {
            let src = source.add(0x44) as *const u32;
            for i in 0..9 {
                owner_data[i] = std::ptr::read_unaligned(src.add(i));
            }
        }
    }
}

/// Copy a hair form: when the dynamic cast yields a hair object, run the
/// comparison preparation with the original form, then copy the byte at
/// offset 0x48 of the hair object into this object's byte at offset 0x48.
pub fn copy_hair_byte_when_cast(
    owner: *mut u8,
    form: *mut u8,
    dynamic_cast: impl FnMut(*mut u8) -> *mut u8,
    compare: impl FnMut(*mut u8),
) {
    let mut dynamic_cast = dynamic_cast;
    let hair = dynamic_cast(form);
    if !hair.is_null() {
        let mut compare = compare;
        compare(form);
        unsafe {
            *owner.add(0x48) = *hair.add(0x48);
        }
    }
}

/// Load a form chunk: run the load step with the flags and argument,
/// then, when flag bit 9 (0x200) is set, run the cleanup step on the
/// owner's field at offset 0x114 with a count of 14.
pub fn load_chunk_then_cleanup(
    owner: *mut u8,
    flags: u32,
    argument: *mut u8,
    load: impl FnMut(u32, *mut u8),
    cleanup: impl FnMut(*mut u8, u32),
) {
    let mut load = load;
    load(flags, argument);
    if flags & 0x200 != 0 {
        let mut cleanup = cleanup;
        cleanup(unsafe { owner.add(0x114) }, 14);
    }
}

/// Release an owned child: when the owns bit (bit 8 of the word at
/// offset 0x34) is set, take the child pointer at offset 0x128; when the
/// child exists, run its twelve-step operation and free it through the
/// manager; clear the child slot either way (inside the owns branch).
/// Finally, unconditionally, store 0xff into the byte at offset 0x15c.
pub fn release_owned_child(
    owner: *mut u8,
    child_steps: impl FnMut(*mut u8),
    manager_free: impl FnMut(*mut u8),
) {
    unsafe {
        let owns = ((*(owner.add(0x34) as *const u32) >> 8) & 1) != 0;
        if owns {
            let child = *(owner.add(0x128) as *const *mut u8);
            if !child.is_null() {
                let mut child_steps = child_steps;
                child_steps(child);
                let mut manager_free = manager_free;
                manager_free(child);
            }
            *(owner.add(0x128) as *mut *mut u8) = std::ptr::null_mut();
        }
        *owner.add(0x15c) = 0xff;
    }
}

/// Build a chunk record, write the 'MAND' chunk (type 0x444e414d) with
/// one byte from offset 0x18 of the owner, and return the finish step's
/// result.
pub fn build_write_and_finish(
    owner_byte: u8,
    build_record: impl FnMut(),
    write_chunk: impl FnMut(u32, *const u8, u32),
    finish: impl Fn() -> bool,
) -> bool {
    let mut build_record = build_record;
    build_record();
    let byte = owner_byte;
    let mut write_chunk = write_chunk;
    write_chunk(0x444e_414d, &byte, 1);
    finish()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static ORDER: AtomicUsize = AtomicUsize::new(0);
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    #[test]
    fn set_component_text_returns_true() {
        assert!(set_component_text(0x10 as *mut u8, b"x\0".as_ptr(), |_, _, reserve| {
            assert_eq!(reserve, 0);
        }));
    }

    #[test]
    fn load_then_enable_only_on_top_bit() {
        let mut enabled = false;
        let mut file = FileHeaderView::default();
        load_then_enable(&mut enabled, &file, || {});
        assert!(!enabled);
        file.flag_bytes = 0x8000_0000u32.to_ne_bytes();
        load_then_enable(&mut enabled, &file, || {});
        assert!(enabled);
    }

    #[test]
    fn reset_variants_follow_top_bit() {
        let mut state = true;
        reset_then_clear_state(&mut state, 0x8000_0000, || {});
        assert!(!state);
        let (mut a, mut b) = (5, 6);
        reset_then_zero_counters(&mut a, &mut b, 0, || {});
        assert_eq!((a, b), (5, 6));
        reset_then_zero_counters(&mut a, &mut b, 0x8000_0000, || {});
        assert_eq!((a, b), (0, 0));
    }

    #[test]
    fn scalar_delete_flag_paths() {
        let _g = LOCK.lock().unwrap();
        ORDER.store(0, Ordering::SeqCst);
        let obj = 0x20 as *mut u8;
        let r = scalar_delete_with_manager_free(
            obj,
            0,
            |_| { ORDER.fetch_add(1, Ordering::SeqCst); },
            |_| { ORDER.fetch_add(10, Ordering::SeqCst); },
        );
        assert_eq!(r, obj);
        assert_eq!(ORDER.load(Ordering::SeqCst), 1);
        let r2 = scalar_delete_with_manager_free(
            obj,
            1,
            |_| { ORDER.fetch_add(1, Ordering::SeqCst); },
            |_| { ORDER.fetch_add(10, Ordering::SeqCst); },
        );
        assert_eq!(r2, obj);
        assert_eq!(ORDER.load(Ordering::SeqCst), 12);
    }

    #[test]
    fn compare_when_cast() {
        ORDER.store(0, Ordering::SeqCst);
        compare_when_cast_succeeds(0x30 as *mut u8, |_| std::ptr::null_mut(), |_| {
            ORDER.fetch_add(1, Ordering::SeqCst);
        });
        assert_eq!(ORDER.load(Ordering::SeqCst), 0);
        compare_when_cast_succeeds(0x30 as *mut u8, |_| 0x40 as *mut u8, |marker| {
            assert_eq!(marker, 0x40 as *mut u8);
            ORDER.fetch_add(1, Ordering::SeqCst);
        });
        assert_eq!(ORDER.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn one_value_differs_cast_and_value() {
        let own = EntryPointFunctionDataOneValue { table: 0, value: 2.5 };
        let mut other_obj = EntryPointFunctionDataOneValue { table: 0, value: 2.5 };
        let other_ptr = &mut other_obj as *mut EntryPointFunctionDataOneValue as *mut u8;
        // Failed cast (null) reports a difference, and the seam must receive
        // exactly the object pointer that was passed in.
        assert!(one_value_differs(&own, other_ptr, |p| {
            assert_eq!(p, other_ptr);
            std::ptr::null_mut()
        }));
        // Successful cast with an equal float value: no difference.
        assert!(!one_value_differs(&own, other_ptr, |p| p as *mut EntryPointFunctionDataOneValue));
        // Successful cast with an unequal float value: difference.
        other_obj.value = -2.5;
        assert!(one_value_differs(&own, other_ptr, |p| p as *mut EntryPointFunctionDataOneValue));
        // The comparison is a float != : NaN on both sides is still unequal,
        // so it reports a difference (an equality-based model would not).
        let nan_own = EntryPointFunctionDataOneValue { table: 0, value: f32::NAN };
        other_obj.value = f32::NAN;
        assert!(one_value_differs(&nan_own, other_ptr, |p| p as *mut EntryPointFunctionDataOneValue));
    }

    #[test]
    fn total_size_code_order_and_wrap() {
        assert_eq!(total_size_code(0, |_| 10, |_| 20), 30);
        assert_eq!(total_size_code(2, |_| 10, |_| 20), 34);
        assert_eq!(total_size_code(0, |_| 0xfffe, |_| 5), 3);
    }

    #[test]
    fn collect_flagged_items_filters() {
        let mut items: [*mut u8; 15] = [std::ptr::null_mut(); 15];
        items[0] = 0x10 as *mut u8;
        items[1] = 0x20 as *mut u8;
        items[2] = 0x30 as *mut u8;
        let mut pushed = Vec::new();
        collect_flagged_items(
            &items,
            0x99 as *mut u8,
            |item| if item == 0x20 as *mut u8 { 0 } else { 2 },
            |_list, item| pushed.push(*item),
        );
        assert_eq!(pushed, vec![0x10 as *mut u8, 0x30 as *mut u8]);
        // null list: nothing
        let mut pushed2 = Vec::new();
        collect_flagged_items(&items, std::ptr::null_mut(), |_| 2, |_l, item| {
            pushed2.push(*item)
        });
        assert!(pushed2.is_empty());
    }

    #[test]
    fn apply_records_and_provider() {
        ORDER.store(0, Ordering::SeqCst);
        let mut records = [0u8; 24];
        apply_to_all_records(
            records.as_mut_ptr(),
            3,
            0x77 as *mut u8,
            std::ptr::null_mut(),
            |_, _| { ORDER.fetch_add(1, Ordering::SeqCst); },
            |_, _| { ORDER.fetch_add(100, Ordering::SeqCst); },
        );
        assert_eq!(ORDER.load(Ordering::SeqCst), 3);
        apply_to_all_records(
            records.as_mut_ptr(),
            0,
            0x77 as *mut u8,
            0x88 as *mut u8,
            |_, _| { ORDER.fetch_add(1, Ordering::SeqCst); },
            |_, _| { ORDER.fetch_add(100, Ordering::SeqCst); },
        );
        assert_eq!(ORDER.load(Ordering::SeqCst), 103);
    }

    #[test]
    fn value_differs_order() {
        let mut v = DifferenceValue::default();
        v.id = 1;
        v.flag = 2;
        v.value = 3.5;
        assert!(value_differs(&v, std::ptr::null(), |_, _| 0));
        let mut o = v;
        assert!(!value_differs(&v, &o, |_, _| 1));
        assert!(value_differs(&v, &o, |_, _| 0));
        o.flag = 9;
        assert!(value_differs(&v, &o, |_, _| 1));
    }

    #[test]
    fn write_values_when_extra_paths() {
        ORDER.store(0, Ordering::SeqCst);
        let values = [1, 2, 3, 4];
        write_values_when_extra(&values, 0, || {}, |_, _, _| {
            ORDER.fetch_add(1, Ordering::SeqCst);
        });
        assert_eq!(ORDER.load(Ordering::SeqCst), 0);
        write_values_when_extra(&values, 2, || {}, |v, size, mode| {
            assert_eq!((size, mode), (4, 0));
            let _ = v;
            ORDER.fetch_add(1, Ordering::SeqCst);
        });
        assert_eq!(ORDER.load(Ordering::SeqCst), 4);
    }

    #[test]
    fn read_values_when_data_paths() {
        let mut values = [0u32; 4];
        read_values_when_data(&mut values, &2u32.to_ne_bytes(), || {}, |v| *v = 7);
        assert_eq!(values, [7, 7, 7, 7]);
        let mut values2 = [0u32; 4];
        read_values_when_data(&mut values2, &0u32.to_ne_bytes(), || {}, |v| *v = 7);
        assert_eq!(values2, [0, 0, 0, 0]);
    }

    #[test]
    fn emit_entry_chunks_order() {
        ORDER.store(0, Ordering::SeqCst);
        let mut form = [0u8; 16];
        unsafe {
            std::ptr::write_unaligned(form.as_mut_ptr().add(0x0c) as *mut u32, 0xbeef);
        }
        emit_entry_chunks(
            form.as_mut_ptr(),
            || 3,
            |ty, byte| {
                assert_eq!((ty, byte), (0x5446_5045, 3));
                ORDER.fetch_add(1, Ordering::SeqCst);
            },
            |ty, id| {
                assert_eq!((ty, id), (0x4446_5045, 0xbeef));
                ORDER.fetch_add(10, Ordering::SeqCst);
            },
        );
        assert_eq!(ORDER.load(Ordering::SeqCst), 11);
    }

    #[test]
    fn clone_perk_entry_success() {
        let mut memory = [0u8; 12];
        let ptr = memory.as_mut_ptr();
        let r = clone_perk_entry(
            0x55,
            0x66 as *const u8,
            |size| {
                assert_eq!(size, 12);
                ptr
            },
            |_| {},
            |dst, src| {
                assert_eq!((dst, src), (ptr, 0x66 as *const u8));
            },
        );
        assert_eq!(r, ptr);
        assert_eq!(unsafe { std::ptr::read_unaligned(ptr.add(8) as *const u32) }, 0x55);
    }

    #[test]
    fn allocate_table_pair_writes() {
        let mut memory = [0u8; 8];
        let ptr = memory.as_mut_ptr();
        let r = allocate_table_pair(2.5, 0x77, |size| {
            assert_eq!(size, 8);
            ptr
        });
        assert_eq!(r, ptr);
        assert_eq!(unsafe { std::ptr::read_unaligned(ptr as *const u32) }, 0x77);
        assert_eq!(unsafe { std::ptr::read_unaligned(ptr.add(4) as *const f32) }, 2.5);
    }

    #[test]
    fn copy_form_data_uses_input_for_compare() {
        let mut owner_data = [0u32; 9];
        let mut source = [0u8; 0x44 + 36];
        unsafe {
            for i in 0..9 {
                std::ptr::write_unaligned((source.as_mut_ptr().add(0x44) as *mut u32).add(i), 100 + i as u32);
            }
        }
        ORDER.store(0, Ordering::SeqCst);
        copy_form_data_when_cast(
            &mut owner_data,
            0x11 as *mut u8,
            |_| source.as_mut_ptr(),
            |input| {
                assert_eq!(input, 0x11 as *mut u8);
                ORDER.fetch_add(1, Ordering::SeqCst);
            },
        );
        assert_eq!(owner_data[0], 100);
        assert_eq!(owner_data[8], 108);
        assert_eq!(ORDER.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn load_chunk_cleanup_only_with_bit9() {
        ORDER.store(0, Ordering::SeqCst);
        let owner = 0x200 as *mut u8;
        load_chunk_then_cleanup(owner, 0, std::ptr::null_mut(), |_, _| {}, |field, count| {
            assert_eq!((field, count), (0x314 as *mut u8, 14));
            ORDER.fetch_add(1, Ordering::SeqCst);
        });
        assert_eq!(ORDER.load(Ordering::SeqCst), 0);
        load_chunk_then_cleanup(owner, 0x200, std::ptr::null_mut(), |_, _| {}, |_, _| {
            ORDER.fetch_add(1, Ordering::SeqCst);
        });
        assert_eq!(ORDER.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn release_owned_child_paths() {
        let _g = LOCK.lock().unwrap();
        let mut owner = vec![0u8; 0x160];
        // owns bit set, child present
        unsafe {
            *(owner.as_mut_ptr().add(0x34) as *mut u32) = 0x100;
            *(owner.as_mut_ptr().add(0x128) as *mut *mut u8) = 0x42 as *mut u8;
        }
        ORDER.store(0, Ordering::SeqCst);
        release_owned_child(
            owner.as_mut_ptr(),
            |child| {
                assert_eq!(child, 0x42 as *mut u8);
                ORDER.fetch_add(1, Ordering::SeqCst);
            },
            |child| {
                assert_eq!(child, 0x42 as *mut u8);
                ORDER.fetch_add(10, Ordering::SeqCst);
            },
        );
        assert_eq!(ORDER.load(Ordering::SeqCst), 11);
        assert!(unsafe { *(owner.as_ptr().add(0x128) as *const *mut u8) }.is_null());
        assert_eq!(owner[0x15c], 0xff);
        // owns bit clear: child slot untouched, marker still stored
        let mut owner2 = vec![0u8; 0x160];
        unsafe {
            *(owner2.as_mut_ptr().add(0x128) as *mut *mut u8) = 0x43 as *mut u8;
        }
        release_owned_child(owner2.as_mut_ptr(), |_| panic!("no steps"), |_| panic!("no free"));
        assert_eq!(unsafe { *(owner2.as_ptr().add(0x128) as *const *mut u8) }, 0x43 as *mut u8);
        assert_eq!(owner2[0x15c], 0xff);
    }

    #[test]
    fn build_write_and_finish_order() {
        ORDER.store(0, Ordering::SeqCst);
        let r = build_write_and_finish(
            0x5a,
            || { ORDER.fetch_add(1, Ordering::SeqCst); },
            |ty, data, size| {
                assert_eq!(ty, 0x444e_414d);
                assert_eq!(size, 1);
                assert_eq!(unsafe { *data }, 0x5a);
                ORDER.fetch_add(10, Ordering::SeqCst);
            },
            || {
                ORDER.fetch_add(100, Ordering::SeqCst);
                true
            },
        );
        assert!(r);
        assert_eq!(ORDER.load(Ordering::SeqCst), 111);
    }
}
