// WV-D3 bundle B batch 27 (part 1): three routines (0x007aeba0,
// 0x007af650, 0x007b30a0). The large 0x007b1790, 0x007b3320 and
// 0x007b42e0 live in wvd3_dv.rs and wvd3_dw.rs.

use crate::wvd_model::{seam_call, Obj, Seam};

pub const RESET_SIBLING: u32 = 0x007a_e430;
pub const COPY_CALL_X: u32 = 0x007a_eb50;
pub const MGR_CALL_X: u32 = 0x0079_c690;
pub const HEAP_FREE10: u32 = 0x0086_ba60;
pub const GROW_S: u32 = 0xFFFF_01d6;
pub const QUERY_S: u32 = 0xFFFF_01d7;
pub const ALLOC_S3: u32 = 0xFFFF_01b1;

/// 0x007aeba0 - copy the state: without a source, run the
/// reset sibling (0x007ae430 on this) and return. Otherwise
/// copy the words at +0x00 and +0x04, the values at +0x18 and
/// +0x1c, run the elements copy (0x007aeb50 folded onto this
/// with the member offset), then copy +0x30, +0x34 and the
/// byte at +0x38.
pub fn und_7aeba0(seam: Seam, this: &mut Obj, sources: &[Obj], source: i64, elem_off: i64) {
    if source == 0 {
        seam_call(seam, RESET_SIBLING, this, &[]);
        return;
    }
    let s = &sources[(source - 1) as usize];
    for off in [0x00usize, 0x04, 0x18, 0x1c, 0x30, 0x34] {
        let v = s.word(off);
        this.set_word(off, v);
    }
    seam_call(seam, COPY_CALL_X, this, &[elem_off]);
    let b = s.byte(0x38);
    this.set_byte(0x38, b);
}

/// 0x007af650 - the gather task: the node comes from the
/// context (premise); its count is a premise. The output
/// (modelled state: a vector of triples and a capacity) is
/// first matched to the count: when they differ, the size is
/// clamped down to the count when larger, the grow seam runs
/// with (count, size), and the capacity becomes the count.
/// Then each node item (premise pool): the query (modelled
/// seam on the node with the index; the queried triple is a
/// premise per index) gives the value, else the object's
/// position (its virtual at byte offset 0x1f4 - the premise
/// position per item) is used. Appending grows the output as
/// needed (allocate 4 when empty - modelled seam; else double
/// or +0x400 past 0x400 through the grow seam).
pub fn und_7af650(
    seam: Seam,
    heap: &mut Obj,
    nodes: &mut [Obj],
    node: i64,
    count: i64,
    items: &[i64],
    query_ok: &[bool],
    queried: &[[f32; 3]],
    positions: &[[f32; 3]],
    out_data: &mut Vec<[f32; 3]>,
    out_capacity: &mut i64,
) {
    if count != *out_capacity {
        if (count as usize) < out_data.len() {
            out_data.truncate(count as usize);
        }
        seam_call(seam, GROW_S, heap, &[count, out_data.len() as i64]);
        *out_capacity = count;
    }
    for i in 0..count {
        let value = if seam_call(seam, QUERY_S, &mut nodes[(node - 1) as usize], &[i]) != 0 && query_ok[i as usize] {
            queried[i as usize]
        } else {
            positions[i as usize]
        };
        let _ = items;
        if out_data.len() as i64 == *out_capacity {
            if *out_capacity == 0 {
                seam_call(seam, ALLOC_S3, heap, &[4]);
                *out_capacity = 4;
            } else {
                let new_cap = if *out_capacity > 0x400 {
                    *out_capacity + 0x400
                } else {
                    *out_capacity * 2
                };
                seam_call(seam, GROW_S, heap, &[new_cap, out_data.len() as i64]);
                *out_capacity = new_cap;
            }
        }
        out_data.push(value);
    }
}

/// 0x007b30a0 - replace the held extra: when one is held
/// (modelled state): when its flag byte (+0x01) is set, the
/// manager (premise object) runs its erase (0x0079c690 with
/// (this word at +0x1bc, the held id)); the held object's
/// vtable word at +0x14 takes the premise table id and it is
/// freed (0x0086ba60); the held state takes the new value.
/// When none is held, it simply takes the value.
pub fn und_7b30a0(
    seam: Seam,
    this: &Obj,
    heap: &mut Obj,
    mgr: &mut Obj,
    extras: &mut [Obj],
    held: &mut i64,
    value: i64,
    table_id: i64,
) {
    if *held != 0 {
        let h = *held;
        if extras[(h - 1) as usize].byte(0x01) != 0 {
            let id = this.word(0x1bc) as i64;
            seam_call(seam, MGR_CALL_X, mgr, &[id, h]);
        }
        extras[(h - 1) as usize].set_word(0x14, table_id as u32);
        seam_call(seam, HEAP_FREE10, heap, &[h]);
        *held = 0;
        *held = value;
    } else {
        *held = value;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ba0_no_source() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut this = Obj::new(None);
        und_7aeba0(&mut seam, &mut this, &[], 0, 0x08);
    }
}
