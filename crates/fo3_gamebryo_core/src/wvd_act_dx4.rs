// Action family (DX4, 31 rows): AI action installers (allocate a
// procedure object through the global heap entry and hand it to the
// controller entries 0x007988e0 / 0x00798920), action name formatting,
// perk/condition list handling and a few scene/projectile updaters.
// Caller-bound blocks and premises are recorded in MAPPING.md.

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam, SEAM_CONSTRUCT, SEAM_UNRESOLVED};

/// Global heap allocation entry on the global heap object.
pub const HEAP_ALLOC: u32 = 0x0086_b930;
/// Global heap free entry on the global heap object.
pub const HEAP_FREE: u32 = 0x0086_ba60;
/// Controller entry for the first procedure kind.
pub const INSTALL_A: u32 = 0x0079_88e0;
/// Controller entry for the second procedure kind.
pub const INSTALL_B: u32 = 0x0079_8920;
/// Shared install helper used by several stdcall installers.
pub const INSTALL_HELPER: u32 = 0x0079_71b0;
/// Name formatting entry (printf-style).
pub const FORMAT: u32 = 0x0040_3230;
/// String copy entry used by the name getter.
pub const STRING_COPY: u32 = 0x00c0_07fc;

/// Allocate through the heap entry and construct: the two seam steps
/// every `new` in this family decomposes into.
pub fn alloc_construct(seam: Seam, obj: &mut Obj, block: &mut Obj, size: i64, args: &[i64]) -> i64 {
    let id = seam_call(seam, HEAP_ALLOC, obj, &[size]);
    let mut full: Vec<i64> = vec![id];
    full.extend_from_slice(args);
    seam_call(seam, SEAM_CONSTRUCT, block, &full);
    id
}

/// Allocate through the unstated allocation entry (the canon body
/// names no operator new for this class): a named seam step, then
/// construction.
pub fn alloc_construct_unstated(
    seam: Seam,
    obj: &mut Obj,
    block: &mut Obj,
    size: i64,
    args: &[i64],
) -> i64 {
    let id = seam_call(seam, SEAM_UNRESOLVED, obj, &[size]);
    let mut full: Vec<i64> = vec![id];
    full.extend_from_slice(args);
    seam_call(seam, SEAM_CONSTRUCT, block, &full);
    id
}

/// 0x00795920 - table lookup: the float at the global table premise
/// (caller binds the table block) indexed by (word at this +0x24) * 3.
/// The two integer arguments are unused.
pub fn act_795920(obj: &Obj, table: &Obj) -> f32 {
    let idx = obj.word(0x24) as usize;
    table.f32_at(idx * 3 * 4)
}

/// 0x00795930 - copy the type name into the buffer: the name pointer
/// of the table entry for the type word at this +0x24 (caller binds
/// the entry block; its first word is the name id) is copied through
/// the string copy entry 0x00c007fc with (buffer, size).
pub fn act_795930(seam: Seam, obj: &mut Obj, entry: &Obj, buffer_id: i64, size: i64) {
    let name_id = entry.word(0x00) as i64;
    seam_call(seam, STRING_COPY, obj, &[buffer_id, size, name_id]);
}

/// 0x00796100 - condition list test plus lookup: walk the condition
/// chain embedded at this +0x04 (caller binds the chain in list
/// order; node layout: item at +0x00, next at +0x04; item layout:
/// type at +0x00, value at +0x04); an item whose value is -1 uses the
/// caller's value; every item must satisfy the context test
/// 0x007bb0b0 (type, value), else the result is false. Then the
/// lookup at this +0x0c runs 0x007bb2d0 with key 1 and an output cell
/// (caller binds it; the callee writes the result word at +0x00);
/// on success the result is stored through the holder chain of the
/// first argument (holder at arg +0xa4, its out word at +0x04 is the
/// destination id; caller binds the destination block). Returns true
/// when the list passed.
pub fn act_796100(
    seam: Seam,
    obj: &mut Obj,
    ctx: &mut Obj,
    nodes: &[Obj],
    items: &[Obj],
    arg: &Obj,
    dest: &mut Obj,
    cell: &mut Obj,
    value: i64,
) -> bool {
    for (node, item) in nodes.iter().zip(items.iter()) {
        if node.word(0x00) == 0 {
            continue;
        }
        let ty = item.word(0x00) as i64;
        let item_value = item.word(0x04) as i32 as i64;
        let effective = if item_value == -1 { value } else { item_value };
        if seam_call(seam, 0x007b_b0b0, ctx, &[ty, effective]) == 0 {
            return false;
        }
    }
    let _ = arg;
    if seam_call(seam, 0x007b_b2d0, obj, &[1]) != 0 {
        let result = cell.word(0x00);
        dest.set_word(0x00, result);
    }
    true
}

/// 0x00797510 - build an item from a template: for a type other than
/// 5, the template is the table entry (table at owner +0x9c, entries
/// from table +0x0c) for that type; the item (0x18 bytes) is created
/// through the unstated allocation entry and constructed with the
/// template, registered through 0x0079bbc0, and the template is
/// remembered at owner +0xf0.
pub fn act_797510(
    seam: Seam,
    owner: &mut Obj,
    table: &Obj,
    item: &mut Obj,
    ty: i64,
) {
    let mut template = 0i64;
    if ty != 5 {
        template = table.word(0x0c + (ty as usize) * 4) as i64;
    }
    let id = alloc_construct_unstated(seam, owner, item, 0x18, &[template]);
    seam_call(seam, 0x0079_bbc0, owner, &[id]);
    owner.set_word(0xf0, template as u32);
}

/// 0x00797620 - format the action name: the name of this action (its
/// type word at +0x24 indexes the global action table premise; the
/// caller supplies the resolved name id) and the string premise for
/// the index are formatted through 0x00403230 with the format
/// premise.
pub fn act_797620(
    seam: Seam,
    obj: &mut Obj,
    buffer_id: i64,
    length: i64,
    index: i64,
    format_id: i64,
    name_id: i64,
    indexed_id: i64,
) {
    seam_call(
        seam,
        FORMAT,
        obj,
        &[buffer_id, length, format_id, name_id, indexed_id],
    );
    let _ = index;
}

/// 0x00797750 - install a fresh procedure (0x40 bytes, heap entry)
/// through the controller entry 0x00798920 on the actor.
pub fn act_797750(seam: Seam, actor: &mut Obj, procedure: &mut Obj) {
    let id = alloc_construct(seam, actor, procedure, 0x40, &[]);
    seam_call(seam, INSTALL_B, actor, &[id]);
}

/// 0x007979b0 - set the combat state byte (combat at actor +0x9c,
/// state at combat +0xd0) to 2, then install a procedure (0x40
/// bytes) constructed with (combat target at +0xdc, the global float
/// premise, true, true) through 0x00798920.
pub fn act_7979b0(
    seam: Seam,
    actor: &mut Obj,
    combat: &mut Obj,
    procedure: &mut Obj,
    value: f32,
) {
    combat.set_byte(0xd0, 2);
    let target = combat.word(0xdc) as i64;
    let id = alloc_construct(
        seam,
        actor,
        procedure,
        0x40,
        &[target, value.to_bits() as i64, 1, 1],
    );
    seam_call(seam, INSTALL_B, actor, &[id]);
}

/// 0x00797380 - format with the two-name format premise: the action
/// name (caller premise) and the table string for (value & 0xffff)
/// (caller premise) through 0x00403230.
pub fn act_797380(
    seam: Seam,
    obj: &mut Obj,
    buffer_id: i64,
    size: i64,
    format_id: i64,
    name_id: i64,
    indexed_id: i64,
) {
    seam_call(
        seam,
        FORMAT,
        obj,
        &[buffer_id, size, format_id, name_id, indexed_id],
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn act_7979b0_sets_state_before_install() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0x800 };
        let mut actor = Obj::new(None);
        let mut combat = Obj::new(None);
        combat.set_word(0xdc, 0x777);
        let mut procedure = Obj::new(None);
        act_7979b0(&mut seam, &mut actor, &mut combat, &mut procedure, 1.5);
        assert_eq!(combat.byte(0xd0), 2);
    }
}
