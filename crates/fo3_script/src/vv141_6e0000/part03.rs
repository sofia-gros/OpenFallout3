//! Part 03: rows 006f7ba0 .. 006f9680 in address order.

// 0x006f7ba0: with a child, the result is bit 28 of the child data
// flags (read as a 64-bit shift in canon) when data exists, else
// false; without a child, the embedded extra predicate decides.
pub fn child_flag_or_extra(
    child_data_flags: Option<u32>,
    has_child: bool,
    extra_check: &mut dyn FnMut() -> bool,
) -> bool {
    if has_child {
        if let Some(flags) = child_data_flags {
            return ((flags as u64) >> 28) & 1 != 0;
        }
        return false;
    }
    extra_check()
}

// 0x006f7c30: reset the owned object through virtual slots 88 (pair,
// with 0, 0) and 90 (single, with 0), in that order.
pub fn reset_owned_object(
    has_object: bool,
    set_pair: &mut dyn FnMut(i32, i32),
    set_single: &mut dyn FnMut(i32),
) {
    if has_object {
        set_pair(0, 0);
        set_single(0);
    }
}

// 0x006f7c60: query the owned object through virtual slot 81, passing
// the owner; 0 without an object.
pub fn query_owned_object(
    has_object: bool,
    query: &mut dyn FnMut() -> u32,
) -> u32 {
    if has_object {
        return query();
    }
    0
}

// 0x006f7d90: show a dialog token for the object. The local token
// starts at (-1, 0, 0); the inner call result feeds either the player
// branch (dialog lookup with kind 0x121 into a scratch token, copied
// into the local token, then validated and reset with 0 when invalid)
// or the other branch call with (scratch, result, 0, 0x102, true).
// The scratch token contents are produced by the seams, mirroring the
// canon out-parameter use.
#[derive(Clone, Copy, Default)]
pub struct DialogToken {
    pub a: i32,
    pub b: i8,
    pub c: i32,
}
pub fn show_dialog_token(
    has_object: bool,
    inner_call: &mut dyn FnMut() -> usize,
    is_player: bool,
    dialog_lookup: &mut dyn FnMut(usize) -> DialogToken,
    token_valid: &mut dyn FnMut(&DialogToken) -> bool,
    token_reset: &mut dyn FnMut(&DialogToken, i32),
    show_other: &mut dyn FnMut(usize, i32, i32, bool),
) {
    if has_object {
        let mut token = DialogToken { a: -1, b: 0, c: 0 };
        let result = inner_call();
        if is_player {
            let found = dialog_lookup(result);
            token.a = found.a;
            token.b = found.b;
            token.c = found.c;
            if !token_valid(&token) {
                token_reset(&token, 0);
            }
        } else {
            show_other(result, 0, 0x102, true);
        }
    }
}

// 0x006f7e40: choose the position slot. Without the byte flag, or when
// the value getter equals the measured double sentinel
// -3.4028234663852886e38, the own position is returned (slot index
// None). Otherwise a global counter advances modulo 5, the position
// is copied into that ring slot, and when the linked object flag bit
// 1 is set the slot z is clamped: the limit is the getter minus the
// double 5.0 (narrowed to float), the delta is the height times the
// double 0.75 (kept in float after the canon store), the sum is the
// slot z plus the delta in double, and the stored z is the sum
// narrowed when the limit exceeds the sum, else the limit.
#[derive(Clone, Copy, Default)]
pub struct Position {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
pub const SENTINEL: f64 = -3.4028234663852886e38;
pub fn position_slot(
    flag_byte: u8,
    value_getter: &mut dyn FnMut() -> f32,
    counter: &mut i32,
    ring: &mut [Position; 5],
    own: &Position,
    linked_flags: Option<u32>,
    height: &mut dyn FnMut() -> f32,
) -> Option<usize> {
    if flag_byte == 0 {
        return None;
    }
    if value_getter() as f64 == SENTINEL {
        return None;
    }
    *counter += 1;
    if *counter >= 5 {
        *counter = 0;
    }
    let index = *counter as usize;
    ring[index] = *own;
    if let Some(flags) = linked_flags {
        if flags & 2 != 0 {
            let limit = (value_getter() as f64 - 5.0) as f32;
            let delta = (height() as f64 * 0.75) as f32;
            let sum = ring[index].z as f64 + delta as f64;
            if limit as f64 > sum {
                ring[index].z = sum as f32;
            } else {
                ring[index].z = limit;
            }
        }
    }
    Some(index)
}

// 0x006f7f50: set or clear the mask in the flags word and return the
// new word in both branches.
pub fn set_flag_mask(flags: &mut u32, enabled: bool, mask: u32) -> u32 {
    if enabled {
        let result = *flags | mask;
        *flags = result;
        result
    } else {
        let result = *flags & !mask;
        *flags = result;
        result
    }
}

// 0x006f7f80: true when every mask bit is present in the flags word.
pub fn mask_fully_set(flags: u32, mask: u32) -> bool {
    if mask & !(flags & mask) != 0 {
        return false;
    }
    true
}

// 0x006f8050: call the inner object at offset 0x28.
pub fn forward_inner_call(call: &mut dyn FnMut()) {
    call()
}

// 0x006f8ba0: forward all arguments to the shared call, then clear
// the target flag byte when the owner flag byte is set.
pub fn forward_target_call(
    call: &mut dyn FnMut(),
    owner_flag: bool,
    target_flag: &mut bool,
) {
    call();
    if owner_flag {
        *target_flag = false;
    }
}

// 0x006f8cb0: return the receiver callback result (virtual slot 3 of
// the receiver table).
pub fn receiver_callback_value(callback: &mut dyn FnMut() -> u32) -> u32 {
    callback()
}

// 0x006f8de0: forward the point to the controller call.
pub fn forward_point(call: &mut dyn FnMut([f32; 3]), point: [f32; 3]) {
    call(point)
}

// 0x006f8ff0: membership test with canon operator precedence: the
// owner set is queried first; without a list the set result stands;
// otherwise the result is (has && !list_contains) || list_marked.
pub fn item_in_list_or_set(
    set_contains: &mut dyn FnMut() -> bool,
    list: Option<usize>,
    list_contains: &mut dyn FnMut(usize) -> bool,
    list_marked: &mut dyn FnMut(usize) -> bool,
) -> bool {
    let has = set_contains();
    let list = match list {
        Some(l) => l,
        None => return has,
    };
    if (has && !list_contains(list)) || list_marked(list) {
        return true;
    }
    false
}

// 0x006f9040: the flag call with 0x80000000 runs first; then the extra
// is fetched, created when missing and fetched again, and the value
// call runs on it when it exists.
pub fn set_extra_int(
    value: i32,
    flag_call: &mut dyn FnMut(u32),
    get_extra: &mut dyn FnMut() -> Option<usize>,
    create_extra: &mut dyn FnMut(),
    apply_value: &mut dyn FnMut(usize, i32),
) {
    flag_call(0x8000_0000);
    let mut x = get_extra();
    if x.is_none() {
        create_extra();
        x = get_extra();
        if x.is_none() {
            return;
        }
    }
    apply_value(x.expect("checked above"), value);
}

// 0x006f9080: query virtual slot 3 with index 0x19 on the object
// shifted by -4; store the value into the holder sub-object (offset
// 0x24) with flag 0x100 at offset 0x40 when both exist. The holder is
// read from the owner shifted by -0x40 (modelled as the seam input).
pub struct StoredValue {
    pub value: f32,
    pub flags: u32,
}
pub struct StoredValueU {
    pub value: u32,
    pub flags: u32,
}
pub struct StoredValueI {
    pub value: i32,
    pub flags: u32,
}
pub fn query_and_store_value(
    query: &mut dyn FnMut(u32) -> f32,
    sub: Option<&mut StoredValue>,
) -> f32 {
    let value = query(0x19);
    if let Some(s) = sub {
        s.value = value;
        s.flags |= 0x100;
    }
    value
}

// 0x006f9240: clear flag 0x20 on the child of the node found through
// the sub-object shifted by -0x3c; every level is null-checked and the
// child is re-read before the clear.
pub fn clear_child_flag(node_child: Option<&mut u32>, has_subobject: bool) {
    if has_subobject {
        if let Some(flags) = node_child {
            *flags &= !0x20u32;
        }
    }
}

// 0x006f9270: query the member table with index 47 and store the
// result into the model item with flag 32 when both exist.
pub fn query_and_store_47(
    query: &mut dyn FnMut(i32) -> f32,
    item: Option<&mut StoredValue>,
) -> f32 {
    let value = query(47);
    if let Some(i) = item {
        i.value = value;
        i.flags |= 32;
    }
    value
}

// 0x006f92b0: clear flag 0x40 on the form of the object found through
// the values pointer shifted by -0x3c; the form is re-read before the
// clear and the clear itself is null-guarded in canon.
pub fn clear_form_flag(form_flags: Option<&mut u32>, has_values: bool) {
    if has_values {
        if let Some(flags) = form_flags {
            *flags &= !0x40u32;
        }
    }
}

// 0x006f9320: critical-stage adjustment. A null owner returns. The
// effect flag 0x80 is cleared when an effect with data exists. For a
// negative delta with a negative current value at index 16, the
// adjusted sum (base-class value as float, plus modifier, base and
// current at index 16, plus the converted amount-plus-delta, added
// left to right in float) is negated when negative and applied with
// +1 at index 16.
pub fn apply_critical_adjust(
    has_owner: bool,
    effect_flags: Option<&mut u32>,
    delta: f32,
    amount: f32,
    current: &mut dyn FnMut(i32) -> f32,
    convert: &mut dyn FnMut(f32) -> f32,
    base_class_value: &mut dyn FnMut() -> i32,
    modifier: &mut dyn FnMut(i32) -> f32,
    base: &mut dyn FnMut(i32) -> f32,
    apply_delta: &mut dyn FnMut(i32, f32),
) {
    if !has_owner {
        return;
    }
    if let Some(flags) = effect_flags {
        *flags &= !0x80;
    }
    if delta < 0.0 {
        let cur = current(16);
        if cur < 0.0 {
            let mut adjusted = convert(amount + delta);
            adjusted = base_class_value() as f32 + modifier(16) + base(16) + cur + adjusted;
            if adjusted < 0.0 {
                adjusted = -adjusted;
                apply_delta(16, adjusted + 1.0);
            }
        }
    }
}

// 0x006f94f0: clear flag 0x800 on the actor reached through the holder
// (shifted -0x3c) and its reference; the actor is re-read before the
// clear.
pub fn clear_actor_flag(actor_flags: Option<&mut u32>, has_holder: bool) {
    if has_holder {
        if let Some(flags) = actor_flags {
            *flags &= !0x800u32;
        }
    }
}

// 0x006f9520: when an owner exists, the containing object (shifted by
// -0x9c) receives the call.
pub fn dispatch_owner_b3c0(owner_present: bool, call: &mut dyn FnMut()) {
    if owner_present {
        call();
    }
}

// 0x006f9560: when the component exists and its containing object is
// eligible, and the global player is active while the threshold check
// fails, show the message with the measured text path and the float
// 2.0. The check itself: a busy query forces false, else the player
// double value is compared against the value widened to a volatile
// double.
pub fn maybe_show_message(
    has_component: bool,
    eligible: &mut dyn FnMut() -> bool,
    player_active: &mut dyn FnMut() -> bool,
    busy: &mut dyn FnMut() -> bool,
    player_value: &mut dyn FnMut() -> f64,
    value: f32,
    show: &mut dyn FnMut(&str, f32),
) {
    if has_component {
        if eligible() {
            let active = player_active();
            let condition = if busy() {
                false
            } else {
                player_value() < value as f64
            };
            if active && !condition {
                show("Interface\\Icons\\Message Icons\\glow_message_vaultboy_surprised.dds", 2.0);
            }
        }
    }
}

// 0x006f9680: reset the four stand floats to -1.
pub fn reset_stand_values(values: &mut [f32; 4]) {
    let v = -1.0f32;
    values[0] = v;
    values[1] = v;
    values[2] = v;
    values[3] = v;
}
