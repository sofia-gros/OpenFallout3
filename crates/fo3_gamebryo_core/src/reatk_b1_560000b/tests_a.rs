use crate::reatk_b1_560000b::band_a::*;
#[test]
fn e3b0_early_return_and_change() {
    let mut f = 0; let mut log = Vec::new();
    assert_eq!(set_value_0057e3b0(Some(7), None, false, Some(9), &mut f, &mut log), Some(7));
    assert_eq!(f, 0);
    let mut log2 = Vec::new();
    assert_eq!(set_value_0057e3b0(Some(7), Some(9), false, None, &mut f, &mut log2), Some(9));
    assert_eq!(f, 0x3f00 | 0x40);
}
