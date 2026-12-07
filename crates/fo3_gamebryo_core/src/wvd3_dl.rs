// WV-D3 bundle B batch 22 (part 1): five routines (0x007a0910,
// 0x007a09d0, 0x007a1400, 0x007a1e40, 0x007a2080).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const PROC_PRED2: u32 = 0x0079_95e0;
pub const GROW_SIBLING: u32 = 0x0079_ec00;
pub const CONSTRUCT_RANGE: u32 = 0x0079_e5d0;
pub const WRAP_CALL: u32 = 0x0079_f1f0;
pub const TABLE_CALL_Q: u32 = 0x0040_1eb0;
pub const VALUE_CALL_Q: u32 = 0x0079_9e90;
pub const SELF_CALL_Q: u32 = 0x007a_1c20;

/// 0x007a0910 - sum the positive values: without the checker,
/// return the float at +0xc0. For each item (premise pool; its
/// pointer word at a premise offset): the pointer's process
/// (its virtual at byte offset 0x41c): when the pointer is the
/// checker: with a process, its inner value (premise chain:
/// the process's inner word at a premise offset, the float at
/// +0xc8) adds when positive, and the item is done; without
/// one, fall through. When the pointer is not the checker and
/// it has a process passing the predicate (0x007995e0), skip
/// the item. Otherwise the item's float at +0x0c adds when
/// positive.
#[allow(clippy::too_many_arguments)]
pub fn und_7a0910(
    seam: Seam,
    this: &Obj,
    items: &[Obj],
    ptrs: &mut [Obj],
    procs: &mut [Obj],
    inners: &[Obj],
    checker: i64,
    ptr_off: usize,
    inner_off: usize,
) -> f32 {
    if checker == 0 {
        return this.f32_at(0xc0);
    }
    let mut total = 0.0f32;
    for e in items {
        let ptr = e.word(ptr_off) as i64;
        let r = if ptr != 0 {
            vdispatch(seam, &mut ptrs[(ptr - 1) as usize], 0x41c, &[])
        } else {
            0
        };
        if ptr == checker {
            if r != 0 {
                let inner = procs[(r - 1) as usize].word(inner_off) as i64;
                if inner != 0 {
                    let v = inners[(inner - 1) as usize].f32_at(0xc8);
                    if v > 0.0 {
                        total += v;
                    }
                }
                continue;
            }
        } else if r != 0 && seam_call(seam, PROC_PRED2, &mut procs[(r - 1) as usize], &[]) != 0 {
            continue;
        }
        let v = e.f32_at(0x0c);
        if v > 0.0 {
            total += v;
        }
    }
    total
}

/// 0x007a09d0 - the averaged sum: without a target, return the
/// float at +0xc4. For each entry (premise pool; actor word at
/// a premise offset): the actor's combatant (its virtual -
/// read here as index 0x263, byte offset 0x98c; the source
/// names it vf263): when the actor is the target: with a
/// combatant, its stats value (premise chain: the word at
/// +0x9c, the float at +0xcc) adds and counts when positive,
/// and the entry is done; without one, fall through. When the
/// actor is not the target and the combatant passes the
/// predicate (0x007995e0), skip. Otherwise, when the entry's
/// float at +0x0c is non-negative, its float at +0x08 adds and
/// counts. The total is divided by the count at the end.
#[allow(clippy::too_many_arguments)]
pub fn und_7a09d0(
    seam: Seam,
    this: &Obj,
    entries: &[Obj],
    actors: &mut [Obj],
    combats: &mut [Obj],
    stats: &[Obj],
    target: i64,
    actor_off: usize,
) -> f32 {
    if target == 0 {
        return this.f32_at(0xc4);
    }
    let mut total = 0.0f32;
    let mut count = 0i64;
    for e in entries {
        let actor = e.word(actor_off) as i64;
        let combatant = if actor != 0 {
            vdispatch(seam, &mut actors[(actor - 1) as usize], 0x98c, &[])
        } else {
            0
        };
        if actor == target {
            if combatant != 0 {
                let st = combats[(combatant - 1) as usize].word(0x9c) as i64;
                if st != 0 {
                    let value = stats[(st - 1) as usize].f32_at(0xcc);
                    if value > 0.0 {
                        total += value;
                        count += 1;
                    }
                }
                continue;
            }
        } else if combatant != 0
            && seam_call(seam, PROC_PRED2, &mut combats[(combatant - 1) as usize], &[]) != 0
        {
            continue;
        }
        if e.f32_at(0x0c) >= 0.0 {
            total += e.f32_at(0x08);
            count += 1;
        }
    }
    if count != 0 {
        total /= count as f32;
    }
    total
}

/// 0x007a1400 - resize the array (base, size and max size are
/// modelled state): for n == 0: with a base, when trimming,
/// run the release virtual (byte offset 0x08 on this) with the
/// base and clear base and max; the size clears either way.
/// For n above max: with an empty max, the base comes from the
/// alloc virtual (byte offset 0x04 on this) with n; else the
/// sibling grow (0x0079ec00 with (n, size)) runs on this; the
/// max becomes n; the new range is constructed (0x0079e5d0
/// with (base, size, n - size), folded onto the heap); the
/// size becomes n. For n below size: the size drops; without
/// trim, or when n is above max / 4, stop; else the sibling
/// grow (0x0079ec00 with (n, n)) runs and the max becomes n.
/// For n equal to size: construct the (empty) range and set
/// the size.
#[allow(clippy::too_many_arguments)]
pub fn und_7a1400(
    seam: Seam,
    this: &mut Obj,
    heap: &mut Obj,
    base: &mut i64,
    size: &mut i64,
    max_size: &mut i64,
    n: i64,
    trim: bool,
) {
    if n == 0 {
        if *base != 0 {
            if trim {
                vdispatch(seam, this, 0x08, &[*base]);
                *base = 0;
                *max_size = 0;
            }
            *size = 0;
        }
        return;
    }
    if n > *max_size {
        if *max_size == 0 {
            *base = vdispatch(seam, this, 0x04, &[n]);
        } else {
            seam_call(seam, GROW_SIBLING, this, &[n, *size]);
        }
        *max_size = n;
        seam_call(seam, CONSTRUCT_RANGE, heap, &[*base, *size, n - *size]);
        *size = n;
        return;
    }
    if n < *size {
        *size = n;
        if !trim {
            return;
        }
        if n > *max_size / 4 {
            return;
        }
        seam_call(seam, GROW_SIBLING, this, &[n, n]);
        *max_size = n;
        return;
    }
    seam_call(seam, CONSTRUCT_RANGE, heap, &[*base, *size, n - *size]);
    *size = n;
}

/// 0x007a1e40 - the perception predicate: all thresholds are
/// premise constants. When the byte at +0x150 is clear and the
/// word at +0x14c is set: the elapsed time since the target's
/// float at +0x50 over the first threshold is true; over the
/// second, a failed wrap call (0x0079f1f0 with (the target's
/// actor, the third constant)) is true. The elapsed since the
/// target's float at +0x58 over the fourth threshold: with the
/// target's word at +0x4a clear, true; over the fifth: the
/// special case (the word at +0xd0 is 1, the word at +0xd4 set
/// and its float at +0x18 zero) is true, and a failed wrap
/// call with the sixth constant is true. With the word at
/// +0xd0 set: it exceeding the target's word at +0x48 plus the
/// seventh constant is true; the time since this float at
/// +0xe8 below the eighth constant, with the time since the
/// target's float at +0x60 at least the eighth and the
/// target's float at +0x50 equal to the premise sentinel,
/// makes an age (since +0x58) over the table value (0x00401eb0
/// result, premise) true. The target actor's word at +0xfc
/// being 3 is true. Its virtual at byte offset 0x22c passing
/// with a failing virtual at byte offset 0x2e8 is true.
/// Otherwise false.
#[allow(clippy::too_many_arguments)]
pub fn und_7a1e40(
    seam: Seam,
    this: &Obj,
    heap: &mut Obj,
    targets: &[Obj],
    actors: &mut [Obj],
    others: &[Obj],
    target: i64,
    now: f32,
    th: [f32; 8],
    sentinel: f32,
    table_value: f32,
) -> bool {
    let t = &targets[(target - 1) as usize];
    if this.byte(0x150) == 0 && this.word(0x14c) != 0 {
        let elapsed = now - t.f32_at(0x50);
        if elapsed > th[0] {
            return true;
        }
        if elapsed > th[1] {
            let actor = t.word(0x00) as i64;
            if seam_call(seam, WRAP_CALL, heap, &[actor, th[2].to_bits() as i64]) == 0 {
                return true;
            }
        }
    }
    let elapsed = now - t.f32_at(0x58);
    if elapsed > th[3] {
        if t.word(0x4a) == 0 {
            return true;
        }
        if elapsed > th[4] {
            let d4 = this.word(0xd4) as i64;
            if this.word(0xd0) == 1 && d4 != 0 && others[(d4 - 1) as usize].f32_at(0x18) == 0.0 {
                return true;
            }
            let actor = t.word(0x00) as i64;
            if seam_call(seam, WRAP_CALL, heap, &[actor, th[5].to_bits() as i64]) == 0 {
                return true;
            }
        }
    }
    if this.word(0xd0) != 0 {
        if this.word(0xd0) > t.word(0x48).wrapping_add(th[6] as u32) {
            return true;
        }
        let since_seen = now - this.f32_at(0xe8);
        if since_seen < th[7] {
            let since_other = now - t.f32_at(0x60);
            if since_other >= th[7] && t.f32_at(0x50) == sentinel {
                let age = now - t.f32_at(0x58);
                seam_call(seam, TABLE_CALL_Q, heap, &[]);
                if age > table_value {
                    return true;
                }
            }
        }
    }
    let actor = t.word(0x00) as i64;
    if actor != 0 {
        if actors[(actor - 1) as usize].word(0xfc) == 3 {
            return true;
        }
        if vdispatch(seam, &mut actors[(actor - 1) as usize], 0x22c, &[0]) != 0
            && vdispatch(seam, &mut actors[(actor - 1) as usize], 0x2e8, &[]) == 0
        {
            return true;
        }
    }
    false
}

/// 0x007a2080 - broadcast to the entry targets: for each entry
/// (premise pool; its object word at a premise offset): the
/// object's process (its virtual at byte offset 0x41c), when
/// present, runs the value call (0x00799e90 with the argument).
/// When the argument's virtual at byte offset 0x100 passes,
/// run the self call (0x007a1c20 with the argument) on this.
pub fn und_7a2080(
    seam: Seam,
    this: &mut Obj,
    entries: &[Obj],
    objs: &mut [Obj],
    targets: &mut [Obj],
    args: &mut [Obj],
    arg: i64,
    obj_off: usize,
) {
    for e in entries {
        let o = e.word(obj_off) as i64;
        if o != 0 {
            let t = vdispatch(seam, &mut objs[(o - 1) as usize], 0x41c, &[]);
            if t != 0 {
                seam_call(seam, VALUE_CALL_Q, &mut targets[(t - 1) as usize], &[arg]);
            }
        }
    }
    if vdispatch(seam, &mut args[(arg - 1) as usize], 0x100, &[]) != 0 {
        seam_call(seam, SELF_CALL_Q, this, &[arg]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn q910_no_checker() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let this = Obj::new(None);
        assert_eq!(und_7a0910(&mut seam, &this, &[], &mut [], &mut [], &[], 0, 0x00, 0x00), 0.0);
    }
}
