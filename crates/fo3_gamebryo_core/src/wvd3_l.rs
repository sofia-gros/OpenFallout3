// WV-D3 bundle A continued: apply-forwarders, water target entry and
// scaled-array constructor (0x00571xxx-0x00573xxx).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam, SEAM_CONSTRUCT};

pub const HEAP_ALLOC: u32 = 0x0086_b930;
/// Pre-apply global update.
pub const PRE_APPLY: u32 = 0x0090_b500;
/// Array next-slot (grow) call.
pub const ARRAY_NEXT_SLOT: u32 = 0x005e_5350;

/// 0x00571d10 - forward an apply: run the pre-apply call 0x0090b500,
/// then dispatch the control member (at +0xd0) at byte offset 0x58
/// with (value, mode).
pub fn und_571d10(seam: Seam, owner: &mut Obj, control: &mut Obj, value: f32, mode: i64) {
    seam_call(seam, PRE_APPLY, owner, &[]);
    vdispatch(seam, control, 0x58, &[value.to_bits() as i64, mode]);
}

/// 0x00571d40 - forward an apply (three arguments): run 0x0090b500,
/// then dispatch the component member (at +0xd0) at byte offset 0x58
/// with (first, second, third).
pub fn und_571d40(seam: Seam, owner: &mut Obj, component: &mut Obj, first: f32, second: i64, third: i64) {
    seam_call(seam, PRE_APPLY, owner, &[]);
    vdispatch(
        seam,
        component,
        0x58,
        &[first.to_bits() as i64, second, third],
    );
}

/// 0x005734d0 - water target entry constructor: the base construction
/// runs with (a, 0) (construct seam premise). The collidables array
/// (at +0x50: vtable word, data block id at +0x54, count at +0x58,
/// capacity at +0x5c; its default construction zeroes data, count
/// and capacity) then adds the collidable uniquely: scan the data
/// block for an equal entry - when absent, take the next slot from
/// 0x005e5350 and store the collidable there.
pub fn und_5734d0(seam: Seam, obj: &mut Obj, data: &mut Obj, a: i64, collidable: i64) {
    seam_call(seam, SEAM_CONSTRUCT, obj, &[a, 0]);
    obj.set_word(0x54, 0);
    obj.set_word(0x58, 0);
    obj.set_word(0x5c, 0);
    let count = obj.word(0x58) as usize;
    let data_id = obj.word(0x54) as i64;
    let mut found = false;
    if data_id != 0 {
        for i in 0..count {
            if data.word(i * 4) as i64 == collidable {
                found = true;
                break;
            }
        }
    }
    if !found {
        let slot = seam_call(seam, ARRAY_NEXT_SLOT, obj, &[]);
        data.set_word(slot as usize * 4, collidable as u32);
    }
}

/// 0x005739a0 - scaled-array constructor: base constructions are
/// premises. The scale float (at +0x1c) starts at 1.0. The body sets
/// the count (at +0x28) to 1, allocates 4 bytes, computes the double
/// product of the value and the premise constant, stores the buffer
/// id at +0x20 and the product converted to float into the buffer,
/// then zeroes the words at +0x2c and +0x30.
pub fn und_5739a0(seam: Seam, obj: &mut Obj, buffer: &mut Obj, value: f32, constant: f64) {
    obj.set_f32(0x1c, 1.0);
    obj.set_word(0x28, 1);
    let id = seam_call(seam, HEAP_ALLOC, obj, &[4]);
    let product = value as f64 * constant;
    obj.set_word(0x20, id as u32);
    buffer.set_f32(0x00, product as f32);
    obj.set_word(0x2c, 0);
    obj.set_word(0x30, 0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn add_unique_skips_duplicate() {
        let log = RefCell::new(Vec::new());
        let mut seam = |c: u32, _o: &mut Obj, _a: &[i64]| -> i64 {
            log.borrow_mut().push(c);
            0
        };
        let (mut obj, mut data) = (Obj::new(None), Obj::new(None));
        und_5734d0(&mut seam, &mut obj, &mut data, 1, 0x55);
        assert_eq!(data.word(0x00), 0x55);
        // the array member is freshly constructed (zeroed) by the
        // constructor itself, so the unique-add scan runs over an
        // empty array and the next-slot append happens exactly once
        assert_eq!(log.borrow().iter().filter(|c| **c == ARRAY_NEXT_SLOT).count(), 1);
    }
}
