//! Second batch: string helpers, vector combine, polygon area,
//! registry open, and save sequences.

// line441: main name from path: the destination (when present)
// takes "MAIN", or the part of the object's path after its first
// colon when a path and colon exist.
pub fn copy_main_name_from_path(path: Option<&str>, dest: Option<&mut String>) {
    if let Some(dest) = dest {
        let mut name = "MAIN";
        if let Some(path) = path {
            if let Some(colon) = path.find(':') {
                name = &path[colon + 1..];
            }
        }
        dest.clear();
        dest.push_str(name);
    }
}

// line442: copy before colon: the destination (when present) is
// emptied first; the object's string (when present) copies up to
// its first colon or its full length.
pub fn copy_string_before_colon(source: Option<&str>, dest: Option<&mut String>) {
    if let Some(dest) = dest {
        dest.clear();
        if let Some(source) = source {
            let n = source.find(':').unwrap_or(source.len());
            dest.push_str(&source[..n]);
        }
    }
}

// line468: truncate to max length: when the global max-length
// value exceeds 100, the set-max seam runs with 100.
pub fn truncate_string_to_max_length(max_length: u16, set_max: &mut dyn FnMut(u32)) {
    if (max_length as u32) > 100 {
        set_max(100);
    }
}

// line469: global clear test: true exactly when the global word
// is zero.
pub fn global_word_is_clear(global: i32) -> bool {
    global == 0
}

// line471: conditional grow: when the global max-length value is
// below the argument, the set-max seam runs with the argument.
pub fn grow_string_max(max_length: u16, value: u32, set_max: &mut dyn FnMut(u32)) {
    if (max_length as u32) < value {
        set_max(value);
    }
}

// line490: combine vectors into the global: the first argument is
// scaled by the unit constant (double multiply), placed in a
// (0, y, 0) vector; the second argument initialises another vector
// through the seam; the combine seam merges them and the result
// lands in the global.
pub fn combine_into_global(
    a1: f32,
    a2: f32,
    unit: f64,
    global_vec: &mut [f32; 3],
    init: &mut dyn FnMut(f32) -> [f32; 3],
    combine: &mut dyn FnMut([f32; 3], [f32; 3]) -> [f32; 3],
) {
    let a1 = (a1 as f64 * unit) as f32;
    let first = [0.0, a1, 0.0];
    let second = init(a2);
    *global_vec = combine(first, second);
}

// line594: create-and-init: only when the check seam passes for
// (a, 0) — create, set the target, run slot 55 with (a, 1), then
// the init seam.
pub fn create_and_init_object(
    a: i32,
    check: &mut dyn FnMut(i32, i32) -> bool,
    create: &mut dyn FnMut() -> usize,
    set_target: &mut dyn FnMut(i32, usize),
    slot55: &mut dyn FnMut(usize, i32, i32),
    init: &mut dyn FnMut(usize),
) -> Option<usize> {
    let mut result = None;
    if check(a, 0) {
        let object = create();
        result = Some(object);
        set_target(a, object);
        slot55(object, a, 1);
        init(object);
    }
    result
}

// line654: quintic polynomial: x^5 * c1 - x^4 * c2 + x^3 * 10 in
// double arithmetic, returned as float.
pub fn evaluate_quintic(x: f32, c1: f64, c2: f64) -> f32 {
    let x = x as f64;
    (x * x * x * x * x * c1 - x * x * x * x * c2 + x * x * x * 10.0) as f32
}

// 00c43160: is-equal forward, result returned unchanged.
pub fn is_equal_forward(other: &str, callee: &mut dyn FnMut(&str) -> i8) -> i8 {
    callee(other)
}

// 00c467f0: link-object forward (variant).
pub fn link_object_forward_b(stream: usize, callee: &mut dyn FnMut(usize)) {
    callee(stream);
}

// 00c46d60: save: base save seam with the stream, then the stream
// saves the child link id.
pub fn save_child_link(
    stream: usize,
    child: usize,
    base_save: &mut dyn FnMut(usize),
    save_link: &mut dyn FnMut(usize, usize),
) {
    base_save(stream);
    save_link(stream, child);
}

// 00c4aae0: copy-state forward (variant).
pub fn copy_state_to_b(a: i32, b: i32, callee: &mut dyn FnMut(i32, i32)) {
    callee(a, b);
}

// line527: block copy with overlap direction: a zero count returns;
// dst below src copies forward, dst above src copies backward,
// each block 100 bytes through the seam.
pub fn copy_blocks_directional(
    dst: usize,
    src: usize,
    count: u32,
    copy_block: &mut dyn FnMut(usize, usize, u32),
) {
    if count == 0 {
        return;
    }
    if dst < src {
        for i in 0..count {
            copy_block(dst + (i as usize) * 100, src + (i as usize) * 100, 100);
        }
    } else if dst > src {
        let mut i = count as i32 - 1;
        while i >= 0 {
            copy_block(
                dst + (i as usize) * 100,
                src + (i as usize) * 100,
                100,
            );
            i -= 1;
        }
    }
}

// line572: polygon signed area: for each vertex, the next vertex
// wraps; area accumulates x_i * y_next in float and subtracts
// y_i * x_next in double; the result is area * 0.5.
pub fn polygon_area(points: &[(f32, f32)]) -> f32 {
    let count = points.len();
    let mut area = 0.0f32;
    for i in 0..count {
        let j = (i + 1) % count;
        area += points[i].0 * points[j].1;
        area = (area as f64 - points[i].1 as f64 * points[j].0 as f64) as f32;
    }
    (area as f64 * 0.5) as f32
}

// line661: registry open: create mode uses the create seam,
// otherwise the open seam; success is a zero return code, and the
// resulting handle lands in the out slot.
pub fn registry_open(
    create: bool,
    name: &str,
    handle_out: &mut Option<usize>,
    create_key: &mut dyn FnMut(&str) -> (i32, Option<usize>),
    open_key: &mut dyn FnMut(&str) -> (i32, Option<usize>),
) -> bool {
    if create {
        let (code, handle) = create_key(name);
        *handle_out = handle;
        code == 0
    } else {
        let (code, handle) = open_key(name);
        *handle_out = handle;
        code == 0
    }
}

// line508: append entry: when the next index would reach the
// count, the grow seam runs with (count + 0xa, true); the value 4
// is written at base + index * 0xc through the seam; the index
// increments.
pub struct AppendState {
    pub base: usize,
    pub count: i32,
    pub index: i32,
}

pub fn append_entry(
    state: &mut AppendState,
    grow: &mut dyn FnMut(i32, bool),
    write: &mut dyn FnMut(usize, i32),
) {
    let count = state.count;
    if !(state.index + 1 < count) {
        grow(count + 0xa, true);
    }
    write(state.base + (state.index as usize) * 0xc, 4);
    state.index += 1;
}

// line681: save switch node: base save, save the flags short,
// save the child count as uint, then save each child's link id in
// order.
pub fn save_switch_node(
    stream: usize,
    flags: u16,
    children: &[usize],
    base_save: &mut dyn FnMut(usize),
    save_short: &mut dyn FnMut(usize, u16),
    save_uint: &mut dyn FnMut(usize, u32),
    save_link: &mut dyn FnMut(usize, usize),
) {
    base_save(stream);
    save_short(stream, flags);
    save_uint(stream, children.len() as u32);
    for &child in children {
        save_link(stream, child);
    }
}

// line434: object equality: the type-check seam must pass; then
// the key field and the byte at 0xac must both match.
pub fn object_equal(
    param: usize,
    self_key: i32,
    param_key: i32,
    self_byte: u8,
    param_byte: u8,
    type_check: &mut dyn FnMut(usize) -> bool,
) -> i8 {
    let mut result = type_check(param);
    if result {
        result = self_key == param_key && self_byte == param_byte;
    }
    result as i8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn main_name() {
        let mut d = String::new();
        copy_main_name_from_path(Some("C:foo"), Some(&mut d));
        assert_eq!(d, "foo");
        let mut d2 = String::new();
        copy_main_name_from_path(None, Some(&mut d2));
        assert_eq!(d2, "MAIN");
        copy_string_before_colon(Some("ab:cd"), Some(&mut d2));
        assert_eq!(d2, "ab");
    }

    #[test]
    fn quintic_value() {
        // x=1: c1 - c2 + 10
        assert_eq!(evaluate_quintic(1.0, 2.0, 3.0), 9.0);
        assert_eq!(evaluate_quintic(0.0, 2.0, 3.0), 0.0);
    }

    #[test]
    fn area_square() {
        let pts = [(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)];
        assert_eq!(polygon_area(&pts), 4.0);
    }

    #[test]
    fn append_growth() {
        let mut s = AppendState {
            base: 100,
            count: 3,
            index: 2,
        };
        let mut grows = Vec::new();
        let mut writes = Vec::new();
        append_entry(
            &mut s,
            &mut |n, b| grows.push((n, b)),
            &mut |addr, v| writes.push((addr, v)),
        );
        assert_eq!(grows, vec![(13, true)]);
        assert_eq!(writes, vec![(124, 4)]);
        assert_eq!(s.index, 3);
    }
}
