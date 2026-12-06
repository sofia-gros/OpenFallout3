// Shared four-component float vector / quaternion / transform helpers.
// Component order and arithmetic order follow the canon bodies exactly.

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec4 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

impl Vec4 {
    pub fn new(x: f32, y: f32, z: f32, w: f32) -> Self {
        Vec4 { x, y, z, w }
    }
    pub fn add4(&self, a: &Vec4) -> Vec4 {
        Vec4::new(self.x + a.x, self.y + a.y, self.z + a.z, self.w + a.w)
    }
    pub fn sub4(&self, a: &Vec4) -> Vec4 {
        Vec4::new(self.x - a.x, self.y - a.y, self.z - a.z, self.w - a.w)
    }
    pub fn mul4_scalar(&self, r: f32) -> Vec4 {
        Vec4::new(r * self.x, r * self.y, r * self.z, r * self.w)
    }
    pub fn mul4(&self, a: &Vec4) -> Vec4 {
        Vec4::new(self.x * a.x, self.y * a.y, self.z * a.z, self.w * a.w)
    }
    pub fn add_mul4(&self, r: f32, a: &Vec4) -> Vec4 {
        Vec4::new(
            self.x + r * a.x,
            self.y + r * a.y,
            self.z + r * a.z,
            self.w + r * a.w,
        )
    }
    pub fn neg4(&self) -> Vec4 {
        Vec4::new(-self.x, -self.y, -self.z, -self.w)
    }
    pub fn neg3(&self) -> Vec4 {
        Vec4::new(-self.x, -self.y, -self.z, self.w)
    }
    pub fn dot3(&self, a: &Vec4) -> f32 {
        self.x * a.x + (self.y * a.y) + self.z * a.z
    }
    // w of the result is 0
    pub fn cross(&self, v2: &Vec4) -> Vec4 {
        Vec4::new(
            self.y * v2.z - self.z * v2.y,
            self.z * v2.x - self.x * v2.z,
            self.x * v2.y - self.y * v2.x,
            0.0,
        )
    }
    pub fn length_squared3(&self) -> f32 {
        self.x * self.x + self.y * self.y + self.z * self.z
    }
    pub fn length3(&self) -> f32 {
        self.length_squared3().sqrt()
    }
    pub fn length_inverse3(&self) -> f32 {
        let l2 = self.length_squared3();
        if l2 != 0.0 {
            1.0 / l2.sqrt()
        } else {
            0.0
        }
    }
    // scales all four components by the 3-length inverse (canon behaviour)
    pub fn normalize3(&self) -> Vec4 {
        self.mul4_scalar(self.length_inverse3())
    }
    // direction rotated by quat: ret built then doubled via add4(ret, ret)
    pub fn rotated_dir(&self, quat: &Quat) -> Vec4 {
        let qreal = quat.vec.w;
        let q2minus1 = qreal * qreal - 0.5f32;
        let mut ret = self.mul4_scalar(q2minus1);
        let imag_dot_dir = quat.vec.dot3(self);
        ret = ret.add_mul4(imag_dot_dir, &quat.vec);
        let imag_cross_dir = quat.vec.cross(self);
        ret = ret.add_mul4(qreal, &imag_cross_dir);
        ret.add4(&ret)
    }
    // direction rotated by the inverse of quat: cross argument order swapped
    pub fn rotated_inverse_dir(&self, quat: &Quat) -> Vec4 {
        let qreal = quat.vec.w;
        let q2minus1 = qreal * qreal - 0.5f32;
        let mut ret = self.mul4_scalar(q2minus1);
        let imag_dot_dir = quat.vec.dot3(self);
        ret = ret.add_mul4(imag_dot_dir, &quat.vec);
        let imag_cross_dir = self.cross(&quat.vec);
        ret = ret.add_mul4(qreal, &imag_cross_dir);
        ret.add4(&ret)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Quat {
    pub vec: Vec4,
}

impl Quat {
    pub fn new(x: f32, y: f32, z: f32, w: f32) -> Self {
        Quat { vec: Vec4::new(x, y, z, w) }
    }
    pub fn real(&self) -> f32 {
        self.vec.w
    }
    pub fn inverse_of(q: &Quat) -> Quat {
        Quat { vec: q.vec.neg3() }
    }
    // this = q0 * q1 (canon helper at 0x008d3290)
    pub fn mul_of(q0: &Quat, q1: &Quat) -> Quat {
        let mut vec = q0.vec.cross(&q1.vec);
        vec = vec.add_mul4(q0.real(), &q1.vec);
        vec = vec.add_mul4(q1.real(), &q0.vec);
        let w = q0.real() * q1.real() - q0.vec.dot3(&q1.vec);
        vec.w = w;
        Quat { vec }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct QsTransform {
    pub translation: Vec4,
    pub rotation: Quat,
    pub scale: Vec4,
}

impl QsTransform {
    pub fn inverse_of(t: &QsTransform) -> QsTransform {
        let translation = t.translation.rotated_inverse_dir(&t.rotation).neg4();
        let rotation = Quat::inverse_of(&t.rotation);
        let scale = Vec4::new(
            1.0 / t.scale.x,
            1.0 / t.scale.y,
            1.0 / t.scale.z,
            0.0,
        );
        QsTransform { translation, rotation, scale }
    }
    // this = t1 * t2
    pub fn mul_of(t1: &QsTransform, t2: &QsTransform) -> QsTransform {
        let extra = t2.translation.rotated_dir(&t1.rotation);
        QsTransform {
            translation: t1.translation.add4(&extra),
            rotation: Quat::mul_of(&t1.rotation, &t2.rotation),
            scale: t1.scale.mul4(&t2.scale),
        }
    }
    // this = t1^-1 * t2
    pub fn mul_inverse_mul(t1: &QsTransform, t2: &QsTransform) -> QsTransform {
        let h = QsTransform::inverse_of(t1);
        QsTransform::mul_of(&h, t2)
    }
}
