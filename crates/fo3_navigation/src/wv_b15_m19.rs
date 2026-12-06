//! Nineteenth group of the 005e0000 block: the name processing,
//! the triangle closure, and the single-name processing.

/// 0x005e6a60: processes the pending names: the walk stops at a
/// node with neither next nor item. Each name's group, when found
/// through the map seam, has every item added to the list (events)
/// and is released (event); the name is then processed through the
/// process seam (the 0x005e6810 body) whether or not a group was
/// found. The name list is cleared at the end (event).
pub fn process_names(
    names: &[u64],
    find_group: &dyn Fn(u64) -> Option<Vec<u64>>,
    events: &mut Vec<(&'static str, u64)>,
) {
    for name in names {
        if let Some(items) = find_group(*name) {
            for item in items {
                events.push(("list_add", item));
            }
            events.push(("release_group", *name));
        }
        events.push(("process_name", *name));
    }
    events.push(("clear_names", 0));
}

/// An edge for the triangle closure.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct CloseEdge {
    pub first: u16,
    pub second: u16,
    pub tri0: u16,
    pub tri1: u16,
    pub edge0: u16,
    pub edge1: u16,
    pub kind: i32,
    pub property: u16,
    pub flag0: u8,
    pub flag1: u8,
    pub metadata: u16,
}

fn edge_open(e: &CloseEdge) -> bool {
    e.tri0 == 0xffff || (e.tri1 == 0xffff && e.kind != 1 && e.kind != 3 && e.kind != 4)
}

fn edge_assign(e: &mut CloseEdge, tri: u16, slot: u16) {
    if e.tri0 == 0xffff {
        e.tri0 = tri;
        e.edge0 = slot;
    } else if e.tri1 == 0xffff {
        e.tri1 = tri;
        e.edge1 = slot;
    }
}

/// A built triangle record.
#[derive(Clone, PartialEq, Debug)]
pub struct BuiltTriangle {
    pub values: [u16; 3],
    pub packed: [(u16, u8, u8); 3],
    pub slots: [u16; 3],
    pub slot_mask: u32,
}

/// 0x005e0da0: closes triangles over the open edges: for each open
/// edge a and later open edge b not already sharing a's first
/// triangle, the shared endpoint gives (common, left, right) by
/// the four match cases; a later open edge c joining left and
/// right is tested by both check seams; the normal (cross of the
/// two arms from common, in canon component order) must have
/// squared length at least 0.1 (else the k search breaks). The
/// triangle is built with the winding and packed fields following
/// the normal's z sign, registered through the add seam, and the
/// three edges are assigned their slots (a/b/c order depends on
/// the sign). When a stops being open, the j search ends.
pub fn close_triangles(
    edges: &mut [CloseEdge],
    position: &dyn Fn(u16) -> [f32; 3],
    check_a: &dyn Fn(u16, u16, u16) -> bool,
    check_b: &dyn Fn(u16, u16, u16) -> bool,
    add_triangle: &dyn Fn(&BuiltTriangle) -> u16,
) -> bool {
    let mut changed = false;
    let count = edges.len();
    for i in 0..count {
        if !edge_open(&edges[i]) {
            continue;
        }
        for j in (i + 1)..count {
            if !edge_open(&edges[j]) {
                continue;
            }
            let a = edges[i];
            let b = edges[j];
            if a.tri0 != 0xffff && a.tri0 == b.tri0 {
                continue;
            }
            let (common, left, right) = if a.first == b.first {
                (a.first, a.second, b.second)
            } else if a.first == b.second {
                (a.first, a.second, b.first)
            } else if a.second == b.first {
                (a.second, a.first, b.second)
            } else if a.second == b.second {
                (a.second, a.first, b.first)
            } else {
                continue;
            };
            let mut done = false;
            for k in (j + 1)..count {
                let c = edges[k];
                if !edge_open(&c) {
                    continue;
                }
                if !((c.first == left && c.second == right)
                    || (c.first == right && c.second == left))
                {
                    continue;
                }
                if !check_a(common, left, right) {
                    continue;
                }
                if !check_b(common, left, right) {
                    continue;
                }
                let pc = position(common);
                let dl = [
                    position(left)[0] - pc[0],
                    position(left)[1] - pc[1],
                    position(left)[2] - pc[2],
                ];
                let dr = [
                    position(right)[0] - pc[0],
                    position(right)[1] - pc[1],
                    position(right)[2] - pc[2],
                ];
                let normal = [
                    dl[1] * dr[2] - dl[2] * dr[1],
                    dl[2] * dr[0] - dl[0] * dr[2],
                    dl[0] * dr[1] - dl[1] * dr[0],
                ];
                let sqr = normal[0] * normal[0] + normal[1] * normal[1] + normal[2] * normal[2];
                if sqr < 0.1 {
                    break;
                }
                let mut t = BuiltTriangle {
                    values: [0; 3],
                    packed: [(0, 0, 0); 3],
                    slots: [0; 3],
                    slot_mask: 0,
                };
                if normal[2] < 0.0 {
                    t.values = [common, right, left];
                    t.packed[0] = (b.property, b.flag0, b.flag1);
                    t.packed[1] = (c.property, c.flag0, c.flag1);
                    if a.kind == 4 {
                        t.slots[2] = a.metadata;
                        t.slot_mask |= 1 << 2;
                    }
                    if b.kind == 4 {
                        t.slots[0] = b.metadata;
                        t.slot_mask |= 1;
                    }
                    if c.kind == 4 {
                        t.slots[1] = c.metadata;
                        t.slot_mask |= 1 << 1;
                    }
                } else {
                    t.values = [common, left, right];
                    t.packed[0] = (a.property, a.flag0, a.flag1);
                    t.packed[1] = (c.property, c.flag0, c.flag1);
                    if a.kind == 4 {
                        t.slots[0] = a.metadata;
                        t.slot_mask |= 1;
                    }
                    if b.kind == 4 {
                        t.slots[2] = b.metadata;
                        t.slot_mask |= 1 << 2;
                    }
                    if c.kind == 4 {
                        t.slots[1] = c.metadata;
                        t.slot_mask |= 1 << 1;
                    }
                }
                let tri = add_triangle(&t);
                changed = true;
                if normal[2] < 0.0 {
                    edge_assign(&mut edges[i], tri, 2);
                    edge_assign(&mut edges[j], tri, 0);
                    edge_assign(&mut edges[k], tri, 1);
                } else {
                    edge_assign(&mut edges[i], tri, 0);
                    edge_assign(&mut edges[j], tri, 2);
                    edge_assign(&mut edges[k], tri, 1);
                }
                if !edge_open(&edges[i]) {
                    done = true;
                }
                break;
            }
            if done {
                break;
            }
        }
    }
    changed
}

/// One group item for the single-name processing.
pub struct NameItem {
    pub token: u64,
    pub key: u64,
    pub elements: Vec<u64>,
}

/// 0x005e6810: processes one name: without a group nothing happens.
/// The name is erased from the group map (event); each item is
/// copied (release event at its iteration end), its key erased
/// from the name map (event), the item added to the list (event),
/// optionally processed through the item seam when the owner flag
/// is set, and — when its element list is non-empty — each element
/// goes through the get-or-create seam (flags 0x20) and is
/// processed (events), after which the element list is cleared
/// (event). The group is released at the end (event).
pub fn process_one_name(
    name: u64,
    owner_flag: bool,
    find_group: &dyn Fn(u64) -> Option<Vec<NameItem>>,
    get_or_create: &dyn Fn(u64) -> u64,
    events: &mut Vec<(&'static str, u64)>,
) {
    let items = match find_group(name) {
        Some(items) => items,
        None => return,
    };
    events.push(("erase_name", name));
    for item in &items {
        events.push(("erase_key", item.key));
        events.push(("list_add", item.token));
        if owner_flag {
            events.push(("process_item", item.token));
        }
        if !item.elements.is_empty() {
            for element in &item.elements {
                let entry = get_or_create(*element);
                events.push(("process_entry", entry));
            }
            events.push(("clear_elements", item.token));
        }
        events.push(("release_item", item.token));
    }
    events.push(("release_group", name));
}
