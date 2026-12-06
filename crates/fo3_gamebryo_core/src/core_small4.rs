//! GameBryo matrix small bodies: point transformation, Euler
//! composition, small-value zeroing and stream reading.

/// A three-component point.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Point3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

/// Transforms every source point by the 3x3 matrix plus the
/// translation, in the original summation order.
pub fn transform_points(matrix: &[f32; 9], translation: &[f32; 3], source: &[Point3], destination: &mut [Point3]) {
    for i in 0..source.len() {
        let s = &source[i];
        destination[i].x = matrix[0] * s.x + translation[0] + matrix[1] * s.y + s.z * matrix[2];
        destination[i].y = matrix[3] * s.x + translation[1] + matrix[4] * s.y + matrix[5] * s.z;
        destination[i].z = matrix[6] * s.x + translation[2] + s.y * matrix[7] + matrix[8] * s.z;
    }
}

/// A 3x3 matrix value in row-major order.
pub type Matrix3x3 = [f32; 9];

/// Builds the Euler rotation: X from the x angle, Y from y, Z from
/// z, composed as Z * (Y * X) through the multiply seam.
pub fn make_euler_matrix(
    fz: f32,
    fy: f32,
    fx: f32,
    sin_cos: &mut dyn FnMut(f32) -> (f32, f32),
    multiply: &mut dyn FnMut(&Matrix3x3, &Matrix3x3) -> Matrix3x3,
) -> Matrix3x3 {
    let (s, c) = sin_cos(fx);
    let kx: Matrix3x3 = [1.0, 0.0, 0.0, 0.0, c, s, 0.0, -s, c];
    let (s, c) = sin_cos(fy);
    let ky: Matrix3x3 = [c, 0.0, -s, 0.0, 1.0, 0.0, s, 0.0, c];
    let (s, c) = sin_cos(fz);
    let kz: Matrix3x3 = [c, s, 0.0, -s, c, 0.0, 0.0, 0.0, 1.0];
    let yx = multiply(&ky, &kx);
    multiply(&kz, &yx)
}

/// Zeroes matrix entries whose magnitude is at or below the
/// threshold (and not already zero), scanning rows then columns.
pub fn zero_small_values(matrix: &mut [f32; 9], threshold: f64) {
    let zero = 0.0f32;
    let mut p = 0usize;
    let mut rows = 3;
    while rows != 0 {
        let mut cols = 3;
        loop {
            let mag = (matrix[p] as f64).abs() as f32;
            if (mag as f64) <= threshold {
                if matrix[p] != zero {
                    matrix[p] = zero;
                }
            }
            p += 1;
            cols -= 1;
            if cols == 0 {
                break;
            }
        }
        rows -= 1;
    }
}

/// Reads the matrix from the stream: small values are zeroed
/// first, then nine floats are read in row-major order from the
/// binary reader stored at the other object's offset 0x250.
pub fn read_matrix_from_stream(
    matrix: &mut [f32; 9],
    threshold: f64,
    reader: usize,
    read_float: &mut dyn FnMut(usize, &mut f32),
) {
    zero_small_values(matrix, threshold);
    for i in 0..9 {
        read_float(reader, &mut matrix[i]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transform_identity() {
        let m = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        let src = [Point3 { x: 1.0, y: 2.0, z: 3.0 }];
        let mut dst = [Point3::default()];
        transform_points(&m, &[10.0, 20.0, 30.0], &src, &mut dst);
        assert_eq!(dst[0], Point3 { x: 11.0, y: 22.0, z: 33.0 });
    }

    #[test]
    fn zero_small() {
        let mut m = [0.001, 5.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -0.002];
        zero_small_values(&mut m, 0.01);
        assert_eq!(m[0], 0.0);
        assert_eq!(m[1], 5.0);
        assert_eq!(m[8], 0.0);
    }
}
