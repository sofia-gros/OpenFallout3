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
fn alloc_construct(seam: Seam, obj: &mut Obj, block: &mut Obj, size: i64, args: &[i64]) -> i64 {
    let id = seam_call(seam, HEAP_ALLOC, obj, &[size]);
    let mut full: Vec<i64> = vec![id];
    full.extend_from_slice(args);
    seam_call(seam, SEAM_CONSTRUCT, block, &full);
    id
}

/// Allocate through the unstated allocation entry (the canon body
/// names no operator new for this class): a named seam step, then
/// construction.
fn alloc_construct_unstated(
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

/// 0x00799ab0 - scalar deleting destructor: write the class vtable
/// premise value 0xe19ff8 at +0x00, run the sub-object destructor
/// 0x0086caa0 (sub-object at +0x04, modelled on this block), and when
/// flag bit 0 is set free this through the heap free entry. Returns
/// this.
pub fn act_799ab0(seam: Seam, obj: &mut Obj, this_id: i64, flag: i64) -> i64 {
    obj.set_word(0x00, 0x00e1_9ff8);
    seam_call(seam, 0x0086_caa0, obj, &[]);
    if flag & 1 != 0 {
        seam_call(seam, HEAP_FREE, obj, &[this_id]);
    }
    this_id
}

/// 0x0079c480 - scalar deleting destructor shape without the vtable
/// write: run the base destructor call 0x0079c260, free this through
/// the heap free entry when flag bit 0 is set. Returns this.
pub fn act_79c480(seam: Seam, obj: &mut Obj, this_id: i64, flags: i64) -> i64 {
    seam_call(seam, 0x0079_c260, obj, &[]);
    if flags & 1 != 0 {
        seam_call(seam, HEAP_FREE, obj, &[this_id]);
    }
    this_id
}

/// 0x0079af30 - refresh the two cached values: run the base load
/// 0x0078c030 with the value; clear the cache word at +0xf0, then set
/// it from the lookup 0x00799e40 with key 5 (result block premise:
/// its value word at +0x10) or, when the lookup fails, from the
/// fallback call 0x006f6c90 on the sub-object at +0xbc; replace the
/// second cache word at +0xf4 through 0x006f74c0 on the same
/// sub-object, and when the old value existed and changed, set the
/// flag byte at sub +0x6f (sub-object at +0x9c) to 1 and the float at
/// +0xb8 to -1.0; finally run 0x00798470 and 0x0079aad0.
pub fn act_79af30(
    seam: Seam,
    obj: &mut Obj,
    sub_bc: &mut Obj,
    sub_9c: &mut Obj,
    result: &Obj,
    value: i64,
) {
    seam_call(seam, 0x0078_c030, obj, &[value]);
    obj.set_word(0xf0, 0);
    let r = seam_call(seam, 0x0079_9e40, obj, &[5]);
    if r != 0 {
        obj.set_word(0xf0, result.word(0x10));
    } else {
        let v = seam_call(seam, 0x006f_6c90, sub_bc, &[]);
        obj.set_word(0xf0, v as u32);
    }
    let old = obj.word(0xf4);
    let new_value = seam_call(seam, 0x006f_74c0, sub_bc, &[]);
    obj.set_word(0xf4, new_value as u32);
    if old != 0 && old != new_value as u32 {
        sub_9c.set_byte(0x6f, 1);
        obj.set_f32(0xb8, -1.0);
    }
    seam_call(seam, 0x0079_8470, obj, &[]);
    seam_call(seam, 0x0079_aad0, obj, &[]);
}

/// 0x0079d0b0 - condition list test against context flags: walk the
/// chain embedded at this +0x00 (caller binds it in list order; item
/// at node +0x00, a null item ends the walk); for each item (type at
/// +0x00, value at +0x04): type 0x15 fails when the context flag word
/// (flags premise block, indexed by value) is set, type 0x16 fails
/// when it is clear, and any other type defers to the context test
/// 0x007bb0b0 (type, value). Returns whether every item passed.
pub fn act_79d0b0(
    seam: Seam,
    obj: &mut Obj,
    ctx: &mut Obj,
    flags: &Obj,
    nodes: &[Obj],
    items: &[Obj],
) -> bool {
    let _ = obj;
    for (node, item) in nodes.iter().zip(items.iter()) {
        if node.word(0x00) == 0 {
            break;
        }
        let ty = item.word(0x00) as i64;
        let value = item.word(0x04) as i32 as i64;
        if ty == 0x15 {
            if flags.word((value as usize) * 4) != 0 {
                return false;
            }
        } else if ty == 0x16 {
            if flags.word((value as usize) * 4) == 0 {
                return false;
            }
        } else if seam_call(seam, 0x007b_b0b0, ctx, &[ty, value]) == 0 {
            return false;
        }
    }
    true
}

/// 0x00780e90 - remove a perk: a null perk does nothing. Walk the
/// perk chain embedded at this +0x7b4 (caller binds it in list order;
/// node layout: item at +0x00, next at +0x04; item layout: perk at
/// +0x00) for the first item whose perk word equals the perk id;
/// when found, run the perk's remove call 0x00547180 with this, then
/// the list removal 0x00421610 on the chain head with the found item,
/// then the free call 0x006863b0.
pub fn act_780e90(
    seam: Seam,
    obj: &mut Obj,
    perk: &mut Obj,
    items: &[Obj],
    item_ids: &[i64],
    perk_id: i64,
    this_id: i64,
) {
    if perk_id == 0 {
        return;
    }
    let mut found = 0i64;
    for (item, item_id) in items.iter().zip(item_ids.iter()) {
        if *item_id != 0 && item.word(0x00) as i64 == perk_id {
            found = *item_id;
            break;
        }
    }
    if found == 0 {
        return;
    }
    seam_call(seam, 0x0054_7180, perk, &[this_id]);
    seam_call(seam, 0x0042_1610, obj, &[found]);
    seam_call(seam, 0x0068_63b0, obj, &[]);
}

/// 0x00780f00 - route an object into the typed table: a null object
/// does nothing; when the object's virtual at byte offset 0x10 does
/// not return 2, nothing happens; the type byte at object +0x08 must
/// be below 0x25; the table element (element size 8, table premise:
/// the caller binds the element block) then runs the removal/insert
/// call 0x00421610 with the object.
pub fn act_780f00(seam: Seam, obj: &mut Obj, target: &mut Obj, element: &mut Obj, object_id: i64, object_present: bool) {
    let _ = obj;
    if !object_present {
        return;
    }
    if vdispatch(seam, target, 0x10, &[]) != 2 {
        return;
    }
    let index = target.byte(0x08);
    if index >= 0x25 {
        return;
    }
    seam_call(seam, 0x0042_1610, element, &[object_id]);
}

/// 0x00795030 - reachability/distance update: when both gate words
/// at +0x84 and +0x80 are zero and the free test 0x007c8ac0 with
/// (a, d, this, word at +0x1c) passes, run the member call
/// 0x007ca9f0 with (a, point, c, d, e, f); when that succeeds, the
/// distance between the point block and the point returned by the
/// vtable getter at byte offset 0x1f4 (caller binds the returned
/// block) is stored as a float at +0xcc and the result is true.
pub fn act_795030(
    seam: Seam,
    obj: &mut Obj,
    point: &Obj,
    other_point: &Obj,
    a: i64,
    point_id: i64,
    c: i64,
    d: i64,
    e: i64,
    f: i64,
    this_id: i64,
) -> bool {
    if obj.word(0x84) == 0 && obj.word(0x80) == 0 {
        if seam_call(seam, 0x007c_8ac0, obj, &[a, d, this_id, obj.word(0x1c) as i64]) != 0 {
            let called = seam_call(seam, 0x007c_a9f0, obj, &[a, point_id, c, d, e, f]);
            if called != 0 {
                vdispatch(seam, obj, 0x1f4, &[]);
                let dx = point.f32_at(0x00) - other_point.f32_at(0x00);
                let dy = point.f32_at(0x04) - other_point.f32_at(0x04);
                let dz = point.f32_at(0x08) - other_point.f32_at(0x08);
                obj.set_f32(0xcc, (dx * dx + dy * dy + dz * dz).sqrt());
                return true;
            }
        }
    }
    false
}

/// 0x00794ec0 - projectile transform update (projectile layout:
/// flags word +0x08, data pointer +0x1c, present byte +0x88, matrix
/// +0x8c, timer float +0xd0, value float +0xd8, source +0xf4, target
/// +0x140; node layout: flags +0x30, matrix +0x34, point +0x58,
/// matrix +0x68, point +0x8c): when flag bit 5 is set, nothing
/// happens. A zero timer runs 0x007cb030 with dt. The source node's
/// transform (source virtual get-node at byte offset 0x20c) and this
/// node's (byte offset 0x1d0) combine: when the source is the global
/// character premise (`player_id`), the node matrix at +0x34 becomes
/// this matrix times the source matrix and 0x007c7fd0 runs with the
/// product (the product travels in the seam args as its nine
/// component bit patterns); the node point at +0x58 is copied from
/// the source point and 0x004eeae0 runs with it. The target at +0x140
/// receives this float at +0xd8 into its +0x6c. A timer above 5 runs
/// 0x007c8650; the present byte with a timer at or past the data
/// threshold (float at data +0x90) sets the node flag bit 0 (through
/// two further get-node calls) and runs 0x007c8650 again.
#[allow(clippy::too_many_arguments)]
pub fn act_794ec0(
    seam: Seam,
    obj: &mut Obj,
    source: &mut Obj,
    source_node: &mut Obj,
    node: &mut Obj,
    data: &Obj,
    target: &mut Obj,
    dt: f32,
    player_id: i64,
) {
    if (obj.word(0x08) >> 5) & 1 != 0 {
        return;
    }
    if obj.f32_at(0xd0) == 0.0 {
        seam_call(seam, 0x007c_b030, obj, &[dt.to_bits() as i64]);
    }
    let src_id = obj.word(0xf4);
    let owner_id = if src_id != 0 {
        vdispatch(seam, source, 0x20c, &[])
    } else {
        0
    };
    let node_id = vdispatch(seam, obj, 0x1d0, &[]);
    if owner_id != 0 && node_id != 0 {
        if src_id as i64 == player_id {
            let mut product = [0f32; 9];
            for r in 0..3 {
                for c in 0..3 {
                    let mut acc = 0.0f32;
                    for k in 0..3 {
                        acc += obj.f32_at(0x8c + (r * 3 + k) * 4)
                            * source_node.f32_at(0x68 + (k * 3 + c) * 4);
                    }
                    product[r * 3 + c] = acc;
                }
            }
            for i in 0..9 {
                node.set_f32(0x34 + i * 4, product[i]);
            }
            let args: Vec<i64> = product.iter().map(|v| v.to_bits() as i64).collect();
            seam_call(seam, 0x007c_7fd0, obj, &args);
        }
        for i in 0..3 {
            let v = source_node.f32_at(0x8c + i * 4);
            node.set_f32(0x58 + i * 4, v);
        }
        seam_call(seam, 0x004e_eae0, obj, &[owner_id + 0x8c]);
    }
    if obj.word(0x140) != 0 {
        let v = obj.f32_at(0xd8);
        target.set_f32(0x6c, v);
    }
    if obj.f32_at(0xd0) > 5.0 {
        seam_call(seam, 0x007c_8650, obj, &[]);
    }
    if obj.byte(0x88) != 0 && obj.f32_at(0xd0) >= data.f32_at(0x90) {
        if vdispatch(seam, obj, 0x1d0, &[]) != 0 {
            vdispatch(seam, obj, 0x1d0, &[]);
            let flags = node.word(0x30);
            node.set_word(0x30, flags | 1);
        }
        seam_call(seam, 0x007c_8650, obj, &[]);
    }
}

/// 0x007957f0 - node rotation refresh: resolve this node's object
/// through the get-node virtual at byte offset 0x1d0; when the
/// process at +0xf4 exists and its node (virtual at byte offset
/// 0x20c) exists, update the node downward (virtual at byte offset
/// 0x00 with a zeroed update block premise), extract the source
/// rotation (embedded at source +0x68) into a matrix through
/// 0x00475380 (on failure the matrix is zeroed), and set this
/// rotation at +0x8c from the current node's rotation conversion
/// 0x00424020 (the result matrix travels in the caller-bound result
/// block). Finally run 0x007955e0 with (node, max(scale at +0xcc,
/// 1.0), 0.0).
#[allow(clippy::too_many_arguments)]
pub fn act_7957f0(
    seam: Seam,
    obj: &mut Obj,
    process: &mut Obj,
    source: &mut Obj,
    node: &mut Obj,
    matrix: &mut Obj,
    converted: &Obj,
    update_id: i64,
    matrix_id: i64,
) {
    let node_id = vdispatch(seam, obj, 0x1d0, &[]);
    if node_id == 0 {
        return;
    }
    if obj.word(0xf4) != 0 {
        let source_id = vdispatch(seam, process, 0x20c, &[]);
        if source_id != 0 {
            vdispatch(seam, node, 0x00, &[update_id]);
            let ok = seam_call(seam, 0x0047_5380, source, &[matrix_id]);
            if ok == 0 {
                for i in 0..9 {
                    matrix.set_f32(i * 4, 0.0);
                }
            }
            let current_id = vdispatch(seam, obj, 0x1d0, &[]);
            let _ = current_id;
            seam_call(seam, 0x0042_4020, node, &[matrix_id]);
            for i in 0..9 {
                let v = converted.f32_at(i * 4);
                obj.set_f32(0x8c + i * 4, v);
            }
        }
    }
    let mut s = obj.f32_at(0xcc);
    if s < 1.0 {
        s = 1.0;
    }
    seam_call(seam, 0x0079_55e0, obj, &[node_id, s.to_bits() as i64, 0]);
}

/// 0x00787de0 - player state save (player layout: position +0x2c,
/// cell +0x3c, data +0x1cc, actor +0x598, kind +0x59c, value +0x5a4,
/// state bytes +0x5a8/+0x5ab, fov +0x5bc, mode +0x5f0, saved position
/// +0x6ec, saved cell +0x6f8, tail sub-object +0x7b0): run the member
/// call 0x007007c0 with (a1, a2); in mode, run 0x00775430 with
/// (state byte A == 0) and, when state byte D is set, 0x00775570
/// with 1; run the free call 0x006a21c0 with (data, this); when the
/// actor exists and the kind is not 3, run 0x007841a0 with (actor,
/// kind, value); run 0x006a7210 and 0x006b8760; save the position;
/// save the cell resolved through 0x004d3780 on the cell (called
/// twice when it resolves, once for the test and once for the
/// value), or the cell itself when either is null; apply the fov
/// (renderer premise call 0x00aaeaf0 with (fov, 0, 0, 0) on the
/// renderer block, then the free call 0x00ada410 with the fov);
/// finally the tail call 0x00634f80 with (a1, a2).
#[allow(clippy::too_many_arguments)]
pub fn act_787de0(
    seam: Seam,
    obj: &mut Obj,
    cell: &mut Obj,
    renderer: &mut Obj,
    this_id: i64,
    a1: i64,
    a2: i64,
) {
    seam_call(seam, 0x0070_07c0, obj, &[a1, a2]);
    if obj.word(0x5f0) != 0 {
        let state_a = obj.byte(0x5a8);
        seam_call(seam, 0x0077_5430, obj, &[(state_a == 0) as i64]);
        if obj.byte(0x5ab) != 0 {
            seam_call(seam, 0x0077_5570, obj, &[1]);
        }
    }
    seam_call(seam, 0x006a_21c0, obj, &[obj.word(0x1cc) as i64, this_id]);
    let actor = obj.word(0x598);
    if actor != 0 && obj.word(0x59c) as i32 != 3 {
        let value = obj.f32_at(0x5a4);
        seam_call(
            seam,
            0x0078_41a0,
            obj,
            &[actor as i64, obj.word(0x59c) as i64, value.to_bits() as i64],
        );
    }
    seam_call(seam, 0x006a_7210, obj, &[]);
    seam_call(seam, 0x006b_8760, obj, &[]);
    for i in 0..3 {
        let v = obj.f32_at(0x2c + i * 4);
        obj.set_f32(0x6ec + i * 4, v);
    }
    let cell_id = obj.word(0x3c);
    if cell_id != 0 {
        let resolved = seam_call(seam, 0x004d_3780, cell, &[]);
        if resolved != 0 {
            let resolved2 = seam_call(seam, 0x004d_3780, cell, &[]);
            obj.set_word(0x6f8, resolved2 as u32);
        } else {
            obj.set_word(0x6f8, cell_id);
        }
    } else {
        obj.set_word(0x6f8, cell_id);
    }
    let fov = obj.f32_at(0x5bc);
    seam_call(seam, 0x00aa_eaf0, renderer, &[fov.to_bits() as i64, 0, 0, 0]);
    seam_call(seam, 0x00ad_a410, obj, &[fov.to_bits() as i64]);
    seam_call(seam, 0x0063_4f80, obj, &[a1, a2]);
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

    #[test]
    fn deleting_destructor_frees_only_on_flag() {
        let log = RefCell::new(Vec::new());
        let mut seam = |c: u32, _o: &mut Obj, _a: &[i64]| -> i64 {
            log.borrow_mut().push(c);
            0
        };
        let mut o = Obj::new(None);
        assert_eq!(act_799ab0(&mut seam, &mut o, 0x1234, 0), 0x1234);
        assert_eq!(o.word(0x00), 0x00e1_9ff8);
        assert_eq!(log.borrow().len(), 1);
        act_799ab0(&mut seam, &mut o, 0x1234, 1);
        assert_eq!(log.borrow().len(), 3);
        assert_eq!(log.borrow()[2], HEAP_FREE);
    }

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
