// WV-D3 bundle A continued: global replace, hash-set constructor and
// child value setter (0x0056bxxx-0x0056cxxx).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

/// Hash insert on the collection member.
pub const HASH_INSERT: u32 = 0x0092_2710;
/// Per-index registration call in the hash-set constructor.
pub const REGISTER_INDEX: u32 = 0x0056_b7c0;
/// Premise address of the global index table used by REGISTER_INDEX.
pub const INDEX_TABLE_ADDR: i64 = 0x00de_720c;

/// 0x0056b560 - replace the global error-reporter pointer (word 0 of
/// the globals block): when the current object exists, release it -
/// when its enabled unsigned short (at +0x04) is non-zero, decrement
/// its signed reference count (at +0x06) and, on reaching zero,
/// dispatch its deleting destructor at byte offset 0x00 with 1.
/// Then store the replacement id.
pub fn und_56b560(seam: Seam, globals: &mut Obj, current: &mut Obj, replacement_id: i64) {
    if globals.word(0x00) != 0 {
        if current.u16_at(0x04) != 0 {
            let refs = (current.u16_at(0x06) as i16).wrapping_sub(1);
            current.set_u16(0x06, refs as u16);
            if refs == 0 {
                vdispatch(seam, current, 0x00, &[1]);
            }
        }
    }
    globals.set_word(0x00, replacement_id as u32);
}

/// 0x0056b870 - hash-set constructor: the base part leaves its
/// reference count (unsigned short at +0x06) at 1 and the triple
/// fields at +0x08/+0x0c/+0x10 at 0, 0 and 0x80000000 (premises of the
/// member constructions). The body inserts the 41 fixed hashes into
/// the collection member (at +0x14) through 0x00922710 with true, in
/// the listed order (one hash appears twice), then calls the
/// registration method 0x0056b7c0 eleven times with the premise table
/// address and the listed indices, and finally sets the ready byte
/// (at +0x20) to false.
pub fn und_56b870(seam: Seam, obj: &mut Obj, hashes: &mut Obj) {
    obj.set_u16(0x06, 1);
    obj.set_word(0x08, 0);
    obj.set_word(0x0c, 0);
    obj.set_word(0x10, 0x8000_0000);
    const HASHES: [u32; 41] = [
        0x6e8d163b, 0x6cee9071, 0xf0de4355, 0x2ff8c16f, 0xf0fe4356, 0x275ec1fd, 0x1adaad0e,
        0x70dc41cb, 0x1ff88f0e, 0x475d86b1, 0x6fe84a9b, 0x21c8ab2a, 0x309314d9, 0xad67fa3a,
        0xad67fa3a, 0xf032de34, 0x34df5494, 0xf02e32e1, 0xf02e32e2, 0xf02e32df, 0xf043d534,
        0xf02184ed, 0xf02de43e, 0xf02e32e0, 0xf02132df, 0xf02132ff, 0x54006467, 0x717c3b1d,
        0xf032df30, 0x0f0213de, 0xad8966aa, 0x2a1db936, 0x68c4e1dc, 0x38f1276d, 0xf03243df,
        0x2ff8c16d, 0xabbaefbf, 0x761ec287, 0x53fe2ebc, 0x1f0690f0, 0x56f80833,
    ];
    for h in HASHES {
        seam_call(seam, HASH_INSERT, hashes, &[h as i64, 1]);
    }
    const INDICES: [i64; 11] = [0x26, 0x56, 0x5d, 0x6a, 0x6e, 0x73, 0x7e, 0x85, 0xbf, 0xf6, 0x115];
    for i in INDICES {
        seam_call(seam, REGISTER_INDEX, obj, &[INDEX_TABLE_ADDR, i]);
    }
    obj.set_byte(0x20, 0);
}

/// 0x0056c440 - set the child's part value: when this exists and its
/// child (at +0x08) exists, store the value into the child's part
/// value word (part at child +0x14, value at part +0x1c, i.e. child
/// +0x30). Then dispatch this at byte offset 0xc0 (slot 48)
/// unconditionally.
pub fn und_56c440(seam: Seam, obj: &mut Obj, obj_present: bool, child: &mut Obj, value: u32) {
    if obj_present && obj.word(0x08) != 0 {
        child.set_word(0x30, value);
    }
    vdispatch(seam, obj, 0xc0, &[]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn replace_releases_at_zero() {
        let log = RefCell::new(Vec::new());
        let mut seam = |c: u32, _o: &mut Obj, _a: &[i64]| -> i64 {
            log.borrow_mut().push(c);
            0
        };
        let mut g = Obj::new(None);
        g.set_word(0x00, 9);
        let mut cur = Obj::new(None);
        cur.set_u16(0x04, 1);
        cur.set_u16(0x06, 1);
        und_56b560(&mut seam, &mut g, &mut cur, 12);
        assert_eq!(g.word(0x00), 12);
        assert_eq!(cur.u16_at(0x06), 0);
        // deleting-destructor dispatch resolves to target 0 without layout
        assert_eq!(log.borrow().clone(), vec![0]);
    }

    #[test]
    fn hash_ctor_order() {
        let log = RefCell::new(Vec::new());
        let mut seam = |c: u32, _o: &mut Obj, a: &[i64]| -> i64 {
            log.borrow_mut().push((c, a.to_vec()));
            0
        };
        let (mut obj, mut hashes) = (Obj::new(None), Obj::new(None));
        und_56b870(&mut seam, &mut obj, &mut hashes);
        let log = log.borrow();
        assert_eq!(log.len(), 41 + 11);
        assert_eq!(log[0].0, HASH_INSERT);
        assert_eq!(log[0].1[0], 0x6e8d163b);
        assert_eq!(log[41].0, REGISTER_INDEX);
        assert_eq!(obj.byte(0x20), 0);
    }
}
