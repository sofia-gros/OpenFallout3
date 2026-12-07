//! VV-82 batch C: archive/file stream construction, opening, reading
//! and writing, plus cache-state construction and teardown helpers.
//! External operations (allocation, raw reads, OS handles) are seams.

pub const LOCATION_NOT_FOUND: i32 = 0;
pub const LOCATION_ARCHIVE: i32 = 1;
pub const LOCATION_FILE: i32 = 2;

/// File opening: with no manager present the result is null. In write
/// mode (mode 1) a plain stream is created directly from the original
/// name argument. Otherwise the
/// locate seam resolves the name: not-found yields null; an archive
/// location yields the archive-open seam result (a pre-existing
/// stream would instead set the found flag and be kept — the canon
/// local starts null, so the archive seam is always taken); a file
/// location creates a plain stream on the resolved name and opens it.
pub fn open_located_file(
    manager_present: bool,
    mode: i32,
    name: &str,
    locate: &mut dyn FnMut() -> (i32, String),
    create_stream: &mut dyn FnMut(String) -> usize,
    open_stream: &mut dyn FnMut(usize),
    open_archive: &mut dyn FnMut() -> usize,
) -> usize {
    let mut input_file = 0usize;
    if manager_present {
        if mode == 1 {
            input_file = create_stream(name.to_string());
        } else {
            let (location, resolved_name) = locate();
            if location != LOCATION_NOT_FOUND {
                if location == LOCATION_ARCHIVE {
                    if input_file == 0 {
                        input_file = open_archive();
                    }
                } else {
                    input_file = create_stream(resolved_name);
                    open_stream(input_file);
                }
            }
        }
    }
    input_file
}

/// Archive file read: under the archive lock seam, the target
/// position is offset + true position; when the archive's true
/// position differs it is sought there first; the raw read seam runs
/// with the remaining size value and the position advances by the
/// count read, which is returned.
pub fn archive_file_read(
    has_archive: bool,
    offset: u32,
    true_pos: u32,
    size: u32,
    position: &mut u32,
    lock: &mut dyn FnMut(),
    unlock: &mut dyn FnMut(),
    archive_true_pos: &mut dyn FnMut() -> u32,
    seek: &mut dyn FnMut(u32),
    read_raw: &mut dyn FnMut(u32) -> u32,
) -> u32 {
    let mut read = 0;
    if has_archive {
        lock();
    }
    let pos = offset + true_pos;
    if archive_true_pos() != pos {
        seek(pos);
    }
    read = read_raw(size);
    *position += read;
    if has_archive {
        unlock();
    }
    read
}

/// Holder list teardown: the chain is walked, each node's next link
/// is cleared as it is passed, and the held item is released through
/// the seam (its reference count drops).
pub fn clear_holder_list(
    nexts: &mut [Option<usize>],
    head: Option<usize>,
    release_item: &mut dyn FnMut(),
) {
    let mut current = head;
    while let Some(node) = current {
        let p = nexts[node];
        nexts[node] = None;
        current = p;
    }
    release_item();
}

/// Archive stream construction state (the fields the constructor
/// stores), returned after construction.
pub struct ArchiveStreamState {
    pub name: String,
    pub buffer: usize,
    pub archive: usize,
    pub offset: u32,
    pub stored_size: u32,
    pub read_fn: usize,
    pub write_fn: usize,
    pub size_field: u32,
    pub flag_size_field: u32,
    pub pos: u32,
    pub buffer_pos: u32,
    pub good: bool,
}

/// Archive stream construction: the name is copied (bounded seam)
/// when present; buffer cleared, archive/offset/size stored, the
/// read/write callback tokens installed (supplied by the caller as
/// the canonical pair); the working size is clamped to the global
/// limit when it exceeds it and mode is not -1; the buffer ensure
/// runs (allocating through the seam when size > 0); then, unless
/// mode is not -1 and the archive flag bit 8 is clear, the initial
/// read fills the buffer and, when that flag bit is set, the name is
/// replaced by the length-prefixed string at the buffer start and
/// the positions advance past it.
#[allow(clippy::too_many_arguments)]
pub fn construct_archive_stream(
    name: Option<&str>,
    archive: usize,
    archive_flag_bit8: bool,
    offset: u32,
    size: u32,
    mode: i32,
    global_limit: u32,
    read_fn_token: usize,
    write_fn_token: usize,
    copy_name: &mut dyn FnMut(&str) -> String,
    alloc: &mut dyn FnMut(u32) -> usize,
    initial_read: &mut dyn FnMut(usize, u32) -> u32,
    buffer_bytes: &[u8],
) -> ArchiveStreamState {
    let mut out = ArchiveStreamState {
        name: String::new(),
        buffer: 0,
        archive,
        offset,
        stored_size: size,
        read_fn: read_fn_token,
        write_fn: write_fn_token,
        size_field: 0,
        flag_size_field: 0,
        pos: 0,
        buffer_pos: 0,
        good: false,
    };
    if let Some(nm) = name {
        out.name = copy_name(nm);
    }
    out.buffer = 0;
    let mut working = size;
    if working > global_limit && mode != -1 {
        working = global_limit;
    }
    out.size_field = working;
    // ensure buffer
    if out.buffer == 0 {
        out.buffer_pos = 0;
        out.pos = 0;
        out.buffer = 0;
        if working > 0 {
            out.buffer = alloc(working);
        }
        out.good = true;
    }
    if mode != -1 && !archive_flag_bit8 {
        return out;
    }
    out.pos = initial_read(out.buffer, out.size_field);
    if archive_flag_bit8 {
        let n = buffer_bytes[out.buffer_pos as usize] as usize;
        let start = out.buffer_pos as usize + 1;
        out.name = String::from_utf8_lossy(&buffer_bytes[start..start + n]).into_owned();
        out.buffer_pos += (n + 1) as u32;
        // The stored size keeps the original size; the length-prefix
        // size goes into its own separate field.
        out.flag_size_field = (n + 1) as u32;
    }
    out
}

/// Plain file stream construction: the base-reset seam runs first
/// with false; buffer size and mode are stored and the remaining
/// fields zeroed (handle field -1). A name of length >= 0x104 leaves
/// the file name empty and skips both branches; a shorter name is
/// copied, and mode 1 runs the create seam with (0, flag) and returns
/// early. Mode 0 then probes existence through the seam into the good
/// flag — this probe runs even when the name was too long to copy.
pub struct FileStreamState {
    pub buffer_size: u32,
    pub mode: i32,
    pub file_name: String,
    pub good: bool,
    pub handle_field: i32,
}

pub fn construct_file_stream(
    name: &str,
    mode: i32,
    buffer_size: u32,
    flag: bool,
    reset_base: &mut dyn FnMut(bool),
    create: &mut dyn FnMut(i32, bool),
    exists: &mut dyn FnMut() -> bool,
) -> FileStreamState {
    reset_base(false);
    let mut out = FileStreamState {
        buffer_size,
        mode,
        file_name: String::new(),
        good: false,
        handle_field: -1,
    };
    if name.len() < 0x104 {
        out.file_name = name.to_string();
        if mode == 1 {
            create(0, flag);
            return out;
        }
    }
    if mode == 0 {
        out.good = exists();
    }
    out
}

/// Entry-to-stream factory: no entry yields null; when the archive's
/// compression state equals the entry's toggled state the buffered
/// stream seam creates the file, otherwise the compressed stream seam
/// does; argument order is (name-arg b, archive, entry offset, entry
/// size, mode-arg a).
pub fn create_entry_stream(
    has_entry: bool,
    archive_compressed: bool,
    entry_toggled: bool,
    make_buffered: &mut dyn FnMut() -> usize,
    make_compressed: &mut dyn FnMut() -> usize,
) -> usize {
    let mut file = 0usize;
    if has_entry {
        if archive_compressed == entry_toggled {
            file = make_buffered();
        } else {
            file = make_compressed();
        }
    }
    file
}

/// Archive selection factory: the archive table is indexed
/// [secondary ? 1 : 0][type] through the seam; a present archive
/// creates the entry stream through its factory seam; otherwise the
/// result is null.
pub fn create_typed_entry_stream(
    lookup_archive: &mut dyn FnMut(bool, i32) -> usize,
    secondary: bool,
    kind: i32,
    create_on_archive: &mut dyn FnMut(usize) -> usize,
) -> usize {
    let mut result = 0usize;
    let archive = lookup_archive(secondary, kind);
    if archive != 0 {
        result = create_on_archive(archive);
    }
    result
}

/// Terminated line read: bytes are read one at a time while
/// ibuffer + 1 < max_len; the total counts every read; a short read or
/// the terminator byte stops the loop without storing that byte;
/// other bytes are stored. A NUL is written at the end and the total
/// returned.
pub fn read_terminated_line(
    buffer: &mut [u8],
    max_len: usize,
    terminator: u16,
    read_byte: &mut dyn FnMut() -> Option<u8>,
) -> u32 {
    let mut total = 0u32;
    let mut ibuffer = 0usize;
    while ibuffer + 1 < max_len {
        let got = read_byte();
        let bytes_read = if got.is_some() { 1 } else { 0 };
        total += bytes_read;
        match got {
            None => break,
            Some(ch) => {
                if ch as u16 == terminator {
                    break;
                }
                buffer[ibuffer] = ch;
                ibuffer += 1;
            }
        }
    }
    buffer[ibuffer] = 0;
    total
}

/// Zeroed stream state construction: twelve zero-valued integer
/// fields, the handle field -1, and the three bool fields false.
#[derive(Clone, PartialEq, Debug)]
pub struct ZeroedStreamState {
    pub fields: [u32; 12],
    pub flag44: bool,
    pub flag30: bool,
    pub flag2c: bool,
    pub handle: i32,
}

pub fn new_zeroed_stream_state() -> ZeroedStreamState {
    ZeroedStreamState {
        fields: [0; 12],
        flag44: false,
        flag30: false,
        flag2c: false,
        handle: -1,
    }
}

/// Wide-string assignment: the source length is wcslen or 0 for null;
/// max_len is the larger of that and the requested length. When it
/// fits the current capacity, the text is copied (len*2+2 bytes,
/// modelled as the string plus terminator) or, for an empty request,
/// the first character zeroed / the buffer released when max_len is
/// 0. Otherwise a new buffer of max_len+1 is allocated through the
/// seam, the text copied, the old buffer freed, and the capacity and
/// length stored clamped to 0xffff. Returns whether len != 0.
pub struct WideStringState {
    pub text: Option<Vec<u16>>,
    pub capacity: u32,
    pub length: u16,
}

pub fn assign_wide_string(
    state: &mut WideStringState,
    text: Option<&[u16]>,
    length: u32,
    alloc: &mut dyn FnMut(u32) -> Vec<u16>,
    free: &mut dyn FnMut(),
) -> bool {
    let len = text.map(|t| t.len() as u32).unwrap_or(0);
    let max_len = if len > length { len } else { length };
    if max_len <= state.capacity {
        if max_len != 0 {
            if let Some(t) = text {
                state.text = Some(t.to_vec());
            } else if let Some(buf) = state.text.as_mut() {
                if !buf.is_empty() {
                    buf[0] = 0;
                }
            }
        } else if state.text.is_some() {
            free();
            state.text = None;
            state.capacity = 0;
        }
    } else {
        let old_present = state.text.is_some();
        let mut new_buf = alloc(max_len + 1);
        if let Some(t) = text {
            new_buf[..t.len()].copy_from_slice(t);
        } else if !new_buf.is_empty() {
            new_buf[0] = 0;
        }
        state.text = Some(new_buf);
        if old_present {
            free();
        }
        state.capacity = if max_len <= 0xffff {
            max_len as u16
        } else {
            0xffff
        } as u32;
    }
    state.length = if len <= 0xffff { len as u16 } else { 0xffff };
    len != 0
}

/// String write: the write seam's byte result is added to the file
/// position and returned divided by 2 (the wide character size).
pub fn write_string_counted(
    position: &mut u32,
    write: &mut dyn FnMut() -> u32,
) -> u32 {
    let result = write();
    *position += result;
    result / 2
}

/// Stream string write: the low-level write seam is called with the
/// string length plus 1 when with_null, a count pointer of 1 and a
/// size of 1 (modelled in the seam signature); the returned count is
/// added to both the position and the total.
pub fn write_stream_string(
    len: u32,
    with_null: bool,
    position: &mut u32,
    total: &mut u32,
    write: &mut dyn FnMut(u32) -> u32,
) -> u32 {
    let n = write(len + (with_null as u32));
    *position += n;
    *total += n;
    n
}

/// Buffer capacity ensure: the capacity seam's value is raised to at
/// least 0x2800; the requested size is clamped to it; an equal size
/// returns true at once. Otherwise the old buffer is freed through
/// the seam, the new size stored and allocated; on allocation failure
/// the fallback global size is stored and allocated instead and the
/// result is false. The used size is zeroed at the end.
pub struct BufferCapacity {
    pub alloc_size: u32,
    pub used_size: u32,
    pub buffer: usize,
}

/// Fallback allocation size used when the requested allocation
/// fails: a fixed constant of the original binary, not a caller
/// input.
pub const FALLBACK_BUFFER_SIZE: u32 = 65536;

pub fn ensure_buffer_capacity(
    state: &mut BufferCapacity,
    requested: u32,
    capacity_of: &mut dyn FnMut() -> u32,
    free: &mut dyn FnMut(usize),
    alloc: &mut dyn FnMut(u32) -> usize,
) -> bool {
    let mut result = true;
    let mut capacity = capacity_of();
    if capacity < 0x2800 {
        capacity = 0x2800;
    }
    let mut size = requested;
    if size > capacity {
        size = capacity;
    }
    if size == state.alloc_size {
        return result;
    }
    free(state.buffer);
    state.alloc_size = size;
    state.buffer = alloc(size);
    if state.buffer == 0 {
        state.alloc_size = FALLBACK_BUFFER_SIZE;
        let fb = state.alloc_size;
        state.buffer = alloc(fb);
        result = false;
    }
    state.used_size = 0;
    result
}

/// Wide line read: when no file is present the open seam runs. Wide
/// characters are read two bytes at a time; a short read substitutes
/// 0; once total bytes exceed max_bytes the character is also forced
/// to 0; characters accumulate in a 0x104-wide buffer, flushed through
/// the append seam (or the assign seam for the first flush) whenever
/// it fills or a 0 arrives; the loop ends on the 0 character. Returns
/// total_bytes >> 1.
pub fn read_wide_line(
    has_file: bool,
    max_bytes: u32,
    open: &mut dyn FnMut(),
    read_char: &mut dyn FnMut() -> Option<u16>,
    append: &mut dyn FnMut(&[u16]),
    assign: &mut dyn FnMut(&[u16]),
) -> u32 {
    if !has_file {
        open();
    }
    let mut idx = 0usize;
    let mut total_chars = 0u32;
    let mut total_bytes = 0u32;
    let mut buf = [0u16; 0x104];
    loop {
        let got = read_char();
        let n_read = if got.is_some() { 2 } else { 0 };
        total_bytes += n_read;
        let mut ch = got.unwrap_or(0);
        if n_read != 2 {
            ch = 0;
        }
        if total_bytes > max_bytes {
            ch = 0;
        }
        buf[idx] = ch;
        idx += 1;
        if idx == 0x104 || ch == 0 {
            if total_chars != 0 {
                append(&buf[..idx]);
            } else {
                assign(&buf[..idx]);
            }
            total_chars += idx as u32;
            if ch == 0 {
                break;
            }
            idx = 0;
        }
    }
    total_bytes >> 1
}

/// View release: when the handle field is not -1 the release seam is
/// called with it; the stored value at the tail is returned either
/// way.
pub fn release_view(handle_field: i32, tail_value: u32, release: &mut dyn FnMut(i32)) -> u32 {
    if handle_field != -1 {
        release(handle_field);
    }
    tail_value
}

/// View initialisation: the three tail fields are zeroed, the init
/// seam runs with the value, and the object token is returned.
pub struct ViewInitState {
    pub tail248: u32,
    pub tail250: u32,
    pub tail254: u32,
}

pub fn initialise_view(state: &mut ViewInitState, value: u32, init: &mut dyn FnMut(u32)) {
    state.tail248 = 0;
    state.tail250 = 0;
    state.tail254 = 0;
    init(value);
}

/// File cache state construction: all counters and pointers zero,
/// the cache state is "caching in progress" (1), the entry index -1, the
/// reference count 1, the DVD layer "front" (0), the buffer count 2,
/// and the three bools false.
#[derive(Clone, PartialEq, Debug)]
pub struct FileCacheState {
    pub cache_index: u32,
    pub cache_array: usize,
    pub sync_object: usize,
    pub cache_state: u32,
    pub active_cache: usize,
    pub entry_count: u32,
    pub cached_bytes: u32,
    pub cache_byte_count: u32,
    pub cache_capacity: u32,
    pub entry_index: i32,
    pub cache_limit: u32,
    pub request_count: u32,
    pub reference_count: u32,
    pub cache_flags: u32,
    pub cache_count: i32,
    pub dvd_layer: u32,
    pub enabled: bool,
    pub read_pending: bool,
    pub initialised: bool,
    pub file_size: i32,
    pub cache_offset: u32,
    pub buffer_count: u32,
    pub status_fn: usize,
    pub progress_fn: usize,
}

pub fn new_file_cache_state() -> FileCacheState {
    FileCacheState {
        cache_index: 0,
        cache_array: 0,
        sync_object: 0,
        cache_state: 1,
        active_cache: 0,
        entry_count: 0,
        cached_bytes: 0,
        cache_byte_count: 0,
        cache_capacity: 0,
        entry_index: -1,
        cache_limit: 0,
        request_count: 0,
        reference_count: 1,
        cache_flags: 0,
        cache_count: 0,
        dvd_layer: 0,
        enabled: false,
        read_pending: false,
        initialised: false,
        file_size: 0,
        cache_offset: 0,
        buffer_count: 2,
        status_fn: 0,
        progress_fn: 0,
    }
}

/// Path kind check: the lookup seam's index must lie in
/// [0, count) and the entry's kind field must equal 2.
pub fn path_kind_is_two(
    index: i32,
    count: i32,
    entry_kind: &mut dyn FnMut(i32) -> i32,
) -> bool {
    if index >= 0 && index < count {
        return entry_kind(index) == 2;
    }
    false
}

/// Handle-state teardown: the main handle is closed, the critical
/// section deleted, and the second handle closed, in that order
/// (table-pointer stores are identity only and not modelled).
pub fn teardown_handle_state(
    main_handle: usize,
    second_handle: usize,
    close: &mut dyn FnMut(usize),
    delete_cs: &mut dyn FnMut(),
) {
    close(main_handle);
    delete_cs();
    close(second_handle);
}

/// Manager stop: the stopping flag is set to 1; when ready, each
/// semaphore is released (count 1) and its counter incremented, then
/// a wait-all with infinite timeout runs; afterwards every handle is
/// closed and finally the main handle.
pub fn stop_manager(
    ready: bool,
    count: usize,
    stopping: &mut i32,
    release_semaphore: &mut dyn FnMut(usize),
    increment: &mut dyn FnMut(usize),
    wait_all: &mut dyn FnMut(u32),
    close: &mut dyn FnMut(usize),
    handles: &[usize],
    main_handle: usize,
) {
    *stopping = 1;
    if ready {
        for i in 0..count {
            release_semaphore(i);
            increment(i);
        }
        wait_all(0xffffffff);
    }
    for i in 0..count {
        close(handles[i]);
    }
    close(main_handle);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_located_paths() {
        let mut created = Vec::new();
        let out = open_located_file(
            true,
            0,
            "orig.bin",
            &mut || (LOCATION_FILE, "data/x".to_string()),
            &mut |name| {
                created.push(name);
                42
            },
            &mut |_| {},
            &mut || 99,
        );
        assert_eq!(out, 42);
        assert_eq!(created, vec!["data/x".to_string()]);
        let none = open_located_file(
            false,
            0,
            "orig.bin",
            &mut || panic!(),
            &mut |_| panic!(),
            &mut |_| {},
            &mut || panic!(),
        );
        assert_eq!(none, 0);
    }

    #[test]
    fn open_located_mode1_uses_original_name() {
        let mut created = Vec::new();
        let out = open_located_file(
            true,
            1,
            "write-me.bin",
            &mut || panic!("locate must not run in write mode"),
            &mut |name| {
                created.push(name);
                7
            },
            &mut |_| panic!(),
            &mut || panic!(),
        );
        assert_eq!(out, 7);
        assert_eq!(created, vec!["write-me.bin".to_string()]);
    }

    #[test]
    fn archive_read_seeks_when_needed() {
        let mut pos = 10u32;
        let mut seeks = Vec::new();
        let read = archive_file_read(
            true,
            5,
            10,
            8,
            &mut pos,
            &mut || {},
            &mut || {},
            &mut || 3,
            &mut |p| seeks.push(p),
            &mut |n| n - 2,
        );
        assert_eq!(seeks, vec![15]);
        assert_eq!(read, 6);
        assert_eq!(pos, 16);
    }

    #[test]
    fn holder_list_and_entry_factory() {
        let mut nexts = vec![Some(1), Some(2), None];
        let mut released = false;
        clear_holder_list(&mut nexts, Some(0), &mut || released = true);
        assert_eq!(nexts, vec![None, None, None]);
        assert!(released);
        assert_eq!(
            create_entry_stream(true, true, true, &mut || 7, &mut || 8),
            7
        );
        assert_eq!(
            create_entry_stream(true, true, false, &mut || 7, &mut || 8),
            8
        );
        assert_eq!(
            create_typed_entry_stream(&mut |_, _| 0, false, 0, &mut |_| 5),
            0
        );
    }

    #[test]
    fn archive_stream_ctor_flag_path() {
        let mut bytes = vec![3u8, b'a', b'b', b'c', 9, 9];
        let st = construct_archive_stream(
            Some("old"),
            55,
            true,
            4,
            100,
            0,
            1000,
            11,
            22,
            &mut |s| s.to_string(),
            &mut |n| n as usize + 1000,
            &mut |_, _| 6,
            &mut bytes,
        );
        assert_eq!(st.name, "abc");
        assert_eq!(st.buffer_pos, 4);
        assert_eq!(st.stored_size, 100);
        assert_eq!(st.flag_size_field, 4);
        bytes.clear();
    }

    #[test]
    fn file_stream_and_line_read() {
        let st = construct_file_stream("a.txt", 0, 128, false, &mut |_| {}, &mut |_, _| {}, &mut || true);
        assert!(st.good);
        assert_eq!(st.handle_field, -1);
        let long = "x".repeat(0x104);
        let st2 = construct_file_stream(&long, 0, 128, false, &mut |_| {}, &mut |_, _| {}, &mut || true);
        assert_eq!(st2.file_name, "");
        assert!(st2.good);
        let mut data = vec![b'h', b'i', b'\n', b'x'].into_iter();
        let mut buf = [0u8; 16];
        let total = read_terminated_line(&mut buf, 16, b'\n' as u16, &mut || data.next());
        assert_eq!(total, 3);
        assert_eq!(&buf[0..2], b"hi");
        assert_eq!(buf[2], 0);
    }

    #[test]
    fn file_stream_resets_base_and_passes_flag() {
        let order = std::cell::RefCell::new(Vec::new());
        let st = construct_file_stream(
            "b.txt",
            1,
            64,
            true,
            &mut |v| order.borrow_mut().push(("reset", v as i32)),
            &mut |a, f| order.borrow_mut().push(("create", a + f as i32)),
            &mut || panic!("mode 1 returns before the existence probe"),
        );
        assert_eq!(st.file_name, "b.txt");
        // reset(false) first, then create(0, true)
        assert_eq!(*order.borrow(), vec![("reset", 0), ("create", 1)]);
    }

    #[test]
    fn wide_string_and_writes() {
        let mut st = WideStringState {
            text: None,
            capacity: 0,
            length: 0,
        };
        let mut freed = 0;
        let ret = assign_wide_string(
            &mut st,
            Some(&[104, 105]),
            0,
            &mut |n| vec![0u16; n as usize],
            &mut || freed += 1,
        );
        assert!(ret);
        assert_eq!(st.text.as_ref().unwrap()[0], 104);
        assert_eq!(st.length, 2);
        let mut pos = 0u32;
        assert_eq!(write_string_counted(&mut pos, &mut || 10), 5);
        assert_eq!(pos, 10);
        let mut total = 0u32;
        write_stream_string(4, true, &mut pos, &mut total, &mut |n| {
            assert_eq!(n, 5);
            5
        });
        assert_eq!(total, 5);
    }

    #[test]
    fn capacity_and_wide_line() {
        let mut st = BufferCapacity {
            alloc_size: 0,
            used_size: 9,
            buffer: 0,
        };
        let ok = ensure_buffer_capacity(
            &mut st,
            100,
            &mut || 0,
            &mut |_| {},
            &mut |n| n as usize,
        );
        assert!(ok);
        assert_eq!(st.alloc_size, 100);
        assert_eq!(st.used_size, 0);
        let mut chars = vec![Some(b'a' as u16), Some(0)].into_iter();
        let mut assigned = Vec::new();
        let ret = read_wide_line(
            true,
            1000,
            &mut || {},
            &mut || chars.next().flatten(),
            &mut |_| panic!(),
            &mut |s| assigned = s.to_vec(),
        );
        assert_eq!(ret, 2);
        assert_eq!(assigned, vec![b'a' as u16, 0]);
    }

    #[test]
    fn capacity_fallback_uses_fixed_size() {
        let mut st = BufferCapacity {
            alloc_size: 0,
            used_size: 3,
            buffer: 0,
        };
        let mut calls = 0;
        let ok = ensure_buffer_capacity(
            &mut st,
            100,
            &mut || 0,
            &mut |_| {},
            &mut |n| {
                calls += 1;
                if calls == 1 {
                    0
                } else {
                    n as usize
                }
            },
        );
        assert!(!ok);
        assert_eq!(st.alloc_size, 65536);
        assert_eq!(st.buffer, 65536);
        // the zeroed stream state carries twelve zero fields
        assert_eq!(new_zeroed_stream_state().fields, [0; 12]);
    }

    #[test]
    fn cache_state_and_manager_stop() {
        let s = new_file_cache_state();
        assert_eq!(s.cache_state, 1);
        assert_eq!(s.dvd_layer, 0);
        assert_eq!(s.reference_count, 1);
        assert_eq!(s.entry_index, -1);
        assert_eq!(s.buffer_count, 2);
        assert_eq!(
            release_view(-1, 33, &mut |_| panic!()),
            33
        );
        let mut stopping = 0i32;
        let mut closed = Vec::new();
        stop_manager(
            true,
            2,
            &mut stopping,
            &mut |_| {},
            &mut |_| {},
            &mut |t| assert_eq!(t, 0xffffffff),
            &mut |h| closed.push(h),
            &[10, 20],
            99,
        );
        assert_eq!(stopping, 1);
        assert_eq!(closed, vec![10, 20, 99]);
        assert!(path_kind_is_two(1, 3, &mut |_| 2));
        assert!(!path_kind_is_two(5, 3, &mut |_| 2));
    }
}
