// WV-D3 continuation: two routines (0x00731080, 0x0078dbe0).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const TYPE_CHECK2: u32 = 0x0054_bf30;
pub const DATA_KIND: u32 = 0x0045_d9e0;
pub const CONTEXT_VALUE: u32 = 0x004b_c700;
pub const SUBJECT_APPLY: u32 = 0x0070_e560;
pub const CHECK_S: u32 = 0xFFFF_0149;
pub const DO_S: u32 = 0xFFFF_014a;
pub const APPLY_S: u32 = 0xFFFF_014b;
pub const PLAYER_DIST2: u32 = 0x004e_dbf0;
pub const REF_CALL_A: u32 = 0x0070_3950;
pub const REF_CALL_B: u32 = 0x0071_0630;

/// 0x00731080 - resolve a subject's response value: without
/// the third predicate (this virtual at byte offset 0x3f4),
/// return. Take the subject's data (virtual at byte offset
/// 0x1e4). When the context flags byte (+0x100) has bit 1: run
/// the check (modelled seam with the subject); when the type
/// test (0x0054bf30 with the data's type u16 at +0x54) passes
/// and the data's kind word (+0x6c) is outside [1, 2), return;
/// when the check failed, return; run the action (modelled
/// seam - the original passes a union slot whose low byte is
/// the check result; the model passes the result itself).
/// Otherwise take the mode (this virtual at byte offset 0x3e0)
/// and return unless it is -1 or 4. Then the result: 0x6d when
/// the first predicate (byte offset 0x1a8) passes, 0x61 when
/// the second (0x1ac) passes, else by the data's kind call
/// (0x0045d9e0): 0x33 -> 0x26, 0x34 -> 0x2c, 0x35 -> 0x32,
/// 0x36 -> 0x38, 0x37 -> 0x3e, 0x38 -> 0x44, 0x6c -> 0x1a, and
/// by default the context value (0x004bc700, called twice as
/// written) when it is not 0xff, else 0x20. When the subject
/// accepts the result (0x0070e560), apply with flag = context
/// flags bit 1 (modelled seam).
pub fn und_731080(
    seam: Seam,
    this: &mut Obj,
    subject: &mut Obj,
    context: &Obj,
    datas: &[Obj],
    heap: &mut Obj,
    subject_id: i64,
) {
    if vdispatch(seam, this, 0x3f4, &[]) == 0 {
        return;
    }
    let data = vdispatch(seam, subject, 0x1e4, &[]);
    let d = &datas[(data - 1) as usize];
    let flags = context.byte(0x100);
    if flags & 2 != 0 {
        let check = seam_call(seam, CHECK_S, this, &[subject_id]);
        let ty = d.u16_at(0x54) as i64;
        if seam_call(seam, TYPE_CHECK2, heap, &[ty]) != 0 {
            let kind = d.word(0x6c) as i32;
            if kind < 1 || kind >= 2 {
                return;
            }
        }
        if check == 0 {
            return;
        }
        seam_call(seam, DO_S, this, &[check]);
    } else {
        let mode = vdispatch(seam, this, 0x3e0, &[]);
        if mode != -1 && mode != 4 {
            return;
        }
    }
    let result = if vdispatch(seam, this, 0x1a8, &[]) != 0 {
        0x6d
    } else if vdispatch(seam, this, 0x1ac, &[]) != 0 {
        0x61
    } else {
        match seam_call(seam, DATA_KIND, &mut { datas[(data - 1) as usize].clone() }, &[]) {
            0x33 => 0x26,
            0x34 => 0x2c,
            0x35 => 0x32,
            0x36 => 0x38,
            0x37 => 0x3e,
            0x38 => 0x44,
            0x6c => 0x1a,
            _ => {
                let tmp = seam_call(seam, CONTEXT_VALUE, &mut { context.clone() }, &[]);
                if tmp != 0xff {
                    seam_call(seam, CONTEXT_VALUE, &mut { context.clone() }, &[])
                } else {
                    0x20
                }
            }
        }
    };
    if seam_call(seam, SUBJECT_APPLY, subject, &[result]) != 0 {
        let flag = ((flags >> 1) & 1) as i64;
        seam_call(seam, APPLY_S, this, &[flag]);
    }
}

/// 0x0078dbe0 - find a nearby actor for the player: the range
/// is the premise far range, or the premise near range when
/// asked. For each reference (count word at +0x24) of the
/// premise array, until one succeeds: skip nulls, references
/// whose virtual at byte offset 0x100 fails, the player itself,
/// references whose virtual at byte offset 0x22c (with 0)
/// passes, and references with bit 11 of their flags word
/// (+0x08). When the reference's processor (word at +0x60)
/// exists and its virtual at byte offset 0x524 returns a
/// reference, replace the reference with that result (the
/// virtual is called twice, as written). When the player's
/// distance call (0x004edbf0 with (reference, 0, 0)) is within
/// range: run the reference's virtual at byte offset 0x344 with
/// (player, 0); success is the first reference call
/// (0x00703950 with the player) or the second (0x00710630 with
/// (player, 0, an output slot, 0)). Return success.
pub fn und_78dbe0(
    seam: Seam,
    this: &Obj,
    refs: &mut [Obj],
    procs: &mut [Obj],
    player: &mut Obj,
    array: &[i64],
    near: bool,
    range_far: f32,
    range_near: f32,
    player_id: i64,
) -> bool {
    let range = if near { range_near } else { range_far };
    let mut result = false;
    let count = this.word(0x24) as i64;
    let mut i = 0i64;
    while !result && i < count {
        let r_id = array[i as usize];
        i += 1;
        if r_id == 0 {
            continue;
        }
        if vdispatch(seam, &mut refs[(r_id - 1) as usize], 0x100, &[]) == 0 {
            continue;
        }
        if r_id == player_id {
            continue;
        }
        if vdispatch(seam, &mut refs[(r_id - 1) as usize], 0x22c, &[0]) != 0 {
            continue;
        }
        if (refs[(r_id - 1) as usize].word(0x08) >> 11) & 1 != 0 {
            continue;
        }
        let mut r = r_id;
        let p = refs[(r - 1) as usize].word(0x60) as i64;
        if p != 0 && vdispatch(seam, &mut procs[(p - 1) as usize], 0x524, &[]) != 0 {
            r = vdispatch(seam, &mut procs[(p - 1) as usize], 0x524, &[]);
        }
        let dist = f32::from_bits(seam_call(seam, PLAYER_DIST2, player, &[r, 0, 0]) as u32);
        if dist <= range {
            vdispatch(seam, &mut refs[(r - 1) as usize], 0x344, &[player_id, 0]);
            if seam_call(seam, REF_CALL_A, &mut refs[(r - 1) as usize], &[player_id]) != 0
                || seam_call(seam, REF_CALL_B, &mut refs[(r - 1) as usize], &[player_id, 0, 0, 0]) != 0
            {
                result = true;
            }
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dbe0_empty() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let this = Obj::new(None);
        let mut refs: Vec<Obj> = Vec::new();
        let mut procs: Vec<Obj> = Vec::new();
        let mut player = Obj::new(None);
        let r = und_78dbe0(&mut seam, &this, &mut refs, &mut procs, &mut player, &[], false, 10.0, 5.0, 9);
        assert!(!r);
    }
}
