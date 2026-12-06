use crate::reatk_b1_560000b::band_c::*;
#[test]
fn race_defaults_and_eyes() {
    let mut log = Vec::new();
    let out = build_race_00560dd0(true, true, true, false, false, true, false,
        &[(7, vec![8])], false, &[false, true], false, &mut log);
    assert!(out.player && out.hair_default);
    assert_eq!(out.parts_added, 8);
    assert!(out.head_order.is_empty()); // special suppresses head parts
    assert_eq!(out.eyes_from, "global_match");
}
#[test]
fn chunk_dnam_rules() {
    let mut log = Vec::new();
    let r = load_chunks_00566640(true, false, &[0x4d414e44], 0, 3, false, true, &mut log).unwrap();
    assert_eq!(r, (0, 1));
    let r2 = load_chunks_00566640(true, false, &[0x4d414e44], 9, 0, false, true, &mut Vec::new()).unwrap();
    assert_eq!(r2.1, 1); // id>=6 leaves dnam 0, then !dnam -> 1 (canon: dnam member starts 0 in model)
    assert!(load_chunks_00566640(false, false, &[], 0, 0, false, true, &mut Vec::new()).is_none());
}
