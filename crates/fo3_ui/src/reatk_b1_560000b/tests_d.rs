use crate::reatk_b1_560000b::band_d::*;
#[test]
fn dialogue_flow() {
    let steps = vec![
        DlgStep { build_ok: false, fallback_ok: true, flagged: true, link_count: 2, info_type: 0, next_ok: true },
        DlgStep { build_ok: true, fallback_ok: false, flagged: false, link_count: 0, info_type: 1, next_ok: false },
    ];
    let mut log = Vec::new();
    let n = build_dialogue_00564cd0(true, 1, true, false, false, 0, &steps, &[1], false, false, &mut log);
    assert_eq!(n, 2);
    assert!(log.iter().any(|s| s == "topic_fallback_d4"));
    assert_eq!(build_dialogue_00564cd0(false, 0, true, false, false, 0, &steps, &[], false, false, &mut Vec::new()), 0);
    assert_eq!(build_dialogue_00564cd0(true, 0, true, true, false, 0, &steps, &[], false, false, &mut Vec::new()), 0);
}
