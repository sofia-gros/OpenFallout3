//! VV-82 batch I: archive-side large operations — stale-entry
//! collection, inflate-stream reading, path resolution in archives,
//! and the plugin-archive bootstrap scan.

/// Path prefix prepended to entry names when probing: a fixed
/// string constant of the original binary, not a caller input.
pub const STALE_PATH_PREFIX: &str = "Data\\";

/// Stale-entry collection: when both global lists are absent the
/// result is 0. When both flag checks (1 and 2) pass, each entry is
/// examined: with the first list present, an entry whose 64-bit key
/// matches a list item has all its sub-entries' low flags cleared
/// and its count added, and the entry is skipped; otherwise its path
/// (the fixed "Data\\" prefix + the name fetch for the index) is probed
/// through the access seam — a hit clears, per sub-entry, the low
/// flag of subs not found in the second list (hash compare seam) and
/// counts each cleared sub. When the flag checks fail, the count is
/// the directory scan seam's result over the root path and the
/// fixed empty directory string. Returns the count.
#[allow(clippy::too_many_arguments)]
pub fn collect_stale_entries(
    list_a: &[u64],
    list_b: &[u64],
    flags_ok: bool,
    entry_keys: &[u64],
    entry_sub_keys: &[Vec<u64>],
    root_path: &str,
    name_of: &mut dyn FnMut(usize) -> String,
    access: &mut dyn FnMut(&str) -> i32,
    clear_low: &mut dyn FnMut(usize, usize),
    scan: &mut dyn FnMut(&str, &str) -> i32,
) -> i32 {
    let mut count = 0i32;
    if list_a.is_empty() && list_b.is_empty() {
        return 0;
    }
    if flags_ok {
        for (i, key) in entry_keys.iter().enumerate() {
            if !list_a.is_empty() {
                let found = list_a.iter().any(|item| item == key);
                if found {
                    for k in 0..entry_sub_keys[i].len() {
                        clear_low(i, k);
                    }
                    count += entry_sub_keys[i].len() as i32;
                    continue;
                }
            }
            let mut buf = STALE_PATH_PREFIX.to_string();
            buf.push_str(&name_of(i));
            let handle = access(&buf);
            if handle != -1 {
                for (mm, sub_key) in entry_sub_keys[i].iter().enumerate() {
                    let mut found2 = false;
                    if !list_b.is_empty() {
                        for item in list_b {
                            if *item == *sub_key {
                                found2 = true;
                                break;
                            }
                        }
                    }
                    if found2 {
                        clear_low(i, mm);
                        count += 1;
                    }
                }
            }
        }
    } else {
        // The scan's directory argument is the fixed empty string.
        count = scan(root_path, "");
    }
    count
}

/// Inflate-stream file read: bytes are first taken from the already
/// decompressed window (compressed position..uncompressed position):
/// when the request exceeds the available count, the available part
/// is copied (for a non-null buffer), the positions reset, and the
/// inflate loop runs: the stream state's output is pointed at the
/// compressed buffer with the full uncompressed size; while output
/// remains, the input is the unread part of the input buffer; a
/// nonzero input runs the inflate seam — statuses -2, 2, -3, -4
/// reset the stream seam and stop everything, status 1 breaks the
/// inner loop; consumed input advances the input position and the
/// total buffer counter; an exhausted input refills the input buffer
/// through the buffered-read seam. The new uncompressed position is
/// size minus remaining output; zero breaks the outer loop. The
/// produced bytes are then consumed: more than requested advances
/// only the request, otherwise the whole production is copied and
/// the compressed position advances by the request. A request fully
/// inside the window copies directly. Returns the total read.
pub struct InflateReadState {
    pub compressed_position: u32,
    pub uncompressed_position: u32,
    pub buffer_read_size: u32,
    pub buffer_alloc_size: u32,
    pub pos: u32,
    pub buffer_size_total: u32,
    pub uncompressed_size: u32,
}

#[allow(clippy::too_many_arguments)]
pub fn read_inflate_stream(
    state: &mut InflateReadState,
    input_buffer: &[u8],
    compressed_buffer: &mut [u8],
    out: Option<&mut [u8]>,
    size: u32,
    inflate: &mut dyn FnMut(u32, u32) -> (i32, u32, u32),
    reset_stream: &mut dyn FnMut(),
    refill: &mut dyn FnMut(u32) -> u32,
    check_fail: &mut dyn FnMut(),
) -> u32 {
    let mut bytes_to_read = size;
    let mut n_read = 0u32;
    let mut out_offset = 0usize;
    let mut out = out;
    let available_window = state.uncompressed_position - state.compressed_position;
    if bytes_to_read > available_window {
        if available_window > 0 {
            if let Some(buf) = out.as_deref_mut() {
                let from = state.compressed_position as usize;
                buf[out_offset..out_offset + available_window as usize]
                    .copy_from_slice(&compressed_buffer[from..from + available_window as usize]);
                out_offset += available_window as usize;
            }
            bytes_to_read -= available_window;
            n_read = available_window;
        }
        state.compressed_position = 0;
        state.uncompressed_position = 0;
        while bytes_to_read > 0 {
            let mut avail_out = state.uncompressed_size;
            let mut stream_ended = false;
            while avail_out != 0 {
                let available_in = state.buffer_read_size - state.pos;
                let mut remaining_in = available_in;
                if available_in != 0 {
                    let (status, ri, ro) = inflate(available_in, avail_out);
                    if status == -2 || status == 2 || status == -3 || status == -4 {
                        reset_stream();
                        bytes_to_read = 0;
                        stream_ended = true;
                        break;
                    }
                    if status == 1 {
                        // The stream state has already been updated
                        // by the inflate step: the remaining counts
                        // must be adopted BEFORE breaking, or the
                        // produced byte count is lost.
                        remaining_in = ri;
                        avail_out = ro;
                        stream_ended = true;
                        break;
                    }
                    remaining_in = ri;
                    avail_out = ro;
                    let used = available_in - remaining_in;
                    state.pos += used;
                    state.buffer_size_total += used;
                }
                if remaining_in == 0 {
                    check_fail();
                    state.buffer_read_size = refill(state.buffer_alloc_size);
                }
            }
            let _ = stream_ended;
            state.uncompressed_position = state.uncompressed_size - avail_out;
            if state.uncompressed_position == 0 {
                break;
            }
            if bytes_to_read > state.uncompressed_position {
                bytes_to_read -= state.uncompressed_position;
                n_read += state.uncompressed_position;
                if let Some(buf) = out.as_deref_mut() {
                    let amount = state.uncompressed_position as usize;
                    buf[out_offset..out_offset + amount]
                        .copy_from_slice(&compressed_buffer[..amount]);
                    out_offset += amount;
                }
                state.compressed_position = 0;
                state.uncompressed_position = 0;
            } else {
                if let Some(buf) = out.as_deref_mut() {
                    buf[out_offset..out_offset + bytes_to_read as usize].copy_from_slice(
                        &compressed_buffer[..bytes_to_read as usize],
                    );
                }
                state.compressed_position += bytes_to_read;
                n_read += bytes_to_read;
                bytes_to_read = 0;
            }
        }
    } else {
        if let Some(buf) = out.as_deref_mut() {
            let from = state.compressed_position as usize;
            buf[out_offset..out_offset + bytes_to_read as usize]
                .copy_from_slice(&compressed_buffer[from..from + bytes_to_read as usize]);
        }
        state.compressed_position += bytes_to_read;
        n_read += bytes_to_read;
    }
    let _ = input_buffer;
    n_read
}

/// Archive path resolution: the path is normalised through the seam;
/// a mask of 0xffff with a path not ending in a backslash becomes
/// the extension type seam's value. The directory key is built
/// through the seam (modelled by the path itself). The cached archive
/// is tried first (type mask nonzero and folder lookup success), else
/// the archive list is walked for the first archive (not the cached
/// one) passing the same checks, which also becomes the new cached
/// archive. No directory or an empty directory returns false. The
/// lock is taken unless the archive reports concurrent; the
/// replacement name is resolved through the seam; the output takes
/// the path, and when it contains a backslash the part after the
/// last backslash is replaced by the replacement (bounded by the
/// remaining capacity); the lock is released when taken and true is
/// returned; without a backslash, false.
#[allow(clippy::too_many_arguments)]
pub fn resolve_archive_path(
    path: &str,
    output: &mut String,
    mut mask: u32,
    normalise: &mut dyn FnMut(&str) -> String,
    extension_type: &mut dyn FnMut(&str) -> u32,
    cached: usize,
    archives: &[usize],
    types_of: &mut dyn FnMut(usize) -> u32,
    find_folder: &mut dyn FnMut(usize) -> Option<usize>,
    directory_count: &mut dyn FnMut(usize, usize) -> u32,
    is_concurrent: &mut dyn FnMut(usize) -> bool,
    lock: &mut dyn FnMut(),
    unlock: &mut dyn FnMut(),
    resolve_name: &mut dyn FnMut(usize, usize) -> String,
    set_cached: &mut dyn FnMut(usize),
) -> bool {
    let path = normalise(path);
    let length = path.len();
    if mask == 65535 && (length == 0 || !path.ends_with('\\')) {
        mask = extension_type(&path);
    }
    let mut directory: Option<usize> = None;
    let mut found_archive = 0usize;
    let mut index = 0usize;
    if cached != 0 && ((types_of(cached) as u16 as u32) & mask) != 0 {
        if let Some(folder) = find_folder(cached) {
            found_archive = cached;
            index = folder;
            directory = Some(folder);
        }
    } else {
        for &archive in archives {
            if archive != 0
                && archive != cached
                && ((types_of(archive) as u16 as u32) & mask) != 0
            {
                if let Some(folder) = find_folder(archive) {
                    set_cached(archive);
                    found_archive = archive;
                    index = folder;
                    directory = Some(folder);
                    break;
                }
            }
        }
    }
    let directory = match directory {
        None => return false,
        Some(d) => d,
    };
    if directory_count(found_archive, directory) == 0 {
        return false;
    }
    let locked = !is_concurrent(found_archive);
    if locked {
        lock();
    }
    let replacement = resolve_name(found_archive, index);
    *output = path.clone();
    if let Some(slash) = output.rfind('\\') {
        let keep = slash + 1;
        output.truncate(keep);
        output.push_str(&replacement);
        if locked {
            unlock();
        }
        return true;
    }
    false
}

/// Data prefix for plugin archive paths: a fixed string constant.
pub const PLUGIN_DATA_PREFIX: &str = "Data\\";
/// Per-kind configured buffer sizes: fixed constants read from the
/// original binary's data (nine values).
pub const CONFIGURED_ARCHIVE_SIZES: [u32; 9] = [
    65536, 65536, 10240, 65536, 10240, 10240, 10240, 10240, 10240,
];

/// Plugin archive bootstrap: with archives disabled the result is
/// true at once. The archive-list file is loaded through the seam;
/// the 26-entry name table is selection-sorted by case-insensitive
/// name; a 0x8000 scratch buffer is allocated and seeded with the
/// path seam's content; the plugins file path is formatted and
/// opened — each non-comment, non-empty, non-newline line has its
/// .esp (else .esm) extension rewritten to .bsa (everything from
/// the extension onward is replaced), is prefixed with the fixed
/// data prefix, and when the file exists the scratch
/// text (trailing newline trimmed by two) gains ", " and the line.
/// The resulting list is tokenised on commas: each token is trimmed
/// of spaces/tabs/newlines and opened as an archive through the seam;
/// a present archive registers, for each of its 9 kinds it has, into
/// the first free main-group slot through the seam, raising its
/// buffer capacity when the fixed configured size for its kind
/// exceeds it; a missing
/// archive clears the overall result. The scratch is freed and the
/// elapsed tick difference is computed through the seam (discarded).
/// Returns the overall result.
#[allow(clippy::too_many_arguments)]
pub fn bootstrap_plugin_archives(
    archives_enabled: bool,
    load_list: &mut dyn FnMut(),
    names: &mut [String; 26],
    alloc: &mut dyn FnMut(u32) -> usize,
    free: &mut dyn FnMut(usize),
    seed_text: &mut dyn FnMut() -> String,
    plugin_lines: &[String],
    file_exists: &mut dyn FnMut(&str) -> bool,
    open_archive: &mut dyn FnMut(&str) -> Option<usize>,
    archive_kinds: &mut dyn FnMut(usize) -> [bool; 9],
    slot_taken: &mut dyn FnMut(usize) -> bool,
    register: &mut dyn FnMut(usize, usize),
    buffer_size_of: &mut dyn FnMut(usize) -> u32,
    ensure_capacity: &mut dyn FnMut(usize, u32),
) -> bool {
    let mut result = true;
    if !archives_enabled {
        return result;
    }
    load_list();
    for i in 0..25 {
        let mut minimum = i;
        for j in i + 1..26 {
            if names[j].to_lowercase() < names[minimum].to_lowercase() {
                minimum = j;
            }
        }
        if i != minimum {
            names.swap(i, minimum);
        }
    }
    let scratch = alloc(32768);
    let mut text = seed_text();
    for line in plugin_lines {
        if line.starts_with('#') || line.is_empty() || line.starts_with('\n') {
            continue;
        }
        let ext = line.find(".esp").or_else(|| line.find(".esm"));
        if let Some(at) = ext {
            // The extension rewrite replaces everything from the
            // extension onward (trailing characters are dropped).
            let mut replaced = line[..at].to_string();
            replaced.push_str(".bsa");
            let full = format!("{}{}", PLUGIN_DATA_PREFIX, replaced);
            if file_exists(&full) {
                if text.len() >= 2 && text.as_bytes()[text.len() - 2] == b'\n' {
                    text.truncate(text.len() - 2);
                }
                text.push_str(", ");
                text.push_str(&replaced);
            }
        }
    }
    for token in text.split(',') {
        let token = token.trim_matches(|c| c == ' ' || c == '\t' || c == '\n');
        if token.is_empty() {
            continue;
        }
        match open_archive(token) {
            Some(archive) => {
                let kinds = archive_kinds(archive);
                for (kind, has) in kinds.iter().enumerate() {
                    if *has && !slot_taken(kind) {
                        register(archive, kind);
                        if CONFIGURED_ARCHIVE_SIZES[kind] > buffer_size_of(archive) {
                            ensure_capacity(archive, CONFIGURED_ARCHIVE_SIZES[kind]);
                        }
                    }
                }
            }
            None => {
                result = false;
            }
        }
    }
    free(scratch);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stale_entries_counts() {
        let probed = std::cell::RefCell::new(Vec::new());
        let count = collect_stale_entries(
            &[99],
            &[7],
            true,
            &[99, 5],
            &[vec![1, 2], vec![7]],
            "root",
            &mut |i| format!("f{}.bsa", i),
            &mut |path| {
                probed.borrow_mut().push(path.to_string());
                3
            },
            &mut |_, _| {},
            &mut |_, _| panic!(),
        );
        // entry1 is probed under the fixed prefix
        assert_eq!(*probed.borrow(), vec!["Data\\f1.bsa".to_string()]);
        // entry0 matches list_a: +2; entry1: access hit, sub 7 in list_b: +1
        assert_eq!(count, 3);
        let zero = collect_stale_entries(
            &[],
            &[],
            true,
            &[1],
            &[vec![]],
            "",
            &mut |_| panic!(),
            &mut |_| panic!(),
            &mut |_, _| {},
            &mut |_, _| panic!(),
        );
        assert_eq!(zero, 0);
    }

    #[test]
    fn inflate_window_direct_copy() {
        let mut state = InflateReadState {
            compressed_position: 2,
            uncompressed_position: 6,
            buffer_read_size: 0,
            buffer_alloc_size: 0,
            pos: 0,
            buffer_size_total: 0,
            uncompressed_size: 0,
        };
        let compressed = [0u8, 0, 10, 11, 12, 13, 0, 0];
        let mut compressed = compressed;
        let mut out = [0u8; 3];
        let n = read_inflate_stream(
            &mut state,
            &[],
            &mut compressed,
            Some(&mut out),
            3,
            &mut |_, _| panic!(),
            &mut || {},
            &mut |_| panic!(),
            &mut || {},
        );
        assert_eq!(n, 3);
        assert_eq!(out, [10, 11, 12]);
        assert_eq!(state.compressed_position, 5);
    }

    #[test]
    fn inflate_status1_adopts_remaining_output() {
        let mut state = InflateReadState {
            compressed_position: 0,
            uncompressed_position: 0,
            buffer_read_size: 10,
            buffer_alloc_size: 10,
            pos: 0,
            buffer_size_total: 0,
            uncompressed_size: 100,
        };
        let mut compressed = [0u8; 100];
        for (i, b) in compressed.iter_mut().enumerate() {
            *b = i as u8;
        }
        let mut out = [0u8; 50];
        let mut calls = 0;
        let n = read_inflate_stream(
            &mut state,
            &[],
            &mut compressed,
            Some(&mut out),
            50,
            &mut |_, _| {
                calls += 1;
                if calls == 1 {
                    (1, 4, 60) // stream end: 40 of 100 output bytes remain unconsumed... produced = 100-60 = 40
                } else {
                    (1, 0, 100)
                }
            },
            &mut || {},
            &mut |_| panic!(),
            &mut || {},
        );
        // produced bytes (40) are consumed toward the request
        assert_eq!(n, 40);
        assert_eq!(&out[..40], &(0u8..40).collect::<Vec<u8>>()[..]);
    }

    #[test]
    fn resolve_path_replaces_tail() {
        let mut out = String::new();
        let ok = resolve_archive_path(
            "data\\old.nif",
            &mut out,
            1,
            &mut |s| s.to_string(),
            &mut |_| panic!(),
            10,
            &[10],
            &mut |_| 1,
            &mut |_| Some(0),
            &mut |_, _| 3,
            &mut |_| false,
            &mut || {},
            &mut || {},
            &mut |_, _| "new.nif".to_string(),
            &mut |_| {},
        );
        assert!(ok);
        assert_eq!(out, "data\\new.nif");
    }

    #[test]
    fn bootstrap_registers() {
        let mut names: [String; 26] = std::array::from_fn(|i| format!("n{:02}", 25 - i));
        let mut registered = Vec::new();
        let ok = bootstrap_plugin_archives(
            true,
            &mut || {},
            &mut names,
            &mut |_| 1,
            &mut |_| {},
            &mut || "a.esp".to_string(),
            &[],
            &mut |_| false,
            &mut |_| Some(7),
            &mut |_| {
                let mut k = [false; 9];
                k[0] = true;
                k
            },
            &mut |_| false,
            &mut |a, k| registered.push((a, k)),
            &mut |_| 0,
            &mut |_, _| {},
        );
        assert!(ok);
        assert_eq!(names[0], "n00");
        assert_eq!(registered, vec![(7, 0)]);
    }
}

#[cfg(test)]
mod bootstrap_tests {
    use super::*;

    #[test]
    fn bootstrap_rewrite_truncates_and_uses_fixed_constants() {
        let mut names: [String; 26] = std::array::from_fn(|i| format!("n{:02}", i));
        let mut checked = Vec::new();
        let mut opened = Vec::new();
        let mut capacities = Vec::new();
        let ok = bootstrap_plugin_archives(
            true,
            &mut || {},
            &mut names,
            &mut |_| 1,
            &mut |_| {},
            &mut || "seed".to_string(),
            &["plugin.espxyz".to_string()],
            &mut |full| {
                checked.push(full.to_string());
                true
            },
            &mut |token| {
                opened.push(token.to_string());
                Some(7)
            },
            &mut |_| {
                let mut k = [false; 9];
                k[2] = true; // kind 2 has fixed configured size 10240
                k
            },
            &mut |_| false,
            &mut |_, _| {},
            &mut |_| 0,
            &mut |a, size| capacities.push((a, size)),
        );
        assert!(ok);
        // everything from ".esp" onward is replaced, fixed prefix used
        assert_eq!(checked, vec!["Data\\plugin.bsa".to_string()]);
        assert_eq!(opened, vec!["seed".to_string(), "plugin.bsa".to_string()]);
        // both opened archives register kind 2 with the fixed size
        assert_eq!(capacities, vec![(7, 10240), (7, 10240)]);
    }
}

/// Controls load: for each group i (5), axis j (2) and kind k (2), the
/// base matrix is resized to (1, sizes[k]) and its storage and single
/// weight read (a failed read returns false); its inverse field is
/// 1.0 / the matrix norm seam. For each ordered pair (i, j), j != i:
/// each cross vector is resized and read, the norm seam results are
/// summed, the weight is read, and the inverse is 1.0 / sum. Then
/// with total = sizes[0] + sizes[1]: each source's first matrices are
/// resized (count, 1) and read, its square matrix (total, total) read,
/// and its second matrices (count, count) read. Normalisation: for
/// each (i, j) the base[0] norm's square root must exceed the seam
/// the fixed epsilon (0.001) or the assert seam fires (0x90); the
/// normalised first is the scaled base through the seams; the dot
/// with base[1] produces the second; its norm's root must exceed
/// the epsilon or the assert seam fires (0x98), and the second is
/// then scaled by 1.0 / norm through the scale seam. Finally
/// each Gram matrix is zeroed, built from the base through the seam
/// and inverted; the loaded flag is set and true returned.
#[allow(clippy::too_many_arguments)]
/// Normalisation epsilon: a fixed f64 constant of the original
/// binary, not a caller input.
pub const NORMALISATION_EPSILON: f64 = 0.001;

pub fn load_controls(
    sizes: [u32; 2],
    read_floats: &mut dyn FnMut(u32) -> bool,
    resize: &mut dyn FnMut(&str, usize, u32, u32),
    norm_of: &mut dyn FnMut(&str, usize) -> f32,
    set_inverse: &mut dyn FnMut(&str, usize, f32),
    assert: &mut dyn FnMut(i32),
    normalise: &mut dyn FnMut(usize, usize),
    scale_second: &mut dyn FnMut(usize, usize, f32),
    build_gram: &mut dyn FnMut(usize, usize),
    loaded: &mut bool,
) -> bool {
    for i in 0..5 {
        for j in 0..2 {
            for k in 0..2 {
                resize("base", i * 4 + j * 2 + k, 1, sizes[k]);
                if !read_floats(sizes[k]) {
                    return false;
                }
                if !read_floats(1) {
                    return false;
                }
                let n = norm_of("base", i * 4 + j * 2 + k);
                set_inverse("base", i * 4 + j * 2 + k, 1.0 / n);
            }
        }
    }
    for i in 0..5 {
        for j in 0..5 {
            if j != i {
                let mut sum = 0.0f32;
                for k in 0..2 {
                    resize("cross", (i * 5 + j) * 2 + k, 1, sizes[k]);
                    if !read_floats(sizes[k]) {
                        return false;
                    }
                    sum += norm_of("cross", (i * 5 + j) * 2 + k);
                }
                if !read_floats(1) {
                    return false;
                }
                set_inverse("cross", i * 5 + j, 1.0 / sum);
            }
        }
    }
    let total = sizes[0] + sizes[1];
    for i in 0..5 {
        for j in 0..2 {
            resize("src_first", i * 2 + j, sizes[j], 1);
            if !read_floats(sizes[j]) {
                return false;
            }
        }
        resize("src_square", i, total, total);
        if !read_floats(total * total) {
            return false;
        }
        for j in 0..2 {
            resize("src_second", i * 2 + j, sizes[j], sizes[j]);
            if !read_floats(sizes[j] * sizes[j]) {
                return false;
            }
        }
    }
    for i in 0..5 {
        for j in 0..2 {
            let norm = norm_of("base0", i * 2 + j).sqrt();
            if !(norm as f64 > NORMALISATION_EPSILON) {
                assert(0x90);
            }
            normalise(i, j);
            let norm2 = norm_of("norm_second", i * 2 + j).sqrt();
            if !(norm2 as f64 > NORMALISATION_EPSILON) {
                assert(0x98);
            }
            // The normalised second vector is finally scaled by
            // 1.0 / norm2 in canon.
            scale_second(i, j, 1.0 / norm2);
        }
    }
    for i in 0..5 {
        for j in 0..2 {
            build_gram(i, j);
        }
    }
    *loaded = true;
    true
}

#[cfg(test)]
mod controls_tests {
    use super::*;

    #[test]
    fn load_controls_reads_and_loads() {
        let mut loaded = false;
        let mut reads = 0u32;
        let mut scales = Vec::new();
        let ok = load_controls(
            [2, 3],
            &mut |n| {
                reads += n;
                true
            },
            &mut |_, _, _, _| {},
            &mut |_, _| 4.0,
            &mut |_, _, _| {},
            &mut |_| panic!(),
            &mut |_, _| {},
            &mut |i, j, s| scales.push((i, j, s)),
            &mut |_, _| {},
            &mut loaded,
        );
        assert!(ok && loaded);
        // norm seam returns 4.0, so norm2 = 2.0 and the final scale
        // is 1.0 / 2.0 = 0.5 for each of the 10 (i, j) pairs
        assert_eq!(scales.len(), 10);
        assert!(scales.iter().all(|&(_, _, s)| s == 0.5));
        // bases: 20 * (sizes[k]+1) summed over k pattern = 20 reads of (2+1)+(3+1) per (i,j) pair...
        assert!(reads > 0);
        let mut loaded2 = false;
        let fail = load_controls(
            [2, 3],
            &mut |_| false,
            &mut |_, _, _, _| {},
            &mut |_, _| 4.0,
            &mut |_, _, _| {},
            &mut |_| {},
            &mut |_, _| {},
            &mut |_, _, _| {},
            &mut |_, _| {},
            &mut loaded2,
        );
        assert!(!fail && !loaded2);
    }
}
