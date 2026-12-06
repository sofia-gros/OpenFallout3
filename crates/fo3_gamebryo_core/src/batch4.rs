//! Fourth batch: archive folder/file hash lookups, the two archive
//! string-fetch routines (loaded-block and streamed variants), and the
//! archive-system global initialisation.

/// One file entry: only its first word (the name hash) is consulted.
#[derive(Clone, Copy)]
pub struct FileEntry {
    pub hash_word: i32,
}

pub struct FolderEntry {
    pub hash_word: i32,
    pub files: Vec<FileEntry>,
}

/// Folder lookup: the first folder whose hash word equals the
/// directory hash's first word, with a non-null path, wins.
pub fn lookup_folder(
    folders: &[FolderEntry],
    dir_hash_word: u32,
    folder_index: &mut u32,
    path_present: bool,
) -> bool {
    for i in 0..folders.len() {
        if folders[i].hash_word == dir_hash_word as i32 && path_present {
            *folder_index = i as u32;
            return true;
        }
    }
    false
}

/// File lookup inside one folder: the first file whose hash word
/// equals the file hash's first word wins, provided the flag is set
/// or a path is present.
pub fn lookup_file(
    folders: &[FolderEntry],
    folder_index: u32,
    file_hash_word: u32,
    file_index: &mut u32,
    path_present: bool,
    flag: bool,
) -> bool {
    let folder = &folders[folder_index as usize];
    for i in 0..folder.files.len() {
        if folder.files[i].hash_word == file_hash_word as i32 && (flag || path_present) {
            *file_index = i as u32;
            return true;
        }
    }
    false
}

/// Combined lookup: folder first, then file with the flag forced on;
/// returns the (folder, file) index pair on success.
pub fn lookup_entry(
    folders: &[FolderEntry],
    dir_hash_word: u32,
    file_hash_word: u32,
    path_present: bool,
) -> Option<(u32, u32)> {
    let mut folder_index = 0u32;
    let mut file_index = 0u32;
    if lookup_folder(folders, dir_hash_word, &mut folder_index, path_present)
        && lookup_file(
            folders,
            folder_index,
            file_hash_word,
            &mut file_index,
            path_present,
            true,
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
                hash_word: 10,
                files: vec![FileEntry { hash_word: 100 }, FileEntry { hash_word: 200 }],
            },
            FolderEntry {
                hash_word: 20,
                files: vec![FileEntry { hash_word: 300 }],
            },
        ]
    }

    #[test]
    fn lookups() {
        let f = folders();
        let mut fi = 0;
        assert!(lookup_folder(&f, 20, &mut fi, true));
        assert_eq!(fi, 1);
        assert!(!lookup_folder(&f, 20, &mut fi, false));
        assert_eq!(lookup_entry(&f, 10, 200, true), Some((0, 1)));
        assert_eq!(lookup_entry(&f, 10, 999, true), None);
        assert_eq!(lookup_entry(&f, 10, 200, false), None);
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
