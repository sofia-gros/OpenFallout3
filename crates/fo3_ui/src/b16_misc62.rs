//! Miscellaneous small bodies of this canon block: constructors,
//! global-object guards, lookups, formatting, and state updates.

/// Canon: the zero-initialised record constructor assigns, in order:
/// the four leading words and shorts to zero, the byte at 0x21 to zero,
/// the word at 0x10 to zero, the byte at 0x20 to zero, the word at 0x14
/// to -1, the word at 0x1c to zero, and the word at 0x18 to one.
#[derive(Default, PartialEq, Debug)]
pub struct ZeroRecord {
    pub word00: u32,
    pub short04: u16,
    pub short06: u16,
    pub word08: u32,
    pub short0c: u16,
    pub short0e: u16,
    pub word10: u32,
    pub word14: i32,
    pub word18: u32,
    pub word1c: u32,
    pub byte20: u8,
    pub byte21: u8,
}

pub fn new_zero_record() -> ZeroRecord {
    let mut r = ZeroRecord::default();
    r.word00 = 0;
    r.short04 = 0;
    r.short06 = 0;
    r.word08 = 0;
    r.short0c = 0;
    r.short0e = 0;
    r.byte21 = 0;
    r.word10 = 0;
    r.byte20 = 0;
    r.word14 = -1;
    r.word1c = 0;
    r.word18 = 1;
    r
}

/// Canon: return the shared manager handle exactly as stored.
pub fn shared_manager_handle(shared: Option<usize>) -> Option<usize> {
    shared
}

/// Canon: add the text to the history through its add operation.
pub fn history_add_text<F: FnMut(&str)>(text: &str, mut add: F) {
    add(text);
}

/// Canon: when the global state byte equals 1, forward zero to the
/// target's operation (when the target exists) and clear the byte.
pub fn clear_state_when_armed<F: FnMut(i32)>(state_byte: &mut u8, target: Option<&u32>, mut forward: F) {
    if *state_byte == 1 {
        if target.is_some() {
            forward(0);
        }
        *state_byte = 0;
    }
}

/// Canon: when the shared object exists, destroy it through its
/// destroy operation and clear the shared slot.
pub fn destroy_shared_object<F: FnMut()>(slot: &mut bool, mut destroy: F) {
    if *slot {
        destroy();
        *slot = false;
    }
}

/// Canon: free the shared pointer: when present, clear the slot, free
/// the pointer through the heap operation, and clear the slot again.
pub fn free_shared_pointer<F: FnMut(usize)>(slot: &mut Option<usize>, mut free: F) {
    let pointer = *slot;
    if let Some(p) = pointer {
        *slot = None;
        free(p);
        *slot = None;
    }
}

/// Canon: destroy the owned item and free it: when the item exists,
/// run its destroy operation first, then the heap free.
pub fn destroy_and_free_item<D: FnMut(), F: FnMut()>(present: bool, mut destroy: D, mut free: F) {
    if present {
        destroy();
        free();
    }
}

/// Canon: look the object up by id (seam); when found, delete it and
/// return true, otherwise return false.
pub fn delete_object_by_id<L: FnMut(u32) -> bool, D: FnMut()>(id: u32, mut lookup: L, mut delete: D) -> bool {
    let found = lookup(id);
    if found {
        delete();
        return true;
    }
    false
}

/// Canon: return whether the object's word at offset 8 is non-zero,
/// as an integer.
pub fn word_at_8_is_nonzero(word_at_8: i32) -> i32 {
    (word_at_8 != 0) as i32
}

/// Canon: when the shared global object exists, return the signed word
/// at offset 0x80 of it, otherwise return 0.
pub fn global_word_at_0x80(shared: Option<i32>) -> i32 {
    if let Some(v) = shared {
        return v;
    }
    0
}

/// Canon: when the menu manager exists, write the value into its flag
/// byte (no enabled check in canon).
pub fn set_manager_flag(manager: Option<&mut u8>, value: u8) {
    if let Some(flag) = manager {
        *flag = value;
    }
}

/// Canon: push the three tile values in the order third, second,
/// first, each with the arguments (0xfa3, 0.0, 1).
pub fn push_three_tile_values<F: FnMut(i32, i32, f32, i32)>(mut push: F) {
    push(2, 0xfa3, 0.0, 1);
    push(1, 0xfa3, 0.0, 1);
    push(0, 0xfa3, 0.0, 1);
}

/// Canon: when the tile exists, resolve the "_enabled" trait id with
/// default -1 and set the tile's value to 1.0 with the true flag.
pub fn enable_tile<R: FnMut(&str, i32) -> i32, S: FnMut(i32, f32, bool)>(
    tile_present: bool,
    mut resolve: R,
    mut set: S,
) {
    if tile_present {
        let id = resolve("_enabled", -1);
        set(id, 1.0, true);
    }
}

/// Canon: switch on the id: 0xb writes the first field, 0xc writes the
/// second field, anything else writes nothing.
#[derive(Default)]
pub struct SwitchFields {
    pub field_28: i32,
    pub field_2c: i32,
}

pub fn write_field_by_id(fields: &mut SwitchFields, id: i32, value: i32) {
    match id {
        0xb => fields.field_28 = value,
        0xc => fields.field_2c = value,
        _ => {}
    }
}

/// Canon: find the target by key (seam); when found, return its query
/// result, otherwise return 0.
pub fn find_and_query<F: FnMut(i32) -> Option<i32>, Q: FnMut(i32) -> i32>(
    key: i32,
    mut find: F,
    mut query: Q,
) -> i32 {
    if let Some(target) = find(key) {
        return query(target);
    }
    0
}

/// Canon: find the menu by id (seam); when found, apply the argument
/// to it and return true, otherwise return false.
pub fn find_and_apply<F: FnMut(i32) -> bool, A: FnMut(i32)>(
    id: i32,
    arg: i32,
    mut find: F,
    mut apply: A,
) -> bool {
    let found = find(id);
    if found {
        apply(arg);
        return true;
    }
    false
}

/// Canon: walk the node list; for each present item whose name hash
/// (seam) equals the key, return that item's payload; the walk
/// advances past each node whether its item is present or not.
pub fn find_item_by_name_hash<H: FnMut(&str) -> u32>(
    nodes: &[Option<(&str, i32)>],
    key: u32,
    mut hash: H,
) -> Option<i32> {
    for node in nodes {
        if let Some((name, payload)) = node {
            if hash(name) == key {
                return Some(*payload);
            }
        }
    }
    None
}

/// Canon: set the current colour: the current value is the object's
/// value when the object exists; otherwise the shared fallback value
/// is reset to a fresh zero value and used. Then the colour is stored
/// into the chosen value.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct ColourValue {
    pub colour: u32,
}

pub fn set_current_colour(
    object: Option<&mut ColourValue>,
    fallback: &mut ColourValue,
    colour: u32,
) {
    let current: &mut ColourValue = match object {
        Some(v) => v,
        None => {
            *fallback = ColourValue::default();
            fallback
        }
    };
    current.colour = colour;
}

/// Canon: add the item to the shared array only when it is present and
/// not already in the array (the array's find scans in order and
/// returns -1 when absent); the append operation supplies the slot.
pub fn add_unique_to_array(array: &mut Vec<usize>, item: usize) {
    if item != 0 {
        let mut found = false;
        for &existing in array.iter() {
            if existing == item {
                found = true;
                break;
            }
        }
        if !found {
            array.push(item);
        }
    }
}

/// Canon: store the text into the fixed 260-byte path buffer when the
/// text exists (safe-copy semantics), otherwise clear the first byte.
pub fn store_path_text(buffer: &mut [u8; 260], text: Option<&str>) {
    if let Some(t) = text {
        let bytes = t.as_bytes();
        let n = bytes.len().min(259);
        buffer[..n].copy_from_slice(&bytes[..n]);
        buffer[n] = 0;
    } else {
        buffer[0] = 0;
    }
}

/// Canon: search the object's path for the needle: the path accessor
/// is consulted for the emptiness check and again for the scan; the
/// scan walks each backslash position in order and reports true when
/// the six-character case-insensitive comparison at that position
/// matches the needle.
pub fn path_contains_segment<P: FnMut() -> String>(mut path_of: P, needle: &str) -> bool {
    let mut found = false;
    let first = path_of();
    if !first.is_empty() {
        let path = path_of();
        let bytes = path.as_bytes();
        let mut i = 0usize;
        while i < bytes.len() {
            if bytes[i] == b'\\' {
                let rest = &path[i..];
                if rest.len() >= 6 && rest[..6].eq_ignore_ascii_case(&needle[..6.min(needle.len())]) {
                    found = true;
                    break;
                }
                i += 1;
            } else {
                i += 1;
            }
        }
    }
    found
}

/// Canon: write the value into the values array only when index - 1
/// is at most 28 (unsigned arithmetic, so index 0 never writes).
pub fn store_value_at_slot(values: &mut [u32; 30], index: u32, value: u32) {
    if index.wrapping_sub(1) <= 28 {
        values[index as usize] = value;
    }
}

/// Canon: compute (int)(aspect * 0.5 + offset) with the multiplication
/// and addition carried out in double precision.
pub fn half_aspect_plus_offset(aspect: f32, offset: f32) -> i32 {
    (aspect as f64 * 0.5 + offset as f64) as i32
}

/// Canon: the clamped counter update. When the enabled byte is
/// positive: draw through the seam with the position and the shared
/// values, then compute value = current + delta, clamp it down to
/// current when it exceeds current, raise it to the shared lower bound
/// when value - lower is not positive, clamp to current once more,
/// store it as the new delta, and run the refresh and notify seams.
#[derive(Default)]
pub struct CounterState {
    pub current: i32,
    pub delta: i32,
    pub x: i32,
    pub y: i32,
    pub enabled: i8,
}

pub fn update_counter<D: FnMut(f32, f32, i32, i32, f32, i32, i32), R: FnMut(), N: FnMut(i32)>(
    state: &mut CounterState,
    shared_value: i32,
    lower_bound: i32,
    mut draw: D,
    mut refresh: R,
    mut notify: N,
) {
    if state.enabled > 0 {
        draw(state.x as f32, state.y as f32, 1, -1, -1.0, shared_value, 0);
        let mut value = state.current + state.delta;
        if value > state.current {
            value = state.current;
        }
        let lower = lower_bound;
        if value - lower <= 0 {
            value = lower;
        }
        if value > state.current {
            value = state.current;
        }
        state.delta = value;
        refresh();
        notify(0);
    }
}

/// Canon: get-or-create the shared list: when the slot is empty, the
/// creation operation fills it; the slot's handle is returned.
pub fn get_or_create_list<C: FnMut() -> usize>(slot: &mut Option<usize>, mut create: C) -> usize {
    if slot.is_none() {
        *slot = Some(create());
    }
    slot.unwrap()
}

/// Canon: format a 16-bit value as hex text: the two prefix bytes come
/// from the shared prefix constant, then the four digits are written
/// from the low nibble up into positions 5, 4, 3, 2, position 6 is
/// NUL, and the last written digit is returned. Digits below ten use
/// '0' + n, otherwise 'A' + (n - 10) via n + 55.
pub fn format_hex_value(value: u16, prefix: [u8; 2], out: &mut [u8; 7]) -> i32 {
    fn digit(n: u8) -> u8 {
        if n < 10 {
            n + 48
        } else {
            n + 55
        }
    }
    out[0] = prefix[0];
    out[1] = prefix[1];
    let wide = value as i32;
    let mut d = (wide & 15) as u8;
    out[5] = digit(d);
    d = ((wide >> 4) & 15) as u8;
    out[4] = digit(d);
    d = ((wide >> 8) & 15) as u8;
    out[3] = digit(d);
    d = ((wide >> 12) & 15) as u8;
    let last = digit(d) as i32;
    out[2] = last as u8;
    out[6] = 0;
    last
}

/// Canon: the mode-stack push. Pushing mode 3 rotates the stack: the
/// old head becomes the second element and each subsequent element
/// shifts down until a zero slot or slot 9; when nothing shifted, the
/// state is set to 3 and the notify seam runs. Pushing any other mode
/// uses the first empty slot; a full stack returns -1; slot zero also
/// sets the state to 3 and notifies unless the mode is 1001, while
/// slot one notifies only when the head is 1001. The slot index is
/// returned.
pub fn push_mode<N: FnMut()>(modes: &mut [i32; 10], state: &mut i32, value: i32, mut notify: N) -> i32 {
    let mut index: i32;
    if value == 3 {
        let mut previous = modes[0];
        modes[0] = 3;
        index = 1;
        loop {
            let old = modes[index as usize];
            modes[index as usize] = previous;
            previous = old;
            if old == 0 {
                break;
            }
            index += 1;
            if index >= 9 {
                break;
            }
        }
        if index == 1 {
            *state = 3;
            notify();
        }
    } else {
        index = 0;
        while index < 10 && modes[index as usize] != 0 {
            index += 1;
        }
        if index >= 10 {
            return -1;
        }
        modes[index as usize] = value;
        if index == 0 {
            *state = 3;
            if value != 1001 {
                notify();
            }
        } else if index == 1 && modes[0] == 1001 {
            notify();
        }
    }
    index
}

/// Canon: clean the node list: walk from the head, for each node
/// destroy its text first and then delete the node (both recorded
/// here in walk order), then clear the head, tail, and last fields.
pub struct TextNode {
    pub text_destroyed: bool,
    pub deleted: bool,
}

pub fn clean_node_list(nodes: &mut Vec<TextNode>, head: &mut bool, tail: &mut bool, last: &mut bool) {
    for node in nodes.iter_mut() {
        node.text_destroyed = true;
        node.deleted = true;
    }
    nodes.clear();
    *last = false;
    *head = false;
    *tail = false;
}

/// Canon: the trait query with a cached id: the id is resolved once
/// from the shared name with default -1; the result is 1 only when
/// the id is non-zero, the object exists, and its trait check passes.
pub fn cached_trait_query<C: FnMut() -> i32, Q: FnMut(i32) -> bool>(
    cache: &mut Option<i32>,
    object_present: bool,
    mut resolve: C,
    mut query: Q,
) -> i32 {
    let id = match *cache {
        Some(v) => v,
        None => {
            let v = resolve();
            *cache = Some(v);
            v
        }
    };
    if id != 0 && object_present && query(id) {
        return 1;
    }
    0
}

/// Canon: compare two tiles: the left tile's flag (via the shared
/// trait id) sorts before a clear right flag (-1), a set right flag
/// sorts after a clear left (1); otherwise the name comparison of
/// the left and right names (trait 0xfc4) decides.
pub fn compare_tiles<C: FnMut(&str, &str) -> i32>(
    left_flag: bool,
    right_flag: bool,
    left_name: &str,
    right_name: &str,
    mut compare: C,
) -> i32 {
    let a = left_flag;
    let b = right_flag;
    if a {
        if !b {
            return -1;
        }
    } else if b {
        return 1;
    }
    compare(left_name, right_name)
}

/// Canon: evaluate both tiles' name values (right first, then left)
/// and pass them in left-then-right order to the comparison
/// operation, discarding its result.
pub fn evaluate_and_compare<V1: FnMut() -> i32, V2: FnMut() -> i32, C: FnMut(i32, i32)>(
    mut right_value: V1,
    mut left_value: V2,
    mut compare: C,
) {
    let r1 = right_value();
    let r2 = left_value();
    compare(r2, r1);
}

/// Canon: find an item in the list by position or by trait value.
/// An empty list (head has neither item nor next) yields nothing.
/// Positional mode walks counting from zero until the index matches.
/// Value mode walks until an item's trait value (trait 0xfac) equals
/// the index converted to float. The found item's payload is returned.
pub struct FindNode {
    pub item: Option<i32>,
    pub trait_value: f32,
}

pub fn find_item(nodes: &[FindNode], head_has_next: bool, index: u32, positional: bool) -> Option<i32> {
    let head_empty = !head_has_next && nodes.first().map(|n| n.item.is_none()).unwrap_or(true);
    if head_empty {
        return None;
    }
    if positional {
        let mut i = 0u32;
        for node in nodes {
            if i == index {
                return node.item;
            }
            i += 1;
        }
        return None;
    }
    let wanted = index as f32;
    for node in nodes {
        if node.item.is_some() && node.trait_value == wanted {
            return node.item;
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn zero_record_order_values() {
        let r = new_zero_record();
        assert_eq!(r.word14, -1);
        assert_eq!(r.word18, 1);
        assert_eq!(r.word00 + r.word08 + r.word10 + r.word1c, 0);
        assert_eq!(r.byte20 + r.byte21, 0);
    }

    #[test]
    fn global_guards() {
        let mut byte = 1u8;
        let target = 5u32;
        let calls = Cell::new(0);
        clear_state_when_armed(&mut byte, Some(&target), |v| { assert_eq!(v, 0); calls.set(1); });
        assert_eq!(byte, 0);
        assert_eq!(calls.get(), 1);
        let mut slot = true;
        destroy_shared_object(&mut slot, || calls.set(2));
        assert!(!slot);
        let mut ptr = Some(42usize);
        free_shared_pointer(&mut ptr, |p| assert_eq!(p, 42));
        assert_eq!(ptr, None);
        assert!(delete_object_by_id(3, |id| id == 3, || {}));
        assert!(!delete_object_by_id(4, |id| id == 3, || {}));
        assert_eq!(word_at_8_is_nonzero(0), 0);
        assert_eq!(word_at_8_is_nonzero(-1), 1);
        assert_eq!(global_word_at_0x80(None), 0);
        assert_eq!(global_word_at_0x80(Some(-7)), -7);
        assert_eq!(shared_manager_handle(Some(9)), Some(9));
    }

    #[test]
    fn tiles_and_switch() {
        let log = std::cell::RefCell::new(Vec::new());
        push_three_tile_values(|slot, id, v, f| log.borrow_mut().push((slot, id, v, f)));
        assert_eq!(log.borrow()[0], (2, 0xfa3, 0.0, 1));
        assert_eq!(log.borrow()[2].0, 0);
        enable_tile(true, |name, d| { assert_eq!((name, d), ("_enabled", -1)); 55 }, |id, v, b| {
            assert_eq!((id, v, b), (55, 1.0, true));
        });
        let mut fields = SwitchFields::default();
        write_field_by_id(&mut fields, 0xb, 10);
        write_field_by_id(&mut fields, 0xc, 20);
        write_field_by_id(&mut fields, 0xd, 30);
        assert_eq!((fields.field_28, fields.field_2c), (10, 20));
    }

    #[test]
    fn lookups_and_colour() {
        assert_eq!(find_and_query(5, |k| if k == 5 { Some(8) } else { None }, |t| t * 2), 16);
        assert_eq!(find_and_query(6, |_| None, |t| t), 0);
        assert!(find_and_apply(1, 3, |id| id == 1, |a| assert_eq!(a, 3)));
        let nodes = vec![None, Some(("alpha", 10)), Some(("beta", 20))];
        assert_eq!(find_item_by_name_hash(&nodes, 7, |n| if n == "beta" { 7 } else { 1 }), Some(20));
        assert_eq!(find_item_by_name_hash(&nodes, 9, |_| 1), None);
        let mut fallback = ColourValue { colour: 99 };
        set_current_colour(None, &mut fallback, 5);
        assert_eq!(fallback.colour, 5);
        let mut obj = ColourValue::default();
        set_current_colour(Some(&mut obj), &mut fallback, 6);
        assert_eq!(obj.colour, 6);
        let mut arr = vec![3usize, 5];
        add_unique_to_array(&mut arr, 5);
        add_unique_to_array(&mut arr, 7);
        add_unique_to_array(&mut arr, 0);
        assert_eq!(arr, vec![3, 5, 7]);
    }

    #[test]
    fn path_and_slots() {
        let mut buf = [0u8; 260];
        store_path_text(&mut buf, Some("abc"));
        assert_eq!(&buf[..4], b"abc\0");
        store_path_text(&mut buf, None);
        assert_eq!(buf[0], 0);
        assert!(path_contains_segment(|| "x\\Models\\y".to_string(), "\\model"));
        assert!(!path_contains_segment(|| "x\\Other\\y".to_string(), "\\model"));
        assert!(!path_contains_segment(|| String::new(), "\\model"));
        let mut values = [0u32; 30];
        store_value_at_slot(&mut values, 0, 9);
        store_value_at_slot(&mut values, 29, 9);
        store_value_at_slot(&mut values, 30, 9);
        assert_eq!(values[0], 0);
        assert_eq!(values[29], 9);
        assert_eq!(half_aspect_plus_offset(100.0, 3.0), 53);
    }

    #[test]
    fn counter_and_modes() {
        let mut st = CounterState { current: 50, delta: 10, x: 1, y: 2, enabled: 1 };
        update_counter(&mut st, 7, 20, |_, _, _, _, _, sv, _| assert_eq!(sv, 7), || {}, |v| assert_eq!(v, 0));
        assert_eq!(st.delta, 50);
        let mut modes = [0i32; 10];
        let mut state = 0i32;
        let notes = Cell::new(0);
        assert_eq!(push_mode(&mut modes, &mut state, 5, || notes.set(notes.get() + 1)), 0);
        assert_eq!(state, 3);
        assert_eq!(push_mode(&mut modes, &mut state, 7, || notes.set(notes.get() + 1)), 1);
        assert_eq!(push_mode(&mut modes, &mut state, 3, || notes.set(notes.get() + 1)), 2);
        assert_eq!(modes[0], 3);
        assert_eq!(modes[1], 5);
        assert_eq!(modes[2], 7);
    }

    #[test]
    fn hex_and_list_and_compare() {
        let mut out = [0u8; 7];
        let last = format_hex_value(0x1a2b, [b'0', b'x'], &mut out);
        assert_eq!(&out[..6], b"0x1A2B");
        assert_eq!(out[6], 0);
        assert_eq!(last, b'1' as i32);
        let mut nodes = vec![TextNode { text_destroyed: false, deleted: false }];
        let (mut h, mut t, mut l) = (true, true, true);
        clean_node_list(&mut nodes, &mut h, &mut t, &mut l);
        assert!(nodes.is_empty() && !h && !t && !l);
        assert_eq!(compare_tiles(true, false, "a", "b", |a, b| if a < b { -1 } else if a > b { 1 } else { 0 }), -1);
        assert_eq!(compare_tiles(false, true, "a", "b", |a, b| if a < b { -1 } else if a > b { 1 } else { 0 }), 1);
        let order = std::cell::RefCell::new(Vec::new());
        evaluate_and_compare(|| { order.borrow_mut().push(1); 10 }, || { order.borrow_mut().push(2); 20 }, |a, b| {
            assert_eq!((a, b), (20, 10));
        });
        let list = vec![FindNode { item: Some(3), trait_value: 2.0 }, FindNode { item: Some(4), trait_value: 5.0 }];
        assert_eq!(find_item(&list, true, 1, true), Some(4));
        assert_eq!(find_item(&list, true, 5, false), Some(4));
        assert_eq!(find_item(&list, true, 9, false), None);
        let mut cache = None;
        assert_eq!(cached_trait_query(&mut cache, true, || 12, |id| id == 12), 1);
        assert_eq!(cached_trait_query(&mut cache, true, || panic!("cached"), |_| false), 0);
        let mut slot = None;
        assert_eq!(get_or_create_list(&mut slot, || 44), 44);
        assert_eq!(get_or_create_list(&mut slot, || panic!("exists")), 44);
    }
}
