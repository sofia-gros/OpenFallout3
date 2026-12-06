//! Value getters and publishers. Seams are closures / plain values; no invented constants.

// VA 0x006f74c0: list result first, then context geometry, then tail fallback (tail call is
// unconditional in the original; the caller supplies a valid tail seam).
pub fn geometry_fallback(
    list_result: Option<u64>,
    context_geometry: Option<u64>,
    tail_fallback: impl FnOnce() -> u64,
) -> u64 {
    if let Some(result) = list_result {
        return result;
    }
    if let Some(geometry) = context_geometry {
        return geometry;
    }
    tail_fallback()
}

// VA 0x006f4ce0: when a target exists, set the value and then refresh, in that order.
pub fn set_value_and_refresh(target_present: bool, value: u32, log: &mut Vec<String>) {
    if target_present {
        log.push(format!("set:{value}"));
        log.push("refresh".to_string());
    }
}

// VA 0x006f4db0: actor-value computation. Evaluation order preserved: base store read first,
// then the modifier lookup, then the branch chain. Flag bits are read from the per-value
// flag word seam. The fallback seam returns (produced, out_value).
pub fn actor_value_compute(
    av: i32,
    base: f32,
    found: bool,
    value: f32,
    flags: u32,
    is_a: bool,
    is_b: bool,
    fallback: impl FnOnce() -> (bool, f32),
) -> f32 {
    let mut result: f32 = 0.0;
    let mut base = base;
    let bit = |n: u32| ((flags >> n) & 1) != 0;
    if found && (av.wrapping_sub(0x20) as u32) > 0xd {
        result = value;
    } else if is_a && bit(12) {
        result = base;
    } else if !bit(11) && !is_b && !bit(7) {
        result = base;
    } else {
        if found && (av.wrapping_sub(0x20) as u32) <= 0xd {
            base = value;
        }
        let (produced, out) = fallback();
        if !produced {
            result = base;
        } else {
            result = out;
            if bit(6) || found {
                result += base;
            }
        }
    }
    result
}

// VA 0x006f5a50: read the value, then publish it into the node state (value store first,
// then the 0x1000 flag OR), then return it.
pub struct PublishState {
    pub value: f32,
    pub flags: u32,
}

pub fn read_and_publish(result: f32, node_state: Option<&mut PublishState>) -> f32 {
    if let Some(state) = node_state {
        state.value = result;
        state.flags |= 0x1000;
    }
    result
}

// VA 0x006f5a90: read the derived value first, then publish into the holder target
// (field store first, then the 0x2000 flag OR), then return it.
pub struct DerivedTarget {
    pub field: f32,
    pub flags: u32,
}

pub fn derived_publish(r: f32, holder_target: Option<&mut DerivedTarget>) -> f32 {
    if let Some(target) = holder_target {
        target.field = r;
        target.flags |= 0x2000;
    }
    r
}
