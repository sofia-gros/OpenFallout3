use crate::reatk_b1_560000a::band_d_00561530::*;

#[test]
fn race_ctor() {
    let mut ev = Vec::new();
    assert_eq!(construct_race(&mut ev), 12);
    assert_eq!(ev, vec!["init_race"]);
}
