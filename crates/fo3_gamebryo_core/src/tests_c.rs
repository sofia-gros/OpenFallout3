//! measured_c のテスト (期待値は MAPPING 導出表からのみ)。
use fo3_gamebryo_core::measured_c::*;
#[test]
fn copy_state_cases() {
    let src = StateCopy { sub0c: 1, sub34: 2, sub5c: 3, unk6c: 4, unk68: 5, unk74: 6, unk78: 7.5, unk7c: 8, unk70: 9, ptr94: 10, unk88: 11, unk98: 12, unk8c: 13, unk90: 14, unk99: 15, unk9b: 16, unk9c: 17, unk9d: 18, unk9e: 19, unk9f: 20, unka0: 21, unka1: 22, unka2: 23, unka3: 24, unka4: 25, unka8: 26, unkac: 27, sub_calls: vec![] };
    let mut dst = StateCopy::default();
    copy_state_00601080(&src, &mut dst);
    let mut expected = src.clone(); expected.sub_calls = vec!["sub0c", "sub34", "sub5c"];
    assert_eq!(dst, expected);
}
#[test]
fn cell_flag_cases() {
    let mut flag = 9u8;
    cell_flag_00600de0(&CellCheck { v0: 0xE, has_cell: true, object_field18: Some(8), check_result: 5 }, 5, &mut flag);
    assert_eq!(flag, 9);
    let mut f2 = 9u8;
    cell_flag_00600de0(&CellCheck { v0: 1, has_cell: true, object_field18: Some(8), check_result: 5 }, 5, &mut f2);
    assert_eq!(f2, 1);
    let mut f3 = 9u8;
    cell_flag_00600de0(&CellCheck { v0: 1, has_cell: true, object_field18: Some(7), check_result: 5 }, 5, &mut f3);
    assert_eq!(f3, 0);
}
