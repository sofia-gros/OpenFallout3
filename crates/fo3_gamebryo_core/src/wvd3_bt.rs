// WV-D3 continuation: two routines (0x0078e9d0, 0x00722820).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const HEAP_ALLOC5: u32 = 0x0086_b930;
pub const HEAP_FREE8: u32 = 0x0086_ba60;
pub const LIST_DESTROY3: u32 = 0x006c_8220;
pub const TIME_NOW: u32 = 0x006e_2a90;
pub const ACTOR_ALT: u32 = 0x006f_57b0;
pub const INPUT_RECORD: u32 = 0x0040_60d0;
pub const PARSE_RECORD: u32 = 0x006b_4240;
pub const TARGET_LOCK: u32 = 0x00aa_ab30;
pub const HOLDER_CALL: u32 = 0x0045_c7f0;
pub const SEQUENCE_CALL: u32 = 0x008a_ecd0;
pub const CALLBACK_A: u32 = 0x006b_1f80;
pub const CALLBACK_B: u32 = 0x006b_22b0;
pub const NAME_LENGTH: u32 = 0xFFFF_0126;
pub const GET_TARGET: u32 = 0xFFFF_0127;
pub const TARGET_APPLY: u32 = 0xFFFF_0128;
pub const RECORD_EXTRA: u32 = 0xFFFF_0129;
pub const EXTRA_CONTEXT: u32 = 0xFFFF_012a;
pub const NEW_CALLBACK: u32 = 0xFFFF_012b;
pub const MAP_GET: u32 = 0xFFFF_012c;
pub const FIND_HOLDER: u32 = 0x0042_4d50;

/// 0x0078e9d0 - process the pending actors: build a pending
/// list (a fresh head node in the pool) from the argument list
/// (nodes: data at +0x00, next index+1 at +0x04; the walk runs
/// while nodes have data), adding each actor whose virtual at
/// byte offset 0x100 passes (the head-insert of the list add).
/// Then drain the pending list from its head: for each actor
/// that is not the player, has a processor (word at +0x60),
/// lacks flags bits 5 and 11 (word at +0x08) and lacks the byte
/// at +0xf8: compute the elapsed time from the processor's time
/// float (+0x20) against the clock call (0x006e2a90): now -
/// start, wrapped by +24 when now < start, and floored to 0
/// below 0.05. Unless the state test holds - the processor's
/// state (virtual at byte offset 0x228, called twice as
/// written) has kind byte (+0x20) 2, or the actor's alternate
/// call (0x006f57b0) passes - AND the processor's owner virtual
/// (byte offset 0x128) is the player: call the actor's virtual
/// at byte offset 0x25c with the elapsed time. Each drained
/// head is removed (the next node's contents move into the
/// head and the node is freed, 0x0086ba60). At the end the
/// pending head is destroyed (0x006c8220) and freed.
#[allow(clippy::too_many_arguments)]
pub fn und_78e9d0(
    seam: Seam,
    heap: &mut Obj,
    clock: &mut Obj,
    nodes: &mut Vec<Obj>,
    actors: &mut [Obj],
    procs: &mut [Obj],
    states: &[Obj],
    list_head: i64,
    player_id: i64,
) {
    seam_call(seam, HEAP_ALLOC5, heap, &[8]);
    nodes.push(Obj::new(None));
    let pending = nodes.len() as i64;
    // build
    let mut idx = list_head;
    while idx != 0 {
        let (data, next) = {
            let n = &nodes[(idx - 1) as usize];
            (n.word(0x00) as i64, n.word(0x04) as i64)
        };
        if data == 0 {
            break;
        }
        if vdispatch(seam, &mut actors[(data - 1) as usize], 0x100, &[]) != 0 {
            // Add(data) on the pending head
            let old = nodes[(pending - 1) as usize].word(0x00) as i64;
            if old == 0 {
                nodes[(pending - 1) as usize].set_word(0x00, data as u32);
            } else {
                let old_next = nodes[(pending - 1) as usize].word(0x04);
                let mut nn = Obj::new(None);
                nn.set_word(0x00, old as u32);
                nn.set_word(0x04, old_next);
                nodes.push(nn);
                let ni = nodes.len() as i64;
                nodes[(pending - 1) as usize].set_word(0x04, ni as u32);
                nodes[(pending - 1) as usize].set_word(0x00, data as u32);
            }
        }
        idx = next;
    }
    // drain
    loop {
        let data = nodes[(pending - 1) as usize].word(0x00) as i64;
        if data == 0 {
            break;
        }
        let actor = &mut actors[(data - 1) as usize];
        let proc = actor.word(0x60) as i64;
        let flags = actor.word(0x08);
        if data != player_id
            && proc != 0
            && (flags >> 5) & 1 == 0
            && (flags >> 11) & 1 == 0
            && actor.byte(0xf8) == 0
        {
            let start = procs[(proc - 1) as usize].f32_at(0x20);
            let now_bits = seam_call(seam, TIME_NOW, clock, &[]);
            let now = f32::from_bits(now_bits as u32);
            let mut elapsed = now - start;
            if now < start {
                elapsed = now + 24.0 - start;
            }
            if elapsed < 0.05 {
                elapsed = 0.0;
            }
            let st = vdispatch(seam, &mut procs[(proc - 1) as usize], 0x228, &[]);
            let state_ok = if st != 0 {
                let st2 = vdispatch(seam, &mut procs[(proc - 1) as usize], 0x228, &[]);
                st2 != 0 && states[(st2 - 1) as usize].byte(0x20) == 2
            } else {
                false
            };
            let cond = state_ok || seam_call(seam, ACTOR_ALT, actor, &[]) != 0;
            let skip = cond
                && vdispatch(seam, &mut procs[(proc - 1) as usize], 0x128, &[]) == player_id;
            if !skip {
                vdispatch(seam, actor, 0x25c, &[elapsed.to_bits() as i64]);
            }
        }
        // RemoveHead
        let next = nodes[(pending - 1) as usize].word(0x04) as i64;
        if next != 0 {
            let (nd, nn) = {
                let n = &nodes[(next - 1) as usize];
                (n.word(0x00), n.word(0x04))
            };
            nodes[(pending - 1) as usize].set_word(0x00, nd);
            nodes[(pending - 1) as usize].set_word(0x04, nn);
            seam_call(seam, HEAP_FREE8, heap, &[next]);
        } else {
            nodes[(pending - 1) as usize].set_word(0x00, 0);
        }
    }
    seam_call(seam, LIST_DESTROY3, &mut nodes[(pending - 1) as usize], &[]);
    seam_call(seam, HEAP_FREE8, heap, &[pending]);
}

/// 0x00722820 - apply an input record: when the input exists,
/// take its record (0x004060d0 with 0); when the record's name
/// length (modelled seam) is positive, parse it (0x006b4240).
/// Take the target from the source member (modelled seam on
/// this); without a target or a parse, return. Lock the target
/// (0x00aaab30, its lock member modelled on it) and apply the
/// parse (modelled seam with (parsed, true)). When the record
/// has an extra (modelled seam) and the global byte premise is
/// clear: delete the old callback (0x0086ba60) if any, and
/// create the new callback (modelled seam with (the extra's
/// context, the target)), stored at +0x84. Then: the holder for
/// the parsed key word (+0x0c) comes from the lookup
/// (0x00424d50 with the key); the sequence is the holder's map
/// value for the premise global key (modelled seam), or null
/// without a holder. When a sequence exists: call the holder
/// (0x0045c7f0 with 0.0), run the sequence (0x008aecd0 with (0,
/// false, 1.0, 0.0, 0, false)), set the holder's flags word
/// (+0x08) bit 3, store the premise initial time (double) into
/// the sequence's time at +0x48, and when a callback exists
/// notify it (0x006b1f80 with (true, (float)(the sequence's
/// duration double at +0x30 times the premise global double))).
/// Finally, when a callback exists, run its close call
/// (0x006b22b0 with 0.0).
#[allow(clippy::too_many_arguments)]
pub fn und_722820(
    seam: Seam,
    this: &mut Obj,
    heap: &mut Obj,
    input: Option<&mut Obj>,
    records: &mut [Obj],
    targets: &mut [Obj],
    callbacks: &mut [Obj],
    parseds: &[Obj],
    holders: &mut [Obj],
    sequences: &mut [Obj],
    global_byte_clear: bool,
    map_key: i64,
    initial_time: f64,
    global_double: f64,
) {
    let mut record = 0i64;
    let mut parsed = 0i64;
    if let Some(inp) = input {
        record = seam_call(seam, INPUT_RECORD, inp, &[0]);
        if record != 0
            && seam_call(seam, NAME_LENGTH, &mut records[(record - 1) as usize], &[]) > 0
        {
            parsed = seam_call(seam, PARSE_RECORD, heap, &[record]);
        }
    }
    let target = seam_call(seam, GET_TARGET, this, &[]);
    if target == 0 || parsed == 0 {
        return;
    }
    let t = &mut targets[(target - 1) as usize];
    seam_call(seam, TARGET_LOCK, t, &[]);
    seam_call(seam, TARGET_APPLY, t, &[parsed, 1]);
    if record != 0 {
        let extra = seam_call(seam, RECORD_EXTRA, &mut records[(record - 1) as usize], &[]);
        if extra != 0 && global_byte_clear {
            let old = this.word(0x84) as i64;
            if old != 0 {
                seam_call(seam, HEAP_FREE8, heap, &[old]);
            }
            this.set_word(0x84, 0);
            let ctx = seam_call(seam, EXTRA_CONTEXT, &mut records[(record - 1) as usize], &[]);
            let cb = seam_call(seam, NEW_CALLBACK, heap, &[ctx, target]);
            this.set_word(0x84, cb as u32);
        }
    }
    let key = parseds[(parsed - 1) as usize].word(0x0c) as i64;
    let holder = seam_call(seam, FIND_HOLDER, heap, &[key]);
    let sequence = if holder != 0 {
        seam_call(seam, MAP_GET, &mut holders[(holder - 1) as usize], &[map_key])
    } else {
        0
    };
    if sequence != 0 {
        let h = &mut holders[(holder - 1) as usize];
        seam_call(seam, HOLDER_CALL, h, &[0]);
        let s = &mut sequences[(sequence - 1) as usize];
        seam_call(seam, SEQUENCE_CALL, s, &[0, 0, 1.0f32.to_bits() as i64, 0, 0, 0]);
        let fl = h.word(0x08) | 8;
        h.set_word(0x08, fl);
        let bits = initial_time.to_bits();
        s.set_word(0x48, (bits & 0xffff_ffff) as u32);
        s.set_word(0x4c, (bits >> 32) as u32);
        let cb = this.word(0x84) as i64;
        if cb != 0 {
            let dur_bits = (s.word(0x30) as u64) | ((s.word(0x34) as u64) << 32);
            let duration = (f64::from_bits(dur_bits) * global_double) as f32;
            seam_call(seam, CALLBACK_A, &mut callbacks[(cb - 1) as usize], &[1, duration.to_bits() as i64]);
        }
    }
    let cb = this.word(0x84) as i64;
    if cb != 0 {
        seam_call(seam, CALLBACK_B, &mut callbacks[(cb - 1) as usize], &[0]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn e9d0_empty() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut heap = Obj::new(None);
        let mut clock = Obj::new(None);
        let mut nodes: Vec<Obj> = Vec::new();
        let mut actors: Vec<Obj> = Vec::new();
        let mut procs: Vec<Obj> = Vec::new();
        let states: Vec<Obj> = Vec::new();
        und_78e9d0(&mut seam, &mut heap, &mut clock, &mut nodes, &mut actors, &mut procs, &states, 0, 1);
    }
}
