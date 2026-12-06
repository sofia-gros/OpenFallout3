//! Endian byte-swap family: each function byte-swaps (4-byte words) the listed
//! byte offsets of its record, in canon order. Records are word slices;
//! a byte offset o addresses word o/4.

fn swap_offsets(words: &mut [u32], offsets: &[usize]) {
    for &o in offsets {
        words[o / 4] = words[o / 4].swap_bytes();
    }
}

/// 0x004a1220: offsets 0, 4.
pub fn swap_a1220(words: &mut [u32]) { swap_offsets(words, &[0, 4]); }

/// 0x004bfe50: offsets 0..36 step 4 (10 words).
pub fn swap_bfe50(words: &mut [u32]) {
    swap_offsets(words, &[0, 4, 8, 12, 16, 20, 24, 28, 32, 36]);
}

/// 0x004a4b50: offsets 0..48 step 4 (13 words).
pub fn swap_a4b50(words: &mut [u32]) {
    swap_offsets(words, &[0, 4, 8, 12, 16, 20, 24, 28, 32, 36, 40, 44, 48]);
}

/// 0x004ab230: 21 words; canon order swaps offset 72 before 68.
pub fn swap_ab230(words: &mut [u32]) {
    swap_offsets(words, &[
        0, 4, 8, 12, 16, 20, 24, 28, 32, 36, 40, 44, 48, 52, 56, 60, 64, 72, 68, 76, 80,
    ]);
}

/// 0x004bbcf0: 29 words; offsets 0, 12, 32, 36, 40 are NOT swapped.
pub fn swap_bbcf0(words: &mut [u32]) {
    swap_offsets(words, &[
        4, 8, 16, 20, 24, 28, 44, 48, 52, 56, 60, 64, 68, 72, 76, 80, 84, 88, 92, 96, 100, 104,
        108, 112, 116, 120, 124, 128, 132,
    ]);
}

/// 0x004abb60: 75 words; offset 0 and 244 are NOT swapped.
pub fn swap_abb60(words: &mut [u32]) {
    let mut offs: Vec<usize> = (4..=240).step_by(4).collect();
    offs.extend((248..=304).step_by(4));
    swap_offsets(words, &offs);
}
