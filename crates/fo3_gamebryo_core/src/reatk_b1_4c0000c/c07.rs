//! Havok item sinks, cell ordering, group headers, key insertion,
//! package creation and map fan-out (addresses in MAPPING.md).

/// 0x004d9310: when the owner exists, its world (when present)
/// receives the item through the sink seam; then the item is
/// appended to the array (grow seam as needed) and stored as the
/// current item. Note the append runs even for a null owner.
pub fn havok_add_item(owner_present: bool, world_present: bool, item: i32, items: &mut Vec<i32>, current: &mut Option<i32>, ev: &mut Vec<String>) {
    if owner_present && world_present { ev.push(format!("sink:{}", item)); }
    items.push(item);
    *current = Some(item);
}

/// 0x004d9370: same shape as 0x004d9310 but the sink is obtained
/// through the virtual seam and the append grows when count equals
/// capacity & 0x3fffffff. Modelled identically, with the grow event
/// recorded when the modelled capacity is reached.
pub fn havok_add_item_v(owner_present: bool, sink_present: bool, item: i32, items: &mut Vec<i32>, capacity: usize, current: &mut Option<i32>, ev: &mut Vec<String>) {
    if owner_present && sink_present { ev.push(format!("sink:{}", item)); }
    if items.len() == (capacity & 0x3fffffff) { ev.push("grow".into()); }
    items.push(item);
    *current = Some(item);
}

/// Comparison fields for 0x004d9fe0.
#[derive(Clone, Copy)]
pub struct CellCmp { pub interior: bool, pub persistent: bool, pub key_a: i32, pub key_b: i32, pub id: i32 }

/// 0x004d9fe0: ordering predicate between this cell and a form.
/// Kinds 0x3a..=0x43 except 0x41 (child cells): true when the
/// child's cell is this one, else the predicate recurses on the
/// child's cell (modelled by `child_match` / `child_recurse`).
/// Kind 0x41 (worldspace): interior cells are true, else the
/// worldspace recursion result seam. Kind 0x39 (cell): a failed
/// cast is false; interior mismatch -> (mine interior); equal
/// interior: exterior cells compare worlds first (recursion seam
/// when different), then persistent (mine wins when different),
/// then key_a, key_b and the id field, each < then ==. Other kinds
/// defer to the base predicate seam.
pub fn cell_contains(kind: u8, me: &CellCmp, other: Option<&CellCmp>, child_match: bool, child_recurse: bool, world_result: bool, worlds_differ: bool, base: impl Fn(u8) -> bool) -> bool {
    match kind {
        0x3a..=0x40 | 0x42 | 0x43 => {
            if child_match { true } else { child_recurse }
        }
        0x41 => {
            if me.interior { true } else { world_result }
        }
        0x39 => {
            let other = match other { Some(o) => o, None => return false };
            if me.interior && !other.interior { return true; }
            if me.interior == other.interior {
                if !me.interior {
                    if worlds_differ { return world_result; }
                    if me.persistent != other.persistent { return me.persistent; }
                }
                if me.key_a < other.key_a { return true; }
                if me.key_a == other.key_a {
                    if me.key_b < other.key_b { return true; }
                    if me.key_b == other.key_b {
                        if me.id < other.id { return true; }
                    }
                }
            }
            false
        }
        _ => base(kind),
    }
}

/// 0x004da2c0 (+ inlined check): only items of the form-type token
/// are checked. Interior cells have no handler. Kind 0: only when
/// active — interior cells use the own seam, exterior the handler
/// virtual. Kind 1: exterior only, handler predicate on the item
/// field, and (active or the 0x400 flag). Kinds 2/4: without the
/// 0x400 flag and active, the item field must equal key_a. Kinds
/// 3/5: without the 0x400 flag, the item field must equal key_b.
pub struct CellEvent { pub kind: i32, pub field: i32 }
pub struct CellEventCtx { pub interior: bool, pub flags: u32, pub key_a: i32, pub key_b: i32, pub own_result: bool, pub handler_virtual: bool, pub handler_pred: bool }
pub fn check_cell_event(item: Option<(u32, CellEvent)>, type_token: u32, active: bool, ctx: &CellEventCtx) -> bool {
    let mut result = false;
    if let Some((ty, item)) = item {
        if ty == type_token {
            match item.kind {
                0 => {
                    if active {
                        if ctx.interior { result = ctx.own_result; } else { result = ctx.handler_virtual; }
                    }
                }
                1 => {
                    if !ctx.interior && ctx.handler_pred {
                        if active || (ctx.flags & 0x400) != 0 { result = true; }
                    }
                }
                2 | 4 => {
                    if (ctx.flags & 0x400) == 0 && active {
                        if item.field == ctx.key_a { result = true; }
                    }
                }
                3 | 5 => {
                    if (ctx.flags & 0x400) == 0 {
                        if item.field == ctx.key_b { result = true; }
                    }
                }
                _ => {}
            }
        }
    }
    result
}

/// Output header for 0x004da3c0.
#[derive(Default)]
pub struct GroupHeader { pub written: bool, pub form: i32, pub group_type: i32, pub flags: i32, pub length: i32, pub version: i32 }
pub struct ParentInfo { pub kind: i32, pub flags: i32 }
pub struct CellInfo { pub world_id: i32, pub persistent: bool, pub key_a: i32, pub key_b: i32 }

/// 0x004da3c0: writes the group header for a cell. A null output
/// does nothing (modelled by the caller). Exterior: parent type 0
/// with flags == world-flag token seam -> group 1, flags = world
/// id; type 1 with flags == world id and non-persistent -> group
/// 4, flags = key_a; type 4 with flags == key_a and
/// non-persistent -> group 5, flags = key_b. Interior: no parent
/// -> group 0, flags = world-flag token; parent type 0 with flags
/// == world-flag token -> group 2, flags = key_a; type 2 with
/// flags == key_a -> group 3, flags = key_b. All writes set the
/// form token seam, length 0, version 0.
pub fn write_group_header(out: &mut GroupHeader, interior: bool, parent: Option<&ParentInfo>, cell: &CellInfo, form_token: i32, world_flag_token: i32) {
    fn set(out: &mut GroupHeader, form_token: i32, group_type: i32, flags: i32) {
        out.written = true;
        out.form = form_token;
        out.group_type = group_type;
        out.flags = flags;
        out.length = 0;
        out.version = 0;
    }
    if !interior {
        if let Some(p) = parent {
            match p.kind {
                0 => if p.flags == world_flag_token { set(out, form_token, 1, cell.world_id); },
                1 => if p.flags == cell.world_id && !cell.persistent { set(out, form_token, 4, cell.key_a); },
                4 => if p.flags == cell.key_a && !cell.persistent { set(out, form_token, 5, cell.key_b); },
                _ => {}
            }
        }
    } else {
        match parent {
            None => set(out, form_token, 0, world_flag_token),
            Some(p) => match p.kind {
                0 => if p.flags == world_flag_token { set(out, form_token, 2, cell.key_a); },
                2 => if p.flags == cell.key_a { set(out, form_token, 3, cell.key_b); },
                _ => {}
            },
        }
    }
}

/// 0x004da6c0: inserts a key into the holder's list. Without a
/// holder nothing happens. The walk stops at a node with no next
/// and no key; an equal key returns early. Otherwise the key's
/// flag seam runs with 0x4000000 and the key is inserted after the
/// last visited node (or into the head when there is none).
pub fn insert_key(has_holder: bool, nodes: &[(bool, bool)], key_present: bool, ev: &mut Vec<String>) {
    if !has_holder { return; }
    let mut prev = false;
    for &(has_next, has_key) in nodes {
        if !has_next && !has_key { break; }
        if has_key && key_present { return; }
        prev = true;
        if !has_next { break; }
    }
    ev.push("key-flag:67108864".into());
    ev.push(if prev { "insert-after".into() } else { "insert-head".into() });
}

/// 0x004da730: creates/fetches the package node for a reference.
/// Guards: holder and reference present, and the reference base
/// must be one of the two token seams. An existing extra node
/// supplies the argument; otherwise the second token creates the
/// node via the reference seam (null -> return None) and the first
/// token allocates a node and takes the argument from the
/// reference. When the argument has no Y, the Z seam creates it
/// from the reference position (failure -> skip to update). Y
/// receives the reference value, and kind-2 Y also the big field;
/// the node is re-stored, inserted into the map, updated and
/// returned.
pub struct PackageArgs { pub has_node: bool, pub node_from_ref_ok: bool, pub has_y: bool, pub z_ok: bool, pub y_kind: i32 }
pub fn create_package(base_token: i32, token_a: i32, token_b: i32, has_holder: bool, has_ref: bool, args: &PackageArgs) -> Option<Vec<String>> {
    if !has_holder || !has_ref { return None; }
    if base_token != token_a && base_token != token_b { return None; }
    let mut ev = Vec::new();
    if !args.has_node {
        if base_token == token_b {
            if !args.node_from_ref_ok { return None; }
            ev.push("node-from-ref".into());
        } else {
            ev.push("node-alloc".into());
            ev.push("arg-from-ref".into());
        }
    }
    if !args.has_y {
        if !args.z_ok {
            ev.push("update".into());
            return Some(ev);
        }
        ev.push("make-y".into());
        ev.push("store-y".into());
    }
    ev.push("set-value".into());
    if args.y_kind == 2 { ev.push("set-big".into()); }
    ev.push("store-node".into());
    ev.push("map-insert".into());
    ev.push("update".into());
    Some(ev)
}

/// 0x004da9f0: fans the map out to the target: with holder, root
/// and target present, iterate the map from the first position;
/// entries that exist and whose flag field is clear are passed to
/// the target virtual with flag true.
pub fn fanout_map(has_holder: bool, has_root: bool, has_target: bool, entries: &[Option<bool>]) -> Vec<String> {
    if !has_holder || !has_root || !has_target { return Vec::new(); }
    let mut ev = Vec::new();
    for e in entries.iter() {
        if let Some(flag_clear) = e {
            if *flag_clear { ev.push("target-call:true".into()); }
        }
    }
    ev
}
