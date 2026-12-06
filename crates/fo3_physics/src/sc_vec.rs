// Vector / transform primitives for the sphere-capsule agent at 0x009c9120.
// Trace-faithful: sub4 and add-mul operate on all 4 components; lengths and
// dots use xyz only; normalize scales all 4 components by the xyz
// length-inverse (0 when the xyz length squared is 0).

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Vec4 { pub x: f32, pub y: f32, pub z: f32, pub w: f32 }

impl Vec4 {
    pub fn new(x: f32, y: f32, z: f32, w: f32) -> Self { Vec4 { x, y, z, w } }
    pub fn get(&self, i: usize) -> f32 { [self.x, self.y, self.z, self.w][i] }
    pub fn set(&mut self, i: usize, v: f32) {
        match i { 0 => self.x = v, 1 => self.y = v, 2 => self.z = v, _ => self.w = v }
    }
    pub fn sub4(&self, b: &Vec4) -> Vec4 {
        Vec4::new(self.x - b.x, self.y - b.y, self.z - b.z, self.w - b.w)
    }
    pub fn dot3(&self, b: &Vec4) -> f32 { self.x * b.x + self.y * b.y + self.z * b.z }
    pub fn length_squared3(&self) -> f32 { self.dot3(self) }
    pub fn length_inverse3(&self) -> f32 {
        let l2 = self.x * self.x + self.y * self.y + self.z * self.z;
        if l2 != 0.0 { 1.0 / l2.sqrt() } else { 0.0 }
    }
    pub fn normalize3(&mut self) {
        let s = self.length_inverse3();
        self.x *= s; self.y *= s; self.z *= s; self.w *= s;
    }
    pub fn add_mul4(&self, b: &Vec4, r: f32) -> Vec4 {
        Vec4::new(self.x + r * b.x, self.y + r * b.y, self.z + r * b.z, self.w + r * b.w)
    }
}

// Rotation columns plus translation; a transformed point reads
// out(r) = col0(r)*vx + col1(r)*vy + col2(r)*vz + translation(r), w = 0.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Transform { pub cols: [Vec4; 3], pub translation: Vec4 }

pub fn transform_point(t: &Transform, v: &Vec4) -> Vec4 {
    Vec4::new(
        t.cols[0].x * v.x + t.cols[1].x * v.y + t.cols[2].x * v.z + t.translation.x,
        t.cols[0].y * v.x + t.cols[1].y * v.y + t.cols[2].y * v.z + t.translation.y,
        t.cols[0].z * v.x + t.cols[1].z * v.y + t.cols[2].z * v.z + t.translation.z,
        0.0,
    )
}

// Canon loop runs i = num-1 down to 0 over a copied transform.
pub fn transform_points(t: &Transform, ins: &[Vec4], outs: &mut [Vec4]) {
    let copy = *t;
    let mut i = ins.len() as i32 - 1;
    loop {
        outs[i as usize] = transform_point(&copy, &ins[i as usize]);
        i -= 1;
        if i < 0 { break; }
    }
}

// Perpendicular of a vector: pick the two non-smallest xyz axes.
// min/ok1/ok2 trace exactly as canon (strict < comparisons only).
pub fn perpendicular(v: &Vec4) -> Vec4 {
    let mut min = 0usize;
    let mut ok1 = 1usize;
    let mut ok2 = 2usize;
    let mut a0 = v.x.abs();
    let a1 = v.y.abs();
    let a2 = v.z.abs();
    if a1 < a0 { ok1 = 0; min = 1; a0 = a1; }
    if a2 < a0 { ok2 = min; min = 2; }
    let _ = min;
    let mut out = Vec4::default();
    out.set(ok1, v.get(ok2));
    out.set(ok2, -v.get(ok1));
    out
}
