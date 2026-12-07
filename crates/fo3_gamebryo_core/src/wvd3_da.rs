// WV-D3 bundle B batch 11: six routines (0x00799260, 0x007992f0,
// 0x007995e0, 0x00799620, 0x00799680, 0x007996e0).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const FREE_CALL_G1: u32 = 0x0079_8c90;
pub const TARGET_CALL_G1: u32 = 0x006f_8ca0;
pub const TARGET_CALL_G2: u32 = 0x006f_8cd0;
pub const SUB_CALL_G1: u32 = 0x007a_95c0;
pub const STREAM_READ: u32 = 0x006e_0750;
pub const FACTORY_CALL: u32 = 0x007a_b5e0;
pub const HANDLE_CALL: u32 = 0x006f_cb20;
pub const TABLE_LOOKUP: u32 = 0x0045_c6e0;
pub const ID_CHECK: u32 = 0x0054_bf50;
pub const CURVE_VALUE: u32 = 0x0054_bb40;
pub const ACTOR_SCALE: u32 = 0x004e_6d80;
pub const SET_CONTEXT_S: u32 = 0xFFFF_01ac;
pub const OBJ_READ_S: u32 = 0xFFFF_01ad;
pub const OWNER_OF_S: u32 = 0xFFFF_01ae;
pub const CURVE_POINT_S: u32 = 0xFFFF_01b0;

/// 0x00799260 - gate on two flag bits: when the flags word
/// (premise offset) has neither bit 25 nor bit 26, return. Ask
/// the context's manager through the virtual at byte offset
/// 0xb4 (with the context and a flag out-cell, modelled by the
/// premise flag value): when it passes, set the byte at +0x125
/// and return. When the flag is set, run the free call
/// (0x00798c90 with the flag) and return. Otherwise clear bits
/// 25 and 26 of the flags word.
pub fn und_799260(
    seam: Seam,
    this: &mut Obj,
    ctxs: &mut [Obj],
    heap: &mut Obj,
    flags_off: usize,
    ctx: i64,
    flag_value: i64,
) {
    let flags = this.word(flags_off);
    if (flags >> 25) & 1 == 0 && (flags >> 26) & 1 == 0 {
        return;
    }
    if vdispatch(seam, &mut ctxs[(ctx - 1) as usize], 0xb4, &[ctx, flag_value]) != 0 {
        this.set_byte(0x125, 1);
        return;
    }
    if flag_value != 0 {
        seam_call(seam, FREE_CALL_G1, heap, &[flag_value]);
        return;
    }
    this.set_word(flags_off, flags & 0xf9ff_ffff);
}

/// 0x007992f0 - forward a value to the target (word at +0xbc):
/// the call value is the value, with bit 0x400 added when the
/// byte at +0xc7 is set. A non-zero call value goes to the set
/// call (0x006f8ca0); zero goes to the other call (0x006f8cd0
/// with the stored word at +0xc8). The stored word then takes
/// the value.
pub fn und_7992f0(seam: Seam, this: &mut Obj, targets: &mut [Obj], value: i64) {
    let mut call_value = value;
    if this.byte(0xc7) != 0 {
        call_value |= 0x400;
    }
    let target = this.word(0xbc) as i64;
    if call_value != 0 {
        seam_call(seam, TARGET_CALL_G1, &mut targets[(target - 1) as usize], &[call_value]);
    } else {
        let stored = this.word(0xc8) as i64;
        seam_call(seam, TARGET_CALL_G2, &mut targets[(target - 1) as usize], &[stored]);
    }
    this.set_word(0xc8, value as u32);
}

/// 0x007995e0 - the predicate: the sub object (premise id)
/// exists and its call (0x007a95c0 with 0x15) passes, or the
/// mode word (premise) is 5.
pub fn und_7995e0(seam: Seam, subs: &mut [Obj], sub: i64, mode: i64) -> bool {
    (sub != 0 && seam_call(seam, SUB_CALL_G1, &mut subs[(sub - 1) as usize], &[0x15]) != 0)
        || mode == 5
}

/// 0x00799620 - read an object from a stream: read the type
/// byte (0x006e0750; the byte value is a premise returned by
/// the seam); when it is not -1, create the object (0x007ab5e0
/// with the type), set its context to this (modelled seam) and
/// read it from the stream (modelled seam). The output is
/// modelled state.
pub fn und_799620(
    seam: Seam,
    this: &mut Obj,
    heap: &mut Obj,
    streams: &mut [Obj],
    objs: &mut [Obj],
    stream: i64,
    output: &mut i64,
) {
    let ty = seam_call(seam, STREAM_READ, &mut streams[(stream - 1) as usize], &[1]);
    if ty != -1 {
        let o = seam_call(seam, FACTORY_CALL, heap, &[ty]);
        *output = o;
        if o != 0 {
            seam_call(seam, SET_CONTEXT_S, &mut objs[(o - 1) as usize], &[1]);
            seam_call(seam, OBJ_READ_S, &mut objs[(o - 1) as usize], &[stream]);
        }
    }
    let _ = this;
}

/// 0x00799680 - look a key up by handle: the handle comes from
/// the object's call (0x006fcb20 with (0x18, key, key == 0, 0));
/// when its low half is non-zero, the object's owner (modelled
/// seam) may yield a table (premise id); the table lookup
/// (0x0045c6e0 with (handle, key)) decides the result.
pub fn und_799680(
    seam: Seam,
    objs: &mut [Obj],
    tables: &mut [Obj],
    object: i64,
    key: i64,
    table: i64,
) -> bool {
    let mut result = false;
    let handle = seam_call(seam, HANDLE_CALL, &mut objs[(object - 1) as usize], &[0x18, key, (key == 0) as i64, 0]);
    if (handle as u32 & 0xffff) != 0 {
        let owner = seam_call(seam, OWNER_OF_S, &mut objs[(object - 1) as usize], &[]);
        if owner != 0 && table != 0 {
            if seam_call(seam, TABLE_LOOKUP, &mut tables[(table - 1) as usize], &[handle, key]) != 0 {
                result = true;
            }
        }
    }
    result
}

/// 0x007996e0 - compute an effect point: without an actor,
/// false. The output starts as the premise default point. The
/// id comes from the actor's call (0x006fcb20 with (a, 0, 0,
/// 0)); when the id check (0x0054bf50 with the id) passes, the
/// effect list (premise id) is looked up (0x0045c6e0 with (id,
/// effect out - the effect id is a premise)); the effect's
/// curve (premise id) gives the range as its value call
/// (0x0054bb40) at 2 minus at 0, and its point (modelled seam,
/// premise triple) scaled by the range and by the actor's scale
/// call (0x004e6d80) becomes the output; the result is true.
pub fn und_7996e0(
    seam: Seam,
    heap: &mut Obj,
    actors: &mut [Obj],
    lists: &mut [Obj],
    curves: &mut [Obj],
    actor: i64,
    a: i64,
    list: i64,
    effect: i64,
    curve: i64,
    curve_point: [f32; 3],
    default_point: [f32; 3],
    out: &mut [f32; 3],
) -> bool {
    let mut result = false;
    if actor == 0 {
        return result;
    }
    *out = default_point;
    let id = seam_call(seam, HANDLE_CALL, &mut actors[(actor - 1) as usize], &[a, 0, 0, 0]);
    if seam_call(seam, ID_CHECK, heap, &[id]) != 0 {
        if list != 0
            && seam_call(seam, TABLE_LOOKUP, &mut lists[(list - 1) as usize], &[id, effect]) != 0
        {
            let hi = seam_call(seam, CURVE_VALUE, &mut curves[(curve - 1) as usize], &[2]);
            let lo = seam_call(seam, CURVE_VALUE, &mut curves[(curve - 1) as usize], &[0]);
            let range = f32::from_bits(hi as u32) - f32::from_bits(lo as u32);
            seam_call(seam, CURVE_POINT_S, &mut curves[(curve - 1) as usize], &[]);
            let s = seam_call(seam, ACTOR_SCALE, &mut actors[(actor - 1) as usize], &[]);
            let sf = f32::from_bits(s as u32);
            result = true;
            for k in 0..3 {
                out[k] = curve_point[k] * range * sf;
            }
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn e0_no_actor() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut heap = Obj::new(None);
        let mut out = [0.0f32; 3];
        assert!(!und_7996e0(
            &mut seam, &mut heap, &mut [], &mut [], &mut [], 0, 0, 0, 0, 0,
            [0.0; 3], [1.0; 3], &mut out
        ));
    }
}
