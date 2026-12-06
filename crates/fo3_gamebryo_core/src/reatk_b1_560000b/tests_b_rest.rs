use crate::reatk_b1_560000b::band_b::*;
#[test]
fn sky_init_order() {
    let mut log = Vec::new();
    let ev = init_sky_0057c230(true, false, [true, false, false, false], false, &mut log);
    assert_eq!(ev[0], "detach_old");
    assert!(ev.contains(&"extra_cond_none"));
}
