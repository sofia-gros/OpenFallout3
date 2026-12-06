use crate::reatk_b1_5a0000a::mod_b_005b9140::*;

#[test]
fn b9140_lookup() {
    assert_eq!(cross_lookup(3, 1, |_, _| Some((99, 5, 2))),
        Some(LookupOutput { id: 99, subindex: 5, index: 2 }));
    assert_eq!(cross_lookup(3, 1, |_, _| None), None);
}
