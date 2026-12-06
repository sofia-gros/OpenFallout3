// Draft crate for the 200-499 line band of the aa0000 block, category B retry wave B1-6d.
// Placement target: fo3_gamebryo_core (see PLACEMENT.md in the scratch root).
pub mod m01;
pub mod m02;
pub mod m03;
pub mod m04;
pub mod m05;

/// Three-component float point, matching the canon point arithmetic used by
/// several bodies in this band (component-wise add/sub, scalar scale, cross).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pt {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Pt {
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Pt { x, y, z }
    }
    /// Canon difference helper: self minus other, component by component.
    pub fn sub(self, o: Pt) -> Pt {
        Pt::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }
    /// Canon sum helper as written in the bodies: other plus self per component.
    pub fn add(self, o: Pt) -> Pt {
        Pt::new(o.x + self.x, o.y + self.y, o.z + self.z)
    }
    pub fn scale(self, s: f32) -> Pt {
        Pt::new(s * self.x, s * self.y, s * self.z)
    }
    /// Canon cross product helper.
    pub fn cross(self, o: Pt) -> Pt {
        Pt::new(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }
    /// In-place normalize helper: length via sqrt of the squared sum as f64;
    /// above 1e-6 scale by the reciprocal, otherwise zero all components.
    pub fn normalize_in_place(&mut self) {
        let n = (self.x * self.x + self.y * self.y + self.z * self.z).sqrt();
        if n > 1e-6 {
            let r = 1.0 / n;
            self.x *= r;
            self.y *= r;
            self.z *= r;
        } else {
            self.x = 0.0;
            self.y = 0.0;
            self.z = 0.0;
        }
    }
    /// Length-returning normalize: squared sum, sqrt as f64 cast to f32;
    /// if the magnitude exceeds the threshold seam, scale by its reciprocal,
    /// otherwise zero the vector and report zero.
    pub fn normalize_return_len(&mut self, threshold: f32) -> f32 {
        let squared = self.x * self.x + self.y * self.y + self.z * self.z;
        let mut magnitude = (squared as f64).sqrt() as f32;
        if magnitude > threshold {
            let inverse = 1.0 / magnitude;
            self.x *= inverse;
            self.y *= inverse;
            self.z *= inverse;
        } else {
            self.x = 0.0;
            self.y = 0.0;
            self.z = 0.0;
            magnitude = 0.0;
        }
        magnitude
    }
}
