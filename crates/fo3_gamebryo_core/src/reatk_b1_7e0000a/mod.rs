//! Scratch draft crate for f3blk_007e0000_o2.cpp category-B band
//! 200-499 body lines (lane B1-11A). Trace-faithful drafts; unidentified
//! callees/globals are named seams, never invented values.

/// Byte stream seam shared by serializer drafts (same shape as parent lane).
#[derive(Default)]
pub struct Stream {
    pub data: Vec<u8>,
    pub pos: usize,
    pub sizes: Vec<usize>,
}
impl Stream {
    pub fn new(data: Vec<u8>) -> Self { Stream { data, pos: 0, sizes: Vec::new() } }
    pub fn read(&mut self, size: usize) -> u64 {
        self.sizes.push(size);
        let mut v: u64 = 0;
        for i in 0..size.min(8) {
            let b = if self.pos + i < self.data.len() { self.data[self.pos + i] } else { 0 };
            v |= (b as u64) << (8 * i);
        }
        self.pos += size;
        v
    }
    pub fn write(&mut self, value: u64, size: usize) {
        self.sizes.push(size);
        for i in 0..size { self.data.push((value >> (8 * i)) as u8); }
    }
}

/// 3-float point/vector used across the pathing drafts.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Pt { pub x: f32, pub y: f32, pub z: f32 }
impl Pt {
    pub fn new(x: f32, y: f32, z: f32) -> Self { Pt { x, y, z } }
    pub fn sub(self, o: Pt) -> Pt { Pt::new(self.x - o.x, self.y - o.y, self.z - o.z) }
    pub fn dot(self, o: Pt) -> f32 { self.x * o.x + self.y * o.y + self.z * o.z }
    pub fn len(self) -> f32 { (self.x * self.x + self.y * self.y + self.z * self.z).sqrt() }
}

pub mod m01;
pub mod m02;
pub mod m03;
pub mod m04;
pub mod m05;
pub mod m06;
pub mod m07;
pub mod m08;
pub mod m09;
pub mod m10;
pub mod m11;
pub mod m12;
