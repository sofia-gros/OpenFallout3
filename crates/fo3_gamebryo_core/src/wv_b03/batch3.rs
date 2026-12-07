//! Third batch: archive-table helpers, key comparisons, the partition
//! sort, seek/read arithmetic, and reference-count holder operations.
//! Global mode words and heap operations are named seams.

/// Virtual dispatch forward: slot 40 is invoked with (0, value); the
/// second argument of the wrapper itself is unused.
pub fn dispatch_slot40(value: u32, slot40: &mut dyn FnMut(u32, u32)) {
    slot40(0, value);
}

/// Eight-byte key comparison. When this key's third byte masked by
/// 0x7f equals 0x2a, only the packed bit fields are compared; otherwise
/// the word at offset 4 decides, then byte 2, then the bit fields.
/// The bit field of a key is ((b3 >> 5) & 4) + ((b0 >> 6) & 2) + (b1 >> 7),
/// computed in unsigned-char arithmetic.
#[derive(Clone, Copy, PartialEq)]
pub struct Key8 {
    pub b0: u8,
    pub b1: u8,
    pub b2: u8,
    pub b3: u8,
    pub word_at_04: u32,
}

fn key_bits(key: &Key8) -> u8 {
    let mut k = (key.b3 >> 5) & 4;
    k = k.wrapping_add((key.b0 >> 6) & 2);
    k = k.wrapping_add(key.b1 >> 7);
    k
}

pub fn compare_keys(this: &Key8, other: &Key8) -> i32 {
    if (this.b3 & 0x7f) == 0x2a {
        let kb = key_bits(other);
        let ka = key_bits(this);
        return (ka != kb) as i32;
    }
    let ov = other.word_at_04;
    if this.word_at_04 < ov {
        return -1;
    }
    if this.word_at_04 > ov {
        return 1;
    }
    if this.b2 != other.b2 {
        return 1;
    }
    let kb = key_bits(other);
    let ka = key_bits(this);
    (ka != kb) as i32
}

/// Mode-dependent flag read (mode word supplied by the caller):
/// mode 1 reads bit 4 of the flags word; any other mode reports
/// whether the mode word itself is non-zero.
pub fn flag_by_mode_bit4(flags: u32, mode: i32) -> u8 {
    if mode == 1 {
        return ((flags >> 4) & 1) as u8;
    }
    (mode != 0) as u8
}

/// Mode-dependent flag read: mode 1 tests bit 0x20 of the flags word.
pub fn flag_by_mode_bit20(flags: u32, mode: u32) -> bool {
    if mode == 1 {
        return (flags & 0x20) != 0;
    }
    mode != 0
}

/// Composite availability check over the three mode words and the two
/// sibling flag reads (bit-4 and bit-20 variants above).
pub fn availability_check(
    flags: u32,
    global_block_a: bool,
    global_block_b: bool,
    mode_word_main: i32,
    mode_word_bit4: i32,
    mode_word_bit20: u32,
) -> i32 {
    if !global_block_a && !global_block_b {
        let bit7 = ((flags >> 7) & 1) != 0;
        if !bit7 {
            let mode = mode_word_main;
            let busy = if mode == 1 {
                ((flags >> 3) & (mode as u32)) != 0
            } else {
                mode != 0
            };
            if !busy
                && flag_by_mode_bit4(flags, mode_word_bit4) == 0
                && !flag_by_mode_bit20(flags, mode_word_bit20)
            {
                return 0;
            }
        }
    }
    1
}

/// Hoare-partition quicksort over 64-bit sort keys, recursing on both
/// sides of the placed pivot exactly as the original does.
fn compare_u64(a: u64, b: u64) -> i32 {
    if a < b {
        -1
    } else if a > b {
        1
    } else {
        0
    }
}

pub fn quicksort_keys(entries: &mut [u64], left: i32, right: i32) {
    let e = left;
    let l = right;
    let mut left = left;
    let mut right = right;
    let pivot = entries[left as usize];
    while left < right {
        loop {
            let p = compare_u64(entries[right as usize], pivot);
            if p >= 0 && left < right {
                right -= 1;
            } else {
                break;
            }
        }
        if left != right {
            entries[left as usize] = entries[right as usize];
            left += 1;
        }
        loop {
            let p = compare_u64(entries[left as usize], pivot);
            if p <= 0 && left < right {
                left += 1;
            } else {
                break;
            }
        }
        if left != right {
            entries[right as usize] = entries[left as usize];
            right -= 1;
        }
    }
    entries[left as usize] = pivot;
    let c = left;
    let left = e;
    let right = l;
    if left < c {
        quicksort_keys(entries, left, c - 1);
    }
    if right > c {
        quicksort_keys(entries, c + 1, right);
    }
}

/// Binary search over the 26-entry archive-name table (case
/// insensitive). A leading '.' is skipped (one char, or two when the
/// second char is the dot). Returns the entry's stored int on a match,
/// 256 otherwise.
pub fn archive_name_lookup(name: &str, table: &[(&str, i32); 26]) -> i32 {
    let bytes = name.as_bytes();
    let mut name = name;
    if bytes.first() == Some(&b'.') {
        name = &name[1..];
    } else if bytes.get(1) == Some(&b'.') {
        name = &name[2..];
    }
    let mut lo: u32 = 0;
    let mut hi: u32 = 26;
    let mut mid: u32 = 0;
    let mut cmp: i32;
    loop {
        let half = (hi - lo) >> 1;
        mid = lo + half;
        cmp = compare_case_insensitive(name, table[mid as usize].0);
        if cmp > 0 {
            lo = mid;
        } else if cmp >= 0 {
            break;
        } else {
            hi = mid;
        }
        if half == 0 {
            break;
        }
    }
    if cmp == 0 {
        return table[mid as usize].1;
    }
    256
}

fn compare_case_insensitive(a: &str, b: &str) -> i32 {
    let ab = a.as_bytes();
    let bb = b.as_bytes();
    let n = ab.len().max(bb.len());
    for i in 0..n {
        let ca = ab.get(i).copied().unwrap_or(0).to_ascii_lowercase();
        let cb = bb.get(i).copied().unwrap_or(0).to_ascii_lowercase();
        if ca != cb {
            return ca as i32 - cb as i32;
        }
    }
    0
}

/// Owned-pointer release: unless flag bit 2 is set, both pointers are
/// freed through the heap seam (when present) and cleared; flag bit 4
/// is always cleared afterwards.
pub struct OwnedNames {
    pub flags: u8,
    pub names: Option<usize>,
    pub extra: Option<usize>,
}

pub fn release_owned_names(state: &mut OwnedNames, heap_free: &mut dyn FnMut(usize)) {
    if (state.flags & 4) == 0 {
        if let Some(names) = state.names {
            heap_free(names);
        }
        if let Some(extra) = state.extra {
            heap_free(extra);
        }
        state.names = None;
        state.extra = None;
    }
    state.flags &= !0x10;
}

/// Pointer-array release: unless flag bit 2 is set, the single pointer
/// is freed and cleared; then, when the array pointer is present and
/// the argument flag is false, each of the `count` elements is freed,
/// the array freed, and its pointer cleared. Flag bit 5 is always
/// cleared at the end.
pub struct PointerArray {
    pub flag_byte: u8,
    pub count: u32,
    pub single: Option<usize>,
    pub array: Option<Vec<usize>>,
    pub array_token: usize,
}

pub fn release_pointer_array(
    state: &mut PointerArray,
    keep_array: bool,
    heap_free: &mut dyn FnMut(usize),
) {
    if (state.flag_byte & 4) == 0 {
        if let Some(single) = state.single {
            heap_free(single);
        }
        state.single = None;
        if state.array.is_some() && !keep_array {
            let array = state.array.as_ref().unwrap();
            for i in 0..state.count {
                let element = array[i as usize];
                heap_free(element);
            }
            let token = state.array_token;
            heap_free(token);
            state.array = None;
        }
    }
    state.flag_byte &= 0xdf;
}

/// Entry-array release: unless the static flag (bit 2) is set, every
/// entry's memory is freed in order, then the array itself; the entry
/// pointer is cleared in all non-static cases.
pub struct EntryArray {
    pub flags: u8,
    pub count: u32,
    pub entries: Option<Vec<usize>>,
    pub entries_token: usize,
}

pub fn release_entry_array(state: &mut EntryArray, heap_free: &mut dyn FnMut(usize)) {
    if (state.flags & 4) == 0 {
        if let Some(entries) = &state.entries {
            for p in 0..state.count {
                let mem = entries[p as usize];
                heap_free(mem);
            }
            let token = state.entries_token;
            heap_free(token);
        }
        state.entries = None;
    }
}

/// Loose-file check for one archive entry: when the global loose flag
/// is set and the entry is unchecked, the path "Data\" + name is probed
/// through the access seam; success zeroes the entry offset, failure
/// marks the entry checked.
pub struct LooseEntry {
    pub size_flags: u32,
    pub elapsed: u32,
}

pub fn check_loose_file(
    entry: &mut LooseEntry,
    loose_enabled: bool,
    name: Option<&str>,
    access: &mut dyn FnMut(&str, i32) -> i32,
) -> bool {
    if loose_enabled && (entry.size_flags & 0x8000_0000) == 0 {
        if let Some(name) = name {
            let mut path = String::from("Data\\");
            path.push_str(name);
            if access(&path, 0) != -1 {
                entry.elapsed = (0 & 0x7fff_ffff) | (entry.elapsed & 0x8000_0000);
                return true;
            }
        }
        entry.size_flags |= 0x8000_0000;
    }
    false
}

/// Entry-type compatibility: unless ignored, the entry's compression
/// bit (top bit of its size) must match the archive's type bit 3; the
/// masked size must be non-zero.
pub fn entry_type_matches(entry_size: u32, entry_type: u8, ignore: bool) -> bool {
    if !ignore {
        let compressed = (entry_size & 0x8000_0000) != 0;
        if compressed != ((entry_type & 8) != 0) {
            return false;
        }
    }
    if (entry_size & 0x7fff_ffff) == 0 {
        return false;
    }
    true
}

/// Seek arithmetic: mode 1 advances from the current position, mode 2
/// backs in from the limit, anything else seeks absolutely; each is
/// clamped to the limit. The absolute counter advances by the signed
/// movement (wrapping), and the overflow seam fires when it passes
/// the size.
pub struct SeekState {
    pub size: u32,
    pub absolute: u32,
    pub position: u32,
    pub limit: u32,
}

pub fn seek_stream_position(state: &mut SeekState, offset: i32, mode: i32, overflow: &mut dyn FnMut()) {
    let old = state.position;
    match mode {
        1 => {
            state.position = state.position.wrapping_add(offset as u32);
            if state.position > state.limit {
                state.position = state.limit;
            }
        }
        2 => {
            let mut n = if offset < 0 {
                offset.unsigned_abs()
            } else {
                offset as u32
            };
            if n > state.limit {
                n = state.limit;
            }
            state.position = state.limit - n;
        }
        _ => {
            let mut n = offset as u32;
            if n > state.limit {
                n = state.limit;
            }
            state.position = n;
        }
    }
    state.absolute = state
        .absolute
        .wrapping_add(state.position.wrapping_sub(old));
    if state.absolute > state.size {
        overflow();
    }
}

/// Read with clamping against the stream size (distinct from the
/// limit-based variant): the count is cut to size - pos, the read seam
/// runs, pos advances by its result, which is also returned.
pub struct SizedStream {
    pub pos: u32,
    pub size: u32,
}

pub fn sized_read(
    stream: &mut SizedStream,
    buffer: &mut [u8],
    count: u32,
    read: &mut dyn FnMut(&mut [u8], u32) -> i32,
) -> i32 {
    let mut count = count;
    if count.wrapping_add(stream.pos) > stream.size {
        count = stream.size.wrapping_sub(stream.pos);
    }
    let r = read(buffer, count);
    stream.pos = stream.pos.wrapping_add(r as u32);
    r
}

/// Lazy buffer creation: when the buffer word is zero, the cursors
/// reset and a buffer of the configured size is allocated (when the
/// size is positive); the ready byte is set. Always returns 1.
pub struct LazyBuffer {
    pub size_at_10: u32,
    pub field_at_14: i32,
    pub buffer_at_18: i32,
    pub buffer_at_20: i32,
    pub ready_at_2c: u8,
}

pub fn ensure_lazy_buffer(state: &mut LazyBuffer, allocate: &mut dyn FnMut(u32) -> i32) -> u8 {
    if state.buffer_at_20 == 0 {
        let value = state.size_at_10;
        state.buffer_at_18 = 0;
        state.field_at_14 = 0;
        state.buffer_at_20 = 0;
        if value > 0 {
            state.buffer_at_20 = allocate(value);
        }
        state.ready_at_2c = 1;
        return 1;
    }
    1
}

/// Reference holder assignment: stores the archive token and, when
/// present, increments its reference count through the seam.
pub fn holder_assign(
    holder: &mut Option<usize>,
    value: Option<usize>,
    increment: &mut dyn FnMut(usize),
) {
    *holder = value;
    if let Some(value) = value {
        increment(value);
    }
}

/// Reference holder release: when an archive is held, its counter is
/// decremented through the seam and destroyed at zero.
pub fn holder_release(
    holder: &Option<usize>,
    decrement: &mut dyn FnMut(usize) -> i32,
    destroy: &mut dyn FnMut(usize),
) {
    if let Some(archive) = holder {
        if decrement(*archive) == 0 {
            destroy(*archive);
        }
    }
}

/// Smart-pointer assignment: on a change, the old object is
/// decremented (and deleted at zero) before the new one is stored and
/// incremented.
pub fn ref_pointer_assign(
    current: &mut Option<usize>,
    other: Option<usize>,
    decrement: &mut dyn FnMut(usize) -> i32,
    delete: &mut dyn FnMut(usize),
    increment: &mut dyn FnMut(usize),
) {
    if *current != other {
        if let Some(old) = *current {
            if decrement(old) == 0 {
                delete(old);
            }
        }
        *current = other;
        if let Some(new) = *current {
            increment(new);
        }
    }
}

/// Holder destruction: runs the cleanup seam; the held archive is
/// released by the member's own destruction in the original.
pub fn destroy_holder(cleanup: &mut dyn FnMut()) {
    cleanup();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lazy_buffer_ready_set_even_without_allocation() {
        // Canon (verified against the binary): the ready byte is set
        // whenever the buffer slot was empty, including when the
        // size is zero and no allocation happens.
        let mut state = LazyBuffer {
            size_at_10: 0,
            field_at_14: 9,
            buffer_at_18: 9,
            buffer_at_20: 0,
            ready_at_2c: 0,
        };
        let r = ensure_lazy_buffer(&mut state, &mut |_| panic!("no allocation expected"));
        assert_eq!(r, 1);
        assert_eq!(state.ready_at_2c, 1);
        assert_eq!(state.buffer_at_20, 0);
    }

    #[test]
    fn key_compare_paths() {
        let a = Key8 { b0: 0, b1: 0, b2: 5, b3: 0x2a, word_at_04: 1 };
        let b = Key8 { b0: 0, b1: 0, b2: 9, b3: 0x2a, word_at_04: 2 };
        assert_eq!(compare_keys(&a, &b), 0);
        let c = Key8 { b0: 0, b1: 0, b2: 5, b3: 0x10, word_at_04: 1 };
        let d = Key8 { b0: 0, b1: 0, b2: 5, b3: 0x10, word_at_04: 2 };
        assert_eq!(compare_keys(&c, &d), -1);
        assert_eq!(compare_keys(&d, &c), 1);
    }

    #[test]
    fn sort_works() {
        let mut v = vec![5u64, 1, 4, 2, 3, 9, 0, 7, 7, 6];
        let n = v.len() as i32 - 1;
        quicksort_keys(&mut v, 0, n);
        assert_eq!(v, vec![0, 1, 2, 3, 4, 5, 6, 7, 7, 9]);
    }

    #[test]
    fn name_lookup() {
        let mut entries: [(&str, i32); 26] = [("", 0); 26];
        entries[0] = ("aaa", 10);
        entries[13] = ("mmm", 20);
        entries[25] = ("zzz", 30);
        assert_eq!(archive_name_lookup("mmm", &entries), 20);
        assert_eq!(archive_name_lookup(".mmm", &entries), 20);
        assert_eq!(archive_name_lookup("qqq", &entries), 256);
    }

    #[test]
    fn seek_modes() {
        let mut s = SeekState { size: 1000, absolute: 0, position: 10, limit: 100 };
        seek_stream_position(&mut s, 50, 1, &mut || {});
        assert_eq!(s.position, 60);
        seek_stream_position(&mut s, -30, 2, &mut || {});
        assert_eq!(s.position, 70);
        seek_stream_position(&mut s, 500, 0, &mut || {});
        assert_eq!(s.position, 100);
        assert_eq!(s.absolute, 50 + 10 + 30);
    }

    #[test]
    fn loose_and_type_checks() {
        let mut e = LooseEntry { size_flags: 0, elapsed: 0x8000_0005 };
        assert!(check_loose_file(&mut e, true, Some("x.bsa"), &mut |path, mode| {
            assert_eq!(path, "Data\\x.bsa");
            assert_eq!(mode, 0);
            0
        }));
        assert_eq!(e.elapsed, 0x8000_0000);
        let mut e2 = LooseEntry { size_flags: 0, elapsed: 0 };
        assert!(!check_loose_file(&mut e2, true, Some("y"), &mut |_, _| -1));
        assert_eq!(e2.size_flags & 0x8000_0000, 0x8000_0000);
        assert!(entry_type_matches(0x8000_0010, 8, false));
        assert!(!entry_type_matches(0x8000_0010, 0, false));
        assert!(!entry_type_matches(0x8000_0000, 8, false));
        assert!(entry_type_matches(0x10, 8, true));
    }

    #[test]
    fn ref_pointer_assign_counts() {
        use std::cell::RefCell;
        let events = RefCell::new(Vec::new());
        let mut current = Some(1usize);
        ref_pointer_assign(
            &mut current,
            Some(2),
            &mut |o| { events.borrow_mut().push(('d', o)); 1 },
            &mut |o| events.borrow_mut().push(('x', o)),
            &mut |o| events.borrow_mut().push(('i', o)),
        );
        assert_eq!(current, Some(2));
        assert_eq!(*events.borrow(), vec![('d', 1), ('i', 2)]);
    }
}
