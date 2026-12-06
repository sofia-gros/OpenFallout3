//! Twenty-first group of the 005e0000 block: the typed entry add,
//! the curved swept offset, the curve tangent pass, and the
//! element array load.

/// One typed list entry.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct TypedEntry {
    pub key: i32,
    pub flags: i32,
    pub target: Option<u64>,
}

/// 0x005ea490: adds a typed entry under the type rules: for types
/// 0x20/0x21 every same-key entry with flag class 0x10 is removed
/// through the remove seam (index rewound), while any other
/// same-key entry fails the add; types 0x10/0x11 fail on a same-key
/// class-0x10 entry; type 0x30 fails on a same-key entry with
/// flags exactly 0x30; type 0x40 likewise for 0x40; other types
/// fail outright. The mesh seam must then produce a target for the
/// entry (key, type, target) to be appended (event).
pub fn add_typed_entry(
    entries: &mut Vec<TypedEntry>,
    key: i32,
    kind: i32,
    navmesh: &dyn Fn() -> Option<u64>,
    events: &mut Vec<(&'static str, i32)>,
) -> bool {
    match kind {
        0x20 | 0x21 => {
            let mut ok = true;
            let mut i = 0usize;
            while i < entries.len() {
                if entries[i].key == key {
                    if entries[i].flags & 0x30 == 0x10 {
                        entries.remove(i);
                        events.push(("remove_entry", key));
                        continue;
                    }
                    ok = false;
                }
                i += 1;
            }
            if !ok {
                return false;
            }
        }
        0x10 | 0x11 => {
            for e in entries.iter() {
                if e.key == key && e.flags & 0x30 == 0x10 {
                    return false;
                }
            }
        }
        0x30 => {
            for e in entries.iter() {
                if e.key == key && e.flags == 0x30 {
                    return false;
                }
            }
        }
        0x40 => {
            for e in entries.iter() {
                if e.key == key && e.flags == 0x40 {
                    return false;
                }
            }
        }
        _ => return false,
    }
    match navmesh() {
        Some(target) => {
            entries.push(TypedEntry { key, flags: kind, target: Some(target) });
            events.push(("add_entry", key));
            true
        }
        None => false,
    }
}

/// Constants for the curved swept offset (extern values in canon).
pub struct SweepConstants {
    pub base_forward: [f32; 3],
    pub up: [f32; 3],
    pub scale: f32,
    pub retreat_scale: f32,
    pub dot_threshold: f32,
}

/// 0x005f27d0: the curved swept offset, returning a displacement
/// or the shared zero vector: the forward is the angle-rotated
/// base forward; the destination starts at origin + forward *
/// scale; a failed first trace replaces it with the hit. The side
/// offset is the cross of the delta with the up constant, scaled
/// by the radius; failed minus/plus attempts with a closer hit
/// move the destination. The destination then retreats along the
/// forward by radius * retreat scale. The end point's trace and
/// both side attempts must all succeed — any failure returns
/// zero — and then the direction from the origin to the end must
/// have a dot with the forward at least the threshold constant,
/// and not be negative with length under 64; the result is
/// destination - origin.
#[allow(clippy::too_many_arguments)]
pub fn curved_swept_offset(
    angle: f32,
    first: [f32; 3],
    second: [f32; 3],
    radius: f32,
    constants: &SweepConstants,
    sincos: &dyn Fn(f32) -> (f32, f32),
    trace: &dyn Fn([f32; 3], [f32; 3]) -> (bool, [f32; 3]),
    attempt: &dyn Fn([f32; 3], [f32; 3]) -> (bool, [f32; 3]),
) -> [f32; 3] {
    let (sin, cos) = sincos(angle);
    let b = constants.base_forward;
    let forward = [
        cos * b[0] + sin * b[1],
        -sin * b[0] + cos * b[1],
        b[2],
    ];
    let origin = first;
    let mut destination = [
        origin[0] + forward[0] * constants.scale,
        origin[1] + forward[1] * constants.scale,
        origin[2] + forward[2] * constants.scale,
    ];
    let (ok, hit) = trace(origin, destination);
    if !ok {
        destination = hit;
    }
    let delta = [
        destination[0] - origin[0],
        destination[1] - origin[1],
        destination[2] - origin[2],
    ];
    let cross = [
        delta[1] * constants.up[2] - delta[2] * constants.up[1],
        delta[2] * constants.up[0] - delta[0] * constants.up[2],
        delta[0] * constants.up[1] - delta[1] * constants.up[0],
    ];
    let side = [cross[0] * radius, cross[1] * radius, cross[2] * radius];
    let delta_len2 = delta[0] * delta[0] + delta[1] * delta[1] + delta[2] * delta[2];
    let minus_start = [
        origin[0] - side[0],
        origin[1] - side[1],
        origin[2] - side[2],
    ];
    let minus_end = [
        destination[0] - side[0],
        destination[1] - side[1],
        destination[2] - side[2],
    ];
    let (ok, hit) = attempt(minus_start, minus_end);
    if !ok {
        let d = [
            hit[0] - minus_start[0],
            hit[1] - minus_start[1],
            hit[2] - minus_start[2],
        ];
        if d[0] * d[0] + d[1] * d[1] + d[2] * d[2] < delta_len2 {
            destination = hit;
        }
    }
    let plus_start = [
        origin[0] + side[0],
        origin[1] + side[1],
        origin[2] + side[2],
    ];
    let plus_end = [
        destination[0] + side[0],
        destination[1] + side[1],
        destination[2] + side[2],
    ];
    let (ok, hit) = attempt(plus_start, plus_end);
    if !ok {
        let d = [
            hit[0] - plus_start[0],
            hit[1] - plus_start[1],
            hit[2] - plus_start[2],
        ];
        if d[0] * d[0] + d[1] * d[1] + d[2] * d[2] < delta_len2 {
            destination = hit;
        }
    }
    let retreat = [
        forward[0] * radius * constants.retreat_scale,
        forward[1] * radius * constants.retreat_scale,
        forward[2] * radius * constants.retreat_scale,
    ];
    destination = [
        destination[0] - retreat[0],
        destination[1] - retreat[1],
        destination[2] - retreat[2],
    ];
    let end_position = second;
    let (ok, _) = trace(end_position, destination);
    if !ok {
        return [0.0; 3];
    }
    let end_minus_start = [
        end_position[0] - side[0],
        end_position[1] - side[1],
        end_position[2] - side[2],
    ];
    let end_minus_end = [
        destination[0] - side[0],
        destination[1] - side[1],
        destination[2] - side[2],
    ];
    let (ok, _) = attempt(end_minus_start, end_minus_end);
    if !ok {
        return [0.0; 3];
    }
    let end_plus_start = [
        end_position[0] + side[0],
        end_position[1] + side[1],
        end_position[2] + side[2],
    ];
    let end_plus_end = [
        destination[0] + side[0],
        destination[1] + side[1],
        destination[2] + side[2],
    ];
    let (ok, _) = attempt(end_plus_start, end_plus_end);
    if !ok {
        return [0.0; 3];
    }
    let direction = [
        end_position[0] - origin[0],
        end_position[1] - origin[1],
        end_position[2] - origin[2],
    ];
    let length = (direction[0] * direction[0]
        + direction[1] * direction[1]
        + direction[2] * direction[2])
        .sqrt();
    let dot = direction[0] * forward[0] + direction[1] * forward[1] + direction[2] * forward[2];
    if constants.dot_threshold > dot {
        return [0.0; 3];
    }
    if dot < 0.0 && length < 64.0 {
        return [0.0; 3];
    }
    [
        destination[0] - origin[0],
        destination[1] - origin[1],
        destination[2] - origin[2],
    ]
}

/// Settings and data views for the curve tangent pass.
pub struct CurveSettings {
    pub start_curve: bool,
    pub end_curve: bool,
    pub start_angle: f32,
    pub end_angle: f32,
    pub scale: f32,
}

pub struct CurveData {
    pub first: i32,
    pub last: i32,
    pub total: i32,
    pub samples: Vec<[f32; 3]>,
}

/// 0x005f0af0: the curve tangent pass: the data resets (event);
/// the range seam supplies first/last (absent returns true); the
/// process seam (0x005f09e0) gives validity — invalid with an
/// empty path returns false at once. The start curve applies when
/// its setting is on, the range starts at 0, and at least two
/// nodes exist: when the first gap's length exceeds 4096 the
/// curved-offset seam (0x005f27d0) supplies node 0's tangent
/// (event). The end curve applies when valid, its setting is on,
/// and the range ends at the last total index: when the final
/// gap's length exceeds 4096 the swept seam (0x005f30c0) supplies
/// the last node's tangent (event). Returns validity.
pub fn curve_tangent_pass(
    settings: &CurveSettings,
    data: &mut CurveData,
    range: &dyn Fn() -> Option<(i32, i32)>,
    process: &dyn Fn() -> bool,
    length: &dyn Fn([f32; 3], [f32; 3]) -> f32,
    curved: &dyn Fn(f32, [f32; 3], [f32; 3], f32) -> [f32; 3],
    swept: &dyn Fn(f32, [f32; 3], f32) -> [f32; 3],
    events: &mut Vec<(&'static str, usize)>,
) -> bool {
    events.push(("reset_data", 0));
    let (first, last) = match range() {
        Some(r) => r,
        None => return true,
    };
    data.first = first;
    data.last = last;
    let valid = process();
    if !valid && data.samples.is_empty() {
        return valid;
    }
    if settings.start_curve && data.first == 0 && data.samples.len() >= 2 {
        let a = data.samples[0];
        let b = data.samples[1];
        if length(a, b) > 4096.0 {
            let _tangent = curved(settings.start_angle, a, b, settings.scale);
            events.push(("set_start_tangent", 0));
        }
    }
    if valid && settings.end_curve && data.last == data.total - 1 && data.samples.len() >= 2 {
        let count = data.samples.len();
        let a = data.samples[count - 1];
        let b = data.samples[count - 2];
        if length(b, a) > 4096.0 {
            let _tangent = swept(settings.end_angle, a, settings.scale);
            events.push(("set_end_tangent", count - 1));
        }
    }
    valid
}

/// 0x005feea0: loads the element array: the form id is read from
/// the stream (seam) and resolved through the form lookup seam;
/// the element count follows; the array is sized (event); each
/// element is allocated (event), loaded through the element load
/// seam (the 0x005fece0 body), and assigned the resolved form.
pub fn load_element_array(
    read_form_id: &dyn Fn() -> u32,
    lookup_form: &dyn Fn(u32) -> Option<u64>,
    read_count: &dyn Fn() -> usize,
    events: &mut Vec<(&'static str, u64)>,
) -> Vec<Option<u64>> {
    let form_id = read_form_id();
    let form = lookup_form(form_id);
    let count = read_count();
    events.push(("set_size", count as u64));
    let mut elements = Vec::with_capacity(count);
    for _ in 0..count {
        events.push(("alloc_element", 0));
        events.push(("load_element", form.unwrap_or(0)));
        elements.push(form);
    }
    elements
}
