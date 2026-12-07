// WV-D3 bundle A continued: destructor with detach, kind-of lookup
// and array constructor (0x00577xxx-0x00578xxx).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam, SEAM_CONSTRUCT};

pub const HEAP_ALLOC: u32 = 0x0086_b930;
/// Binding lookup by object.
pub const FIND_BINDING: u32 = 0x0042_4d50;
/// Binding lane index query.
pub const BINDING_INDEX: u32 = 0x008b_0920;
/// Named seams: parent detach, and the member list clear.
pub const SEAM_DETACH_CHILD: u32 = 0xFFFF_0090;
pub const SEAM_LIST_REMOVE_ALL: u32 = 0xFFFF_0091;

/// Release one smart pointer for 0x005772f0 (target count at +0x04,
/// delete slot at byte offset 0x04).
fn release_ptr(seam: Seam, obj: &mut Obj, off: usize, targets: &mut [Obj]) {
    let p = obj.word(off);
    if p != 0 {
        let t = &mut targets[(p - 1) as usize];
        let refs = (t.word(0x04) as i32).wrapping_sub(1);
        t.set_word(0x04, refs as u32);
        if refs == 0 {
            vdispatch(seam, t, 0x04, &[]);
        }
        obj.set_word(off, 0);
    }
}

/// 0x005772f0 - destructor: assign null to the smart pointers in the
/// order +0x14, +0x10, +0x0c, +0x08 (each releasing its target as
/// above); then, when the base member pointer at +0x04 exists and its
/// node's parent word (at node +0x18) is non-null, detach the node
/// from the parent (named seam); finally assign null to +0x04.
pub fn und_5772f0(seam: Seam, obj: &mut Obj, targets: &mut [Obj], node: &Obj, parent: &mut Obj) {
    release_ptr(seam, obj, 0x14, targets);
    release_ptr(seam, obj, 0x10, targets);
    release_ptr(seam, obj, 0x0c, targets);
    release_ptr(seam, obj, 0x08, targets);
    if obj.word(0x04) != 0 && node.word(0x18) != 0 {
        let node_id = obj.word(0x04) as i64;
        seam_call(seam, SEAM_DETACH_CHILD, parent, &[node_id]);
    }
    release_ptr(seam, obj, 0x04, targets);
}

/// 0x00577f70 - resolve the owner's object (at +0x34) to a lane
/// object: when the object exists and its RTTI chain (GetRTTI virtual
/// at byte offset 0x00; RTTI blocks have the parent word at +0x04)
/// contains the premise target RTTI, return the object. Otherwise
/// look up the binding (0x00424d50 with the premise table marker):
/// when found, take its lane index (0x008b0920); when the index
/// differs from the premise sentinel byte, then when the binding
/// mode byte (at +0x0e) is 1 and the index equals the binding's index
/// byte (at +0x0f), return the single object (at +0x18); else return
/// the object of the entries lane at index * 3 (entries at +0x14;
/// each lane is 8 bytes with the object at +0x00). Otherwise 0.
#[allow(clippy::too_many_arguments)]
pub fn und_577f70(
    seam: Seam,
    owner: &mut Obj,
    object: &mut Obj,
    rttis: &[Obj],
    target_rtti: i64,
    binding: &mut Obj,
    entries: &[Obj],
    sentinel: u8,
) -> i64 {
    let current = owner.word(0x34) as i64;
    if current != 0 {
        let mut rtti = vdispatch(seam, object, 0x00, &[]);
        let mut found = false;
        while rtti != 0 {
            if rtti == target_rtti {
                found = true;
                break;
            }
            rtti = rttis[(rtti - 1) as usize].word(0x04) as i64;
        }
        if found {
            return current;
        }
    }
    let binding_id = seam_call(seam, FIND_BINDING, owner, &[current]);
    if binding_id != 0 {
        let index = seam_call(seam, BINDING_INDEX, binding, &[]) as u8;
        if index != sentinel {
            if binding.byte(0x0e) == 1 && index == binding.byte(0x0f) {
                return binding.word(0x18) as i64;
            }
            let lane = index as usize * 3;
            return entries[lane].word(0x00) as i64;
        }
    }
    0
}

/// 0x00578250 - array constructor: store 0 at the unsigned short at
/// +0x08, the argument `a` at the unsigned short at +0x0c, the count
/// at +0x10; allocate the element array (one byte per element)
/// through the heap and store its id at +0x14; clear the member list
/// at +0x1c (named seam); store the value at +0x18.
pub fn und_578250(seam: Seam, obj: &mut Obj, list: &mut Obj, a: u16, n: u32, value: i64) {
    obj.set_u16(0x08, 0);
    obj.set_u16(0x0c, a);
    obj.set_word(0x10, n);
    let id = seam_call(seam, HEAP_ALLOC, obj, &[n as i64]);
    seam_call(seam, SEAM_CONSTRUCT, obj, &[]);
    obj.set_word(0x14, id as u32);
    seam_call(seam, SEAM_LIST_REMOVE_ALL, list, &[]);
    obj.set_word(0x18, value as u32);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kind_of_hit_returns_object() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 1 };
        let mut owner = Obj::new(None);
        owner.set_word(0x34, 7);
        let mut object = Obj::new(None);
        let rttis = vec![Obj::new(None)];
        let mut binding = Obj::new(None);
        let entries: Vec<Obj> = Vec::new();
        // GetRTTI resolves through the seam to rtti 1 == target
        let id = und_577f70(&mut seam, &mut owner, &mut object, &rttis, 1, &mut binding, &entries, 0xff);
        assert_eq!(id, 7);
    }
}
