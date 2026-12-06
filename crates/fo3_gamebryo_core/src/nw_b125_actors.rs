//! Actor-side seam getters, list searches and state transitions.
//! External partners (inner objects, tables, virtual calls) arrive as
//! named seam arguments or closures, evaluated in canon order.

/// Inner pointer present: return its target value, else 0.
pub fn inner_target_or_zero(inner: Option<i32>) -> i32 { inner.unwrap_or(0) }

/// Context present: return its boolean, else false (0).
pub fn context_get_or_false(context: Option<bool>) -> bool { context.unwrap_or(false) }

/// Inner present: return its table value, else 1.0.
pub fn inner_value_or_one(inner: Option<f32>) -> f32 { inner.unwrap_or(1.0) }

/// Two-level presence check: outer and inner must both exist, then
/// the inner flag (nonzero modelled as Some) decides.
pub fn nested_flag(outer: Option<Option<i32>>) -> bool {
    match outer {
        Some(Some(v)) => v != 0,
        _ => false,
    }
}

/// Payload size plus four.
pub fn payload_plus4(payload: u32) -> u32 { payload + 4 }

/// Typed lookup: a missing object or a failed kind check yields None.
pub fn typed_or_null(object: Option<i32>, is_kind: bool) -> Option<i32> {
    let object = object?;
    if is_kind { Some(object) } else { None }
}

#[derive(Clone, Copy, Debug)]
pub struct ListNode {
    pub key: i32,
    pub item: i32,
}

/// Walk the list in order while no result yet; the first node whose
/// item key matches returns its item, else 0. Requires a key and a
/// nonempty list head (seam booleans).
pub fn find_in_list(nodes: &[ListNode], has_key_and_head: bool, key: i32) -> i32 {
    let mut result = 0;
    if has_key_and_head {
        for n in nodes {
            if result != 0 {
                break;
            }
            if n.key == key {
                result = n.item;
            }
        }
    }
    result
}

/// Membership scan: stops at list end, at a null payload, or on match.
pub fn key_in_list(nodes: &[ListNode], has_head: bool, key: u32) -> bool {
    let mut found = false;
    if has_head {
        for n in nodes {
            if found {
                break;
            }
            if n.key as u32 == key {
                found = true;
            }
        }
    }
    found
}

/// Cached actor value: a nonnegative cache returns at once. Otherwise
/// base starts at 0, a base query (seam) may replace it, and the cache
/// becomes base + method6 + method4 + method5, in that order.
pub fn compute_cached(
    cached: f32,
    base_query: impl Fn(i32, &mut bool) -> f32,
    method: impl Fn(i32, i32) -> f32,
) -> f32 {
    if cached >= 0.0 {
        return cached;
    }
    let mut base = 0.0f32;
    let mut has = false;
    let candidate = base_query(0x12, &mut has);
    if has {
        base = candidate;
    }
    base + method(6, 0x12) + method(4, 0x12) + method(5, 0x12)
}

/// Floor a float to an int: truncate, then subtract one when a
/// negative fractional remainder remains.
pub fn floor_f32_to_int(value: f32) -> i32 {
    let integral = value as i32 as f32;
    let result = if !(value - integral >= 0.0) { integral - 1.0 } else { integral };
    result as i32
}

#[derive(Clone, Debug)]
pub struct ProcState {
    pub state: i32,
    pub value: f32,
    pub reset_value: i32,
}

/// States 6 and 5 return at once. Otherwise state becomes 3 when the
/// flag is set, else 1; the reset value is zeroed; a value of at
/// least 1.0 is zeroed.
pub fn set_proc_state(s: &mut ProcState, flag: u8) {
    if s.state == 6 || s.state == 5 {
        return;
    }
    s.state = if flag != 0 { 3 } else { 1 };
    s.reset_value = 0;
    if s.value >= 1.0 {
        s.value = 0.0;
    }
}

#[derive(Clone, Debug)]
pub struct StartState {
    pub state: i32,
    pub value: i32,
    pub context: Option<i32>,
}

/// Unless the prior state is 6 or 5: state becomes 4 when the flag
/// is set, else 2; a present next pointer becomes the context; a
/// nonpositive value becomes 1.
pub fn start_state(s: &mut StartState, next: Option<i32>, flag: u8) {
    let prior = s.state;
    if prior != 6 && prior != 5 {
        s.state = if flag != 0 { 4 } else { 2 };
        if let Some(current) = next {
            s.context = Some(current);
        }
        if s.value <= 0 {
            s.value = 1;
        }
    }
}

#[derive(Clone, Debug)]
pub struct EqHolder {
    pub value: i32,
}

/// Clear the stored value only when it equals the argument.
pub fn clear_if_equal(h: &mut EqHolder, value: i32) {
    if h.value == value {
        h.value = 0;
    }
}

/// Create the child (seam constructor) only when none exists yet.
pub fn create_child_once(child: &mut Option<(i32, i32)>, a: i32, b: i32, mut make: impl FnMut() -> (i32, i32)) {
    if child.is_none() {
        let _ = (a, b);
        *child = Some(make());
    }
}

/// Clamp an index against a source-provided count (seam): when a
/// source exists and index reaches the count, index becomes count-1.
pub fn clamp_index(index: &mut i32, count: Option<i32>) {
    if let Some(count) = count {
        if *index >= count {
            *index = count - 1;
        }
    }
}

/// Entry lookup (seam): a missing entry yields false; otherwise the
/// normal or alternate field is read depending on the flag.
pub fn query_entry(entry: Option<(bool, bool)>, alternate: bool) -> bool {
    let mut value = false;
    if let Some((normal, alt)) = entry {
        if !alternate {
            value = normal;
        } else {
            value = alt;
        }
    }
    value
}

/// Speed: zero while overencumbered (seam), else the current value
/// for slot 21 scaled by 0.01 and by setting 7 (seam).
pub fn actor_speed(overencumbered: bool, current: impl Fn(i32) -> f32, setting: impl Fn(i32) -> f32) -> f32 {
    let mut speed = 0.0f32;
    if !overencumbered {
        speed = current(21) * 0.01 * setting(7);
    }
    speed
}

/// Disabled check (seam) gates a scaled product: setting 3 times
/// (value at 0x15 times 0.01, computed in double precision).
pub fn gated_scaled_value(disabled: bool, get_val: impl Fn(i32) -> f32, setting: impl Fn(i32) -> f32) -> f32 {
    let mut res = 0.0f32;
    if !disabled {
        let val = get_val(0x15) as f64 * 0.01;
        res = (setting(3) as f64 * val) as f32;
    }
    res
}

/// Default value (seam constant) replaced by the marker field when a
/// marker is found (seam).
pub fn marker_value(default_value: f32, marker: Option<f32>) -> f32 {
    let mut value = default_value;
    if let Some(m) = marker {
        value = m;
    }
    value
}

/// Action gate: locked, dead, a blocked reference (seam), or a
/// blocking process (seam) each make it false; otherwise true.
pub fn can_act(locked: bool, dead: bool, reference_blocked: bool, process_blocked: bool) -> bool {
    if locked || dead || reference_blocked || process_blocked {
        return false;
    }
    true
}

/// Delegate a character query to the inner partner (seam closure).
pub fn delegate_query(inner: impl Fn(&u8) -> i32, arg: u8) -> i32 { inner(&arg) }
