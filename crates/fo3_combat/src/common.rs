// Shared value types for the B1-23 draft modules (evidence: canon staging file bodies).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct P3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
impl P3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
    pub fn sub(self, o: P3) -> P3 {
        P3::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }
    pub fn add(self, o: P3) -> P3 {
        P3::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }
    pub fn scale(self, s: f32) -> P3 {
        P3::new(self.x * s, self.y * s, self.z * s)
    }
    pub fn sqr_len(self) -> f32 {
        self.x * self.x + self.y * self.y + self.z * self.z
    }
    pub fn len(self) -> f32 {
        self.sqr_len().sqrt()
    }
    // Canon unitise: normalise in place, return original length; below 1e-6 left unchanged.
    pub fn unitise(&mut self) -> f32 {
        let len = self.len();
        if len > 1e-6 {
            let inv = 1.0 / len;
            self.x *= inv;
            self.y *= inv;
            self.z *= inv;
        }
        len
    }
}
