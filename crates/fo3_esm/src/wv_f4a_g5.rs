//! Fourth group of the 004a0000 block: unique-add bodies, stream
//! save/load bodies with the offset-0xc1 byte, and the region clear.

/// One node of the value list used by the unique-add body.
pub struct ValueNode {
    pub value: u64,
    pub next: Option<usize>,
}

/// 0x004a19b0: when the value is present (non-zero), walks the list
/// from the embedded head node; a duplicate returns false, otherwise
/// the value is added through the list seam, the count increments,
/// and the body returns true.
pub fn add_unique_value(
    nodes: &[ValueNode],
    head: usize,
    value: u64,
    count: &mut u32,
    events: &mut Vec<u64>,
) -> bool {
    if value == 0 {
        return false;
    }
    let mut node = Some(head);
    while let Some(n) = node {
        if nodes[n].value == value {
            return false;
        }
        node = nodes[n].next;
    }
    events.push(value);
    *count = count.wrapping_add(1);
    true
}

/// 0x004a31c0: returns false when (check is set and count < 3) or the
/// polygon seam (called with mode 1) reports true; the seam is not
/// called when the first clause already holds.
pub fn count_or_polygon_gate(check: bool, count: u32, seam: &dyn Fn(u32) -> u8) -> bool {
    if (check && count < 3) || seam(1) != 0 {
        return false;
    }
    true
}

/// 0x004a7bc0: links the argument through the sub-object seam, sets
/// the argument's 0x80000000 flag through the flag seam, then reads
/// element 3 of the sub-object's table seam when the table exists.
/// The table seam is consulted twice, as in the original.
pub fn link_and_read_table(
    table: &dyn Fn() -> Option<[i32; 4]>,
    events: &mut Vec<&'static str>,
) -> i32 {
    events.push("link_sub");
    events.push("set_flag_80000000");
    let mut result = 0;
    if table().is_some() {
        result = table().unwrap()[3];
    }
    result
}

/// 0x004aa3f0: emits the source state, then copies the member at
/// offset 0x78 from the source.
pub fn emit_and_copy_member(events: &mut Vec<&'static str>) {
    events.push("emit_state");
    events.push("copy_member_78");
}

/// 0x004af5d0: resolves the form through the cast seam; on success the
/// original form is registered and the register seam's result is
/// returned.
pub fn cast_and_register_form(
    cast_ok: bool,
    register: &dyn Fn() -> u64,
) -> Option<u64> {
    if cast_ok {
        return Some(register());
    }
    None
}

/// 0x004b5fc0: total size is the base size seam plus the part size
/// seam (wrapping u16), plus one when flags has bit 0x20.
pub fn total_size(
    flags: u32,
    base_size: &dyn Fn(u32) -> u16,
    part_size: &dyn Fn(u32) -> u16,
) -> u16 {
    let mut size = base_size(flags);
    size = size.wrapping_add(part_size(flags));
    if flags & 0x20 != 0 {
        size = size.wrapping_add(1);
    }
    size
}

/// 0x004b6000: notifies the global seam with the value, sets the inner
/// value seam, and when the value has bit 0x20, writes one byte (1) at
/// offset 0xc1 through the manager seam.
pub fn set_value_with_manager(value: u32, events: &mut Vec<(&'static str, u32)>) {
    events.push(("notify_global", value));
    events.push(("set_inner", value));
    if value & 0x20 != 0 {
        events.push(("manager_write_c1", 1));
    }
}

/// 0x004b6040: runs the own seam and the component seam with the same
/// arguments; when flags has bit 0x20, the manager seam writes the
/// byte at offset 0xc1 (size 1).
pub fn save_component(flags: u32, own_byte_c1: u8, events: &mut Vec<(&'static str, u32)>) {
    events.push(("save_self", flags));
    events.push(("save_component", flags));
    if flags & 0x20 != 0 {
        events.push(("manager_write_c1", own_byte_c1 as u32));
    }
}

/// 0x004b6080: emits the stream state, copies the member at offset
/// 0x84 to the stream, and when bit 5 of the stream flags word (at
/// stream offset 0x17) is set, writes the byte at offset 0xc1.
pub fn save_to_stream(stream_flags: u32, own_byte_c1: u8, events: &mut Vec<(&'static str, u32)>) {
    events.push(("emit_state", 0));
    events.push(("copy_member_84", 0));
    if (stream_flags >> 5) & 1 != 0 {
        events.push(("write_c1", own_byte_c1 as u32));
    }
}

/// 0x004b60c0: loads through the own seam and the component seam, then
/// when bit 5 of the stream flags word (at stream offset 0x17) is set,
/// reads one byte into the field at offset 0xc1 through the read seam.
pub fn load_from_stream(stream_flags: u32, read_byte: u8, byte_c1: &mut u8, events: &mut Vec<&'static str>) {
    events.push("load_self");
    events.push("load_component");
    let flags = stream_flags >> 5;
    if (flags as u8) & 1 != 0 {
        *byte_c1 = read_byte;
        events.push("read_c1");
    }
}

/// 0x004a1ac0: normalizes both percentages (values above 1.0 are
/// divided by 100, through double precision), returns when the owner
/// is absent or either result falls outside [0, 1], then walks the
/// owner's item chain: the walk breaks at an empty item, and each
/// item whose check seam passes contributes its token (through the
/// token seam with argument 0) to the add-unique callee (event log;
/// that callee is the 0x004a19b0 body drafted in this crate).
pub fn add_percent_items(
    a: f32,
    b: f32,
    owner_present: bool,
    items: &[Option<(bool, i32)>],
    added: &mut Vec<i32>,
) {
    let first = if a > 1.0 { ((a as f64) / 100.0) as f32 } else { a };
    let second = if b > 1.0 { ((b as f64) / 100.0) as f32 } else { b };
    if !owner_present || first < 0.0 || first > 1.0 || second < 0.0 || second > 1.0 {
        return;
    }
    for item in items {
        match item {
            None => break,
            Some((check, token)) => {
                if *check {
                    added.push(*token);
                }
            }
        }
    }
}

/// 0x004a1cd0: a zero value returns false; a value already in the key
/// chain is not re-added; otherwise the add seam runs. Returns true.
pub fn add_unique_key(keys: &[i32], value: i32, events: &mut Vec<i32>) -> bool {
    if value == 0 {
        return false;
    }
    if !keys.contains(&value) {
        events.push(value);
    }
    true
}

/// One node of the region list cleared by the region body.
pub struct RegionNode {
    pub region: Option<u32>,
    pub next: Option<usize>,
}

/// Owner of the region list head.
pub struct RegionOwner {
    pub head: usize,
    pub mark_owned: bool,
    pub released_nodes: Vec<usize>,
    pub freed_nodes: Vec<usize>,
    pub marked_regions: Vec<u32>,
}

/// 0x004a1ff0: clears the region list with the same unlink pattern as
/// the list drain: the successor node is released and freed, and the
/// head's region is marked deleted when the owner flag is set.
pub fn clear_region_list(nodes: &mut [RegionNode], owner: &mut RegionOwner) {
    let head = owner.head;
    loop {
        let region = nodes[head].region;
        let region = match region {
            Some(r) => r,
            None => break,
        };
        let next = nodes[head].next;
        match next {
            Some(n) => {
                nodes[head].next = nodes[n].next;
                nodes[head].region = nodes[n].region;
                nodes[n].next = None;
                owner.released_nodes.push(n);
                owner.freed_nodes.push(n);
            }
            None => {
                nodes[head].region = None;
            }
        }
        if owner.mark_owned {
            owner.marked_regions.push(region);
        }
    }
}
