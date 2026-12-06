//! Scratch draft crate for f3blk_007e0000_o2.cpp category-B holds (lane B1-11).
//! Each function is a trace-faithful draft; unidentified callees/globals are
//! named seams (closures or parameters), never invented values.

/// Byte stream seam shared by the serializer drafts: records every transfer
/// size in order and moves little-endian values, mirroring the original
/// save/load buffer calls.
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
    pub fn write_bytes(&mut self, bytes: &[u8]) {
        self.sizes.push(bytes.len());
        self.data.extend_from_slice(bytes);
    }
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
