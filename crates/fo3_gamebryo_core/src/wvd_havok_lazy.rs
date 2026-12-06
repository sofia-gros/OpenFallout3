// Havok-side lazy-create family (DX3, 23 rows).
//
// Canon trace shared by the family: if the cached child pointer field is
// null, create the child (allocation + construction as seam steps), store
// it, run the attach call when the owner/parent field is non-null, set
// *created = true; otherwise set *created = false. The cached pointer is
// returned either way. Field offsets are the byte offsets of the canon
// owner structs. Aligned allocations use the canon pad arithmetic
// (model::aligned_block); the pad-byte store lands in the raw block
// header, outside the object model (MAPPING.md premise).

use crate::wvd_model::{aligned_block, seam_call, Obj, Seam, SEAM_CONSTRUCT, SEAM_UNRESOLVED};

/// Global heap allocation entry used by the child `operator new` bodies.
pub const HEAP_ALLOC: u32 = 0x0086_b930;
/// Sized allocation entry on the global memory context.
pub const CONTEXT_ALLOC: u32 = 0x008f_6d30;

fn lazy_child(
    seam: Seam,
    obj: &mut Obj,
    field_off: usize,
    create: &dyn Fn(Seam, &mut Obj) -> i64,
    attach: Option<(usize, u32)>,
    created: &mut bool,
) -> i64 {
    if obj.word(field_off) == 0 {
        let id = create(seam, obj);
        obj.set_word(field_off, id as u32);
        if let Some((parent_off, callee)) = attach {
            if obj.word(parent_off) != 0 {
                seam_call(seam, callee, obj, &[id]);
            }
        }
        *created = true;
    } else {
        *created = false;
    }
    obj.word(field_off) as i64
}

/// 0x00945da0 - child at +0x0c, parent at +0x08, aligned alloc 0x70,
/// construct 0x004f64e0, attach 0x0090daf0.
pub fn lazy_945da0(seam: Seam, obj: &mut Obj, created: &mut bool) -> i64 {
    lazy_child(
        seam,
        obj,
        0x0c,
        &|s, o| {
            let raw = seam_call(s, HEAP_ALLOC, o, &[0x70]);
            let block = aligned_block(raw);
            seam_call(s, 0x004f_64e0, o, &[block]);
            block
        },
        Some((0x08, 0x0090_daf0)),
        created,
    )
}

/// 0x00946320 - child at +0x0c, parent flag at +0x08, aligned alloc 0x40,
/// construct 0x009462c0, attach 0x00945ea0.
pub fn lazy_946320(seam: Seam, obj: &mut Obj, created: &mut bool) -> i64 {
    lazy_child(
        seam,
        obj,
        0x0c,
        &|s, o| {
            let raw = seam_call(s, HEAP_ALLOC, o, &[0x40 + 16]);
            let block = aligned_block(raw);
            seam_call(s, 0x0094_62c0, o, &[block]);
            block
        },
        Some((0x08, 0x0094_5ea0)),
        created,
    )
}

/// 0x009468e0 - child at +0x0c, parent flag at +0x08, attach is the named
/// Attach method (SEAM_UNRESOLVED). The created block's field writes are
/// part of this body, so the caller supplies the new block as `block`.
/// `default_value` is the global float read at the end of the init order.
pub fn lazy_9468e0(
    seam: Seam,
    obj: &mut Obj,
    block: &mut Obj,
    default_value: f32,
    created: &mut bool,
) -> i64 {
    if obj.word(0x0c) == 0 {
        let raw = seam_call(seam, HEAP_ALLOC, obj, &[0x40]);
        let id = aligned_block(raw);
        block.set_word(0x00, 0);
        block.set_word(0x04, 0);
        block.set_f32(0x10, 0.0);
        block.set_f32(0x14, 0.0);
        block.set_f32(0x18, 0.0);
        block.set_f32(0x1c, 0.0);
        block.set_f32(0x10, 0.0);
        block.set_f32(0x14, 0.0);
        block.set_f32(0x18, 0.0);
        block.set_f32(0x1c, 0.0);
        block.set_f32(0x20, 0.0);
        block.set_f32(0x24, default_value);
        block.set_byte(0x28, 1);
        let has_parent = obj.word(0x08) != 0;
        obj.set_word(0x0c, id as u32);
        if has_parent {
            seam_call(seam, SEAM_UNRESOLVED, obj, &[id]);
        }
        *created = true;
    } else {
        *created = false;
    }
    obj.word(0x0c) as i64
}

/// 0x00947d70 - cached object at +0x04, created through the sized context
/// allocator (0x2c, 0x2c); the init writes are part of this body and land
/// in `block`. `default_value` is the global float read during init.
/// Always returns 0x2c.
pub fn lazy_947d70(seam: Seam, obj: &mut Obj, block: &mut Obj, default_value: f32) -> i64 {
    if obj.word(0x04) == 0 {
        let id = seam_call(seam, CONTEXT_ALLOC, obj, &[0x2c, 0x2c]);
        block.set_u16(0x04, 0x2c);
        block.set_u16(0x06, 1);
        block.set_word(0x08, 0);
        block.set_u16(0x0c, 1);
        block.set_f32(0x20, default_value);
        block.set_word(0x18, 0);
        block.set_word(0x00, 0x00e7_a880);
        block.set_word(0x28, 0);
        block.set_byte(0x24, 0);
        block.set_byte(0x25, 0);
        obj.set_word(0x04, id as u32);
    }
    0x2c
}

/// 0x00948750 - cached block at +0x04 via the sized context allocator
/// (0x160, 0x2c). Always returns 0x160.
pub fn lazy_948750(seam: Seam, obj: &mut Obj) -> i64 {
    if obj.word(0x04) == 0 {
        let id = seam_call(seam, CONTEXT_ALLOC, obj, &[0x160, 0x2c]);
        seam_call(seam, SEAM_CONSTRUCT, obj, &[id]);
        obj.set_word(0x04, id as u32);
    }
    0x160
}

/// 0x00948b60 - element at +0x0c, parent at +0x08, heap alloc 0x14,
/// attach 0x008fc420.
pub fn lazy_948b60(seam: Seam, obj: &mut Obj, created: &mut bool) -> i64 {
    lazy_child(
        seam,
        obj,
        0x0c,
        &|s, o| {
            let id = seam_call(s, HEAP_ALLOC, o, &[0x14]);
            seam_call(s, SEAM_CONSTRUCT, o, &[id]);
            id
        },
        Some((0x08, 0x008f_c420)),
        created,
    )
}

/// 0x009499a0 - cached item at +0x0c, constraint at +0x08, heap alloc of
/// the item size (caller premise `item_size`), attach 0x008fc420. The
/// item's init writes land in `block`; the vtable write offset inside
/// the item is a caller premise (`table_off`, MAPPING.md).
pub fn lazy_9499a0(
    seam: Seam,
    obj: &mut Obj,
    block: &mut Obj,
    item_size: i64,
    table_off: usize,
    created: &mut u8,
) -> i64 {
    if obj.word(0x0c) == 0 {
        let raw = seam_call(seam, HEAP_ALLOC, obj, &[item_size]);
        let id = if raw != 0 {
            block.set_word(0x00, 0);
            block.set_word(0x08, 0);
            block.set_word(0x0c, 0);
            block.set_word(0x04, 1);
            block.set_word(table_off, 0x00e7_aabc);
            raw
        } else {
            0
        };
        obj.set_word(0x0c, id as u32);
        if obj.word(0x08) != 0 {
            seam_call(seam, 0x008f_c420, obj, &[id]);
        }
        *created = 1;
    } else {
        *created = 0;
    }
    obj.word(0x0c) as i64
}

/// Shared shape of 0x0094aed0 / 0x0094c500 / 0x0094d380: child at +0x0c,
/// source at +0x08, heap allocation + construction, attach 0x008fc420.
fn lazy_cinfo(seam: Seam, obj: &mut Obj, class_size: i64, created: &mut bool) -> i64 {
    lazy_child(
        seam,
        obj,
        0x0c,
        &|s, o| {
            let id = seam_call(s, HEAP_ALLOC, o, &[class_size]);
            seam_call(s, SEAM_CONSTRUCT, o, &[id]);
            id
        },
        Some((0x08, 0x008f_c420)),
        created,
    )
}

/// 0x0094aed0 - lazy cinfo child (vtable premise differs per row; the
/// construction seam owns it).
pub fn lazy_94aed0(seam: Seam, obj: &mut Obj, class_size: i64, created: &mut bool) -> i64 {
    lazy_cinfo(seam, obj, class_size, created)
}

/// 0x0094c500 - lazy cinfo child.
pub fn lazy_94c500(seam: Seam, obj: &mut Obj, class_size: i64, created: &mut bool) -> i64 {
    lazy_cinfo(seam, obj, class_size, created)
}

/// 0x0094d380 - lazy cinfo child.
pub fn lazy_94d380(seam: Seam, obj: &mut Obj, class_size: i64, created: &mut bool) -> i64 {
    lazy_cinfo(seam, obj, class_size, created)
}

/// 0x0094bd60 - data pointer at +0x0c points 4 bytes into the created
/// impl block (impl at data - 4); parent flag at +0x08; the attach call
/// receives the impl pointer, attach 0x008fc420.
pub fn lazy_94bd60(seam: Seam, obj: &mut Obj, class_size: i64, created: &mut bool) -> i64 {
    if obj.word(0x0c) == 0 {
        let id = seam_call(seam, HEAP_ALLOC, obj, &[class_size]);
        seam_call(seam, SEAM_CONSTRUCT, obj, &[id]);
        let data = if id != 0 { id + 4 } else { 0 };
        obj.set_word(0x0c, data as u32);
        if obj.word(0x08) != 0 {
            let impl_ptr = if data != 0 { data - 4 } else { 0 };
            seam_call(seam, 0x008f_c420, obj, &[impl_ptr]);
        }
        *created = true;
    } else {
        *created = false;
    }
    obj.word(0x0c) as i64
}

/// 0x0094c1e0 - cached object at +0x04, construct via 0x009e09b0.
/// Always returns 0xa0.
pub fn lazy_94c1e0(seam: Seam, obj: &mut Obj) -> i64 {
    if obj.word(0x04) == 0 {
        let id = seam_call(seam, 0x009e_09b0, obj, &[]);
        obj.set_word(0x04, id as u32);
    }
    0xa0
}

/// 0x0094ca20 - cached object at +0x04, construct via 0x00d53d90.
/// Always returns 0x34.
pub fn lazy_94ca20(seam: Seam, obj: &mut Obj) -> i64 {
    if obj.word(0x04) == 0 {
        let id = seam_call(seam, 0x00d5_3d90, obj, &[]);
        obj.set_word(0x04, id as u32);
    }
    0x34
}

/// 0x0094d200 - cached object at +0x04, construct via 0x009e1b50.
/// Always returns 0x50.
pub fn lazy_94d200(seam: Seam, obj: &mut Obj) -> i64 {
    if obj.word(0x04) == 0 {
        let id = seam_call(seam, 0x009e_1b50, obj, &[]);
        obj.set_word(0x04, id as u32);
    }
    0x50
}

/// 0x0094cc90 - info at +0x0c, pending at +0x08; creation constructs the
/// chain info object (SEAM_CONSTRUCT), pending registration is
/// 0x0094caa0 with the created object.
pub fn lazy_94cc90(seam: Seam, obj: &mut Obj, class_size: i64, created: &mut bool) -> i64 {
    lazy_child(
        seam,
        obj,
        0x0c,
        &|s, o| {
            let id = seam_call(s, HEAP_ALLOC, o, &[class_size]);
            seam_call(s, SEAM_CONSTRUCT, o, &[id]);
            id
        },
        Some((0x08, 0x0094_caa0)),
        created,
    )
}

/// 0x0094d720 - item at +0x0c, parent at +0x08; the created value's
/// constructor writes (0,0,0,1.0) are the constructor seam's own trace;
/// attach 0x0094d4e0.
pub fn lazy_94d720(seam: Seam, obj: &mut Obj, class_size: i64, created: &mut bool) -> i64 {
    lazy_child(
        seam,
        obj,
        0x0c,
        &|s, o| {
            let id = seam_call(s, HEAP_ALLOC, o, &[class_size]);
            seam_call(s, SEAM_CONSTRUCT, o, &[id]);
            id
        },
        Some((0x08, 0x0094_d4e0)),
        created,
    )
}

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

    #[test]
    fn lazy_attach_only_when_parent_present() {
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
        lazy_948b60(&mut seam, &mut o, &mut created);
        assert!(!log.borrow().iter().any(|e| e.0 == 0x008f_c420));
        let (log2, mut o2) = seam_log();
        o2.set_word(0x08, 9);
        let mut seam2 = |c: u32, _o: &mut Obj, a: &[i64]| -> i64 {
            log2.borrow_mut().push((c, a.to_vec()));
            if c == HEAP_ALLOC {
                0x4000
            } else {
                0
            }
        };
        lazy_948b60(&mut seam2, &mut o2, &mut created);
        assert!(log2.borrow().iter().any(|e| e.0 == 0x008f_c420));
    }

    #[test]
    fn fixed_size_lazy_returns_constant() {
        let (_log, mut o) = seam_log();
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0x777 };
        assert_eq!(lazy_94ca20(&mut seam, &mut o), 0x34);
        assert_eq!(lazy_94c1e0(&mut seam, &mut o), 0xa0);
        assert_eq!(o.word(0x04), 0x777);
    }

    #[test]
    fn lazy_947d70_writes_init_fields_and_returns_size() {
        let (_log, mut o) = seam_log();
        let mut block = Obj::new(None);
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0x600 };
        assert_eq!(lazy_947d70(&mut seam, &mut o, &mut block, 2.5), 0x2c);
        assert_eq!(block.u16_at(0x04), 0x2c);
        assert_eq!(block.u16_at(0x06), 1);
        assert_eq!(block.word(0x00), 0x00e7_a880);
        assert_eq!(block.f32_at(0x20), 2.5);
        assert_eq!(o.word(0x04), 0x600);
    }
}
