// WV-D3 bundle A continued: list value freeing (0x007233c0), a
// target notify (0x00723660), a record serialise (0x007237e0), and
// an entry save (0x00723940).

use crate::wvd_model::{seam_call, Obj, Seam};

pub const HEAP_FREE: u32 = 0x0086_ba60;
pub const LIST_CLEAR: u32 = 0x006c_8220;
/// Target method (named seam).
pub const TARGET_METHOD: u32 = 0xFFFF_00ed;
/// Manager save calls for the record serialise.
pub const SAVE_ID: u32 = 0x006d_efa0;
pub const SAVE_VALUE: u32 = 0x006d_b460;
/// Entry save: stream write-int/write-bytes, registry check, and
/// the table entries (named seams).
pub const STREAM_WRITE_INT: u32 = 0x006e_17e0;
pub const STREAM_WRITE: u32 = 0x006e_1830;
pub const REGISTRY_CHECK: u32 = 0x0043_be40;
pub const STREAM_CONTEXT: u32 = 0xFFFF_00ee;
pub const FORM_CANSAVE: u32 = 0xFFFF_00ef;
pub const FORM_SAVE: u32 = 0xFFFF_00f0;
pub const EXTRA_TYPE: u32 = 0xFFFF_00f1;
pub const EXTRA_SAVE: u32 = 0xFFFF_00f2;

/// 0x007233c0 - free every value of the owner's embedded list
/// (head modelled as nodes[0]; value id at +0x00, next index+1 at
/// +0x04), then clear the list (0x006c8220) on the head.
pub fn und_7233c0(seam: Seam, heap: &mut Obj, nodes: &[Obj]) {
    let mut idx = 0usize;
    loop {
        let node = &nodes[idx];
        let value = node.word(0x00) as i64;
        let next = node.word(0x04) as i64;
        if value != 0 {
            seam_call(seam, HEAP_FREE, heap, &[value]);
        }
        if next == 0 {
            break;
        }
        idx = (next - 1) as usize;
    }
    seam_call(seam, LIST_CLEAR, heap, &[]);
}

/// 0x00723660 - when the outer's target word at +0x04 exists, call
/// its method (named seam) with 1.
pub fn und_723660(seam: Seam, outer: &Obj, targets: &mut [Obj]) {
    let p = outer.word(0x04) as i64;
    if p != 0 {
        seam_call(seam, TARGET_METHOD, &mut targets[(p - 1) as usize], &[1]);
    }
}

/// 0x007237e0 - serialise a record through the manager: when the
/// target's record (word +0x00) exists, copy its id word (+0x00)
/// into the target's id word (+0x04). Save the id (0x006defa0 with
/// (id, 4)); when the id is non-zero, save the value at +0x0c
/// (0x006db460 with (value, 4)); always save the value at +0x10
/// the same way.
pub fn und_7237e0(seam: Seam, target: &mut Obj, record: &Obj, mgr: &mut Obj) {
    if target.word(0x00) != 0 {
        let id = record.word(0x00);
        target.set_word(0x04, id);
    }
    let id = target.word(0x04) as i64;
    seam_call(seam, SAVE_ID, mgr, &[id, 4]);
    if id != 0 {
        let v = target.word(0x0c) as i64;
        seam_call(seam, SAVE_VALUE, mgr, &[v, 4]);
    }
    let v = target.word(0x10) as i64;
    seam_call(seam, SAVE_VALUE, mgr, &[v, 4]);
}

/// 0x00723940 - save an entry to the stream: take the stream
/// context (named seam); write the form (0x006e17e0 with 0). When
/// there is a form: when its id word (+0x0c) is registered
/// (0x0043be40), take its type byte (+0x20), replace it with -1
/// when the form cannot save (named seam, with the context), write
/// the type byte (0x006e1830, 1 byte), and when it is not -1 save
/// the form (named seam, with the stream). The extra type is the
/// extra's type (named seam) or -1 without an extra; write it
/// (1 byte); when not -1, save the extra (named seam). Write the
/// entry words a (+0x0c), b (+0x10), c (+0x14), 4 bytes each; write
/// the reference (0x006e17e0 with 0). All of this happens only when
/// the form exists. The entry holds the form id at +0x00, the extra
/// id at +0x04 and the reference id at +0x08.
#[allow(clippy::too_many_arguments)]
pub fn und_723940(
    seam: Seam,
    entry: &Obj,
    stream: &mut Obj,
    forms: &mut [Obj],
    extras: &mut [Obj],
    registry: &mut Obj,
    stream_id: i64,
) {
    let context = seam_call(seam, STREAM_CONTEXT, stream, &[]);
    let form_id = entry.word(0x00) as i64;
    seam_call(seam, STREAM_WRITE_INT, stream, &[form_id, 0]);
    if form_id == 0 {
        return;
    }
    let form = &mut forms[(form_id - 1) as usize];
    let fid = form.word(0x0c) as i64;
    if seam_call(seam, REGISTRY_CHECK, registry, &[fid]) != 0 {
        let mut ty = form.byte(0x20) as i8 as i64;
        if seam_call(seam, FORM_CANSAVE, form, &[context]) == 0 {
            ty = -1;
        }
        seam_call(seam, STREAM_WRITE, stream, &[ty, 1, 0]);
        if ty != -1 {
            seam_call(seam, FORM_SAVE, form, &[stream_id]);
        }
    }
    let extra_id = entry.word(0x04) as i64;
    let mut extra_ty = -1i64;
    if extra_id != 0 {
        extra_ty = seam_call(seam, EXTRA_TYPE, &mut extras[(extra_id - 1) as usize], &[]);
    }
    seam_call(seam, STREAM_WRITE, stream, &[extra_ty, 1, 0]);
    if extra_ty != -1 {
        seam_call(seam, EXTRA_SAVE, &mut extras[(extra_id - 1) as usize], &[stream_id]);
    }
    for off in [0x0c, 0x10, 0x14] {
        let v = entry.word(off) as i64;
        seam_call(seam, STREAM_WRITE, stream, &[v, 4, 0]);
    }
    let reference = entry.word(0x08) as i64;
    seam_call(seam, STREAM_WRITE_INT, stream, &[reference, 0]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn free_values() {
        let mut freed = 0;
        let mut seam = |c: u32, _o: &mut Obj, _a: &[i64]| -> i64 {
            if c == HEAP_FREE { freed += 1; }
            0
        };
        let mut heap = Obj::new(None);
        let mut nodes = vec![Obj::new(None)];
        nodes[0].set_word(0x00, 5);
        und_7233c0(&mut seam, &mut heap, &nodes);
        assert_eq!(freed, 1);
    }
}
