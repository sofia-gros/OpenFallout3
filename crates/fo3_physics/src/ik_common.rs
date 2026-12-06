// Shared vector / quaternion primitives transcribed from the recovered Havok bodies.
// Vec4 element size: 4 x f32. dot3 uses xyz only.

pub type Vec4 = [f32; 4];
pub type Quat = [f32; 4]; // (x, y, z, w): imag xyz, real w

pub fn sub4(a: Vec4, b: Vec4) -> Vec4 { [a[0]-b[0], a[1]-b[1], a[2]-b[2], a[3]-b[3]] }
pub fn add4(a: Vec4, b: Vec4) -> Vec4 { [a[0]+b[0], a[1]+b[1], a[2]+b[2], a[3]+b[3]] }
pub fn add_mul4(a: Vec4, b: Vec4, r: f32) -> Vec4 { [a[0]+r*b[0], a[1]+r*b[1], a[2]+r*b[2], a[3]+r*b[3]] }
pub fn sub_mul4(a: Vec4, b: Vec4, r: f32) -> Vec4 { [a[0]-r*b[0], a[1]-r*b[1], a[2]-r*b[2], a[3]-r*b[3]] }
pub fn mul4(a: Vec4, r: f32) -> Vec4 { [a[0]*r, a[1]*r, a[2]*r, a[3]*r] }
pub fn dot3(a: Vec4, b: Vec4) -> f32 { a[0]*b[0] + a[1]*b[1] + a[2]*b[2] }
pub fn length_squared3(a: Vec4) -> f32 { dot3(a, a) }
// Canon normalize3: scale all 4 components by (l2 != 0 ? 1/sqrt(l2) : 0).
pub fn normalize3(a: Vec4) -> Vec4 {
    let l2 = a[0]*a[0] + a[1]*a[1] + a[2]*a[2];
    let inv = if l2 != 0.0 { 1.0 / l2.sqrt() } else { 0.0 };
    mul4(a, inv)
}
pub fn normalize4(a: Vec4) -> Vec4 {
    let l2 = a[0]*a[0] + a[1]*a[1] + a[2]*a[2] + a[3]*a[3];
    let inv = if l2 != 0.0 { 1.0 / l2.sqrt() } else { 0.0 };
    mul4(a, inv)
}
// Canon setNeg3: xyz negated, w copied unchanged.
pub fn neg3(a: Vec4) -> Vec4 { [-a[0], -a[1], -a[2], a[3]] }
pub fn cross(a: Vec4, b: Vec4) -> Vec4 {
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0], 0.0]
}
// Canon setRotatedDir (FPU form in the recovered body).
pub fn rotated_dir(q: Quat, dir: Vec4) -> Vec4 {
    let qreal = q[3];
    let q2minus1 = qreal * qreal - 0.5;
    let imag = q;
    let mut ret = mul4(dir, q2minus1);
    ret = add_mul4(ret, imag, dot3(imag, dir));
    let imag_cross_dir = cross(imag, dir);
    ret = add_mul4(ret, imag_cross_dir, qreal);
    add4(ret, ret)
}
// Canon quaternion setMul: vec = cross(i0,i1) + w0*i1 + w1*i0; real = w0*w1 - dot3(i0,i1).
pub fn quat_mul(q0: Quat, q1: Quat) -> Quat {
    let mut vec = cross(q0, q1);
    vec = add_mul4(vec, q1, q0[3]);
    vec = add_mul4(vec, q0, q1[3]);
    let real = q0[3] * q1[3] - dot3(q0, q1);
    vec[3] = real;
    vec
}
pub fn quat_normalize(q: Quat) -> Quat { normalize4(q) }
// Canon setInterpolate4: s = 1 - t; out = s*a + t*b per component.
pub fn interpolate4(a: Vec4, b: Vec4, t: f32) -> Vec4 {
    let s = 1.0 - t;
    [s*a[0]+t*b[0], s*a[1]+t*b[1], s*a[2]+t*b[2], s*a[3]+t*b[3]]
}
// Canon equals3 with default epsilon 1e-3 per component.
pub fn equals3(a: Vec4, b: Vec4) -> bool {
    (a[0]-b[0]).abs() <= 1e-3 && (a[1]-b[1]).abs() <= 1e-3 && (a[2]-b[2]).abs() <= 1e-3
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct QsTransform { pub translation: Vec4, pub rotation: Quat, pub scale: Vec4 }
