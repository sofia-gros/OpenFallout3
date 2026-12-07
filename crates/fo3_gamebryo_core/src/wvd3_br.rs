// WV-D3 continuation: two routines (0x0078d490, 0x0078cb00).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const ACTOR_REL: u32 = 0x006f_7610;
pub const GET_PACKAGE: u32 = 0xFFFF_0125;
pub const PACKAGE_CHECK: u32 = 0x0079_9540;
pub const ACTOR_OTHER: u32 = 0x006f_55f0;
pub const ACTOR_CALL: u32 = 0x006f_9af0;

/// 0x0078d490 - whether any actor relates to the target as
/// type 3: walk the premise array (count word at +0x24) until
/// found. The current actor is sticky: it is replaced whenever
/// an entry passes its actor virtual (byte offset 0x100).
/// Whenever a current actor exists, is alive (virtual at byte
/// offset 0x218) and its relation call (0x006f7610 with the
/// target) returns 3: it qualifies when any of these fails -
/// its byte at +0xf8, its package (modelled seam), the
/// package's target word (+0x00) matching, or the package check
/// (0x00799540). Returns the found flag.
pub fn und_78d490(
    seam: Seam,
    this: &Obj,
    actors: &mut [Obj],
    array: &[i64],
    packages: &mut [Obj],
    target: i64,
) -> bool {
    let count = this.word(0x24) as i64;
    let mut found = false;
    let mut actor = 0i64;
    let mut i = 0i64;
    while i < count && !found {
        let a_id = array[i as usize];
        i += 1;
        if a_id != 0 && vdispatch(seam, &mut actors[(a_id - 1) as usize], 0x100, &[]) != 0 {
            actor = a_id;
        }
        if actor != 0 {
            let a = &mut actors[(actor - 1) as usize];
            if vdispatch(seam, a, 0x218, &[]) != 0
                && seam_call(seam, ACTOR_REL, a, &[target]) == 3
            {
                let pkg = seam_call(seam, GET_PACKAGE, a, &[]);
                if a.byte(0xf8) == 0
                    || pkg == 0
                    || packages[(pkg - 1) as usize].word(0x00) as i64 != target
                    || seam_call(seam, PACKAGE_CHECK, &mut packages[(pkg - 1) as usize], &[]) == 0
                {
                    found = true;
                }
            }
        }
    }
    found
}

/// 0x0078cb00 - process the listed actors: the list head is
/// embedded in the owner (data word at +0x78, next index+1 at
/// +0x7c; further nodes in the pool). The walk continues while
/// nodes have data. For each actor: skip when its virtual at
/// byte offset 0x100 fails, its flags word (+0x08) has bit 21,
/// or its processor (word at +0x60) is missing or the
/// processor's state virtual (byte offset 0x278) returns null.
/// Take the other reference (0x006f55f0) and the state (the
/// state virtual called again, as written). When the state
/// exists and its kind byte (+0x20) is 2: take the other
/// reference again; when it exists and passes the 0x100
/// virtual, call the processor's virtual at byte offset 0xc8
/// with (actor, state, 0). Otherwise, when the first other
/// reference exists, passes the 0x100 virtual and is not the
/// player (premise id), run the actor call (0x006f9af0 with
/// it).
pub fn und_78cb00(
    seam: Seam,
    this: &Obj,
    nodes: &[Obj],
    actors: &mut [Obj],
    procs: &mut [Obj],
    states: &[Obj],
    player_id: i64,
) {
    let mut data = this.word(0x78) as i64;
    let mut next = this.word(0x7c) as i64;
    loop {
        if data == 0 {
            break;
        }
        process_cb00(seam, data, actors, procs, states, player_id);
        if next == 0 {
            break;
        }
        let n = &nodes[(next - 1) as usize];
        data = n.word(0x00) as i64;
        next = n.word(0x04) as i64;
    }
}

fn process_cb00(
    seam: Seam,
    actor_id: i64,
    actors: &mut [Obj],
    procs: &mut [Obj],
    states: &[Obj],
    player_id: i64,
) {
    let actor = &mut actors[(actor_id - 1) as usize];
    if vdispatch(seam, actor, 0x100, &[]) == 0 {
        return;
    }
    if (actor.word(0x08) >> 21) & 1 != 0 {
        return;
    }
    let proc = actor.word(0x60) as i64;
    if proc == 0 {
        return;
    }
    if vdispatch(seam, &mut procs[(proc - 1) as usize], 0x278, &[]) == 0 {
        return;
    }
    let pl = seam_call(seam, ACTOR_OTHER, actor, &[]);
    let st = vdispatch(seam, &mut procs[(proc - 1) as usize], 0x278, &[]);
    if st != 0 && states[(st - 1) as usize].byte(0x20) == 2 {
        let other = seam_call(seam, ACTOR_OTHER, actor, &[]);
        if other != 0 && vdispatch(seam, &mut actors[(other - 1) as usize], 0x100, &[]) != 0 {
            vdispatch(seam, &mut procs[(proc - 1) as usize], 0xc8, &[actor_id, st, 0]);
        }
    } else if pl != 0 {
        let pl_ok = vdispatch(seam, &mut actors[(pl - 1) as usize], 0x100, &[]) != 0;
        if pl_ok && pl != player_id {
            let actor = &mut actors[(actor_id - 1) as usize];
            seam_call(seam, ACTOR_CALL, actor, &[pl]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn d490_empty() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let this = Obj::new(None);
        let mut actors: Vec<Obj> = Vec::new();
        let mut packages: Vec<Obj> = Vec::new();
        assert!(!und_78d490(&mut seam, &this, &mut actors, &[], &mut packages, 0));
    }
}
