use crate::reatk_b1_560000a::band_c_00562be0::*;

#[test]
fn record_header_swap() {
    let mut bytes = [0u8; 24];
    bytes[0..4].copy_from_slice(&0x01020304u32.to_le_bytes());
    bytes[16..20].copy_from_slice(&0x05060708u32.to_le_bytes());
    let mut rec = [0u32; 6];
    read_record_header(Some(0x54445254), true, &bytes, &mut rec);
    assert_eq!(rec[0], 0x04030201);
    assert_eq!(rec[3], 0); // fourth word not swapped, was zero anyway
    assert_eq!(rec[4], 0x08070605);
    let mut rec2 = [9u32; 6];
    read_record_header(Some(0x1234), true, &bytes, &mut rec2);
    assert_eq!(rec2, [9; 6]);
}
