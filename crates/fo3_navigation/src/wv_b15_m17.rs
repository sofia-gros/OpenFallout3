//! Seventeenth group of the 005e0000 block: the path check, the
//! table load, and the swept offset.

/// 0x005ec510: the path check: the filter is built from the actor
/// radius (small when the radius exceeds the threshold input); the
/// attempt seam (the 0x005f25b0 body) must pass. Each endpoint's
/// ground height (height seam) plus 25 above its z sinks the first
/// node (the sink receives the first node in both blocks, as in the
/// original) and returns true. Otherwise the offset is the unit
/// cross (seam) of the span with the z axis, scaled by the radius;
/// both offset probe pairs must pass the attempt seam; the sink
/// runs and the result is true.
pub fn path_check(
    radius: f32,
    threshold: f32,
    pos_a: [f32; 3],
    pos_b: [f32; 3],
    attempt: &dyn Fn(bool) -> u8,
    height: &dyn Fn([f32; 3], u8) -> f32,
    unit_cross: &dyn Fn([f32; 3], [f32; 3]) -> [f32; 3],
    probe_attempt: &dyn Fn([f32; 3], [f32; 3]) -> u8,
    events: &mut Vec<&'static str>,
) -> bool {
    let _small = radius > threshold;
    if attempt(true) == 0 {
        return false;
    }
    if height(pos_a, 0) + 25.0 > pos_a[2] {
        events.push("sink_first");
        return true;
    }
    if height(pos_b, 1) + 25.0 > pos_b[2] {
        events.push("sink_first");
        return true;
    }
    let span = [pos_b[0] - pos_a[0], pos_b[1] - pos_a[1], pos_b[2] - pos_a[2]];
    let cross = unit_cross(span, [0.0, 0.0, 1.0]);
    let off = [cross[0] * radius, cross[1] * radius, cross[2] * radius];
    let o1 = [pos_a[0] - off[0], pos_a[1] - off[1], pos_a[2] - off[2]];
    let o2 = [pos_b[0] - off[0], pos_b[1] - off[1], pos_b[2] - off[2]];
    if probe_attempt(o1, o2) == 0 {
        return false;
    }
    let o3 = [pos_a[0] + off[0], pos_a[1] + off[1], pos_a[2] + off[2]];
    let o4 = [pos_b[0] + off[0], pos_b[1] + off[1], pos_b[2] + off[2]];
    if probe_attempt(o3, o4) == 0 {
        return false;
    }
    events.push("sink_first");
    true
}

/// 0x005fe990: loads the value table: the lookup seam resolves the
/// source's key to a table (missing table returns false); the
/// resource loads (busy bit or null resolution returns false); its
/// index list must exist. The array resets and resizes to the index
/// count (the 0x005fe850 body); the valid flag sets; each slot
/// takes the table byte at the index, and a non-positive or 0x7f
/// byte clears the flag. A valid result clears the array (free
/// seam). The resource is released on scope exit (event) whenever
/// it loaded. Returns true.
pub fn load_value_table(
    table: Option<&[i8]>,
    load: &dyn Fn() -> Option<u64>,
    indices_of: &dyn Fn(u64) -> Option<Vec<u16>>,
    events: &mut Vec<&'static str>,
) -> (bool, Vec<i8>, u8) {
    let table = match table {
        Some(t) => t,
        None => return (false, vec![], 0),
    };
    let resource = match load() {
        Some(r) => r,
        None => return (false, vec![], 0),
    };
    let indices = match indices_of(resource) {
        Some(i) => i,
        None => {
            events.push("release_resource");
            return (false, vec![], 0);
        }
    };
    events.push("reset_array");
    events.push("resize_array");
    let mut valid = 1u8;
    let mut data = vec![0i8; indices.len()];
    for (i, index) in indices.iter().enumerate() {
        let c = table[*index as usize];
        data[i] = c;
        if c <= 0 || c == 0x7f {
            valid = 0;
        }
    }
    if valid != 0 {
        events.push("clear_array");
        data = vec![];
    }
    events.push("release_resource");
    (true, data, valid)
}

fn squared_length(v: [f32; 3]) -> f32 {
    v[0] * v[0] + v[1] * v[1] + v[2] * v[2]
}

fn sub3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn add3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

/// 0x005f30c0: computes the swept offset: the direction is the
/// first axis seam rotated by the Z rotation of the angle (sincos
/// seam), scaled by the global double constant (an input here),
/// and subtracted from the base position to form the endpoint. The
/// trace seam may replace the endpoint with its result position.
/// The offset is the cross seam of the displacement with the
/// second axis, scaled by the radius. Each offset side is traced
/// through the attempt seam (the 0x005f25b0 body): on failure, a
/// result hit closer than the displacement replaces the endpoint.
/// Returns origin minus the final endpoint.
pub fn swept_offset(
    angle: f32,
    axis_a: [f32; 3],
    axis_b: [f32; 3],
    base_position: [f32; 3],
    scale: f64,
    radius: f32,
    sincos: &dyn Fn(f32) -> (f32, f32),
    trace: &dyn Fn([f32; 3], [f32; 3]) -> (bool, [f32; 3]),
    cross: &dyn Fn([f32; 3], [f32; 3]) -> [f32; 3],
    attempt: &dyn Fn([f32; 3], [f32; 3]) -> (u8, [f32; 3]),
    events: &mut Vec<&'static str>,
) -> [f32; 3] {
    let (sn, cs) = sincos(angle);
    let direction = [
        cs * axis_a[0] + sn * axis_a[1],
        -sn * axis_a[0] + cs * axis_a[1],
        axis_a[2],
    ];
    let origin = base_position;
    let scaled = [
        (direction[0] as f64 * scale) as f32,
        (direction[1] as f64 * scale) as f32,
        (direction[2] as f64 * scale) as f32,
    ];
    let mut endpoint = sub3(base_position, scaled);
    events.push("construct_result");
    let (ok, result_pos) = trace(base_position, endpoint);
    if !ok {
        endpoint = result_pos;
    }
    let displacement = sub3(endpoint, origin);
    let cross_v = cross(displacement, axis_b);
    let offset = [cross_v[0] * radius, cross_v[1] * radius, cross_v[2] * radius];

    let minus_start = sub3(origin, offset);
    let minus_end = sub3(endpoint, offset);
    events.push("construct_pair");
    let (ok, result_pos) = attempt(minus_start, minus_end);
    if ok == 0 {
        let hit = sub3(result_pos, minus_start);
        if squared_length(hit) < squared_length(displacement) {
            endpoint = result_pos;
        }
    }
    let plus_start = add3(origin, offset);
    let plus_end = add3(endpoint, offset);
    events.push("construct_pair");
    let (ok, result_pos) = attempt(plus_start, plus_end);
    if ok == 0 {
        let hit = sub3(result_pos, plus_start);
        if squared_length(hit) < squared_length(displacement) {
            endpoint = result_pos;
        }
    }
    sub3(origin, endpoint)
}
