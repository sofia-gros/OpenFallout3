// WV-D3 bundle B batch 30 (part 2): the large output builder
// 0x007bb350 alone.

use crate::wvd_model::{seam_call, Obj, Seam};

pub const PREP_CALL6: u32 = 0x0079_85d0;
pub const FILL_CALL6: u32 = 0x007b_a000;
pub const LOS_CALL6: u32 = 0x007a_e4a0;
pub const VAL_CALL6: u32 = 0x004b_cca0;
pub const NEXT_CALL6: u32 = 0x006f_6c90;
pub const RATIO_CALL6: u32 = 0x006f_65e0;
pub const SELF_CALL6: u32 = 0x007a_c9b0;
pub const EXTRA_CALL6: u32 = 0x007a_2da0;
pub const GETTYPE_S: u32 = 0xFFFF_01e7;

/// Premises for 0x007bb350: the resolved member ids of the
/// argument object and the values the model cannot compute.
pub struct CtxB350 {
    pub p: i64,
    pub w: i64,
    pub c: i64,
    pub r0: i64,
    pub s: i64,
    pub t: i64,
    pub a_d5: bool,
    pub now: f32,
    pub c_big: f32,
    pub c_t1: f32,
    pub c_t2: f32,
    pub c_elapsed: f32,
    pub c_ratio: f64,
    pub pos_actor: [f32; 3],
    pub pos_target: [f32; 4],
    pub fill_pt: [f32; 3],
    pub stamp_elapsed: f32,
    pub w60_vfn: bool,
    pub c_sub_vf14: bool,
    pub expired: [bool; 2],
}

fn dist(a: [f32; 3], b: [f32; 3]) -> f32 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    (dx * dx + dy * dy + dz * dz).sqrt()
}

/// 0x007bb350 - build the output block. The output (this) and
/// the extra array start zeroed (premise). The argument runs
/// its prepare (0x007985d0). Its members P, W, C, R0, S, T are
/// premises. The actor position is W's (premise); the target
/// position starts as the premise zero point with w 0, or C's
/// position (premise, with w) when C exists. Q is P's word at
/// +0xdc. The flags: when Q exists and its word at +0x00 is 0:
/// when S exists with type (modelled seam) 7: when its word
/// at +0x08 is not 1, the bit (1 << Q's word at +0x04) sets;
/// else the fill call (0x007ba000 with (the argument, Q, 0) -
/// its point is a premise) gives a delta from the actor
/// position with z scaled by 0.10000000149011612: when its
/// squared length is below 1024 the bit sets. When T exists
/// with its word at +0x08 not 1, type 8 and a nonzero word at
/// +0x10: for each of P's five slots at +0x188 matching that
/// word, the bit (1 << (i + 0x11)) sets. When C exists and the
/// target distance (computed for real) is below 589824: when
/// P's word at +0x04 lacks bits 0..1 and P's line check
/// (0x007ae4a0 with (the target, 1, 0)) passes, bit 1 sets.
/// The base 0x10380 always sets. P's kind (word at +0xbc):
/// with its byte at +0x01 clear, its byte at +0x00 clears one
/// bit (0: 0x80, 1: 0x100, 2: 0x200, 3: 0x10000). When P's
/// word at +0xd0 is 2, 0x1000 sets. When S has type 9 with its
/// word at +0x08 neither 1 nor 2, 0x400 sets. The flags store
/// at this +0x04 and their complement at +0x08. This +0x38 is
/// (P's float at +0x78 greater than the premise big constant);
/// +0x20 is (P's word at +0x70 nonzero). With C: +0x10 is (now
/// minus P's stamp float at +0x8c below the first premise
/// limit); +0x14 is (now minus P's float at +0x90 below the
/// second limit and P's byte at +0x6c clear); +0x18 and +0x1c
/// copy P's bytes at +0x6a and +0x6c; +0x0c is (the stamp
/// elapsed - premise - above the premise elapsed constant);
/// +0x24 is (P's byte at +0x6b set). Without C, +0x0c is 1.
/// W's next (0x006f6c90, a seam result): e is its value call
/// (0x004bcca0) or 5 without one; when it exists and differs
/// from P's slot word for e (premise-indexed read at +0x0c),
/// e becomes 6. This +0x2c and extra[2] take e; +0x28 is e
/// when W's member at +0x60 has its virtual (premise), else
/// 6. This +0x30 copies P's word at +0x34. The first set slot
/// of P's five gives extra[0] = index + 0x11. This +0x34
/// copies P's word at +0x1b4. For i in 0..2: with P's word at
/// +0x19c + 4i set and its member expired (premise): the hit
/// test by (i + 0x11): 0x11 compares W's ratio call
/// (0x006f65e0, float bits) times 100.0 (in double) against
/// the premise ratio constant; 0x12 always hits; else never:
/// on a hit extra[1] = i + 0x11 and the loop breaks. This
/// +0x3c is P's call (0x007ac9b0). When R0's word at +0x28 is
/// set, +0x4c is R0's call (0x007a2da0 with W). The second
/// flags start from P's word at +0x88: R0's word at +0xd0
/// positive adds 0x10000; the argument's byte (premise) adds
/// 0x20000; without C or its sub virtual failing (premise),
/// 0x40000 adds. They store at this +0x48.
pub fn und_7bb350(
    seam: Seam,
    this: &mut Obj,
    args: &mut [Obj],
    objs: &mut [Obj],
    extra: &mut [i64; 3],
    a: i64,
    ctx: &CtxB350,
) {
    seam_call(seam, PREP_CALL6, &mut args[(a - 1) as usize], &[]);
    let p = &objs[(ctx.p - 1) as usize];
    let q = p.word(0xdc) as i64;
    let mut flags: u32 = 0;
    if q != 0 && objs[(q - 1) as usize].word(0x00) == 0 {
        let s_ok = ctx.s != 0;
        if s_ok && seam_call(seam, GETTYPE_S, &mut objs[(ctx.s - 1) as usize], &[]) == 7 {
            if objs[(ctx.s - 1) as usize].word(0x08) != 1 {
                flags |= 1 << objs[(q - 1) as usize].word(0x04);
            }
        } else {
            seam_call(seam, FILL_CALL6, &mut args[(a - 1) as usize], &[q, 0]);
            let mut delta = [
                ctx.fill_pt[0] - ctx.pos_actor[0],
                ctx.fill_pt[1] - ctx.pos_actor[1],
                ctx.fill_pt[2] - ctx.pos_actor[2],
            ];
            delta[2] *= 0.10000000149011612f32;
            let sq = delta[0] * delta[0] + delta[1] * delta[1] + delta[2] * delta[2];
            if sq < 1024.0 {
                flags |= 1 << objs[(q - 1) as usize].word(0x04);
            }
        }
    }
    if ctx.t != 0 {
        let t08 = objs[(ctx.t - 1) as usize].word(0x08);
        let t10v = objs[(ctx.t - 1) as usize].word(0x10);
        if t08 != 1
            && seam_call(seam, GETTYPE_S, &mut objs[(ctx.t - 1) as usize], &[]) == 8
            && t10v != 0
        {
            let t10 = t10v;
            for i in 0..5usize {
                let s = objs[(ctx.p - 1) as usize].word(0x188 + 4 * i) as i64;
                if s != 0 && objs[(s - 1) as usize].word(0x00) == t10 {
                    flags |= 1 << (i + 0x11);
                }
            }
        }
    }
    if ctx.c != 0 {
        let tp = [ctx.pos_target[0], ctx.pos_target[1], ctx.pos_target[2]];
        if dist(tp, ctx.pos_actor) < 589824.0 {
            if objs[(ctx.p - 1) as usize].word(0x04) & 3 == 0 {
                if seam_call(seam, LOS_CALL6, &mut objs[(ctx.p - 1) as usize], &[1, 0]) != 0 {
                    flags |= 2;
                }
            }
        }
    }
    flags |= 0x10380;
    let k = objs[(ctx.p - 1) as usize].word(0xbc) as i64;
    if k != 0 && objs[(k - 1) as usize].byte(0x01) == 0 {
        match objs[(k - 1) as usize].byte(0x00) {
            0 => flags &= !0x80,
            1 => flags &= !0x100,
            2 => flags &= !0x200,
            3 => flags &= !0x10000,
            _ => {}
        }
    }
    if objs[(ctx.p - 1) as usize].word(0xd0) == 2 {
        flags |= 0x1000;
    }
    if ctx.s != 0 {
        let s08 = objs[(ctx.s - 1) as usize].word(0x08);
        if seam_call(seam, GETTYPE_S, &mut objs[(ctx.s - 1) as usize], &[]) == 9
            && s08 != 1
            && s08 != 2
        {
            flags |= 0x400;
        }
    }
    this.set_word(0x04, flags);
    this.set_word(0x08, !flags);
    let p78 = objs[(ctx.p - 1) as usize].f32_at(0x78);
    this.set_word(0x38, (p78 > ctx.c_big) as u32);
    this.set_word(0x20, (objs[(ctx.p - 1) as usize].word(0x70) != 0) as u32);
    if ctx.c != 0 {
        let t1 = ctx.now - objs[(ctx.p - 1) as usize].f32_at(0x8c);
        this.set_word(0x10, (t1 < ctx.c_t1) as u32);
        let t2 = ctx.now - objs[(ctx.p - 1) as usize].f32_at(0x90);
        let ok = t2 < ctx.c_t2 && objs[(ctx.p - 1) as usize].byte(0x6c) == 0;
        this.set_word(0x14, ok as u32);
        this.set_word(0x18, objs[(ctx.p - 1) as usize].byte(0x6a) as u32);
        this.set_word(0x1c, objs[(ctx.p - 1) as usize].byte(0x6c) as u32);
        this.set_word(0x0c, (ctx.stamp_elapsed > ctx.c_elapsed) as u32);
        this.set_word(0x24, (objs[(ctx.p - 1) as usize].byte(0x6b) != 0) as u32);
    } else {
        this.set_word(0x0c, 1);
    }
    let w2 = seam_call(seam, NEXT_CALL6, &mut objs[(ctx.w - 1) as usize], &[]);
    let mut e = if w2 != 0 {
        seam_call(seam, VAL_CALL6, &mut objs[(w2 - 1) as usize], &[])
    } else {
        5
    };
    if w2 != 0 {
        let slot = objs[(ctx.p - 1) as usize].word(0x0c + 4 * (e.max(0) as usize)) as i64;
        if w2 != slot {
            e = 6;
        }
    }
    this.set_word(0x2c, e as u32);
    extra[2] = e;
    this.set_word(0x28, if ctx.w60_vfn { e } else { 6 } as u32);
    this.set_word(0x30, objs[(ctx.p - 1) as usize].word(0x34));
    for j in 0..5usize {
        if objs[(ctx.p - 1) as usize].word(0x188 + 4 * j) != 0 {
            extra[0] = (j + 0x11) as i64;
            break;
        }
    }
    this.set_word(0x34, objs[(ctx.p - 1) as usize].word(0x1b4));
    for i in 0..2usize {
        if objs[(ctx.p - 1) as usize].word(0x19c + 4 * i) != 0 && ctx.expired[i] {
            let hit = match i + 0x11 {
                0x11 => {
                    let rb = seam_call(seam, RATIO_CALL6, &mut objs[(ctx.w - 1) as usize], &[]);
                    (f32::from_bits(rb as u32) as f64) * 100.0 < ctx.c_ratio
                }
                0x12 => true,
                _ => false,
            };
            if hit {
                extra[1] = (i + 0x11) as i64;
                break;
            }
        }
    }
    let v = seam_call(seam, SELF_CALL6, &mut objs[(ctx.p - 1) as usize], &[]);
    this.set_word(0x3c, v as u32);
    if objs[(ctx.r0 - 1) as usize].word(0x28) != 0 {
        let v = seam_call(seam, EXTRA_CALL6, &mut objs[(ctx.r0 - 1) as usize], &[ctx.w]);
        this.set_word(0x4c, v as u32);
    }
    let mut f2 = objs[(ctx.p - 1) as usize].word(0x88);
    if (objs[(ctx.r0 - 1) as usize].word(0xd0) as i32) > 0 {
        f2 |= 0x10000;
    }
    if ctx.a_d5 {
        f2 |= 0x20000;
    }
    if ctx.c == 0 || !ctx.c_sub_vf14 {
        f2 |= 0x40000;
    }
    this.set_word(0x48, f2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_base() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut this = Obj::new(None);
        let mut extra = [0i64; 3];
        let ctx = CtxB350 {
            p: 1,
            w: 1,
            c: 0,
            r0: 1,
            s: 0,
            t: 0,
            a_d5: false,
            now: 0.0,
            c_big: 0.0,
            c_t1: 0.0,
            c_t2: 0.0,
            c_elapsed: 0.0,
            c_ratio: 0.0,
            pos_actor: [0.0; 3],
            pos_target: [0.0; 4],
            fill_pt: [0.0; 3],
            stamp_elapsed: 0.0,
            w60_vfn: false,
            c_sub_vf14: false,
            expired: [false; 2],
        };
        und_7bb350(
            &mut seam, &mut this, &mut [Obj::new(None)], &mut [Obj::new(None)], &mut extra, 1,
            &ctx,
        );
        assert_eq!(this.word(0x04), 0x10380);
        assert_eq!(this.word(0x0c), 1);
    }
}
