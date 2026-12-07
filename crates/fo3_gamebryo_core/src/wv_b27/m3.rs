//! Array build, deleting destructors, two more string appends, a
//! state teardown, the emitter sampler, a compare-forward, and the
//! debug arrow build of the 00aa0000 block.

use crate::wv_b27::m2::{string_append, StrArray};

/// 00aa7cb0: builds an int array of `count` slots: slot 0 is the head
/// field, slots 1.. are item values while `i < field24 + 1 && i <
/// count` (the count is re-read at every check). Slots past the loop
/// are uninitialized in the original; they are zero here.
pub fn int_array_build(
    count: usize,
    field24: i32,
    head: i32,
    items: &[i32],
    events: &mut Vec<&'static str>,
) -> Vec<i32> {
    events.push("alloc_array");
    let mut result = vec![0i32; count];
    if count == 0 {
        return result;
    }
    result[0] = head;
    let mut i = 1i32;
    while i < field24 + 1 && (i as usize) < count {
        result[i as usize] = items[(i - 1) as usize];
        i += 1;
    }
    result
}

/// Shared deleting-destructor shape (00aa5790): the destructor runs
/// (freeing the owned buffer through the memory seam), and when flag
/// bit 0 is set the object itself is freed through the same seam.
pub fn deleting_destructor(flags: u32, events: &mut Vec<&'static str>) {
    events.push("free_owned");
    if flags & 1 != 0 {
        events.push("free_self");
    }
}

/// 00aab140: string append with the viewer base seam.
pub fn append_viewer_b(array: &mut StrArray, duplicate: &dyn Fn() -> usize, events: &mut Vec<&'static str>) {
    string_append(array, "base_reset", duplicate, events);
}

/// 00aab300: string append with the viewer base seam (the inserted
/// value is the address of the duplicated string).
pub fn append_viewer_c(array: &mut StrArray, duplicate: &dyn Fn() -> usize, events: &mut Vec<&'static str>) {
    string_append(array, "base_reset", duplicate, events);
}

/// 00aa53c0: state teardown: the table pointer is reset to the class
/// table (event), the memory buffer is freed through the heap seam,
/// and the base teardown runs.
pub fn state_teardown(events: &mut Vec<&'static str>) {
    events.push("reset_table");
    events.push("free_memory");
    events.push("base_teardown");
}

/// 00ab8600: samples an emitter: the geometry comes from the object's
/// sixth vtable slot; a random vertex becomes the position (scaled),
/// and when normals exist the direction is replaced by the rotated
/// normal at the direction's original length. Without geometry the
/// position is the zero point.
#[allow(clippy::too_many_arguments)]
pub fn emitter_sample(
    has_object: bool,
    geometry: &dyn Fn() -> Option<(usize, Vec<[f32; 3]>, Option<Vec<[f32; 3]>>)>,
    scale: f32,
    rotate: &dyn Fn([f32; 3]) -> [f32; 3],
    rand_value: i32,
    divisor: f64,
    position: &mut [f32; 3],
    direction: &mut [f32; 3],
) {
    let geo = if has_object { geometry() } else { None };
    match geo {
        Some((count, vertices, normals)) => {
            let mut index = (count as f64 * ((rand_value as f64 / divisor) as f32) as f64) as usize;
            if index == count {
                index -= 1;
            }
            let v = vertices[index];
            *position = [v[0] * scale, v[1] * scale, v[2] * scale];
            if let Some(normals) = normals {
                let normal = rotate(normals[index]);
                let length = (direction[0] * direction[0]
                    + direction[1] * direction[1]
                    + direction[2] * direction[2])
                    .sqrt();
                *direction = [normal[0] * length, normal[1] * length, normal[2] * length];
            }
        }
        None => {
            *position = [0.0; 3];
        }
    }
}

/// 00aaa230: forwards to the target only when the base compare
/// passes.
pub fn compare_forward(
    base_compare: &dyn Fn() -> bool,
    events: &mut Vec<&'static str>,
) -> bool {
    if !base_compare() {
        return false;
    }
    events.push("target_forward");
    true
}

/// An RGBA colour.
pub type Color = [f32; 4];

/// 00ab3410: builds the debug direction arrow. The direction is
/// raised to length 8 when shorter; five vertices form the shaft and
/// head; six colours are allocated with entries 0..5 written (entry
/// 5 stays uninitialized in the original and is `None` here); six
/// flag bytes are allocated with entries 0..5 written (entry 5
/// likewise uninitialized in the original).
pub fn arrow_build(
    direction: [f32; 3],
    color: Option<Color>,
    default_color: Color,
    perpendicular: &dyn Fn([f32; 3]) -> [f32; 3],
    events: &mut Vec<&'static str>,
) -> ([[f32; 3]; 5], [Option<Color>; 6], [Option<u8>; 6]) {
    let mut n = direction;
    let mut q = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    if q < 8.0 {
        let s = 8.0 / q;
        n = [n[0] * s, n[1] * s, n[2] * s];
        q = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    }
    let scale = q * 0.15000000596046448f32;
    let side_raw = perpendicular(n);
    let side = [side_raw[0] * scale, side_raw[1] * scale, side_raw[2] * scale];
    let mut head = [n[0] * 0.75, n[1] * 0.75, n[2] * 0.75];
    let colors_pt = [head[0] - side[0], head[1] - side[1], head[2] - side[2]];
    head = [head[0] + side[0], head[1] + side[1], head[2] + side[2]];
    let vertices = [[0.0; 3], n, head, n, colors_pt];
    let color = color.unwrap_or(default_color);
    let green: Color = [0.0, 1.0, 0.0, 1.0];
    let colors: [Option<Color>; 6] = [
        Some(color),
        Some(color),
        Some(green),
        Some(green),
        Some(green),
        None,
    ];
    let flags: [Option<u8>; 6] = [Some(1), Some(0), Some(1), Some(1), Some(0), None];
    events.push("construct_arrow");
    events.push("set_name");
    (vertices, colors, flags)
}
