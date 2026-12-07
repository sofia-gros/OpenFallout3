//! Module m03: rotation premultiply bodies. Each builds a rotation
//! matrix from angle(s) — the angle is divided by the shared double
//! constant (the degrees divisor, a file-scope global supplied as an
//! input) — and replaces the matrix with rotation * this through the
//! multiply callee at 0x00ba9610 (already drafted by an earlier lane;
//! a seam here). The two older bodies convert through double
//! cos/sin; the two newer ones use float cosf/sinf on the float
//! quotient. Element order is row-major.

use crate::{ev, Events, Matrix3};

pub type Multiply<'a> = dyn FnMut(&Matrix3, &Matrix3) -> Matrix3 + 'a;

fn finish(mat: &mut Matrix3, rotation: Matrix3, mul: &mut Multiply<'_>, events: &mut Events) {
    ev(events, "multiply");
    *mat = mul(&rotation, mat);
}

// 0x00ba9700: rotate about Y by one angle.
pub fn rotate_y(mat: &mut Matrix3, angle: f32, divisor: f64, mul: &mut Multiply<'_>, events: &mut Events) {
    let cosine = ((angle as f64 / divisor) as f32 as f64).cos() as f32;
    let sine = ((angle as f64 / divisor) as f32 as f64).sin() as f32;
    let rotation = Matrix3 {
        m: [
            cosine, 0.0, -sine, //
            0.0, 1.0, 0.0, //
            sine, 0.0, cosine,
        ],
    };
    finish(mat, rotation, mul, events);
}

// 0x00ba97a0: rotate by two angles (first about Y, then the combined
// form written out in the original): c1/s1 from the first angle,
// c2/s2 from the second.
pub fn rotate_two_axis(
    mat: &mut Matrix3,
    first: f32,
    second: f32,
    divisor: f64,
    mul: &mut Multiply<'_>,
    events: &mut Events,
) {
    let c1 = ((first as f64 / divisor) as f32 as f64).cos() as f32;
    let s1 = ((first as f64 / divisor) as f32 as f64).sin() as f32;
    let c2 = ((second as f64 / divisor) as f32 as f64).cos() as f32;
    let s2 = ((second as f64 / divisor) as f32 as f64).sin() as f32;
    let rotation = Matrix3 {
        m: [
            c1 * c2, c1 * s2, -s1, //
            -s2, c2, 0.0, //
            s1 * c2, s1 * s2, c1,
        ],
    };
    finish(mat, rotation, mul, events);
}

// 0x00bae170: rotate about X by one angle (float cosf/sinf path).
pub fn rotate_x(mat: &mut Matrix3, angle: f32, divisor: f64, mul: &mut Multiply<'_>, events: &mut Events) {
    let r = (angle as f64 / divisor) as f32;
    let c = r.cos();
    let s = r.sin();
    let rotation = Matrix3 {
        m: [
            1.0, 0.0, 0.0, //
            0.0, c, s, //
            0.0, -s, c,
        ],
    };
    finish(mat, rotation, mul, events);
}

// 0x00bae210: rotate about Z by one angle (float cosf/sinf path).
pub fn rotate_z(mat: &mut Matrix3, angle: f32, divisor: f64, mul: &mut Multiply<'_>, events: &mut Events) {
    let r = (angle as f64 / divisor) as f32;
    let c = r.cos();
    let s = r.sin();
    let rotation = Matrix3 {
        m: [
            c, s, 0.0, //
            -s, c, 0.0, //
            0.0, 0.0, 1.0,
        ],
    };
    finish(mat, rotation, mul, events);
}
