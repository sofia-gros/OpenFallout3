// WV-D3 bundle B batch 27 (part 2): the large per-frame
// routine 0x007b1790 alone.

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const HEAP_FREE11: u32 = 0x0086_ba60;
pub const FINDER_DETECT: u32 = 0x007a_3f10;
pub const Q_CALL_V: u32 = 0x0059_9900;
pub const CHECK_CALL_V: u32 = 0x0079_95c0;
pub const SUB_CALL_W: u32 = 0x0079_9260;
pub const SIBLING_CALL_W: u32 = 0x007a_bbe0;
pub const TIMER_CALL_W: u32 = 0x007b_0d80;
pub const PROBE_CALL_W: u32 = 0x007b_87e0;
pub const FIND_CALL_W: u32 = 0x007a_0ac0;
pub const FIND_CALL_W2: u32 = 0x007a_3360;
pub const APPLY_CALL_W: u32 = 0x007a_d0d0;
pub const APPLY_CALL_W2: u32 = 0x007a_d1e0;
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

/// Premises for 0x007b1790: resolved object ids, the global
/// time and constants, and the sub-results that the model
/// cannot compute itself.
pub struct Ctx1790 {
    pub ref_id: i64,
    pub tgt_id: i64,
    pub now: f32,
    pub limit_f: f32,
    pub abc_flag: bool,
    pub f6fc7c: bool,
    pub c384: f32,
    pub c768: f32,
    pub c1024: f32,
    pub big_f: f32,
    pub span_f: f32,
    pub table_val: f32,
    pub player_ref: i64,
    pub dc: i64,
    pub dc_i6c: i64,
    pub dc_contains: bool,
    pub flf4_flag4: bool,
    pub q_id: i64,
    pub det_vx: f32,
    pub det_f68: bool,
    pub det_f69: bool,
    pub bc_refpos: [f32; 4],
    pub pos_dist: f32,
}

/// 0x007b1790 - the per-frame target evaluation. The owner
/// object (premise) holds the two references (words at +0xbc
/// and +0xc0; a reference's id is the word at its +0x00,
/// premise). The state object bc is this word at +0xbc (in the
/// objects pool; premise member offsets: type +0x00, r4 +0x04,
/// position +0x08 with w at +0x14, f18 +0x18, f1c +0x1c, b1
/// byte +0x20). Trace: when the target exists and its id
/// differs from the reference's: if the byte at this +0x6c is
/// clear: when the byte at +0x68 is set, the owner's float at
/// +0xb8 becomes -1.0; the +0x6c byte sets. Else it clears.
/// With a target: when the owner's byte at +0xc5 is set or the
/// stored target (this word at +0x1b8) differs: the finder
/// detection (0x007a3f10 with (reference, target); the out
/// value, the +0x8c float and the +0x68/+0x69 bytes are its
/// results - the out starts at -100 in the source) fills the
/// word at this +0x64, and the owner's +0xc5 byte clears.
/// m1 = -1. When the +0x69 byte is set: the +0x90 float takes
/// the time; the target position fills the triple at +0x7c
/// (premise positions); the owner's query object (0x00599900,
/// premise id): when absent or its word at +0x14 is not 0xd,
/// the byte at +0x6b takes -1 and +0x6e clears; when +0x69
/// still set and +0x6a clear, the owner's check (0x007995c0
/// with 0x18) may set its +0xb8 float to -1.0. When the time
/// minus the +0x90 float is not below the premise limit and
/// the +0x6b byte equals -1, it clears. Without a target: the
/// word at +0x64 and m1 are -1, the +0x69 byte clears, the
/// +0x8c and +0x90 floats take the float minimum, and +0x6b
/// takes -1. The sibling (0x007abbe0 on this) runs. The timer
/// pair at +0x1f4/+0x1f8: with a nonzero span, when the time
/// minus the stamp exceeds it, the call (0x007b0d80 with 0)
/// runs and the span clears; with a zero span, when the dc
/// premise object exists, its index differs from m1 and its
/// contains check fails, the stamp takes the time and the
/// span 2.0. The state acquisition: when the premise global
/// flag is set and (no state or its type is 2): the three
/// premise ranges (doubled when the probe (0x007b87e0 with the
/// reference) succeeds; the third is raised to the second
/// plus 256 when larger); with the second global flag, the
/// finder's search (0x007a0ac0 with (reference, the qualified
/// r4 or 0 - the r4 qualifies when its virtual at byte offset
/// 0x100 succeeds - and the third range)) result is applied
/// (0x007ad0d0 with (result, 2, first, second)) or, with no
/// result, the state is freed (0x0086ba60) and cleared; without
/// it, the finder's other search (0x007a3360) and apply
/// (0x007ad1e0) likewise. When the global flag is clear and
/// the state's type is 2, the clear call (0x007ac860 on this)
/// runs. With a state: when its type is 3 and its position w
/// (as an integer) differs from the reference id, the delayed
/// call (0x007ad2f0 with 1) runs on this. When it has a
/// reference (modelled seam), its position takes the premise
/// reference position. The distance (0x004c0e90 on the state
/// with (the reference position, the (1, 1, 0.25) scale) -
/// returned as float bits) drives b1: when the type is 0 or 1,
/// a target exists and the owner's flags (modelled seam) 0x19
/// is set and 0x1a clear, b1 sets directly; else when f1c
/// exceeds f18 and the gate (0x007ac880 on this) passes, the
/// range (0x007ac920, float bits) squared is the hysteresis
/// threshold; else b1 is set when the distance is below f18
/// squared. Type 0: with b1 set and not the direct path, the
/// clear call and the owner's reset (0x00799260) run. Type 1:
/// with the owner's byte at +0xd4 set, the state's r4 present
/// and its virtual passing, when the distance is below the
/// premise table value squared: the stances (0x0045c200) of
/// r4 and the reference are compared; on a difference, the
/// timer member at +0x1ec (folded): when not running
/// (0x00798330), it starts (modelled seam) with a random
/// duration (0x0044a330 with (0.5, 1.0) for the premise player
/// reference, else (0.1, 0.5)); when done (0x0073bc30), the
/// owner's stance set (0x00799960 with the stance) runs and
/// the timer value clears; on equal stances the timer value
/// clears; outside the distance, when the owner's byte at
/// +0xc7 is set, the stance set runs with 0. The height field
/// at this +0x78: when the owner's flag-4 premise is clear:
/// when the field exceeds the premise big value or the word
/// at +0x88 has bit 0x100, the handler (premise object) runs
/// (0x007b7110 with (the reference position, the reference, 0,
/// 0, the owner's +0xb8 float, 0), float bits result); a
/// crossing upward sets the owner's +0xb8 to -1.0; otherwise
/// the field zeroes. The float at +0x9c: when not the float
/// minimum (compared as double, as written) and the reference
/// is not alive (0x006fcad0), it takes the minimum. With a
/// target and the float at +0x60 positive, when the premise
/// position distance is below its square, the float at +0x218
/// becomes -1.0. When the byte at +0x6f is set, or the +0x218
/// float is nonzero and the time minus the +0x214 stamp
/// exceeds it, the reset (0x007aec10 on this) runs. The
/// delayed call (0x007ad2f0 with 0) runs. When the word at
/// +0xd4 is set and the time minus the float at +0xd8 exceeds
/// the premise span, it clears. Finally the stored target
/// takes the target.
#[allow(clippy::too_many_arguments)]
pub fn und_7b1790(
    seam: Seam,
    this: &mut Obj,
    heap: &mut Obj,
    own: &mut Obj,
    finder: &mut Obj,
    handler: &mut Obj,
    refs: &mut [Obj],
    objects: &mut [Obj],
    positions: &[[f32; 3]],
    ctx: &Ctx1790,
) {
    let ref_id = ctx.ref_id;
    let tgt = ctx.tgt_id;
    let id = refs[(ref_id - 1) as usize].word(0x00) as i64;
    if tgt != 0 && id != refs[(tgt - 1) as usize].word(0x00) as i64 {
        if this.byte(0x6c) == 0 {
            if this.byte(0x68) != 0 {
                own.set_f32(0xb8, -1.0);
            }
            this.set_byte(0x6c, 1);
        }
    } else {
        this.set_byte(0x6c, 0);
    }
    let mut m1: i64;
    if tgt != 0 {
        if own.byte(0xc5) != 0 || this.word(0x1b8) as i64 != tgt {
            let out = seam_call(seam, FINDER_DETECT, finder, &[ref_id, tgt]);
            this.set_f32(0x8c, ctx.det_vx);
            this.set_byte(0x68, ctx.det_f68 as u8);
            this.set_byte(0x69, ctx.det_f69 as u8);
            this.set_word(0x64, out as u32);
            own.set_byte(0xc5, 0);
        }
        m1 = -1;
        if this.byte(0x69) != 0 {
            this.set_f32(0x90, ctx.now);
            let v = positions[(tgt - 1) as usize];
            this.set_f32(0x7c, v[0]);
            this.set_f32(0x80, v[1]);
            this.set_f32(0x84, v[2]);
            let q = ctx.q_id;
            if q == 0 || objects[(q - 1) as usize].word(0x14) != 0xd {
                this.set_byte(0x6b, m1 as u8);
                this.set_byte(0x6e, 0);
            }
            if this.byte(0x69) != 0 && this.byte(0x6a) == 0 {
                if seam_call(seam, CHECK_CALL_V, own, &[0x18]) != 0 {
                    own.set_f32(0xb8, -1.0);
                }
            }
        }
        let d = ctx.now - this.f32_at(0x90);
        if !(d < ctx.limit_f) && this.byte(0x6b) == m1 as u8 {
            this.set_byte(0x6b, 0);
        }
    } else {
        let mx = f32::MIN;
        m1 = -1;
        this.set_word(0x64, m1 as u32);
        this.set_byte(0x69, 0);
        this.set_f32(0x8c, mx);
        this.set_f32(0x90, mx);
        this.set_byte(0x6b, m1 as u8);
    }
    seam_call(seam, SIBLING_CALL_W, this, &[]);
    if this.f32_at(0x1f8) != 0.0 {
        if ctx.now - this.f32_at(0x1f4) > this.f32_at(0x1f8) {
            seam_call(seam, TIMER_CALL_W, this, &[0]);
            this.set_f32(0x1f8, 0.0);
        }
    } else if ctx.dc != 0 && ctx.dc_i6c != m1 && !ctx.dc_contains {
        this.set_f32(0x1f4, ctx.now);
        this.set_f32(0x1f8, 2.0);
    }
    if ctx.abc_flag {
        let bc = this.word(0xbc) as i64;
        let bc_type = if bc != 0 {
            objects[(bc - 1) as usize].word(0x00)
        } else {
            0
        };
        if bc == 0 || bc_type == 2 {
            let mut f384 = ctx.c384;
            let mut f768 = ctx.c768;
            let mut f1024 = ctx.c1024;
            if seam_call(seam, PROBE_CALL_W, heap, &[ref_id]) != 0 {
                f384 = 2.0 * f384;
                f768 = 2.0 * f768;
            }
            let t = f768 as f64 + 256.0;
            if t > f1024 as f64 {
                f1024 = t as f32;
            }
            if ctx.f6fc7c {
                let mut q0 = 0i64;
                if bc != 0 {
                    let r4 = objects[(bc - 1) as usize].word(0x04) as i64;
                    if r4 != 0 && vdispatch(seam, &mut objects[(r4 - 1) as usize], 0x100, &[]) != 0 {
                        q0 = r4;
                    }
                }
                let r = seam_call(
                    seam,
                    FIND_CALL_W,
                    finder,
                    &[ref_id, q0, f1024.to_bits() as i64],
                );
                if r != 0 {
                    seam_call(
                        seam,
                        APPLY_CALL_W,
                        heap,
                        &[r, 2, f384.to_bits() as i64, f768.to_bits() as i64],
                    );
                } else {
                    seam_call(seam, HEAP_FREE11, heap, &[bc]);
                    this.set_word(0xbc, 0);
                }
            } else {
                let r = seam_call(seam, FIND_CALL_W2, finder, &[ref_id]);
                if r != 0 {
                    seam_call(
                        seam,
                        APPLY_CALL_W2,
                        heap,
                        &[r, 2, f384.to_bits() as i64, f768.to_bits() as i64],
                    );
                } else {
                    seam_call(seam, HEAP_FREE11, heap, &[bc]);
                    this.set_word(0xbc, 0);
                }
            }
        }
    } else {
        let bc = this.word(0xbc) as i64;
        if bc != 0 && objects[(bc - 1) as usize].word(0x00) == 2 {
            seam_call(seam, CLEAR_CALL_W, this, &[]);
        }
    }
    crate::wvd3_dv2::und_7b1790_tail(
        seam, this, heap, own, handler, refs, objects, positions, ctx, id,
    );
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runs_no_target() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut this = Obj::new(None);
        let mut heap = Obj::new(None);
        let mut own = Obj::new(None);
        let mut finder = Obj::new(None);
        let mut handler = Obj::new(None);
        let mut refs = vec![Obj::new(None)];
        let ctx = Ctx1790 {
            ref_id: 1,
            tgt_id: 0,
            now: 0.0,
            limit_f: 0.0,
            abc_flag: false,
            f6fc7c: false,
            c384: 0.0,
            c768: 0.0,
            c1024: 0.0,
            big_f: 0.0,
            span_f: 0.0,
            table_val: 0.0,
            player_ref: 0,
            dc: 0,
            dc_i6c: 0,
            dc_contains: false,
            flf4_flag4: true,
            q_id: 0,
            det_vx: 0.0,
            det_f68: false,
            det_f69: false,
            bc_refpos: [0.0; 4],
            pos_dist: 0.0,
        };
        und_7b1790(
            &mut seam, &mut this, &mut heap, &mut own, &mut finder, &mut handler, &mut refs,
            &mut [], &[[0.0; 3]], &ctx,
        );
        assert_eq!(this.word(0x64), -1i32 as u32);
    }
}
