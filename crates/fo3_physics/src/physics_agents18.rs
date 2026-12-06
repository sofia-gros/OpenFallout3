//! Final small constraint and entity bodies.

/// The generic constraint data construction: the scheme's byte
/// size grows by 16, then the atom is initialized with this
/// object.
pub fn generic_constraint_construct(
    scheme_size: &mut i32,
    object: usize,
    atom_init: &mut dyn FnMut(usize),
) {
    *scheme_size += 16;
    atom_init(object);
}

/// Appends the event record with the item's word at 0x4c and the
/// constant 8, then calls the owner worker with the constraint
/// data field, the item and the index.
pub fn generic_constraint_append(
    object: usize,
    item: usize,
    item_word_0x4c: i32,
    index: i32,
    append_record: &mut dyn FnMut(usize, i32, i32, i32),
    owner_call: &mut dyn FnMut(usize, usize, i32),
) {
    append_record(item, index, item_word_0x4c, 8);
    owner_call(object + 0x18, item, index);
}

/// Zeroes both output values.
pub fn zero_value_pair(values: &mut [i32]) {
    values[0] = 0;
    values[1] = 0;
}

/// Reads the atom pointer at offset 0x28 and the schema short
/// from the atom's offset 2, then runs the schema writer.
pub fn contact_atom_schema_write(
    atom: usize,
    arg: u32,
    read_short: &mut dyn FnMut(usize) -> u16,
    writer: &mut dyn FnMut(usize, u16, u32),
) {
    let schema = read_short(atom + 2);
    writer(atom, schema, arg);
}

/// When the buffer is non-null, zeroes its length bytes through
/// the memory routine.
pub fn constraint_buffer_clear(buffer: usize, length: i32, clear: &mut dyn FnMut(usize, i32, i32)) {
    if buffer != 0 {
        clear(buffer, 0, length);
    }
}

/// When the second member exists, registers this instance with
/// the world pointer stored at the argument's offset 8.
pub fn constraint_instance_register(
    member2: usize,
    arg: usize,
    object: usize,
    read_arg_word: &mut dyn FnMut(usize) -> usize,
    register: &mut dyn FnMut(usize, usize, i32),
) {
    if member2 != 0 {
        let world = read_arg_word(arg + 8);
        register(world, object, 1);
    }
}

/// Clears the entry's slot in the entries array (found by index).
pub fn entity_clear_entry(entries: &mut [usize], entry: usize, index_of: &mut dyn FnMut(usize) -> i32) {
    let index = index_of(entry);
    entries[index as usize] = 0;
}

/// When both members exist, registers this object's address with
/// the first member's list at its offset 0x6c.
pub fn entity_register_with_list(
    member08: usize,
    member10: usize,
    object: usize,
    read_list: &mut dyn FnMut(usize) -> usize,
    register: &mut dyn FnMut(usize, usize, i32),
) {
    if member08 != 0 && member10 != 0 {
        let list = read_list(member08 + 0x6c);
        register(list, object, 1);
    }
}

/// Dispatches through the interface table, then runs the
/// cleanup call on this object.
pub fn rigid_body_dispatch_then_cleanup(
    object: usize,
    value: usize,
    dispatch: &mut dyn FnMut(usize, usize),
    cleanup: &mut dyn FnMut(usize),
) {
    dispatch(object, value);
    cleanup(object);
}

/// Runs the subobject's Do with both arguments, then the cleanup
/// call on this object.
pub fn rigid_body_sub_do_then_cleanup(
    object: usize,
    first: i32,
    second: i32,
    do_call: &mut dyn FnMut(usize, i32, i32),
    cleanup: &mut dyn FnMut(usize),
) {
    do_call(object, first, second);
    cleanup(object);
}

/// Reads (and discards) an unsigned integer from the stream, then
/// runs the helper on the stream.
pub fn world_stream_read_then_helper(stream: usize, read: &mut dyn FnMut(usize) -> u32, helper: &mut dyn FnMut(usize)) {
    let _ = read(stream);
    helper(stream);
}

/// Builds a false flag object and constructs the new object from
/// it, returning the object.
pub fn new_object_with_false_flag(make_object: &mut dyn FnMut(bool) -> usize) -> usize {
    make_object(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clear_entry() {
        let mut entries = [10, 20, 30];
        let mut idx = |e: usize| [10, 20, 30].iter().position(|&x| x == e).unwrap() as i32;
        entity_clear_entry(&mut entries, 20, &mut idx);
        assert_eq!(entries, [10, 0, 30]);
    }
}
