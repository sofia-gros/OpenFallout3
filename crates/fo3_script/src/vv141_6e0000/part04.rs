//! Part 04: rows 006f96a0 .. 006fdb60 in address order.

// 0x006f96a0: fetch value index 0 through the values table of the host
// (this part sits at host offset 0x40) and store it into the process
// bound with flag 0x400 when both exist. This function returns nothing
// in canon; the stored value is the observable result.
pub fn store_value_zero(
    get: &mut dyn FnMut(i32) -> u32,
    bound: Option<&mut crate::vv141_6e0000::part03::StoredValueU>,
) {
    let value = get(0);
    if let Some(b) = bound {
        b.value = value;
        b.flags |= 0x400;
    }
}

// 0x006f96d0: fetch value index 0x39 through the receiver table of the
// parent (this part sits at parent offset 0x40) and store it into the
// linked value with flag 0x800 when both exist.
pub fn store_value_57(
    get: &mut dyn FnMut(i32) -> i32,
    linked: Option<&mut crate::vv141_6e0000::part03::StoredValueI>,
) {
    let result = get(0x39);
    if let Some(v) = linked {
        v.value = result;
        v.flags |= 0x800;
    }
}

// 0x006f9980: dispatch to the owner target: kind 1 calls the target
// with (index, 1), kind 2 marks the record active, and the value call
// with (index, event value) always runs when a target exists.
pub struct TargetRecord {
    pub active: u8,
}
pub fn dispatch_target_event(
    has_target: bool,
    kind: i32,
    index: i32,
    value: f32,
    kind_call: &mut dyn FnMut(i32, i32),
    records: &mut [TargetRecord],
    value_call: &mut dyn FnMut(i32, f32),
) {
    if has_target {
        if kind == 1 {
            kind_call(index, 1);
        }
        if kind == 2 {
            records[index as usize].active = 1;
        }
        value_call(index, value);
    }
}

// 0x006f9ac0: run the query call with both arguments, then the mark
// call through virtual slot 18 with 0x80000000.
pub fn query_and_mark(
    query: &mut dyn FnMut(usize, usize),
    first: usize,
    second: usize,
    mark: &mut dyn FnMut(u32),
) {
    query(first, second);
    mark(0x8000_0000);
}

// 0x006f9c70: availability. The byte flag at 0xf8 forces false. A value
// at index 0x14 above the measured global 10.0 makes it false; else a
// form with flag bit 12 set and byte-flag bit 0 clear also makes it
// false.
pub fn actor_available(
    blocked_byte: bool,
    value_at: &mut dyn FnMut(i32) -> f32,
    form: Option<(u32, u8)>,
) -> bool {
    let mut result = true;
    if blocked_byte {
        return false;
    }
    if value_at(0x14) > 10.0 {
        result = false;
    } else if let Some((flags, byte_flags)) = form {
        if ((flags >> 12) as u8 & 1) != 0 && byte_flags & 1 == 0 {
            result = false;
        }
    }
    result
}

// 0x006f9d30: compound availability. The first object check (through
// the pointer at -0x70, offset 0x30) returns true at once. Then the
// slot-135 check branches: when true, the linked flag (through the
// pointer at +0x60, offset 0x2c, flag word at +0x40 shifted right
// 0x1c) decides, falling back to the embedded check when no link
// exists and to false when the link target is missing. When false,
// the same linked flag is computed as a condition (no link falls
// back to the embedded check, a missing target means false), true
// returns true, and the slot-104 check with 0 is the final result.
pub enum LinkedFlag {
    Absent,
    Missing,
    Present(bool),
}
pub fn compound_available(
    first_check: &mut dyn FnMut() -> bool,
    slot135: &mut dyn FnMut() -> bool,
    linked_flag: &mut dyn FnMut() -> LinkedFlag,
    embedded_check: &mut dyn FnMut() -> bool,
    slot104: &mut dyn FnMut(i32) -> bool,
) -> bool {
    if first_check() {
        return true;
    }
    let r = slot135();
    if r {
        match linked_flag() {
            LinkedFlag::Present(b) => return b,
            LinkedFlag::Missing => return false,
            LinkedFlag::Absent => return embedded_check(),
        }
    }
    let cond = match linked_flag() {
        LinkedFlag::Present(b) => b,
        LinkedFlag::Missing => false,
        LinkedFlag::Absent => embedded_check(),
    };
    if cond {
        return true;
    }
    slot104(0)
}

// 0x006f9dc0: adjusted value: start from the base field; when not
// skipped, virtual slot 0x40 and the parent predicate both hold, add
// the bonus field and run the conversion.
pub fn adjusted_value(
    base_value: f32,
    bonus: f32,
    skip: bool,
    gate: &mut dyn FnMut() -> bool,
    parent_ok: &mut dyn FnMut() -> bool,
    convert: &mut dyn FnMut(f32) -> f32,
) -> f32 {
    let mut value = base_value;
    if !skip && gate() && parent_ok() {
        value += bonus;
        value = convert(value);
    }
    value
}

// 0x006f9ec0: provider value: when the source exists and its value
// field is non-null, the source conversion with the provider runs;
// otherwise the provider table getter runs.
pub fn provider_value(
    source: Option<usize>,
    source_has_value: bool,
    source_convert: &mut dyn FnMut(usize) -> f32,
    provider_get: &mut dyn FnMut() -> f32,
) -> f32 {
    if let Some(s) = source {
        if source_has_value {
            return source_convert(s);
        }
    }
    provider_get()
}

// 0x006f9f50: when the process and its active field both exist, the
// process call with the embedded sub-object runs; otherwise the sub
// getter runs.
pub fn process_or_sub_value(
    process: Option<usize>,
    process_active: bool,
    process_call: &mut dyn FnMut(usize) -> i32,
    sub_get: &mut dyn FnMut() -> i32,
) -> i32 {
    if let Some(p) = process {
        if process_active {
            return process_call(p);
        }
    }
    sub_get()
}

// 0x006f9f80: positive-value code. When the actor exists and its field
// at 0x2c is non-zero, the actor query with the values decides;
// otherwise the values table getter decides. Positive yields 1.
pub fn positive_value_code(
    actor: Option<usize>,
    actor_field_nonzero: bool,
    actor_query: &mut dyn FnMut(usize) -> f32,
    values_get: &mut dyn FnMut() -> f32,
) -> i32 {
    if let Some(a) = actor {
        if actor_field_nonzero {
            if actor_query(a) > 0.0 {
                return 1;
            }
            return 0;
        }
    }
    if values_get() > 0.0 {
        return 1;
    }
    0
}

// 0x006fa130: dispatch the part: the target call when the target and
// its valid field both exist, else the part fallback.
pub fn dispatch_part(
    target: Option<usize>,
    target_valid: bool,
    target_call: &mut dyn FnMut(usize),
    fallback: &mut dyn FnMut(),
) {
    match target {
        Some(t) if target_valid => target_call(t),
        _ => fallback(),
    }
}

// 0x006fa500: package permission: a trespass package passes at once;
// otherwise the actor must be active with a package of type 1.
pub fn package_allowed(
    is_trespass: bool,
    is_active: &mut dyn FnMut() -> bool,
    package_type: &mut dyn FnMut() -> u8,
) -> bool {
    if !is_trespass {
        if !is_active() || package_type() != 1 {
            return false;
        }
    }
    true
}

// 0x006fa640: release the shared block: when the block exists and the
// atomic decrement returns zero, free the block through the heap seam.
pub fn release_block(
    block: Option<usize>,
    decrement: &mut dyn FnMut(usize) -> i32,
    free: &mut dyn FnMut(usize),
) {
    if let Some(old) = block {
        if decrement(old) == 0 {
            free(old);
        }
    }
}

// 0x006fa670: the process virtual slot 8 value (0 without a process),
// masked with 0x30 and returned as a boolean.
pub fn proc_value_masked(
    process: Option<usize>,
    get_value: &mut dyn FnMut(usize) -> i32,
) -> bool {
    let value = match process {
        Some(p) => get_value(p),
        None => 0,
    };
    value & 0x30 != 0
}

// 0x006fa970: value within context: the raw value comes from the
// context conversion when a context with an available field exists,
// else from the cache getter; it is truncated to int and converted;
// the result is false only when a context exists whose current value
// is below the converted one.
pub fn value_within_context(
    context: Option<usize>,
    context_available: bool,
    context_convert: &mut dyn FnMut(usize) -> f32,
    cache_value: &mut dyn FnMut() -> f32,
    convert_int: &mut dyn FnMut(i32) -> f32,
    context_current: &mut dyn FnMut(usize) -> f32,
) -> bool {
    let mut result = true;
    let raw = match context {
        Some(c) if context_available => context_convert(c),
        _ => cache_value(),
    };
    let converted = convert_int(raw as i32);
    if let Some(c) = context {
        if context_current(c) < converted {
            result = false;
        }
    }
    result
}

// 0x006faa90: walk the node list from the embedded head: free each
// node item while nodes remain, stopping at the first null item; the
// list clear call runs afterwards regardless.
pub struct ListNode {
    pub item: Option<usize>,
    pub next: Option<usize>,
}
pub fn free_list_items(
    nodes: &[ListNode],
    head: usize,
    free: &mut dyn FnMut(usize),
    clear_list: &mut dyn FnMut(),
) {
    let mut current = Some(head);
    while let Some(n) = current {
        match nodes[n].item {
            Some(item) => free(item),
            None => break,
        }
        current = nodes[n].next;
    }
    clear_list();
}

// 0x006faad0: floor of the second argument as a float: widen to
// float, truncate toward zero to int and back, subtract 1 in double
// when the fractional part is negative, and return the result as int.
// The first and third arguments are unused in canon.
pub fn floor_float(b: i32) -> i32 {
    let f = b as f32;
    let g = (f as i32) as f32;
    let r = if f - g >= 0.0 { g as f64 } else { g as f64 - 1.0 };
    r as i32
}

// 0x006fac20: apply a value change. Index 0x16 with a negative delta
// is blocked by the guard; a set bit 8 of the per-index flag word
// blocks all. The delta is replaced by the floor adjustment, the old
// value is read when the presence query holds, the change is applied
// with mode 2, index 0x10 with a negative delta triggers the side
// call, the changed mark 0x800000 is set, the process is notified when
// present, and the final notification carries the old value, the
// delta as float and the attacker owner presence.
pub fn apply_value_change(
    av: i32,
    delta_in: i32,
    attacker: Option<usize>,
    guard: &mut dyn FnMut() -> bool,
    index_flags: &mut dyn FnMut(i32) -> u32,
    floor_adjust: &mut dyn FnMut(i32, i32, Option<usize>) -> i32,
    value_present: &mut dyn FnMut(i32) -> bool,
    read_value: &mut dyn FnMut(i32) -> f32,
    apply_change: &mut dyn FnMut(i32, i32, i32),
    side_call: &mut dyn FnMut(Option<usize>, f32),
    mark_changed: &mut dyn FnMut(u32),
    process: Option<usize>,
    process_notify: &mut dyn FnMut(usize, i32),
    notify: &mut dyn FnMut(i32, f32, f32, bool),
) {
    if av == 0x16 && delta_in < 0 && !guard() {
        return;
    }
    if ((index_flags(av) >> 8) as u8) & 1 != 0 {
        return;
    }
    let delta = floor_adjust(av, delta_in, attacker);
    let old_value = if value_present(av) { read_value(av) } else { 0.0 };
    apply_change(av, delta, 2);
    if av == 0x10 && delta < 0 {
        side_call(attacker, delta as f32);
    }
    mark_changed(0x800000);
    if let Some(p) = process {
        process_notify(p, av);
    }
    notify(av, old_value, delta as f32, attacker.is_some());
}

// 0x006fb0c0: true when the height ratio of the point z reaches the
// threshold.
pub fn height_at_least(
    z: f32,
    mode: i32,
    threshold: f32,
    ratio: &mut dyn FnMut(f32, i32) -> f32,
) -> bool {
    if ratio(z, mode) >= threshold {
        return true;
    }
    false
}

// 0x006fbe50: apply a speed-scaled delta at index 0x16. The multiplier
// comes from the process conversion when a process with a non-zero
// field at 0x2c exists, else from the speed getter; the delta is the
// converted multiplier times the amount. After applying, a crossing
// from negative to non-negative re-reads the base value and applies
// 1 - base when the base is negative.
pub fn apply_speed_scaled_delta(
    amount: f32,
    process: Option<usize>,
    process_field_nonzero: bool,
    process_convert: &mut dyn FnMut(usize) -> f32,
    speed_value: &mut dyn FnMut() -> f32,
    convert: &mut dyn FnMut(f32) -> f32,
    get_value: &mut dyn FnMut(i32) -> f32,
    apply_delta: &mut dyn FnMut(i32, f32),
    get_base: &mut dyn FnMut(i32) -> f32,
) {
    let mult = match process {
        Some(p) if process_field_nonzero => process_convert(p),
        _ => speed_value(),
    };
    let delta = convert(mult) * amount;
    let before = get_value(0x16);
    apply_delta(0x16, delta);
    let after = before + delta;
    if before < 0.0 && after >= 0.0 {
        let base = get_base(0x16);
        if base < 0.0 {
            apply_delta(0x16, 1.0 - base);
        }
    }
}

// 0x006fdb60: store the parameter at offset 0x100, then run the
// shared update call.
pub fn set_field_and_update(field: &mut u32, param: u32, update: &mut dyn FnMut()) {
    *field = param;
    update();
}
