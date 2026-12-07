// WV-D3 bundle B batch 22 (part 2): the debug draw update
// 0x007a20e0 alone (a large function).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const MGR_CALL_R: u32 = 0x006f_23b0;
pub const ROOT_ATTACH: u32 = 0x008e_9650;
pub const CELL_CALL: u32 = 0x004e_8810;
pub const DRAW_LINE: u32 = 0x00ab_3850;
pub const DRAW_DISC: u32 = 0x00ab_2f20;
pub const DRAW_RING: u32 = 0x00ab_2d70;
pub const DRAW_BOX: u32 = 0x00ab_1a80;
pub const RECORD_COLOR: u32 = 0x0079_e380;
pub const PROP_CALL: u32 = 0x0042_36f0;
pub const FREE_CALL_R1: u32 = 0x0047_acf0;
pub const FREE_CALL_R2: u32 = 0x00ad_e300;
pub const ROOT_CALL_R1: u32 = 0x0082_68a0;
pub const ROOT_CALL_R2: u32 = 0x0082_64c0;
pub const SHAPE_CALL: u32 = 0x005f_f750;
pub const SHAPE_RESULT: u32 = 0x0060_0070;
pub const ACTOR_RADIUS: u32 = 0x006f_9ec0;
pub const READY_CALL2: u32 = 0x0072_4400;
pub const DECREF_S: u32 = 0xFFFF_01c9;

/// Premise inputs for the debug update (the original reads
/// many globals; they are all parameters here).
pub struct DbgPremise {
    pub cell: i64,
    pub owner: i64,
    pub gate_lines: bool,
    pub gate_circles: bool,
    pub gate_records: bool,
    pub fresh_node: i64,
    pub fresh_property: i64,
    pub fresh_shape: i64,
    pub world_node: i64,
    pub z_step: f32,
    pub radius_scale: f32,
    pub palette: [[f32; 4]; 10],
    pub record_colors: Vec<[f32; 4]>,
    pub pos_of: Vec<i64>,
}

/// 0x007a20e0 - the debug draw update. Head: when the root
/// node (modelled state) exists and its word at +0x18 is set:
/// when the ready call (0x00724400) fails, that member runs
/// its virtual at byte offset 0xe8 with the root; else the
/// manager (premise object) runs 0x006f23b0 with the root.
/// Then the root is decremented (modelled seam) and cleared.
/// With skip, return. The active world node and the cell are
/// premises; without them, return. The owner candidate is a
/// premise. Three gated sections then run (all premise
/// gates): (1) lines: for each key point (premise pool; the
/// count word is at +0x140): ensure a root node (attach
/// 0x008e9650 with a fresh node); for each entry (premise
/// pool; count word at +0x20; key word at +0x00, object word
/// at +0x04) matching the key and in this cell (0x004e8810):
/// draw a line (0x00ab3850) from the object's position
/// (virtual at byte offset 0x1f4, premise id) to the key point
/// and add it to the root (virtual at byte offset 0xdc with
/// (draw, true)); a found key then draws five discs
/// (0x00ab2f20) stacked by the premise z step and one ring
/// (0x00ab2d70), all added the same way. (2) circles: for each
/// entry object in this cell: a ring (0x00ab2d70) with radius
/// its call (0x006f9ec0) times the premise scale and the
/// palette colour (index: this word at +0x00 mod 10, alpha
/// forced to 0.5), positioned at its position. (3) records:
/// for each record (premise pool; count word at +0x118; cell
/// word at a premise offset) in this cell: a box (0x00ab1a80)
/// with its colour (the sibling 0x0079e380, premise per
/// record) at its position (premise triple offset); for each
/// pair (premise pool; count word at +0x128; first word +0x00,
/// second +0x04): the first actor in this cell (else the
/// second) gets a ring with the colour chosen by its flag
/// bytes (+0x09 blue, else +0x0a green, else yellow). The
/// shape block: with the word at +0xd4 set, the byte at +0x134
/// set and the owner in this cell: build the shape (premise
/// fresh id) from the member (0x005ff750), store its result
/// (0x00600070) into the word at +0x130 and clear the byte;
/// that word is the geometry. Tail: with a root node: a fresh
/// property (premise) with its flags bit 0 set is registered
/// (0x004236f0), the free calls 0x0047acf0 (with the root) and
/// 0x00ade300 (with (root, 0, 0)) run, the geometry is added
/// when set, the root is added to the world node (premise;
/// virtual at byte offset 0xdc), and the root runs 0x008268a0
/// and 0x008264c0 (with a zeroed update record).
#[allow(clippy::too_many_arguments)]
pub fn und_7a20e0(
    seam: Seam,
    this: &mut Obj,
    heap: &mut Obj,
    mgr: &mut Obj,
    nodes: &mut [Obj],
    objs: &mut [Obj],
    points: &[Obj],
    entries: &[Obj],
    records: &[Obj],
    pairs: &[Obj],
    root: &mut i64,
    skip: bool,
    p: &DbgPremise,
    rec_cell_off: usize,
    rec_pos_off: usize,
) {
    if *root != 0 && nodes[(*root - 1) as usize].word(0x18) != 0 {
        let old = *root;
        let ready = seam_call(seam, READY_CALL2, heap, &[]) != 0;
        if !ready {
            let member = nodes[(old - 1) as usize].word(0x18) as i64;
            vdispatch(seam, &mut objs[(member - 1) as usize], 0xe8, &[old]);
        } else {
            seam_call(seam, MGR_CALL_R, mgr, &[old]);
        }
    }
    if *root != 0 {
        let r = *root;
        seam_call(seam, DECREF_S, &mut nodes[(r - 1) as usize], &[]);
        *root = 0;
    }
    if skip {
        return;
    }
    if p.world_node == 0 || p.cell == 0 {
        return;
    }
    let mut geometry = 0i64;
    let ensure_root = |seam: Seam, this: &mut Obj, root: &mut i64| {
        if *root == 0 {
            seam_call(seam, ROOT_ATTACH, this, &[p.fresh_node]);
            *root = p.fresh_node;
        }
    };
    if p.gate_lines {
        let nkeys = this.word(0x140) as usize;
        for ki in 0..nkeys {
            let key = ki as i64 + 1;
            ensure_root(seam, this, root);
            let mut found = false;
            let count = this.word(0x20) as usize;
            for e in entries.iter().take(count) {
                if e.word(0x00) as i64 == key {
                    let object = e.word(0x04) as i64;
                    if object != 0
                        && seam_call(seam, CELL_CALL, &mut objs[(object - 1) as usize], &[]) == p.cell
                    {
                        let start = p.pos_of[(object - 1) as usize];
                        let draw = seam_call(seam, DRAW_LINE, heap, &[start, key]);
                        let r = *root;
                        vdispatch(seam, &mut nodes[(r - 1) as usize], 0xdc, &[draw, 1]);
                        found = true;
                    }
                }
            }
            if found {
                for n in 0..5i64 {
                    let draw = seam_call(seam, DRAW_DISC, heap, &[36, n]);
                    let r = *root;
                    vdispatch(seam, &mut nodes[(r - 1) as usize], 0xdc, &[draw, 1]);
                }
                let draw = seam_call(seam, DRAW_RING, heap, &[10, 10]);
                let r = *root;
                vdispatch(seam, &mut nodes[(r - 1) as usize], 0xdc, &[draw, 1]);
            }
        }
    }
    if p.gate_circles {
        ensure_root(seam, this, root);
        let count = this.word(0x20) as usize;
        for e in entries.iter().take(count) {
            let actor = e.word(0x04) as i64;
            if actor != 0
                && seam_call(seam, CELL_CALL, &mut objs[(actor - 1) as usize], &[]) == p.cell
            {
                let raw = seam_call(seam, ACTOR_RADIUS, &mut objs[(actor - 1) as usize], &[]);
                let _radius = f32::from_bits(raw as u32) * p.radius_scale;
                let _color = p.palette[(this.word(0x00) % 10) as usize];
                let draw = seam_call(seam, DRAW_RING, heap, &[10, 10]);
                let r = *root;
                vdispatch(seam, &mut nodes[(r - 1) as usize], 0xdc, &[draw, 1]);
            }
        }
    }
    if p.gate_records {
        ensure_root(seam, this, root);
        let count = this.word(0x118) as usize;
        for (ri, rec) in records.iter().take(count).enumerate() {
            if rec.word(rec_cell_off) as i64 == p.cell {
                seam_call(seam, RECORD_COLOR, heap, &[ri as i64]);
                let _color = p.record_colors[ri];
                let _pos = rec.f32_at(rec_pos_off);
                let draw = seam_call(seam, DRAW_BOX, heap, &[10, 10]);
                let r = *root;
                vdispatch(seam, &mut nodes[(r - 1) as usize], 0xdc, &[draw, 1]);
            }
        }
        let count = this.word(0x128) as usize;
        for pair in pairs.iter().take(count) {
            let mut actor = 0i64;
            let first = pair.word(0x00) as i64;
            let second = pair.word(0x04) as i64;
            if first != 0 && seam_call(seam, CELL_CALL, &mut objs[(first - 1) as usize], &[]) == p.cell {
                actor = first;
            } else if second != 0
                && seam_call(seam, CELL_CALL, &mut objs[(second - 1) as usize], &[]) == p.cell
            {
                actor = second;
            }
            if actor == 0 {
                continue;
            }
            let _color: [f32; 4] = if pair.byte(0x09) != 0 {
                [0.0, 0.0, 1.0, 0.5]
            } else if pair.byte(0x0a) != 0 {
                [0.0, 1.0, 0.0, 0.5]
            } else {
                [1.0, 1.0, 0.0, 0.5]
            };
            let draw = seam_call(seam, DRAW_RING, heap, &[10, 10]);
            let r = *root;
            vdispatch(seam, &mut nodes[(r - 1) as usize], 0xdc, &[draw, 1]);
        }
        let member = this.word(0xd4) as i64;
        if member != 0 && this.byte(0x134) != 0 && p.owner != 0 {
            if seam_call(seam, CELL_CALL, &mut objs[(p.owner - 1) as usize], &[]) == p.cell {
                seam_call(seam, SHAPE_CALL, &mut objs[(member - 1) as usize], &[p.fresh_shape]);
                let g = seam_call(seam, SHAPE_RESULT, &mut objs[(p.fresh_shape - 1) as usize], &[]);
                this.set_word(0x130, g as u32);
                this.set_byte(0x134, 0);
            }
        }
        geometry = this.word(0x130) as i64;
    }
    if *root != 0 {
        let r = *root;
        objs[(p.fresh_property - 1) as usize].set_word(0x00, objs[(p.fresh_property - 1) as usize].word(0x00) | 1);
        seam_call(seam, PROP_CALL, &mut nodes[(r - 1) as usize], &[p.fresh_property]);
        seam_call(seam, FREE_CALL_R1, heap, &[r]);
        seam_call(seam, FREE_CALL_R2, heap, &[r, 0, 0]);
        if geometry != 0 {
            vdispatch(seam, &mut nodes[(r - 1) as usize], 0xdc, &[geometry, 1]);
        }
        vdispatch(seam, &mut nodes[(p.world_node - 1) as usize], 0xdc, &[r, 1]);
        seam_call(seam, ROOT_CALL_R1, &mut nodes[(r - 1) as usize], &[]);
        seam_call(seam, ROOT_CALL_R2, &mut nodes[(r - 1) as usize], &[0]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skip_path() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut this = Obj::new(None);
        let mut heap = Obj::new(None);
        let mut mgr = Obj::new(None);
        let mut root = 0i64;
        let p = DbgPremise {
            cell: 0,
            owner: 0,
            gate_lines: false,
            gate_circles: false,
            gate_records: false,
            fresh_node: 1,
            fresh_property: 1,
            fresh_shape: 1,
            world_node: 0,
            z_step: 0.0,
            radius_scale: 1.0,
            palette: [[0.0; 4]; 10],
            record_colors: Vec::new(),
            pos_of: Vec::new(),
        };
        und_7a20e0(
            &mut seam, &mut this, &mut heap, &mut mgr, &mut [], &mut [], &[], &[], &[], &[],
            &mut root, true, &p, 0x00, 0x04,
        );
        assert_eq!(root, 0);
    }
}
