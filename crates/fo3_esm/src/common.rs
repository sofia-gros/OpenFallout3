//! Shared scripted-chunk model for the record loaders (004a0000 block).

/// One scripted chunk: tag plus every payload a canon case can consume.
#[derive(Clone, Default)]
pub struct Chunk {
    pub tag: u32,
    pub text: String,
    /// u32 payload (value reads, 4-byte block reads, equip/script ids).
    pub value: u32,
    /// u16 payload (rating reads, amount reads).
    pub value16: u16,
    /// second u32 of an 8-byte block read.
    pub block_hi: u32,
    /// chunk-size field of the reader at this chunk.
    pub chunk_size: u32,
    /// bytes already consumed when the DATA size test runs.
    pub consumed: u32,
}

/// A chunk plus the reader's "more data" answer after it.
#[derive(Clone)]
pub struct Step {
    pub chunk: Chunk,
    pub has_next: bool,
}

pub fn swap16(v: u16) -> u16 { v.swap_bytes() }
pub fn swap32(v: u32) -> u32 { v.swap_bytes() }
