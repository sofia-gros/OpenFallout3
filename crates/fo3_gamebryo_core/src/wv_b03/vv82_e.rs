//! VV-82 batch E: archive registry operations — list insertion,
//! global teardown, archive-list loading, entry flag clearing,
//! archive opening by name, buffered archive reads and directory
//! scanning. All external effects are seams.

/// List insertion of a shared archive pointer: a null object returns
/// at once; the chain is walked to its last node; when that node
/// holds an object, a new 8-byte node is allocated through the seam,
/// the object stored (reference incremented through the seam), its
/// next cleared, and it is linked after the last node; when the last
/// node is empty, the pointer-assign seam runs on it instead.
pub fn insert_archive_into_list(
    object: usize,
    nexts: &mut [Option<usize>],
    objects: &mut [usize],
    head: usize,
    alloc_node: &mut dyn FnMut() -> Option<usize>,
    incref: &mut dyn FnMut(usize),
    assign_existing: &mut dyn FnMut(usize, usize),
) {
    if object == 0 {
        return;
    }
    let mut node = head;
    while let Some(next) = nexts[node] {
        node = next;
    }
    if objects[node] != 0 {
        if let Some(new_node) = alloc_node() {
            objects[new_node] = object;
            incref(object);
            nexts[new_node] = None;
            nexts[node] = Some(new_node);
        }
    } else {
        assign_existing(node, object);
    }
}

/// Global archive teardown: the list head, when present, has its
/// clear seam called and is zeroed; each of the two arrays, when
/// present, has every element deleted through the seam; finally the
/// 2x9 archive table is zeroed.
pub fn teardown_archive_globals(
    list_head: &mut usize,
    array_a: &[usize],
    array_b: &[usize],
    has_a: bool,
    has_b: bool,
    clear_list: &mut dyn FnMut(usize),
    delete_element: &mut dyn FnMut(usize),
    table: &mut [[usize; 9]; 2],
) {
    if *list_head != 0 {
        clear_list(*list_head);
        *list_head = 0;
    }
    if has_a {
        for &element in array_a {
            delete_element(element);
        }
    }
    if has_b {
        for &element in array_b {
            delete_element(element);
        }
    }
    for row in table.iter_mut() {
        for cell in row.iter_mut() {
            *cell = 0;
        }
    }
}

/// Archive-list file loading: a null path does nothing. The file is
/// opened through the seam (size argument 0x2800); a failed open
/// deletes the file token and returns. Lines are read (260, separator
/// 13) with a 1-byte separator read after each; a line containing a
/// backslash goes to the second list (created on demand through the
/// seam), with a leading backslash stripped, as a kind-1 entry; other
/// lines go to the first list as kind-0 entries.
pub fn load_archive_list(
    path: Option<&str>,
    open_file: &mut dyn FnMut(&str, u32) -> Option<usize>,
    delete_file: &mut dyn FnMut(usize),
    file_opens: &mut dyn FnMut(usize) -> bool,
    read_line: &mut dyn FnMut(usize) -> Option<String>,
    read_separator: &mut dyn FnMut(usize),
    ensure_list: &mut dyn FnMut(bool),
    append_entry: &mut dyn FnMut(bool, String, i32),
) {
    if let Some(path) = path {
        let file = open_file(path, 0x2800);
        match file {
            None => {
                delete_file(0);
                return;
            }
            Some(f) => {
                if !file_opens(f) {
                    delete_file(f);
                    return;
                }
                loop {
                    let line = read_line(f);
                    match line {
                        None => break,
                        Some(line) => {
                            read_separator(f);
                            if line.contains('\\') {
                                ensure_list(true);
                                let entry_path = line.strip_prefix('\\').unwrap_or(&line);
                                append_entry(true, entry_path.to_string(), 1);
                            } else {
                                ensure_list(false);
                                append_entry(false, line, 0);
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Entry flag clearing over the global item list: nodes are visited
/// while the node exists and (it has a next or an item); when the
/// item's flags contain the mask and its folder lookup seam succeeds,
/// and the file lookup seam then succeeds, the located entry's flags
/// are masked with 0x80000000 (keeping only the top bit).
pub struct FlagEntry {
    pub flags: u32,
}

pub fn clear_entry_flags(
    items: &[usize],
    nexts: &[Option<usize>],
    head: Option<usize>,
    mask: u16,
    item_flags: &mut dyn FnMut(usize) -> u32,
    lookup_folder: &mut dyn FnMut(usize, i32) -> Option<usize>,
    lookup_file: &mut dyn FnMut(usize, usize, i32) -> Option<usize>,
    entries: &mut [FlagEntry],
    a1: i32,
    a2: i32,
) {
    let mut node = head;
    while let Some(current) = node {
        let item = items[current];
        if nexts[current].is_none() && item == 0 {
            break;
        }
        if item != 0 {
            let holder = item;
            if (item_flags(holder) as u16 & mask) != 0 {
                if let Some(folder_index) = lookup_folder(holder, a1) {
                    if let Some(sub) = lookup_file(holder, folder_index, a2) {
                        entries[sub].flags &= 0x80000000;
                    }
                }
            }
        }
        node = nexts[current];
    }
}

/// Archive open by path: with archives disabled the result is null;
/// the path is copied into the working buffer; without a finder or
/// when location fails the result is null; a mapper hit maps the
/// name, otherwise the buffer is copied as-is; a new file object is
/// created (0x40000, 0, a3) and null yields null; when the file has
/// its ready flag and its flags bit 0 is clear, the list is created
/// if needed and the file inserted through the seam; a nonzero a2 is
/// stored into the file's field and the file returned, else null.
#[allow(clippy::too_many_arguments)]
pub fn open_archive_by_path(
    archives_enabled: bool,
    finder_present: bool,
    a2: u16,
    a3: i32,
    locate: &mut dyn FnMut() -> bool,
    is_mapped: &mut dyn FnMut() -> bool,
    map_name: &mut dyn FnMut() -> String,
    buffer_name: String,
    create_file: &mut dyn FnMut(String, u32, i32, i32) -> Option<usize>,
    file_ready: &mut dyn FnMut(usize) -> bool,
    file_flags: &mut dyn FnMut(usize) -> u32,
    list_present: &mut dyn FnMut() -> bool,
    create_list: &mut dyn FnMut(),
    insert_into_list: &mut dyn FnMut(usize),
    store_field: &mut dyn FnMut(usize, u16),
) -> usize {
    if !archives_enabled {
        return 0;
    }
    if !finder_present || !locate() {
        return 0;
    }
    let mapped = if is_mapped() {
        map_name()
    } else {
        buffer_name
    };
    let file = match create_file(mapped, 0x40000, 0, a3) {
        None => return 0,
        Some(f) => f,
    };
    if file_ready(file) && (file_flags(file) & 1) == 0 {
        if !list_present() {
            create_list();
        }
        insert_into_list(file);
    }
    if a2 != 0 {
        store_field(file, a2);
        return file;
    }
    0
}

/// Archive open from an archive file: the name is normalised through
/// the seam; a flags value of 0xffff is replaced by the type lookup
/// on the last three characters; the directory and file hashes are
/// computed through the seam; the last-used archive is tried first
/// (type match, folder lookup, file lookup) and its stream returned
/// on success; otherwise the archive list is walked (skipping the
/// last-used one) with the same checks, and a hit also becomes the
/// new last-used archive; total failure returns null.
#[allow(clippy::too_many_arguments)]
pub fn open_from_archive(
    name: &str,
    buffer_size: u32,
    type_flags: u32,
    normalise: &mut dyn FnMut(&str) -> String,
    type_of_extension: &mut dyn FnMut(&str) -> u32,
    compute_hashes: &mut dyn FnMut(&str),
    last_archive: usize,
    archives: &[usize],
    has_type: &mut dyn FnMut(usize, u32) -> bool,
    find_folder: &mut dyn FnMut(usize) -> Option<usize>,
    find_file: &mut dyn FnMut(usize, usize) -> Option<usize>,
    open_stream: &mut dyn FnMut(usize, usize, usize, u32) -> usize,
    set_last: &mut dyn FnMut(usize),
) -> usize {
    let name = normalise(name);
    let type_flags = if type_flags == 0xffff {
        let ext_start = name.len().saturating_sub(3);
        type_of_extension(&name[ext_start..])
    } else {
        type_flags
    };
    compute_hashes(&name);
    if last_archive != 0 && has_type(last_archive, type_flags) {
        if let Some(folder) = find_folder(last_archive) {
            if let Some(file) = find_file(last_archive, folder) {
                return open_stream(last_archive, folder, file, buffer_size);
            }
        }
    }
    for &archive in archives {
        if archive != 0 && archive != last_archive && has_type(archive, type_flags) {
            if let Some(folder) = find_folder(archive) {
                if let Some(file) = find_file(archive, folder) {
                    set_last(archive);
                    return open_stream(archive, folder, file, buffer_size);
                }
            }
        }
    }
    0
}

/// Buffered archive read: the target position is
/// file_index + buffer_size + offset. Under the lock seam, when the
/// requested range overlaps the archive's buffered window, the
/// overlapping part is copied out first (clamped to size); a complete
/// fulfilment unlocks and returns size. Otherwise the archive
/// position/read-size are reset, a nonzero gap is skipped through the
/// seam and the true position set; the request is clamped to the
/// remaining value; when the position is inside the archive, either a
/// full buffer refill into the archive's own buffer (when size <
/// buffer capacity) — followed by the position reset and read-size
/// set seams — copying the smaller of result and size out of that
/// buffer, or a direct read of size; the true position advances by
/// the read result; returns copied + start.
pub struct BufferedReadState {
    pub file_index: u32,
    pub buffer_size: u32,
    pub value_id: u32,
}

#[allow(clippy::too_many_arguments)]
pub fn buffered_archive_read(
    state: &BufferedReadState,
    out: &mut [u8],
    size: u32,
    offset: u32,
    archive_pos: u32,
    archive_read_size: u32,
    archive_length: u32,
    archive_buffer_capacity: u32,
    archive_buffer: &mut [u8],
    lock: &mut dyn FnMut(),
    unlock: &mut dyn FnMut(),
    copy_out: &mut dyn FnMut(&mut [u8], usize, &[u8], usize, usize),
    reset_pos: &mut dyn FnMut(),
    skip: &mut dyn FnMut(u32),
    set_true_pos: &mut dyn FnMut(u32),
    refill: &mut dyn FnMut(&mut [u8], u32) -> u32,
    set_pos: &mut dyn FnMut(i32),
    set_read_size: &mut dyn FnMut(u32),
    direct_read: &mut dyn FnMut(&mut [u8], u32) -> u32,
) -> u32 {
    let mut size = size;
    let mut position = state.file_index + state.buffer_size + offset;
    lock();
    let difference = archive_pos;
    let read = difference.wrapping_sub(archive_read_size);
    let mut start = 0u32;
    let mut out_offset = 0usize;
    if read <= position && difference > position {
        let buffer_offset = position - read;
        let mut available = archive_read_size - buffer_offset;
        if available > size {
            available = size;
        }
        copy_out(
            out,
            out_offset,
            archive_buffer,
            buffer_offset as usize,
            available as usize,
        );
        out_offset += available as usize;
        if size == available {
            unlock();
            return size;
        }
        size -= available;
        position += available;
        start = available;
    }
    reset_pos();
    let gap = position.wrapping_sub(difference);
    if gap != 0 {
        skip(gap);
        set_true_pos(position);
    }
    if state.buffer_size + size + offset > state.value_id {
        size = state.value_id - (state.buffer_size + offset);
    }
    let mut copied = 0u32;
    let mut result = 0u32;
    if position < archive_length {
        if size < archive_buffer_capacity {
            // The refill fills the archive's own buffer, never the
            // output; the archive position is then reset and its
            // read size set to the refill result, and only then is
            // the copied part taken from that buffer.
            result = refill(&mut *archive_buffer, archive_buffer_capacity);
            set_pos(0);
            set_read_size(result);
            copied = if result < size { result } else { size };
            copy_out(out, out_offset, archive_buffer, 0, copied as usize);
        } else {
            result = direct_read(&mut out[out_offset..], size);
            copied = result;
        }
    }
    set_true_pos(position + result);
    unlock();
    copied + start
}

/// Recursive archive directory scan: the search path is
/// root + directory + "*.*"; a failed find returns 0. The directory
/// name (trailing separator stripped when longer than 1) is keyed
/// through the seam and looked up in the archive; subdirectories
/// (attributes & directory, first character not '.') recurse with
/// directory + name + "\\"; files in an archived directory whose
/// write time is newer than the given time are keyed and, when the
/// file lookup seam succeeds, counted. Returns the count.
#[allow(clippy::too_many_arguments)]
pub fn scan_archive_directory(
    root: &str,
    directory: &str,
    find_first: &mut dyn FnMut(String) -> Option<usize>,
    find_next: &mut dyn FnMut(usize) -> Option<(String, u32, i64)>,
    close_find: &mut dyn FnMut(usize),
    lookup_directory: &mut dyn FnMut(&str) -> Option<usize>,
    lookup_file: &mut dyn FnMut(usize, &str) -> bool,
    since: i64,
    recurse: &mut dyn FnMut(&str, &str) -> i32,
) -> i32 {
    let mut count = 0i32;
    let path = format!("{}{}*.*", root, directory);
    let handle = match find_first(path) {
        None => return 0,
        Some(h) => h,
    };
    let mut dir_name = directory.to_string();
    // The canon length is an 8-bit truncated strlen: directories
    // longer than 255 characters wrap before the > 1 check and the
    // trailing-separator strip position are computed.
    let uc_length = (dir_name.len() as u8) as usize;
    let mut in_archive = false;
    let mut dir_index = 0usize;
    if uc_length > 1 {
        dir_name.truncate(uc_length - 1);
    }
    // The directory lookup itself is unconditional: it runs even
    // when the truncated length is 0 or 1 and no strip happened.
    if let Some(index) = lookup_directory(&dir_name) {
        in_archive = true;
        dir_index = index;
    }
    loop {
        let entry = find_next(handle);
        match entry {
            None => break,
            Some((name, attributes, write_time)) => {
                if (attributes & 0x10) != 0 && !name.starts_with('.') {
                    let sub = format!("{}{}\\", directory, name);
                    count += recurse(root, &sub);
                } else if in_archive && write_time > since {
                    if lookup_file(dir_index, &name) {
                        count += 1;
                    }
                }
            }
        }
    }
    close_find(handle);
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insert_and_teardown() {
        let mut nexts = vec![None, None];
        let mut objects = vec![42usize, 0];
        insert_archive_into_list(
            7,
            &mut nexts,
            &mut objects,
            0,
            &mut || Some(1),
            &mut |_| {},
            &mut |_, _| panic!(),
        );
        assert_eq!(nexts[0], Some(1));
        assert_eq!(objects[1], 7);
        let mut head = 5usize;
        let mut table = [[1usize; 9]; 2];
        let cleared = std::cell::RefCell::new(Vec::new());
        teardown_archive_globals(
            &mut head,
            &[10, 11],
            &[],
            true,
            false,
            &mut |h| cleared.borrow_mut().push(h),
            &mut |e| cleared.borrow_mut().push(e),
            &mut table,
        );
        assert_eq!(head, 0);
        assert_eq!(*cleared.borrow(), vec![5, 10, 11]);
        assert!(table.iter().all(|r| r.iter().all(|&c| c == 0)));
    }

    #[test]
    fn load_list_routing() {
        let mut lines = vec![Some("a\\b".to_string()), Some("plain".to_string()), None].into_iter();
        let mut appended = Vec::new();
        load_archive_list(
            Some("list.txt"),
            &mut |_, size| {
                assert_eq!(size, 0x2800);
                Some(3)
            },
            &mut |_| panic!(),
            &mut |_| true,
            &mut |_| lines.next().flatten(),
            &mut |_| {},
            &mut |_| {},
            &mut |second, path, kind| appended.push((second, path, kind)),
        );
        assert_eq!(
            appended,
            vec![
                (true, "a\\b".to_string(), 1),
                (false, "plain".to_string(), 0)
            ]
        );
    }

    #[test]
    fn open_by_path_and_archive() {
        let out = open_archive_by_path(
            true,
            true,
            4,
            0,
            &mut || true,
            &mut || false,
            &mut || panic!(),
            "buf".to_string(),
            &mut |_, _, _, _| Some(88),
            &mut |_| true,
            &mut |_| 0,
            &mut || true,
            &mut || {},
            &mut |_| {},
            &mut |_, _| {},
        );
        assert_eq!(out, 88);
        let from = open_from_archive(
            "x.bsa",
            100,
            0xffff,
            &mut |s| s.to_string(),
            &mut |_| 2,
            &mut |_| {},
            50,
            &[50, 60],
            &mut |_, _| true,
            &mut |a| if a == 60 { Some(1) } else { None },
            &mut |_, _| Some(2),
            &mut |a, _, _, _| a + 1000,
            &mut |_| {},
        );
        assert_eq!(from, 1060);
    }

    #[test]
    fn open_by_path_passes_create_arguments() {
        let seen = std::cell::RefCell::new(Vec::new());
        let out = open_archive_by_path(
            true,
            true,
            4,
            9,
            &mut || true,
            &mut || true,
            &mut || "mapped-name".to_string(),
            "buf".to_string(),
            &mut |name, size, zero, a3| {
                seen.borrow_mut().push((name, size, zero, a3));
                Some(88)
            },
            &mut |_| true,
            &mut |_| 0,
            &mut || true,
            &mut || {},
            &mut |_| {},
            &mut |_, _| {},
        );
        assert_eq!(out, 88);
        assert_eq!(
            *seen.borrow(),
            vec![("mapped-name".to_string(), 0x40000, 0, 9)]
        );
    }

    #[test]
    fn buffered_read_window_hit() {
        let state = BufferedReadState {
            file_index: 0,
            buffer_size: 0,
            value_id: 1000,
        };
        let mut archive_buffer = [10u8, 11, 12, 13, 14, 15, 16, 17];
        let mut out = [0u8; 4];
        let copied = buffered_archive_read(
            &state,
            &mut out,
            4,
            2,
            8,
            8,
            100,
            16,
            &mut archive_buffer,
            &mut || {},
            &mut || {},
            &mut |dst, doff, src, soff, n| dst[doff..doff + n].copy_from_slice(&src[soff..soff + n]),
            &mut || panic!(),
            &mut |_| panic!(),
            &mut |_| panic!(),
            &mut |_, _| panic!(),
            &mut |_| panic!(),
            &mut |_| panic!(),
            &mut |_, _| panic!(),
        );
        assert_eq!(copied, 4);
        assert_eq!(out, [12, 13, 14, 15]);
    }

    #[test]
    fn buffered_read_refill_fills_archive_buffer() {
        let state = BufferedReadState {
            file_index: 0,
            buffer_size: 0,
            value_id: 1000,
        };
        let mut archive_buffer = [0u8; 16];
        let mut out = [0u8; 4];
        let events = std::cell::RefCell::new(Vec::new());
        let copied = buffered_archive_read(
            &state,
            &mut out,
            4,
            0,
            0,
            0,
            100,
            16,
            &mut archive_buffer,
            &mut || {},
            &mut || {},
            &mut |dst, doff, src, soff, n| dst[doff..doff + n].copy_from_slice(&src[soff..soff + n]),
            &mut || {},
            &mut |_| panic!(),
            &mut |_| {},
            &mut |buf, cap| {
                assert_eq!(cap, 16);
                buf[..6].copy_from_slice(&[20, 21, 22, 23, 24, 25]);
                events.borrow_mut().push("refill");
                6
            },
            &mut |v| events.borrow_mut().push(if v == 0 { "set_pos" } else { "?" }),
            &mut |n| {
                assert_eq!(n, 6);
                events.borrow_mut().push("set_read_size");
            },
            &mut |_, _| panic!(),
        );
        assert_eq!(copied, 4);
        // output came from the archive buffer the refill filled
        assert_eq!(out, [20, 21, 22, 23]);
        assert_eq!(
            *events.borrow(),
            vec!["refill", "set_pos", "set_read_size"]
        );
    }

    #[test]
    fn scan_directory_length_is_u8_truncated() {
        // 260-byte directory: truncated length is 4, so the name is
        // stripped to 3 bytes before the archive lookup.
        let directory = format!("abc{}", "x".repeat(257));
        assert_eq!(directory.len(), 260);
        let seen = std::cell::RefCell::new(Vec::new());
        let mut entries = vec![None].into_iter();
        let count = scan_archive_directory(
            "root\\",
            &directory,
            &mut |_| Some(1),
            &mut |_| entries.next().flatten(),
            &mut |_| {},
            &mut |name| {
                seen.borrow_mut().push(name.to_string());
                Some(3)
            },
            &mut |_, _| false,
            100,
            &mut |_, _| panic!(),
        );
        assert_eq!(count, 0);
        assert_eq!(*seen.borrow(), vec!["abc".to_string()]);
    }

    #[test]
    fn scan_lookup_runs_for_single_character_directory() {
        // Truncated length 1: no strip happens, but the directory
        // lookup must still run and decide membership, so a newer
        // file in an archived one-character directory is counted.
        // (With the lookup inside the length guard this counted 0.)
        let seen = std::cell::RefCell::new(Vec::new());
        let mut entries = vec![Some(("new.txt".to_string(), 0u32, 200i64)), None].into_iter();
        let count = scan_archive_directory(
            "root\\",
            "a",
            &mut |_| Some(1),
            &mut |_| entries.next().flatten(),
            &mut |_| {},
            &mut |name| {
                seen.borrow_mut().push(name.to_string());
                Some(3)
            },
            &mut |_, name| name == "new.txt",
            100,
            &mut |_, _| panic!(),
        );
        assert_eq!(count, 1);
        assert_eq!(*seen.borrow(), vec!["a".to_string()]);
    }

    #[test]
    fn scan_lookup_runs_for_wrapped_lengths() {
        // Lengths 256 and 257 wrap to truncated lengths 0 and 1:
        // no strip happens, yet the lookup must still run with the
        // full name and decide membership.
        for len in [256usize, 257] {
            let directory = "d".repeat(len);
            let seen = std::cell::RefCell::new(Vec::new());
            let mut entries =
                vec![Some(("new.txt".to_string(), 0u32, 200i64)), None].into_iter();
            let count = scan_archive_directory(
                "root\\",
                &directory,
                &mut |_| Some(1),
                &mut |_| entries.next().flatten(),
                &mut |_| {},
                &mut |name| {
                    seen.borrow_mut().push(name.to_string());
                    Some(3)
                },
                &mut |_, name| name == "new.txt",
                100,
                &mut |_, _| panic!(),
            );
            assert_eq!(count, 1, "length {len}");
            assert_eq!(*seen.borrow(), vec![directory.clone()], "length {len}");
        }
    }

    #[test]
    fn scan_counts_newer_files() {
        let mut entries = vec![
            Some(("new.txt".to_string(), 0u32, 200i64)),
            Some(("old.txt".to_string(), 0u32, 50i64)),
            None,
        ]
        .into_iter();
        let count = scan_archive_directory(
            "root\\",
            "data\\",
            &mut |_| Some(1),
            &mut |_| entries.next().flatten(),
            &mut |_| {},
            &mut |_| Some(3),
            &mut |_, name| name == "new.txt",
            100,
            &mut |_, _| panic!(),
        );
        assert_eq!(count, 1);
    }
}
