//! B139 追加テスト（期待値は原典本体から作成）。
use fo3_gamebryo_core::b139_a::*;

#[test]
fn copy_tail_calls_base_first_then_copies_four_floats() {
    let src = TailSource { b0: 1.0, b4: 2.0, b8: 3.0, bc: 4.0 };
    let mut dst = TailDest { b0: 0.0, b4: 0.0, b8: 0.0, bc: 0.0, base_marker: 0 };
    copy_tail_006035b0(&src, &mut dst, |d| d.base_marker = 99);
    assert_eq!(dst.base_marker, 99);
    assert_eq!((dst.b0, dst.b4, dst.b8, dst.bc), (1.0, 2.0, 3.0, 4.0));
}
