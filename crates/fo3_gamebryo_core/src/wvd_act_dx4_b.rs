// Action family, entry-installer part (DX4). See act_dx4.rs
// for the family note and MAPPING.md.

use crate::wvd_model::{seam_call, Obj, Seam, SEAM_CONSTRUCT, SEAM_UNRESOLVED};

pub use crate::wvd_act_dx4::{
    alloc_construct, alloc_construct_unstated, FORMAT, HEAP_ALLOC, INSTALL_A, INSTALL_B,
    INSTALL_HELPER,
};

/// 0x00797ac0 - when the data entry for the index exists (data at
/// owner +0x9c, entries from data +0x158), construct the entry object
/// (0x1c bytes, heap entry) with (entry word at +0x00, entry word at
/// +0x04) and install it through 0x007988e0.
pub fn act_797ac0(
    seam: Seam,
    owner: &mut Obj,
    data: &Obj,
    entries: &[Obj],
    created: &mut Obj,
    index: usize,
) {
    if data.word(0x158 + index * 4) != 0 {
        let entry = &entries[index];
        let id = alloc_construct(
            seam,
            owner,
            created,
            0x1c,
            &[entry.word(0x00) as i64, entry.word(0x04) as i64],
        );
        seam_call(seam, INSTALL_A, owner, &[id]);
    }
}

/// 0x00797bc0 - when the data entry for the index exists (data at
/// owner +0x9c, entries from data +0x158), construct the wrapper
/// (0x18 bytes, unstated allocation entry) with the entry and install
/// it through 0x007988e0.
pub fn act_797bc0(
    seam: Seam,
    owner: &mut Obj,
    data: &Obj,
    created: &mut Obj,
    index: usize,
    entry_id: i64,
) {
    if data.word(0x158 + index * 4) != 0 {
        let id = alloc_construct_unstated(seam, owner, created, 0x18, &[entry_id]);
        seam_call(seam, INSTALL_A, owner, &[id]);
    }
}

/// 0x00797dd0 - install a procedure (0x40 bytes, heap entry)
/// constructed with (combat target, (float)count, false, false)
/// through 0x00798920. Combat sits at actor +0x9c (volatile read),
/// its target at combat +0xdc.
pub fn act_797dd0(seam: Seam, actor: &mut Obj, combat: &Obj, procedure: &mut Obj, count: i64) {
    let target = combat.word(0xdc) as i64;
    let id = alloc_construct(
        seam,
        actor,
        procedure,
        0x40,
        &[target, (count as f32).to_bits() as i64, 0, 0],
    );
    seam_call(seam, INSTALL_B, actor, &[id]);
}

/// 0x00797e60 - format with the name-and-integer format premise
/// through 0x00403230.
pub fn act_797e60(
    seam: Seam,
    obj: &mut Obj,
    buffer_id: i64,
    length: i64,
    value: i64,
    format_id: i64,
    name_id: i64,
) {
    seam_call(seam, FORMAT, obj, &[buffer_id, length, format_id, name_id, value]);
}

/// 0x00796580 - install both procedure kinds in order: the first
/// (0x48 bytes) through 0x007988e0, the second (0x64 bytes) through
/// 0x00798920, both through the heap entry. The value argument is
/// unused.
pub fn act_796580(seam: Seam, obj: &mut Obj, controller: &mut Obj, first: &mut Obj, second: &mut Obj) {
    let id = alloc_construct(seam, obj, first, 0x48, &[]);
    seam_call(seam, INSTALL_A, controller, &[id]);
    let id = alloc_construct(seam, obj, second, 0x64, &[]);
    seam_call(seam, INSTALL_B, controller, &[id]);
}

/// 0x007968b0 - install both procedure kinds: the first (size premise
/// 0x48 from the sibling definition) through 0x007988e0; the second
/// (size premise `second_size`) constructed with the context value
/// (context at owner +0x00, its value at +0x00) through 0x00798920.
pub fn act_7968b0(
    seam: Seam,
    owner: &mut Obj,
    context: &Obj,
    first: &mut Obj,
    second: &mut Obj,
    second_size: i64,
) {
    let id = alloc_construct(seam, owner, first, 0x48, &[]);
    seam_call(seam, INSTALL_A, owner, &[id]);
    let value = context.word(0x00) as i64;
    let id = alloc_construct(seam, owner, second, second_size, &[value]);
    seam_call(seam, INSTALL_B, owner, &[id]);
}

/// 0x00796b50 - install the procedure (0x88 bytes, heap entry) through
/// 0x007988e0 on the controller. The value argument is unused.
pub fn act_796b50(seam: Seam, controller: &mut Obj, procedure: &mut Obj) {
    let id = alloc_construct(seam, controller, procedure, 0x88, &[]);
    seam_call(seam, INSTALL_A, controller, &[id]);
}

/// 0x00796ca0 - install both kinds on the owner: the first (0x3c
/// bytes) through 0x007988e0, the second (0x64 bytes) through
/// 0x00798920. The second argument is unused.
pub fn act_796ca0(seam: Seam, owner: &mut Obj, first: &mut Obj, second: &mut Obj) {
    let id = alloc_construct(seam, owner, first, 0x3c, &[]);
    seam_call(seam, INSTALL_A, owner, &[id]);
    let id = alloc_construct(seam, owner, second, 0x64, &[]);
    seam_call(seam, INSTALL_B, owner, &[id]);
}

/// 0x00796e20 - install a procedure (size premise `class_size`)
/// constructed with (the state parent, the state flag byte) through
/// 0x007988e0: state at owner +0x00, its flag byte at +0x6e, its
/// parent word at +0x70.
pub fn act_796e20(
    seam: Seam,
    owner: &mut Obj,
    state: &Obj,
    procedure: &mut Obj,
    class_size: i64,
) {
    let parent = state.word(0x70) as i64;
    let flag = state.byte(0x6e) as i64;
    let id = alloc_construct(seam, owner, procedure, class_size, &[parent, flag]);
    seam_call(seam, INSTALL_A, owner, &[id]);
}

/// 0x00796fe0 - install both kinds on the controller: the first (size
/// premise `first_size`) through 0x007988e0; the second (size premise
/// `second_size`) constructed with the controller state value (state
/// at controller +0x00, its value at +0x00) through 0x00798920.
pub fn act_796fe0(
    seam: Seam,
    obj: &mut Obj,
    controller: &mut Obj,
    state: &Obj,
    first: &mut Obj,
    second: &mut Obj,
    first_size: i64,
    second_size: i64,
) {
    let id = alloc_construct(seam, obj, first, first_size, &[]);
    seam_call(seam, INSTALL_A, controller, &[id]);
    let value = state.word(0x00) as i64;
    let id = alloc_construct(seam, obj, second, second_size, &[value]);
    seam_call(seam, INSTALL_B, controller, &[id]);
}

/// 0x00797280 - install the procedure (0x48 bytes, heap entry) through
/// 0x007988e0 on the controller, then run the shared helper
/// 0x007971b0 with (controller, value).
pub fn act_797280(seam: Seam, controller: &mut Obj, procedure: &mut Obj, value: i64) {
    let id = alloc_construct(seam, controller, procedure, 0x48, &[]);
    seam_call(seam, INSTALL_A, controller, &[id]);
    seam_call(seam, INSTALL_HELPER, controller, &[value]);
}

/// 0x007973c0 - construct the object (0x3c bytes, unstated allocation
/// entry), install it through 0x007988e0 on the owner, then run the
/// shared helper 0x007971b0 with (owner, second).
pub fn act_7973c0(seam: Seam, owner: &mut Obj, created: &mut Obj, second: i64) {
    let id = alloc_construct_unstated(seam, owner, created, 0x3c, &[]);
    seam_call(seam, INSTALL_A, owner, &[id]);
    seam_call(seam, INSTALL_HELPER, owner, &[second]);
}

/// 0x00798020 - run the shared helper 0x007971b0 with (owner, arg),
/// then build the item (0x18 bytes, heap entry) from the node value
/// (node at owner +0x9c, its word at +0x14), register it through
/// 0x0079bbc0, and remember the value at owner +0xf0.
pub fn act_798020(seam: Seam, owner: &mut Obj, node: &Obj, item: &mut Obj, arg: i64) {
    seam_call(seam, INSTALL_HELPER, owner, &[arg]);
    let x = node.word(0x14) as i64;
    let id = alloc_construct(seam, owner, item, 0x18, &[x]);
    seam_call(seam, 0x0079_bbc0, owner, &[id]);
    owner.set_word(0xf0, x as u32);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn installers_allocate_then_install_in_order() {
        let log = RefCell::new(Vec::new());
        let mut seam = |c: u32, _o: &mut Obj, a: &[i64]| -> i64 {
            log.borrow_mut().push((c, a.to_vec()));
            if c == HEAP_ALLOC {
                0x800
            } else {
                0
            }
        };
        let mut actor = Obj::new(None);
        let mut first = Obj::new(None);
        let mut second = Obj::new(None);
        act_796ca0(&mut seam, &mut actor, &mut first, &mut second);
        let callees: Vec<u32> = log.borrow().iter().map(|e| e.0).collect();
        assert_eq!(
            callees,
            vec![
                HEAP_ALLOC,
                SEAM_CONSTRUCT,
                INSTALL_A,
                HEAP_ALLOC,
                SEAM_CONSTRUCT,
                INSTALL_B
            ]
        );
        assert_eq!(log.borrow()[0].1, vec![0x3c]);
        assert_eq!(log.borrow()[3].1, vec![0x64]);
    }

}