// 0x00562be0: read a 24-byte record header, optionally byte-swapping.
pub fn read_record_header(
    file_magic: Option<u32>,
    swap: bool,
    bytes: &[u8; 24],
    record: &mut [u32; 6],
) {
    if let Some(magic) = file_magic {
        if magic == 0x54445254 {
            for i in 0..6 {
                record[i] = u32::from_le_bytes([
                    bytes[i * 4],
                    bytes[i * 4 + 1],
                    bytes[i * 4 + 2],
                    bytes[i * 4 + 3],
                ]);
            }
            if swap {
                for &i in &[0usize, 1, 2, 4] {
                    record[i] = record[i].swap_bytes();
                }
            }
        }
    }
}
