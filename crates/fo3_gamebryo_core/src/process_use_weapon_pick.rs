// Attack-choice table helpers for 0x00737460 (MAPPING.md 2.1).
// Split from m1_weapon.rs only for the module size rule.

const ATTACKS: [(i64, i64); 6] = [(0x5e, 10), (0x60, 10), (0x5c, 10), (0x5f, 10), (0x1a, 30), (0x20, 30)];

/// Canon pick loop: while pick >= 0, unavailable entries are skipped,
/// available weights are subtracted, and pick <= 0 (re)assigns the group.
/// The canon loop can read past the table when pick stays >= 0; that is
/// canon UB and is not reproduced (MAPPING section 6) — the draft stops
/// at the table end.
pub fn pick_attack(available: &[bool; 6], pick_start: i64) -> i64 {
    let mut group: i64 = -1;
    let mut pick = pick_start;
    let mut i = 0usize;
    while pick >= 0 && i < 6 {
        if available[i] {
            pick -= ATTACKS[i].1;
            if pick <= 0 {
                group = ATTACKS[i].0;
            }
        }
        i += 1;
    }
    group
}

pub fn total_weight(available: &[bool; 6]) -> i64 {
    ATTACKS.iter().zip(available.iter()).map(|((_, w), a)| if *a { *w } else { 0 }).sum()
}

