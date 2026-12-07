// WV-D3 continuation: two routines (0x00780f40, 0x0078c800).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const LOG_TEXT: u32 = 0x0088_7da0;
pub const LIST_APPEND3: u32 = 0x0049_fac0;
pub const TEXT_BUILD: u32 = 0x0040_3a00;
pub const NOTIFY_CALL: u32 = 0x0061_95d0;
pub const MESSAGE_SHOW2: u32 = 0x0061_b850;
pub const QCONTAINS: u32 = 0xFFFF_012f;
pub const CLOCK_NOW2: u32 = 0x006e_2a90;
pub const ACTOR_INNER: u32 = 0x004e_8880;
pub const ACTOR_ALT2: u32 = 0x006f_57b0;

/// 0x00780f40 - post a message item: without an item, log the
/// premise message (0x00887da0) and return. When the item is
/// not in the list (the contains query, modelled seam on this):
/// append it (0x0049fac0, the list member modelled on this);
/// build the text (0x00403a00 with (the premise format id, the
/// item's name id at +0x4c or the premise default id when
/// null)); when notifying, run the notify call (0x006195d0
/// with the text). Finally show the message (0x0061b850 with
/// (text, 0, 0, the premise icon id, the premise float bits)).
/// When the item was already listed, the text stays the empty
/// premise (id 0), as written.
#[allow(clippy::too_many_arguments)]
pub fn und_780f40(
    seam: Seam,
    this: &mut Obj,
    heap: &mut Obj,
    items: &[Obj],
    item: i64,
    notify: bool,
    log_id: i64,
    format_id: i64,
    default_name: i64,
    icon_id: i64,
    float_bits: i64,
) {
    if item == 0 {
        seam_call(seam, LOG_TEXT, heap, &[log_id]);
        return;
    }
    let mut text = 0i64;
    if seam_call(seam, QCONTAINS, this, &[item]) == 0 {
        seam_call(seam, LIST_APPEND3, this, &[item]);
        let name = items[(item - 1) as usize].word(0x4c) as i64;
        let name = if name == 0 { default_name } else { name };
        text = seam_call(seam, TEXT_BUILD, heap, &[format_id, name]);
        if notify {
            seam_call(seam, NOTIFY_CALL, heap, &[text]);
        }
    }
    seam_call(seam, MESSAGE_SHOW2, heap, &[text, 0, 0, icon_id, float_bits]);
}

/// 0x0078c800 - the manager sweep (the same shape as the
/// pending-list routine's inner step): for each actor (count
/// word at +0x24) of the premise array: skip when its virtual
/// at byte offset 0x100 fails, its flags word (+0x08) has bit
/// 21, both its word at +0x3c and its inner call (0x004e8880)
/// are empty, it is the player, its processor (word at +0x60)
/// is missing, its flags have bit 5 or bit 11, or its byte at
/// +0xf8 is set. Compute the elapsed time from the processor's
/// time float (+0x20) against the clock (0x006e2a90), wrapping
/// by +24 and flooring below 0.05 to 0. Unless the state test
/// holds - the processor's state (virtual at byte offset
/// 0x228; the second call reads the actor's processor again,
/// as written) has kind byte (+0x20) 2, or the actor's
/// alternate call (0x006f57b0) passes - AND the processor's
/// owner virtual (byte offset 0x128) is the player: call the
/// actor's virtual at byte offset 0x25c with the elapsed time.
pub fn und_78c800(
    seam: Seam,
    this: &Obj,
    clock: &mut Obj,
    actors: &mut [Obj],
    array: &[i64],
    procs: &mut [Obj],
    states: &[Obj],
    player_id: i64,
) {
    let count = this.word(0x24) as i64;
    let mut i = 0i64;
    while i < count {
        let a_id = array[i as usize];
        i += 1;
        if a_id == 0 {
            continue;
        }
        let a = &mut actors[(a_id - 1) as usize];
        if vdispatch(seam, a, 0x100, &[]) == 0 {
            continue;
        }
        let flags = a.word(0x08);
        if (flags >> 21) & 1 != 0 {
            continue;
        }
        if a.word(0x3c) == 0 && seam_call(seam, ACTOR_INNER, a, &[]) == 0 {
            continue;
        }
        if a_id == player_id {
            continue;
        }
        let proc = a.word(0x60) as i64;
        if proc == 0 {
            continue;
        }
        if (flags >> 5) & 1 != 0 || (flags >> 11) & 1 != 0 {
            continue;
        }
        if a.byte(0xf8) != 0 {
            continue;
        }
        let start = procs[(proc - 1) as usize].f32_at(0x20);
        let now = f32::from_bits(seam_call(seam, CLOCK_NOW2, clock, &[]) as u32);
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
        let cond = state_ok || seam_call(seam, ACTOR_ALT2, a, &[]) != 0;
        let skip = cond
            && vdispatch(seam, &mut procs[(proc - 1) as usize], 0x128, &[]) == player_id;
        if !skip {
            vdispatch(seam, a, 0x25c, &[elapsed.to_bits() as i64]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn f40_no_item() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut this = Obj::new(None);
        let mut heap = Obj::new(None);
        und_780f40(&mut seam, &mut this, &mut heap, &[], 0, false, 0, 0, 0, 0, 0);
    }
}
