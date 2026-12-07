// WV-D3 bundle B batch 27 (part 4): the sensor query
// 0x007b42e0 alone.

use crate::wvd_model::{seam_call, Obj, Seam};

pub const PREP_CALL_Z: u32 = 0x007b_9530;
pub const CHECK_CALL_Z: u32 = 0x007b_2080;
pub const RANGE_CALL_Z: u32 = 0x007a_c8e0;
pub const PART_CALL_Z: u32 = 0x005f_d4b0;
pub const PART_SET_Z: u32 = 0x005f_c480;
pub const GEO_CALL_Z1: u32 = 0x007a_2cd0;
pub const GEO_CALL_Z2: u32 = 0x007a_2c00;
pub const QUERY_CALL_Z: u32 = 0x005f_9e70;
pub const LOCK_CALL_Z: u32 = 0x0086_cc50;
pub const UNLOCK_CALL_Z: u32 = 0x0086_cde0;
pub const HIT_COPY_Z: u32 = 0x0060_1fa0;
pub const RADIUS_S: u32 = 0xFFFF_01dd;
pub const RANGE_S2: u32 = 0xFFFF_01de;
pub const CLEAR_S2: u32 = 0xFFFF_01dc;

/// Premises for 0x007b42e0.
pub struct Ctx42e0 {
    pub first: i64,
    pub second: i64,
    pub prep_limit: f32,
    pub prep_measured: f32,
    pub scale_c: f32,
    pub mode12_radius: f32,
    pub mode12_range: f32,
    pub sensor_range: f32,
    pub now: f32,
    pub age_limit: f32,
    pub global_ms: i64,
    pub unkbc: i64,
    pub unkbc_kind: i64,
    pub unkbc_pos: [f32; 3],
    pub geo: i64,
    pub geo_pos: [f32; 3],
    pub geo_end: [f32; 3],
    pub sensor_cc: i64,
    pub sensor_d0: i64,
    pub sensor_d4: i64,
    pub world: i64,
    pub cache_check: (bool, i64),
    pub query_hit: bool,
}

/// One premise hit for 0x007b42e0.
pub struct Hit42e0 {
    pub id: i64,
    pub actor: i64,
    pub time: i64,
    pub check_ok: bool,
    pub why: i64,
    pub packed: i64,
    pub valid: bool,
}

/// 0x007b42e0 - the sensor query. The sensor's two actors are
/// premises (the second absent returns false). The prepare
/// call (0x007b9530 with (sensor, a2) - its zero/limit/measured
/// outputs are premises) runs first; the limit is scaled by
/// the premise constant and clamped to the measured value.
/// The mode switch then adjusts: 12 sets the premise radius
/// and range, all three flags and the limit 10000; 10 sets the
/// flag and limit 10000; 4 sets the flag and the first flag;
/// 5 sets the flag, the second and third flags, range 4096 and
/// limit 10000; 2 takes the range from the premise sensor
/// field. The cache (premise object layout: target +0x00, mode
/// +0x04, hit member folded at +0x08, flags +0x10, position
/// +0x14, time +0x20, b2 byte +0x24, valid byte +0x25): with a
/// cached target, the output takes it and reason 0; when the
/// mode matches, the check (0x007b2080 with (the cached hit,
/// a4, the flags, the cached position, the target twice, the
/// mode, both actors, half the radius, the limit, and the
/// flag) - premise result) succeeds: the cache invalidates
/// and the function returns true; else the output reason is
/// the check's; a mode mismatch sets reason 15. Without a
/// cached target the output target is 0. The origin: with the
/// member at this +0xbc of kind 1 or 2 (premise), its position
/// and the range call (0x007ac8e0 on this, float bits);
/// otherwise the first actor's position (premise positions).
/// The query is built (the part constructor 0x005fd4b0 with
/// (origin, first) and its setter 0x005fc480 folded onto a
/// modelled query object): for mode 5 the geometry (premise
/// object) start (0x007a2cd0) and end (0x007a2c00) give the
/// output position and the direction (end minus start);
/// otherwise the output use flag is whether the time minus
/// this float at +0x90 is below the premise age limit, with
/// the stored triple at +0x7c when used, else the second
/// actor's position. The query target position, radius 512
/// (modelled seam), range, the three mode flags, 200, the
/// sensor's premise fields and the flag byte are set. The
/// output time, origin and range are stored; its hits clear
/// (modelled seam). The query run (0x005f9e70 - premise
/// result): on hits, the world (premise) locks (0x0086cc50);
/// each premise hit: its actor differing from the cached
/// target: a recent time (premise global milliseconds minus
/// the hit time, under 3 seconds) marks the hit byte at +0x52
/// as 1 and skips; the check (0x007b2080 with (the hit, a4, a
/// packed flags out, the cached position, the actor, 0, the
/// mode, both actors, the radius, the limit, and the flag) -
/// premise per-hit result) succeeding marks the hit 19,
/// copies it into the cache hit (0x00601fa0 folded onto the
/// cache with the hit id), stores the actor, time and packed
/// flags, sets the cache b2 from the premise validity, clears
/// the cache valid flag and this float at +0x1f8, unlocks
/// (0x0086cde0) and returns true; failing marks the hit with
/// the reason byte. A hit on the cached target takes the
/// local reason byte. After the loop the world unlocks. The
/// function returns false otherwise.
#[allow(clippy::too_many_arguments)]
pub fn und_7b42e0(
    seam: Seam,
    this: &mut Obj,
    heap: &mut Obj,
    world: &mut [Obj],
    cache: &mut Obj,
    out: &mut Obj,
    hits: &mut [Obj],
    query: &mut Obj,
    positions: &[[f32; 3]],
    hit_list: &[Hit42e0],
    a2: i64,
    a4: i64,
    mode: i64,
    ctx: &Ctx42e0,
) -> bool {
    if ctx.second == 0 {
        return false;
    }
    let mut range = 2048.0f32;
    let mut radius = 512.0f32;
    seam_call(seam, PREP_CALL_Z, heap, &[a2]);
    let mut limit = ctx.scale_c * ctx.prep_limit;
    if ctx.prep_measured < limit {
        limit = ctx.prep_measured;
    }
    let mut f1 = false;
    let mut f3 = false;
    let mut f2 = false;
    let mut flag = false;
    match mode {
        12 => {
            radius = ctx.mode12_radius;
            f3 = true;
            f2 = true;
            flag = true;
            range = ctx.mode12_range;
            limit = 10000.0;
        }
        10 => {
            flag = true;
            limit = 10000.0;
        }
        4 => {
            flag = true;
            f1 = true;
        }
        5 => {
            flag = true;
            f3 = true;
            f2 = true;
            range = 4096.0;
            limit = 10000.0;
        }
        2 => {
            range = ctx.sensor_range;
        }
        _ => {}
    }
    let mut reason = 0i64;
    if cache.word(0x00) != 0 {
        let t = cache.word(0x00);
        out.set_word(0x00, t);
        out.set_word(0x04, 0);
        if mode == cache.word(0x04) as i64 {
            let half = radius * 0.5;
            let _ = half;
            if ctx.cache_check.0 {
                cache.set_byte(0x25, 0);
                return true;
            }
            reason = ctx.cache_check.1;
            out.set_word(0x04, reason as u32);
        } else {
            out.set_word(0x04, 15);
        }
    } else {
        out.set_word(0x00, 0);
    }
    let mut origin = positions[(ctx.first - 1) as usize];
    if ctx.unkbc != 0 && (ctx.unkbc_kind == 1 || ctx.unkbc_kind == 2) {
        origin = ctx.unkbc_pos;
        let rb = seam_call(seam, RANGE_CALL_Z, this, &[]);
        range = f32::from_bits(rb as u32);
    }
    seam_call(
        seam,
        PART_CALL_Z,
        heap,
        &[
            origin[0].to_bits() as i64,
            origin[1].to_bits() as i64,
            origin[2].to_bits() as i64,
            ctx.first,
        ],
    );
    seam_call(seam, PART_SET_Z, query, &[0]);
    if mode == 5 {
        seam_call(seam, GEO_CALL_Z1, &mut world[(ctx.geo - 1) as usize], &[]);
        seam_call(seam, GEO_CALL_Z2, &mut world[(ctx.geo - 1) as usize], &[]);
        for i in 0..3 {
            out.set_f32(0x08 + 4 * i, ctx.geo_pos[i]);
            query.set_f32(0x30 + 4 * i, ctx.geo_end[i] - ctx.geo_pos[i]);
        }
    } else {
        let age = ctx.now - this.f32_at(0x90);
        let use_it = age < ctx.age_limit;
        out.set_byte(0x14, use_it as u8);
        let p = if use_it {
            [
                this.f32_at(0x7c),
                this.f32_at(0x80),
                this.f32_at(0x84),
            ]
        } else {
            positions[(ctx.second - 1) as usize]
        };
        for i in 0..3 {
            out.set_f32(0x08 + 4 * i, p[i]);
        }
    }
    for i in 0..3 {
        let p = out.f32_at(0x08 + 4 * i);
        query.set_f32(0xb0 + 4 * i, p);
    }
    seam_call(seam, RADIUS_S, query, &[512.0f32.to_bits() as i64]);
    seam_call(seam, RANGE_S2, query, &[range.to_bits() as i64]);
    query.set_byte(0xce, f1 as u8);
    query.set_byte(0xcf, f3 as u8);
    query.set_byte(0xd0, f2 as u8);
    query.set_word(0xc8, 200);
    query.set_word(0x6c, ctx.sensor_cc as u32);
    query.set_word(0xc0, ctx.sensor_d0 as u32);
    query.set_byte(0xcc, ctx.sensor_d4 as u8);
    query.set_byte(0xd1, flag as u8);
    cache.set_word(0x04, mode as u32);
    for i in 0..3 {
        let p = out.f32_at(0x08 + 4 * i);
        cache.set_f32(0x14 + 4 * i, p);
    }
    out.set_f32(0x18, ctx.now);
    for i in 0..3 {
        out.set_f32(0x1c + 4 * i, origin[i]);
    }
    out.set_f32(0x28, range);
    seam_call(seam, CLEAR_S2, out, &[]);
    seam_call(seam, CHECK_CALL_Z, heap, &[a4]);
    if ctx.query_hit {
        seam_call(seam, LOCK_CALL_Z, &mut world[(ctx.world - 1) as usize], &[]);
        for h in hit_list {
            let ho = &mut hits[(h.id - 1) as usize];
            if h.actor != cache.word(0x00) as i64 {
                if h.time != 0 && ((ctx.global_ms - h.time) as f32) / 1000.0 < 3.0 {
                    ho.set_byte(0x52, 1);
                    continue;
                }
                if h.check_ok {
                    ho.set_byte(0x52, 19);
                    seam_call(seam, HIT_COPY_Z, cache, &[h.id]);
                    cache.set_word(0x00, h.actor as u32);
                    cache.set_word(0x20, h.time as u32);
                    cache.set_word(0x10, h.packed as u32);
                    cache.set_byte(0x24, h.valid as u8);
                    cache.set_byte(0x25, 0);
                    this.set_f32(0x1f8, 0.0);
                    seam_call(seam, UNLOCK_CALL_Z, &mut world[(ctx.world - 1) as usize], &[]);
                    return true;
                }
                ho.set_byte(0x52, h.why as u8);
            } else {
                ho.set_byte(0x52, reason as u8);
            }
        }
        seam_call(seam, UNLOCK_CALL_Z, &mut world[(ctx.world - 1) as usize], &[]);
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_second() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut this = Obj::new(None);
        let mut heap = Obj::new(None);
        let mut cache = Obj::new(None);
        let mut out = Obj::new(None);
        let mut query = Obj::new(None);
        let ctx = Ctx42e0 {
            first: 1,
            second: 0,
            prep_limit: 0.0,
            prep_measured: 0.0,
            scale_c: 0.0,
            mode12_radius: 0.0,
            mode12_range: 0.0,
            sensor_range: 0.0,
            now: 0.0,
            age_limit: 0.0,
            global_ms: 0,
            unkbc: 0,
            unkbc_kind: 0,
            unkbc_pos: [0.0; 3],
            geo: 1,
            geo_pos: [0.0; 3],
            geo_end: [0.0; 3],
            sensor_cc: 0,
            sensor_d0: 0,
            sensor_d4: 0,
            world: 1,
            cache_check: (false, 0),
            query_hit: false,
        };
        assert!(!und_7b42e0(
            &mut seam, &mut this, &mut heap, &mut [Obj::new(None)], &mut cache, &mut out,
            &mut [], &mut query, &[[0.0; 3]], &[], 0, 0, 0, &ctx,
        ));
    }
}
