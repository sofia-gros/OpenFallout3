// WV-D3 continuation: two routines (0x00732b80, 0x0078cbf0).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const ACTOR_SET: u32 = 0x006f_6f90;
pub const ACTOR_CHECK: u32 = 0x0045_e180;
pub const PROCESS_CALL: u32 = 0x0072_ff10;
pub const SUB_ID: u32 = 0x0040_bdd0;
pub const SUB_CALL: u32 = 0x0041_39e0;

/// 0x00732b80 - run the process step for an actor: take the
/// current actor (this virtual at byte offset 0x278); without
/// one, return. Set the actor's flag (0x006f6f90 with true).
/// When this object's word at +0x40 is zero, run this virtual
/// at byte offset 0x8c with the actor. Take the actor's linked
/// actor (its virtual at byte offset 0x1e4); when it exists and
/// its check (0x0045e180) passes, run the process call
/// (0x0072ff10 with (actor, 0, 0)). Finally run this virtual at
/// byte offset 0x284 with (actor, true).
pub fn und_732b80(seam: Seam, this: &mut Obj, actor: &mut Obj, linked: &mut Obj) {
    if vdispatch(seam, this, 0x278, &[]) == 0 {
        return;
    }
    seam_call(seam, ACTOR_SET, actor, &[1]);
    if this.word(0x40) == 0 {
        vdispatch(seam, this, 0x8c, &[1]);
    }
    if vdispatch(seam, actor, 0x1e4, &[]) != 0
        && seam_call(seam, ACTOR_CHECK, linked, &[]) != 0
    {
        seam_call(seam, PROCESS_CALL, this, &[1, 0, 0]);
    }
    vdispatch(seam, this, 0x284, &[1, 1]);
}

/// 0x0078cbf0 - sweep the actors in the global range (premise
/// begin/end over the premise array): for each actor whose
/// virtual at byte offset 0x100 passes and whose flags word
/// (+0x08) bit 21 is clear: let edi be the processor's current
/// value (the processor at the actor's word +0x60; its virtual
/// at byte offset 0x278), or zero without a processor. When a
/// processor exists and edi differs from its key (virtual at
/// byte offset 0x228): let p be the processor when its word at
/// +0x28 is at most 1, else null; when edi equals the argument
/// and p exists, run p's virtual at byte offset 0x210. When a
/// processor exists and its key equals the argument: run its
/// virtual at byte offset 0x230, and when the global flag's
/// bit 1 (premise) is clear, its virtual at byte offset 0x24
/// with (actor, 1). Finally, when the actor's sub-object call
/// (0x0040bdd0, the sub-object at +0x40 modelled on the actor)
/// returns the argument, run the sub call (0x004139e0 with six
/// zeros).
pub fn und_78cbf0(
    seam: Seam,
    actors: &mut [Obj],
    array: &[i64],
    procs: &mut [Obj],
    begin: i64,
    end: i64,
    a1: i64,
    global_bit1_clear: bool,
) {
    let mut i = begin;
    while i < end {
        let a_id = array[i as usize];
        i += 1;
        if a_id == 0 {
            continue;
        }
        let a = &mut actors[(a_id - 1) as usize];
        if vdispatch(seam, a, 0x100, &[]) == 0 {
            continue;
        }
        if (a.word(0x08) >> 0x15) & 1 != 0 {
            continue;
        }
        let proc = a.word(0x60) as i64;
        let mut edi = 0i64;
        if proc != 0 {
            edi = vdispatch(seam, &mut procs[(proc - 1) as usize], 0x278, &[]);
        }
        if proc != 0 {
            let p = &mut procs[(proc - 1) as usize];
            if edi != vdispatch(seam, p, 0x228, &[]) {
                let p_ok = p.word(0x28) <= 1;
                if edi == a1 && p_ok {
                    vdispatch(seam, p, 0x210, &[]);
                }
            }
        }
        if proc != 0 {
            let p = &mut procs[(proc - 1) as usize];
            if vdispatch(seam, p, 0x228, &[]) == a1 {
                vdispatch(seam, p, 0x230, &[]);
                if global_bit1_clear {
                    vdispatch(seam, p, 0x24, &[a_id, 1]);
                }
            }
        }
        if seam_call(seam, SUB_ID, a, &[]) == a1 {
            seam_call(seam, SUB_CALL, a, &[0, 0, 0, 0, 0, 0]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sweep_empty() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut actors: Vec<Obj> = Vec::new();
        let mut procs: Vec<Obj> = Vec::new();
        und_78cbf0(&mut seam, &mut actors, &[], &mut procs, 0, 0, 0, true);
    }
}
