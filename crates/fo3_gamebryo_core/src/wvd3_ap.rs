// WV-D3 bundle A continued: four routines (0x0072fa30,
// 0x00730a00, 0x00785690, 0x00731ad0). Vector results are read
// back from the scratch block's first three words.

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

/// Position preparation helpers.
pub const CTX_GET: u32 = 0x006f_6c90;
pub const CTX_PREP: u32 = 0x004b_d2d0;
pub const FALLBACK_PREP: u32 = 0x007b_7bf0;
pub const POS_WITH_RES: u32 = 0x007b_9e10;
pub const POS_PLAIN: u32 = 0x007b_8030;
pub const SUBJECT_SET_POS: u32 = 0x006f_8de0;
pub const SUBJECT_FLAG: u32 = 0x0070_34e0;
pub const FINAL_A: u32 = 0x007b_a460;
pub const FINAL_B: u32 = 0x007b_7890;
/// The subject's current position (named seam).
pub const SUBJECT_POS: u32 = 0xFFFF_00fe;
/// Self-update helpers.
pub const RANDOM_PAIR: u32 = 0x0056_3cf0;
pub const SUB_GET: u32 = 0x0076_6020;
/// Gate helpers.
pub const MGR_GET: u32 = 0x006e_4eb0;
pub const VALUE_GET_F: u32 = 0x004e_6d80;
pub const GATE_CALL: u32 = 0x0078_41a0;
pub const MGR_CHECK: u32 = 0x00be_97a0;
pub const GATE_PASS: u32 = 0x0078_4c40;
pub const GATE_FAIL: u32 = 0x0078_0cc0;
/// Node search for the child scan.
pub const NODE_SEARCH: u32 = 0x00aa_b440;

fn read_vec(scratch: &Obj) -> [f32; 3] {
    [scratch.f32_at(0x00), scratch.f32_at(0x04), scratch.f32_at(0x08)]
}

/// 0x0072fa30 - position a subject on an item: a null item
/// returns false. The position starts as the premise global
/// vector. The context comes from the subject (0x006f6c90); its
/// resource is the context word at +0x118. The preparation call
/// runs either way (0x004bd2d0 with a context, else 0x007b7bf0;
/// its vector result is unused). With a resource: the scale is
/// (mode ? the premise global float : 1.0) times the resource's
/// float at +0x68, and the position comes from 0x007b9e10 with
/// (subject, item, 0, resource, scale, mode); without one, from
/// 0x007b8030 with (item, 1). Set the subject position
/// (0x006f8de0), set the owner's used byte at +0xe1, and when a
/// context exists whose byte at +0xf4 exceeds 2: the limit is the
/// context radius (float at +0x174) times the premise factor; the
/// difference is the subject position (named seam) minus the
/// position; close = length-squared exceeds limit squared; flag
/// the subject (0x007034e0 with (close, 0, 0)); return 0x007ba460
/// with (subject, position, premise float, premise float).
/// Otherwise return 0x007b7890 with (subject, item, 0).
#[allow(clippy::too_many_arguments)]
pub fn und_72fa30(
    seam: Seam,
    owner: &mut Obj,
    scratch: &mut Obj,
    subject: &mut Obj,
    contexts: &mut [Obj],
    resources: &[Obj],
    item_id: i64,
    mode: bool,
    global_vec: [f32; 3],
    global_scale: f32,
    limit_factor: f32,
    final_float: f32,
) -> bool {
    if item_id == 0 {
        return false;
    }
    let mut position = global_vec;
    let ctx_id = seam_call(seam, CTX_GET, subject, &[]);
    let resource_id = if ctx_id != 0 { contexts[(ctx_id - 1) as usize].word(0x118) as i64 } else { 0 };
    if ctx_id != 0 {
        seam_call(seam, CTX_PREP, &mut contexts[(ctx_id - 1) as usize], &[1]);
    } else {
        seam_call(seam, FALLBACK_PREP, subject, &[]);
    }
    if resource_id != 0 {
        let mut scale = if mode { global_scale } else { 1.0 };
        scale *= resources[(resource_id - 1) as usize].f32_at(0x68);
        seam_call(
            seam,
            POS_WITH_RES,
            scratch,
            &[1, item_id, 0, resource_id, scale.to_bits() as i64, mode as i64],
        );
        position = read_vec(scratch);
    } else {
        seam_call(seam, POS_PLAIN, scratch, &[item_id, 1]);
        position = read_vec(scratch);
    }
    seam_call(
        seam,
        SUBJECT_SET_POS,
        subject,
        &[position[0].to_bits() as i64, position[1].to_bits() as i64, position[2].to_bits() as i64],
    );
    owner.set_byte(0xe1, 1);
    if ctx_id != 0 && contexts[(ctx_id - 1) as usize].byte(0xf4) > 2 {
        let limit = contexts[(ctx_id - 1) as usize].f32_at(0x174) * limit_factor;
        seam_call(seam, SUBJECT_POS, scratch, &[]);
        let sp = read_vec(scratch);
        let d = [sp[0] - position[0], sp[1] - position[1], sp[2] - position[2]];
        let ls = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
        let close = ls > limit * limit;
        seam_call(seam, SUBJECT_FLAG, subject, &[close as i64, 0, 0]);
        return seam_call(
            seam,
            FINAL_A,
            subject,
            &[position[0].to_bits() as i64, final_float.to_bits() as i64, final_float.to_bits() as i64],
        ) != 0;
    }
    seam_call(seam, FINAL_B, subject, &[item_id, 0]) != 0
}

/// 0x00730a00 - update a self object: draw the pair (0x00563cf0
/// with (1, 2)) into r; store the player premise id into the word
/// at +0x68; when r is non-zero, call the member's (word at
/// +0x60) table entry at byte offset 0x2a0 with (self, r, 0, 1,
/// 0, 0). When the self's own table entry at byte offset 0x214
/// returns zero: take the sub (0x00766020, called again for the
/// byte read when the first call succeeds); when there is no sub
/// or its byte at +0x20 is not 6, call the member's entry at byte
/// offset 0x1d8 with (self, 1).
pub fn und_730a00(seam: Seam, this: &mut Obj, members: &mut [Obj], subs: &[Obj], player_id: i64) {
    let r = seam_call(seam, RANDOM_PAIR, this, &[1, 2]);
    this.set_word(0x68, player_id as u32);
    let m60 = this.word(0x60) as i64;
    if r != 0 && m60 != 0 {
        vdispatch(seam, &mut members[(m60 - 1) as usize], 0x2a0, &[1, r, 0, 1, 0, 0]);
    }
    if vdispatch(seam, this, 0x214, &[]) == 0 {
        let sub = seam_call(seam, SUB_GET, this, &[]);
        let bad = if sub == 0 {
            true
        } else {
            let sub2 = seam_call(seam, SUB_GET, this, &[]);
            subs[(sub2 - 1) as usize].byte(0x20) != 6
        };
        if bad && m60 != 0 {
            vdispatch(seam, &mut members[(m60 - 1) as usize], 0x1d8, &[1, 1]);
        }
    }
}

/// 0x00785690 - the gated update: when the word at +0x59c is 2:
/// get the manager (0x006e4eb0); when the word at +0x594 is zero,
/// call the gate (0x007841a0) with (the actor word at +0x598, 2,
/// the value call (0x004e6d80) times the premise float); when the
/// word at +0x594 is non-zero: when the manager check
/// (0x00be97a0) for (4, 2) is zero and either (4, 1) or (4, 0) is
/// non-zero, pass (0x00784c40 with a), else fail (0x00780cc0).
/// Returns whether the word at +0x59c is 2.
pub fn und_785690(seam: Seam, this: &mut Obj, mgr: &mut Obj, single: &mut Obj, a: f32, factor: f32) -> bool {
    if this.word(0x59c) == 2 {
        seam_call(seam, MGR_GET, single, &[]);
        if this.word(0x594) == 0 {
            let v = seam_call(seam, VALUE_GET_F, this, &[]);
            let product = f32::from_bits(v as u32) * factor;
            let actor = this.word(0x598) as i64;
            seam_call(seam, GATE_CALL, this, &[actor, 2, product.to_bits() as i64]);
        }
        if this.word(0x594) != 0 {
            let c2 = seam_call(seam, MGR_CHECK, mgr, &[4, 2]);
            let pass = c2 == 0
                && (seam_call(seam, MGR_CHECK, mgr, &[4, 1]) != 0
                    || seam_call(seam, MGR_CHECK, mgr, &[4, 0]) != 0);
            if pass {
                seam_call(seam, GATE_PASS, this, &[a.to_bits() as i64]);
            } else {
                seam_call(seam, GATE_FAIL, this, &[]);
            }
        }
    }
    this.word(0x59c) == 2
}

/// 0x00731ad0 - find a child of the exact kind: clear the found
/// word (at +0x2dc). The node comes from the thread-local cache
/// when the reference equals the cached reference premise (tls
/// words at +0x248/+0x24c), else from the reference's holder
/// (holder word at ref +0x00; the holder's node word at +0x14),
/// else zero. When a node exists: search it (0x00aab440 with the
/// node, the premise name id and 1); when a result exists, walk
/// its children (first child id at result +0x0c; each child's next
/// id at its word +0x00 in this model) and take the first whose
/// RTTI (virtual at byte offset 0x08) equals the premise rtti id
/// into the found word and return.
#[allow(clippy::too_many_arguments)]
pub fn und_731ad0(
    seam: Seam,
    this: &mut Obj,
    tls: &Obj,
    refs: &[Obj],
    holders: &[Obj],
    founds: &[Obj],
    children: &mut [Obj],
    ref_id: i64,
    name_id: i64,
    rtti_id: i64,
) {
    this.set_word(0x2dc, 0);
    let node = if ref_id == tls.word(0x24c) as i64 {
        tls.word(0x248) as i64
    } else {
        let holder = refs[(ref_id - 1) as usize].word(0x00) as i64;
        if holder != 0 {
            holders[(holder - 1) as usize].word(0x14) as i64
        } else {
            0
        }
    };
    if node == 0 {
        return;
    }
    let f = seam_call(seam, NODE_SEARCH, this, &[node, name_id, 1]);
    if f == 0 {
        return;
    }
    let mut child = founds[(f - 1) as usize].word(0x0c) as i64;
    while child != 0 {
        let rtti = vdispatch(seam, &mut children[(child - 1) as usize], 0x08, &[]);
        if rtti == rtti_id {
            this.set_word(0x2dc, child as u32);
            return;
        }
        child = children[(child - 1) as usize].word(0x00) as i64;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gate_closed() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let (mut this, mut mgr, mut single) = (Obj::new(None), Obj::new(None), Obj::new(None));
        assert!(!und_785690(&mut seam, &mut this, &mut mgr, &mut single, 0.0, 1.0));
    }
}
