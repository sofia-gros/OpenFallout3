// WV-D3 bundle B batch 24 (part 2): the manager load
// 0x007a8900 alone (split from wvd3_dp.rs for the file-size
// limit).

use crate::wvd_model::{seam_call, Obj, Seam};

pub const LOAD_CALL4: u32 = 0x006e_0750;
pub const LOAD_COUNT: u32 = 0x006e_08a0;
pub const LOAD_ID: u32 = 0x006e_06d0;
pub const ITEM_LOAD_T: u32 = 0x007a_33a0;
pub const MEMBER_LOAD_T1: u32 = 0x007b_67d0;
pub const MEMBER_LOAD_T2: u32 = 0x007a_7290;
pub const MEMBER_LOAD_T3: u32 = 0x007b_76a0;
pub const MEMBER_LOAD_T4: u32 = 0x007b_7600;
pub const ITEM_CTOR_S: u32 = 0xFFFF_01d3;
pub const SET_AT_GROW_S: u32 = 0xFFFF_01d4;

/// 0x007a8900 - load the manager: the buffer reads the word at
/// +0x34 (0x006e0750 with (0x34, 4)); the count (0x006e08a0)
/// drives the entry loop: key and value are read (premise
/// arrays), a fresh item (premise; modelled constructor seam)
/// takes them (words at +0x00 and +0x04), loads its tail
/// (0x007a33a0 with the buffer) and is stored (modelled seam on
/// this with (key, item)). The member at +0x14 (premise id)
/// loads (0x007b67d0 with the buffer). The second count drives
/// the id loop: each id (premise array; read through
/// 0x006e06d0) goes to the member at +0x10 (0x007a7290 with
/// (id, 0, 0)). The members at +0x20, +0x24, +0x2c load
/// (0x007b76a0 for +0x20, 0x007b7600 for the others, folded
/// onto this with their offsets).
#[allow(clippy::too_many_arguments)]
pub fn und_7a8900(
    seam: Seam,
    this: &mut Obj,
    buffer: &mut Obj,
    members: &mut [Obj],
    items: &mut [Obj],
    keys: &[i64],
    values: &[i64],
    fresh_items: &[i64],
    ids: &[i64],
    member14: i64,
    member10: i64,
) {
    seam_call(seam, LOAD_CALL4, buffer, &[0x34, 4]);
    let n = seam_call(seam, LOAD_COUNT, buffer, &[]);
    let mut i = 0i64;
    while i < n {
        let it = fresh_items[i as usize];
        seam_call(seam, ITEM_CTOR_S, &mut items[(it - 1) as usize], &[0]);
        items[(it - 1) as usize].set_word(0x00, keys[i as usize] as u32);
        items[(it - 1) as usize].set_word(0x04, values[i as usize] as u32);
        seam_call(seam, ITEM_LOAD_T, &mut items[(it - 1) as usize], &[0]);
        seam_call(seam, SET_AT_GROW_S, this, &[keys[i as usize], it]);
        i += 1;
    }
    seam_call(seam, MEMBER_LOAD_T1, &mut members[(member14 - 1) as usize], &[0]);
    let m = seam_call(seam, LOAD_COUNT, buffer, &[]);
    let mut j = 0i64;
    while j < m {
        seam_call(seam, LOAD_ID, buffer, &[ids[j as usize]]);
        seam_call(seam, MEMBER_LOAD_T2, &mut members[(member10 - 1) as usize], &[ids[j as usize], 0, 0]);
        j += 1;
    }
    seam_call(seam, MEMBER_LOAD_T3, this, &[0x20]);
    seam_call(seam, MEMBER_LOAD_T4, this, &[0x24]);
    seam_call(seam, MEMBER_LOAD_T4, this, &[0x2c]);
}

