// WV-D3 bundle B batch 21: six routines (0x0079f170, 0x0079f1f0,
// 0x0079f220, 0x0079f9a0, 0x0079fcd0, 0x007a0720).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const DIST_CALL5: u32 = 0x004c_0dc0;
pub const SIBLING_P1: u32 = 0x0079_f170;
pub const PLAYER_RAW: u32 = 0x006f_9fd0;
pub const SCALE_CALL: u32 = 0x0070_0fc0;
pub const PROC_PRED: u32 = 0x0079_95e0;
pub const ACTOR_CHECK_P: u32 = 0x006f_7060;

/// 0x0079f170 - the first actor within radius: the square is
/// the radius squared. For each entry (premise pool; its actor
/// word at a premise offset; the count is a premise): an actor
/// different from the excluded one whose position (premise id
/// per entry) is within the square of the given position
/// object (0x004c0dc0 with the position; the position object is
/// a premise) is returned. Otherwise 0.
pub fn und_79f170(
    seam: Seam,
    positions: &mut [Obj],
    entries: &[Obj],
    position: i64,
    radius: f32,
    exclude: i64,
    actor_off: usize,
    pos_of: &[i64],
) -> i64 {
    let square = radius * radius;
    for (i, e) in entries.iter().enumerate() {
        let actor = e.word(actor_off) as i64;
        if actor != exclude {
            let d = seam_call(seam, DIST_CALL5, &mut positions[(position - 1) as usize], &[pos_of[i]]);
            if f32::from_bits(d as u32) < square {
                return actor;
            }
        }
    }
    0
}

/// 0x0079f1f0 - the wrapper: take the actor's position
/// (premise id) and run the sibling search (0x0079f170 with
/// (position, radius, actor), modelled as a seam on the heap).
pub fn und_79f1f0(seam: Seam, heap: &mut Obj, actor_pos: i64, radius: f32, actor: i64) -> i64 {
    seam_call(seam, SIBLING_P1, heap, &[actor_pos, radius.to_bits() as i64, actor])
}

/// 0x0079f220 - the nearest reference: a range of FLT_MAX
/// becomes the premise constant, else the range is squared.
/// For each entry (premise pool; its reference word at a
/// premise offset): a reference different from the excluded
/// one whose position (premise id per entry) is nearer than
/// the current range (0x004c0dc0 on the origin object, a
/// premise) becomes the best and tightens the range.
pub fn und_79f220(
    seam: Seam,
    origins: &mut [Obj],
    entries: &[Obj],
    origin: i64,
    exclude: i64,
    range_in: f32,
    const_f: f32,
    ref_off: usize,
    pos_of: &[i64],
) -> i64 {
    let mut range = if range_in == f32::MAX { const_f } else { range_in * range_in };
    let mut best = 0i64;
    for (i, e) in entries.iter().enumerate() {
        let r = e.word(ref_off) as i64;
        if r != exclude {
            let d = seam_call(seam, DIST_CALL5, &mut origins[(origin - 1) as usize], &[pos_of[i]]);
            let df = f32::from_bits(d as u32);
            if df < range {
                range = df;
                best = r;
            }
        }
    }
    best
}

/// 0x0079f9a0 - accumulate the corner box (computed for real):
/// the output is 8 corners of 3 floats. Without keep, each
/// component is initialised by the premise sign table: a set
/// sign gives -FLT_MAX, a clear sign the premise constant.
/// Then for each object position (premise array of triples):
/// a set sign takes the maximum component, a clear sign the
/// minimum.
pub fn und_79f9a0(out: &mut [f32; 24], keep: bool, signs: &[[bool; 3]; 8], const_f: f32, positions: &[[f32; 3]]) {
    if !keep {
        for i in 0..8 {
            for k in 0..3 {
                out[i * 3 + k] = if signs[i][k] { -f32::MAX } else { const_f };
            }
        }
    }
    for p in positions {
        for i in 0..8 {
            for k in 0..3 {
                if signs[i][k] {
                    if p[k] > out[i * 3 + k] {
                        out[i * 3 + k] = p[k];
                    }
                } else if p[k] < out[i * 3 + k] {
                    out[i * 3 + k] = p[k];
                }
            }
        }
    }
}

/// 0x0079fcd0 - look a key up: scan the entries (premise pool;
/// the count word is at +0x20) for a key word (+0x00) equal to
/// the key and return its value word (+0x04); otherwise 0.
pub fn und_79fcd0(this: &Obj, entries: &[Obj], key: i64) -> i64 {
    let count = this.word(0x20) as usize;
    for e in entries.iter().take(count) {
        if e.word(0x00) as i64 == key {
            return e.word(0x04) as i64;
        }
    }
    0
}

/// 0x007a0720 - the group averages (computed for real with
/// seam calls): the sums at +0xc0 and +0xc4 start at 0. For
/// each target (premise pool; actor word at +0x00, raw and
/// scaled floats at premise offsets): a player target takes
/// its raw from the player's call (0x006f9fd0, float bits) and
/// its scaled from the player's scale call (0x00700fc0 with
/// the raw); another target with a process (the actor's
/// virtual at byte offset 0x41c) takes raw and scaled from the
/// process's stats (premise object; floats at +0xcc and
/// +0xc8) - and is skipped entirely when the process predicate
/// (0x007995e0) passes. A target with both values non-negative
/// counts and accumulates. The +0xc4 sum is averaged by the
/// count. The second loop over the members (premise pool;
/// actor word at +0x00): a player member's value is the scale
/// call with -1.0; another member failing its check
/// (0x006f7060 with 0) is skipped; with a process the value is
/// its stats' +0xc8 float, else the member's own scale call
/// with -1.0. Non-negative values accumulate into +0xc8; the
/// +0xcc word takes the average by the second count.
#[allow(clippy::too_many_arguments)]
pub fn und_7a0720(
    seam: Seam,
    this: &mut Obj,
    player: &mut Obj,
    actors: &mut [Obj],
    procs: &mut [Obj],
    stats: &[Obj],
    targets: &mut [Obj],
    members: &[Obj],
    player_id: i64,
    raw_off: usize,
    scaled_off: usize,
    stats_of: &[i64],
) {
    this.set_f32(0xc0, 0.0);
    this.set_f32(0xc4, 0.0);
    let mut count = 0i64;
    for ti in 0..targets.len() {
        let actor = targets[ti].word(0x00) as i64;
        if actor == player_id {
            let raw = seam_call(seam, PLAYER_RAW, player, &[]);
            targets[ti].set_f32(raw_off, f32::from_bits(raw as u32));
            let scaled = seam_call(seam, SCALE_CALL, player, &[raw]);
            targets[ti].set_f32(scaled_off, f32::from_bits(scaled as u32));
        } else if actor != 0 {
            let p = vdispatch(seam, &mut actors[(actor - 1) as usize], 0x41c, &[]);
            if p != 0 {
                let busy = seam_call(seam, PROC_PRED, &mut procs[(p - 1) as usize], &[]) != 0;
                let st = stats_of[(p - 1) as usize];
                targets[ti].set_f32(raw_off, stats[(st - 1) as usize].f32_at(0xcc));
                targets[ti].set_f32(scaled_off, stats[(st - 1) as usize].f32_at(0xc8));
                if busy {
                    continue;
                }
            }
        }
        let scaled = targets[ti].f32_at(scaled_off);
        let raw = targets[ti].f32_at(raw_off);
        if scaled >= 0.0 && raw >= 0.0 {
            count += 1;
            let s = this.f32_at(0xc0) + scaled;
            this.set_f32(0xc0, s);
            let s = this.f32_at(0xc4) + raw;
            this.set_f32(0xc4, s);
        }
    }
    if count != 0 {
        let avg = this.f32_at(0xc4) / count as f32;
        this.set_f32(0xc4, avg);
    }
    this.set_f32(0xc8, 0.0);
    this.set_f32(0xcc, 0.0);
    let mut count2 = 0i64;
    for m in members {
        let a = m.word(0x00) as i64;
        let value: f32;
        if a == player_id {
            let v = seam_call(seam, SCALE_CALL, player, &[(-1.0f32).to_bits() as i64]);
            value = f32::from_bits(v as u32);
        } else if a == 0 {
            continue;
        } else {
            if seam_call(seam, ACTOR_CHECK_P, &mut actors[(a - 1) as usize], &[0]) != 0 {
                continue;
            }
            let p = vdispatch(seam, &mut actors[(a - 1) as usize], 0x41c, &[]);
            if p != 0 {
                let st = stats_of[(p - 1) as usize];
                value = stats[(st - 1) as usize].f32_at(0xc8);
            } else {
                let v = seam_call(seam, SCALE_CALL, &mut actors[(a - 1) as usize], &[(-1.0f32).to_bits() as i64]);
                value = f32::from_bits(v as u32);
            }
        }
        if value >= 0.0 {
            let s = this.f32_at(0xc8) + value;
            this.set_f32(0xc8, s);
            count2 += 1;
        }
    }
    if count2 != 0 {
        let avg = this.f32_at(0xc8) / count2 as f32;
        this.set_f32(0xcc, avg);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn f9a0_init() {
        let signs = [[true; 3]; 8];
        let mut out = [0.0f32; 24];
        und_79f9a0(&mut out, false, &signs, 1.0, &[]);
        assert_eq!(out[0], -f32::MAX);
    }
}
