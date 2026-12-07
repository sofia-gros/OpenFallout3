//! Shared field-bag model: an object is a map of byte offset -> 32-bit word.
//! Floats are stored as their bit patterns; pointers/handles as opaque u32 ids.
use std::collections::BTreeMap;

#[derive(Default, Clone, Debug, PartialEq)]
pub struct Bag {
    pub w: BTreeMap<u32, u32>,
}

impl Bag {
    pub fn new() -> Self { Self::default() }
    pub fn u32_at(&self, off: u32) -> u32 { *self.w.get(&off).unwrap_or(&0) }
    pub fn set_u32(&mut self, off: u32, v: u32) { self.w.insert(off, v); }
    pub fn i32_at(&self, off: u32) -> i32 { self.u32_at(off) as i32 }
    pub fn set_i32(&mut self, off: u32, v: i32) { self.set_u32(off, v as u32); }
    pub fn f32_at(&self, off: u32) -> f32 { f32::from_bits(self.u32_at(off)) }
    pub fn set_f32(&mut self, off: u32, v: f32) { self.set_u32(off, v.to_bits()); }
    pub fn bool_at(&self, off: u32) -> bool { self.u32_at(off) != 0 }
    pub fn set_bool(&mut self, off: u32, v: bool) { self.set_u32(off, v as u32); }
    /// Byte-sized field stored in the low byte of its word slot.
    pub fn u8_at(&self, off: u32) -> u8 { self.u32_at(off) as u8 }
    pub fn set_u8(&mut self, off: u32, v: u8) {
        let cur = self.u32_at(off);
        self.set_u32(off, (cur & !0xff) | v as u32);
    }
}

/// A 3-component float vector (x, y, z), copied by value like the canon Vec.
#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
