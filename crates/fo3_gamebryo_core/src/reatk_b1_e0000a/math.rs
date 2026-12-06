// Math / matrix drafts. Canon addresses in comments are evidence only.

// 0x004e5d70: zero all entries in canon order, then set diagonal [0][0],[1][1],[2][2] to 1; row 3 stays zero.
pub fn set_identity(m: &mut [[f32; 4]; 4]) {
    m[0][1] = 0.0; m[0][2] = 0.0; m[0][3] = 0.0;
    m[1][0] = 0.0; m[1][1] = 0.0; m[1][2] = 0.0; m[1][3] = 0.0;
    m[2][0] = 0.0; m[2][1] = 0.0; m[2][2] = 0.0; m[2][3] = 0.0;
    m[0][0] = 1.0; m[1][1] = 1.0; m[2][2] = 1.0;
    m[3][0] = 0.0; m[3][1] = 0.0; m[3][2] = 0.0; m[3][3] = 0.0;
}

// 0x004e5db0: build 3 rows; row i takes column i top-to-bottom; row w is never written by the row setter.
pub fn matrix_rows_transposed(m: &[[f32; 3]; 3]) -> [[f32; 4]; 3] {
    let mut out = [[0.0f32; 4]; 3];
    for i in 0..3 {
        out[i][0] = m[0][i];
        out[i][1] = m[1][i];
        out[i][2] = m[2][i];
    }
    out
}

// 0x004e5e40: first the transpose-fill runs (seam: fill), then xyz scaled by the global double constant.
// Canon copies converted.w from an uninitialised local: undefined behaviour, out of scope; model writes 0.0.
pub fn convert_scaled(xyz: [f32; 3], scale_bits: u32, fill: impl Fn()) -> [f32; 4] {
    let _ = fill;
    fill();
    let s = scale_bits as f64;
    [
        (xyz[0] as f64 * s) as f32,
        (xyz[1] as f64 * s) as f32,
        (xyz[2] as f64 * s) as f32,
        0.0,
    ]
}

// 0x004e60f0: build vector (x,y,z,w reordered from input w-first), normalise it (seam callee), then apply.
pub fn normalize_then_apply(input: [f32; 4], mut normalize: impl FnMut(&mut [f32; 4]), mut apply: impl FnMut([f32; 4])) {
    let mut v = [input[1], input[2], input[3], input[0]];
    normalize(&mut v);
    apply(v);
}

// 0x004e7c10: if predicate true build rotation from (0,0,m28) else (m20,m24,m28); returns out.
pub fn build_rotation(pred: bool, m20: f32, m24: f32, m28: f32, mut build: impl FnMut(f32, f32, f32)) -> () {
    if pred {
        build(0.0, 0.0, m28);
    } else {
        build(m20, m24, m28);
    }
}

// 0x004e7e00: Euclidean length of (point - pos).
pub fn distance(pos: [f32; 3], point: [f32; 3]) -> f32 {
    let dx = point[0] - pos[0];
    let dy = point[1] - pos[1];
    let dz = point[2] - pos[2];
    (dx * dx + dy * dy + dz * dz).sqrt()
}

// 0x004e9370: copy point from (base+0x1b0) when base present, else the global default point.
pub fn copy_point(base_point: Option<[f32; 3]>, default_point: [f32; 3]) -> [f32; 3] {
    base_point.unwrap_or(default_point)
}

// 0x004e9490: convert input into local matrix (seam convert), then if self/target: guard, apply, guard.
pub fn convert_and_apply(
    target_present: bool,
    convert: impl Fn() -> u32,
    mut guard: impl FnMut(),
    mut apply: impl FnMut(u32),
) {
    let result = convert();
    if target_present {
        guard();
        apply(result);
        guard();
    }
}

// 0x004ea010: size = 2; if manager active, per sequence with state: +1 +strlen(name) +extra.
pub fn sequence_total_size(manager: Option<(bool, &[(bool, usize, u16)])>) -> u16 {
    let mut size: u16 = 0;
    size += 2;
    if let Some((active, seqs)) = manager {
        if active {
            for &(has_state, name_len, extra) in seqs {
                if has_state {
                    size += 1;
                    size += name_len as u16;
                    size += extra;
                }
            }
        }
    }
    size
}

// 0x004ec070: pick value: no object or object==global -> manager call; else field if nonzero else callee.
// Truncate to u16; if advance: counter+=1, wrap to -other when > limit, add counter; clamp result >= 1.
pub fn advance_counter(
    object_state: u8, // 0 none-or-global, 1 has field, 2 field zero
    field: u16,
    advance: bool,
    mut counter: i32,
    limit: i32,
    other: i32,
    manager_value: impl Fn() -> u32,
    field_callee: impl Fn() -> u32,
) -> (u32, i32) {
    let mut result: u32 = match object_state {
        0 => manager_value(),
        1 => field as u32,
        _ => field_callee(),
    };
    result = (result as u16) as u32;
    if advance {
        counter += 1;
        if counter > limit {
            counter = -other;
        }
        result = result.wrapping_add(counter as u32);
    }
    if (result as i32) < 1 {
        result = 1;
    }
    (result, counter)
}
