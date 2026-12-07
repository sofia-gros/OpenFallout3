// WV-D3 bundle A continued: an item/handler update (0x00723ca0),
// a value invalidation (0x00723fc0), an event pump (0x00724da0),
// and the projectile sweep (0x00726850).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const HEAP_FREE: u32 = 0x0086_ba60;
/// Registry check, mismatch log, handler factory.
pub const REGISTRY_CHECK: u32 = 0x0043_be40;
pub const LOG_PRINT: u32 = 0x006c_d570;
pub const HANDLER_CREATE: u32 = 0x0072_3d70;
/// Handler delete (named seam) and the value refresh.
pub const HANDLER_DELETE: u32 = 0xFFFF_00f3;
pub const VALUE_REFRESH: u32 = 0x0072_3f40;
/// Event source next (named seam) and the arrow cast check.
pub const SOURCE_NEXT: u32 = 0xFFFF_00f4;
pub const IS_ARROW: u32 = 0xFFFF_00f5;

/// 0x00723ca0 - update the owner's item and handler: when the
/// owner's flags word (+0x14) has bit 0, clear it; else when there
/// is an item (word +0x00) and the manager registry check
/// (0x0043be40) accepts the item's data word (+0x0c), process the
/// item through its virtual at byte offset 0x84 with the argument.
/// Then, when both handler (word +0x04) and item exist and the
/// item's type byte (+0x20) differs from the handler's type
/// (virtual at byte offset 0x08): log the mismatch (0x006cd570
/// with the premise format id, the item's name from its virtual at
/// byte offset 0x130, its data, and the premise type-name ids for
/// the old and new types), delete the handler (named seam, then
/// free), and create the replacement (0x00723d70 with the item
/// type) into the handler word.
#[allow(clippy::too_many_arguments)]
pub fn und_723ca0(
    seam: Seam,
    owner: &mut Obj,
    heap: &mut Obj,
    items: &mut [Obj],
    handlers: &mut [Obj],
    mgr: &mut Obj,
    arg_id: i64,
    log_fmt: i64,
    type_names: &dyn Fn(i64) -> i64,
) {
    let flags = owner.word(0x14);
    let item_id = owner.word(0x00) as i64;
    if flags & 1 != 0 {
        owner.set_word(0x14, flags & !1);
    } else if item_id != 0 {
        let data = items[(item_id - 1) as usize].word(0x0c) as i64;
        if seam_call(seam, REGISTRY_CHECK, mgr, &[data]) != 0 {
            vdispatch(seam, &mut items[(item_id - 1) as usize], 0x84, &[arg_id]);
        }
    }
    let handler_id = owner.word(0x04) as i64;
    if handler_id != 0 && item_id != 0 {
        let item_type = items[(item_id - 1) as usize].byte(0x20) as i8 as i64;
        let handler_type = vdispatch(seam, &mut handlers[(handler_id - 1) as usize], 0x08, &[]);
        if item_type != handler_type {
            let name = vdispatch(seam, &mut items[(item_id - 1) as usize], 0x130, &[]);
            let data = items[(item_id - 1) as usize].word(0x0c) as i64;
            seam_call(
                seam,
                LOG_PRINT,
                owner,
                &[log_fmt, name, data, type_names(handler_type), type_names(item_type)],
            );
            seam_call(seam, HANDLER_DELETE, &mut handlers[(handler_id - 1) as usize], &[]);
            seam_call(seam, HEAP_FREE, heap, &[handler_id]);
            let new_handler = seam_call(seam, HANDLER_CREATE, owner, &[item_type]);
            owner.set_word(0x04, new_handler as u32);
        }
    }
}

/// 0x00723fc0 - invalidate one value entry: when the index is at
/// most 72, set the entry's pending byte at +0x00 and refresh it
/// (0x00723f40 with the index).
pub fn und_723fc0(seam: Seam, values: &mut Obj, entries: &mut [Obj], index: i64) {
    if index <= 72 {
        entries[index as usize].set_byte(0x00, 1);
        seam_call(seam, VALUE_REFRESH, values, &[index]);
    }
}

/// 0x00724da0 - pump the owner's event source: set the target word
/// (+0x34) to the value; repeatedly take the next event (named
/// seam filling the event scratch: type at +0x00, a at +0x04, b at
/// +0x08) and dispatch on its type: 0 sets the current word
/// (+0x30) to a and calls the virtual at byte offset 0x10 with a;
/// 1 calls the virtual at byte offset 0x14 with b; 2 calls the
/// virtual at byte offset 0x18 with the value and returns.
pub fn und_724da0(seam: Seam, owner: &mut Obj, event: &mut Obj, value: i64) {
    owner.set_word(0x34, value as u32);
    loop {
        if seam_call(seam, SOURCE_NEXT, event, &[]) == 0 {
            return;
        }
        let ty = event.word(0x00) as i64;
        let a = event.word(0x04) as i64;
        let b = event.word(0x08) as i64;
        match ty {
            0 => {
                owner.set_word(0x30, a as u32);
                vdispatch(seam, owner, 0x10, &[a]);
            }
            1 => {
                vdispatch(seam, owner, 0x14, &[b]);
            }
            2 => {
                vdispatch(seam, owner, 0x18, &[value]);
                return;
            }
            _ => {}
        }
    }
}

/// 0x00726850 - sweep the global object array for projectiles of
/// the given owner/source: pass one walks indices from 0 while
/// count < maximum and index < the premise first limit: for each
/// object passing the arrow cast check (named seam) whose source
/// owner (the object's source word at +0x80 points to a block whose
/// owner word is at +0x28; zero source means zero) equals the given
/// source, whose owner word at +0x1c equals the given owner, and
/// which is enabled (byte at +0xb9) when enabled_only is set:
/// destroy it (virtual at byte offset 0x0c with 1) when destroy is
/// set, else set its mode word at +0x84 to 3; count it. The canon's
/// second pass starts its index at the second premise limit and
/// breaks immediately on its own bound check (index >= that same
/// limit), so it performs no work as written.
#[allow(clippy::too_many_arguments)]
pub fn und_726850(
    seam: Seam,
    objects: &mut [Obj],
    sources: &[Obj],
    array: &[i64],
    limit1: i64,
    _limit2: i64,
    owner_id: i64,
    source_id: i64,
    maximum: i64,
    destroy: bool,
    enabled_only: bool,
) {
    let mut count = 0i64;
    let mut index = 0i64;
    while count < maximum {
        if index >= limit1 {
            break;
        }
        let object_id = array[index as usize];
        if object_id != 0 && seam_call(seam, IS_ARROW, &mut objects[(object_id - 1) as usize], &[]) != 0 {
            let obj = &objects[(object_id - 1) as usize];
            let src = obj.word(0x80) as i64;
            let src_owner = if src != 0 { sources[(src - 1) as usize].word(0x28) as i64 } else { 0 };
            if src_owner == source_id
                && obj.word(0x1c) as i64 == owner_id
                && (!enabled_only || obj.byte(0xb9) != 0)
            {
                if destroy {
                    vdispatch(seam, &mut objects[(object_id - 1) as usize], 0x0c, &[1]);
                } else {
                    objects[(object_id - 1) as usize].set_word(0x84, 3);
                }
                count += 1;
            }
        }
        index += 1;
    }
    // second pass: as written in the canon it breaks immediately
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalidate_bounds() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut values = Obj::new(None);
        let mut entries = vec![Obj::new(None); 73];
        und_723fc0(&mut seam, &mut values, &mut entries, 73);
        assert_eq!(entries[0].byte(0x00), 0);
        und_723fc0(&mut seam, &mut values, &mut entries, 72);
        assert_eq!(entries[72].byte(0x00), 1);
    }
}
