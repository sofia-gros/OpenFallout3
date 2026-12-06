//! Data-row draft: the LIP channel weight table with its weighted
//! channel selection computation.

// ---- 00f4ca28: LIP channel weights and weighted selection ----

/// The sixteen channel weights, in canon order.
pub const LIP_CHANNEL_WEIGHTS: [f32; 16] = [
    0.7, 0.95, 0.0, 0.0, 0.0, 0.4, 0.4, 0.0, 0.6, 0.0, 0.0, 0.6, 0.95, 0.2, 0.2, 0.4,
];

/// Weighted channel selection over one table of 16-channel rows.
///
/// The index is rebased by the table base; out of range returns 0.0.
/// The best channel maximises value * weight (strict greater, starting
/// from channel 0). The smoothed value at the best channel: interior
/// rows average five samples in canon's order (previous, current,
/// next, minus-two, plus-two) over 5.0; a row above the first averages
/// itself with the previous; a row below the last averages itself
/// with the next; a lone row takes its own sample. The result is the
/// best channel's weight times the smoothed value.
pub fn lip_weighted_sample(rows: &[[f32; 16]], base: i32, index: i32) -> f32 {
    let count = rows.len() as i32;
    let idx = index - base;
    if idx < 0 || idx >= count {
        return 0.0;
    }
    let at = |i: i32, j: usize| rows[i as usize][j];
    let mut best = at(idx, 0) * LIP_CHANNEL_WEIGHTS[0];
    let mut best_idx = 0usize;
    for j in 1..16usize {
        let weighted = at(idx, j) * LIP_CHANNEL_WEIGHTS[j];
        if weighted > best {
            best = weighted;
            best_idx = j;
        }
    }
    let value = if idx > 1 && idx < count - 2 {
        (at(idx - 1, best_idx)
            + at(idx, best_idx)
            + at(idx + 1, best_idx)
            + at(idx - 2, best_idx)
            + at(idx + 2, best_idx))
            / 5.0
    } else if idx > 0 {
        (at(idx - 1, best_idx) + at(idx, best_idx)) * 0.5
    } else if idx < count - 1 {
        (at(idx + 1, best_idx) + at(idx, best_idx)) * 0.5
    } else {
        at(idx, best_idx)
    };
    LIP_CHANNEL_WEIGHTS[best_idx] * value
}
