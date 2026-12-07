// WV-D3 continuation: two routines (0x00725a00, 0x0072aca0).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const SUB_INIT: u32 = 0x0083_38b0;
pub const NEW_LEAF: u32 = 0xFFFF_0111;
pub const NEW_LINK: u32 = 0xFFFF_0112;
pub const NEW_ROOT: u32 = 0xFFFF_0113;

/// Premise globals for 0x00725a00.
pub struct EmitGlobals {
    pub mode_is_one: bool,
    pub flag_a: bool,
    pub flag_b: bool,
    pub ready: bool,
    pub count: i64,
}

/// 0x00725a00 - emit the record stream: return unless the mode
/// global is 1; return when neither flag is set (flag A is a
/// byte global, flag B a pointer global); return when the ready
/// pointer global is null; return when the count global is not
/// positive. Records are (kind, value, zero, item). When flag A:
/// send (0, count, 0) to the primary link (virtual at byte
/// offset 0x04). When flag B: send the same record (the first
/// record is reused, as written) to the secondary link. For each
/// i in 0..count over the premise value array: when flag A, set
/// the first record's item to arr[i] and send it to the primary;
/// when flag B, set the second record's item and send it to the
/// secondary. Finally, when flag A: send (2, 0, 0) to the
/// primary; when flag B: send the same (2, 0, 0) record to the
/// secondary.
pub fn und_725a00(
    seam: Seam,
    primary: &mut Obj,
    secondary: &mut Obj,
    g: &EmitGlobals,
    array: &[i64],
) {
    if !g.mode_is_one {
        return;
    }
    if !g.flag_a && !g.flag_b {
        return;
    }
    if !g.ready {
        return;
    }
    if g.count <= 0 {
        return;
    }
    let mut rec_a = [0i64, g.count, 0, 0];
    let mut rec_b = [0i64; 4];
    if g.flag_a {
        vdispatch(seam, primary, 0x04, &rec_a);
    }
    if g.flag_b {
        vdispatch(seam, secondary, 0x04, &rec_a);
    }
    let mut i = 0i64;
    while i < g.count {
        if g.flag_a {
            rec_a[3] = array[i as usize];
            vdispatch(seam, primary, 0x04, &rec_a);
        }
        if g.flag_b {
            rec_b[3] = array[i as usize];
            vdispatch(seam, secondary, 0x04, &rec_b);
        }
        i += 1;
    }
    if g.flag_a {
        rec_a = [2, 0, 0, rec_a[3]];
        vdispatch(seam, primary, 0x04, &rec_a);
    }
    if g.flag_b {
        rec_a = [2, 0, 0, rec_a[3]];
        vdispatch(seam, secondary, 0x04, &rec_a);
    }
}

/// 0x0072aca0 - attach a source to the scene owner: store the
/// source id at +0x14; initialise the sub-object at +0x08
/// (0x008338b0 with the source id + 0xdc). Create the leaf, link
/// and root objects (allocation seams) and store them at +0xa0,
/// +0x9c and +0x98 respectively. Wire the link's leaf field
/// (+0x0c) to the leaf and the root's link field (+0xac) to the
/// link.
pub fn und_72aca0(
    seam: Seam,
    this: &mut Obj,
    pool: &mut [Obj],
    source: i64,
) {
    this.set_word(0x14, source as u32);
    seam_call(seam, SUB_INIT, this, &[source + 0xdc]);
    let leaf = seam_call(seam, NEW_LEAF, this, &[]);
    let link = seam_call(seam, NEW_LINK, this, &[]);
    let root = seam_call(seam, NEW_ROOT, this, &[]);
    this.set_word(0xa0, leaf as u32);
    this.set_word(0x9c, link as u32);
    this.set_word(0x98, root as u32);
    if link != 0 {
        pool[(link - 1) as usize].set_word(0x0c, leaf as u32);
    }
    if root != 0 {
        pool[(root - 1) as usize].set_word(0xac, link as u32);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emit_guards() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut p = Obj::new(None);
        let mut s = Obj::new(None);
        let g = EmitGlobals {
            mode_is_one: false,
            flag_a: true,
            flag_b: false,
            ready: true,
            count: 3,
        };
        und_725a00(&mut seam, &mut p, &mut s, &g, &[1, 2, 3]);
    }
}
