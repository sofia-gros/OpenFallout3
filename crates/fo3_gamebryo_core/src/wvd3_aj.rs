// WV-D3 bundle A continued: six small routines (0x00729880,
// 0x0072a300, 0x0072a990, 0x0072a700, 0x0072a9e0, 0x00727a80).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

/// Scene activation helpers.
pub const SCENE_CHECK: u32 = 0x0072_4400;
pub const SCENE_SERVICE: u32 = 0x006f_3280;
pub const MANAGER_GET: u32 = 0x0061_9e90;
/// Stat increment helpers.
pub const STAT_LEVEL: u32 = 0x006f_4cd0;
pub const STAT_ADJUST: u32 = 0x0054_3420;
pub const STAT_CONTEXT: u32 = 0x00bc_ff30;
pub const STAT_ROUND: u32 = 0x00c0_3f30;
pub const STAT_MAX: u32 = 0x0058_50f0;
/// Global release call and the heap free.
pub const RELEASE_CALL: u32 = 0x0042_9640;
pub const HEAP_FREE: u32 = 0x0086_ba60;
/// Stream write for the tagged value.
pub const STREAM_WRITE: u32 = 0x006e_0750;
/// Matrix update / invert / multiply.
pub const OBJ_UPDATE: u32 = 0x0082_64c0;
pub const MAT_INVERT: u32 = 0x0047_5380;
pub const MAT_MUL: u32 = 0x0042_4020;
/// Queue erase on the manager.
pub const QUEUE_ERASE: u32 = 0x0042_1610;

/// 0x00729880 - activate the owner's scene target: the selected
/// object is the thread-local premise when the owner is the
/// thread-local owner, else the data block's selected word
/// (data at owner +0x58, selected at data +0x14; zero without
/// data). No selection returns. When the scene check (0x00724400)
/// passes, run the service (0x006f3280 with the owner) and return.
/// When the owner is the player premise, call the manager's table
/// entry at byte offset 0x28 (manager from 0x00619e90). Call the
/// target's table entry at byte offset 0x464 (target at owner
/// +0x5c) with 1, 2, 4 and 16, then its entry at byte offset 0x460
/// with the owner. When the owner is the player, call the
/// manager's entry at byte offset 0x24. Finally, when the target's
/// count word (+0x28) is zero, set its float at +0x41c to 0.0.
#[allow(clippy::too_many_arguments)]
pub fn und_729880(
    seam: Seam,
    owner: &mut Obj,
    data: &Obj,
    target: &mut Obj,
    service: &mut Obj,
    manager: &mut Obj,
    is_tls_owner: bool,
    tls_selected: i64,
    is_player: bool,
) {
    let selected = if is_tls_owner {
        tls_selected
    } else if owner.word(0x58) != 0 {
        data.word(0x14) as i64
    } else {
        0
    };
    if selected == 0 {
        return;
    }
    if seam_call(seam, SCENE_CHECK, owner, &[]) != 0 {
        seam_call(seam, SCENE_SERVICE, service, &[1]);
        return;
    }
    if is_player {
        seam_call(seam, MANAGER_GET, manager, &[]);
        vdispatch(seam, manager, 0x28, &[]);
    }
    for v in [1i64, 2, 4, 16] {
        vdispatch(seam, target, 0x464, &[v]);
    }
    vdispatch(seam, target, 0x460, &[1]);
    if is_player {
        seam_call(seam, MANAGER_GET, manager, &[]);
        vdispatch(seam, manager, 0x24, &[]);
    }
    if target.word(0x28) == 0 {
        target.set_word(0x41c, 0);
    }
}

/// 0x0072a300 - increment a player stat by an amount: when the
/// player's level (0x006f4cd0) is below the premise limit:
/// adjustment starts as the amount as float; the adjust call
/// (0x00543420 with (9, player, adjustment)) leaves the adjusted
/// float in the player scratch word +0x00; post the context note
/// (0x00bcff30 with the premise string id and 289); round through
/// 0x00c03f30 giving delta as int; sum = the stat block's get
/// (virtual at byte offset 0x08 on the stat block at player
/// +0xa0, with 24) + delta; maximum = 0x005850f0 with the limit;
/// when sum exceeds maximum, delta += maximum - sum; add through
/// the player's virtual at byte offset 0x3a4 with (24, delta, 0).
pub fn und_72a300(seam: Seam, player: &mut Obj, stat: &mut Obj, context: &mut Obj, amount: i64, limit: i64, note_id: i64) {
    if seam_call(seam, STAT_LEVEL, player, &[]) >= limit {
        return;
    }
    let adj = seam_call(seam, STAT_ADJUST, player, &[9, (amount as f32).to_bits() as i64]);
    let _ = adj;
    let adjustment = f32::from_bits(player.word(0x00));
    seam_call(seam, STAT_CONTEXT, context, &[note_id, 289]);
    let rounded = f32::from_bits(seam_call(seam, STAT_ROUND, player, &[adjustment.to_bits() as i64]) as u32);
    let mut delta = rounded as i64;
    let get = vdispatch(seam, stat, 0x08, &[24]);
    let sum = get + delta;
    let maximum = seam_call(seam, STAT_MAX, player, &[limit]);
    if sum > maximum {
        delta += maximum - sum;
    }
    vdispatch(seam, player, 0x3a4, &[24, delta, 0]);
}

/// 0x0072a990 - release the twelve global slots: for each index,
/// when the object exists, call the service (0x00429640) with
/// (its resource word at +0x08, 1, 1) and clear the slot; when the
/// paired handle exists, free it (0x0086ba60) and clear it. The
/// two global arrays are the premise slices.
pub fn und_72a990(seam: Seam, service: &mut Obj, heap: &mut Obj, objects: &[Obj], slots: &mut [i64], handles: &mut [i64]) {
    for i in 0..12usize {
        if slots[i] != 0 {
            let res = objects[(slots[i] - 1) as usize].word(0x08) as i64;
            seam_call(seam, RELEASE_CALL, service, &[res, 1, 1]);
            slots[i] = 0;
        }
        if handles[i] != 0 {
            seam_call(seam, HEAP_FREE, heap, &[handles[i]]);
            handles[i] = 0;
        }
    }
}

/// 0x0072a700 - write the owner's tagged value to the stream: the
/// tag byte at data +0x00 (1 byte), then the value word at data
/// +0x04 (4 bytes), both through 0x006e0750.
pub fn und_72a700(seam: Seam, stream: &mut Obj, data: &Obj) {
    let tag = data.byte(0x00) as i64;
    seam_call(seam, STREAM_WRITE, stream, &[tag, 1]);
    let value = data.word(0x04) as i64;
    seam_call(seam, STREAM_WRITE, stream, &[value, 4]);
}

/// 0x0072a9e0 - recompute a global object's matrix delta: when
/// both the object and handle slots at the index exist: when the
/// index is non-zero, first update the object (0x008264c0) with
/// its inner value (inner at +0x0c, its float at +0x14) in an
/// update whose first flag is set; save the object's matrix (nine
/// floats at +0x34); update again with the given value; invert the
/// saved matrix (0x00475380) - on failure the inverse is the zero
/// matrix; write the product inverse * (saved, current) through
/// 0x00424020 into the output; return the handle. Otherwise write
/// the premise default matrix into the output and return zero.
/// The multiply result is read back from the scratch's nine words.
#[allow(clippy::too_many_arguments)]
pub fn und_72a9e0(
    seam: Seam,
    scratch: &mut Obj,
    objects: &mut [Obj],
    inners: &[Obj],
    slots: &[i64],
    handles: &[i64],
    index: i64,
    value: f32,
    output: &mut [f32; 9],
    default_matrix: [f32; 9],
) -> i64 {
    let object_id = slots[index as usize];
    let handle = handles[index as usize];
    if object_id == 0 || handle == 0 {
        *output = default_matrix;
        return 0;
    }
    let object = &mut objects[(object_id - 1) as usize];
    if index != 0 {
        let inner = object.word(0x0c) as i64;
        let iv = inners[(inner - 1) as usize].f32_at(0x14);
        seam_call(seam, OBJ_UPDATE, object, &[iv.to_bits() as i64, 1]);
    }
    let mut saved = [0.0f32; 9];
    for (i, s) in saved.iter_mut().enumerate() {
        *s = object.f32_at(0x34 + 4 * i);
    }
    seam_call(seam, OBJ_UPDATE, object, &[value.to_bits() as i64, 1]);
    let mut current = [0.0f32; 9];
    for (i, c) in current.iter_mut().enumerate() {
        *c = object.f32_at(0x34 + 4 * i);
    }
    let ok = seam_call(seam, MAT_INVERT, scratch, &[index]);
    let mut inverse = [0.0f32; 9];
    if ok != 0 {
        for (i, v) in inverse.iter_mut().enumerate() {
            *v = f32::from_bits(scratch.word(4 * i));
        }
    }
    let mut args: Vec<i64> = Vec::new();
    for v in inverse.iter().chain(saved.iter()).chain(current.iter()) {
        args.push(v.to_bits() as i64);
    }
    seam_call(seam, MAT_MUL, scratch, &args);
    for (i, o) in output.iter_mut().enumerate() {
        *o = f32::from_bits(scratch.word(4 * i));
    }
    handle
}

/// 0x00727a80 - when the value exists, erase it from the manager's
/// queue (0x00421610 with the value).
pub fn und_727a80(seam: Seam, manager: &mut Obj, value_id: i64) {
    if value_id != 0 {
        seam_call(seam, QUEUE_ERASE, manager, &[value_id]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queue_noop() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut mgr = Obj::new(None);
        und_727a80(&mut seam, &mut mgr, 0);
    }
}
