// Havok-side lazy-create family, part 2 (DX3). See
// havok_lazy.rs for the shared family trace and MAPPING.md.

use crate::wvd_model::{aligned_block, seam_call, Obj, Seam, SEAM_CONSTRUCT};

pub use crate::wvd_havok_lazy::{lazy_child, CONTEXT_ALLOC, HEAP_ALLOC};

/// 0x0094e380 - item at +0x0c, owner at +0x08, heap alloc + construct,
/// attach 0x0094df30.
pub fn lazy_94e380(seam: Seam, obj: &mut Obj, class_size: i64, created: &mut bool) -> i64 {
    lazy_child(
        seam,
        obj,
        0x0c,
        &|s, o| {
            let id = seam_call(s, HEAP_ALLOC, o, &[class_size]);
            seam_call(s, SEAM_CONSTRUCT, o, &[id]);
            id
        },
        Some((0x08, 0x0094_df30)),
        created,
    )
}

/// 0x0094ebf0 - child at +0x0c, parent at +0x08, aligned alloc 0x40,
/// attach 0x0094e610.
pub fn lazy_94ebf0(seam: Seam, obj: &mut Obj, created: &mut bool) -> i64 {
    lazy_child(
        seam,
        obj,
        0x0c,
        &|s, o| {
            let raw = seam_call(s, HEAP_ALLOC, o, &[0x40]);
            let block = aligned_block(raw);
            seam_call(s, SEAM_CONSTRUCT, o, &[block]);
            block
        },
        Some((0x08, 0x0094_e610)),
        created,
    )
}

/// 0x00951c10 - child at +0x0c, parent at +0x08, aligned alloc 0x50,
/// attach 0x00951700.
pub fn lazy_951c10(seam: Seam, obj: &mut Obj, created: &mut bool) -> i64 {
    lazy_child(
        seam,
        obj,
        0x0c,
        &|s, o| {
            let raw = seam_call(s, HEAP_ALLOC, o, &[0x50]);
            let block = aligned_block(raw);
            seam_call(s, SEAM_CONSTRUCT, o, &[block]);
            block
        },
        Some((0x08, 0x0095_1700)),
        created,
    )
}

/// 0x0094f3a0 - entry at +0x0c, parent at +0x08, aligned alloc 0x30;
/// the entry init writes are part of this body and land in `block`;
/// attach 0x0094f130.
pub fn lazy_94f3a0(seam: Seam, obj: &mut Obj, block: &mut Obj, created: &mut bool) -> i64 {
    if obj.word(0x0c) == 0 {
        let raw = seam_call(seam, HEAP_ALLOC, obj, &[0x30]);
        let id = aligned_block(raw);
        block.set_word(0x00, 0);
        block.set_word(0x04, 0);
        block.set_f32(0x08, 0.0);
        block.set_f32(0x1c, 1.0);
        block.set_f32(0x18, 1.0);
        block.set_f32(0x14, 1.0);
        block.set_f32(0x10, 1.0);
        obj.set_word(0x0c, id as u32);
        if obj.word(0x08) != 0 {
            seam_call(seam, 0x0094_f130, obj, &[id]);
        }
        *created = true;
    } else {
        *created = false;
    }
    obj.word(0x0c) as i64
}

/// 0x00950490 - object at +0x0c, parent pointer at +0x08 (non-null
/// tested), aligned alloc 0x50, construct 0x00950440, attach 0x009501f0.
/// Returns the object pointer as int; *result is 1 on creation, else 0.
pub fn lazy_950490(seam: Seam, obj: &mut Obj, result: &mut u8) -> i64 {
    if obj.word(0x0c) == 0 {
        let raw = seam_call(seam, HEAP_ALLOC, obj, &[0x50]);
        let block = aligned_block(raw);
        let id = seam_call(seam, 0x0095_0440, obj, &[block]);
        obj.set_word(0x0c, id as u32);
        if obj.word(0x08) != 0 {
            seam_call(seam, 0x0095_01f0, obj, &[id]);
        }
        *result = 1;
    } else {
        *result = 0;
    }
    obj.word(0x0c) as i64
}

/// 0x00952190 - data at +0x0c, heap alloc + construct, no attach call.
pub fn lazy_952190(seam: Seam, obj: &mut Obj, class_size: i64, created: &mut bool) -> i64 {
    lazy_child(seam, obj, 0x0c, &|s, o| {
        let id = seam_call(s, HEAP_ALLOC, o, &[class_size]);
        seam_call(s, SEAM_CONSTRUCT, o, &[id]);
        id
    }, None, created)
}

/// 0x00952ca0 - object at +0x0c, parent flag at +0x08, heap alloc +
/// construct, attach 0x00952530. *out is 1 on creation, else 0.
pub fn lazy_952ca0(seam: Seam, obj: &mut Obj, class_size: i64, out: &mut u8) -> i64 {
    let mut created = false;
    let r = lazy_child(
        seam,
        obj,
        0x0c,
        &|s, o| {
            let id = seam_call(s, HEAP_ALLOC, o, &[class_size]);
            seam_call(s, SEAM_CONSTRUCT, o, &[id]);
            id
        },
        Some((0x08, 0x0095_2530)),
        &mut created,
    );
    *out = created as u8;
    r
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    fn seam_log() -> (RefCell<Vec<(u32, Vec<i64>)>>, Obj) {
        (RefCell::new(Vec::new()), Obj::new(None))
    }

    #[test]
    fn lazy_creates_once_then_reuses() {
        let (log, mut o) = seam_log();
        let mut seam = |c: u32, _o: &mut Obj, a: &[i64]| -> i64 {
            log.borrow_mut().push((c, a.to_vec()));
            if c == HEAP_ALLOC {
                0x4000
            } else {
                0
            }
        };
        let mut created = false;
        let r1 = lazy_952190(&mut seam, &mut o, 0x20, &mut created);
        assert!(created && r1 == 0x4000);
        let n = log.borrow().len();
        let r2 = lazy_952190(&mut seam, &mut o, 0x20, &mut created);
        assert!(!created && r2 == 0x4000);
        assert_eq!(log.borrow().len(), n, "no seam calls on the cached path");
    }

}