// WV-D3 bundle A continued: dispatch, collector and small
// constructors (0x00569xxx-0x0056bxxx).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam, SEAM_CONSTRUCT};

pub const HEAP_ALLOC: u32 = 0x0086_b930;
/// Resource pre-dispatch call.
pub const RESOURCE_PREP: u32 = 0x0056_9b80;
/// Resource cleanup (called before and after the dispatch).
pub const RESOURCE_CLEANUP: u32 = 0x00c2_4b70;
/// Member initialisation for the collector object.
pub const COLLECTOR_INIT: u32 = 0x0056_9f30;
/// List initialisation for the listener singleton.
pub const LIST_INIT: u32 = 0x006c_8220;

/// 0x00569c60 - dispatch through the object's resource (at +0x64):
/// when present, run its prep call (0x00569b80) with the value, clear
/// the output flag byte (output +0x04), and when the resource's
/// target (at resource +0x08) exists, run the resource cleanup
/// (0x00c24b70), dispatch the target at byte offset 0x3c with
/// (output, 0), and run the cleanup again.
pub fn und_569c60(
    seam: Seam,
    obj: &mut Obj,
    resource: &mut Obj,
    target: &mut Obj,
    output: &mut Obj,
    value_id: i64,
) {
    if obj.word(0x64) == 0 {
        return;
    }
    seam_call(seam, RESOURCE_PREP, resource, &[value_id]);
    output.set_byte(0x04, 0);
    if resource.word(0x08) != 0 {
        seam_call(seam, RESOURCE_CLEANUP, resource, &[]);
        vdispatch(seam, target, 0x3c, &[value_id, 0]);
        seam_call(seam, RESOURCE_CLEANUP, resource, &[]);
    }
}

/// 0x0056a0f0 - collector constructor: the collector member's
/// constructions and resets leave the early-out float at +0x00 at the
/// float maximum, the array member's data word (at +0x04) pointing at
/// its own storage (offset +0x10 within the collector block, a
/// self-pointer premise), its size (at +0x08) at 0 and its
/// capacity/flags word (at +0x0c) at 0x80000008; then the member
/// initialisation 0x00569f30 runs with (a, b).
pub fn und_56a0f0(seam: Seam, obj: &mut Obj, a: f32, b: i64) {
    obj.set_f32(0x00, f32::MAX);
    obj.set_word(0x04, 0x10);
    obj.set_word(0x08, 0);
    obj.set_word(0x0c, 0x8000_0008);
    seam_call(seam, COLLECTOR_INIT, obj, &[a.to_bits() as i64, b]);
}

/// 0x0056a470 - listener singleton constructor: store this object's
/// id into the global slot (word 0 of the globals block), then
/// initialise the list member (at +0x04) through 0x006c8220.
pub fn und_56a470(seam: Seam, obj: &mut Obj, globals: &mut Obj, list: &mut Obj, obj_id: i64) {
    globals.set_word(0x00, obj_id as u32);
    seam_call(seam, LIST_INIT, list, &[]);
    let _ = obj;
}

/// 0x0056b3f0 - object constructor: the base construction sets the
/// state unsigned short at +0x06 to 1 (premise). The body stores the
/// flag byte 1 at +0x0c, then allocates and constructs the child with
/// (arg, 1, 0x2800, 0) and stores its id at +0x08.
pub fn und_56b3f0(seam: Seam, obj: &mut Obj, child: &mut Obj, arg_id: i64) {
    obj.set_u16(0x06, 1);
    obj.set_byte(0x0c, 1);
    let id = seam_call(seam, HEAP_ALLOC, obj, &[0x158]);
    seam_call(seam, SEAM_CONSTRUCT, child, &[arg_id, 1, 0x2800, 0]);
    obj.set_word(0x08, id as u32);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dispatch_gated_by_resource() {
        let calls = std::cell::RefCell::new(Vec::new());
        let mut seam = |c: u32, _o: &mut Obj, _a: &[i64]| -> i64 {
            calls.borrow_mut().push(c);
            0
        };
        let (mut obj, mut res, mut tgt, mut out) = (
            Obj::new(None),
            Obj::new(None),
            Obj::new(None),
            Obj::new(None),
        );
        und_569c60(&mut seam, &mut obj, &mut res, &mut tgt, &mut out, 3);
        assert!(calls.borrow().is_empty());
        obj.set_word(0x64, 1);
        res.set_word(0x08, 1);
        out.set_byte(0x04, 9);
        und_569c60(&mut seam, &mut obj, &mut res, &mut tgt, &mut out, 3);
        assert_eq!(out.byte(0x04), 0);
        assert_eq!(
            calls.borrow().clone(),
            vec![RESOURCE_PREP, RESOURCE_CLEANUP, 0, RESOURCE_CLEANUP]
        );
    }
}
