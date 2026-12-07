//! Small bodies built around named seams: table-pointer stores with a
//! following member call, manager forwards, and field release helpers.
//! Table identities are caller-supplied tokens; the stores and the call
//! order are the traced behaviour.

use crate::wv_b03::events::PostSink;

/// Destructor-style reset: installs the first table token, releases the
/// two owned pointers when not borrowed, then installs the second token.
pub struct OwnedPair {
    pub table: usize,
    pub first: usize,
    pub second: usize,
    pub borrowed: bool,
}

pub fn reset_owned_pair(
    state: &mut OwnedPair,
    first_table: usize,
    second_table: usize,
    release: &mut dyn FnMut(usize),
) {
    state.table = first_table;
    if !state.borrowed {
        release(state.first);
        release(state.second);
    }
    state.table = second_table;
}

/// Installs a table token, then runs the member reset seam.
pub struct TableAndMember {
    pub table: usize,
}

pub fn install_table_then_reset_member(
    state: &mut TableAndMember,
    table_token: usize,
    member_reset: &mut dyn FnMut(),
) {
    state.table = table_token;
    member_reset();
}

/// Installs a table token and clears the state word at offset 0x44.
pub struct SoundState {
    pub table: usize,
    pub state_at_44: u32,
}

pub fn install_table_and_clear_state(state: &mut SoundState, table_token: usize) {
    state.table = table_token;
    state.state_at_44 = 0;
}

/// Obtains the manager object for the argument (seam) and runs its
/// refresh method (seam) on it.
pub fn forward_refresh_to_manager(
    arg: i32,
    obtain: &mut dyn FnMut(i32) -> usize,
    refresh: &mut dyn FnMut(usize),
) {
    let object = obtain(arg);
    refresh(object);
}

/// Obtains the target for (handle, context) and runs its update seam.
pub fn forward_update_to_target(
    handle: i32,
    context: i32,
    obtain: &mut dyn FnMut(i32, i32) -> usize,
    update: &mut dyn FnMut(usize),
) {
    let target = obtain(handle, context);
    update(target);
}

/// Obtains the manager and posts event 13 with value 1 through it.
pub struct ManagerPoster {
    pub post_target: usize,
}

pub fn obtain_and_post_ready(
    obtain: &mut dyn FnMut() -> usize,
    post: PostSink,
    triple: [i32; 3],
) {
    let _manager = obtain();
    post(13, 1, 0, 0, None, triple);
}

/// Stream read with clamping: the count is limited to the bytes between
/// the current position and the limit, the read seam runs, and the
/// position advances by the amount actually read.
pub struct ClampStream {
    pub position: u32,
    pub limit: u32,
}

pub fn clamped_read(
    stream: &mut ClampStream,
    destination: &mut [u8],
    count: u32,
    read: &mut dyn FnMut(&mut [u8], u32) -> u32,
) {
    let pos = stream.position;
    let limit = stream.limit;
    let mut count = count;
    if pos.wrapping_add(count) > limit {
        count = limit.wrapping_sub(pos);
    }
    let n = read(destination, count);
    stream.position = pos.wrapping_add(n);
}

/// Resize dispatch: shrinking (or same size) goes to the shrink seam
/// with fill -1; growing goes to the grow seam with the difference and
/// fill 0.
pub fn resize_dispatch(
    size: u32,
    target: u32,
    shrink: &mut dyn FnMut(u32, i32),
    grow: &mut dyn FnMut(u32, i32),
) {
    if target <= size {
        shrink(target, -1);
    } else {
        grow(target - size, 0);
    }
}

/// Archive chain: the lookup seam must succeed and fill the index,
/// then the open seam runs with that index; success requires both.
pub fn lookup_then_open(
    a: i32,
    b: i32,
    index: &mut i32,
    d: i32,
    e: i32,
    lookup: &mut dyn FnMut(i32, &mut i32, i32) -> bool,
    open: &mut dyn FnMut(i32, i32, i32, i32, i32) -> bool,
) -> bool {
    if lookup(a, index, e) && open(*index, b, d, e, 0) {
        return true;
    }
    false
}

/// Archive slot call: picks the primary slot's pointer when present,
/// otherwise the secondary slot's; a present pointer is called with the
/// three arguments and its result returned, else 0.
pub fn call_archive_slot(
    primary: &[Option<usize>],
    secondary: &[Option<usize>],
    idx: usize,
    a: u32,
    b: u32,
    c: u32,
    call: &mut dyn FnMut(usize, u32, u32, u32) -> i32,
) -> i32 {
    let mut result = 0;
    let held = if primary[idx].is_some() {
        primary[idx]
    } else {
        secondary[idx]
    };
    if let Some(pointer) = held {
        result = call(pointer, a, b, c);
    }
    result
}

/// Path equality: both paths are normalised by the seam into scratch
/// buffers, then compared by the compare seam; equality is result 1.
pub fn paths_equal(
    a: &str,
    b: &str,
    normalize: &mut dyn FnMut(&str) -> String,
    compare: &mut dyn FnMut(&str, &str) -> i32,
) -> bool {
    let first = normalize(a);
    let second = normalize(b);
    compare(&first, &second) == 1
}

/// Field release: when the live byte at 0x2c and the handle at 0x24 are
/// both set, the two global seams run (the second with the handle);
/// then the heap seam frees the pointer at 0x20 and both fields clear.
pub struct ReleaseFields {
    pub pointer_at_20: usize,
    pub handle_at_24: usize,
    pub live_at_2c: u8,
}

pub fn release_fields(
    state: &mut ReleaseFields,
    global_first: &mut dyn FnMut(),
    global_second: &mut dyn FnMut(usize),
    heap_free: &mut dyn FnMut(usize),
) {
    if state.live_at_2c != 0 && state.handle_at_24 != 0 {
        global_first();
        global_second(state.handle_at_24);
    }
    heap_free(state.pointer_at_20);
    state.pointer_at_20 = 0;
    state.handle_at_24 = 0;
}

/// Removes `amount` elements at `index` from the string-pointer array:
/// the tail beyond the removed range is shifted by moving the last
/// `move` elements over the gap, where move = min(tail, amount).
pub fn array_remove(data: &mut Vec<usize>, index: usize, amount: usize) {
    let count = data.len();
    let tail = count - index - amount;
    let mv = if tail < amount { tail } else { amount };
    let src = count - mv;
    for j in 0..mv {
        data[index + j] = data[src + j];
    }
    data.truncate(count - amount);
}

/// String-array destructor: walks the array backwards, freeing each
/// element through the heap seam and removing it; afterwards clears
/// the shared current-instance slot when it names this array.
pub fn destroy_string_array(
    data: &mut Vec<usize>,
    self_id: usize,
    current: &mut usize,
    heap_free: &mut dyn FnMut(usize),
) {
    let mut i = data.len();
    while i > 0 {
        i -= 1;
        let item = data[i];
        heap_free(item);
        array_remove(data, i, 1);
    }
    if *current == self_id {
        *current = 0;
    }
}

/// Tick accumulator: when the paused bit (bit 0 of the byte at 0x08) is
/// clear, the elapsed ticks since the last call accumulate; the last
/// tick stamp always updates.
pub struct TickAccumulator {
    pub accumulated: u32,
    pub last_tick: u32,
    pub flags_at_08: u8,
}

pub fn accumulate_ticks(state: &mut TickAccumulator, now: u32) {
    if (state.flags_at_08 & 1) == 0 {
        state.accumulated = state
            .accumulated
            .wrapping_add(now.wrapping_sub(state.last_tick));
    }
    state.last_tick = now;
}

/// Callback-pair selection: a non-zero low byte of the value goes to
/// the mode seam; zero installs the read/write callback token pair.
pub struct CallbackPair {
    pub first: u8,
    pub second: u8,
}

pub const READ_CALLBACK_TOKEN: u8 = 1;
pub const WRITE_CALLBACK_TOKEN: u8 = 2;

pub fn select_callback_pair(
    pair: &mut CallbackPair,
    value: i32,
    set_mode: &mut dyn FnMut(i32),
) {
    if (value as u8) != 0 {
        set_mode(value);
    } else {
        pair.first = READ_CALLBACK_TOKEN;
        pair.second = WRITE_CALLBACK_TOKEN;
    }
}

/// Copy construction: the six-word base is copied, then the text.
#[derive(Clone, PartialEq, Debug)]
pub struct CopyObject {
    pub base: [u32; 6],
    pub text: String,
}

pub fn copy_object(other: &CopyObject) -> CopyObject {
    CopyObject {
        base: other.base,
        text: other.text.clone(),
    }
}

/// Diagnostic report forward: returns the report seam's result for the
/// shared format string (supplied), file and line.
pub fn report_diagnostic(
    format: &str,
    file: &str,
    line: i32,
    report: &mut dyn FnMut(&str, &str, i32) -> i32,
) -> i32 {
    report(format, file, line)
}

/// Character conversion: the signed char widens to int; when the shared
/// flag's bit 0 is clear, the conversion seam runs and its result is
/// truncated to an unsigned byte before widening again.
pub fn convert_char(value: i8, shared_flag: u32, convert: &mut dyn FnMut(i32) -> i32) -> i32 {
    let mut result = value as i32;
    if (shared_flag & 1) == 0 {
        result = convert(result) as u8 as i32;
    }
    result
}

/// Randomizer construction guard: when the shared byte is zero the
/// initialise seam runs with -1; the object itself is returned (here:
/// unit, standing for the object).
pub fn ensure_randomizer(shared_byte: u8, initialise: &mut dyn FnMut(i32)) {
    if shared_byte == 0 {
        initialise(-1);
    }
}

/// File-existence probe: the find seam returns a handle token when a
/// match exists; the close seam then runs and the result is true.
pub fn file_exists(
    pattern: &str,
    find_first: &mut dyn FnMut(&str) -> Option<usize>,
    close: &mut dyn FnMut(usize),
) -> bool {
    let handle = find_first(pattern);
    let found;
    if let Some(handle) = handle {
        found = true;
        close(handle);
    } else {
        found = false;
    }
    found
}

/// File-time probe: on a successful find, the write time is copied out
/// and the handle closed; otherwise false and the output untouched.
pub fn file_write_time(
    path: &str,
    find_first: &mut dyn FnMut(&str) -> Option<(usize, (u32, u32))>,
    close: &mut dyn FnMut(usize),
    out: &mut (u32, u32),
) -> bool {
    match find_first(path) {
        Some((handle, write_time)) => {
            *out = write_time;
            close(handle);
            true
        }
        None => false,
    }
}

/// Audio path prefixing: names starting with "fx" or "song" are
/// rewritten under the data sound folder; anything else is untouched.
pub fn prefix_audio_path(name: &mut String) {
    let bytes = name.as_bytes();
    let at = |i: usize| -> u8 { *bytes.get(i).unwrap_or(&0) };
    if (at(0) == b'f' && at(1) == b'x')
        || (at(0) == b's' && at(1) == b'o' && at(2) == b'n' && at(3) == b'g')
    {
        let buffer = name.clone();
        *name = String::from("data\\sound\\");
        name.push_str(&buffer);
    }
}

/// Offset value slot: the slot at byte offset 0x36 of the object is
/// handed to the helper seam with the mode; a missing slot yields false.
pub fn call_with_offset_slot(
    slot: Option<&mut i32>,
    mode: i32,
    helper: &mut dyn FnMut(&mut i32, i32) -> bool,
) -> bool {
    match slot {
        Some(value) => helper(value, mode),
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn owned_pair_reset_order() {
        let mut log = Vec::new();
        let mut state = OwnedPair {
            table: 0,
            first: 11,
            second: 22,
            borrowed: false,
        };
        reset_owned_pair(&mut state, 100, 200, &mut |p| log.push(p));
        assert_eq!(log, vec![11, 22]);
        assert_eq!(state.table, 200);
        log.clear();
        state.borrowed = true;
        reset_owned_pair(&mut state, 100, 200, &mut |p| log.push(p));
        assert!(log.is_empty());
    }

    #[test]
    fn clamped_read_limits_and_advances() {
        let mut s = ClampStream {
            position: 90,
            limit: 100,
        };
        let mut dest = [0u8; 64];
        let mut seen = 0;
        clamped_read(&mut s, &mut dest, 32, &mut |_d, n| {
            seen = n;
            n - 2
        });
        assert_eq!(seen, 10);
        assert_eq!(s.position, 98);
    }

    #[test]
    fn resize_branches() {
        use std::cell::RefCell;
        let calls = RefCell::new(Vec::new());
        resize_dispatch(
            10,
            8,
            &mut |t, f| calls.borrow_mut().push(('s', t, f)),
            &mut |t, f| calls.borrow_mut().push(('g', t, f)),
        );
        resize_dispatch(
            10,
            14,
            &mut |t, f| calls.borrow_mut().push(('s', t, f)),
            &mut |t, f| calls.borrow_mut().push(('g', t, f)),
        );
        assert_eq!(*calls.borrow(), vec![('s', 8, -1), ('g', 4, 0)]);
    }

    #[test]
    fn archive_chain_short_circuits() {
        let mut idx = 0;
        let mut open_calls = 0;
        let r = lookup_then_open(
            1,
            2,
            &mut idx,
            3,
            4,
            &mut |_a, i, _e| {
                *i = 55;
                true
            },
            &mut |v, _b, _d, _e, z| {
                open_calls += 1;
                v == 55 && z == 0
            },
        );
        assert!(r);
        assert_eq!(open_calls, 1);
        let r2 = lookup_then_open(
            1,
            2,
            &mut idx,
            3,
            4,
            &mut |_a, _i, _e| false,
            &mut |_v, _b, _d, _e, _z| {
                open_calls += 1;
                true
            },
        );
        assert!(!r2);
        assert_eq!(open_calls, 1);
    }

    #[test]
    fn slot_call_fallback() {
        let primary = [None, Some(7)];
        let secondary = [Some(9), None];
        let mut call = |p: usize, a: u32, _b: u32, _c: u32| (p + a as usize) as i32;
        assert_eq!(call_archive_slot(&primary, &secondary, 0, 1, 0, 0, &mut call), 10);
        assert_eq!(call_archive_slot(&primary, &secondary, 1, 1, 0, 0, &mut call), 8);
    }

    #[test]
    fn string_array_destroy_backwards() {
        let mut data = vec![10, 20, 30];
        let mut freed = Vec::new();
        let mut current = 42usize;
        destroy_string_array(&mut data, 42, &mut current, &mut |p| freed.push(p));
        assert_eq!(freed, vec![30, 20, 10]);
        assert!(data.is_empty());
        assert_eq!(current, 0);
    }

    #[test]
    fn tick_accumulation_respects_pause_bit() {
        let mut s = TickAccumulator {
            accumulated: 5,
            last_tick: 100,
            flags_at_08: 0,
        };
        accumulate_ticks(&mut s, 130);
        assert_eq!(s.accumulated, 35);
        assert_eq!(s.last_tick, 130);
        s.flags_at_08 = 1;
        accumulate_ticks(&mut s, 200);
        assert_eq!(s.accumulated, 35);
        assert_eq!(s.last_tick, 200);
    }

    #[test]
    fn misc_small_behaviours() {
        // callback pair
        let mut pair = CallbackPair { first: 0, second: 0 };
        let mut modes = Vec::new();
        select_callback_pair(&mut pair, 0, &mut |v| modes.push(v));
        assert_eq!((pair.first, pair.second), (1, 2));
        select_callback_pair(&mut pair, 9, &mut |v| modes.push(v));
        assert_eq!(modes, vec![9]);
        // convert char
        assert_eq!(convert_char(-1, 1, &mut |_| 65), -1);
        assert_eq!(convert_char(97, 0, &mut |_| 321), 65);
        // audio prefix
        let mut n = String::from("fx_hit");
        prefix_audio_path(&mut n);
        assert_eq!(n, "data\\sound\\fx_hit");
        let mut n2 = String::from("song_main");
        prefix_audio_path(&mut n2);
        assert_eq!(n2, "data\\sound\\song_main");
        let mut n3 = String::from("voice_x");
        prefix_audio_path(&mut n3);
        assert_eq!(n3, "voice_x");
        // file probes
        assert!(file_exists("x", &mut |_| Some(3), &mut |_| {}));
        assert!(!file_exists("x", &mut |_| None, &mut |_| {}));
        let mut out = (0, 0);
        assert!(file_write_time("x", &mut |_| Some((1, (7, 8))), &mut |_| {}, &mut out));
        assert_eq!(out, (7, 8));
    }
}
