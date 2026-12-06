use crate::reatk_b1_560000a::band_g_00564650::*;

#[test]
fn candidate_fallback() {
    let groups = vec![vec![CandidateEntry { flags25: 0, flags26: 0, skip_pair: false, evaluate: Some(true), filter_ok: true, excluded: false }]];
    let mut result = true;
    let mut fallback = None;
    let picked = select_candidate(Some(false), &groups, false, false, false, &mut result, &mut fallback);
    assert_eq!(picked, None);
    assert_eq!(fallback, Some(0));
    assert!(result);
}
