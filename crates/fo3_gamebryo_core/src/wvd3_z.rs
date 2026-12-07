// WV-D3 bundle A continued: item removal with destroy
// (0x006dcd70), the id-array stream dump (0x006dd570), and an
// object create-and-apply (0x006df0f0).

use crate::wvd_model::{seam_call, Obj, Seam};

/// Selection lookup on the owner and the field release.
pub const SELECT_ITEM: u32 = 0x006d_eb90;
pub const FIELD_RELEASE: u32 = 0x00bc_d140;
/// Collection erase and the item table destroy (named seam).
pub const COLLECTION_ERASE: u32 = 0x0042_1610;
pub const TABLE_DESTROY: u32 = 0xFFFF_00d9;
/// Stream/array/report helpers for the dump (named seams).
pub const ARRAY_VALUE: u32 = 0xFFFF_00da;
pub const STREAM_WRITE: u32 = 0xFFFF_00db;
pub const FORMAT_TEXT: u32 = 0xFFFF_00dc;
pub const REPORT_ADD: u32 = 0xFFFF_00dd;
/// Owner pre-step and the object factory.
pub const OWNER_PREP: u32 = 0x006d_df40;
pub const OBJECT_CREATE: u32 = 0x005a_9b40;
pub const TABLE_APPLY: u32 = 0xFFFF_00de;

/// 0x006dcd70 - remove and destroy an item: with a null item,
/// return. Select via the owner lookup (0x006deb90 with the item,
/// the argument and 3); a null selection falls back to the item
/// itself. Release the selected item's field at +0x44
/// (0x00bcd140). When the collection exists, erase the selected
/// item from it (0x00421610 on the collection); then destroy the
/// selected item through its table (named seam) with flag 1.
pub fn und_6dcd70(seam: Seam, owner: &mut Obj, items: &mut [Obj], collection: Option<&mut Obj>, item_id: i64, arg_id: i64) {
    if item_id == 0 {
        return;
    }
    let mut selected = seam_call(seam, SELECT_ITEM, owner, &[item_id, arg_id, 3]);
    if selected == 0 {
        selected = item_id;
    }
    seam_call(seam, FIELD_RELEASE, &mut items[(selected - 1) as usize], &[0x44]);
    if let Some(collection) = collection {
        seam_call(seam, COLLECTION_ERASE, collection, &[selected]);
    }
    seam_call(seam, TABLE_DESTROY, &mut items[(selected - 1) as usize], &[1]);
}

/// 0x006dd570 - dump the two id arrays to the stream: write the
/// first array's count (4 bytes, tag word 1) then each element
/// (values via the named array seam), accumulating the stream's
/// written word at +0x00 by each write's return; then the same for
/// the second array with tag word 2. When the report exists, format
/// and add the two summary lines with sizes count * 4 + 4 (named
/// seams; the format strings are the premise ids fmt1/fmt2).
pub fn und_6dd570(seam: Seam, owner: &mut Obj, stream: &mut Obj, counts: [i64; 2], fmt_ids: [i64; 2], has_report: bool) {
    for (a, tag) in [(0usize, 1i64), (1usize, 2i64)] {
        let w = seam_call(seam, STREAM_WRITE, stream, &[counts[a], 4, tag, 1]);
        let cur = stream.word(0x00);
        stream.set_word(0x00, cur + w as u32);
        for i in 0..counts[a] {
            let v = seam_call(seam, ARRAY_VALUE, owner, &[tag, i]);
            let w = seam_call(seam, STREAM_WRITE, stream, &[v, 4, tag, 1]);
            let cur = stream.word(0x00);
            stream.set_word(0x00, cur + w as u32);
        }
    }
    if has_report {
        for (a, _) in [(0usize, 1i64), (1usize, 2i64)] {
            let text = seam_call(seam, FORMAT_TEXT, owner, &[fmt_ids[a], counts[a]]);
            seam_call(seam, REPORT_ADD, owner, &[counts[a] * 4 + 4, text]);
        }
    }
}

/// 0x006df0f0 - run the owner's pre-step (0x006ddf40) with the
/// argument, create the object for the type byte (0x005a9b40),
/// apply it through its table (named seam) with (argument, true),
/// and return the object id.
pub fn und_6df0f0(seam: Seam, owner: &mut Obj, objects: &mut [Obj], arg_id: i64, type_byte: i64) -> i64 {
    seam_call(seam, OWNER_PREP, owner, &[arg_id]);
    let object = seam_call(seam, OBJECT_CREATE, owner, &[type_byte]);
    seam_call(seam, TABLE_APPLY, &mut objects[(object - 1) as usize], &[arg_id, 1]);
    object
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dump_counts() {
        let mut seam = |c: u32, _o: &mut Obj, _a: &[i64]| -> i64 {
            if c == STREAM_WRITE { 4 } else { 0 }
        };
        let mut owner = Obj::new(None);
        let mut stream = Obj::new(None);
        und_6dd570(&mut seam, &mut owner, &mut stream, [2, 1], [0, 0], false);
        assert_eq!(stream.word(0x00), 20);
    }
}
