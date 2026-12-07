// WV-D3 bundle B batch 23 (part 2): the detection-level
// computation 0x007a3f10 alone (a large function).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const VALUE_CALL_R: u32 = 0x0076_50b0;
pub const DIST_CALL6: u32 = 0x004c_0dc0;
pub const CELL_CALL2: u32 = 0x004e_8810;
pub const SUB_CHECK_R: u32 = 0x007a_bb90;
pub const MGR_CALL_R2: u32 = 0x0079_cbc0;
pub const FREE_CALL_R3: u32 = 0x0051_8df0;
pub const CURVE_CALL_R: u32 = 0x0090_d870;
pub const INFO_CALL_R: u32 = 0x007a_2e20;

/// Premise per-item data for the detection computation (the
/// records the original reaches through process calls).
pub struct DetectItems {
    /// Whether the process record exists for the item.
    pub rec_present: Vec<bool>,
    /// Whether the close-range local record replaces it.
    pub rec_local: Vec<bool>,
    /// The item's cell handle.
    pub cell_of: Vec<i64>,
    /// The package sub object per package id (0 = none).
    pub sub_of: Vec<i64>,
}

/// 0x007a3f10 - compute the detection level of a target. The
/// outputs start as (false, false, -100, -FLT_MAX); the entry
/// is a premise (0 = none, and the outputs stay initialised).
/// The entry fields follow the source names: level word at a
/// premise offset, floats at +0x54 (stamp), +0x60, times at
/// +0x50, +0x58, +0x5c, +0x4c, bytes at +0x64 and +0x65, short
/// at +0x48, locations at +0x18, +0x28, +0x08 (position triple
/// then cell word). When the stamp is older than now (premise):
/// reset the counters; scan the items (premise pool of
/// actors): each item's record comes from its process (virtual
/// at byte offset 0x4fc with (target, 0) - the record fields
/// are premise: bytes at +0x1e and +0x1c, raw word at +0x20,
/// level word at +0x08, time value float at +0x18, position at
/// +0x0c); when both the item and the target have values
/// (0x007650b0) and are close (premise distance below
/// 67108864.0), a local record with level 1 replaces it. For a
/// record: count the two bytes into the entry counters; the
/// item equal to other copies them to the outputs; track the
/// maximum raw (skipping the 0x7fffffff sentinel), capping a
/// level of cap + 1 down to cap when the raw exceeds the cap
/// (premise float); the best level: through the item's package
/// (virtual at byte offset 0x41c) - no package, a package not
/// targeting the target (word at +0xc0), or a passing sub
/// check (0x007abb90 with (item, target)) uses the record
/// level, else the previous level - whichever exceeds the
/// running best, remembering the item. In fallback mode (the
/// entry location's cell is 0), the record with the greatest
/// time value sets the fallback target (its position and the
/// item's cell, 0x004e8810). After the scan: a best at or below
/// cap becomes cap + 1 when the entry's +0x60 stamp is under a
/// second old. The alert block (this word at +0xd0 positive,
/// previous level non-positive, best positive): with a set
/// entry time, the manager call (0x0079cbc0 with (best item,
/// target, 4, 9, 1, 0)) runs; else every non-player item is
/// flagged (0x00518df0 with (its virtual at byte offset 0x420
/// result, its word at +0x40, 0x8000)) and the manager call
/// runs with (best item, target, 4, 3, 1, 0). The entry level
/// and stamp are stored; the target location (premise) is
/// taken; a positive best refreshes the entry time; a recent
/// entry time (within the premise staleness) stores the
/// location into +0x18, else the fallback target fills it; a
/// best above cap stores the +0x58 time, the +0x08 location
/// and the +0x48 short; a nonzero second counter stores the
/// +0x28 location and the +0x4c time. The detection tail: with
/// the maximum raw (as float) above cap and this word at +0xd0
/// positive, the target's process detection (virtual index 8,
/// byte offset 0x20, with the target - premise object) younger
/// than 5 and newer than the entry's +0x5c: the value is the
/// curve call (0x0090d870 with (raw / 20, 5)) plus premise
/// constant A when the raw is positive, else (raw - the
/// premise table value) * 0.5 + premise constant B; the info
/// call (0x007a2e20 with (the detection word at +0x04, the
/// target cell, the value, 0)) runs and the entry +0x5c takes
/// the detection time. When the stamp is not older and other
/// is set, only its record's two bytes are copied out. The
/// final outputs are the entry level and the entry time at
/// +0x50.
#[allow(clippy::too_many_arguments)]
pub fn und_7a3f10(
    seam: Seam,
    this: &mut Obj,
    heap: &mut Obj,
    mgr: &mut Obj,
    entries: &mut [Obj],
    actors: &mut [Obj],
    records: &[Obj],
    pkgs: &mut [Obj],
    subs: &mut [Obj],
    dets: &[Obj],
    entry: i64,
    other: i64,
    target: i64,
    items: &[i64],
    data: &DetectItems,
    now: f32,
    cap: f32,
    staleness: f32,
    const_a: f32,
    const_b: f32,
    table_value: f32,
    target_pos: [f32; 3],
    target_cell: i64,
    target_proc: i64,
    player_id: i64,
    level_off: usize,
    out_b1: &mut bool,
    out_b2: &mut bool,
    out_level: &mut i64,
    out_time: &mut f32,
    other_rec: Option<(bool, bool)>,
) {
    *out_b1 = false;
    *out_b2 = false;
    *out_level = -100;
    *out_time = -f32::MAX;
    if entry == 0 {
        return;
    }
    let e = &mut entries[(entry - 1) as usize];
    let prev = e.word(level_off) as i64;
    if e.f32_at(0x54) < now {
        let mut best: i64 = -100;
        let mut max_raw: i64 = -100;
        let use_fallback = e.word(0x24) == 0;
        e.set_byte(0x65, 0);
        let mut best_dist = -f32::MAX;
        e.set_byte(0x64, 0);
        let mut best_ref = 0i64;
        let mut tgt_pos = [0.0f32; 3];
        let mut tgt_handle = 0i64;
        for (i, &r) in items.iter().enumerate() {
            let rec = &records[i];
            let mut present = data.rec_present[i];
            let (mut b1, mut b2, mut raw, mut level, mut tval) = (
                rec.byte(0x1e) != 0,
                rec.byte(0x1c) != 0,
                rec.word(0x20) as i64,
                rec.word(0x08) as i64,
                rec.f32_at(0x18),
            );
            if data.rec_local[i] {
                present = true;
                b1 = false;
                b2 = false;
                raw = 0;
                level = 1;
                tval = 0.0;
            }
            if !present {
                continue;
            }
            if b1 {
                let c = e.byte(0x64) + 1;
                e.set_byte(0x64, c);
            }
            if b2 {
                let c = e.byte(0x65) + 1;
                e.set_byte(0x65, c);
            }
            if r == other {
                *out_b1 = b1;
                *out_b2 = b2;
            }
            if raw != 0x7fff_ffff {
                if max_raw < raw {
                    max_raw = raw;
                }
                if level == (cap as i64) + 1 && (raw as f32) > cap {
                    level = cap as i64;
                }
            }
            let pkg = vdispatch(seam, &mut actors[(r - 1) as usize], 0x41c, &[]);
            let use_record = if pkg == 0 {
                true
            } else if pkgs[(pkg - 1) as usize].word(0xc0) as i64 != target {
                true
            } else {
                let sub = data.sub_of[(pkg - 1) as usize];
                sub != 0 && seam_call(seam, SUB_CHECK_R, &mut subs[(sub - 1) as usize], &[r, target]) != 0
            };
            if use_record {
                if level > best {
                    best = level;
                    best_ref = r;
                }
            } else if prev > best {
                best = prev;
                best_ref = r;
            }
            if use_fallback && tval > best_dist {
                tgt_pos = [rec.f32_at(0x0c), rec.f32_at(0x10), rec.f32_at(0x14)];
                tgt_handle = data.cell_of[i];
                best_dist = tval;
            }
        }
        if best <= cap as i64 {
            let elapsed = now - e.f32_at(0x60);
            if elapsed < 1.0 {
                best = (cap + 1.0) as i64;
            }
        }
        if this.word(0xd0) > 0 && prev <= 0 && best > 0 {
            if e.f32_at(0x50) != -f32::MAX {
                seam_call(seam, MGR_CALL_R2, mgr, &[best_ref, target, 4, 9, 1, 0]);
            } else {
                for &r in items.iter() {
                    if r != player_id && r != 0 {
                        let v = vdispatch(seam, &mut actors[(r - 1) as usize], 0x420, &[]);
                        let key = actors[(r - 1) as usize].word(0x40) as i64;
                        seam_call(seam, FREE_CALL_R3, heap, &[v, key, 0x8000]);
                    }
                }
                seam_call(seam, MGR_CALL_R2, mgr, &[best_ref, target, 4, 3, 1, 0]);
            }
        }
        e.set_word(level_off, best as u32);
        e.set_f32(0x54, now);
        if best > 0 {
            e.set_f32(0x50, now);
        }
        let since = now - e.f32_at(0x50);
        if since < staleness {
            for k in 0..3 {
                e.set_f32(0x18 + 4 * k, target_pos[k]);
            }
            e.set_word(0x24, target_cell as u32);
        } else if use_fallback {
            for k in 0..3 {
                e.set_f32(0x18 + 4 * k, tgt_pos[k]);
            }
            e.set_word(0x24, tgt_handle as u32);
        }
        if best > cap as i64 {
            e.set_f32(0x58, now);
            for k in 0..3 {
                e.set_f32(0x08 + 4 * k, target_pos[k]);
            }
            e.set_word(0x14, target_cell as u32);
            let d0 = this.word(0xd0);
            e.set_u16(0x48, d0 as u16);
        }
        if e.byte(0x65) != 0 {
            for k in 0..3 {
                e.set_f32(0x28 + 4 * k, target_pos[k]);
            }
            e.set_word(0x34, target_cell as u32);
            e.set_f32(0x4c, now);
        }
        let fv = max_raw as f32;
        if fv > cap && this.word(0xd0) > 0 && target_proc != 0 {
            let det = vdispatch(seam, &mut actors[(target_proc - 1) as usize], 0x20, &[target]);
            if det != 0 {
                let d = &dets[(det - 1) as usize];
                let age = now - d.f32_at(0x10);
                if age < 5.0 && d.f32_at(0x10) > e.f32_at(0x5c) {
                    let val = if max_raw > 0 {
                        let ratio = fv / 20.0;
                        let c = seam_call(seam, CURVE_CALL_R, heap, &[ratio.to_bits() as i64, 5.0f32.to_bits() as i64]);
                        f32::from_bits(c as u32) + const_a
                    } else {
                        (max_raw - table_value as i64) as f32 * 0.5 + const_b
                    };
                    let info_word = d.word(0x04) as i64;
                    seam_call(seam, INFO_CALL_R, heap, &[info_word, target_cell, val.to_bits() as i64, 0]);
                    let t = d.f32_at(0x10);
                    e.set_f32(0x5c, t);
                }
            }
        }
    } else if other != 0 {
        if let Some((b1, b2)) = other_rec {
            *out_b1 = b1;
            *out_b2 = b2;
        }
    }
    let e = &entries[(entry - 1) as usize];
    *out_level = e.word(level_off) as i64;
    *out_time = e.f32_at(0x50);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_entry() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut this = Obj::new(None);
        let mut heap = Obj::new(None);
        let mut mgr = Obj::new(None);
        let data = DetectItems {
            rec_present: Vec::new(),
            rec_local: Vec::new(),
            cell_of: Vec::new(),
            sub_of: Vec::new(),
        };
        let (mut b1, mut b2, mut lvl, mut tm) = (true, true, 0i64, 0.0f32);
        und_7a3f10(
            &mut seam, &mut this, &mut heap, &mut mgr, &mut [], &mut [], &[], &mut [], &mut [],
            &[], 0, 0, 0, &[], &data, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, [0.0; 3], 0, 0, 0, 0x00,
            &mut b1, &mut b2, &mut lvl, &mut tm, None,
        );
        assert_eq!(lvl, -100);
    }
}
