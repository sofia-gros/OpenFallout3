use crate::reatk_b1_560000a::band_f_00563730::*;

#[test]
fn skill_chunks_dispatch() {
    let mut ev = Vec::new();
    assert!(load_skill_chunks(0x0f, &[0x41544144, 0x44494445, 0], true, &[true, true], &mut ev));
    assert_eq!(ev, vec!["base_load", "chunk:data", "swap_data_endian", "chunk:editor_id"]);
    let mut ev2 = Vec::new();
    assert!(!load_skill_chunks(0x10, &[], false, &[], &mut ev2));
}
