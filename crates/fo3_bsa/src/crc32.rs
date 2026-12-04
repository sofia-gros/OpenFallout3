//! CRC32 bit step, matching the original game's table-free form.
//!
//! The original has no CRC32 implementation in the archive code paths
//! the port covers, but its own CRC32 step function survives in the
//! binary: eight unrolled conditional steps, each shifting right by
//! one and XORing the polynomial 0xEDB88320 when the bit shifted out
//! was set. One call processes the eight bits of one byte position of
//! a running CRC state.

/// Advance a CRC32 state by eight bit steps: for each of the eight
/// steps, if the low bit is set the value becomes
/// `(value >> 1) ^ 0xEDB88320`, otherwise it becomes `value >> 1`.
pub fn crc32_shift_right_8(mut value: u32) -> u32 {
    if value & 1 != 0 {
        value = (value >> 1) ^ 0xedb8_8320;
    } else {
        value >>= 1;
    }
    if value & 1 != 0 {
        value = (value >> 1) ^ 0xedb8_8320;
    } else {
        value >>= 1;
    }
    if value & 1 != 0 {
        value = (value >> 1) ^ 0xedb8_8320;
    } else {
        value >>= 1;
    }
    if value & 1 != 0 {
        value = (value >> 1) ^ 0xedb8_8320;
    } else {
        value >>= 1;
    }
    if value & 1 != 0 {
        value = (value >> 1) ^ 0xedb8_8320;
    } else {
        value >>= 1;
    }
    if value & 1 != 0 {
        value = (value >> 1) ^ 0xedb8_8320;
    } else {
        value >>= 1;
    }
    if value & 1 != 0 {
        value = (value >> 1) ^ 0xedb8_8320;
    } else {
        value >>= 1;
    }
    if value & 1 != 0 {
        value = (value >> 1) ^ 0xedb8_8320;
    } else {
        value >>= 1;
    }
    value
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shift_right_8_vectors() {
        assert_eq!(crc32_shift_right_8(0), 0);
        assert_eq!(crc32_shift_right_8(1), 0x7707_3096);
        assert_eq!(crc32_shift_right_8(0xff), 0x2d02_ef8d);
        assert_eq!(crc32_shift_right_8(0x1234_5678), 0x5ecc_cd58);
        assert_eq!(crc32_shift_right_8(0xffff_ffff), 0x2dfd_1072);
    }
}
