//! Vec4 arithmetic exactly as the canon helper bodies spell it
//! (QVec4 in the 009c0630 block; Dot3 in the 009ddc20 block; setAdd4 in the 009d20a0 block).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vec4 { pub x: f32, pub y: f32, pub z: f32, pub w: f32 }
impl Vec4 {
    pub fn new(x: f32, y: f32, z: f32, w: f32) -> Self { Self { x, y, z, w } }
    /// canon addMul4: x += a.x * r (etc, all four lanes, in x,y,z,w order)
    pub fn add_mul4(&mut self, a: &Vec4, r: f32) { self.x += a.x * r; self.y += a.y * r; self.z += a.z * r; self.w += a.w * r; }
    /// canon addMul4s: x += r * a.x (scalar-first spelling)
    pub fn add_mul4s(&mut self, r: f32, a: &Vec4) { self.x += r * a.x; self.y += r * a.y; self.z += r * a.z; self.w += r * a.w; }
    /// canon setBroadcast: v = lane[i] of a; all four lanes = v
    pub fn set_broadcast(&mut self, a: &Vec4, i: usize) { let v = [a.x, a.y, a.z, a.w][i]; self.x = v; self.y = v; self.z = v; self.w = v; }
    /// canon getSimdAt: broadcast lane i, return its x
    pub fn get_simd_at(&self, i: usize) -> f32 { let mut t = Vec4::new(0.0, 0.0, 0.0, 0.0); t.set_broadcast(self, i); t.x }
    /// canon addMul4v: per-lane (&x)[i] += (&a.x)[i] * (&b.x)[i], i = 0..4 in order
    pub fn add_mul4v(&mut self, a: &Vec4, b: &Vec4) {
        let s = [self.x, self.y, self.z, self.w]; let av = [a.x, a.y, a.z, a.w]; let bv = [b.x, b.y, b.z, b.w];
        let mut o = [0.0f32; 4]; for i in 0..4 { o[i] = s[i] + av[i] * bv[i]; }
        self.x = o[0]; self.y = o[1]; self.z = o[2]; self.w = o[3];
    }
    /// canon negate3: x,y,z negated; w untouched
    pub fn negate3(&mut self) { self.x = -self.x; self.y = -self.y; self.z = -self.z; }
    /// canon setNeg3: x,y,z = -a.x,-a.y,-a.z; w = a.w
    pub fn set_neg3(&mut self, a: &Vec4) { self.x = -a.x; self.y = -a.y; self.z = -a.z; self.w = a.w; }
    /// canon Dot3 (009ddc20 block): y*other.y + x*other.x + z*other.z, in that evaluation order; w excluded
    pub fn dot3(&self, other: &Vec4) -> f32 { self.y * other.y + self.x * other.x + self.z * other.z }
    /// canon setAdd4 (009d20a0 block): lane-wise a + b, all four lanes
    pub fn set_add4(&mut self, a: &Vec4, b: &Vec4) { self.x = a.x + b.x; self.y = a.y + b.y; self.z = a.z + b.z; self.w = a.w + b.w; }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn add_mul4_literals() { let mut v = Vec4::new(1.0, 2.0, 3.0, 4.0); v.add_mul4(&Vec4::new(0.5, -1.0, 2.0, 0.25), 2.0); assert_eq!(v, Vec4::new(2.0, 0.0, 7.0, 4.5)); }
    #[test] fn broadcast_and_simd() { let mut v = Vec4::new(0.0, 0.0, 0.0, 0.0); v.set_broadcast(&Vec4::new(9.0, 8.0, 7.0, 6.0), 2); assert_eq!(v, Vec4::new(7.0, 7.0, 7.0, 7.0)); assert_eq!(Vec4::new(9.0, 8.0, 7.0, 6.0).get_simd_at(3), 6.0); }
    #[test] fn neg3_and_set_neg3() { let mut v = Vec4::new(1.0, -2.0, 3.0, 5.0); v.negate3(); assert_eq!(v, Vec4::new(-1.0, 2.0, -3.0, 5.0)); let mut w = Vec4::new(0.0, 0.0, 0.0, 0.0); w.set_neg3(&Vec4::new(1.0, 2.0, 3.0, 4.0)); assert_eq!(w, Vec4::new(-1.0, -2.0, -3.0, 4.0)); }
    #[test] fn dot3_excludes_w() { assert_eq!(Vec4::new(1.0, 2.0, 3.0, 100.0).dot3(&Vec4::new(4.0, 5.0, 6.0, 100.0)), 2.0 * 5.0 + 1.0 * 4.0 + 3.0 * 6.0); }
    #[test] fn add_mul4v_and_set_add4() { let mut v = Vec4::new(1.0, 1.0, 1.0, 1.0); v.add_mul4v(&Vec4::new(2.0, 3.0, 4.0, 5.0), &Vec4::new(10.0, 10.0, 10.0, 10.0)); assert_eq!(v, Vec4::new(21.0, 31.0, 41.0, 51.0)); let mut s = Vec4::new(0.0, 0.0, 0.0, 0.0); s.set_add4(&Vec4::new(1.0, 2.0, 3.0, 4.0), &Vec4::new(0.5, 0.5, 0.5, 0.5)); assert_eq!(s, Vec4::new(1.5, 2.5, 3.5, 4.5)); }
}
