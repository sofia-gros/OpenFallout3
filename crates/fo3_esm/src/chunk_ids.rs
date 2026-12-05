//! Chunk identifiers returned by the original engine's free-standing
//! chunk-id accessors.
//!
//! Each accessor takes no arguments and returns one fixed 32-bit chunk
//! identifier. The returned bit pattern, read as little-endian bytes, is
//! the four-character chunk tag named in the doc comment of each function.

/// Returns the chunk identifier whose four tag bytes spell "ENIT".
pub fn enit_chunk_id() -> u32 {
    0x5449_4E45
}

/// Returns the chunk identifier whose four tag bytes spell "SPIT".
pub fn spit_chunk_id() -> u32 {
    0x5449_5053
}

#[cfg(test)]
mod tests {
    use super::{enit_chunk_id, spit_chunk_id};

    #[test]
    fn enit_chunk_id_matches_the_fixed_identifier() {
        assert_eq!(enit_chunk_id(), 0x5449_4E45);
        assert_eq!(enit_chunk_id().to_le_bytes(), *b"ENIT");
    }

    #[test]
    fn spit_chunk_id_matches_the_fixed_identifier() {
        assert_eq!(spit_chunk_id(), 0x5449_5053);
        assert_eq!(spit_chunk_id().to_le_bytes(), *b"SPIT");
    }
}
