//! Input binding table setup (canon at 0x00be8850).
//! The table is 112 bytes: 4 rows of 28 bytes. See MAPPING.md for the derivation.

pub const BINDING_TABLE_LEN: usize = 0x70;
pub const BINDING_ROW_LEN: usize = 0x1c;

// Canon-order (index, value) writes; order matters where a later block could
// rewrite an earlier slot, so the sequences are kept exactly as in canon.
const BLOCK0: &[(usize, u8)] = &[
    (0, 17), (1, 31), (2, 30), (3, 32), (5, 18), (6, 56), (7, 19), (8, 29), (9, 42),
    (10, 58), (11, 16), (12, 57), (13, 33), (15, 20), (14, 15), (16, 47), (17, 2),
    (18, 3), (19, 4), (20, 5), (21, 6), (22, 7), (23, 8), (24, 9), (25, 63), (26, 67),
    (27, 44),
];
const BLOCK1: &[(usize, u8)] = &[(32, 0), (34, 1), (41, 2)];
const BLOCK2: &[(usize, u8)] = &[
    (64, 0), (68, 1), (63, 2), (61, 3), (70, 4), (69, 5), (83, 7), (62, 8), (60, 9),
    (71, 10), (73, 32), (74, 33), (75, 34), (76, 35), (77, 36), (78, 37), (79, 38),
    (80, 39),
];
const BLOCK3: &[(usize, u8)] = &[
    (84, 19), (85, 20), (86, 23), (87, 22), (92, 8), (96, 13), (91, 12), (89, 10),
    (98, 11), (97, 15), (111, 9), (90, 16), (88, 17), (99, 7), (100, 14),
];

/// Reset the selected binding row(s) to 0xff, then apply the per-mode blocks.
/// `flags_m04` is the handler flags word (canon offset 4); only bit 0 is read.
/// Canon behaviour for `param < 0` is a write at a negative offset (undefined);
/// the tested domain is param in 0..=5 as tabulated in MAPPING.md.
pub fn apply_bindings(table: &mut [u8; BINDING_TABLE_LEN], flags_m04: u32, param: i32) {
    for i in 0..BINDING_ROW_LEN {
        if param < 4 {
            table[param as usize * BINDING_ROW_LEN + i] = 0xff;
        } else {
            for row in 0..4 {
                table[row * BINDING_ROW_LEN + i] = 0xff;
            }
        }
    }
    if param == 0 || param == 4 {
        for &(idx, val) in BLOCK0 {
            table[idx] = val;
        }
    }
    if param == 1 || param == 4 {
        for &(idx, val) in BLOCK1 {
            table[idx] = val;
        }
    }
    if (param == 2 || param == 4) && (flags_m04 & 1) != 0 {
        for &(idx, val) in BLOCK2 {
            table[idx] = val;
        }
    }
    if param == 3 || param == 4 {
        for &(idx, val) in BLOCK3 {
            table[idx] = val;
        }
    }
}
