//! Self-contained computations drafted from the 0x00de0000 canon
//! block (ledger G351): bit scans, matrix and vector math.

/// Original address 0x0096c3c0: scan the 12 floats in order; the
/// first value whose exponent bits are all set writes 0 into the
/// result byte and stops the scan. When no value matches, write 1.
pub fn has_no_nan_or_inf(values: &[f32; 12], result: &mut u8) {
    for f in values.iter() {
        let bits = f.to_bits();
        if bits & 0x7f80_0000 == 0x7f80_0000 {
            *result = 0;
            return;
        }
    }
    *result = 1;
}

/// One Jacobian block: 6 rows of (x, y, z).
pub type JacBlock = [[f32; 3]; 6];

fn zero_x(block: &mut JacBlock) {
    for row in block.iter_mut() {
        row[0] = 0.0;
    }
}

fn zero_y(block: &mut JacBlock) {
    for row in block.iter_mut() {
        row[1] = 0.0;
    }
}

fn zero_z(block: &mut JacBlock) {
    for row in block.iter_mut() {
        row[2] = 0.0;
    }
}

/// Original addresses 0x00a79690 and 0x00df06a0 (same trace at both):
/// only when the flag byte is nonzero: for the x group (flags & 3),
/// zero every x of block A, set row 3 x to 1.0, and when `both`,
/// zero every x of block B; the y group (flags & 0xc) does the same
/// on y with row 4 set to 1.0; the z group (flags & 0x30) does the
/// same on z with row 5 set to 1.0.
pub fn reset_jacobian_rows(flags: u8, both: bool, jac_a: &mut JacBlock, jac_b: &mut JacBlock) {
    if flags != 0 {
        if flags & 3 != 0 {
            zero_x(jac_a);
            jac_a[3][0] = 1.0;
            if both {
                zero_x(jac_b);
            }
        }
        if flags & 0xc != 0 {
            zero_y(jac_a);
            jac_a[4][1] = 1.0;
            if both {
                zero_y(jac_b);
            }
        }
        if flags & 0x30 != 0 {
            zero_z(jac_a);
            jac_a[5][2] = 1.0;
            if both {
                zero_z(jac_b);
            }
        }
    }
}

/// Original address 0x00df06a0: identical trace to 0x00a79690.
pub fn reset_jacobian_rows_twin(flags: u8, both: bool, jac_a: &mut JacBlock, jac_b: &mut JacBlock) {
    reset_jacobian_rows(flags, both, jac_a, jac_b);
}

/// Original address 0x00de8830: copy the 4x4 matrix into this object
/// transposed, in the trace's assignment order: the diagonal first
/// (0, 5, 10, 15), then each off-diagonal pair.
pub fn copy_transposed_matrix(dst: &mut [f32; 16], m: &[f32; 16]) {
    dst[0] = m[0];
    dst[5] = m[5];
    dst[10] = m[10];
    dst[15] = m[15];
    dst[1] = m[4];
    dst[4] = m[1];
    dst[2] = m[8];
    dst[8] = m[2];
    dst[3] = m[12];
    dst[12] = m[3];
    dst[6] = m[9];
    dst[9] = m[6];
    dst[7] = m[13];
    dst[13] = m[7];
    dst[11] = m[14];
    dst[14] = m[11];
}

/// One clip edge: a vertex index and an interpolation factor.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ClipEdge {
    pub index: i32,
    pub t: f32,
}

fn clamp_unit(t: f32) -> f32 {
    if t < 0.0 {
        0.0
    } else if t > 1.0 {
        1.0
    } else {
        t
    }
}

/// Original address 0x00de9bd0: build the mask of edges where the
/// signed distances change sign (walking prev = 2, 0, 1), storing the
/// clamped crossing ratio per edge; then, for masks 6, 5, and 3,
/// emit the two edges in trace order and swap them when the case's
/// side value times the orientation is negative. Any other mask is
/// reset to 0. Returns the mask.
pub fn clip_signed_edges(d: &[f32; 3], edges: &mut [ClipEdge; 2], orientation: f32) -> i32 {
    let mut t = [0.0f32; 3];
    let mut mask: i32 = 0;
    let mut prev: usize = 2;
    for i in 0..3usize {
        if d[prev] != d[i] && d[prev] * d[i] <= 0.0 {
            mask |= 1 << prev;
            let ratio = d[prev] / (d[prev] - d[i]);
            t[prev] = clamp_unit(ratio);
        }
        prev = i;
    }
    match mask {
        6 => {
            edges[0] = ClipEdge { index: 1, t: t[1] };
            edges[1] = ClipEdge { index: 2, t: t[2] };
            let side = d[2] as f64;
            if (side * orientation as f64) < 0.0 {
                edges.swap(0, 1);
            }
        }
        5 => {
            edges[0] = ClipEdge { index: 2, t: t[2] };
            edges[1] = ClipEdge { index: 0, t: t[0] };
            let side = d[0] as f64;
            if (side * orientation as f64) < 0.0 {
                edges.swap(0, 1);
            }
        }
        3 => {
            edges[0] = ClipEdge { index: 0, t: t[0] };
            edges[1] = ClipEdge { index: 1, t: t[1] };
            let side = d[1] as f64;
            if (side * orientation as f64) < 0.0 {
                edges.swap(0, 1);
            }
        }
        _ => {
            mask = 0;
        }
    }
    mask
}

fn sub4(x: &[f32; 4], y: &[f32; 4]) -> [f32; 4] {
    [x[0] - y[0], x[1] - y[1], x[2] - y[2], x[3] - y[3]]
}

fn cross4(x: &[f32; 4], y: &[f32; 4]) -> [f32; 4] {
    [
        x[1] * y[2] - x[2] * y[1],
        x[2] * y[0] - x[0] * y[2],
        x[0] * y[1] - x[1] * y[0],
        0.0,
    ]
}

/// A velocity body: linear and angular velocity vectors.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VelocityBody {
    pub linear: [f32; 4],
    pub angular: [f32; 4],
}

fn point_velocity(body: &VelocityBody, position: &[f32; 4], center: &[f32; 4]) -> [f32; 4] {
    let arm = sub4(position, center);
    let mut result = cross4(&body.angular, &arm);
    for i in 0..4 {
        result[i] += body.linear[i];
    }
    result
}

/// Original address 0x00df2510: point velocities of both bodies at
/// the contact position, relative velocity = A - B, projected onto
/// the contact normal with the 3-lane dot whose sum order is
/// (t1 + t0) then t2 + that.
pub fn relative_velocity_at_contact(
    a: &VelocityBody,
    b: &VelocityBody,
    center_a: &[f32; 4],
    center_b: &[f32; 4],
    contact_position: &[f32; 4],
    contact_normal: &[f32; 4],
) -> f32 {
    let velocity_a = point_velocity(a, contact_position, center_a);
    let velocity_b = point_velocity(b, contact_position, center_b);
    let relative = sub4(&velocity_a, &velocity_b);
    let terms = [
        relative[0] * contact_normal[0],
        relative[1] * contact_normal[1],
        relative[2] * contact_normal[2],
        relative[3] * contact_normal[3],
    ];
    let xy = terms[1] + terms[0];
    terms[2] + xy
}

/// Jacobian data for the 0x00df5e80 trace: two scale vectors and a
/// rotation consumed through the caller's inverse-rotation seam.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct JacScales {
    pub m0: [f32; 4],
    pub m1: [f32; 4],
}

/// Original address 0x00df5e80: d = a[0] - b[0]; ang = the inverse
/// rotation of d (seam); lb = m1 * b[1] lane-wise; la = m0 * a[1]
/// lane-wise; lin = la - lb; out = lin + ang lane-wise.
pub fn combine_jacobian_terms(
    j: &JacScales,
    a: &[[f32; 4]; 2],
    b: &[[f32; 4]; 2],
    rotate_inverse_dir: &dyn Fn([f32; 4]) -> [f32; 4],
    out: &mut [f32; 4],
) {
    let d = sub4(&a[0], &b[0]);
    let ang = rotate_inverse_dir(d);
    let mut lb = [0.0f32; 4];
    let mut la = [0.0f32; 4];
    for i in 0..4 {
        lb[i] = j.m1[i] * b[1][i];
        la[i] = j.m0[i] * a[1][i];
    }
    for i in 0..4 {
        out[i] = (la[i] - lb[i]) + ang[i];
    }
}

/// Original address 0x00df3250: the 16-bit leading-bit scan. Each
/// stage conditionally shifts the value left by 8, 4, 2 based on the
/// sign of (truncated value - threshold), accumulating the shift;
/// the final stage folds in the top two bits. Returns the
/// accumulated shift + 2.
pub fn leading_bit_scan(arg: i32) -> i32 {
    let mut edx: u32 = arg as u32;
    let mut t: u16 = edx as u16;
    let mut eax: i32 = ((t as i32 - 0x100) >> 16) & 8;
    edx <<= eax as u32;
    t = edx as u16;
    let mut ecx: i32 = ((t as i32 - 0x1000) >> 16) & 4;
    edx <<= ecx as u32;
    eax += ecx;
    t = edx as u16;
    ecx = ((t as i32 - 0x4000) >> 16) & 2;
    edx <<= ecx as u32;
    eax += ecx;
    t = edx as u16;
    ecx = (t >> 14) as i32;
    let mut edx2: i32 = ecx;
    edx2 >>= 1;
    edx2 = !edx2;
    edx2 &= ecx;
    eax -= edx2;
    eax + 2
}

/// Header written by the 0x00df3330 trace at out[index].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pair8Header {
    pub key: u32,
    pub array_length: i32,
}

/// Original address 0x00df3330: the source cursor starts advanced by
/// n elements; out[index] receives key = n & 0x7fffffff and length =
/// count; then count vectors are copied from the advancing source
/// into dst[n + i]; returns count + count - 2.
pub fn copy_vec16_block(
    out: &mut [Pair8Header],
    index: usize,
    src: &[[u32; 4]],
    n: u32,
    dst: &mut [[u32; 4]],
    count: i32,
) -> i32 {
    out[index].key = n & 0x7fff_ffff;
    out[index].array_length = count;
    let mut s = n as usize;
    for i in 0..count {
        dst[(n as i32 + i) as usize] = src[s];
        s += 1;
    }
    count + count - 2
}

