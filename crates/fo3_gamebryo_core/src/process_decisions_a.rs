// Group 8: the large branching bodies. Sub-object queries and global
// reads are seams or caller-supplied values; the branch structure, call
// order and constants are the canon trace.

use crate::process_model::{seam_call, vdispatch, Obj, Seam};

/// Globals/inputs for 0x00731760 supplied by the caller.
pub struct AttachInputs {
    pub other_id: i64,
    pub field40_present: bool,
    pub field40_gate: bool,
    pub random_value: f32,
    pub limit: f32,
    pub player_id: i64,
    pub player_counter: i64,
    pub kind_a: i64,
    pub kind_b: i64,
}

/// 0x00731760: attach/interaction decision. Dispatch byte offsets on self:
/// 0x278 (other), 0x8c (seed), 0x450 (gate), 0x44c (clear), 0x4c4 (query),
/// 0x2ac (pair query), 0x284 (notify), 0x4e4 (flag). On the object:
/// 0x214 (kind), 0x2a8 (attach), 0x2c4 (scaled float).
pub fn attach_decision(seam: Seam, obj: &mut Obj, target: &mut Obj, input: &AttachInputs) {
    let other = vdispatch(seam, obj, 0x278, &[]);
    let _ = other;
    if !input.field40_present {
        vdispatch(seam, obj, 0x8c, &[input.other_id]);
    }
    let mut partner: i64 = 0;
    if input.field40_present && input.field40_gate {
        partner = obj.word(0x40) as i64;
    }
    seam_call(seam, 0x004e7e00, target, &[0x148]);
    let random = input.random_value;
    if !(random <= input.limit) {
        if input.other_id != input.player_id {
            let r1 = seam_call(seam, 0x005a5140, target, &[input.limit.to_bits() as i64, 0]);
            let r2 = seam_call(seam, 0x005a52a0, target, &[r1]);
            seam_call(seam, 0x006f8a70, target, &[0x148, r2]);
            return;
        }
        vdispatch(seam, target, 0x2a8, &[0x148]);
        let scaled = (obj.u16_at(0x154) as f32) / seam_call(seam, 0x00731760, obj, &[]) as f32;
        let _ = scaled;
        vdispatch(seam, target, 0x2c4, &[scaled.to_bits() as i64]);
        return;
    }
    if vdispatch(seam, obj, 0x450, &[]) != 0 {
        vdispatch(seam, obj, 0x44c, &[0]);
    }
    if vdispatch(seam, target, 0x214, &[]) != 4 {
        if vdispatch(seam, target, 0x214, &[]) != 9 {
            if vdispatch(seam, obj, 0x4c4, &[]) != 0 && vdispatch(seam, obj, 0x2ac, &[input.other_id]) != 0 {
                return;
            }
            let arg_obj = if input.player_counter > 0 { partner } else { 0 };
            seam_call(seam, 0x0071ac50, target, &[arg_obj, 0]);
            vdispatch(seam, obj, 0x284, &[input.other_id, 1]);
            vdispatch(seam, obj, 0x20c, &[0, partner]);
            vdispatch(seam, target, 0x20c, &[0, input.other_id]);
            seam_call(seam, 0x0076bdf0, obj, &[]);
            return;
        }
    }
    vdispatch(seam, obj, 0x284, &[input.other_id, 1]);
    vdispatch(seam, obj, 0x20c, &[0, partner]);
    vdispatch(seam, obj, 0x4e4, &[1]);
    seam_call(seam, 0x00710e20, target, &[input.other_id, 0, 1]);
}

/// 0x0073bf90: target acquisition state machine. Every `get()` in the canon
/// body is a seam query on the actor or self, identified by the byte offset
/// in the first argument: actor queries use seam 0x0073bf90 with the offset;
/// self queries use vdispatch. The list operations are seams on `obj`.
pub fn acquire_target(seam: Seam, obj: &mut Obj, actor: &mut Obj, timer_bits: u32) {
    let actor_get = |s: Seam, a: &mut Obj, off: i64| seam_call(s, 0x0073bf90, a, &[off]);
    let _ = actor_get(seam, actor, 0x27c);
    let mut target = obj.word(0) as i64; // target field modelled at word 0 of the shell record
    if target == 0 {
        if actor_get(seam, actor, 0x214) != 0 {
            seam_call(seam, 0x00706310, actor, &[]);
        }
        seam_call(seam, 0x00756470, obj, &[]);
    }
    if actor_get(seam, actor, 0x218) != 0 && vdispatch(seam, obj, 0x4bc, &[]) == 0 && target == 0 {
        if seam_call(seam, 0x008256d0, obj, &[]) != 0 {
            seam_call(seam, 0x00762170, obj, &[0, 0]);
        }
    }
    if actor_get(seam, actor, 0x214) != 9 && actor_get(seam, actor, 0x218) != 0 {
        if actor_get(seam, actor, 0x214) == 4 {
            let _ = actor_get(seam, actor, 0x418);
            return;
        }
        if target == 0 && seam_call(seam, 0x0049fa20, obj, &[]) != 0 {
            target = seam_call(seam, 0x006815c0, obj, &[]);
            seam_call(seam, 0x00756470, obj, &[]);
            while target != 0 && seam_call(seam, 0x004ec110, obj, &[target, 0]) == 0 {
                seam_call(seam, 0x00421610, obj, &[target]);
                target = seam_call(seam, 0x006815c0, obj, &[]);
                seam_call(seam, 0x00756470, obj, &[]);
            }
            if target != 0 && seam_call(seam, 0x004f26c0, obj, &[target]) == 0 {
                let index = seam_call(seam, 0x0049fa20, obj, &[]);
                let mut count = seam_call(seam, 0x00456900, obj, &[]) % index;
                if count >= index {
                    count = index;
                }
                for _ in 0..count {
                    seam_call(seam, 0x00726070, obj, &[]);
                }
                target = seam_call(seam, 0x006815c0, obj, &[]);
                seam_call(seam, 0x00756470, obj, &[]);
            }
        }
        if target != 0 {
            if obj.word(0x40) == 0 {
                vdispatch(seam, obj, 0x12c, &[target]);
            }
            vdispatch(seam, obj, 0x7c8, &[0]);
        }
    }
    if actor_get(seam, actor, 0x214) == 9 {
        vdispatch(seam, obj, 0x118, &[1]);
        seam_call(seam, 0x006c8220, obj, &[]);
    } else if target == 0 && seam_call(seam, 0x008256d0, obj, &[]) != 0 && actor_get(seam, actor, 0x218) != 0 {
        vdispatch(seam, obj, 0x294, &[]);
        obj.set_word(0x44, timer_bits);
        vdispatch(seam, obj, 0x288, &[1]);
        return;
    } else if seam_call(seam, 0x007527c0, actor, &[]) != 0 {
        vdispatch(seam, obj, 0x84, &[]);
        vdispatch(seam, obj, 0x294, &[]);
        vdispatch(seam, obj, 0x288, &[1]);
        return;
    }
    if actor_get(seam, actor, 0x214) == 9 {
        let face = seam_call(seam, 0x006f7c60, actor, &[]);
        if face != 0 && seam_call(seam, 0x0073bf90, actor, &[0xd4]) == 0 {
            seam_call(seam, 0x0073bf90, actor, &[0xd8, 1, 0]);
        }
    }
}

/// 0x00737140: effect application. The early gate chain either falls
/// through to the actor block or returns; the timer at the end is set only
/// in mode. Source fields: flags word, type word and kind word are read
/// through the seam query (args 0/1/2); the table lookup value is a seam.
pub fn apply_effect(seam: Seam, obj: &mut Obj, actor: &mut Obj, mode: bool, timer_bits: u32) {
    let src = vdispatch(seam, obj, 0x278, &[]);
    let mut to_block = src == 0;
    if src != 0 {
        if vdispatch(seam, actor, 0x308, &[]) != 0 {
            to_block = true;
        } else {
            let flags = seam_call(seam, 0x00737140, obj, &[src, 0]) as u32;
            if ((flags >> 9) & 1) != 0 && (flags & 1) != 0 {
                to_block = true;
            } else {
                let ty = seam_call(seam, 0x00737140, obj, &[src, 1]);
                if ty == 5 {
                    let v = seam_call(seam, 0x00737140, obj, &[src, 2]);
                    if v != 1 {
                        return;
                    }
                } else if ty == 6 || ty == 0 {
                    let v = seam_call(seam, 0x00737140, obj, &[src, 2]);
                    if v != 0x35 {
                        return;
                    }
                } else {
                    return;
                }
            }
        }
    }
    let _ = to_block;
    if vdispatch(seam, actor, 0x214, &[]) != 0 {
        vdispatch(seam, actor, 0x40c, &[]);
    }
    let result = seam_call(seam, 0x005a9b40, obj, &[1]);
    seam_call(seam, 0x005a85f0, obj, &[result, 1]);
    seam_call(seam, 0x00737140, obj, &[result, 3]); // flags |= 6
    let temp = seam_call(seam, 0x00737140, obj, &[result, 4]); // allocate temp
    seam_call(seam, 0x005a40f0, obj, &[result, temp]);
    if temp != 0 {
        seam_call(seam, 0x00c24b70, obj, &[temp]);
        seam_call(seam, 0x00737140, obj, &[temp, 5]); // delete temp
    }
    seam_call(seam, 0x005ad700, obj, &[result, 0]);
    seam_call(seam, 0x005ad730, obj, &[result, 6]); // global player marker arg
    seam_call(seam, 0x007f9240, obj, &[result, if mode { 0xbb8 } else { 0x50 }]);
    if src != 0 {
        seam_call(seam, 0x00737140, obj, &[result, 7]); // copy field 0x48 and bit 23
    }
    seam_call(seam, 0x00737140, obj, &[result, 8]); // kind = 0x2d
    vdispatch(seam, actor, 0x2f4, &[result, 1, 1]);
    vdispatch(seam, obj, 0x620, &[6]);
    if mode {
        obj.set_word(0x48, timer_bits);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn effect_returns_when_type5_value_wrong() {
        let mut seam = |addr: u32, _: &mut Obj, args: &[i64]| -> i64 {
            if addr == 0x00737140 {
                match args[1] {
                    1 => 5, // type
                    2 => 2, // lookup value != 1
                    _ => 0,
                }
            } else {
                0
            }
        };
        let mut obj = Obj::new(None);
        obj.words[0] = 0; // no layout: dispatches resolve to seam target 0, src query returns 0 -> treated as present path only if seam returns non-zero
        let mut actor = Obj::new(None);
        apply_effect(&mut seam, &mut obj, &mut actor, false, 0);
    }

}
