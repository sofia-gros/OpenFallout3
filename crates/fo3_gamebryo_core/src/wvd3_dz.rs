// WV-D3 bundle B batch 28 (part 2): the large target search
// 0x007b4de0 alone.

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const HEAP_FREE12: u32 = 0x0086_ba60;
pub const LOS_CALL: u32 = 0x007a_e4a0;
pub const BLOCK_CALL: u32 = 0x006f_7060;
pub const REL_CALL: u32 = 0x0071_0630;
pub const MGR_CHECK: u32 = 0x007a_81f0;
pub const RADIUS_CALL3: u32 = 0x006f_9ec0;
pub const PROC_SUB_V: u32 = 0xFFFF_01e3;
pub const FLAG8_S: u32 = 0xFFFF_01e4;
pub const CHANCE_CALL: u32 = 0x0049_1770;
pub const LIST_CALL3: u32 = 0x005f_41d0;
pub const NODE_CALL3: u32 = 0x004e_74a0;
pub const BASE_CALL3: u32 = 0x0042_37e0;
pub const FACTION_CALL: u32 = 0x004e_bfc0;
pub const NODE_POS3: u32 = 0x0042_3dd0;
pub const RANGE_CALL3: u32 = 0x007a_c960;
pub const BLOCK_CALL3: u32 = 0x007a_d810;
pub const CELL_CALL3: u32 = 0x0079_f0d0;
pub const CELL_CALL4: u32 = 0x0042_3850;
pub const CELL_CALL5: u32 = 0x0042_3840;
pub const NODE_ID3: u32 = 0x00bd_8090;
pub const OUT_CALL3: u32 = 0x007a_b940;
pub const OUT_CALL4: u32 = 0x007a_b9e0;
pub const SIBLING_42E0: u32 = 0x007b_42e0;

/// Premises for 0x007b4de0.
pub struct Ctx4de0 {
    pub first: i64,
    pub second: i64,
    pub c_best: f32,
    pub c_min: f32,
    pub c_pad: f32,
    pub now: f32,
    pub c_chance: f32,
    pub c_elapsed: f32,
    pub c_radius: f32,
    pub setting_faction: bool,
    pub default_faction: i64,
    pub setting_value: f32,
    pub setting_radius: f32,
    pub manager: i64,
    pub obj80: i64,
    pub proc: i64,
    pub proc_sub: i64,
    pub src: i64,
    pub src_kind: i64,
    pub src_field04: i64,
    pub src_loc: [f32; 3],
    pub cache: i64,
    pub list_ok: bool,
}
/// One premise map candidate for 0x007b4de0.
pub struct Cand4de0 {
    pub actor: i64,
    pub chk_second: bool,
    pub chk_first: bool,
}
/// One premise list candidate for 0x007b4de0.
pub struct Item4de0 {
    pub item: i64,
    pub node: i64,
    pub base: i64,
    pub node_loc: [f32; 3],
    pub cell_a: i64,
    pub cell_b: i64,
}
fn dist(a: [f32; 3], b: [f32; 3]) -> f32 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    (dx * dx + dy * dy + dz * dz).sqrt()
}

/// 0x007b4de0 - find a target. The sensor's actors are
/// premises; positions are premises per actor. Phase 1 (with
/// a second actor): scan the premise map candidates: skip an
/// actor whose word at +0x08 has bits 0x820, whose virtual at
/// byte offset 0x100 fails, whose virtual at 0x22c with 0
/// passes, or who equals either actor; the distance from the
/// first (the position distance call, computed for real from
/// the premise positions) must be at least the premise
/// minimum squared and at most the running best (starting at
/// the premise best constant squared); the second must be
/// closer to the candidate than to the first; the line check
/// (0x007ae4a0 with (the candidate position, 1, 0)) must pass;
/// the block check (0x006f7060 with 0) must fail; the relation
/// pair (premise results of 0x00710630 against the second and
/// the first, and the manager check 0x007a81f0 with (the
/// candidate, the first) on the premise manager): when the
/// second check fails and the manager check fails, skip; when
/// the first check passes, skip. The best updates. With a
/// best: the output target, its position and the radius (the
/// two radius calls 0x006f9ec0, float bits, plus the premise
/// pad) are stored and the function returns true. Phase 2:
/// the first actor's process (premise): when its flag-9 check
/// (modelled seam) passes, the first's virtual at 0x21c and
/// the process sub-object's virtual at 0x28 do not both pass,
/// and the mode is not 10: when this word at +0xd0 is clear
/// and the chance call (0x00491770 with the premise constant)
/// passes, the stamp float at +0xd8 takes the time; when the
/// elapsed exceeds the premise limit: the area list call
/// (0x005f41d0 with (the first's id - its word at +0x00,
/// premise - the origin and the premise radius) - premise
/// success and premise items) is scanned: skip items with the
/// 0x820 bits, with the form id (word at +0x00 premise) equal
/// to this word at +0xd4; the node (0x004e74a0, premise per
/// item) and its base (0x004237e0, premise): skip when the
/// base form id matches or its bits are set; with the premise
/// faction setting on, the factions (0x004ebfc0, seam results;
/// the premise default when 0) of the base and the first must
/// match; the line check on the item position must pass; the
/// node's position (0x00423dd0, premise triple): with the
/// source (this word at +0xbc, premise kind) of kind 1 with
/// the flag-8 seam clear, or kind 2, its distance to the
/// source location (premise) must be within the range call
/// (0x007ac960 on this, float bits) squared; the block call
/// (0x007ad810 with (the position, -1.0)) must fail; the cell
/// check (0x0079f0d0 on the premise sensor object with (the
/// item position, the premise setting value, 0)) must fail;
/// the nearest item center (premise position) by squared
/// distance (computed for real) wins. With a winner: its
/// node's cell (0x00423850, premise; else 0x00423840) and id
/// (0x00bd8090) go to the output call (0x007ab940 on the
/// output) and the function returns true. Phase 3: with a
/// cache (premise), the sibling query (0x007b42e0 on this with
/// (0, the cache, the mode) and the output folded at this
/// +0xe4) succeeding returns true. Phase 4: with a kind-1
/// source: when it has a field04 object (premise), the output
/// takes it (0x007ab9e0 on the output) and, when its virtual
/// at 0x100 passes, the output radius becomes its radius call
/// plus the first's plus the premise setting radius;
/// otherwise the output position takes the source location;
/// return true. Otherwise the output flags word (premise
/// offset) gains bit 0 and the function returns true.
#[allow(clippy::too_many_arguments)]
pub fn und_7b4de0(
    seam: Seam,
    this: &mut Obj,
    heap: &mut Obj,
    mgrs: &mut [Obj],
    actors: &mut [Obj],
    nodes: &mut [Obj],
    out: &mut Obj,
    positions: &[[f32; 3]],
    candidates: &[Cand4de0],
    items: &[Item4de0],
    mode: i64,
    out_flags_off: usize,
    ctx: &Ctx4de0,
) -> bool {
    let first = ctx.first;
    let second = ctx.second;
    let first_pos = positions[(first - 1) as usize];
    if second != 0 {
        let second_pos = positions[(second - 1) as usize];
        let mut best_dist = ctx.c_best * ctx.c_best;
        let mut best = 0i64;
        for c in candidates {
            let v = c.actor;
            let vo = &actors[(v - 1) as usize];
            if vo.word(0x08) & 0x820 != 0 {
                continue;
            }
            if vdispatch(seam, &mut actors[(v - 1) as usize], 0x100, &[]) == 0 {
                continue;
            }
            if vdispatch(seam, &mut actors[(v - 1) as usize], 0x22c, &[0]) != 0 {
                continue;
            }
            if v == first || v == second {
                continue;
            }
            let vp = positions[(v - 1) as usize];
            let d = dist(first_pos, vp);
            if d < ctx.c_min * ctx.c_min {
                continue;
            }
            if d > best_dist {
                continue;
            }
            let to_value = dist(second_pos, vp);
            let to_first = dist(second_pos, first_pos);
            if to_first > to_value {
                continue;
            }
            if seam_call(seam, LOS_CALL, heap, &[v, 1, 0]) == 0 {
                continue;
            }
            if seam_call(seam, BLOCK_CALL, &mut actors[(v - 1) as usize], &[0]) != 0 {
                continue;
            }
            let _ = seam_call(seam, REL_CALL, &mut actors[(v - 1) as usize], &[second, 0, 0, 0]);
            if !c.chk_second
                && seam_call(seam, MGR_CHECK, &mut mgrs[(ctx.manager - 1) as usize], &[v, first])
                    == 0
            {
                continue;
            }
            let _ = seam_call(seam, REL_CALL, &mut actors[(v - 1) as usize], &[first, 0, 0, 0]);
            if c.chk_first {
                continue;
            }
            best = v;
            best_dist = d;
        }
        if best != 0 {
            out.set_word(0x00, best as u32);
            for i in 0..3 {
                out.set_f32(0x08 + 4 * i, positions[(best - 1) as usize][i]);
            }
            let rb = seam_call(seam, RADIUS_CALL3, &mut actors[(best - 1) as usize], &[]);
            let rf = seam_call(seam, RADIUS_CALL3, &mut actors[(first - 1) as usize], &[]);
            let radius = f32::from_bits(rb as u32) + f32::from_bits(rf as u32) + ctx.c_pad;
            out.set_f32(0x14, radius);
            return true;
        }
    }
    let proc_ok = seam_call(seam, PROC_SUB_V, &mut actors[(ctx.proc - 1) as usize], &[9]) != 0;
    let sub_ok = vdispatch(seam, &mut actors[(first - 1) as usize], 0x21c, &[]) != 0
        && vdispatch(seam, &mut nodes[(ctx.proc_sub - 1) as usize], 0x28, &[]) != 0;
    if proc_ok && !sub_ok && mode != 10 {
        if this.word(0xd0) == 0
            && seam_call(seam, CHANCE_CALL, heap, &[ctx.c_chance.to_bits() as i64]) != 0
        {
            this.set_f32(0xd8, ctx.now);
        }
        let elapsed = ctx.now - this.f32_at(0xd8);
        if elapsed > ctx.c_elapsed {
            let mut max_dist = ctx.c_radius * ctx.c_radius;
            let mut best_ref = 0i64;
            let fid = actors[(first - 1) as usize].word(0x00) as i64;
            let _ = fid;
            if ctx.list_ok {
                seam_call(seam, LIST_CALL3, heap, &[fid]);
                for it in items {
                    let item = it.item;
                    let io = &actors[(item - 1) as usize];
                    if io.word(0x08) & 0x820 != 0 {
                        continue;
                    }
                    if io.word(0x00) as i64 == this.word(0xd4) as i64 {
                        continue;
                    }
                    seam_call(seam, NODE_CALL3, &mut actors[(item - 1) as usize], &[]);
                    seam_call(seam, BASE_CALL3, &mut nodes[(it.node - 1) as usize], &[]);
                    let bo = &actors[(it.base - 1) as usize];
                    if bo.word(0x00) as i64 == this.word(0xd4) as i64 {
                        continue;
                    }
                    if bo.word(0x08) & 0x820 != 0 {
                        continue;
                    }
                    if ctx.setting_faction {
                        let mut fa = seam_call(seam, FACTION_CALL, &mut actors[(it.base - 1) as usize], &[]);
                        let mut fb = seam_call(seam, FACTION_CALL, &mut actors[(first - 1) as usize], &[]);
                        if fa == 0 {
                            fa = ctx.default_faction;
                        }
                        if fb == 0 {
                            fb = ctx.default_faction;
                        }
                        if fa != fb {
                            continue;
                        }
                    }
                    let ip = positions[(item - 1) as usize];
                    if seam_call(seam, LOS_CALL, heap, &[item, 1, 0]) == 0 {
                        continue;
                    }
                    seam_call(seam, NODE_POS3, &mut nodes[(it.node - 1) as usize], &[]);
                    if ctx.src != 0
                        && ((ctx.src_kind == 1
                            && seam_call(seam, FLAG8_S, this, &[]) == 0)
                            || ctx.src_kind == 2)
                    {
                        let rb = seam_call(seam, RANGE_CALL3, this, &[]);
                        let r = f32::from_bits(rb as u32);
                        if dist(it.node_loc, ctx.src_loc) > r * r {
                            continue;
                        }
                    }
                    if seam_call(seam, BLOCK_CALL3, heap, &[it.node]) != 0 {
                        continue;
                    }
                    if seam_call(
                        seam,
                        CELL_CALL3,
                        &mut mgrs[(ctx.obj80 - 1) as usize],
                        &[item, ctx.setting_value.to_bits() as i64, 0],
                    ) != 0
                    {
                        continue;
                    }
                    let center = positions[(item - 1) as usize];
                    let diff = [
                        center[0] - first_pos[0],
                        center[1] - first_pos[1],
                        center[2] - first_pos[2],
                    ];
                    let d = diff[0] * diff[0] + diff[1] * diff[1] + diff[2] * diff[2];
                    if d < max_dist {
                        max_dist = d;
                        best_ref = item;
                    }
                }
                if best_ref != 0 {
                    let node = items
                        .iter()
                        .find(|i| i.item == best_ref)
                        .map(|i| i.node)
                        .unwrap_or(0);
                    let cell = {
                        let ca = seam_call(seam, CELL_CALL4, &mut nodes[(node - 1) as usize], &[]);
                        if ca != 0 {
                            ca
                        } else {
                            seam_call(seam, CELL_CALL5, &mut nodes[(node - 1) as usize], &[])
                        }
                    };
                    let nid = seam_call(seam, NODE_ID3, &mut nodes[(node - 1) as usize], &[]);
                    seam_call(seam, OUT_CALL3, out, &[nid, cell]);
                    return true;
                }
            }
        }
    }
    if ctx.cache != 0
        && seam_call(seam, SIBLING_42E0, this, &[0, ctx.cache, mode]) != 0
    {
        return true;
    }
    if ctx.src != 0 && ctx.src_kind == 1 {
        if ctx.src_field04 != 0 {
            seam_call(seam, OUT_CALL4, out, &[ctx.src_field04]);
            if vdispatch(seam, &mut actors[(ctx.src_field04 - 1) as usize], 0x100, &[]) != 0 {
                let rb = seam_call(seam, RADIUS_CALL3, &mut actors[(ctx.src_field04 - 1) as usize], &[]);
                let rf = seam_call(seam, RADIUS_CALL3, &mut actors[(first - 1) as usize], &[]);
                let radius =
                    f32::from_bits(rb as u32) + f32::from_bits(rf as u32) + ctx.setting_radius;
                out.set_f32(0x14, radius);
            }
        } else {
            for i in 0..3 {
                out.set_f32(0x08 + 4 * i, ctx.src_loc[i]);
            }
        }
        return true;
    }
    let f = out.word(out_flags_off);
    out.set_word(out_flags_off, f | 1);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn falls_through() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut this = Obj::new(None);
        let mut heap = Obj::new(None);
        let mut out = Obj::new(None);
        let ctx = Ctx4de0 {
            first: 1,
            second: 0,
            c_best: 1.0,
            c_min: 0.0,
            c_pad: 0.0,
            now: 0.0,
            c_chance: 0.0,
            c_elapsed: 0.0,
            c_radius: 1.0,
            setting_faction: false,
            default_faction: 0,
            setting_value: 0.0,
            setting_radius: 0.0,
            manager: 1,
            obj80: 1,
            proc: 1,
            proc_sub: 1,
            src: 0,
            src_kind: 0,
            src_field04: 0,
            src_loc: [0.0; 3],
            cache: 0,
            list_ok: false,
        };
        let r = und_7b4de0(
            &mut seam, &mut this, &mut heap, &mut [Obj::new(None)], &mut [Obj::new(None)],
            &mut [Obj::new(None)], &mut out, &[[0.0; 3]], &[], &[], 0, 0x18, &ctx,
        );
        assert!(r);
        assert_eq!(out.word(0x18), 1);
    }
}
