//! Shared object model for the B109 drafts.
//!
//! Canon objects are modelled as flat byte blocks so that field offsets in
//! the ledger traces map one-to-one onto accesses here. Pointer-sized fields
//! hold opaque handles (`usize`); a handle of 0 is the null pointer.

/// Flat byte block standing in for a canon object.
#[derive(Clone, Debug, Default)]
pub struct Mem {
    pub b: Vec<u8>,
}

impl Mem {
    pub fn new(size: usize) -> Self {
        Mem { b: vec![0u8; size] }
    }
    pub fn from_bytes(b: Vec<u8>) -> Self {
        Mem { b }
    }
    pub fn u8_at(&self, off: usize) -> u8 {
        self.b[off]
    }
    pub fn set_u8(&mut self, off: usize, v: u8) {
        self.b[off] = v;
    }
    pub fn u16_at(&self, off: usize) -> u16 {
        u16::from_le_bytes([self.b[off], self.b[off + 1]])
    }
    pub fn set_u16(&mut self, off: usize, v: u16) {
        self.b[off..off + 2].copy_from_slice(&v.to_le_bytes());
    }
    pub fn i32_at(&self, off: usize) -> i32 {
        i32::from_le_bytes([self.b[off], self.b[off + 1], self.b[off + 2], self.b[off + 3]])
    }
    pub fn set_i32(&mut self, off: usize, v: i32) {
        self.b[off..off + 4].copy_from_slice(&v.to_le_bytes());
    }
    pub fn u32_at(&self, off: usize) -> u32 {
        self.i32_at(off) as u32
    }
    pub fn set_u32(&mut self, off: usize, v: u32) {
        self.set_i32(off, v as i32);
    }
    pub fn f32_at(&self, off: usize) -> f32 {
        f32::from_le_bytes([self.b[off], self.b[off + 1], self.b[off + 2], self.b[off + 3]])
    }
    pub fn set_f32(&mut self, off: usize, v: f32) {
        self.b[off..off + 4].copy_from_slice(&v.to_le_bytes());
    }
    /// Pointer-sized field, modelled as an opaque handle.
    pub fn ptr_at(&self, off: usize) -> usize {
        self.u32_at(off) as usize
    }
    pub fn set_ptr(&mut self, off: usize, v: usize) {
        self.set_u32(off, v as u32);
    }
}

/// Three-component float vector used by several canon bodies.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
