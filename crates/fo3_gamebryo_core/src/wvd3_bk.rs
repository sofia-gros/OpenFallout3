// WV-D3 continuation: one routine (0x0078ec70).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const REF_VALUE: u32 = 0x0076_6d80;
pub const PLAYER_CHECK: u32 = 0x0076_c8e0;

/// 0x0078ec70 - register a reference in the owner's list when
/// it qualifies: the list head is embedded in the owner (item
/// word at +0x78, next index+1 at +0x7c; further nodes in the
/// pool with the same layout). When any node's item is the
/// reference, return. When the reference's virtual at byte
/// offset 0x100 fails: call its virtual at byte offset 0xd8
/// with 1, append it to the list (the head-insert: an occupied
/// head pushes its item into a new node linked after it), and
/// return. Take its processor (word at +0x60); without one,
/// return. When any of these holds - its virtual at byte
/// offset 0x22c (with 0) passes, the processor's word at +0x28
/// differs from the reference's value call (0x00766d80), the
/// processor's virtual at byte offset 0x35c passes, its flags
/// word (+0x08) has bit 5, or the player's check (0x0076c8e0)
/// passes - then: call the 0xd8 virtual with 1, append it, and
/// set its byte at +0x7a.
pub fn und_78ec70(
    seam: Seam,
    this: &mut Obj,
    nodes: &mut Vec<Obj>,
    refs: &mut [Obj],
    procs: &mut [Obj],
    player: &mut Obj,
    r_id: i64,
) {
    // membership walk
    let mut item = this.word(0x78) as i64;
    let mut next = this.word(0x7c) as i64;
    loop {
        if item == r_id {
            return;
        }
        if next == 0 {
            break;
        }
        let n = &nodes[(next - 1) as usize];
        item = n.word(0x00) as i64;
        next = n.word(0x04) as i64;
    }
    let r = &mut refs[(r_id - 1) as usize];
    if vdispatch(seam, r, 0x100, &[]) == 0 {
        vdispatch(seam, r, 0xd8, &[1]);
        append_head(this, nodes, r_id);
        return;
    }
    let proc = r.word(0x60) as i64;
    if proc == 0 {
        return;
    }
    let a = procs[(proc - 1) as usize].word(0x28) as i64;
    let b = seam_call(seam, REF_VALUE, r, &[]);
    let flagged = (r.word(0x08) >> 5) & 1 != 0;
    if vdispatch(seam, r, 0x22c, &[0]) != 0
        || a != b
        || vdispatch(seam, &mut procs[(proc - 1) as usize], 0x35c, &[]) != 0
        || flagged
        || seam_call(seam, PLAYER_CHECK, player, &[]) != 0
    {
        vdispatch(seam, r, 0xd8, &[1]);
        append_head(this, nodes, r_id);
        r.set_byte(0x7a, 1);
    }
}

/// The head-insert on the embedded head (item at +0x78, next
/// index+1 at +0x7c).
fn append_head(this: &mut Obj, nodes: &mut Vec<Obj>, item: i64) {
    let old = this.word(0x78) as i64;
    if old == 0 {
        this.set_word(0x78, item as u32);
    } else {
        let old_next = this.word(0x7c);
        let mut nn = Obj::new(None);
        nn.set_word(0x00, old as u32);
        nn.set_word(0x04, old_next);
        nodes.push(nn);
        let new_idx = nodes.len() as i64;
        this.set_word(0x7c, new_idx as u32);
        this.set_word(0x78, item as u32);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn already_member() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut this = Obj::new(None);
        this.set_word(0x78, 1);
        let mut nodes: Vec<Obj> = Vec::new();
        let mut refs = vec![Obj::new(None)];
        let mut procs: Vec<Obj> = Vec::new();
        let mut player = Obj::new(None);
        und_78ec70(&mut seam, &mut this, &mut nodes, &mut refs, &mut procs, &mut player, 1);
    }
}
