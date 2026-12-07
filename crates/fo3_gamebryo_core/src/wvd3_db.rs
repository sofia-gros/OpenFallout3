// WV-D3 bundle B batch 12: six routines (0x00799810, 0x007998a0,
// 0x007998f0, 0x00799990, 0x00799a30, 0x00799aa0).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const HANDLE_CALL2: u32 = 0x006f_cb20;
pub const ID_CHECK2: u32 = 0x0054_bf50;
pub const MAP_LOOKUP: u32 = 0x0045_c6e0;
pub const CURVE_VALUE2: u32 = 0x0054_bb40;
pub const TARGET_CALL_H1: u32 = 0x007a_c760;
pub const ITEM_CALL_H1: u32 = 0x007a_9440;
pub const HEAP_FREE6: u32 = 0x0086_ba60;
pub const REF_CALL_H1: u32 = 0x006f_7370;
pub const TARGET_INIT: u32 = 0x006f_5b30;
pub const TARGET_SET: u32 = 0x006f_8ca0;
pub const TARGET_SET2: u32 = 0x006f_8cd0;
pub const SUB_INIT: u32 = 0x0086_cb90;
pub const MEMSET_CALL2: u32 = 0x00c0_0610;
pub const SUB_CALL_H1: u32 = 0x00a5_7a70;

/// 0x00799810 - an effect range: the id comes from the actor's
/// call (0x006fcb20 with (index, 0, 0, 0)); when the id check
/// (0x0054bf50) passes, the base map (premise id) is looked up
/// (0x0045c6e0 with (id, effect - a premise)); a miss returns
/// the premise default float. The effect's curve (premise id)
/// gives the range: its value call (0x0054bb40) at 1 minus at
/// 0. Without the id, the default is returned.
pub fn und_799810(
    seam: Seam,
    heap: &mut Obj,
    actors: &mut [Obj],
    maps: &mut [Obj],
    curves: &mut [Obj],
    actor: i64,
    index: i64,
    map: i64,
    effect: i64,
    curve: i64,
    default: f32,
) -> f32 {
    let id = seam_call(seam, HANDLE_CALL2, &mut actors[(actor - 1) as usize], &[index, 0, 0, 0]);
    if seam_call(seam, ID_CHECK2, heap, &[id]) != 0 {
        if seam_call(seam, MAP_LOOKUP, &mut maps[(map - 1) as usize], &[id, effect]) == 0 {
            return default;
        }
        let hi = seam_call(seam, CURVE_VALUE2, &mut curves[(curve - 1) as usize], &[1]);
        let lo = seam_call(seam, CURVE_VALUE2, &mut curves[(curve - 1) as usize], &[0]);
        return f32::from_bits(hi as u32) - f32::from_bits(lo as u32);
    }
    default
}

/// 0x007998a0 - release the held item: when the word at +0xa0
/// is set: the target (word at +0x9c) runs its call
/// (0x007ac760 with the target's own word at +0xdc); the item
/// runs its call (0x007a9440) and is freed (0x0086ba60); the
/// word at +0xa0 is zeroed.
pub fn und_7998a0(seam: Seam, this: &mut Obj, heap: &mut Obj, targets: &mut [Obj], items: &mut [Obj]) {
    if this.word(0xa0) != 0 {
        let target = this.word(0x9c) as i64;
        let arg = targets[(target - 1) as usize].word(0xdc) as i64;
        seam_call(seam, TARGET_CALL_H1, &mut targets[(target - 1) as usize], &[arg]);
        let item = this.word(0xa0) as i64;
        if item != 0 {
            seam_call(seam, ITEM_CALL_H1, &mut items[(item - 1) as usize], &[]);
            seam_call(seam, HEAP_FREE6, heap, &[item]);
        }
        this.set_word(0xa0, 0);
    }
}

/// 0x007998f0 - the readiness predicate: when the byte at
/// +0x125 is set, true. When the word at +0xc0 is zero, the
/// info's word at +0x10 (info is a premise id) is zero and the
/// flags word (premise offset) lacks bit 25: when the
/// reference's call (0x006f7370) returns -1 and its processor's
/// virtual at byte offset 0x208 returns zero, true; else set
/// the byte at +0x126 and return false. In all other cases set
/// +0x126 clear and return false.
pub fn und_7998f0(
    seam: Seam,
    this: &mut Obj,
    infos: &[Obj],
    refs: &mut [Obj],
    procs: &mut [Obj],
    flags_off: usize,
    info: i64,
    ref_id: i64,
    proc: i64,
) -> bool {
    if this.byte(0x125) != 0 {
        return true;
    }
    if this.word(0xc0) == 0
        && infos[(info - 1) as usize].word(0x10) == 0
        && (this.word(flags_off) >> 25) & 1 == 0
    {
        if seam_call(seam, REF_CALL_H1, &mut refs[(ref_id - 1) as usize], &[]) == -1
            && vdispatch(seam, &mut procs[(proc - 1) as usize], 0x208, &[]) == 0
        {
            return true;
        }
        this.set_byte(0x126, 1);
        return false;
    }
    this.set_byte(0x126, 0);
    false
}

/// 0x00799990 - apply a mode value: the original flags come
/// from the premise table at the value. The floats at +0xd8
/// and +0xdc are set to 1.0; the target (word at +0xbc) runs
/// its init call (0x006f5b30). Value 1 replaces the +0xd8 float
/// with premise constant A; value 4 replaces the +0xdc float
/// with premise constant B. The flags gain bit 0x400 when the
/// byte at +0xc7 is set; a non-zero flags value goes to the set
/// call (0x006f8ca0), zero to the other call (0x006f8cd0 with
/// the stored word at +0xc8); either way the stored word takes
/// the original flags.
pub fn und_799990(
    seam: Seam,
    this: &mut Obj,
    targets: &mut [Obj],
    table: &[i64],
    value: i64,
    const_a: f32,
    const_b: f32,
) {
    let original = table[value as usize];
    this.set_f32(0xd8, 1.0);
    this.set_f32(0xdc, 1.0);
    let target = this.word(0xbc) as i64;
    seam_call(seam, TARGET_INIT, &mut targets[(target - 1) as usize], &[]);
    match value {
        1 => this.set_f32(0xd8, const_a),
        4 => this.set_f32(0xdc, const_b),
        _ => {}
    }
    let mut flags = original;
    if this.byte(0xc7) != 0 {
        flags |= 0x400;
    }
    if flags != 0 {
        seam_call(seam, TARGET_SET, &mut targets[(target - 1) as usize], &[flags]);
        this.set_word(0xc8, original as u32);
    } else {
        let stored = this.word(0xc8) as i64;
        seam_call(seam, TARGET_SET2, &mut targets[(target - 1) as usize], &[stored]);
        this.set_word(0xc8, original as u32);
    }
}

/// 0x00799a30 - construct the record: the vtable word (+0x00)
/// takes the premise table id; the sub member init runs
/// (0x0086cb90 with 0x4800, folded onto this with the +0x04
/// offset); the word at +0x1ff0 is zeroed; the region at +0x14
/// is zeroed over 0x1fdc bytes (0x00c00610); the float at
/// +0x1ff4 takes the premise constant; the region at +0x1ff8 is
/// zeroed over 0x50 bytes; the words at +0x2048, +0x204c,
/// +0x2050 and the byte at +0x2054 are zeroed. (The zeroed
/// regions are modelled by the seam only - the model block
/// covers the named fields.)
pub fn und_799a30(seam: Seam, this: &mut Obj, heap: &mut Obj, table_id: i64, const_f: f32) {
    this.set_word(0x00, table_id as u32);
    seam_call(seam, SUB_INIT, this, &[0x04, 0x4800]);
    this.set_word(0x1ff0, 0);
    seam_call(seam, MEMSET_CALL2, heap, &[0x14, 0, 0x1fdc]);
    this.set_f32(0x1ff4, const_f);
    seam_call(seam, MEMSET_CALL2, heap, &[0x1ff8, 0, 0x50]);
    this.set_word(0x2048, 0);
    this.set_word(0x204c, 0);
    this.set_word(0x2050, 0);
    this.set_byte(0x2054, 0);
}

/// 0x00799aa0 - construct the object: the vtable word (+0x00)
/// takes the premise table id; the sub member at +0x04 runs its
/// init (0x00a57a70, folded onto this with the offset).
pub fn und_799aa0(seam: Seam, this: &mut Obj, table_id: i64) {
    this.set_word(0x00, table_id as u32);
    seam_call(seam, SUB_CALL_H1, this, &[0x04]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aa0_sets_table() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut this = Obj::new(None);
        und_799aa0(&mut seam, &mut this, 42);
        assert_eq!(this.word(0x00), 42);
    }
}
