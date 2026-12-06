//! B070 下書き: 4x4行列の分解 (極分解の反復)。
//!
//! 台帳要素トレースの計算順序をそのまま写す下書き。検証は後段フェーズ。

use super::b070_havok_copies::{vec4_scale, MotorQuat, Vec4};

// ---------------------------------------------------------------------------
// G030:259 4x4行列の分解 (極分解の反復)
// ---------------------------------------------------------------------------

/// 3x3行列 (行優先、添字 [行][列])。
pub type Mat3 = [[f32; 3]; 3];

/// 3x3行列同士の積。
pub fn mat3_mul(a: &Mat3, b: &Mat3) -> Mat3 {
    let mut out = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            out[i][j] = a[i][0] * b[0][j] + a[i][1] * b[1][j] + a[i][2] * b[2][j];
        }
    }
    out
}

/// 3x3行列の転置。
pub fn mat3_transpose(a: &Mat3) -> Mat3 {
    [
        [a[0][0], a[1][0], a[2][0]],
        [a[0][1], a[1][1], a[2][1]],
        [a[0][2], a[1][2], a[2][2]],
    ]
}

/// 3x3行列の逆行列 (行列式が 0 の場合は単位行列を返す防御的処理)。
pub fn mat3_inverse(a: &Mat3) -> Mat3 {
    let det = a[0][0] * (a[1][1] * a[2][2] - a[1][2] * a[2][1])
        - a[0][1] * (a[1][0] * a[2][2] - a[1][2] * a[2][0])
        + a[0][2] * (a[1][0] * a[2][1] - a[1][1] * a[2][0]);
    if det == 0.0 {
        return [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    }
    let inv = 1.0 / det;
    [
        [
            (a[1][1] * a[2][2] - a[1][2] * a[2][1]) * inv,
            (a[0][2] * a[2][1] - a[0][1] * a[2][2]) * inv,
            (a[0][1] * a[1][2] - a[0][2] * a[1][1]) * inv,
        ],
        [
            (a[1][2] * a[2][0] - a[1][0] * a[2][2]) * inv,
            (a[0][0] * a[2][2] - a[0][2] * a[2][0]) * inv,
            (a[0][2] * a[1][0] - a[0][0] * a[1][2]) * inv,
        ],
        [
            (a[1][0] * a[2][1] - a[1][1] * a[2][0]) * inv,
            (a[0][1] * a[2][0] - a[0][0] * a[2][1]) * inv,
            (a[0][0] * a[1][1] - a[0][1] * a[1][0]) * inv,
        ],
    ]
}

/// 2つの3x3行列が許容誤差内で近似一致するか。
pub fn mat3_approx_equal(a: &Mat3, b: &Mat3, eps: f32) -> bool {
    for i in 0..3 {
        for j in 0..3 {
            if (a[i][j] - b[i][j]).abs() > eps {
                return false;
            }
        }
    }
    true
}

/// 分解結果。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TransformDecomposition {
    /// 平行移動。
    pub translation: Vec4,
    /// 極分解で得た基底行列。
    pub basis: Mat3,
    /// 反転があったか。
    pub flips: bool,
    /// 回転四元数。
    pub rotation: MotorQuat,
    /// スケールとスキューを合わせた行列。
    pub scale_and_skew: Mat3,
    /// スケール (対角成分と 0)。
    pub scale: Vec4,
    /// スケールを持つか。
    pub has_scale: bool,
    /// スキュー行列。
    pub skew: Mat3,
    /// スキューを持つか。
    pub has_skew: bool,
}

/// 列優先4x4行列 (16成分) を分解する。
pub fn decompose_transform(matrix_in: &[f32; 16]) -> TransformDecomposition {
    let eps = 1.192_092_9e-7_f32;
    // 列優先で読み取る: 列 j が matrix_in[4j..4j+4]。
    let rotation_of = |m: &[f32; 16]| -> Mat3 {
        [
            [m[0], m[4], m[8]],
            [m[1], m[5], m[9]],
            [m[2], m[6], m[10]],
        ]
    };
    let translation = [matrix_in[12], matrix_in[13], matrix_in[14], matrix_in[15]];
    let mut cur = rotation_of(matrix_in);
    let mut i = 0;
    loop {
        let prev = cur;
        let mut inv_t = mat3_inverse(&prev);
        inv_t = mat3_transpose(&inv_t);
        let mut tmp = prev;
        for r in 0..3 {
            for c in 0..3 {
                tmp[r][c] += inv_t[r][c];
            }
        }
        for r in 0..3 {
            for c in 0..3 {
                cur[r][c] = 0.5 * tmp[r][c];
            }
        }
        i += 1;
        if !(i < 30 && !mat3_approx_equal(&cur, &prev, eps)) {
            break;
        }
    }
    let basis = cur;
    let column = |m: &Mat3, j: usize| -> Vec4 { [m[0][j], m[1][j], m[2][j], 0.0] };
    let normalize3 = |v: Vec4| -> Vec4 {
        let inv = 1.0 / (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        [v[0] * inv, v[1] * inv, v[2] * inv, v[3]]
    };
    let mut c0 = normalize3(column(&basis, 0));
    let c1 = normalize3(column(&basis, 1));
    let c2 = normalize3(column(&basis, 2));
    let cross = [
        c1[1] * c2[2] - c1[2] * c2[1],
        c1[2] * c2[0] - c1[0] * c2[2],
        c1[0] * c2[1] - c1[1] * c2[0],
        0.0,
    ];
    let det = cross[0] * c0[0] + cross[1] * c0[1] + cross[2] * c0[2];
    if det < 0.0 {
        c0 = vec4_scale(c0, -1.0);
    }
    let flips = det < 0.0;
    let rot: Mat3 = [
        [c0[0], c1[0], c2[0]],
        [c0[1], c1[1], c2[1]],
        [c0[2], c1[2], c2[2]],
    ];
    let mut q = quat_from_mat3(&rot);
    let qlen = (q.x * q.x + q.y * q.y + q.z * q.z + q.w * q.w).sqrt();
    q = MotorQuat {
        x: q.x / qlen,
        y: q.y / qlen,
        z: q.z / qlen,
        w: q.w / qlen,
    };
    let q_inv = MotorQuat {
        x: -q.x,
        y: -q.y,
        z: -q.z,
        w: q.w,
    };
    let rot_inv = mat3_from_quat(&q_inv);
    let scale_and_skew = mat3_mul(&rot_inv, &rotation_of(matrix_in));
    let scale = [
        scale_and_skew[0][0],
        scale_and_skew[1][1],
        scale_and_skew[2][2],
        0.0,
    ];
    // 元は equals3 (先頭3成分が全て 1.0 と許容誤差内で一致するか) の否定。
    let has_scale = !((scale[0] - 1.0).abs() <= 1e-3
        && (scale[1] - 1.0).abs() <= 1e-3
        && (scale[2] - 1.0).abs() <= 1e-3);
    let inv_scale: Mat3 = [
        [1.0 / scale[0], 0.0, 0.0],
        [0.0, 1.0 / scale[1], 0.0],
        [0.0, 0.0, 1.0 / scale[2]],
    ];
    let skew = mat3_mul(&inv_scale, &scale_and_skew);
    let identity: Mat3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let has_skew = !mat3_approx_equal(&skew, &identity, 1e-3);
    TransformDecomposition {
        translation,
        basis,
        flips,
        rotation: q,
        scale_and_skew,
        scale,
        has_scale,
        skew,
        has_skew,
    }
}

/// 回転行列から四元数を作る (標準的な最大成分法)。
pub fn quat_from_mat3(m: &Mat3) -> MotorQuat {
    let trace = m[0][0] + m[1][1] + m[2][2];
    if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        MotorQuat {
            w: 0.25 * s,
            x: (m[2][1] - m[1][2]) / s,
            y: (m[0][2] - m[2][0]) / s,
            z: (m[1][0] - m[0][1]) / s,
        }
    } else if m[0][0] > m[1][1] && m[0][0] > m[2][2] {
        let s = (1.0 + m[0][0] - m[1][1] - m[2][2]).sqrt() * 2.0;
        MotorQuat {
            w: (m[2][1] - m[1][2]) / s,
            x: 0.25 * s,
            y: (m[0][1] + m[1][0]) / s,
            z: (m[0][2] + m[2][0]) / s,
        }
    } else if m[1][1] > m[2][2] {
        let s = (1.0 + m[1][1] - m[0][0] - m[2][2]).sqrt() * 2.0;
        MotorQuat {
            w: (m[0][2] - m[2][0]) / s,
            x: (m[0][1] + m[1][0]) / s,
            y: 0.25 * s,
            z: (m[1][2] + m[2][1]) / s,
        }
    } else {
        let s = (1.0 + m[2][2] - m[0][0] - m[1][1]).sqrt() * 2.0;
        MotorQuat {
            w: (m[1][0] - m[0][1]) / s,
            x: (m[0][2] + m[2][0]) / s,
            y: (m[1][2] + m[2][1]) / s,
            z: 0.25 * s,
        }
    }
}

/// 四元数から回転行列を作る。
pub fn mat3_from_quat(q: &MotorQuat) -> Mat3 {
    let (x, y, z, w) = (q.x, q.y, q.z, q.w);
    [
        [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y - z * w), 2.0 * (x * z + y * w)],
        [2.0 * (x * y + z * w), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z - x * w)],
        [2.0 * (x * z - y * w), 2.0 * (y * z + x * w), 1.0 - 2.0 * (x * x + y * y)],
    ]
}

#[cfg(test)]
    #[test]
    fn decompose_identity() {
        let m: [f32; 16] = [
            1.0, 0.0, 0.0, 0.0, //
            0.0, 1.0, 0.0, 0.0, //
            0.0, 0.0, 1.0, 0.0, //
            5.0, 6.0, 7.0, 1.0,
        ];
        let d = decompose_transform(&m);
        assert_eq!(d.translation, [5.0, 6.0, 7.0, 1.0]);
        assert!(!d.flips);
        assert!(!d.has_scale);
        assert!(!d.has_skew);
        assert!((d.rotation.w - 1.0).abs() < 1e-5);
        assert_eq!(d.scale, [1.0, 1.0, 1.0, 0.0]);
    }

    #[test]
    fn decompose_uniform_scale() {
        let mut m = [0.0f32; 16];
        m[0] = 2.0;
        m[5] = 2.0;
        m[10] = 2.0;
        m[15] = 1.0;
        let d = decompose_transform(&m);
        assert!(d.has_scale);
        assert!((d.scale[0] - 2.0).abs() < 1e-4);
        assert!(!d.has_skew);
    }
