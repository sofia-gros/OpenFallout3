// GJK-style simplex step of the convex distance solver (canon VA 0x00a7e7f0).
// Trace-faithful port: stage dispatch on simplex size, support calls are named seams.

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Vec4 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

impl Vec4 {
    pub fn set_sub(&mut self, a: &Vec4, b: &Vec4) {
        self.x = a.x - b.x;
        self.y = a.y - b.y;
        self.z = a.z - b.z;
        self.w = a.w - b.w;
    }
    pub fn set_cross(&mut self, a: &Vec4, b: &Vec4) {
        self.x = a.y * b.z - a.z * b.y;
        self.y = a.z * b.x - a.x * b.z;
        self.z = a.x * b.y - a.y * b.x;
        self.w = 0.0;
    }
    pub fn set_mul(&mut self, a: &Vec4, f: f32) {
        self.x = a.x * f;
        self.y = a.y * f;
        self.z = a.z * f;
        self.w = a.w * f;
    }
    pub fn add_mul(&mut self, a: &Vec4, f: f32) {
        self.x = a.x * f + self.x;
        self.y = a.y * f + self.y;
        self.z = a.z * f + self.z;
        self.w = a.w * f + self.w;
    }
    pub fn set_neg(&mut self, a: &Vec4) {
        self.x = -a.x;
        self.y = -a.y;
        self.z = -a.z;
        self.w = -a.w;
    }
    pub fn dot(&self, a: &Vec4) -> f32 {
        (self.x * a.x + self.y * a.y) + self.z * a.z
    }
    pub fn length2(&self) -> f32 {
        (self.x * self.x + self.y * self.y) + self.z * self.z
    }
    pub fn set_interpolate(&mut self, a: &Vec4, b: &Vec4, t: f32) {
        let s = 1.0f32 - t;
        self.x = s * a.x + t * b.x;
        self.y = s * a.y + t * b.y;
        self.z = s * a.z + t * b.z;
        self.w = s * a.w + t * b.w;
    }
    pub fn get(&self, i: i32) -> f32 {
        match i {
            0 => self.x,
            1 => self.y,
            2 => self.z,
            _ => self.w,
        }
    }
    pub fn set(&mut self, i: i32, v: f32) {
        match i {
            0 => self.x = v,
            1 => self.y = v,
            2 => self.z = v,
            _ => self.w = v,
        }
    }
    pub fn normalize_direct(&mut self) {
        let r = inverse_root(self.length2());
        self.x *= r;
        self.y *= r;
        self.z *= r;
        self.w *= r;
    }
    pub fn normalize(&mut self) {
        let l2 = self.length2();
        let r = inverse_root(l2);
        self.x *= r;
        self.y *= r;
        self.z *= r;
        self.w *= r;
    }
}

pub fn inverse_root(r: f32) -> f32 {
    if r != 0.0 {
        1.0f32 / r.sqrt()
    } else {
        0.0
    }
}

/// Picks the two smallest-|component| axes and builds a perpendicular:
/// perp[other] = edge[sel]; perp[sel] = -edge[other]; all else zero.
pub fn perpendicular(edge: &Vec4, perp: &mut Vec4) {
    let mut idx: i32 = 0;
    let mut other: i32 = 1;
    let mut sel: i32 = 2;
    let mut a0 = edge.x.abs();
    let a1 = edge.y.abs();
    let a2 = edge.z.abs();
    if a1 < a0 {
        other = 0;
        idx = 1;
        a0 = a1;
    }
    if a2 < a0 {
        sel = idx;
        idx = 2;
    }
    let _ = idx;
    perp.x = 0.0;
    perp.y = 0.0;
    perp.z = 0.0;
    perp.w = 0.0;
    let s = edge.get(sel);
    let o = edge.get(other);
    perp.set(other, s);
    perp.set(sel, -o);
}

