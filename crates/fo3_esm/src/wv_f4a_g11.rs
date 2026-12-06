//! Tenth group of the 004a0000 block: the two seam-pair shapes and
//! the cast-and-compare family.

/// Shape A: the own seam runs, then the component seam, both with the
/// same argument.
pub fn seam_pair(arg: u32, events: &mut Vec<(&'static str, u32)>) {
    events.push(("self", arg));
    events.push(("component", arg));
}

/// Shape B: the global notify seam runs, then the inner set seam, both
/// with the same value.
pub fn notify_pair(value: u32, events: &mut Vec<(&'static str, u32)>) {
    events.push(("notify_global", value));
    events.push(("set_inner", value));
}

/// 0x004aa410: seam pair A.
pub fn pair_a_4410(arg: u32, e: &mut Vec<(&'static str, u32)>) { seam_pair(arg, e); }
/// 0x004b0bf0: seam pair A.
pub fn pair_a_0bf0(arg: u32, e: &mut Vec<(&'static str, u32)>) { seam_pair(arg, e); }
/// 0x004b0c10: seam pair A.
pub fn pair_a_0c10(arg: u32, e: &mut Vec<(&'static str, u32)>) { seam_pair(arg, e); }
/// 0x004b4ff0: seam pair A.
pub fn pair_a_4ff0(arg: u32, e: &mut Vec<(&'static str, u32)>) { seam_pair(arg, e); }
/// 0x004b6720: seam pair A.
pub fn pair_a_6720(arg: u32, e: &mut Vec<(&'static str, u32)>) { seam_pair(arg, e); }
/// 0x004b9e10: seam pair A.
pub fn pair_a_9e10(arg: u32, e: &mut Vec<(&'static str, u32)>) { seam_pair(arg, e); }
/// 0x004b9e30: seam pair A.
pub fn pair_a_9e30(arg: u32, e: &mut Vec<(&'static str, u32)>) { seam_pair(arg, e); }
/// 0x004bc830: seam pair A.
pub fn pair_a_c830(arg: u32, e: &mut Vec<(&'static str, u32)>) { seam_pair(arg, e); }
/// 0x004bc850: seam pair A.
pub fn pair_a_c850(arg: u32, e: &mut Vec<(&'static str, u32)>) { seam_pair(arg, e); }
/// 0x004aa3a0: seam pair B.
pub fn pair_b_a3a0(v: u32, e: &mut Vec<(&'static str, u32)>) { notify_pair(v, e); }
/// 0x004b0ba0: seam pair B.
pub fn pair_b_0ba0(v: u32, e: &mut Vec<(&'static str, u32)>) { notify_pair(v, e); }
/// 0x004b6700: seam pair B.
pub fn pair_b_6700(v: u32, e: &mut Vec<(&'static str, u32)>) { notify_pair(v, e); }
/// 0x004b9dc0: seam pair B.
pub fn pair_b_9dc0(v: u32, e: &mut Vec<(&'static str, u32)>) { notify_pair(v, e); }
/// 0x004bc7e0: seam pair B.
pub fn pair_b_c7e0(v: u32, e: &mut Vec<(&'static str, u32)>) { notify_pair(v, e); }

/// 0x004a37e0: addon-node compare: unresolved cast, the base check,
/// field 0x50, field 0x54, or the 4 data bytes at 0x58 differing
/// returns true; otherwise false.
pub fn compare_addon(
    cast_ok: bool,
    check: &dyn Fn() -> bool,
    own50: i32,
    other50: i32,
    own54: i32,
    other54: i32,
    own58: [u8; 4],
    other58: [u8; 4],
) -> bool {
    if !cast_ok {
        return true;
    }
    if check() {
        return true;
    }
    if own50 != other50 {
        return true;
    }
    if own54 != other54 {
        return true;
    }
    if own58 != other58 {
        return true;
    }
    false
}

/// 0x004a4060: unresolved cast returns 1; the inner compare body
/// (the 0x004b9d50 body drafted in this crate, as a seam result)
/// returning non-zero returns 1; field 0xa8 differing returns 1;
/// otherwise the result is field 0xac inequality.
pub fn compare_a4060(
    cast_ok: bool,
    inner_compare: &dyn Fn() -> u8,
    own_a8: i32,
    other_a8: i32,
    own_ac: i32,
    other_ac: i32,
) -> u8 {
    if !cast_ok {
        return 1;
    }
    if inner_compare() != 0 {
        return 1;
    }
    if own_a8 != other_a8 {
        return 1;
    }
    (own_ac != other_ac) as u8
}

/// 0x004a5a30: movable-static compare: unresolved cast, the base
/// check (run on the other object's field at 0x14), the byte at this
/// 0x54 vs the other's 0x68, or the field at this 0x50 vs the other's
/// 0x64 differing returns true; otherwise false.
pub fn compare_movable(
    cast_ok: bool,
    check: &dyn Fn() -> bool,
    own54: u8,
    other68: u8,
    own50: i32,
    other64: i32,
) -> bool {
    if !cast_ok {
        return true;
    }
    if check() {
        return true;
    }
    if own54 != other68 {
        return true;
    }
    if own50 != other64 {
        return true;
    }
    false
}

/// 0x004addb0: furniture compare: unresolved cast or the base check
/// returns true; otherwise field 0x84 inequality decides.
pub fn compare_furniture(
    cast_ok: bool,
    check: &dyn Fn() -> bool,
    own84: i32,
    other84: i32,
) -> bool {
    if !cast_ok {
        return true;
    }
    if check() {
        return true;
    }
    own84 != other84
}

/// 0x004b39c0: activator compare: unresolved cast returns true; then,
/// in order, field 0x74, field 0x78, the virtual value seam pair,
/// and field 0x80 differing returns true; the base check runs last;
/// otherwise false.
pub fn compare_activator(
    cast_ok: bool,
    own74: i32,
    other74: i32,
    own78: i32,
    other78: i32,
    own_virtual: i32,
    other_virtual: i32,
    own80: i32,
    other80: i32,
    check: &dyn Fn() -> bool,
) -> bool {
    if !cast_ok {
        return true;
    }
    if own74 != other74 {
        return true;
    }
    if own78 != other78 {
        return true;
    }
    if own_virtual != other_virtual {
        return true;
    }
    if own80 != other80 {
        return true;
    }
    if check() {
        return true;
    }
    false
}

/// 0x004b4590: armor compare: unresolved cast, the base check, or
/// the data block at offset 0x178 differing returns true.
pub fn compare_block178(
    cast_ok: bool,
    check: &dyn Fn() -> bool,
    own_block: &[u8],
    other_block: &[u8],
) -> bool {
    if !cast_ok {
        return true;
    }
    if check() {
        return true;
    }
    own_block != other_block
}

/// 0x004b4ea0: armor compare variant: unresolved cast or the base
/// check returns true; otherwise the 4 bytes at offset 0x178 decide.
pub fn compare_word178(
    cast_ok: bool,
    check: &dyn Fn() -> bool,
    own_word: [u8; 4],
    other_word: [u8; 4],
) -> bool {
    if !cast_ok {
        return true;
    }
    if check() {
        return true;
    }
    own_word != other_word
}

/// 0x004bf9d0: encounter-zone compare: unresolved cast, the base
/// check, or the 8 data bytes differing returns true.
pub fn compare_zone(
    cast_ok: bool,
    check: &dyn Fn() -> bool,
    own_data: [u8; 8],
    other_data: [u8; 8],
) -> bool {
    if !cast_ok {
        return true;
    }
    if check() {
        return true;
    }
    own_data != other_data
}

/// 0x004b7450: container compare: unresolved cast, the base check,
/// the byte at 0x94, or fields 0x8c and 0x90 (in that order)
/// differing returns true; otherwise false.
pub fn compare_container(
    cast_ok: bool,
    check: &dyn Fn() -> bool,
    own94: u8,
    other94: u8,
    own8c: i32,
    other8c: i32,
    own90: i32,
    other90: i32,
) -> bool {
    if !cast_ok {
        return true;
    }
    if check() {
        return true;
    }
    if own94 != other94 {
        return true;
    }
    if own8c != other8c {
        return true;
    }
    if own90 != other90 {
        return true;
    }
    false
}

/// One node of the other door list for the door compare.
pub struct DoorNode {
    pub empty: bool,
    pub contained: bool,
}

/// 0x004b81d0: door compare: unresolved cast, the base check, fields
/// 0x78/0x7c/0x80, the byte at 0x84, or the list counts differing
/// returns true; then the other list is walked: an empty node stops
/// the walk, a node the contains seam rejects returns true; the end
/// of the walk returns false.
pub fn compare_door(
    cast_ok: bool,
    check: &dyn Fn() -> bool,
    fields_differ: [bool; 4],
    own_count: i32,
    other_count: i32,
    other_nodes: &[DoorNode],
) -> bool {
    if !cast_ok {
        return true;
    }
    if check() {
        return true;
    }
    if fields_differ.iter().any(|d| *d) {
        return true;
    }
    if own_count != other_count {
        return true;
    }
    for node in other_nodes {
        if node.empty {
            break;
        }
        if !node.contained {
            return true;
        }
    }
    false
}
