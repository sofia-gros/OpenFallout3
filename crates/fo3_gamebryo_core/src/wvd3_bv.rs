// WV-D3 continuation: one routine (0x0073bda0).

use crate::wvd_model::{vdispatch, Obj, Seam};

/// Append an item to a list whose head node id is stored in
/// the owner word (the list add: an empty head takes the item;
/// otherwise a new node takes the old item and links after the
/// head, and the head takes the item). The head word is updated
/// when the list was empty (the head node is allocated in the
/// pool).
fn append_to(owner: &mut Obj, head_off: usize, nodes: &mut Vec<Obj>, item: i64) {
    let head = owner.word(head_off) as i64;
    if head == 0 {
        let mut nn = Obj::new(None);
        nn.set_word(0x00, item as u32);
        nodes.push(nn);
        owner.set_word(head_off, nodes.len() as u32);
        return;
    }
    let old = nodes[(head - 1) as usize].word(0x00) as i64;
    if old == 0 {
        nodes[(head - 1) as usize].set_word(0x00, item as u32);
    } else {
        let old_next = nodes[(head - 1) as usize].word(0x04);
        let mut nn = Obj::new(None);
        nn.set_word(0x00, old as u32);
        nn.set_word(0x04, old_next);
        nodes.push(nn);
        let ni = nodes.len() as i64;
        nodes[(head - 1) as usize].set_word(0x04, ni as u32);
        nodes[(head - 1) as usize].set_word(0x00, item as u32);
    }
}

fn copy_list(
    seam: Seam,
    this: &mut Obj,
    source: &Obj,
    nodes: &mut Vec<Obj>,
    head_off: usize,
) {
    let _ = seam;
    let mut idx = source.word(head_off) as i64;
    while idx != 0 {
        let (item, next) = {
            let n = &nodes[(idx - 1) as usize];
            (n.word(0x00) as i64, n.word(0x04) as i64)
        };
        if item == 0 {
            break;
        }
        append_to(this, head_off, nodes, item);
        idx = next;
    }
}

/// 0x0073bda0 - copy a process state from the source, in the
/// canon's order: the words at +0x2ac, +0x2b0, +0x2b4; the byte
/// at +0x36d; the byte at +0x449 from the source's state
/// virtual (byte offset 0x78); append every item of the
/// source's first list (head word at +0x254; nodes item +0x00 /
/// next index+1 at +0x04, walking while nodes have items) to
/// this list at +0x254, then the same for the second list at
/// +0x258; the words at +0x2dc, +0x2e0, +0x3a4, +0x3a8; the byte
/// at +0x3b1; the word at +0x3c4; the byte at +0x3c8; the word
/// at +0x368; the bytes at +0x340, +0x295, +0x268; the float at
/// +0x3bc; and the word at +0x2a4.
pub fn und_73bda0(seam: Seam, this: &mut Obj, source: &mut Obj, nodes: &mut Vec<Obj>) {
    for off in [0x2ac, 0x2b0, 0x2b4] {
        this.set_word(off, source.word(off));
    }
    this.set_byte(0x36d, source.byte(0x36d));
    let state = vdispatch(seam, source, 0x78, &[]);
    this.set_byte(0x449, state as u8);
    copy_list(seam, this, source, nodes, 0x254);
    copy_list(seam, this, source, nodes, 0x258);
    for off in [0x2dc, 0x2e0, 0x3a4, 0x3a8] {
        this.set_word(off, source.word(off));
    }
    this.set_byte(0x3b1, source.byte(0x3b1));
    this.set_word(0x3c4, source.word(0x3c4));
    this.set_byte(0x3c8, source.byte(0x3c8));
    this.set_word(0x368, source.word(0x368));
    this.set_byte(0x340, source.byte(0x340));
    this.set_byte(0x295, source.byte(0x295));
    this.set_byte(0x268, source.byte(0x268));
    this.set_f32(0x3bc, source.f32_at(0x3bc));
    this.set_word(0x2a4, source.word(0x2a4));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copy_fields() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut this = Obj::new(None);
        let mut source = Obj::new(None);
        source.set_word(0x2ac, 42);
        source.set_byte(0x36d, 3);
        let mut nodes: Vec<Obj> = Vec::new();
        und_73bda0(&mut seam, &mut this, &mut source, &mut nodes);
        assert_eq!(this.word(0x2ac), 42);
        assert_eq!(this.byte(0x36d), 3);
    }
}
