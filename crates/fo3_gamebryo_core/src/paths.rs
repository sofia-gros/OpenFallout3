//! Path-prefix handling: drive/root stripping, known-folder prefix
//! tests (case-insensitive), and destination rewriting. The literal
//! prefix strings live in read-only data, so they arrive as parameters.

fn byte_at(bytes: &[u8], i: usize) -> u8 {
    *bytes.get(i).unwrap_or(&0)
}

fn starts_with_case_insensitive(bytes: &[u8], offset: usize, prefix: &[u8]) -> bool {
    if bytes.len() < offset + prefix.len() {
        // The original compares through the string terminator; a shorter
        // remainder can never match a non-empty prefix.
        if prefix.iter().any(|&c| c != 0) {
            return false;
        }
    }
    prefix.iter().enumerate().all(|(i, &p)| {
        byte_at(bytes, offset + i).eq_ignore_ascii_case(&p)
    })
}

/// Returns the byte offset of the path after stripping a drive prefix
/// ("X:" plus one more char), one leading backslash, the five-char data
/// prefix, and — when `skip_meshes` — the nine-char meshes prefix.
pub fn stripped_path_offset(
    path: &str,
    skip_meshes: bool,
    data_prefix: &str,
    meshes_prefix: &str,
) -> usize {
    let bytes = path.as_bytes();
    let mut p = 0usize;
    if byte_at(bytes, 1) == b':' {
        p = 3;
    }
    if byte_at(bytes, p) == b'\\' {
        p += 1;
    }
    if starts_with_case_insensitive(bytes, p, data_prefix.as_bytes()) {
        p += 5;
    }
    if skip_meshes && starts_with_case_insensitive(bytes, p, meshes_prefix.as_bytes()) {
        p += 9;
    }
    p
}

/// Normalised copy: clears the destination, applies the same stripping
/// (without the meshes step), appends the remainder and lower-cases it.
/// Always returns true.
pub fn normalised_path_copy(path: &str, data_prefix: &str, out: &mut String) -> bool {
    out.clear();
    let offset = stripped_path_offset(path, false, data_prefix, "");
    out.push_str(&path[offset..]);
    out.make_ascii_lowercase();
    true
}

/// Destination rewrite by extension/prefix:
/// - source longer than 3 chars ending with the extension token:
///   destination = folder token + source;
/// - else when the source lacks the seven-char prefix token:
///   destination = prefix token + source;
/// - else destination = source.
pub fn rewrite_prefixed_path(
    source: &str,
    extension_token: &str,
    prefix_token: &str,
    folder_token: &str,
    dest: &mut String,
) {
    let len = source.len();
    if len > 3
        && source[len - 3..].eq_ignore_ascii_case(extension_token)
    {
        dest.clear();
        dest.push_str(folder_token);
        dest.push_str(source);
    } else if !starts_with_case_insensitive(source.as_bytes(), 0, prefix_token.as_bytes()) {
        dest.clear();
        dest.push_str(prefix_token);
        dest.push_str(source);
    } else {
        dest.clear();
        dest.push_str(source);
    }
}

/// Registry clear: every registered pointer is deleted through the seam
/// (and its slot zeroed) in map order, then the registry is cleared.
pub fn clear_registry(
    registry: &mut std::collections::BTreeMap<String, usize>,
    delete: &mut dyn FnMut(usize),
) {
    for (_, pointer) in registry.iter_mut() {
        delete(*pointer);
        *pointer = 0;
    }
    registry.clear();
}

/// Stationary-source pair copy: `count` times, the first two words of
/// the source are written to the destination pair — the source does not
/// advance in the original — while the destination advances by one pair
/// per step and is only written when present.
pub fn copy_pairs_from_stationary_source(
    source: &[u32; 2],
    dest: Option<&mut [u32]>,
    count: u32,
) {
    let mut dest = dest;
    let mut offset = 0usize;
    let mut remaining = count;
    if remaining > 0 {
        while remaining > 0 {
            if let Some(buffer) = dest.as_deref_mut() {
                buffer[offset] = source[0];
                buffer[offset + 1] = source[1];
            }
            remaining -= 1;
            offset += 2;
        }
    }
}

/// Finder initialisation: a null path yields 2; otherwise the pattern
/// is path + suffix token, handle and found are zeroed, result 0.
pub struct FinderState {
    pub pattern: String,
    pub handle: i32,
    pub found: i32,
}

pub fn initialise_finder(state: &mut FinderState, path: Option<&str>, suffix_token: &str) -> i32 {
    match path {
        None => 2,
        Some(path) => {
            state.pattern.clear();
            state.pattern.push_str(path);
            state.pattern.push_str(suffix_token);
            state.handle = 0;
            state.found = 0;
            0
        }
    }
}

/// Global name registration: the shared flag is set, and when a name is
/// given a fresh buffer of len+1 is allocated through the seam and the
/// name stored into the shared slot.
pub struct GlobalName {
    pub flag: bool,
    pub name: Option<String>,
}

pub fn register_global_name(
    state: &mut GlobalName,
    flag: bool,
    name: Option<&str>,
    allocate: &mut dyn FnMut(u32) -> String,
) {
    state.flag = flag;
    if let Some(name) = name {
        let len = name.len() as u32 + 1;
        let mut buffer = allocate(len);
        buffer.clear();
        buffer.push_str(name);
        state.name = Some(buffer);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strip_offsets() {
        assert_eq!(stripped_path_offset("C:\\data\\foo", false, "data\\", "meshes\\"), 8);
        assert_eq!(stripped_path_offset("data\\foo", false, "data\\", ""), 5);
        assert_eq!(stripped_path_offset("foo", false, "data\\", ""), 0);
        assert_eq!(
            stripped_path_offset("data\\meshes\\abx", true, "data\\", "meshes\\ab"),
            14
        );
        assert_eq!(
            stripped_path_offset("data\\meshes\\abx", false, "data\\", "meshes\\ab"),
            5
        );
    }

    #[test]
    fn normalised_copy_lowercases() {
        let mut out = String::from("junk");
        assert!(normalised_path_copy("C:\\DATA\\Foo.NIF", "data\\", &mut out));
        assert_eq!(out, "foo.nif");
    }

    #[test]
    fn rewrite_branches() {
        let mut dest = String::new();
        rewrite_prefixed_path("a\\b.kf", ".kf", "data\\kf\\", "data\\", &mut dest);
        assert_eq!(dest, "data\\a\\b.kf");
        rewrite_prefixed_path("a\\b.txt", ".kf", "prefix\\", "data\\", &mut dest);
        assert_eq!(dest, "prefix\\a\\b.txt");
        rewrite_prefixed_path("prefix\\a.txt", ".kf", "prefix\\", "data\\", &mut dest);
        assert_eq!(dest, "prefix\\a.txt");
    }

    #[test]
    fn stationary_copy_repeats_source() {
        let mut dest = [0u32; 6];
        copy_pairs_from_stationary_source(&[7, 8], Some(&mut dest), 3);
        assert_eq!(dest, [7, 8, 7, 8, 7, 8]);
        copy_pairs_from_stationary_source(&[7, 8], None, 2);
    }

    #[test]
    fn finder_and_registry() {
        let mut f = FinderState {
            pattern: String::new(),
            handle: 9,
            found: 9,
        };
        assert_eq!(initialise_finder(&mut f, None, "\\*"), 2);
        assert_eq!(initialise_finder(&mut f, Some("a\\b"), "\\*"), 0);
        assert_eq!(f.pattern, "a\\b\\*");
        assert_eq!((f.handle, f.found), (0, 0));

        let mut reg = std::collections::BTreeMap::new();
        reg.insert("a".to_string(), 11usize);
        reg.insert("b".to_string(), 22usize);
        let mut deleted = Vec::new();
        clear_registry(&mut reg, &mut |p| deleted.push(p));
        assert_eq!(deleted, vec![11, 22]);
        assert!(reg.is_empty());
    }
}
