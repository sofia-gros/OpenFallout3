//! Draft modules for the 100-199 line band (addresses in MAPPING.md).
//! Unidentified callees and constants are seam parameters; no values are invented.
pub mod m01;
pub mod m02;
pub mod m03;
pub mod m04;
pub mod m05;
pub mod m06;
pub type P3 = [f32; 3];
pub fn add(a: P3, b: P3) -> P3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
pub fn sub(a: P3, b: P3) -> P3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
pub fn mul(a: P3, s: f32) -> P3 { [a[0] * s, a[1] * s, a[2] * s] }
pub fn dot(a: P3, b: P3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
pub fn sqr(a: P3) -> f32 { dot(a, a) }
pub fn plen(a: P3) -> f32 { sqr(a).sqrt() }
pub fn cross(a: P3, b: P3) -> P3 { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
pub fn swap32(v: u32) -> u32 { v.swap_bytes() }
pub fn swap16(v: u16) -> u16 { v.swap_bytes() }
