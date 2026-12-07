// WV-D3 bundle B batch 27 (part 2b): the tail of 0x007b1790,
// split out of wvd3_dv.rs for the file-size limit. Called by
// und_7b1790 with the reference id.

use crate::wvd3_dv::Ctx1790;
use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const HEAP_FREE11: u32 = 0x0086_ba60;
pub const SUB_CALL_W: u32 = 0x0079_9260;
pub const CLEAR_CALL_W: u32 = 0x007a_c860;
pub const DELAYED_CALL_W: u32 = 0x007a_d2f0;
pub const GATE_CALL_W: u32 = 0x007a_c880;
pub const RANGE_CALL_W: u32 = 0x007a_c920;
pub const RESET_CALL_W: u32 = 0x007a_ec10;
pub const STANCE_CALL_W: u32 = 0x0045_c200;
pub const RAND_CALL_W: u32 = 0x0044_a330;
pub const TIMER_QUERY_W: u32 = 0x0079_8330;
pub const TIMER_DONE_W: u32 = 0x0073_bc30;
pub const STANCE_SET_W: u32 = 0x0079_9960;
pub const HANDLER_CALL_W: u32 = 0x007b_7110;
pub const ALIVE_CALL_W: u32 = 0x006f_cad0;
pub const DIST_CALL_W: u32 = 0x004c_0e90;
pub const GETFLAG_S: u32 = 0xFFFF_01d9;
pub const HASREF_S: u32 = 0xFFFF_01da;
pub const START_S: u32 = 0xFFFF_01d8;

/// The tail of 0x007b1790 (see wvd3_dv.rs for the full trace):
/// the state evaluation, the height field, the alive check,
/// the proximity timer, the final delayed call and the stored
/// target update.
#[allow(clippy::too_many_arguments)]
pub fn und_7b1790_tail(
    seam: Seam,
    this: &mut Obj,
    heap: &mut Obj,
    own: &mut Obj,
    handler: &mut Obj,
    refs: &mut [Obj],
    objects: &mut [Obj],
    positions: &[[f32; 3]],
    ctx: &Ctx1790,
    id: i64,
) {
    let tgt = ctx.tgt_id;
    let ref_id = ctx.ref_id;
    let bc = this.word(0xbc) as i64;
    if bc != 0 {
        let bct = objects[(bc - 1) as usize].word(0x00);
        if bct == 3 && objects[(bc - 1) as usize].f32_at(0x14) as i64 != id {
            seam_call(seam, DELAYED_CALL_W, this, &[1]);
        }
        if seam_call(seam, HASREF_S, &mut objects[(bc - 1) as usize], &[]) != 0 {
            for i in 0..4 {
                objects[(bc - 1) as usize].set_f32(0x08 + 4 * i, ctx.bc_refpos[i]);
            }
        }
        let dist_bits = seam_call(seam, DIST_CALL_W, &mut objects[(bc - 1) as usize], &[ref_id]);
        let dist = f32::from_bits(dist_bits as u32);
        let mut bl = 0i64;
        let type_ok = bct == 0 || bct == 1;
        if type_ok
            && tgt != 0
            && seam_call(seam, GETFLAG_S, own, &[0x19]) != 0
            && seam_call(seam, GETFLAG_S, own, &[0x1a]) == 0
        {
            bl = 1;
            objects[(bc - 1) as usize].set_byte(0x20, 1);
        } else {
            let f1c = objects[(bc - 1) as usize].f32_at(0x1c);
            let f18 = objects[(bc - 1) as usize].f32_at(0x18);
            if f1c > f18 && seam_call(seam, GATE_CALL_W, this, &[]) != 0 {
                let xb = seam_call(seam, RANGE_CALL_W, this, &[]);
                let x = f32::from_bits(xb as u32);
                if objects[(bc - 1) as usize].byte(0x20) != 0 {
                    if dist > x * x {
                        objects[(bc - 1) as usize].set_byte(0x20, 0);
                    }
                } else if dist < x * x {
                    objects[(bc - 1) as usize].set_byte(0x20, 1);
                }
            } else {
                objects[(bc - 1) as usize].set_byte(0x20, 0);
                let f18 = objects[(bc - 1) as usize].f32_at(0x18);
                if dist < f18 * f18 {
                    objects[(bc - 1) as usize].set_byte(0x20, 1);
                }
            }
        }
        match bct {
            0 => {
                if objects[(bc - 1) as usize].byte(0x20) != 0 && bl == 0 {
                    seam_call(seam, CLEAR_CALL_W, this, &[]);
                    seam_call(seam, SUB_CALL_W, own, &[]);
                }
            }
            1 => {
                if own.byte(0xd4) != 0 {
                    let r4 = objects[(bc - 1) as usize].word(0x04) as i64;
                    if r4 != 0 && vdispatch(seam, &mut objects[(r4 - 1) as usize], 0x100, &[]) != 0
                    {
                        let a = ctx.table_val;
                        if dist < ctx.table_val * a {
                            let stance =
                                seam_call(seam, STANCE_CALL_W, &mut objects[(r4 - 1) as usize], &[]);
                            let ref_stance =
                                seam_call(seam, STANCE_CALL_W, &mut refs[(ref_id - 1) as usize], &[]);
                            if stance != ref_stance {
                                if seam_call(seam, TIMER_QUERY_W, this, &[0x1ec]) == 0 {
                                    let (lo, hi) = if r4 == ctx.player_ref {
                                        (0.5f32, 1.0f32)
                                    } else {
                                        (0.1f32, 0.5f32)
                                    };
                                    let dur = seam_call(
                                        seam,
                                        RAND_CALL_W,
                                        heap,
                                        &[lo.to_bits() as i64, hi.to_bits() as i64],
                                    );
                                    seam_call(seam, START_S, this, &[0x1ec, dur]);
                                } else if seam_call(seam, TIMER_DONE_W, this, &[0x1ec]) != 0 {
                                    seam_call(seam, STANCE_SET_W, own, &[stance]);
                                    this.set_f32(0x1ec, 0.0);
                                }
                            } else {
                                this.set_f32(0x1ec, 0.0);
                            }
                        } else if own.byte(0xc7) != 0 {
                            seam_call(seam, STANCE_SET_W, own, &[0]);
                        }
                    }
                }
            }
            _ => {}
        }
    }
    let s78 = this.f32_at(0x78);
    if !ctx.flf4_flag4 {
        if this.f32_at(0x78) > ctx.big_f || (this.word(0x88) & 0x100) != 0 {
            let v = positions[(ref_id - 1) as usize];
            let fb8 = own.f32_at(0xb8);
            let res = seam_call(
                seam,
                HANDLER_CALL_W,
                handler,
                &[
                    v[0].to_bits() as i64,
                    v[1].to_bits() as i64,
                    v[2].to_bits() as i64,
                    ref_id,
                    0,
                    0,
                    fb8.to_bits() as i64,
                    0,
                ],
            );
            this.set_f32(0x78, f32::from_bits(res as u32));
            if this.f32_at(0x78) >= ctx.big_f && s78 < ctx.big_f {
                own.set_f32(0xb8, -1.0);
            }
        } else {
            this.set_f32(0x78, 0.0);
        }
    }
    if (this.f32_at(0x9c) as f64) != -3.4028234663852886e+38f64 {
        if seam_call(seam, ALIVE_CALL_W, &mut refs[(ref_id - 1) as usize], &[]) == 0 {
            this.set_f32(0x9c, f32::MIN);
        }
    }
    if tgt != 0 && this.f32_at(0x60) > 0.0 {
        let dd = this.f32_at(0x60) as f64;
        if (ctx.pos_dist as f64) < dd * dd {
            this.set_f32(0x218, -1.0);
        }
    }
    if this.byte(0x6f) != 0
        || (this.f32_at(0x218) != 0.0 && ctx.now - this.f32_at(0x214) > this.f32_at(0x218))
    {
        seam_call(seam, RESET_CALL_W, this, &[]);
    }
    seam_call(seam, DELAYED_CALL_W, this, &[0]);
    if this.word(0xd4) != 0 {
        let e = ctx.now - this.f32_at(0xd8);
        if e > ctx.span_f {
            this.set_word(0xd4, 0);
        }
    }
    this.set_word(0x1b8, ctx.tgt_id as u32);
}
