use crate::reatk_b1_560000b::band_b::*;
#[test]
fn topic_warn_and_array() {
    let mut infos = vec![QuestInfo { initialized: false, has_quest: false, has_alt: false,
        infos_deleted: vec![false, true, false], has_array: true, array_len: 2 }];
    let mut log = Vec::new();
    init_topic_00564030(false, &mut infos, false, &mut log);
    assert!(log.iter().any(|s| s == "warn_0_2"));
    assert!(log.iter().any(|s| s == "info_index_0_1"));
    assert!(infos[0].initialized);
}
