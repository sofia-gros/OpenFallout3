//! Shared value types: a 3-component f32 vector and the distance
//! attenuation curve used by two of the ported functions.

/// Three f32 components, matching the canon point layout (x, y, z).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Vec3 { x, y, z }
    }
    /// Component-wise subtraction (canon subtract helper).
    pub fn sub(self, r: Vec3) -> Vec3 {
        Vec3::new(self.x - r.x, self.y - r.y, self.z - r.z)
    }
    /// Component-wise addition (canon add helper).
    pub fn add(self, r: Vec3) -> Vec3 {
        Vec3::new(self.x + r.x, self.y + r.y, self.z + r.z)
    }
    /// Scalar multiply (canon scale helper).
    pub fn scale(self, s: f32) -> Vec3 {
        Vec3::new(s * self.x, s * self.y, s * self.z)
    }
    /// Dot product in f32 (canon dot helper).
    pub fn dot(self, r: Vec3) -> f32 {
        self.x * r.x + self.y * r.y + self.z * r.z
    }
    /// Length: the canon helper computes sqrt in f64 and truncates to f32.
    pub fn length(self) -> f32 {
        (self.dot(self) as f64).sqrt() as f32
    }
}

/// Outcome of the shared attenuation curve.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Atten {
    /// Distance at or beyond the maximum (caller takes its 10000 path).
    Max,
    /// Interpolated (or zero) band value.
    Value(u16),
}

/// The four-segment attenuation curve shared by the two position-driven
/// updaters. Thresholds lo/mid/hi and band values v[0..5] correspond to
/// canon fields 0x20c, 0x20e, 0x210, 0x212, 0x214. The branch chain and
/// its strict/non-strict comparisons follow the canon order exactly.
/// Interpolation: band differences are formed in i32, converted to f32,
/// the ratio is an f32 division, and the final cast truncates.
pub fn attenuation(distance: f32, max: f32, min: f32, lo: f32, mid: f32, hi: f32, v: [u16; 5]) -> Atten {
    if distance >= max {
        Atten::Max
    } else if distance > hi && max - hi > 0.0 {
        Atten::Value((v[3] as f32 + (v[4] as i32 - v[3] as i32) as f32 * ((distance - hi) / (max - hi))) as u16)
    } else if distance > mid && hi - mid > 0.0 {
        Atten::Value((v[2] as f32 + (v[3] as i32 - v[2] as i32) as f32 * ((distance - mid) / (hi - mid))) as u16)
    } else if distance > lo && mid - lo > 0.0 {
        Atten::Value((v[1] as f32 + (v[2] as i32 - v[1] as i32) as f32 * ((distance - lo) / (mid - lo))) as u16)
    } else if distance > min && lo - min > 0.0 {
        Atten::Value((v[0] as f32 + (v[1] as i32 - v[0] as i32) as f32 * ((distance - min) / (lo - min))) as u16)
    } else {
        Atten::Value(0)
    }
}

/// Ordered record of seam calls, for trace assertions in tests.
#[derive(Clone, Debug, Default)]
pub struct SeamLog(pub Vec<String>);

impl SeamLog {
    pub fn push(&mut self, entry: String) {
        self.0.push(entry);
    }
    pub fn count(&self, prefix: &str) -> usize {
        self.0.iter().filter(|e| e.starts_with(prefix)).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Precondition: thresholds derived with fractions 0.25/0.5/0.75 from
    // max=100, min=0 (see MAPPING self-check table).
    #[test]
    fn curve_table() {
        let v = [0u16, 100, 200, 300, 400];
        let f = |d: f32| attenuation(d, 100.0, 0.0, 25.0, 50.0, 75.0, v);
        assert_eq!(f(100.0), Atten::Max);
        assert_eq!(f(101.0), Atten::Max);
        assert_eq!(f(87.5), Atten::Value(350));
        assert_eq!(f(75.0), Atten::Value(300));
        assert_eq!(f(62.5), Atten::Value(250));
        assert_eq!(f(50.0), Atten::Value(200));
        assert_eq!(f(37.5), Atten::Value(150));
        assert_eq!(f(25.0), Atten::Value(100));
        assert_eq!(f(12.5), Atten::Value(50));
        assert_eq!(f(0.0), Atten::Value(0));
    }

    // Precondition: degenerate thresholds (max==hi) must fall through to
    // the next segment instead of dividing by a non-positive span.
    #[test]
    fn curve_degenerate_span_falls_through() {
        let v = [0u16, 100, 200, 300, 400];
        // hi == max: segment 2 is skipped (max-hi = 0); segment 3:
        // 200 + (300-200) * ((90-50)/(100-50)) = 200 + 100*0.8 = 280.
        assert_eq!(attenuation(90.0, 100.0, 0.0, 25.0, 50.0, 100.0, v), Atten::Value(280));
    }

    #[test]
    fn vec_length_uses_f64_sqrt() {
        assert_eq!(Vec3::new(3.0, 4.0, 0.0).length(), 5.0);
        assert_eq!(Vec3::new(0.0, 0.0, 0.0).length(), 0.0);
    }
}
