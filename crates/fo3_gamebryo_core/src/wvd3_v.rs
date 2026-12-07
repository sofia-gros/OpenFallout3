// WV-D3 bundle A continued: the form/item attach routine
// (0x006d1090). Several member offsets are not spelled out in the
// canon body (the self flags word, the self id and type, the form
// flags word); they are premise parameters/fields as noted.

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

/// Manager entry lookup and release.
pub const MGR_ENTRY: u32 = 0x007b_5b30;
pub const MGR_RELEASE: u32 = 0x006c_d2d0;
/// Type name lookup and the mismatch log.
pub const TYPE_NAME: u32 = 0x0043_bae0;
pub const LOG_PRINT: u32 = 0x006c_d570;
/// Holder take, attach notify, item finalise, self notify.
pub const HOLDER_TAKE: u32 = 0x006e_1b60;
pub const ATTACH_NOTIFY: u32 = 0x006d_3bf0;
pub const ITEM_FINALISE: u32 = 0x006c_e290;
pub const SELF_NOTIFY: u32 = 0x0043_c350;
/// Array next-slot for the self array.
pub const ARRAY_NEXT_SLOT: u32 = 0x005e_5350;
/// Form name (named seam, no canon address in the body).
pub const FORM_NAME: u32 = 0xFFFF_00d0;

/// 0x006d1090 - attach the manager's item to a form: when the self
/// flags premise word has bit 1 set, return. Look the entry up by
/// the self id premise (0x007b5b30 on the manager); no entry or no
/// held item returns. When the form's type id differs from the self
/// type premise, log the mismatch (0x006cd570 with the premise
/// format id, the form's name, the id, the expected type name from
/// 0x0043bae0 for the self type, and the premise type-name table
/// entry for the form's type), release the id (0x006cd2d0) and
/// return. Otherwise: save the thread-local flags word's inverted
/// bit 0 as `old` and set its bit 0 (the flags word is modelled at
/// the td object's +0x00); take the item from the holder
/// (0x006e1b60) and clear the holder (entry word +0x04); set the
/// item's owner word (+0x04) to the form id and its packed value
/// word (+0x00) to the entry's flags word (+0x00); set the form's
/// flags bit 0x200000 (modelled at form +0x08); call the attach
/// notify (0x006d3bf0 with item, form, entry flags); call the form's
/// virtual at byte offset 0x5c with the item; finalise the item
/// (0x006ce290); append the item to the self array (next-slot
/// 0x005e5350); call the self notify (0x0043c350) with `old`.
#[allow(clippy::too_many_arguments)]
pub fn und_6d1090(
    seam: Seam,
    this: &mut Obj,
    mgr: &mut Obj,
    entries: &mut [Obj],
    items: &mut [Obj],
    form: &mut Obj,
    td: &mut Obj,
    array: &mut Vec<i64>,
    self_flags: i64,
    self_id: i64,
    self_type: i64,
    form_id: i64,
    form_type_id: i64,
    type_names: &dyn Fn(i64) -> i64,
    log_fmt: i64,
) {
    if ((self_flags >> 1) & 1) != 0 {
        return;
    }
    let entry_id = seam_call(seam, MGR_ENTRY, mgr, &[self_id]);
    if entry_id == 0 {
        return;
    }
    let entry = &mut entries[(entry_id - 1) as usize];
    if entry.word(0x04) == 0 {
        return;
    }
    if form_type_id != self_type {
        let expected = type_names(form_type_id);
        let name = seam_call(seam, FORM_NAME, form, &[]);
        let self_name = seam_call(seam, TYPE_NAME, this, &[self_type]);
        seam_call(
            seam,
            LOG_PRINT,
            this,
            &[log_fmt, name, self_id, self_name, expected],
        );
        seam_call(seam, MGR_RELEASE, mgr, &[self_id]);
        return;
    }
    let old = ((td.word(0x00) ^ 0xffff_ffff) & 1) as i64;
    let f = td.word(0x00);
    td.set_word(0x00, f | 1);
    let item_id = seam_call(seam, HOLDER_TAKE, entry, &[]);
    entry.set_word(0x04, 0);
    let entry_flags = entry.word(0x00);
    let item = &mut items[(item_id - 1) as usize];
    item.set_word(0x04, form_id as u32);
    item.set_word(0x00, entry_flags);
    let ff = form.word(0x08);
    form.set_word(0x08, ff | 0x0020_0000);
    seam_call(seam, ATTACH_NOTIFY, item, &[form_id, entry_flags as i64]);
    vdispatch(seam, form, 0x5c, &[item_id]);
    seam_call(seam, ITEM_FINALISE, item, &[]);
    seam_call(seam, ARRAY_NEXT_SLOT, this, &[]);
    array.push(item_id);
    seam_call(seam, SELF_NOTIFY, this, &[old]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn early_out() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let (mut this, mut mgr, mut form, mut td) =
            (Obj::new(None), Obj::new(None), Obj::new(None), Obj::new(None));
        let mut entries: Vec<Obj> = Vec::new();
        let mut items: Vec<Obj> = Vec::new();
        let mut array: Vec<i64> = Vec::new();
        und_6d1090(
            &mut seam, &mut this, &mut mgr, &mut entries, &mut items, &mut form, &mut td,
            &mut array, 2, 0, 0, 0, 0, &|_| 0, 0,
        );
        assert!(array.is_empty());
    }
}
