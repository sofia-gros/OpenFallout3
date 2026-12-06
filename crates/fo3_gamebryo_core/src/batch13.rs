//! Thirteenth batch: manager forwards, resource sweeps, prefix
//! stripping, bounds merge, wide-string append, and the item pool.

/// Global forward to the manager's pair call (the manager singleton
/// fetch is part of the seam).
pub fn global_forward_pair(a: i32, b: i32, manager_call: &mut dyn FnMut(i32, i32)) {
    manager_call(a, b);
}

/// Entry size clear: when the lookup seam finds the entry, the item
/// at (slot's items base + found offset) has its size field zeroed
/// and the result is true.
pub struct SizedItem {
    pub size: u32,
    pub owned: bool,
}

pub fn clear_entry_size(
    slot_items_base: &[usize],
    items: &mut [SizedItem],
    slot: i32,
    index: i32,
    lookup: &mut dyn FnMut(i32, i32, i32, i32) -> Option<u32>,
) -> bool {
    match lookup(slot, index, 0, 0) {
        Some(found) => {
            let item = &mut items[slot_items_base[slot as usize] + found as usize];
            item.size = 0;
            true
        }
        None => false,
    }
}

/// Global resource sweep: for each index below the global count
/// (re-read at every check, as in the original), a present resource
/// gets its slot-4 call through the seam.
pub fn sweep_resources(
    resources: &[Option<usize>],
    count: &dyn Fn() -> i32,
    slot_call: &mut dyn FnMut(usize),
) {
    let mut index = 0i32;
    if count() > 0 {
        loop {
            if let Some(resource) = resources[index as usize] {
                slot_call(resource);
            }
            index += 1;
            if index >= count() {
                break;
            }
        }
    }
}

/// Resource release: a present resource is prepared with 0 when not
/// ready, released through the seam, and the slot cleared.
pub fn release_resource(
    resource: &mut Option<usize>,
    ready: &dyn Fn(usize) -> bool,
    prepare: &mut dyn FnMut(usize, i32),
    release: &mut dyn FnMut(usize),
) {
    if let Some(res) = *resource {
        if !ready(res) {
            prepare(res, 0);
        }
        release(res);
        *resource = None;
    }
}

/// Prefix stripping: one leading backslash is skipped; when the
/// first five characters match prefix A the result advances past
/// them; else when they do not match prefix B the string is
/// returned as-is; else it also advances past five.
pub fn strip_archive_prefix<'a>(
    name: &'a str,
    prefix_a: &str,
    prefix_b: &str,
    compare: &mut dyn FnMut(&str, &str, usize) -> i32,
) -> &'a str {
    let mut result = name;
    if result.starts_with('\\') {
        result = &result[1..];
    }
    if compare(result, prefix_a, 5) == 0 {
        result = &result[5.min(result.len())..];
    } else if compare(result, prefix_b, 5) != 0 {
        return result;
    } else {
        result = &result[5.min(result.len())..];
    }
    result
}

/// Registration into one of two global registries (capacity 16):
/// the table slot installs first; the holder value comes from the
/// base seam offset by 8. With a non-zero flag the B registry is
/// used, otherwise A; registration only happens when the holder is
/// zero and the count is below 16.
#[allow(clippy::too_many_arguments)]
pub fn register_object(
    table_slot: &mut usize,
    table_token: usize,
    self_token: usize,
    flag: i32,
    holder_value: i32,
    registry_a: &mut [usize; 16],
    count_a: &mut i32,
    registry_b: &mut [usize; 16],
    count_b: &mut i32,
) -> usize {
    *table_slot = table_token;
    if flag != 0 {
        if holder_value == 0 && *count_b < 0x10 {
            registry_b[*count_b as usize] = self_token;
            *count_b += 1;
        }
        return self_token;
    }
    if holder_value == 0 && *count_a < 0x10 {
        registry_a[*count_a as usize] = self_token;
        *count_a += 1;
    }
    self_token
}

/// Existence probe: a successful find is closed and reports true.
pub fn probe_exists(
    path: &str,
    find_first: &mut dyn FnMut(&str) -> Option<usize>,
    close: &mut dyn FnMut(usize),
) -> bool {
    match find_first(path) {
        Some(handle) => {
            close(handle);
            true
        }
        None => false,
    }
}

/// Bounds merge: the destination starts as a copy of this object's
/// twelve floats; then, in the original's exact order, the minima
/// at 0/1/2 take the other's value when smaller, and the maxima at
/// 6/7/8 when larger (comparisons against this object, not dest).
pub fn merge_bounds(source: &[f32; 12], other: &[f32; 12], dest: &mut [f32; 12]) {
    *dest = *source;
    if other[0] < source[0] {
        dest[0] = other[0];
    }
    if other[6] > source[6] {
        dest[6] = other[6];
    }
    if other[1] < source[1] {
        dest[1] = other[1];
    }
    if other[7] > source[7] {
        dest[7] = other[7];
    }
    if other[2] < source[2] {
        dest[2] = other[2];
    }
    if other[8] > source[8] {
        dest[8] = other[8];
    }
}

/// File presence: mode 0 delegates to the manager's locate (a null
/// manager or a null result is false); other modes construct a
/// stream through the seam and convert it to bool.
pub fn file_present(
    name: &str,
    mode: i32,
    has_manager: bool,
    locate: &mut dyn FnMut(&str, u32, u32, u32) -> bool,
    construct_stream: &mut dyn FnMut(&str, i32, u32) -> bool,
) -> bool {
    if mode == 0 {
        if !has_manager {
            return false;
        }
        return locate(name, 0, 0, 0xffff_ffff);
    }
    construct_stream(name, mode, 0)
}

/// Wide-string state (UTF-16 code units).
pub struct WideString {
    pub text: Option<Vec<u16>>,
    pub len_field: u16,
    pub max_len: u16,
}

/// Wide-string append: with text present and a buffer allocated,
/// the current length is the field (or the measured length when
/// the field is 0xffff); growth goes through the seam when the new
/// length exceeds the max; the text (plus terminator) is appended
/// at the current length, and the field clamps at 0xffff. Without a
/// buffer, the assign seam takes over.
pub fn wide_append(
    state: &mut WideString,
    text: Option<&[u16]>,
    grow: &mut dyn FnMut(&mut WideString, u32),
    assign: &mut dyn FnMut(&mut WideString, &[u16], u32),
) {
    if let Some(text) = text {
        if state.text.is_some() {
            let add_len = text.len() as u32;
            let current = if state.len_field == 0xffff {
                state.text.as_ref().unwrap().len() as u32
            } else {
                state.len_field as u32
            };
            let new_len = current + add_len;
            if new_len > state.max_len as u32 {
                grow(state, new_len);
            }
            let buffer = state.text.as_mut().unwrap();
            buffer.truncate(current as usize);
            buffer.extend_from_slice(text);
            buffer.push(0);
            state.len_field = if new_len <= 0xffff {
                new_len as u16
            } else {
                0xffff
            };
        } else {
            assign(state, text, 0);
        }
    }
}

/// Wind-info state filled by the token parse.
#[derive(Default, PartialEq)]
pub struct WindInfo {
    pub pos: [f32; 3],
    pub rot: [f32; 3],
    pub scale: f32,
}

/// Wind-info parse: tokens until 1012; vector tokens fill locals
/// (only 5002 and 5004 are stored, into rot and pos), 5005 reads
/// the scale float, 5006 discards a bool; anything else is a
/// malformed error.
pub fn parse_wind_info(
    state: &mut WindInfo,
    read_token: &mut dyn FnMut() -> i32,
    read_vec3: &mut dyn FnMut() -> [f32; 3],
    read_float: &mut dyn FnMut() -> f32,
    read_bool: &mut dyn FnMut() -> bool,
) -> Result<(), &'static str> {
    let mut token = read_token();
    loop {
        match token {
            5000 => {
                read_vec3();
            }
            5001 => {
                read_vec3();
            }
            5002 => state.rot = read_vec3(),
            5003 => {
                read_vec3();
            }
            5004 => state.pos = read_vec3(),
            5005 => state.scale = read_float(),
            5006 => {
                read_bool();
            }
            _ => return Err("malformed general wind information"),
        }
        token = read_token();
        if token == 1012 {
            break;
        }
    }
    Ok(())
}

/// Processing invoke: a null object returns 0; the object's proc
/// runs with (arg0, left * right, &one=1, 1); the result is added
/// to the object's accumulator field and returned.
pub struct ProcObject {
    pub accumulator: i32,
    pub flag: u8,
}

pub fn invoke_proc(
    object: Option<usize>,
    state: &mut ProcObject,
    arg0: usize,
    left: i32,
    right: i32,
    proc: &mut dyn FnMut(usize, usize, i32, &i32, i32) -> i32,
) -> i32 {
    let object = match object {
        None => return 0,
        Some(o) => o,
    };
    let _ = state.flag;
    let one: i32 = 1;
    let r = proc(object, arg0, left * right, &one, 1);
    state.accumulator += r;
    r
}

/// Relative path resolution: the path's directory (trailing
/// backslash stripped; an empty directory would read out of bounds
/// in the original and is not reproduced) is the base. For each
/// leading "..\" in rel, the base loses its last component (or
/// empties) and rel advances; the result is base + '\' + rel.
/// Without a leading "..\", the result is rel unchanged.
pub fn resolve_relative_path(
    dir_of: &mut dyn FnMut(&str) -> String,
    path: &str,
    rel: &str,
) -> String {
    let mut dir = dir_of(path);
    if dir.ends_with('\\') {
        dir.pop();
    }
    let mut src: &str = &dir;
    let mut rel = rel;
    if rel.starts_with("..\\") {
        loop {
            let bytes = src.as_bytes();
            let mut cut: Option<usize> = None;
            let mut i = bytes.len() as i32 - 1;
            while i > 0 {
                if bytes[i as usize] == b'\\' {
                    cut = Some(i as usize);
                    break;
                }
                i -= 1;
            }
            match cut {
                Some(idx) => src = &src[..idx],
                None => src = "",
            }
            rel = &rel[3..];
            if !rel.starts_with("..\\") {
                break;
            }
        }
        let mut out = String::from(src);
        out.push('\\');
        out.push_str(rel);
        out
    } else {
        rel.to_string()
    }
}

/// Inflate-file deleting destructor: the inflate state is ended
/// and freed when present, then the buffer freed when present; the
/// wrapper then frees self when flag bit 0 is set and returns self.
pub fn destroy_inflate_file(
    inflate_state: Option<usize>,
    buffer: Option<usize>,
    flags: u32,
    self_token: usize,
    inflate_end: &mut dyn FnMut(usize),
    heap_free: &mut dyn FnMut(usize),
) -> usize {
    if let Some(state) = inflate_state {
        inflate_end(state);
        heap_free(state);
    }
    if let Some(buffer) = buffer {
        heap_free(buffer);
    }
    if (flags & 1) != 0 {
        heap_free(self_token);
    }
    self_token
}

/// Item pool: a pooled item is unlinked from the head (its link
/// cleared, count decremented); with an empty pool and growth
/// enabled, a fresh item is created and the last-used stamp is set
/// from the tick seam.
pub struct ItemPool {
    pub count: u32,
    pub grow: bool,
    pub head: Option<usize>,
    pub last: u32,
}

pub fn pool_take(
    pool: &mut ItemPool,
    next_of: &mut dyn FnMut(usize) -> Option<usize>,
    clear_link: &mut dyn FnMut(usize),
    create: &mut dyn FnMut() -> usize,
    tick: &mut dyn FnMut() -> u32,
) -> Option<usize> {
    let mut result = None;
    if let Some(item) = pool.head {
        pool.head = next_of(item);
        clear_link(item);
        pool.count -= 1;
        result = Some(item);
    } else if pool.grow {
        let created = create();
        clear_link(created);
        pool.last = tick();
        result = Some(created);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefix_stripping() {
        let mut cmp = |s: &str, p: &str, n: usize| -> i32 {
            if s.len() >= n && p.len() >= n && s[..n] == p[..n] {
                0
            } else {
                1
            }
        };
        assert_eq!(strip_archive_prefix("\\DATA\\x", "DATA\\", "OTHER", &mut cmp), "x");
        assert_eq!(strip_archive_prefix("OTHERy", "DATA\\", "OTHER", &mut cmp), "y");
        assert_eq!(strip_archive_prefix("ZZZZZy", "DATA\\", "OTHER", &mut cmp), "ZZZZZy");
    }

    #[test]
    fn bounds_merge_order() {
        let source = [5.0, 5.0, 5.0, 0.0, 0.0, 0.0, 5.0, 5.0, 5.0, 0.0, 0.0, 0.0];
        let other = [1.0, 9.0, 2.0, 0.0, 0.0, 0.0, 3.0, 8.0, 4.0, 0.0, 0.0, 0.0];
        let mut dest = [0.0; 12];
        merge_bounds(&source, &other, &mut dest);
        assert_eq!(dest[0], 1.0);
        assert_eq!(dest[1], 5.0);
        assert_eq!(dest[2], 2.0);
        assert_eq!(dest[6], 5.0);
        assert_eq!(dest[7], 8.0);
        assert_eq!(dest[8], 5.0);
    }

    #[test]
    fn relative_resolution() {
        let mut dir = |_: &str| "a\\b\\c".to_string();
        assert_eq!(
            resolve_relative_path(&mut dir, "x", "..\\..\\f.txt"),
            "a\\f.txt"
        );
        let mut dir2 = |_: &str| "a\\b\\".to_string();
        assert_eq!(resolve_relative_path(&mut dir2, "x", "plain.txt"), "plain.txt");
    }

    #[test]
    fn pool_behaviour() {
        let mut pool = ItemPool {
            count: 1,
            grow: true,
            head: Some(10),
            last: 0,
        };
        let taken = pool_take(
            &mut pool,
            &mut |_| None,
            &mut |_| {},
            &mut || 20,
            &mut || 777,
        );
        assert_eq!(taken, Some(10));
        assert_eq!(pool.count, 0);
        let created = pool_take(
            &mut pool,
            &mut |_| None,
            &mut |_| {},
            &mut || 20,
            &mut || 777,
        );
        assert_eq!(created, Some(20));
        assert_eq!(pool.last, 777);
    }

    #[test]
    fn wind_parse() {
        let tokens = [5002, 5005, 1012];
        let mut ti = 0;
        let mut state = WindInfo::default();
        parse_wind_info(
            &mut state,
            &mut || {
                let t = tokens[ti];
                ti += 1;
                t
            },
            &mut || [1.0, 2.0, 3.0],
            &mut || 4.5,
            &mut || true,
        )
        .unwrap();
        assert_eq!(state.rot, [1.0, 2.0, 3.0]);
        assert_eq!(state.scale, 4.5);
    }
}
