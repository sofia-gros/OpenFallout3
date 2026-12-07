// WV-D3 bundle B batch 4: six routines (0x007928a0, 0x00792fb0,
// 0x00793150, 0x00793af0, 0x00793f90, 0x00794040).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const ID_ALLOC: u32 = 0x0086_bcb0;
pub const LOCK_ACQUIRE: u32 = 0x0040_9a80;
pub const MEMSET_CALL: u32 = 0x00c0_0610;
pub const LIST_CLEAR2: u32 = 0x006c_8220;
pub const ITEM_DTOR4: u32 = 0x007e_acc0;
pub const HEAP_FREE4: u32 = 0x0086_ba60;
pub const MEMBER_A_CALL: u32 = 0x0078_ba60;
pub const MEMBER_B_CALL: u32 = 0x005e_4e20;
pub const MEMBER_C_CALL: u32 = 0x0072_6460;
pub const MEMBER_D_CALL: u32 = 0x0074_9ba0;
pub const ACTOR_VALUE: u32 = 0x0076_50b0;
pub const ACTOR_CALL_D1: u32 = 0x0076_54f0;
pub const SUB_CALL_D1: u32 = 0x0078_ba80;
pub const FREE_CALL_D1: u32 = 0x0078_ec70;
pub const SET_INSERT: u32 = 0x005b_5fd0;
pub const REF_CALL_D1: u32 = 0x0071_ed50;
pub const REF_INFO: u32 = 0x0076_6b00;
pub const INFO_CALL_A: u32 = 0x0091_9380;
pub const INFO_CALL_B: u32 = 0x0091_86d0;
pub const FREE_CALL_D2: u32 = 0x0057_0ad0;
pub const PLAYER_INNER_D: u32 = 0x0076_c8e0;
pub const REF_TICK_D: u32 = 0x007b_bdb0;
pub const CREATE_SEM_S: u32 = 0xFFFF_0197;
pub const LOCK_RELEASE_S: u32 = 0xFFFF_0198;
pub const PERF_FREQ_S: u32 = 0xFFFF_0199;
pub const CLOSE_HANDLE_S: u32 = 0xFFFF_019a;

/// 0x007928a0 - construct the list object: take a fresh id
/// from the allocator (0x0086bcb0) into the id word (premise
/// layout at +0x10, after the base list's head/tail/count), then
/// reset the base list (head, tail and count words at +0x04,
/// +0x08, +0x0c zeroed).
pub fn und_7928a0(seam: Seam, this: &mut Obj, heap: &mut Obj) {
    let id = seam_call(seam, ID_ALLOC, heap, &[]);
    this.set_word(0x10, id as u32);
    this.set_word(0x04, 0);
    this.set_word(0x08, 0);
    this.set_word(0x0c, 0);
}

/// 0x00792fb0 - construct the manager: zero the semaphore count
/// (word at +0x10364), set the maximum word (+0x1036c) to 0x28
/// and create the semaphore (modelled seam with (0, 0, 0x28,
/// 0); the handle word at +0x10368). Set the true bytes
/// (+0x10345, +0x10344, +0x1034c, +0x1034d, +0x1034e, +0x1034f,
/// +0x10350), clear the false bytes (+0x10346, +0x15c, +0x15d,
/// +0x10351, +0x10352), zero the words (+0x10348, +0x10320,
/// +0x10324, +0x44, +0x10354, +0x1035c), copy the premise float
/// into +0x10360 and zero the floats (+0x154, +0x158, +0x10358).
/// Acquire the lock (0x00409a80 with 0), zero the actor array
/// (0x00c00610 with (array, 0, its size) - the array is a
/// premise region, zeroed through the seam), zero the count
/// word (+0x208, after the fifty actor words at +0x08), release
/// the lock (modelled seam) and query the performance frequency
/// (modelled seam).
pub fn und_792fb0(seam: Seam, this: &mut Obj, heap: &mut Obj, freq_float: f32) {
    this.set_word(0x10364, 0);
    this.set_word(0x1036c, 0x28);
    let handle = seam_call(seam, CREATE_SEM_S, heap, &[0, 0, 0x28, 0]);
    this.set_word(0x10368, handle as u32);
    for off in [0x10345usize, 0x10344, 0x1034c, 0x1034d, 0x1034e, 0x1034f, 0x10350] {
        this.set_byte(off, 1);
    }
    for off in [0x10346usize, 0x15c, 0x15d, 0x10351, 0x10352] {
        this.set_byte(off, 0);
    }
    for off in [0x10348usize, 0x10320, 0x10324, 0x44, 0x10354, 0x1035c] {
        this.set_word(off, 0);
    }
    this.set_f32(0x10360, freq_float);
    this.set_f32(0x154, 0.0);
    this.set_f32(0x158, 0.0);
    this.set_f32(0x10358, 0.0);
    seam_call(seam, LOCK_ACQUIRE, this, &[0]);
    seam_call(seam, MEMSET_CALL, heap, &[0, 0, 50 * 4]);
    this.set_word(0x208, 0);
    seam_call(seam, LOCK_RELEASE_S, this, &[]);
    seam_call(seam, PERF_FREQ_S, heap, &[]);
}

/// 0x00793150 - destroy the manager: for each of the five lists
/// (head words at +0x44): while the list head holds an item,
/// destroy it (0x007eacc0) and free it (0x0086ba60), then pop
/// the head (the head takes the next node's contents, the next
/// node is freed through the list clear 0x006c8220 convention);
/// destroy the list itself (0x006c8220, then free). Clear the
/// embedded lists at +0x70 and +0x80 (0x006c8220). The member
/// teardowns follow in reverse declaration order, as the
/// compiler emits them: the handle member (modelled close
/// seam), the member at +0x10328 (0x00749ba0), the member at
/// +0x160 (0x00726460), the embedded list at +0x102e4
/// (0x006c8220), the members at +0x60 and +0x58 (0x005e4e20
/// each) and the member at +0x04 (0x0078ba60) - all folded onto
/// this with their offsets as the first argument.
pub fn und_793150(seam: Seam, this: &mut Obj, heap: &mut Obj, nodes: &mut [Obj], items: &mut [Obj]) {
    for li in 0..5usize {
        let list = this.word(0x44 + 4 * li) as i64;
        if list != 0 {
            loop {
                let item = nodes[(list - 1) as usize].word(0x00) as i64;
                if item == 0 {
                    break;
                }
                seam_call(seam, ITEM_DTOR4, &mut items[(item - 1) as usize], &[]);
                seam_call(seam, HEAP_FREE4, heap, &[item]);
                let next = nodes[(list - 1) as usize].word(0x04) as i64;
                if next != 0 {
                    let n = nodes[(next - 1) as usize].clone();
                    nodes[(list - 1) as usize].set_word(0x00, n.word(0x00));
                    nodes[(list - 1) as usize].set_word(0x04, n.word(0x04));
                    nodes[(next - 1) as usize].set_word(0x04, 0);
                } else {
                    nodes[(list - 1) as usize].set_word(0x00, 0);
                }
            }
            seam_call(seam, LIST_CLEAR2, &mut nodes[(list - 1) as usize], &[]);
            seam_call(seam, HEAP_FREE4, heap, &[list]);
        }
    }
    seam_call(seam, LIST_CLEAR2, this, &[0x70]);
    seam_call(seam, LIST_CLEAR2, this, &[0x80]);
    seam_call(seam, CLOSE_HANDLE_S, heap, &[0x10368]);
    seam_call(seam, MEMBER_D_CALL, this, &[0x10328]);
    seam_call(seam, MEMBER_C_CALL, this, &[0x160]);
    seam_call(seam, LIST_CLEAR2, this, &[0x102e4]);
    seam_call(seam, MEMBER_B_CALL, this, &[0x60]);
    seam_call(seam, MEMBER_B_CALL, this, &[0x58]);
    seam_call(seam, MEMBER_A_CALL, this, &[0x04]);
}

/// 0x00793af0 - sweep a node chain (nodes: actor at +0x00, next
/// index at +0x04) from the given start node: while the node
/// exists and has an actor: the actor is accepted when its
/// virtual at byte offset 0xfc passes; advance; for an accepted
/// actor - in mode: when its flags word (+0x08) has neither bit
/// 5 nor bit 11: when it is not the player, has a processor
/// (word at +0x60) and fails its virtual at byte offset 0x260,
/// restart the walk from the start node; when either bit is
/// set and it has a processor: take its value (0x007650b0),
/// register it with the sub member (0x0078ba80 with (actor,
/// value), folded onto this) and call it (0x007654f0). Out of
/// mode: run the free call (0x0078ec70 with the actor).
pub fn und_793af0(
    seam: Seam,
    this: &mut Obj,
    heap: &mut Obj,
    nodes: &[Obj],
    actors: &mut [Obj],
    start: i64,
    mode: i64,
    player_id: i64,
) {
    let mut node = start;
    while node != 0 {
        let actor_id = nodes[(node - 1) as usize].word(0x00) as i64;
        if actor_id == 0 {
            break;
        }
        let accepted = vdispatch(seam, &mut actors[(actor_id - 1) as usize], 0xfc, &[]) != 0;
        node = nodes[(node - 1) as usize].word(0x04) as i64;
        if !accepted {
            continue;
        }
        if mode != 0 {
            let flags = actors[(actor_id - 1) as usize].word(0x08);
            let bit5 = (flags >> 5) & 1;
            let bit11 = (flags >> 11) & 1;
            if bit5 == 0 && bit11 == 0 {
                if actor_id != player_id
                    && actors[(actor_id - 1) as usize].word(0x60) != 0
                    && vdispatch(seam, &mut actors[(actor_id - 1) as usize], 0x260, &[]) == 0
                {
                    node = start;
                }
            } else if actors[(actor_id - 1) as usize].word(0x60) != 0 {
                let value = seam_call(seam, ACTOR_VALUE, &mut actors[(actor_id - 1) as usize], &[]);
                seam_call(seam, SUB_CALL_D1, this, &[actor_id, value]);
                seam_call(seam, ACTOR_CALL_D1, &mut actors[(actor_id - 1) as usize], &[]);
            }
        } else {
            seam_call(seam, FREE_CALL_D1, heap, &[actor_id]);
        }
    }
}

/// 0x00793f90 - file an item by type: without an item, return.
/// When its type (virtual at byte offset 0x9c) is in [4, 6],
/// insert it into the set member at +0x60, else into the one at
/// +0x58 (0x005b5fd0, folded onto this with the offset as the
/// first argument).
pub fn und_793f90(seam: Seam, this: &mut Obj, items: &mut [Obj], item: i64) {
    if item == 0 {
        return;
    }
    let ty = vdispatch(seam, &mut items[(item - 1) as usize], 0x9c, &[]);
    if (4..=6).contains(&ty) {
        seam_call(seam, SET_INSERT, this, &[0x60, item]);
    } else {
        seam_call(seam, SET_INSERT, this, &[0x58, item]);
    }
}

/// 0x00794040 - the manager tick: for each reference (count
/// word at +0x24, premise array): skip nulls. When its virtual
/// at byte offset 0x100 fails or its flags word (+0x08) has
/// bit 21: when its virtual at byte offset 0x220 passes, tick
/// it (0x007bbdb0 with the delta); continue. Otherwise call it
/// (0x0071ed50); call its processor (word at +0x60) through the
/// virtual at byte offset 0x104; when its info object (word at
/// +0xa8) has its word at +0x18 set: take the info (0x00766b00)
/// and register (0x00919380 with (the reference's virtual at
/// byte offset 0x1d0 result, the info's short at +0x02)); run
/// the info object's second call (0x009186d0). When the
/// reference's virtual at byte offset 0x22c (with 0) fails, run
/// the free call (0x00570ad0 with it). Run its virtual at byte
/// offset 0x34c with (delta, the player's inner call
/// 0x0076c8e0 result). When it has a processor: run the
/// processor's virtuals at byte offsets 0x4f8 (with (reference,
/// 0)), 0x170 and 0x1d4 (with the reference). After the loop,
/// tick the embedded list (0x007927d0 with the delta, on this)
/// and run the player's processor's virtual at byte offset
/// 0x170 with the player.
pub fn und_794040(
    seam: Seam,
    this: &mut Obj,
    heap: &mut Obj,
    refs: &mut [Obj],
    procs: &mut [Obj],
    infos: &mut [Obj],
    player: &mut Obj,
    array: &[i64],
    delta: f32,
    player_id: i64,
) {
    let count = this.word(0x24) as i64;
    let mut i = 0i64;
    while i < count {
        let r = array[i as usize];
        i += 1;
        if r == 0 {
            continue;
        }
        let failed = vdispatch(seam, &mut refs[(r - 1) as usize], 0x100, &[]) == 0
            || (refs[(r - 1) as usize].word(0x08) >> 21) & 1 != 0;
        if failed {
            if vdispatch(seam, &mut refs[(r - 1) as usize], 0x220, &[]) != 0 {
                seam_call(seam, REF_TICK_D, &mut refs[(r - 1) as usize], &[delta.to_bits() as i64]);
            }
            continue;
        }
        seam_call(seam, REF_CALL_D1, &mut refs[(r - 1) as usize], &[]);
        let proc_id = refs[(r - 1) as usize].word(0x60) as i64;
        if proc_id != 0 {
            vdispatch(seam, &mut procs[(proc_id - 1) as usize], 0x104, &[]);
        }
        let info = refs[(r - 1) as usize].word(0xa8) as i64;
        if info != 0 {
            if infos[(info - 1) as usize].word(0x18) != 0 {
                let p = seam_call(seam, REF_INFO, &mut refs[(r - 1) as usize], &[0]);
                let n = infos[(p - 1) as usize].u16_at(0x02) as i64;
                let v = vdispatch(seam, &mut refs[(r - 1) as usize], 0x1d0, &[]);
                seam_call(seam, INFO_CALL_A, &mut infos[(info - 1) as usize], &[v, n]);
            }
            seam_call(seam, INFO_CALL_B, &mut infos[(info - 1) as usize], &[]);
        }
        if vdispatch(seam, &mut refs[(r - 1) as usize], 0x22c, &[0]) == 0 {
            seam_call(seam, FREE_CALL_D2, heap, &[r]);
        }
        let inner = seam_call(seam, PLAYER_INNER_D, player, &[]);
        vdispatch(seam, &mut refs[(r - 1) as usize], 0x34c, &[delta.to_bits() as i64, inner]);
        if proc_id != 0 {
            vdispatch(seam, &mut procs[(proc_id - 1) as usize], 0x4f8, &[r, 0]);
            vdispatch(seam, &mut procs[(proc_id - 1) as usize], 0x170, &[r]);
            vdispatch(seam, &mut procs[(proc_id - 1) as usize], 0x1d4, &[r]);
        }
    }
    seam_call(seam, 0x0079_27d0, this, &[delta.to_bits() as i64]);
    let pproc = player.word(0x60) as i64;
    if pproc != 0 {
        vdispatch(seam, &mut procs[(pproc - 1) as usize], 0x170, &[player_id]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn f90_no_item() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut this = Obj::new(None);
        let mut items: Vec<Obj> = Vec::new();
        und_793f90(&mut seam, &mut this, &mut items, 0);
    }
}
