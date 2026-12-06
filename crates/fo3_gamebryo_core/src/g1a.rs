// Group g1a: matrix / rotate / falloff / strip-write / frame-weight functions.
// Evidence: 0x00ba9610, 0x00ba9890, 0x00baa440, 0x00bb6850, 0x00ba9b00,
// 0x00bb2f30, 0x00ba14c0.

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mat3 {
    pub m: [f32; 9],
}

impl Mat3 {
    pub fn identity() -> Self {
        Mat3 { m: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0] }
    }
}

// 0x00ba9610: 3x3 matrix product (this * a), canon evaluation order.
pub fn mat3_mul_9610(s: &Mat3, a: &Mat3) -> Mat3 {
    let (x, y) = (&s.m, &a.m);
    let mut r = [0.0f32; 9];
    r[0] = x[0] * y[0] + x[1] * y[3] + x[2] * y[6];
    r[1] = x[0] * y[1] + x[1] * y[4] + x[2] * y[7];
    r[2] = x[0] * y[2] + x[1] * y[5] + x[2] * y[8];
    r[3] = x[3] * y[0] + x[4] * y[3] + x[5] * y[6];
    r[4] = x[3] * y[1] + x[4] * y[4] + x[5] * y[7];
    r[5] = x[3] * y[2] + x[4] * y[5] + x[5] * y[8];
    r[6] = x[6] * y[0] + x[7] * y[3] + x[8] * y[6];
    r[7] = x[6] * y[1] + x[7] * y[4] + x[8] * y[7];
    r[8] = x[6] * y[2] + x[7] * y[5] + x[8] * y[8];
    Mat3 { m: r }
}

pub trait AxisAngleHost {
    fn degrees_divisor(&self) -> f64; // seam constant at 0x00e31f80
}

// 0x00ba9890: build axis-angle rotation, then *this = rotation * *this.
pub fn mat3_axis_angle_9890<H: AxisAngleHost>(host: &H, s: &mut Mat3, angle: f32, axis: [f32; 3]) {
    let c = host.degrees_divisor();
    // canon: (float)sin((float)(angle / divisor)) — quotient rounded to f32 first.
    let q = (angle as f64 / c) as f32;
    let sine = (q as f64).sin() as f32;
    let cosine = (q as f64).cos() as f32;
    let t = 1.0f32 - cosine;
    let (x, y, z) = (axis[0], axis[1], axis[2]);
    let mut rot = [0.0f32; 9];
    rot[0] = t * x * x + cosine;
    rot[1] = t * x * y + sine * z;
    rot[2] = t * x * z - sine * y;
    rot[3] = t * x * y - sine * z;
    rot[4] = t * y * y + cosine;
    rot[5] = t * y * z + sine * x;
    rot[6] = t * x * z + sine * y;
    rot[7] = t * y * z - sine * x;
    rot[8] = t * z * z + cosine;
    let rot = Mat3 { m: rot };
    *s = mat3_mul_9610(&rot, s);
}

// 0x00baa440 / 0x00bb6850: in-place rotate [first, mid, last) by cycle leader.
// Indices are element indices (element size = size_of::<T>()).
pub fn rotate_a440<T: Clone>(data: &mut [T], first: usize, mid: usize, last: usize) {
    let shift = (mid - first) as i64;
    let count_all = (last - first) as i64;
    let mut count = count_all;
    let mut factor = shift;
    while factor != 0 {
        let tmp = count % factor;
        count = factor;
        factor = tmp;
    }
    if count < count_all {
        let mut c = count;
        while 0 < c {
            let hole = (first as i64 + c) as usize;
            let mut next = hole;
            let holeval = data[hole].clone();
            let mut next1 = if next + shift as usize == last { first } else { next + shift as usize };
            while next1 != hole {
                data[next] = data[next1].clone();
                next = next1;
                next1 = if shift < (last - next1) as i64 {
                    next1 + shift as usize
                } else {
                    first + (shift - (last - next1) as i64) as usize
                };
            }
            data[next] = holeval;
            c -= 1;
        }
    }
}

pub trait FalloffHost {
    fn wrap_threshold(&self) -> f64; // seam constant at 0x00dc0770
    fn wrap_amount(&self) -> f32; // seam constant at 0x01068b40
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Falloff {
    pub center: f32,
    pub width: f32,
    pub exp1: f32,
    pub peak: f32,
    pub exp2: f32,
    pub amp: f32,
}

// 0x00ba9b00: wrapped angular falloff.
pub fn falloff_9b00<H: FalloffHost>(host: &H, s: &Falloff, a_in: f32, b: f32) -> f32 {
    let mut result = 0.0f32;
    let mut a = a_in;
    let mut lo = s.center;
    let mut x = ((a - lo) as f64).abs() as f32;
    let x = ((x as f64).abs()) as f32;
    if (x as f64) > host.wrap_threshold() {
        if a < lo {
            a += host.wrap_amount();
        } else {
            lo += host.wrap_amount();
        }
    }
    let x = (a - lo).abs();
    if x < s.width {
        let d8 = s.peak - b;
        if d8 > 0.0 {
            result = s.amp
                * ((1.0f32 - x / s.width) as f64).powf(s.exp1 as f64) as f32
                * ((d8 / s.peak) as f64).powf(s.exp2 as f64) as f32;
        }
    }
    result
}

pub trait StripWriteHost {
    fn scale_enabled(&self) -> bool; // seam callee at 0x00ba1920
    fn scale_value(&self) -> f32; // seam constant at 0x00db38b8
}

// 0x00bb2f30: write two 8-float blocks; byte offset = idx*64 (float element 4 B,
// second block at +0x20 bytes = +8 floats).
pub fn strip_write_2f30<H: StripWriteHost>(host: &H, buf: Option<&mut [f32]>, idx: i32, src: Option<&[f32; 8]>) {
    let (buf, src) = match (buf, src) {
        (Some(b), Some(s)) => (b, s),
        _ => return,
    };
    let s = if host.scale_enabled() { host.scale_value() } else { 1.0 };
    let off = (idx << 6) as usize / 4;
    buf[off] = src[0];
    buf[off + 1] = src[1] * s;
    buf[off + 2] = src[2];
    buf[off + 3] = src[3] * s;
    buf[off + 4] = src[4];
    buf[off + 5] = src[5] * s;
    buf[off + 6] = src[6];
    buf[off + 7] = s * src[7];
    let off2 = off + 0x20 / 4;
    buf[off2] = src[2];
    buf[off2 + 1] = src[1] * s;
    buf[off2 + 2] = src[0];
    buf[off2 + 3] = src[3] * s;
    buf[off2 + 4] = src[6];
    buf[off2 + 5] = src[5] * s;
    buf[off2 + 6] = src[4];
    buf[off2 + 7] = s * src[7];
}

pub struct FrameWeightOut {
    pub out1: f32,
    pub out2: f32,
    pub out3: i16,
    pub out4: i16,
}

// 0x00ba14c0: frame weight pair selection.
pub fn frame_weight_14c0(start: f32, count: u16, x: f32, z: f32, p: f32, base: f32) -> FrameWeightOut {
    let inv = 1.0f32 / count as f32;
    let w = (1.0f32 - start) / inv;
    let mut k = w as i32;
    let frac = w - k as f32;
    if frac >= 0.5 {
        k += 1;
    }
    let i = k as u16;
    let rem = (1.0f32 - start) - i as f32 * inv;
    if i == 0 || i == count || rem.abs() > x {
        let mut v = ((1.0f32 - start) * count as f32) as i32 as i16;
        let cap = (count - 1) as i16;
        if !(v < cap) {
            v = cap;
        }
        return FrameWeightOut { out1: base, out2: 255.0, out3: v, out4: -1 };
    }
    let a1 = 1.0f32 - (x - rem) / (2.0f32 * x);
    let den = 1.0f64 - z as f64;
    let mut u = 1.0f32 - (a1 - z) / den as f32;
    if !(u < 1.0) {
        u = 1.0;
    }
    let range = 255.0f64 - base as f64;
    let e1 = 1.0f32 - u;
    let out1 = ((e1 as f64).powf(p as f64) * range + base as f64) as f32;
    let mut v2 = a1 / den as f32;
    if !(v2 < 1.0) {
        v2 = 1.0;
    }
    let out2 = (((1.0f32 - v2) as f64).powf(p as f64) * range + base as f64) as f32;
    FrameWeightOut { out1, out2, out3: (i - 1) as i16, out4: i as i16 }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct H;
    impl AxisAngleHost for H {
        fn degrees_divisor(&self) -> f64 { 57.295780181884766 }
    }
    impl FalloffHost for H {
        fn wrap_threshold(&self) -> f64 { 1.0e9 }
        fn wrap_amount(&self) -> f32 { 360.0 }
    }
    struct HS(bool);
    impl StripWriteHost for HS {
        fn scale_enabled(&self) -> bool { self.0 }
        fn scale_value(&self) -> f32 { 2.0 }
    }

    #[test]
    fn mat_mul_identity() {
        let a = Mat3 { m: [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0] };
        assert_eq!(mat3_mul_9610(&Mat3::identity(), &a), a);
        assert_eq!(mat3_mul_9610(&a, &Mat3::identity()), a);
    }

    #[test]
    fn axis_angle_z90() {
        let mut m = Mat3::identity();
        mat3_axis_angle_9890(&H, &mut m, 90.0, [0.0, 0.0, 1.0]);
        let e = [0.0, 1.0, 0.0, -1.0, 0.0, 0.0, 0.0, 0.0, 1.0];
        for i in 0..9 { assert!((m.m[i] - e[i]).abs() < 1e-4, "idx {i}: {} vs {}", m.m[i], e[i]); }
    }

    #[test]
    fn rotate_by_two() {
        let mut v = vec![0, 1, 2, 3, 4, 5];
        rotate_a440(&mut v, 0, 2, 6);
        assert_eq!(v, vec![2, 3, 4, 5, 0, 1]);
    }

    #[test]
    fn falloff_cases() {
        let s = Falloff { center: 10.0, width: 2.0, exp1: 1.0, peak: 4.0, exp2: 1.0, amp: 3.0 };
        assert!((falloff_9b00(&H, &s, 10.5, 0.0) - 2.25).abs() < 1e-6);
        assert_eq!(falloff_9b00(&H, &s, 20.0, 0.0), 0.0);
    }

    #[test]
    fn strip_write_pattern() {
        let mut buf = [0.0f32; 16];
        let src = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
        strip_write_2f30(&HS(false), Some(&mut buf), 0, Some(&src));
        assert_eq!(&buf[0..8], &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]);
        assert_eq!(&buf[8..16], &[3.0, 2.0, 1.0, 4.0, 7.0, 6.0, 5.0, 8.0]);
        let mut buf2 = [0.0f32; 16];
        strip_write_2f30(&HS(true), Some(&mut buf2), 0, Some(&src));
        assert_eq!(&buf2[0..8], &[1.0, 4.0, 3.0, 8.0, 5.0, 12.0, 7.0, 16.0]);
    }

    #[test]
    fn frame_weight_cases() {
        let o = frame_weight_14c0(0.0, 4, 0.3, 0.1, 2.0, 10.0);
        assert_eq!((o.out1, o.out2, o.out3, o.out4), (10.0, 255.0, 3, -1));
        let o = frame_weight_14c0(0.5, 4, 0.3, 0.1, 2.0, 10.0);
        assert!((o.out1 - 58.40).abs() < 0.05 && (o.out2 - 58.40).abs() < 0.05);
        assert_eq!((o.out3, o.out4), (1, 2));
    }
}
