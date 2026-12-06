//! Havok 系の数学述語・変換（台帳 G023 のトレースに一致する計算順序で実装）。
use crate::b095_common::*;

/// VA 008d27c0: 単位長述語。有効フラグが立たなければ false、
/// 立てば s=(y*y + x*x) + z*z、d=s-1.0、|d| < eps を out に書く。
pub fn f_008d27c0<'a>(v: &V4, valid: bool, eps: f32, out: &'a mut bool) -> &'a mut bool {
    if valid {
        let s = (v.y * v.y + v.x * v.x) + v.z * v.z;
        let d = s - 1.0;
        *out = d.abs() < eps;
    } else {
        *out = false;
    }
    out
}

/// VA 008d2850: 四元数の単位長述語。有効なら |lengthSquared4 - 1.0| < epsilon。
pub fn f_008d2850(q: &V4, valid: bool, epsilon: f32) -> bool {
    if valid {
        let length = q.length_squared4();
        let error = (length - 1.0f32).abs();
        return error < epsilon;
    }
    false
}

/// VA 008d28e0: 変換で点を写す（列基底×v＋平行移動、w=0）。
pub fn f_008d28e0(t: &Transform, v: &V4) -> V4 {
    V4::new(
        t.col0.x * v.x + t.col1.x * v.y + t.col2.x * v.z + t.translation.x,
        t.col0.y * v.x + t.col1.y * v.y + t.col2.y * v.z + t.translation.y,
        t.col0.z * v.x + t.col1.z * v.y + t.col2.z * v.z + t.translation.z,
        0.0,
    )
}

/// VA 008d2970: 逆変換で点を写す（平行移動を引き、転置基底を掛ける、w=0）。
pub fn f_008d2970(t: &Transform, v: &V4) -> V4 {
    let dx = v.x - t.translation.x;
    let dy = v.y - t.translation.y;
    let dz = v.z - t.translation.z;
    V4::new(
        t.col0.x * dx + t.col0.y * dy + t.col0.z * dz,
        t.col1.x * dx + t.col1.y * dy + t.col1.z * dz,
        t.col2.x * dx + t.col2.y * dy + t.col2.z * dz,
        0.0,
    )
}

/// VA 008d2a00: 回転行列で方向を写す（3x3 列基底、w=0）。
pub fn f_008d2a00(m: &M3, v: &V4) -> V4 {
    V4::new(
        m.c0.x * v.x + m.c1.x * v.y + m.c2.x * v.z,
        m.c0.y * v.x + m.c1.y * v.y + m.c2.y * v.z,
        m.c0.z * v.x + m.c1.z * v.y + m.c2.z * v.z,
        0.0,
    )
}

/// VA 008d2a80: 行基底行列で方向を写す（w=0）。
/// トレースは source の y を in.y 経由で読む順序を保つ。
pub fn f_008d2a80(m: &MatRows, source: &V4) -> V4 {
    let first = source.x;
    let in_y = source.y;
    let third = source.z;
    V4::new(
        m.rows[0][0] * first + m.rows[1][0] * in_y + m.rows[2][0] * third,
        m.rows[0][1] * first + m.rows[1][1] * in_y + m.rows[2][1] * third,
        m.rows[0][2] * first + m.rows[1][2] * in_y + m.rows[2][2] * third,
        0.0,
    )
}

/// 逆回転方向（トレース setRotatedInverseDir）:
/// qreal=q.w、q2minus1=qreal*qreal-0.5、ret=q2minus1*dir + imagDot*imag + qreal*(dir×imag)、最後に ret+ret。
pub fn set_rotated_inverse_dir(q: &V4, dir: &V4) -> V4 {
    let qreal = q.w;
    let q2minus1 = qreal * qreal - 0.5;
    let imag = V4::new(q.x, q.y, q.z, 0.0);
    let mut ret = V4::new(dir.x * q2minus1, dir.y * q2minus1, dir.z * q2minus1, dir.w * q2minus1);
    let imag_dot_dir = imag.dot3(dir);
    ret.x += imag_dot_dir * imag.x;
    ret.y += imag_dot_dir * imag.y;
    ret.z += imag_dot_dir * imag.z;
    ret.w += imag_dot_dir * imag.w;
    let imag_cross_dir = dir.cross(&imag);
    ret.x += qreal * imag_cross_dir.x;
    ret.y += qreal * imag_cross_dir.y;
    ret.z += qreal * imag_cross_dir.z;
    ret.w += qreal * imag_cross_dir.w;
    V4::new(ret.x + ret.x, ret.y + ret.y, ret.z + ret.z, ret.w + ret.w)
}

/// QS 変換（回転四元数・平行移動・スケール）。
#[derive(Clone, Copy, Debug, Default)]
pub struct QsTransform {
    pub rotation: V4,
    pub translation: V4,
    pub scale: V4,
}

/// VA 008d2ca0: QS 変換の逆変換で点を写す。
/// 平行移動を引き、逆回転し、逆スケール (1/s0, 1/s1, 1/s2, 0) を掛ける。
pub fn f_008d2ca0(a: &QsTransform, b: &V4) -> V4 {
    let mut temp = *b;
    temp.x -= a.translation.x;
    temp.y -= a.translation.y;
    temp.z -= a.translation.z;
    temp.w -= a.translation.w;
    let mut r = set_rotated_inverse_dir(&a.rotation, &temp);
    r.x *= 1.0 / a.scale.x;
    r.y *= 1.0 / a.scale.y;
    r.z *= 1.0 / a.scale.z;
    r.w *= 0.0;
    r
}

/// VA 008d9cd0: 行列の近似一致。3行それぞれを Vec として許容誤差比較し、
/// 1行でも違えば false。
pub fn f_008d9cd0(a: &[V4; 3], b: &[V4; 3], tolerance: f32, vec_near: impl Fn(&V4, &V4, f32) -> bool) -> bool {
    for i in 0..3 {
        if !vec_near(&a[i], &b[i], tolerance) {
            return false;
        }
    }
    true
}

/// VA 008db610: 四元数の逆積。temp = cross(b,a) - a.w*b + b.w*a、w = dot4(a,b)。
pub fn f_008db610(a: &V4, b: &V4) -> V4 {
    let mut t = b.cross(a);
    t.x -= a.w * b.x;
    t.y -= a.w * b.y;
    t.z -= a.w * b.z;
    t.w -= a.w * b.w;
    t.x += b.w * a.x;
    t.y += b.w * a.y;
    t.z += b.w * a.z;
    t.w += b.w * a.w;
    t.w = a.dot4(b);
    t
}

/// VA 008db720: 四元数積の変種。cross(second,first) + first.w*second - second.w*first、w = dot4。
pub fn f_008db720(first: &V4, second: &V4) -> V4 {
    let mut r = second.cross(first);
    r.x += first.w * second.x;
    r.y += first.w * second.y;
    r.z += first.w * second.z;
    r.w += first.w * second.w;
    r.x -= second.w * first.x;
    r.y -= second.w * first.y;
    r.z -= second.w * first.z;
    r.w -= second.w * first.w;
    r.w = first.dot4(second);
    r
}

/// VA 008db880: 平面の正規化。コピーし、3成分長の逆数（0 のとき 0）で割り、
/// w < 0 なら全成分を反転する。
pub fn f_008db880(p: &V4) -> V4 {
    let mut out = *p;
    let n = out.length_squared3();
    let inverse = if n != 0.0 { 1.0 / n.sqrt() } else { 0.0 };
    out.x *= inverse;
    out.y *= inverse;
    out.z *= inverse;
    out.w *= inverse;
    if out.w < 0.0 {
        out.x = -out.x;
        out.y = -out.y;
        out.z = -out.z;
        out.w = -out.w;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unit_pred() {
        let mut o = true;
        f_008d27c0(&V4::new(1.0, 0.0, 0.0, 9.0), true, 0.01, &mut o);
        assert!(!o == false);
        assert!(o);
        f_008d27c0(&V4::new(2.0, 0.0, 0.0, 0.0), true, 0.01, &mut o);
        assert!(!o);
        f_008d27c0(&V4::new(1.0, 0.0, 0.0, 0.0), false, 0.01, &mut o);
        assert!(!o);
    }
    #[test]
    fn quat_pred() {
        assert!(f_008d2850(&V4::new(0.0, 0.0, 0.0, 1.0), true, 0.001));
        assert!(!f_008d2850(&V4::new(0.0, 0.0, 0.0, 2.0), true, 0.001));
        assert!(!f_008d2850(&V4::new(0.0, 0.0, 0.0, 1.0), false, 0.001));
    }
    #[test]
    fn transform_roundtrip() {
        let t = Transform { col0: V4::new(1.0, 0.0, 0.0, 0.0), col1: V4::new(0.0, 1.0, 0.0, 0.0), col2: V4::new(0.0, 0.0, 1.0, 0.0), translation: V4::new(10.0, 20.0, 30.0, 7.0) };
        let p = f_008d28e0(&t, &V4::new(1.0, 2.0, 3.0, 5.0));
        assert_eq!(p, V4::new(11.0, 22.0, 33.0, 0.0));
        let q = f_008d2970(&t, &p);
        assert_eq!(q, V4::new(1.0, 2.0, 3.0, 0.0));
    }
    #[test]
    fn rot_dir() {
        let m = M3 { c0: V4::new(0.0, 1.0, 0.0, 0.0), c1: V4::new(-1.0, 0.0, 0.0, 0.0), c2: V4::new(0.0, 0.0, 1.0, 0.0) };
        assert_eq!(f_008d2a00(&m, &V4::new(1.0, 0.0, 0.0, 3.0)), V4::new(0.0, 1.0, 0.0, 0.0));
    }
    #[test]
    fn rows_dir() {
        let mut mr = MatRows::default();
        mr.rows[0] = [1.0, 0.0, 0.0, 0.0];
        mr.rows[1] = [0.0, 1.0, 0.0, 0.0];
        mr.rows[2] = [0.0, 0.0, 1.0, 0.0];
        assert_eq!(f_008d2a80(&mr, &V4::new(4.0, 5.0, 6.0, 7.0)), V4::new(4.0, 5.0, 6.0, 0.0));
    }
    #[test]
    fn qs_identity() {
        let qs = QsTransform { rotation: V4::new(0.0, 0.0, 0.0, 1.0), translation: ZERO4, scale: V4::new(1.0, 1.0, 1.0, 0.0) };
        let r = f_008d2ca0(&qs, &V4::new(3.0, 4.0, 5.0, 9.0));
        assert_eq!(r, V4::new(3.0, 4.0, 5.0, 0.0));
    }
    #[test]
    fn mat_near() {
        let a = [V4::new(1.0, 0.0, 0.0, 0.0), V4::new(0.0, 1.0, 0.0, 0.0), V4::new(0.0, 0.0, 1.0, 0.0)];
        let near = |x: &V4, y: &V4, t: f32| (x.x - y.x).abs() <= t && (x.y - y.y).abs() <= t && (x.z - y.z).abs() <= t;
        assert!(f_008d9cd0(&a, &a, 0.001, near));
        let mut b = a;
        b[2].z = 5.0;
        assert!(!f_008d9cd0(&a, &b, 0.001, near));
    }
    #[test]
    fn quat_products() {
        // 恒等四元数同士: cross=0、w=dot=1
        let e = V4::new(0.0, 0.0, 0.0, 1.0);
        assert_eq!(f_008db610(&e, &e), V4::new(0.0, 0.0, 0.0, 1.0));
        assert_eq!(f_008db720(&e, &e), V4::new(0.0, 0.0, 0.0, 1.0));
        let a = V4::new(1.0, 0.0, 0.0, 0.0);
        let b = V4::new(0.0, 1.0, 0.0, 0.0);
        // cross(b,a) = (0*0-0*0, 0*1-0*0... ) 計算: b×a = (b.y*a.z-b.z*a.y, b.z*a.x-b.x*a.z, b.x*a.y-b.y*a.x) = (0,0,-1); w=0
        assert_eq!(f_008db610(&a, &b), V4::new(0.0, 0.0, -1.0, 0.0));
    }
    #[test]
    fn plane_norm() {
        let r = f_008db880(&V4::new(0.0, 0.0, 2.0, -4.0));
        assert_eq!(r, V4::new(0.0, 0.0, -1.0, 2.0));
        let z = f_008db880(&V4::new(0.0, 0.0, 0.0, 5.0));
        assert_eq!(z, V4::new(0.0, 0.0, 0.0, 0.0));
    }
}
