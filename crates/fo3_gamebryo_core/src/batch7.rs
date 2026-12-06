//! Seventh batch: seek-with-whence, find iteration, message stack,
//! flag-word operations, bounds expansion, and refcount slot work.

/// Seek with explicit whence tokens: the begin token seeks absolute
/// (converting to a relative offset/mode when the stream is not
/// direct), the current token adds the position, the end token backs
/// off the length; any other mode keeps the position. The underlying
/// seek seam runs only when the target differs from the position,
/// with the (possibly rewritten) offset and mode.
pub struct WhenceSeek {
    pub position: i32,
    pub direct: bool,
}

pub fn seek_with_whence(
    state: &mut WhenceSeek,
    offset: i32,
    mode: i32,
    whence_begin: i32,
    whence_current: i32,
    whence_end: i32,
    length: &mut dyn FnMut() -> i32,
    seek: &mut dyn FnMut(i32, i32),
) {
    let mut offset = offset;
    let mut mode = mode;
    let target;
    if mode == whence_begin {
        target = offset;
        if !state.direct {
            mode = whence_current;
            offset -= state.position;
        }
    } else if mode == whence_current {
        target = state.position + offset;
    } else if mode == whence_end {
        target = length() - offset;
    } else {
        target = state.position;
    }
    if target != state.position {
        seek(offset, mode);
        state.position = target;
    }
}

/// Find iteration: with no handle yet, the first-find seam runs —
/// failure sets error 4, success clears it; an invalid handle reports
/// error 4 immediately; otherwise the next-find seam runs and
/// `finished` receives its negation. The error is returned.
pub struct FindState {
    pub handle: Option<i32>, // None = not started, Some(-1) = invalid
    pub error: u32,
}

pub fn find_iteration(
    state: &mut FindState,
    finished: &mut bool,
    find_first: &mut dyn FnMut() -> i32,
    find_next: &mut dyn FnMut() -> bool,
) -> u32 {
    if state.handle.is_none() {
        let handle = find_first();
        state.handle = Some(handle);
        if handle == -1 {
            state.error = 4;
        } else {
            state.error = 0;
        }
        return state.error;
    }
    if state.handle == Some(-1) {
        state.error = 4;
        return state.error;
    }
    *finished = !find_next();
    state.error
}

/// Fill: every entry of the range is assigned the value.
pub fn fill_entries<T: Clone>(range: &mut [T], value: &T) {
    for item in range.iter_mut() {
        *item = value.clone();
    }
}

/// Completion signalling: the semaphore seam runs first, the signaled
/// byte is set, then the final virtual seam runs.
pub struct SignalState {
    pub signaled: u8,
}

pub fn signal_completion(
    state: &mut SignalState,
    semaphore_signal: &mut dyn FnMut(),
    final_call: &mut dyn FnMut(),
) {
    semaphore_signal();
    state.signaled = 1;
    final_call();
}

/// Worker destruction: the table token installs, both semaphore
/// release seams run (finished first, then start), the thread cleanup
/// seam runs, and the conditional free follows flag bit 0.
pub fn destroy_worker(
    table: &mut usize,
    table_token: usize,
    flags: u32,
    self_token: usize,
    release_finished: &mut dyn FnMut(),
    release_start: &mut dyn FnMut(),
    thread_cleanup: &mut dyn FnMut(),
    heap_free: &mut dyn FnMut(usize),
) -> usize {
    *table = table_token;
    release_finished();
    release_start();
    thread_cleanup();
    if (flags & 1) != 0 {
        heap_free(self_token);
    }
    self_token
}

/// Object copy with a referenced-object swap: the four volatile words
/// and the value triple are copied; when the reference differs, the
/// old one is decremented (destroyed at zero) before the new one is
/// stored and incremented.
#[derive(Clone, PartialEq)]
pub struct RefObject {
    pub words: [i32; 4],
    pub reference: Option<usize>,
    pub values: [u8; 12],
}

pub fn copy_ref_object(
    dest: &mut RefObject,
    src: &RefObject,
    decrement: &mut dyn FnMut(usize) -> i32,
    destroy: &mut dyn FnMut(usize),
    increment: &mut dyn FnMut(usize),
) {
    dest.words = src.words;
    let old = dest.reference;
    if old != src.reference {
        if let Some(old) = old {
            if decrement(old) == 0 {
                destroy(old);
            }
        }
        dest.reference = src.reference;
        if let Some(new) = dest.reference {
            increment(new);
        }
    }
    dest.values = src.values;
    // The original then re-copies the first ten bytes of the values as
    // five shorts; the bytes are already identical after the copy.
}

/// Listener position forward: the virtual set-position seam receives
/// the coordinates unchanged.
pub fn listener_set_position(x: f32, y: f32, z: f32, set_position: &mut dyn FnMut(f32, f32, f32)) {
    set_position(x, y, z);
}

/// Manager point forward: the point goes to the manager seam.
pub fn manager_forward_point(
    point: (f32, f32, f32),
    obtain: &mut dyn FnMut() -> usize,
    call: &mut dyn FnMut(usize, (f32, f32, f32)),
) {
    let manager = obtain();
    call(manager, point);
}

/// Sub-object query: an id of -1 yields false; otherwise the object
/// obtained for (id, value) answers through the query seam.
pub fn sub_object_query(
    id: i32,
    value: f32,
    obtain: &mut dyn FnMut(i32, f32) -> usize,
    query: &mut dyn FnMut(usize) -> bool,
) -> bool {
    if id == -1 {
        return false;
    }
    let object = obtain(id, value);
    query(object)
}

/// Handle value query with a state shortcut: id -1 yields false; the
/// flag byte set means the answer is (state == 1); otherwise the
/// manager seam answers for the id.
pub fn handle_query_with_shortcut(
    id: i32,
    flag_byte: bool,
    state: i32,
    manager: &mut dyn FnMut(i32) -> bool,
) -> bool {
    if id == -1 {
        return false;
    }
    if flag_byte {
        return state == 1;
    }
    manager(id)
}

/// Entry-mask scan: true when any entry has state 1 with its whole
/// key inside the mask, or state 2 with any key bit inside the mask.
pub struct MaskEntry {
    pub key: u32,
    pub state: u16,
}

pub fn any_entry_matches(entries: &[MaskEntry], mask: u32) -> bool {
    for entry in entries {
        if (entry.state == 1 && (entry.key & mask) == entry.key)
            || (entry.state == 2 && (entry.key & mask) != 0)
        {
            return true;
        }
    }
    false
}

/// File-size query: success copies the size out and returns 0;
/// failure zeroes the output and returns 4.
pub fn query_file_size(out: &mut i64, get_size: &mut dyn FnMut() -> Option<i64>) -> i32 {
    match get_size() {
        Some(size) => {
            *out = size;
            0
        }
        None => {
            *out = 0;
            4
        }
    }
}

/// Dispatch pair forward: the target's dispatch seam receives both
/// pointer tokens unchanged.
pub fn dispatch_pair(
    target: usize,
    first: usize,
    second: usize,
    dispatch: &mut dyn FnMut(usize, usize, usize),
) {
    dispatch(target, first, second);
}

/// Monitor body: wait for the start counter, resume every worker
/// thread in order, then exit through the seam with code 0.
pub fn monitor_workers(
    thread_count: u32,
    threads: &[usize],
    wait: &mut dyn FnMut(),
    resume: &mut dyn FnMut(usize),
    exit: &mut dyn FnMut(i32),
) {
    wait();
    for i in 0..thread_count {
        resume(threads[i as usize]);
    }
    exit(0);
}

/// Float value fetch: zero when the stored value is -1, otherwise the
/// manager seam's result for that value.
pub fn fetch_float_value(value: i32, manager: &mut dyn FnMut(i32) -> f32) -> f32 {
    let mut result = 0.0f32;
    if value == -1 {
        return result;
    }
    result = manager(value);
    result
}

/// Int value fetch with barrier: zero when the stored value is -1;
/// otherwise the object is obtained, queried, a memory-barrier seam
/// runs, and the query result returns.
pub fn fetch_int_value_with_barrier(
    value: i32,
    obtain: &mut dyn FnMut(i32) -> usize,
    query: &mut dyn FnMut(usize) -> i32,
    barrier: &mut dyn FnMut(),
) -> i32 {
    let v = value;
    if v == -1 {
        return 0;
    }
    let object = obtain(v);
    let result = query(object);
    barrier();
    result
}

/// Post-and-clear handle: id -1 yields false; the manager seam posts
/// for the id, and on success the id is invalidated.
pub struct PostHandle {
    pub id: i32,
}

pub fn post_and_clear(handle: &mut PostHandle, manager: &mut dyn FnMut(i32) -> bool) -> bool {
    if handle.id == -1 {
        return false;
    }
    let done = manager(handle.id);
    if done {
        handle.id = -1;
    }
    done
}

/// Flagged post: the field at offset 8 is set to 1, the object for
/// (id, arg) is obtained and its post seam runs; true is returned.
pub struct FlagPost {
    pub id: i32,
    pub flag_at_08: i32,
}

pub fn flagged_post(
    state: &mut FlagPost,
    arg: i32,
    obtain: &mut dyn FnMut(i32, i32) -> usize,
    post: &mut dyn FnMut(usize),
) -> bool {
    if state.id == -1 {
        return false;
    }
    state.flag_at_08 = 1;
    let object = obtain(state.id, arg);
    post(object);
    true
}

/// Mode store: the mode field takes the new short, then the
/// set-value seam runs with the current value field.
pub struct ModeState {
    pub mode: i16,
    pub value: f32,
}

pub fn store_mode(state: &mut ModeState, new_mode: i16, set_value: &mut dyn FnMut(f32)) {
    state.mode = new_mode;
    set_value(state.value);
}

/// Message-stack push with overflow drop: a bottomless stack holding
/// more than 0x200 records drops a new record (deleting it) when more
/// than 1000 ticks have elapsed since the limit stamp (unsigned
/// arithmetic); otherwise the record is linked on top and the count
/// increments.
pub struct MessageStack {
    pub count: u32,
    pub bottomless: bool,
    pub top: Option<usize>,
    pub limit_stamp: u32,
    pub links: std::collections::HashMap<usize, Option<usize>>,
}

pub fn push_message(
    stack: &mut MessageStack,
    record: Option<usize>,
    now: u32,
    delete: &mut dyn FnMut(usize),
) {
    if let Some(record) = record {
        if stack.bottomless && stack.count > 0x200 {
            if now.wrapping_sub(stack.limit_stamp) > 1000 {
                delete(record);
                return;
            }
        }
        let top = stack.top;
        stack.links.insert(record, top);
        stack.top = Some(record);
        stack.count += 1;
    }
}

/// Flag-word set/clear: a true value sets bits 0 and 8 and clears bit
/// 12; a false value clears bit 8, sets bit 0, clears bit 12, sets
/// bit 4, and stores 1 into the side field. Returns the input.
pub struct FlagWord {
    pub flags: u32,
    pub side: i32,
}

pub fn set_flag_word(state: &mut FlagWord, value: bool) -> bool {
    if value {
        state.flags |= 1;
        state.flags |= 0x100;
        state.flags &= 0xffff_efff;
    } else {
        state.flags &= 0xffff_feff;
        state.flags |= 1;
        state.flags &= 0xffff_efff;
        state.flags |= 0x10;
        state.side = 1;
    }
    value
}

/// Single flag bit set/clear at bit 17 (0x20000), through a local
/// copy that is stored back in both branches.
pub fn set_flag_bit17(flags: &mut i32, value: u8) {
    let mut local = *flags;
    if value != 0 {
        local |= 0x20000;
        *flags = local;
    } else {
        local &= !0x20000;
        *flags = local;
    }
}

/// Bounds expansion: returns a copy of the bounds grown to include
/// the point on every axis.
#[derive(Clone, Copy, PartialEq)]
pub struct Bounds {
    pub low: (f32, f32, f32),
    pub high: (f32, f32, f32),
}

pub fn expand_bounds(bounds: &Bounds, point: (f32, f32, f32)) -> Bounds {
    let mut result = *bounds;
    if point.0 < result.low.0 {
        result.low.0 = point.0;
    }
    if point.1 < result.low.1 {
        result.low.1 = point.1;
    }
    if point.2 < result.low.2 {
        result.low.2 = point.2;
    }
    if point.0 > result.high.0 {
        result.high.0 = point.0;
    }
    if point.1 > result.high.1 {
        result.high.1 = point.1;
    }
    if point.2 > result.high.2 {
        result.high.2 = point.2;
    }
    result
}

/// Membership test over the six-entry table.
pub fn entry_table_contains(entries: &[u32; 6], value: u32) -> bool {
    for i in 0..6 {
        if entries[i] == value {
            return true;
        }
    }
    false
}

/// Callback clear: the callback runs when installed, then bit 0 of
/// the word at 0x1c is cleared regardless.
pub struct CallbackClear {
    pub word_at_1c: u32,
    pub callback: Option<fn()>,
}

pub fn invoke_and_clear_bit(state: &mut CallbackClear) {
    if let Some(callback) = state.callback {
        callback();
    }
    state.word_at_1c &= !1;
}

/// Delayed event post: the delay clamps to 10000, and the post seam
/// receives (5, a, now + delay, 0, empty handle, triple); true.
pub fn post_delayed_event(
    a: i32,
    delay: u32,
    triple: [i32; 3],
    now: &mut dyn FnMut() -> u32,
    post: &mut dyn FnMut(i32, i32, i32, i32, Option<usize>, [i32; 3]) -> bool,
) -> bool {
    let mut delay = delay;
    if delay > 10000 {
        delay = 10000;
    }
    let stamp = now().wrapping_add(delay) as i32;
    post(5, a, stamp, 0, None, triple);
    true
}

/// Nine-pointer cleanup: each present pointer is deleted through the
/// seam in the original's offset order (58, 5c, 54, 50, 6c, 64, 68,
/// 60, 70), then all nine slots are zeroed in the same order.
pub fn delete_nine_pointers(
    slots: &mut [Option<usize>; 9],
    delete: &mut dyn FnMut(usize),
) {
    for i in 0..9 {
        if let Some(pointer) = slots[i] {
            delete(pointer);
        }
    }
    for i in 0..9 {
        slots[i] = None;
    }
}

/// Slot assignment with reference counting: an unchanged slot is a
/// no-op; the old object is decremented (deleted at zero), the
/// current object stored, and incremented when present.
pub fn assign_ref_slot(
    slot: &mut Option<usize>,
    current: Option<usize>,
    decrement: &mut dyn FnMut(usize) -> i32,
    delete: &mut dyn FnMut(usize),
    increment: &mut dyn FnMut(usize),
) {
    let old = *slot;
    if old == current {
        return;
    }
    if let Some(old) = old {
        if decrement(old) == 0 {
            delete(old);
        }
    }
    let now = current;
    *slot = now;
    if let Some(now) = now {
        increment(now);
    }
}

/// Path-copy append: when the path is present, a buffer of
/// len + (needs-slash ? 1 : 0) + 1 is allocated, the path copied, a
/// trailing backslash appended when missing, and the buffer appended
/// through the seam (which returns its index).
pub fn append_path_copy(
    path: Option<&str>,
    allocate: &mut dyn FnMut(u32) -> String,
    append: &mut dyn FnMut(String) -> u32,
) {
    if let Some(path) = path {
        if path.is_empty() {
            // The original reads path[len-1] here, which is undefined
            // for an empty path; there is no defined behaviour to
            // reproduce, so the empty case stops here.
            return;
        }
        let len = path.len();
        let slash = path.as_bytes()[len - 1] != b'\\';
        let size = len as u32 + slash as u32 + 1;
        let mut copy = allocate(size);
        copy.clear();
        copy.push_str(path);
        if slash {
            copy.push('\\');
        }
        append(copy);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seek_whence() {
        let mut s = WhenceSeek { position: 10, direct: false };
        let mut calls = Vec::new();
        seek_with_whence(&mut s, 30, 100, 100, 200, 300, &mut || 500, &mut |o, m| {
            calls.push((o, m))
        });
        // Begin mode, indirect: offset becomes 30 - 10 = 20, mode 200.
        assert_eq!(calls, vec![(20, 200)]);
        assert_eq!(s.position, 30);
        seek_with_whence(&mut s, 30, 999, 100, 200, 300, &mut || 500, &mut |o, m| {
            calls.push((o, m))
        });
        assert_eq!(calls.len(), 1);
    }

    #[test]
    fn find_iter() {
        let mut state = FindState { handle: None, error: 9 };
        let mut finished = false;
        let r = find_iteration(&mut state, &mut finished, &mut || 42, &mut || true);
        assert_eq!(r, 0);
        let r2 = find_iteration(&mut state, &mut finished, &mut || 42, &mut || false);
        assert_eq!(r2, 0);
        assert!(finished);
        let mut bad = FindState { handle: None, error: 0 };
        assert_eq!(find_iteration(&mut bad, &mut finished, &mut || -1, &mut || true), 4);
        assert_eq!(find_iteration(&mut bad, &mut finished, &mut || -1, &mut || true), 4);
    }

    #[test]
    fn flag_word_ops() {
        let mut w = FlagWord { flags: 0x1000, side: 0 };
        assert!(set_flag_word(&mut w, true));
        assert_eq!(w.flags, 0x101);
        let mut w2 = FlagWord { flags: 0x100, side: 0 };
        assert!(!set_flag_word(&mut w2, false));
        assert_eq!(w2.flags, 0x11);
        assert_eq!(w2.side, 1);
        let mut f = 0i32;
        set_flag_bit17(&mut f, 1);
        assert_eq!(f, 0x20000);
        set_flag_bit17(&mut f, 0);
        assert_eq!(f, 0);
    }

    #[test]
    fn stack_push_drop_window() {
        let mut stack = MessageStack {
            count: 0x201,
            bottomless: true,
            top: None,
            limit_stamp: 1000,
            links: Default::default(),
        };
        let mut deleted = Vec::new();
        // 500 ticks elapsed: inside the window, the record is pushed.
        push_message(&mut stack, Some(7), 1500, &mut |r| deleted.push(r));
        assert!(deleted.is_empty());
        assert_eq!(stack.top, Some(7));
        assert_eq!(stack.count, 0x202);
        // 1500 ticks elapsed: outside the window, the record is dropped.
        push_message(&mut stack, Some(8), 2500, &mut |r| deleted.push(r));
        assert_eq!(deleted, vec![8]);
        assert_eq!(stack.count, 0x202);
    }

    #[test]
    fn delayed_post_clamps() {
        let mut got = Vec::new();
        let r = post_delayed_event(3, 99999, [0; 3], &mut || 100, &mut |t, a, v, e, h, _tr| {
            got.push((t, a, v, e, h));
            true
        });
        assert!(r);
        assert_eq!(got, vec![(5, 3, 10100, 0, None)]);
    }
}
