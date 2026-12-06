// Remaining bundle rows (DX7, 2 rows).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam, SEAM_CONSTRUCT, SEAM_UNRESOLVED};

/// Free-function entry that counts entries for the node test.
pub const COUNT_ENTRIES: u32 = 0x0045_5100;

/// 0x00455330 - node type test: only for a node whose vtable pointer
/// (word at +0x00) equals the expected class vtable (caller premise
/// `expected_vtable`), switch on the node kind word at +0x0c:
/// kind 0: the byte at this +0x04 is below the counted entries for
/// the node key at +0x08 (free call 0x00455100); kinds 2, 3, 6:
/// below 0x39; kinds 1, 4, 5: below 0x41; kind 7: below 0x45;
/// anything else is false.
pub fn ext_455330(
    seam: Seam,
    obj: &mut Obj,
    node: &Obj,
    node_present: bool,
    expected_vtable: u32,
) -> bool {
    let mut r = false;
    if node_present && node.word(0x00) == expected_vtable {
        let level = obj.byte(0x04) as i64;
        match node.word(0x0c) {
            0 => {
                let c = seam_call(seam, COUNT_ENTRIES, obj, &[node.word(0x08) as i64]);
                if level < c {
                    r = true;
                }
            }
            2 | 3 | 6 => {
                if level < 0x39 {
                    r = true;
                }
            }
            1 | 4 | 5 => {
                if level < 0x41 {
                    r = true;
                }
            }
            7 => {
                if level < 0x45 {
                    r = true;
                }
            }
            _ => {}
        }
    }
    r
}

/// 0x008f9170 - create and submit an object from the input block:
/// when the input exists, allocate the object (0x60 bytes through the
/// thread-local heap allocate entry with tag 41, a named seam; the
/// size field at +0x04 is set to 0x60), construct it with the two
/// input vectors (floats at input +0x10..+0x20 and +0x20..+0x30), the
/// input floats at +0x30, +0x34, +0x3c, the input word at +0x04 and
/// 0; run its set method (named seam) with the float at +0x38;
/// dispatch this at byte offset 0x8c with the object; release one
/// reference inline (when the size field is non-zero, decrement the
/// signed reference count at +0x06 and run the delete seam when it
/// reaches zero); finally dispatch this at byte offset 0xbc with the
/// input.
pub fn ext_8f9170(
    seam: Seam,
    obj: &mut Obj,
    created: &mut Obj,
    input: &Obj,
    input_id: i64,
    input_present: bool,
) {
    if !input_present {
        return;
    }
    let object_id = seam_call(seam, SEAM_UNRESOLVED, obj, &[0x60, 41]);
    created.set_u16(0x04, 0x60);
    let mut args: Vec<i64> = Vec::new();
    for i in 0..4 {
        args.push(input.f32_at(0x10 + i * 4).to_bits() as i64);
    }
    for i in 0..4 {
        args.push(input.f32_at(0x20 + i * 4).to_bits() as i64);
    }
    args.push(input.f32_at(0x30).to_bits() as i64);
    args.push(input.f32_at(0x34).to_bits() as i64);
    args.push(input.f32_at(0x3c).to_bits() as i64);
    args.push(input.word(0x04) as i64);
    args.push(0);
    seam_call(seam, SEAM_CONSTRUCT, created, &args);
    let set_value = input.f32_at(0x38);
    seam_call(seam, SEAM_UNRESOLVED, created, &[set_value.to_bits() as i64]);
    vdispatch(seam, obj, 0x8c, &[object_id]);
    if created.u16_at(0x04) != 0 {
        let refs = (created.u16_at(0x06) as i16).wrapping_sub(1);
        created.set_u16(0x06, refs as u16);
        if refs == 0 {
            seam_call(seam, SEAM_UNRESOLVED, created, &[]);
        }
    }
    vdispatch(seam, obj, 0xbc, &[input_id]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn kind_thresholds() {
        let mut seam = |c: u32, _o: &mut Obj, _a: &[i64]| -> i64 {
            if c == COUNT_ENTRIES {
                10
            } else {
                0
            }
        };
        let mut o = Obj::new(None);
        let mut node = Obj::new(None);
        node.set_word(0x00, 0xAAAA);
        o.set_byte(0x04, 0x38);
        node.set_word(0x0c, 2);
        assert!(ext_455330(&mut seam, &mut o, &node, true, 0xAAAA));
        o.set_byte(0x04, 0x39);
        assert!(!ext_455330(&mut seam, &mut o, &node, true, 0xAAAA));
        node.set_word(0x0c, 0);
        o.set_byte(0x04, 9);
        assert!(ext_455330(&mut seam, &mut o, &node, true, 0xAAAA));
        o.set_byte(0x04, 10);
        assert!(!ext_455330(&mut seam, &mut o, &node, true, 0xAAAA));
        // wrong vtable: always false
        assert!(!ext_455330(&mut seam, &mut o, &node, true, 0xBBBB));
    }

    #[test]
    fn submit_order_and_release() {
        let log = RefCell::new(Vec::new());
        let mut seam = |c: u32, _o: &mut Obj, _a: &[i64]| -> i64 {
            log.borrow_mut().push(c);
            if c == SEAM_UNRESOLVED {
                0x900
            } else {
                0
            }
        };
        let mut o = Obj::new(None);
        let mut created = Obj::new(None);
        created.set_u16(0x06, 1);
        let mut input = Obj::new(None);
        ext_8f9170(&mut seam, &mut o, &mut created, &input, 0x55, true);
        // alloc(unresolved), construct, set(unresolved), vdispatch 0x8c
        // (target 0 without layout), delete(unresolved, refs hit 0),
        // vdispatch 0xbc (target 0)
        let callees = log.borrow().clone();
        assert_eq!(
            callees,
            vec![
                SEAM_UNRESOLVED,
                SEAM_CONSTRUCT,
                SEAM_UNRESOLVED,
                0,
                SEAM_UNRESOLVED,
                0
            ]
        );
        assert_eq!(created.u16_at(0x06), 0);
    }
}
