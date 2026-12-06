use crate::reatk_b1_560000b::band_b::*;
#[test]
fn bound_resolution_order() {
    // ground wins
    assert_eq!(resolve_bound_0056ccd0(Some(9.0), true, true, [1.0, 1.0, 1.0], None, [2.0, 2.0, 2.0], true, [0.0; 3]), [2.0, 2.0, 9.0]);
    // containment fails -> fallback
    assert_eq!(resolve_bound_0056ccd0(Some(9.0), false, false, [0.0; 3], None, [2.0, 2.0, 2.0], false, [7.0, 7.0, 7.0]), [7.0, 7.0, 7.0]);
    // start cell state 6
    assert_eq!(resolve_bound_0056ccd0(None, false, false, [0.0; 3], Some(([3.0, 3.0, 3.0], Some(6))), [2.0, 2.0, 2.0], true, [0.0; 3]), [3.0, 3.0, 3.0]);
}
