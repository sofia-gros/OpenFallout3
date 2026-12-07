// WV-D3 continuation: two routines (0x0072bef0, 0x00730e90).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const SOURCE_MODE: u32 = 0x006f_a970;
pub const SOURCE_ALT: u32 = 0x006f_8d70;
pub const SOURCE_Z2: u32 = 0x004e_9080;
pub const SOURCE_INNER2: u32 = 0x004e_8880;
pub const SOURCE_BUILD2: u32 = 0x006f_8ba0;
pub const SOURCE_APPLY2: u32 = 0x0070_2d60;
pub const SOURCE_DONE: u32 = 0x006f_8ce0;
pub const OLD_CLEAR: u32 = 0x004f_26c0;
pub const CREATE_THING: u32 = 0x0056_3cf0;
pub const TABLE_EXISTING: u32 = 0xFFFF_0117;
pub const TABLE_APPLY: u32 = 0xFFFF_0118;

/// 0x0072bef0 - the modal twin of the local-build routine:
/// without a source, nothing happens. When the source's mode
/// call (0x006fa970) fails: when its alternate call (0x006f8d70)
/// also fails, return; otherwise build as in the sibling
/// routine - the point (premise) with z = the source's height
/// call (0x004e9080) plus the premise global A; the build call
/// (0x006f8ba0 with (local, point, flag-data word at +0x3c,
/// inner call 0x004e8880 result, global B, 0)); the local's
/// float at +0x70 becomes global B and its byte at +0xa1 becomes
/// 1; the source applies the local (0x00702d60). When the mode
/// call passes instead: this object's virtual at byte offset
/// 0x210 runs and the source's finish call (0x006f8ce0) runs.
pub fn und_72bef0(
    seam: Seam,
    this: &mut Obj,
    source: Option<&mut Obj>,
    point: [f32; 3],
    global_a: f32,
    global_b: f32,
) {
    let source = match source {
        Some(s) => s,
        None => return,
    };
    if seam_call(seam, SOURCE_MODE, source, &[]) == 0 {
        if seam_call(seam, SOURCE_ALT, source, &[]) == 0 {
            return;
        }
        let mut pt = point;
        let z = seam_call(seam, SOURCE_Z2, source, &[]);
        pt[2] = f32::from_bits(z as u32) + global_a;
        let fd = source.word(0x3c) as i64;
        let inner = seam_call(seam, SOURCE_INNER2, source, &[]);
        let mut local = Obj::new(None);
        seam_call(
            seam,
            SOURCE_BUILD2,
            source,
            &[
                pt[0].to_bits() as i64,
                pt[1].to_bits() as i64,
                pt[2].to_bits() as i64,
                fd,
                inner,
                global_b.to_bits() as i64,
                0,
            ],
        );
        local.set_f32(0x70, global_b);
        local.set_byte(0xa1, 1);
        seam_call(seam, SOURCE_APPLY2, source, &[local.word(0x70) as i64]);
    } else {
        vdispatch(seam, this, 0x210, &[]);
        seam_call(seam, SOURCE_DONE, source, &[]);
    }
}

/// 0x00730e90 - register a record: ask the table (word at +0x00;
/// its existing-entry function field at +0x128, modelled as a
/// seam) for the existing entry; when one exists, clear it
/// (0x004f26c0). Create the thing (0x00563cf0 with (2, 20)).
/// Zero the record's value float (+0x10) and increment its count
/// word (+0x0c). Apply through the table (its apply function
/// field at +0x2a0, modelled as a seam) with (this, first,
/// created, 0, 0, 1, 0).
pub fn und_730e90(
    seam: Seam,
    this: &mut Obj,
    table: &mut Obj,
    olds: &mut [Obj],
    record: &mut Obj,
    first: i64,
) {
    let old = seam_call(seam, TABLE_EXISTING, table, &[1]);
    if old != 0 {
        seam_call(seam, OLD_CLEAR, &mut olds[(old - 1) as usize], &[]);
    }
    let created = seam_call(seam, CREATE_THING, table, &[2, 20]);
    record.set_f32(0x10, 0.0);
    let count = record.word(0x0c).wrapping_add(1);
    record.set_word(0x0c, count);
    seam_call(seam, TABLE_APPLY, table, &[1, first, created, 0, 0, 1, 0]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn record_register() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut this = Obj::new(None);
        let mut table = Obj::new(None);
        let mut olds: Vec<Obj> = Vec::new();
        let mut record = Obj::new(None);
        und_730e90(&mut seam, &mut this, &mut table, &mut olds, &mut record, 0);
        assert_eq!(record.word(0x0c), 1);
    }
}
