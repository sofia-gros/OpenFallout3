// Group 2: small dispatch / task / reset rows (9 rows).

use crate::process_model::{Obj, Seam, seam_call, vdispatch};

/// 0x00721690 - MagicCaster subobject (this-0x80 is the owning actor):
/// read the actor's object pointer at +0x60; when non-null, forward
/// (actor, first, second) through the object's proven dispatch entry.
/// Canon calls Object::Forward, a member of the object class whose layout
/// is not one of the proven Actor-family layouts: named seam, target 0.
pub fn f_00721690(seam: Seam, obj: &mut Obj, actor: &mut Obj, first: i64, second: i64) -> i64 {
    let object = actor.word(0x60);
    if object != 0 {
        return seam_call(seam, 0, obj, &[object as i64, first, second]);
    }
    0
}

/// 0x007219a0 - p = pointer at (this-0x20); when non-null call its
/// vtable index 0xF2 (byte offset 0x3c8, element size 4) with (p, a).
/// The receiver layout is unproven here, so this is a named seam whose
/// recorded target is the byte offset itself (see MAPPING).
pub fn f_007219a0(seam: Seam, obj: &mut Obj, owner: &Obj, a: i32) -> i64 {
    let p = owner.word(0);
    if p != 0 {
        return seam_call(seam, 0x3c8, obj, &[p as i64, a as i64]);
    }
    0
}

/// 0x007219e0 - o = object pointer of the owner at (this-0x20); when
/// non-null call its vtable index 244 (byte offset 0x3d0) with (o, a).
pub fn f_007219e0(seam: Seam, obj: &mut Obj, owner: &Obj, a: i32) -> i64 {
    let p = owner.word(0);
    if p != 0 {
        return seam_call(seam, 0x3d0, obj, &[p as i64, a as i64]);
    }
    0
}

/// 0x007216c0 - Actor (caster subobject at +0x10 slot of the 20-slot
/// caster vtable): when the handler pointer (modelled as argument) is
/// non-null, dispatch (this, a, b, c) to it through a named seam.
pub fn f_007216c0(seam: Seam, obj: &mut Obj, handler: u32, a: i32, b: i32, c: i32) -> i64 {
    if handler != 0 {
        return seam_call(seam, handler, obj, &[a as i64, b as i64, c as i64]);
    }
    0
}

/// 0x00724d00 - shared task-data slot 2 across the six D1 task classes.
/// Iterate records through the embedded iterator (at +0x1c, modelled as a
/// seam-driven record source: seam(0x724d00_iter) returns (type,value,extra)
/// packed or i64::MIN when exhausted). Per record:
/// type 0 -> store value at +0x30, virtual call slot 0x10 (byte 0x10);
/// type 1 -> virtual call slot 0x14 with extra;
/// type 2 -> virtual call slot 0x18 with the word at +0x34, then return.
/// When the iterator is exhausted, set the byte at +0x04 to 1.
/// Dispatch uses the proven 7-slot task layouts via vdispatch on self.
pub fn f_00724d00(seam: Seam, obj: &mut Obj) {
    loop {
        let rec = seam_call(seam, 0x00724d00, obj, &[]);
        if rec == i64::MIN { break; }
        let ty = (rec & 0xff) as i32;
        let value = ((rec >> 8) & 0xffffff) as i32;
        let extra = ((rec >> 32) & 0xffffff) as i32;
        match ty {
            0 => { obj.set_word(0x30, value as u32); vdispatch(seam, obj, 0x10, &[value as i64]); }
            1 => { vdispatch(seam, obj, 0x14, &[extra as i64]); }
            2 => { let v = obj.word(0x34); vdispatch(seam, obj, 0x18, &[v as i64]); return; }
            _ => {}
        }
    }
    obj.set_byte(0x04, 1);
}

/// 0x00728b30 - seam call 0x00710360(a) first, then reset fields in
/// canon order: +0x1a4 = -1.0f, +0x1ac = -1.0f, byte +0x1a8 = 0, byte +0x1a9 = 0.
pub fn f_00728b30(seam: Seam, obj: &mut Obj, a: i32) {
    seam_call(seam, 0x00710360, obj, &[a as i64]);
    obj.set_f32(0x1a4, -1.0);
    obj.set_f32(0x1ac, -1.0);
    obj.set_byte(0x1a8, 0);
    obj.set_byte(0x1a9, 0);
}

/// 0x00728a30 - base save seam 0x00700bb0(stream) first, then two stream
/// writes of (&first,1,0) and (&second,1,0) via seam 0x006e1830; the two
/// fields are at +0x1a4 and +0x1a8 in canon order.
pub fn f_00728a30(seam: Seam, obj: &mut Obj, stream: i64) {
    seam_call(seam, 0x00700bb0, obj, &[stream]);
    seam_call(seam, 0x006e1830, obj, &[stream, 0x1a4, 1, 0]);
    seam_call(seam, 0x006e1830, obj, &[stream, 0x1a8, 1, 0]);
}

/// 0x007289f0 - seam 0x0070fb50(arg); then, when the global mode word
/// (supplied premise) is 0, copy the global default pointer (supplied
/// premise) into the cached field at +0x1a0.
pub fn f_007289f0(seam: Seam, obj: &mut Obj, arg: i64, global_mode: u32, global_default: u32) {
    seam_call(seam, 0x0070fb50, obj, &[arg]);
    if global_mode == 0 {
        obj.set_word(0x1a0, global_default);
    }
}

/// 0x00728250 - call seam 0x00584330(part, 0, &first, &second) where part
/// is this+0x9c when this is non-null else null; return (int)first.
/// float->int conversion: canon C++ (int)float truncates toward zero;
/// modelled with Rust `as` on f32 which truncates (non-saturating range
/// premise recorded in MAPPING).
pub fn f_00728250(seam: Seam, obj: &mut Obj, this_nonnull: bool) -> i32 {
    let part: i64 = if this_nonnull { 0x9c } else { 0 };
    let first_bits = seam_call(seam, 0x00584330, obj, &[part, 0]);
    f32::from_bits(first_bits as u32) as i32
}

/// 0x00721c50 - when argument and owner actor are both non-null, resolve
/// the argument name text (at argument+0x0c -> +0x14) through seam
/// 0x00887da0; when that returns non-null, notify the actor through the
/// function pointer stored at actor_table+0x5c4 (modelled as a seam call
/// whose target is that stored word).
pub fn f_00721c50(seam: Seam, obj: &mut Obj, argument: i64, actor: i64, name_text: i64, lookup_result: i64, notify_target: u32) -> i64 {
    if argument != 0 && actor != 0 {
        let _ = name_text;
        let r = seam_call(seam, 0x00887da0, obj, &[name_text]);
        let _ = lookup_result;
        if r != 0 {
            return seam_call(seam, notify_target, obj, &[actor]);
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn reset_fields_728b30() {
        let mut o = Obj::new(None);
        o.set_f32(0x1a4, 3.0); o.set_byte(0x1a8, 9); o.set_byte(0x1a9, 9);
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| 0i64;
        f_00728b30(&mut seam, &mut o, 1);
        assert_eq!(o.f32_at(0x1a4), -1.0);
        assert_eq!(o.f32_at(0x1ac), -1.0);
        assert_eq!(o.byte(0x1a8), 0);
        assert_eq!(o.byte(0x1a9), 0);
    }
    #[test]
    fn task_loop_724d00() {
        // records: type0 value 77; type2 -> uses word at 0x34 then returns
        let recs = RefCell::new(vec![77i64 << 8, 2i64]);
        let calls = RefCell::new(Vec::new());
        let mut o = Obj::new(Some(&crate::actor_vtable_layout::DETECTION_TASK));
        o.set_word(0x34, 55);
        let mut seam = |c: u32, _o: &mut Obj, a: &[i64]| -> i64 {
            if c == 0x00724d00 {
                let mut r = recs.borrow_mut();
                if r.is_empty() { return i64::MIN; }
                return r.remove(0);
            }
            calls.borrow_mut().push((c, a.to_vec()));
            0
        };
        f_00724d00(&mut seam, &mut o);
        assert_eq!(o.word(0x30), 77);
        assert_eq!(o.byte(0x04), 0); // returned early on type 2
        let calls = calls.borrow();
        // slot2 target of DETECTION_TASK is 0x00724d00 itself for byte 0x10? no:
        // vdispatch byte 0x10 = slot 4; byte 0x18 = slot 6
        assert_eq!(calls.len(), 2);
        assert_eq!(calls[1].1, vec![55]);
    }
    #[test]
    fn trunc_728250() {
        let mut o = Obj::new(None);
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| 2.9f32.to_bits() as i64;
        assert_eq!(f_00728250(&mut seam, &mut o, true), 2);
        let mut seam2 = |_c: u32, _o: &mut Obj, _a: &[i64]| (-2.9f32).to_bits() as i64;
        assert_eq!(f_00728250(&mut seam2, &mut o, true), -2);
    }
}
