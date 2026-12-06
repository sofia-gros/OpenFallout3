use crate::wv_b22_misc_stats::*;

#[test]
fn names_exact_and_lookup() {
    assert_eq!(MISC_STAT_NAMES.len(), 26);
    assert_eq!(MISC_STAT_NAMES[0], "Quests Completed");
    assert_eq!(MISC_STAT_NAMES[25], "Mysterious Stranger Visits");
    let mut tr = Vec::new();
    let entries = build_misc_stats(&mut tr);
    assert_eq!(entries.len(), 26);
    assert_eq!(entries[14], ("Pants Exploded", 14, 0));
    assert_eq!(tr.len(), 26);
    let mut tr2 = Vec::new();
    assert_eq!(misc_stat_index("locks picked", &mut tr2), 4);
    assert_eq!(misc_stat_index("LOCKS PICKED", &mut tr2), 4);
    assert_eq!(misc_stat_index("No Such Stat", &mut tr2), 26);
    assert_eq!(tr2.len(), 1);
}
