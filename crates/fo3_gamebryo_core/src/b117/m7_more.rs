//! More canon bodies from the 007e block, batch 7.
use crate::b117::model::Bag;

/// VA 007eaa10: load list from a stream: base seam(stream); size = the
/// stream count seam; when size > 0, loop size times: read a 1-byte kind
/// and a 2-byte index (seams), resolve the item (seam); when an item
/// resolves: when a current item exists, push a new link holding it onto
/// the previous-link chain (modelled by the link seam); set current =
/// item. The current/previous fields are modelled in the bag at 0/4.
pub fn load_list_7eaa10(
    obj: &mut Bag,
    base: &mut dyn FnMut(),
    stream_count: &mut dyn FnMut() -> u32,
    read_kind_index: &mut dyn FnMut() -> (i8, u32),
    resolve_item: &mut dyn FnMut(i8, u32) -> u32,
    push_link: &mut dyn FnMut(u32, u32) -> u32,
) {
    base();
    let size = stream_count();
    if size > 0 {
        let mut count = size;
        loop {
            let (kind, index) = read_kind_index();
            let item = resolve_item(kind, index);
            if item != 0 {
                let current = obj.u32_at(0x00);
                if current != 0 {
                    let previous = obj.u32_at(0x04);
                    let node = push_link(current, previous);
                    obj.set_u32(0x04, node);
                }
                obj.set_u32(0x00, item);
            }
            count -= 1;
            if count == 0 { break; }
        }
    }
}

/// VA 007ee920: deselect/remove logic. When object == selected (0x10):
/// when index (0x34) < array count (0x24 in the embedded array at 0x1c,
/// modelled here as parameters), clear the current entry's extras (seam)
/// when present; then state (0x04) = 3, selected = 0, other (0x14) = 0,
/// field 0x18 = 0. Otherwise: remove every array entry equal to object
/// (seam remove-at with index fix-up: after a removal at i <= index,
/// index decreases and i is re-examined); then, when a selection remains
/// and the global disabled seam is false and the check seam(index) is
/// false, apply the selected value (seam).
pub fn deselect_or_remove_7ee920(
    obj: &mut Bag,
    object: u32,
    array: &mut Vec<u32>,
    clear_extras_of: &mut dyn FnMut(u32),
    remove_at: &mut dyn FnMut(&mut Vec<u32>, u32),
    global_disabled: &mut dyn FnMut() -> bool,
    check: &mut dyn FnMut(u32) -> bool,
    value_of: &mut dyn FnMut(u32) -> u32,
    apply: &mut dyn FnMut(u32),
) {
    let selected = obj.u32_at(0x10);
    if object == selected {
        let index = obj.u32_at(0x34);
        if (index as usize) < array.len() {
            let current = array[index as usize];
            if current != 0 { clear_extras_of(current); }
        }
        obj.set_u32(0x04, 3);
        obj.set_u32(0x10, 0);
        obj.set_u32(0x14, 0);
        obj.set_u32(0x18, 0);
    } else {
        let mut i: i64 = 0;
        while i < array.len() as i64 {
            if array[i as usize] == object {
                remove_at(array, i as u32);
                if obj.u32_at(0x34) >= i as u32 {
                    let idx = obj.u32_at(0x34);
                    obj.set_u32(0x34, idx.wrapping_sub(1));
                }
                i -= 1;
            }
            i += 1;
        }
        let selected = obj.u32_at(0x10);
        if selected != 0 && !global_disabled() && !check(obj.u32_at(0x34)) {
            let v = value_of(selected);
            apply(v);
        }
    }
}

/// VA 007f35e0 (partial): constructor. The seam-separated base and
/// allocation steps are unmodelled; the determined field stores are:
/// value float (0x80) = 0, 0x84 = 0, 0x88 = a, 0x8c = b, flags (0x00) |= 2
/// then |= 4 after the base-init seam call with 0x17, procedure byte
/// (0x78) = 0x14 after the location/target seams, 0x90 = -1, 0x94 = c,
/// 0x98 = 0. Seam call order preserved: set-mode seam(0x17), flags |= 4,
/// location build seams, target register seam, target set seams (0, ref,
/// 0x80).
pub fn init_combat_target_7f35e0(
    obj: &mut Bag,
    a: i32,
    b: i32,
    c: i32,
    ref_handle: u32,
    set_mode: &mut dyn FnMut(i32),
    build_location: &mut dyn FnMut(u32),
    register_target: &mut dyn FnMut(),
    target_set: &mut dyn FnMut(i32),
    target_set_ref: &mut dyn FnMut(u32),
    target_setup: &mut dyn FnMut(i32),
) {
    obj.set_f32(0x80, 0.0);
    obj.set_i32(0x84, 0);
    obj.set_i32(0x88, a);
    obj.set_i32(0x8c, b);
    set_mode(0x17);
    let f = obj.u32_at(0x00);
    obj.set_u32(0x00, f | 2);
    let f = obj.u32_at(0x00);
    obj.set_u32(0x00, f | 4);
    build_location(ref_handle);
    register_target();
    obj.set_u8(0x78, 0x14); // procedure
    target_set(0);
    target_set_ref(ref_handle);
    target_setup(0x80);
    obj.set_i32(0x90, -1);
    obj.set_i32(0x94, c);
    obj.set_i32(0x98, 0);
}
