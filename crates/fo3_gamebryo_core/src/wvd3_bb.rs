// WV-D3 continuation: two routines (0x00780cc0, 0x0078d030).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const VIEWER_FROM_NAME: u32 = 0x0041_0f00;
pub const TARGET_CALL: u32 = 0x0090_b500;
pub const LIST_REMOVE2: u32 = 0x0042_1610;
pub const HEAP_FREE3: u32 = 0x0086_ba60;
pub const UNLOAD_CALL: u32 = 0x0051_8df0;
pub const ACTOR_SETUP: u32 = 0x0071_f3c0;

/// 0x00780cc0 - shut the held object down and clean up: when
/// the held reference (word at +0x594) exists: pick the viewer -
/// when the object at +0x3c exists and its flags byte (+0x24)
/// has bit 0, the viewer comes from its name sub-object call
/// (0x00410f00), otherwise the viewer is the global premise;
/// without the +0x3c object there is no viewer. Stop the held
/// object (virtual at byte offset 0x08); refresh the viewer
/// (virtual at byte offset 0x98) when present; resolve the
/// target (the held object's word at +0x08, then that object's
/// word at +0x18) and call it (0x0090b500) when present;
/// refresh the viewer again when present. Then walk the list
/// (head word at +0x590; item at +0x00, next index+1 at +0x04)
/// while nodes have items: the first item whose type word is 5
/// is removed (0x00421610 on its node) and freed (0x0086ba60),
/// and the walk breaks. Release the held reference: decrement
/// its count word (+0x04); on zero, delete it (virtual at byte
/// offset 0x04); clear the field either way. Zero the float at
/// +0x5a0 and the word at +0x59c. When the object at +0x598
/// exists and its loaded virtual (byte offset 0xf0) passes, run
/// the unload call (0x00518df0 with (0, its +0x40 field marker,
/// 0x100000)); clear the field either way.
#[allow(clippy::too_many_arguments)]
pub fn und_780cc0(
    seam: Seam,
    this: &mut Obj,
    heap: &mut Obj,
    refs: &mut [Obj],
    nodes: &mut [Obj],
    items: &mut [Obj],
    others: &mut [Obj],
    global_viewer: i64,
) {
    let held = this.word(0x594) as i64;
    if held != 0 {
        let r3c = this.word(0x3c) as i64;
        let mut viewer = 0i64;
        if r3c != 0 {
            let o = &mut others[(r3c - 1) as usize];
            if o.byte(0x24) & 1 != 0 {
                viewer = seam_call(seam, VIEWER_FROM_NAME, o, &[]);
            } else {
                viewer = global_viewer;
            }
        }
        let href = &mut refs[(held - 1) as usize];
        vdispatch(seam, href, 0x08, &[]);
        if viewer != 0 {
            vdispatch(seam, &mut others[(viewer - 1) as usize], 0x98, &[]);
        }
        let node08 = href.word(0x08) as i64;
        let target = if node08 != 0 {
            others[(node08 - 1) as usize].word(0x18) as i64
        } else {
            0
        };
        if target != 0 {
            seam_call(seam, TARGET_CALL, &mut others[(target - 1) as usize], &[]);
        }
        if viewer != 0 {
            vdispatch(seam, &mut others[(viewer - 1) as usize], 0x98, &[]);
        }
    }
    let mut idx = this.word(0x590) as i64;
    while idx != 0 {
        let node = &nodes[(idx - 1) as usize];
        let item_id = node.word(0x00) as i64;
        if item_id == 0 {
            break;
        }
        if items[(item_id - 1) as usize].word(0x00) == 5 {
            seam_call(seam, LIST_REMOVE2, &mut nodes[(idx - 1) as usize], &[item_id]);
            seam_call(seam, HEAP_FREE3, heap, &[item_id]);
            break;
        }
        idx = node.word(0x04) as i64;
    }
    if held != 0 {
        let href = &mut refs[(held - 1) as usize];
        let count = href.word(0x04).wrapping_sub(1);
        href.set_word(0x04, count);
        if count == 0 {
            vdispatch(seam, href, 0x04, &[0]);
        }
        this.set_word(0x594, 0);
    }
    this.set_f32(0x5a0, 0.0);
    this.set_word(0x59c, 0);
    let o598 = this.word(0x598) as i64;
    if o598 != 0 {
        let o = &mut others[(o598 - 1) as usize];
        if vdispatch(seam, o, 0xf0, &[]) != 0 {
            seam_call(seam, UNLOAD_CALL, heap, &[0, 0x40, 0x10_0000]);
        }
        this.set_word(0x598, 0);
    }
}

/// 0x0078d030 - set up every actor: for each of the premise
/// array's actors (count word at +0x24): call its virtual at
/// byte offset 0x204 with 1, then the setup call (0x0071f3c0)
/// with (1.0, 1.0).
pub fn und_78d030(seam: Seam, this: &Obj, actors: &mut [Obj], array: &[i64]) {
    let count = this.word(0x24) as i64;
    let mut i = 0i64;
    while i < count {
        let a_id = array[i as usize];
        i += 1;
        if a_id == 0 {
            continue;
        }
        let a = &mut actors[(a_id - 1) as usize];
        vdispatch(seam, a, 0x204, &[1]);
        seam_call(
            seam,
            ACTOR_SETUP,
            a,
            &[1.0f32.to_bits() as i64, 1.0f32.to_bits() as i64],
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleanup_empty() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut this = Obj::new(None);
        let mut heap = Obj::new(None);
        let mut refs: Vec<Obj> = Vec::new();
        let mut items: Vec<Obj> = Vec::new();
        let mut others: Vec<Obj> = Vec::new();
        let mut nodes: Vec<Obj> = Vec::new();
        und_780cc0(&mut seam, &mut this, &mut heap, &mut refs, &mut nodes, &mut items, &mut others, 0);
        assert_eq!(this.word(0x594), 0);
    }
}
