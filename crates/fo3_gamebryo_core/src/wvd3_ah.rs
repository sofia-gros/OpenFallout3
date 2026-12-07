// WV-D3 bundle A continued: the stream load (0x00723a40) and the
// six-slot aggregate constructor (0x00726570).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

/// Stream read-pointer / read-bytes.
pub const STREAM_READ_PTR: u32 = 0x006e_06d0;
pub const STREAM_READ: u32 = 0x006e_0750;
/// Registry check, object factory, id remap, form factory.
pub const REGISTRY_CHECK: u32 = 0x0043_be40;
pub const OBJECT_CREATE: u32 = 0x005a_9b40;
pub const ID_REMAP: u32 = 0x006c_f060;
pub const FORM_LOOKUP: u32 = 0x0045_5190;
pub const OBJECT_FACTORY: u32 = 0x00c0_050a;
pub const HANDLER_CREATE: u32 = 0x0072_3d70;
pub const OWNER_RESET: u32 = 0x0072_3670;
/// Pool initialisation for the aggregate constructor.
pub const POOL_INIT: u32 = 0x0072_5e10;

/// 0x00723a40 - load the owner from the stream: read the id
/// (0x006e06d0; read-backs come from the stream's word +0x00, the
/// return is the ok flag). When the id is non-zero or the read
/// succeeded: a flag starts false; when the registry accepts the
/// id (0x0043be40): read a type byte; when it is not -1, create
/// the object (0x005a9b40 with the type), remap the id with the
/// object's word at +0x0c (0x006cf060), and call the object's
/// virtual at byte offset 0x5c with the stream; when it is -1, the
/// object becomes the id itself and the flag is set. Otherwise the
/// object is built through the form factory chain (0x00455190
/// then 0x00c0050a with the two premise table ids) or zero for a
/// zero id. Read the handle type byte; when not -1, create the
/// handle (0x00723d70) and call its virtual at byte offset 0x10
/// with the stream; otherwise release the old handle through its
/// virtual at byte offset 0x00 with 1 (when present) and clear it.
/// Read the words at +0x0c, +0x10, +0x14 (4 bytes each), then read
/// the word at +0x08 through the pointer read. When the flag is
/// set, set bit 0 of the +0x14 word. Finally, when ok, reset the
/// owner (0x00723670). Owner fields: object +0x00, handle +0x04,
/// and the id modelled at +0x18.
#[allow(clippy::too_many_arguments)]
pub fn und_723a40(
    seam: Seam,
    owner: &mut Obj,
    stream: &mut Obj,
    objects: &mut [Obj],
    handles: &mut [Obj],
    registry: &mut Obj,
    remap: &mut Obj,
    table_ids: [i64; 2],
    stream_id: i64,
) {
    let ok = seam_call(seam, STREAM_READ_PTR, stream, &[]);
    let id = stream.word(0x00) as i64;
    owner.set_word(0x18, id as u32);
    if id != 0 || ok != 0 {
        let mut flag = false;
        if seam_call(seam, REGISTRY_CHECK, registry, &[id]) != 0 {
            seam_call(seam, STREAM_READ, stream, &[1]);
            let ty = stream.byte(0x00) as i8 as i64;
            if ty != -1 {
                let obj = seam_call(seam, OBJECT_CREATE, owner, &[ty]);
                owner.set_word(0x00, obj as u32);
                let oc = objects[(obj - 1) as usize].word(0x0c) as i64;
                seam_call(seam, ID_REMAP, remap, &[id, oc]);
                vdispatch(seam, &mut objects[(obj - 1) as usize], 0x5c, &[stream_id]);
            } else {
                owner.set_word(0x00, id as u32);
                flag = true;
            }
        } else {
            let obj = if id != 0 {
                let form = seam_call(seam, FORM_LOOKUP, owner, &[id]);
                seam_call(seam, OBJECT_FACTORY, owner, &[form, 0, table_ids[0], table_ids[1], 0])
            } else {
                0
            };
            owner.set_word(0x00, obj as u32);
        }
        seam_call(seam, STREAM_READ, stream, &[1]);
        let hty = stream.byte(0x00) as i8 as i64;
        if hty != -1 {
            let handle = seam_call(seam, HANDLER_CREATE, owner, &[hty]);
            owner.set_word(0x04, handle as u32);
            vdispatch(seam, &mut handles[(handle - 1) as usize], 0x10, &[stream_id]);
        } else {
            let old = owner.word(0x04) as i64;
            if old != 0 {
                vdispatch(seam, &mut handles[(old - 1) as usize], 0x00, &[1]);
            }
            owner.set_word(0x04, 0);
        }
        for off in [0x0c, 0x10, 0x14] {
            seam_call(seam, STREAM_READ, stream, &[4]);
            let v = stream.word(0x00);
            owner.set_word(off, v);
        }
        seam_call(seam, STREAM_READ_PTR, stream, &[]);
        let v = stream.word(0x00);
        owner.set_word(0x08, v);
        if flag {
            let w = owner.word(0x14);
            owner.set_word(0x14, w | 1);
        }
    }
    if ok != 0 {
        seam_call(seam, OWNER_RESET, owner, &[]);
    }
}

/// 0x00726570 - construct the six-slot aggregate: each slot block
/// is initialised in order with the pool id: byte +0x04 = 0, flag
/// byte +0x05 = 1, sub words at +0x08 and +0x10 = 0, link base
/// word at +0x1c = 0, link pool word at +0x20 = the pool id, link
/// head word at +0x24 = 0, link tail word at +0x28 = the slot's
/// own head-address marker (the premise slot id), link words at
/// +0x2c and +0x30 = 0. Per-slot extras: slot 0 clears the float
/// at +0x38 and the word at +0x3c; slot 2 clears the words at
/// +0x3c and +0x40; slot 3 clears the word at +0x38; slot 4 clears
/// the word at +0x3c; slot 5 clears the word at +0x38. Then
/// initialise the pool (0x00725e10) and clear the owner tail byte
/// (modelled on the tail block's byte +0x00, standing for the byte
/// after the pool at the aggregate's end).
pub fn und_726570(seam: Seam, slots: &mut [Obj], pool: &mut Obj, tail: &mut Obj, pool_id: i64) {
    for (i, slot) in slots.iter_mut().enumerate().take(6) {
        slot.set_byte(0x04, 0);
        slot.set_byte(0x05, 1);
        slot.set_word(0x08, 0);
        slot.set_word(0x10, 0);
        slot.set_word(0x1c, 0);
        slot.set_word(0x20, pool_id as u32);
        slot.set_word(0x24, 0);
        slot.set_word(0x28, (i + 1) as u32);
        slot.set_word(0x2c, 0);
        slot.set_word(0x30, 0);
        match i {
            0 => {
                slot.set_word(0x38, 0);
                slot.set_word(0x3c, 0);
            }
            2 => {
                slot.set_word(0x3c, 0);
                slot.set_word(0x40, 0);
            }
            3 | 5 => {
                slot.set_word(0x38, 0);
            }
            4 => {
                slot.set_word(0x3c, 0);
            }
            _ => {}
        }
    }
    seam_call(seam, POOL_INIT, pool, &[]);
    tail.set_byte(0x00, 0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slots_init() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut slots = vec![Obj::new(None); 6];
        let (mut pool, mut tail) = (Obj::new(None), Obj::new(None));
        und_726570(&mut seam, &mut slots, &mut pool, &mut tail, 9);
        assert_eq!(slots[0].byte(0x05), 1);
        assert_eq!(slots[3].word(0x20), 9);
    }
}
