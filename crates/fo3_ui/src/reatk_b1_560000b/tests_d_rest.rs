use crate::reatk_b1_560000b::band_d_rest::*;
#[test]
fn resolve_info_early_and_walk() {
    let mut log = Vec::new();
    assert!(resolve_info_005672e0(8, &[Some(1)], false, false, false, 0, 0, &mut log).is_empty());
    let mut log2 = Vec::new();
    let kept = resolve_info_005672e0(0, &[Some(5), None, Some(7)], true, false, false, 2, 1, &mut log2);
    assert_eq!(kept, vec![5, 7]);
}
