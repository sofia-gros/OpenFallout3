// WV-D3 bundle B batch 32 (part 1): five routines (0x007bd960,
// 0x008317d0, 0x0083c930, 0x0083f7c0, 0x00845e90). The large
// 0x007bf200 lives in wvd3_ef.rs.

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const FIND_CALL8: u32 = 0x006f_8e30;
pub const INSERT_CALL8: u32 = 0x007b_d1e0;
pub const QUERY_CALL8: u32 = 0x00a7_2720;
pub const SKIP_S: u32 = 0xFFFF_01eb;
pub const INIT_S8: u32 = 0xFFFF_01ea;
pub const INIT_S9: u32 = 0xFFFF_01ec;

/// 0x007bd960 - maybe insert into the projectile set: without
/// a set, with a null query (premise word offset on the set),
/// or when the query's skip-helper check (modelled seam)
/// fails, return. The set's list (the shared list model) is
/// scanned for the smallest-value entry (item value float at
/// a premise offset; a null item, which the source would
/// dereference, is skipped). When the count is below 2, there
/// is no best, or the best value exceeds the given value: the
/// slot is the lookup's virtual at byte offset 0x0c; the
/// query's find (0x006f8e30 with the slot) result, when not -1
/// and not 0xe, goes to the sibling insert (0x007bd1e0 with
/// (the set, the found index, the value)).
pub fn und_7bd960(
    seam: Seam,
    heap: &mut Obj,
    sets: &mut [Obj],
    lookups: &mut [Obj],
    nodes: &[Obj],
    items: &[Obj],
    set: i64,
    lookup: i64,
    head: usize,
    value: f32,
    query_off: usize,
    value_off: usize,
) {
    if set == 0 {
        return;
    }
    let query = sets[(set - 1) as usize].word(query_off) as i64;
    if query == 0 {
        return;
    }
    if seam_call(seam, SKIP_S, &mut sets[(query - 1) as usize], &[]) == 0 {
        return;
    }
    let mut count = 0i64;
    let mut best = 0i64;
    let mut node = head;
    while node != 0 {
        let next = nodes[node - 1].word(0x04) as usize;
        let item = nodes[node - 1].word(0x00) as i64;
        if next == 0 && item == 0 {
            break;
        }
        count += 1;
        node = next;
        if item != 0
            && (best == 0
                || items[(best - 1) as usize].f32_at(value_off)
                    > items[(item - 1) as usize].f32_at(value_off))
        {
            best = item;
        }
    }
    if count < 2
        || best == 0
        || items[(best - 1) as usize].f32_at(value_off) > value
    {
        let slot = vdispatch(seam, &mut lookups[(lookup - 1) as usize], 0x0c, &[]);
        let found = seam_call(seam, FIND_CALL8, &mut sets[(query - 1) as usize], &[slot]);
        if found != -1 && found != 0xe {
            seam_call(
                seam,
                INSERT_CALL8,
                &mut sets[(set - 1) as usize],
                &[found, value.to_bits() as i64],
            );
        }
    }
}

/// 0x008317d0 - the output record (the row's canon body is
/// the record getter in the GameBryo block): when this byte
/// at +0x3a is clear, nothing happens. Otherwise a, b and c
/// start at 0; with the member object (word at +0x30): when
/// its virtual 35 (byte offset 0x8c) passes and its byte at
/// +0x2c has bit 0, its query call (0x00a72720 with (1, and
/// six out slots)) fills a and b (the a and b results are
/// premises of that call). The out record (a premise object)
/// takes a, b and 0 at its first three words.
pub fn und_8317d0(
    seam: Seam,
    this: &mut Obj,
    objs: &mut [Obj],
    out: &mut Obj,
    res_a: i64,
    res_b: i64,
) {
    if this.byte(0x3a) == 0 {
        return;
    }
    let mut a = 0i64;
    let mut b = 0i64;
    let obj = this.word(0x30) as i64;
    if obj != 0
        && vdispatch(seam, &mut objs[(obj - 1) as usize], 0x8c, &[]) != 0
        && (objs[(obj - 1) as usize].byte(0x2c) & 1) != 0
    {
        seam_call(seam, QUERY_CALL8, &mut objs[(obj - 1) as usize], &[1]);
        a = res_a;
        b = res_b;
    }
    out.set_word(0x00, a as u32);
    out.set_word(0x04, b as u32);
    out.set_word(0x08, 0);
}

/// 0x0083c930 - the indexed query (the row's canon body is
/// the element query in the GameBryo block): the out slot
/// starts at 0 (returned through the premise out state). The
/// count is the u16 at this +0x26; an index at or above it
/// returns 0. The array (premise id list) element: absent
/// returns 0. The out takes the element's word at +0x04; the
/// element's virtual at byte offset 0x08 runs with (0, 0);
/// the return is the element's word at +0x08.
pub fn und_83c930(
    seam: Seam,
    this: &Obj,
    objs: &mut [Obj],
    array: &[i64],
    index: i64,
    out: &mut i64,
) -> i64 {
    *out = 0;
    let count = this.u16_at(0x26) as i64;
    if index >= count {
        return 0;
    }
    let obj = array[index as usize];
    if obj == 0 {
        return 0;
    }
    *out = objs[(obj - 1) as usize].word(0x04) as i64;
    vdispatch(seam, &mut objs[(obj - 1) as usize], 0x08, &[0, 0]);
    objs[(obj - 1) as usize].word(0x08) as i64
}

/// 0x0083f7c0 - the scene factory (the row's canon note):
/// allocate 196 bytes (the fresh id is a premise, 0 on
/// failure); when allocated, the initialize (modelled seam)
/// runs and the vtable word takes the premise table id.
/// Returns the id or 0.
pub fn und_83f7c0(seam: Seam, objs: &mut [Obj], fresh: i64, table_id: i64) -> i64 {
    if fresh == 0 {
        return 0;
    }
    seam_call(seam, INIT_S8, &mut objs[(fresh - 1) as usize], &[196]);
    objs[(fresh - 1) as usize].set_word(0x00, table_id as u32);
    fresh
}

/// 0x00845e90 - the geometry data factory (the row's canon
/// note): allocate 0x58 bytes (the fresh id is a premise, 0
/// on failure); when allocated, the initialize callee
/// (modelled seam) runs, the words at +0x44, +0x48, +0x4c and
/// +0x54 and the u16 at +0x50 are zeroed, and the vtable word
/// takes the premise table id. Returns the id or 0.
pub fn und_845e90(seam: Seam, objs: &mut [Obj], fresh: i64, table_id: i64) -> i64 {
    if fresh == 0 {
        return 0;
    }
    seam_call(seam, INIT_S9, &mut objs[(fresh - 1) as usize], &[0x58]);
    let o = &mut objs[(fresh - 1) as usize];
    o.set_word(0x44, 0);
    o.set_word(0x48, 0);
    o.set_word(0x4c, 0);
    o.set_u16(0x50, 0);
    o.set_word(0x54, 0);
    o.set_word(0x00, table_id as u32);
    fresh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn factory_fail() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        assert_eq!(und_83f7c0(&mut seam, &mut [], 0, 1), 0);
    }
}
