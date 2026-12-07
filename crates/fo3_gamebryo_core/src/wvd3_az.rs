// WV-D3 continuation: two routines (0x00722c20, 0x00729af0).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const BASE_RESET_PTR: u32 = 0x0070_c750;

/// 0x00722c20 - broadcast a value through a node chain: a zero
/// value returns at once. The head node comes from the provider
/// sub-object (at +0x8c; its virtual at byte offset 0x08 -
/// modelled on this object - returns the head id). Nodes hold a
/// target id at +0x00 and the next index+1 at +0x04. For each
/// node: count the non-null targets from here to the end of the
/// chain; when the count is zero, return. When this node's
/// target exists, call its virtual at byte offset 0x38 with the
/// value. Advance to the next node.
pub fn und_722c20(seam: Seam, this: &mut Obj, nodes: &[Obj], targets: &mut [Obj], value: i64) {
    if value == 0 {
        return;
    }
    let mut node = vdispatch(seam, this, 0x08, &[]);
    while node != 0 {
        let mut count = 0i64;
        let mut cur = node;
        while cur != 0 {
            let n = &nodes[(cur - 1) as usize];
            if n.word(0x00) != 0 {
                count += 1;
            }
            cur = n.word(0x04) as i64;
        }
        if count == 0 {
            return;
        }
        let n = &nodes[(node - 1) as usize];
        let target = n.word(0x00) as i64;
        if target != 0 {
            vdispatch(seam, &mut targets[(target - 1) as usize], 0x38, &[value]);
        }
        node = n.word(0x04) as i64;
    }
}

/// 0x00729af0 - the pointer-argument twin of the first table-set
/// reset: run the base reset (0x0070c750 with the argument).
/// Store the global float in the value field (float at +0x1a4).
/// Point the table fields at the first set: +0x00 <- 0xe14a7c,
/// +0x18 <- 0xe14a70, +0x80 <- 0xe14a1c, +0x8c <- 0xe149e8,
/// +0x9c <- 0xe149b8, +0xa0 <- 0xe14974. The type byte (+0x04)
/// becomes 0x3c and the active byte (+0x1a0) clears. (The canon
/// returns this.)
pub fn und_729af0(seam: Seam, this: &mut Obj, argument: i64, global_float: f32) {
    seam_call(seam, BASE_RESET_PTR, this, &[argument]);
    this.set_f32(0x1a4, global_float);
    this.set_word(0x00, 0x00e1_4a7c);
    this.set_word(0x18, 0x00e1_4a70);
    this.set_word(0x80, 0x00e1_4a1c);
    this.set_word(0x8c, 0x00e1_49e8);
    this.set_word(0x9c, 0x00e1_49b8);
    this.set_word(0xa0, 0x00e1_4974);
    this.set_byte(0x04, 0x3c);
    this.set_byte(0x1a0, 0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_value_noop() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut this = Obj::new(None);
        let mut targets: Vec<Obj> = Vec::new();
        und_722c20(&mut seam, &mut this, &[], &mut targets, 0);
    }
}
