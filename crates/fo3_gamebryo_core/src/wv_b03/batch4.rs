//! Fourth batch: archive folder/file hash lookups, the two archive
//! string-fetch routines (loaded-block and streamed variants), and the
//! archive-system global initialisation.

/// One file entry: its name-hash key and its size/flags word (the
/// top bit is the compression flag, the low 31 bits the size).
#[derive(Clone, Copy)]
pub struct FileEntry {
    pub key: u64,
    pub size_flags: u32,
}

pub struct FolderEntry {
    pub key: u64,
    pub files: Vec<FileEntry>,
}

/// Archive lookup state shared by the folder and file lookups: the
/// two flag words, the cached index from the previous hit, the
/// search status word, and the global loose-file gate used by the
/// path verification blocks.
#[derive(Clone, Copy)]
pub struct LookupContext {
    pub flags1b4: u32,
    pub flags16c: u32,
    pub cached: u32,
    pub status: i32,
    pub loose_global: bool,
}

/// Seams for the lookups' external checks: the loose-file check and
/// the entry-type match of the file lookup, the name fetches used
/// by the path verification blocks, the path splitter, and the
/// name comparison (true when the names differ).
pub struct LookupSeams<'a> {
    pub loose_check: &'a mut dyn FnMut(&FileEntry, Option<&str>) -> bool,
    pub type_matches: &'a mut dyn FnMut(&FileEntry, bool) -> bool,
    pub folder_name: &'a mut dyn FnMut(u32) -> String,
    pub file_name: &'a mut dyn FnMut(u32, u32) -> String,
    pub split_path: &'a mut dyn FnMut(&str) -> String,
    pub name_differs: &'a mut dyn FnMut(&str, &str) -> bool,
}

/// Three-way key comparison: -1, 0, or 1 as the search key orders
/// against the entry key.
fn compare_key(key: u64, entry_key: u64) -> i32 {
    match key.cmp(&entry_key) {
        std::cmp::Ordering::Less => -1,
        std::cmp::Ordering::Equal => 0,
        std::cmp::Ordering::Greater => 1,
    }
}

/// Folder lookup: blocked outright when the low flag bit is set.
/// The cached index is tried first; on a miss a binary search over
/// the sorted folder keys runs (the status word is set to -1
/// first), and a hit updates the cache. After a search hit, when a
/// path is present, the global gate is on, and the first flag bit
/// of the second flag word is set, the fetched folder name is
/// compared against the split path and a difference fails the
/// lookup.
pub fn lookup_folder(
    folders: &[FolderEntry],
    ctx: &mut LookupContext,
    dir_key: u64,
    folder_index: &mut u32,
    path: Option<&str>,
    seams: &mut LookupSeams,
) -> bool {
    if ctx.flags1b4 & 1 != 0 {
        return false;
    }
    let mut result = false;
    let index = ctx.cached;
    if (index as usize) < folders.len() && compare_key(dir_key, folders[index as usize].key) == 0 {
        *folder_index = index;
        result = true;
    }
    if !result {
        ctx.status = -1;
        if !folders.is_empty() {
            let count = folders.len() as u32;
            let mut lower = 0u32;
            let mut upper = count;
            let mut middle = 0u32;
            let mut step = 1u32;
            let mut comparison = 0i32;
            while step != 0 {
                step = (upper - lower) >> 1;
                middle = lower + step;
                comparison = compare_key(dir_key, folders[middle as usize].key);
                if comparison > 0 {
                    lower = middle;
                } else if comparison < 0 {
                    upper = middle;
                } else {
                    break;
                }
            }
            if comparison == 0 {
                *folder_index = middle;
                ctx.cached = middle;
                result = true;
                if let Some(path) = path {
                    if ctx.loose_global && ctx.flags16c & 1 != 0 {
                        let buffer = (seams.split_path)(path);
                        let name = (seams.folder_name)(middle);
                        if (seams.name_differs)(&name, &buffer) {
                            result = false;
                        }
                    }
                }
            }
        }
    }
    result
}

/// File lookup inside one folder: blocked outright when the low
/// flag bit is set. The cached index is tried first, gated on the
/// caller flag or the entry/archive compression bits agreeing, a
/// nonzero size, and a key match; a loose-file hit there fails the
/// whole lookup at once. Otherwise a binary search runs, and a hit
/// must also pass the type match and the loose-file check before
/// the cache updates. After a search hit the path verification
/// block runs under the second flag bit of the second flag word.
#[allow(clippy::too_many_arguments)]
pub fn lookup_file(
    folders: &[FolderEntry],
    ctx: &mut LookupContext,
    folder_index: u32,
    file_key: u64,
    file_index: &mut u32,
    path: Option<&str>,
    flag: bool,
    seams: &mut LookupSeams,
) -> bool {
    if ctx.flags1b4 & 1 != 0 {
        return false;
    }
    let folder = &folders[folder_index as usize];
    let count = folder.files.len() as u32;
    let mut result = false;
    let index = ctx.cached;
    if index < count {
        let entry = &folder.files[index as usize];
        let gate = flag
            || (((entry.size_flags >> 31) ^ (ctx.flags1b4 >> 3)) & 1) == 0;
        if gate
            && entry.size_flags & 0x7fff_ffff != 0
            && compare_key(file_key, entry.key) == 0
        {
            if !(seams.loose_check)(entry, path) {
                *file_index = index;
                result = true;
            } else {
                return false;
            }
        }
    }
    if !result && count > 0 {
        let mut lower = 0u32;
        let mut upper = count;
        let mut middle = 0u32;
        let mut step = 1u32;
        let mut comparison = 0i32;
        while step != 0 {
            step = (upper - lower) >> 1;
            middle = lower + step;
            comparison = compare_key(file_key, folder.files[middle as usize].key);
            if comparison > 0 {
                lower = middle;
            } else if comparison < 0 {
                upper = middle;
            } else {
                break;
            }
        }
        if comparison == 0 {
            let entry = &folder.files[middle as usize];
            if (seams.type_matches)(entry, flag) && !(seams.loose_check)(entry, path) {
                *file_index = middle;
                ctx.cached = middle;
                result = true;
                if let Some(path) = path {
                    if ctx.loose_global && (ctx.flags16c >> 1) & 1 != 0 {
                        let buffer = (seams.split_path)(path);
                        let name = (seams.file_name)(folder_index, middle);
                        if (seams.name_differs)(&name, &buffer) {
                            result = false;
                        }
                    }
                }
            }
        }
    }
    result
}

/// Combined lookup: folder first, then file with the flag forced
/// on; returns the (folder, file) index pair on success.
pub fn lookup_entry(
    folders: &[FolderEntry],
    ctx: &mut LookupContext,
    dir_key: u64,
    file_key: u64,
    path: Option<&str>,
    seams: &mut LookupSeams,
) -> Option<(u32, u32)> {
    let mut folder_index = 0u32;
    let mut file_index = 0u32;
    if lookup_folder(folders, ctx, dir_key, &mut folder_index, path, seams)
        && lookup_file(
            folders,
            ctx,
            folder_index,
            file_key,
            &mut file_index,
            path,
            true,
            seams,
        )
    {
        return Some((folder_index, file_index));
    }
    None
}

/// Stream seams for the string fetches: seek to (offset, whence token)
/// and read bytes (the read wrapper's bookkeeping lives in the seam).
pub struct StreamSeams<'a> {
    pub seek_to: &'a mut dyn FnMut(u32, i32),
    pub read: &'a mut dyn FnMut(&mut [u8]) -> u32,
}

pub struct StringTable {
    pub flags_byte: u8,
    pub value_word: u32,
    pub count: u32,
    pub entry_indices: Vec<u32>,
    pub offsets: Vec<u32>,
    pub data: Vec<u8>,
    pub loaded_buffer: Vec<u8>,
    pub has_buffer: bool,
}

/// Fetches string `index`: from the loaded block when the loaded flag
/// (0x10) is set; otherwise, when the strings flag (bit 0 of the value
/// word) is set, walks the stream — seek to count*16 + 0x24 with the
/// first whence token, then per preceding string read its length byte
/// and seek past length + entry_index*16 with the second token — reads
/// the target length, replaces the buffer, and reads the string.
pub fn fetch_string(
    table: &mut StringTable,
    index: u32,
    whence_a: i32,
    whence_b: i32,
    seams: &mut StreamSeams,
    heap_free: &mut dyn FnMut(),
    allocate: &mut dyn FnMut(u32) -> Vec<u8>,
) -> Option<Vec<u8>> {
    if (table.flags_byte & 0x10) != 0 {
        let offset = table.offsets[index as usize] as usize;
        let mut end = offset;
        while end < table.data.len() && table.data[end] != 0 {
            end += 1;
        }
        return Some(table.data[offset..end].to_vec());
    } else if (table.value_word & 1) != 0 {
        let count = table.count;
        (seams.seek_to)(count * 16 + 0x24, whence_a);
        let mut len_byte = [0u8; 1];
        for i in 0..index {
            (seams.read)(&mut len_byte);
            let step = len_byte[0] as u32 + table.entry_indices[i as usize] * 16;
            (seams.seek_to)(step, whence_b);
        }
        (seams.read)(&mut len_byte);
        let len = len_byte[0] as u32;
        if table.has_buffer {
            heap_free();
            table.has_buffer = false;
            table.loaded_buffer = Vec::new();
        }
        table.loaded_buffer = allocate(len);
        table.has_buffer = true;
        let mut buffer = std::mem::take(&mut table.loaded_buffer);
        (seams.read)(&mut buffer);
        table.loaded_buffer = buffer;
        return Some(table.loaded_buffer.clone());
    }
    None
}

pub struct NameTable {
    pub flags_byte: u8,
    pub flags_word: u32,
    pub name_offset: u32,
    pub offsets: Vec<Vec<u32>>,
    pub folder_file_counts: Vec<u32>,
    pub name_buffer: Vec<u8>,
    pub has_name: bool,
}

fn read_name_bytes(seams: &mut StreamSeams, buffer: &mut Vec<u8>) {
    buffer.clear();
    let mut byte = [0u8; 1];
    (seams.read)(&mut byte);
    let mut len = 0usize;
    buffer.push(byte[0]);
    while buffer[len] != 0 {
        len += 1;
        (seams.read)(&mut byte);
        if buffer.len() <= len {
            buffer.push(byte[0]);
        } else {
            buffer[len] = byte[0];
        }
    }
}

fn skip_string(seams: &mut StreamSeams) {
    let mut c = [1u8; 1];
    while c[0] != 0 {
        (seams.read)(&mut c);
    }
}

/// Fetches the name of (folder, file): directly from the loaded name
/// block when flag 0x20 is set; otherwise, when bit 1 of the flags
/// word is set, the name buffer is rebuilt (0x100 bytes) and filled
/// either directly (seek to the entry offset) or by skipping all
/// preceding folders' and files' strings from the name offset. The
/// direct/skip choice uses the mode word: mode 1 reads bit 5 of the
/// flags word, other modes test the mode word itself.
pub fn fetch_name(
    table: &mut NameTable,
    folder: u32,
    file: u32,
    mode_word: i32,
    whence: i32,
    seams: &mut StreamSeams,
    heap_free: &mut dyn FnMut(),
    allocate: &mut dyn FnMut(u32) -> Vec<u8>,
) -> Option<Vec<u8>> {
    if (table.flags_byte & 0x20) != 0 {
        let offset = table.offsets[folder as usize][file as usize] as usize;
        let mut end = offset;
        while end < table.name_buffer.len() && table.name_buffer[end] != 0 {
            end += 1;
        }
        return Some(table.name_buffer[offset..end].to_vec());
    }
    if ((table.flags_word >> 1) & 1) != 0 {
        if table.has_name {
            heap_free();
            table.has_name = false;
        }
        table.name_buffer = allocate(0x100);
        table.has_name = true;
        let direct = if mode_word == 1 {
            ((table.flags_word >> 5) & 1) != 0
        } else {
            mode_word != 0
        };
        let mut buffer = std::mem::take(&mut table.name_buffer);
        if direct {
            let target = table.offsets[folder as usize][file as usize] + table.name_offset;
            (seams.seek_to)(target, whence);
            read_name_bytes(seams, &mut buffer);
        } else {
            (seams.seek_to)(table.name_offset, whence);
            for i in 0..folder {
                for _ in 0..table.folder_file_counts[i as usize] {
                    skip_string(seams);
                }
            }
            for _ in 0..file {
                skip_string(seams);
            }
            read_name_bytes(seams, &mut buffer);
        }
        table.name_buffer = buffer;
        let mut end = 0;
        while end < table.name_buffer.len() && table.name_buffer[end] != 0 {
            end += 1;
        }
        return Some(table.name_buffer[..end].to_vec());
    }
    None
}

/// Archive-system global initialisation: stores the use-archives flag;
/// copies the archive list into a fresh allocation of len+1 (or a
/// zero-length allocation holding an empty string when absent);
/// copies the master path (or the default-path token when absent)
/// into the fixed master buffer; stores the file buffer size.
pub struct ArchiveGlobals {
    pub use_archives: bool,
    pub archive_list: String,
    pub master_path: String,
    pub file_buffer_size: u32,
}

pub fn initialise_archive_globals(
    globals: &mut ArchiveGlobals,
    use_archives: bool,
    master_path: Option<&str>,
    archive_list: Option<&str>,
    file_buffer_size: u32,
    default_path_token: &str,
    allocate: &mut dyn FnMut(u32) -> String,
    copy_into: &mut dyn FnMut(&mut String, u32, &str),
) {
    globals.use_archives = use_archives;
    if let Some(list) = archive_list {
        let size = list.len() as u32 + 1;
        let mut buffer = allocate(size);
        copy_into(&mut buffer, size, list);
        globals.archive_list = buffer;
    } else {
        let mut buffer = allocate(0);
        buffer.clear();
        globals.archive_list = buffer;
    }
    if let Some(master) = master_path {
        copy_into(&mut globals.master_path, 0x104, master);
    } else {
        copy_into(&mut globals.master_path, 0x104, default_path_token);
    }
    globals.file_buffer_size = file_buffer_size;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folders() -> Vec<FolderEntry> {
        vec![
            FolderEntry {
                key: 10,
                files: vec![
                    FileEntry { key: 100, size_flags: 5 },
                    FileEntry { key: 200, size_flags: 5 },
                ],
            },
            FolderEntry {
                key: 20,
                files: vec![FileEntry { key: 300, size_flags: 5 }],
            },
        ]
    }

    fn ctx() -> LookupContext {
        LookupContext { flags1b4: 0, flags16c: 0, cached: 0, status: 0, loose_global: false }
    }

    fn seams() -> LookupSeams<'static> {
        LookupSeams {
            loose_check: Box::leak(Box::new(|_, _| false)),
            type_matches: Box::leak(Box::new(|_, _| true)),
            folder_name: Box::leak(Box::new(|_| String::new())),
            file_name: Box::leak(Box::new(|_, _| String::new())),
            split_path: Box::leak(Box::new(|_| String::new())),
            name_differs: Box::leak(Box::new(|_, _| false)),
        }
    }

    #[test]
    fn lookups() {
        let f = folders();
        let mut c = ctx();
        let mut fi = 0;
        assert!(lookup_folder(&f, &mut c, 20, &mut fi, Some("p"), &mut seams()));
        assert_eq!(fi, 1);
        // The search hit cached index 1 and set the status word.
        assert_eq!(c.cached, 1);
        assert_eq!(c.status, -1);
        assert_eq!(lookup_entry(&f, &mut ctx(), 10, 200, Some("p"), &mut seams()), Some((0, 1)));
        assert_eq!(lookup_entry(&f, &mut ctx(), 10, 999, Some("p"), &mut seams()), None);
        // No path is fine: the canon lookups do not gate on the path.
        assert_eq!(lookup_entry(&f, &mut ctx(), 10, 200, None, &mut seams()), Some((0, 1)));
    }

    #[test]
    fn lookup_blocked_flag_and_cached_fast_path() {
        let f = folders();
        // Low flag bit blocks both lookups outright.
        let mut blocked = LookupContext { flags1b4: 1, ..ctx() };
        let mut fi = 0;
        assert!(!lookup_folder(&f, &mut blocked, 10, &mut fi, None, &mut seams()));
        // Cached index hit: no search, so the status word is untouched.
        let mut c = LookupContext { cached: 1, ..ctx() };
        assert!(lookup_folder(&f, &mut c, 20, &mut fi, None, &mut seams()));
        assert_eq!(fi, 1);
        assert_eq!(c.status, 0);
    }

    #[test]
    fn lookup_folder_path_verification_can_veto() {
        let f = folders();
        let mut c = LookupContext { flags16c: 1, loose_global: true, ..ctx() };
        let mut s = LookupSeams {
            loose_check: &mut |_, _| false,
            type_matches: &mut |_, _| true,
            folder_name: &mut |_| "other".to_string(),
            file_name: &mut |_, _| String::new(),
            split_path: &mut |_| "dir".to_string(),
            name_differs: &mut |a, b| a != b,
        };
        let mut fi = 0;
        assert!(!lookup_folder(&f, &mut c, 20, &mut fi, Some("dir\\x"), &mut s));
    }

    #[test]
    fn lookup_file_cached_loose_hit_fails_fast() {
        let f = folders();
        // Cached file index 0 matches key 100 but the loose check
        // hits: the canon file lookup returns false at once instead
        // of falling through to the search.
        let mut c = ctx();
        let mut s = LookupSeams {
            loose_check: &mut |_, _| true,
            type_matches: &mut |_, _| true,
            folder_name: &mut |_| String::new(),
            file_name: &mut |_, _| String::new(),
            split_path: &mut |_| String::new(),
            name_differs: &mut |_, _| false,
        };
        let mut fi = 0;
        assert!(!lookup_file(&f, &mut c, 0, 100, &mut fi, None, true, &mut s));
    }

    #[test]
    fn fetch_string_streamed() {
        // Stream content: at the table start, len byte 3 for string 0,
        // then string 1's len byte 2 and its bytes "hi".
        // Header table sits at count*16 + 0x24 = 68: string 0's length
        // byte there, then a relative seek of 3 lands on string 1's
        // length byte (2) followed by its bytes.
        let mut stream = vec![0u8; 80];
        stream[68] = 3;
        stream[72] = 2;
        stream[73] = b'h';
        stream[74] = b'i';
        use std::cell::RefCell;
        let pos = RefCell::new(0usize);
        let seeks = RefCell::new(Vec::new());
        let mut table = StringTable {
            flags_byte: 0,
            value_word: 1,
            count: 2,
            entry_indices: vec![0, 0],
            offsets: vec![],
            data: vec![],
            loaded_buffer: vec![],
            has_buffer: false,
        };
        let result = {
            let mut seek = |offset: u32, whence: i32| {
                seeks.borrow_mut().push((offset, whence));
                if whence == 111 {
                    *pos.borrow_mut() = offset as usize;
                } else {
                    *pos.borrow_mut() += offset as usize;
                }
            };
            let mut read = |buf: &mut [u8]| -> u32 {
                let n = buf.len();
                let start = *pos.borrow();
                buf.copy_from_slice(&stream[start..start + n]);
                *pos.borrow_mut() = start + n;
                n as u32
            };
            let mut seams = StreamSeams {
                seek_to: &mut seek,
                read: &mut read,
            };
            fetch_string(
                &mut table,
                1,
                111,
                222,
                &mut seams,
                &mut || {},
                &mut |len| vec![0u8; len as usize],
            )
        };
        assert_eq!(seeks.borrow()[0], (68, 111));
        assert_eq!(result, Some(b"hi".to_vec()));
    }

    #[test]
    fn fetch_string_loaded() {
        let mut table = StringTable {
            flags_byte: 0x10,
            value_word: 0,
            count: 0,
            entry_indices: vec![],
            offsets: vec![0, 4],
            data: b"one\0two\0".to_vec(),
            loaded_buffer: vec![],
            has_buffer: false,
        };
        let mut seek = |_: u32, _: i32| {};
        let mut read = |_: &mut [u8]| 0u32;
        let mut seams = StreamSeams {
            seek_to: &mut seek,
            read: &mut read,
        };
        let r = fetch_string(&mut table, 1, 0, 0, &mut seams, &mut || {}, &mut |_| vec![]);
        assert_eq!(r, Some(b"two".to_vec()));
    }

    #[test]
    fn globals_init() {
        let mut g = ArchiveGlobals {
            use_archives: false,
            archive_list: String::new(),
            master_path: String::new(),
            file_buffer_size: 0,
        };
        initialise_archive_globals(
            &mut g,
            true,
            None,
            Some("a.bsa"),
            4096,
            "default\\master",
            &mut |_| String::new(),
            &mut |buf, _size, src| {
                buf.clear();
                buf.push_str(src);
            },
        );
        assert!(g.use_archives);
        assert_eq!(g.archive_list, "a.bsa");
        assert_eq!(g.master_path, "default\\master");
        assert_eq!(g.file_buffer_size, 4096);
    }
}
