//! Bounded array accessors and value-set operations (addresses in
//! MAPPING.md). Negative indices are undefined behaviour in the canon for
//! the setters; the draft guards them (recorded in MAPPING.md).

/// 00587f10: set when index < 17.
pub fn set_bounded_17(values: &mut [f32], index: i32, value: f32) {
    if index >= 0 && index < 17 && (index as usize) < values.len() {
        values[index as usize] = value;
    }
}
/// 00588030: same trace as set_bounded_17 (separate canon entry point).
pub fn set_bounded_17_b(values: &mut [f32], index: i32, value: f32) {
    set_bounded_17(values, index, value);
}
/// 00588050: set when index < 16.
pub fn set_bounded_16(values: &mut [f32], index: i32, value: f32) {
    if index >= 0 && index < 16 && (index as usize) < values.len() {
        values[index as usize] = value;
    }
}
/// 00588070: set when index < 1.
pub fn set_bounded_1(values: &mut [f32], index: i32, value: f32) {
    if index >= 0 && index < 1 && (index as usize) < values.len() {
        values[index as usize] = value;
    }
}
/// 00587f30: get when index < 16 and (as unsigned) below count, else 0.0.
pub fn bounded_get_16(values: &[f32], index: i32) -> f32 {
    if index < 16 && index >= 0 && (index as usize) < values.len() {
        values[index as usize]
    } else {
        0.0
    }
}
/// 00587f90: get when index < 1 and (as unsigned) below count, else 0.0.
pub fn first_only_get(values: &[f32], index: i32) -> f32 {
    if index < 1 && index >= 0 && (index as usize) < values.len() {
        values[index as usize]
    } else {
        0.0
    }
}

fn get_at(values: &[f32], i: usize) -> f32 {
    if i < values.len() { values[i] } else { 0.0 }
}

/// 00589a70 source view.
pub struct BlendSource { pub usable: bool, pub kind: i32, pub values: Vec<f32> }
/// 00589a70: blend the source values into this set through the set seam.
/// The near-zero predicate and the setter are seam closures; reads use the
/// bounded get trace. `is_self` models the pointer comparison.
#[allow(clippy::too_many_arguments)]
pub fn blend_values(mine: &[f32], my_kind: i32, other: Option<&BlendSource>, is_self: bool, factor: f32, include_zero: bool, clear_unset: bool, mut approx_zero: impl FnMut(f32, f32, f32) -> bool, mut set: impl FnMut(usize, f32) -> bool) -> bool {
    let source = other.filter(|o| o.usable);
    let mut changed = false;
    if source.is_none() || is_self {
        return false;
    }
    let source = source.unwrap();
    if my_kind != source.kind || mine.len() != source.values.len() {
        return false;
    }
    let blend = if factor < 0.0 { 0.0 } else if factor > 1.0 { 1.0 } else { factor };
    for i in 0..mine.len() {
        if !include_zero {
            let current = get_at(&source.values, i);
            if approx_zero(current, 0.0, 0.001) { continue; }
        }
        let value = get_at(&source.values, i);
        if (value as f64) < (f32::MAX as f64) {
            if factor < 1.0 && (get_at(mine, i) as f64) < (f32::MAX as f64) {
                let mixed = get_at(mine, i) * (1.0 - blend) + get_at(&source.values, i) * blend;
                changed |= set(i, mixed);
            } else {
                changed |= set(i, get_at(&source.values, i));
            }
        } else if clear_unset {
            changed |= set(i, f32::MAX);
        }
    }
    changed
}

/// 00589c90 target/source views. The three virtual pre-steps are reported
/// through the event seam in body order, and the resize is applied to the
/// target values (keep = true).
pub struct CopyTarget { pub values: Vec<f32> }
pub struct CopySource { pub ready: bool, pub kind: i32, pub scalar: f32, pub values: Vec<f32> }
/// 00589c90
pub fn copy_values(target: &mut CopyTarget, other: Option<&CopySource>, mut event: impl FnMut(String)) {
    let other = match other {
        Some(o) if o.ready => o,
        _ => return,
    };
    event(format!("kind:{}", other.kind));
    event(format!("scalar:{}", other.scalar));
    event(format!("resize:{}:true", other.values.len()));
    target.values.resize(other.values.len(), 0.0);
    for i in 0..target.values.len() {
        let v = get_at(&other.values, i);
        if target.values[i] != v {
            target.values[i] = v;
        }
    }
}

/// 00589d50 other view.
pub struct SetView { pub ready: bool, pub kind: i32, pub values: Vec<f32> }
/// 00589d50: returns true when the sets are not proven equal.
pub fn sets_differ(my_kind: i32, mine: &[f32], other: Option<&SetView>) -> bool {
    if let Some(o) = other {
        if o.ready && o.kind == my_kind && o.values.len() == mine.len() {
            for i in 0..mine.len() {
                let a = get_at(&o.values, i);
                let b = get_at(mine, i);
                if a != b { return true; }
            }
            return false;
        }
    }
    true
}

/// 00589df0: maximum over accepted slots, starting from 0.0.
pub fn max_valid(values: &[f32], mut valid: impl FnMut(usize) -> bool) -> f32 {
    let mut result = 0.0f32;
    for i in 0..values.len() {
        if valid(i) && values[i] > result {
            result = values[i];
        }
    }
    result
}

/// 00589e40: false as soon as an accepted slot holds a value > 0.0.
pub fn all_accepted_nonpositive(values: &[f32], mut valid: impl FnMut(usize) -> bool) -> bool {
    for i in 0..values.len() {
        if valid(i) && values[i] > 0.0 {
            return false;
        }
    }
    true
}

/// 00589f00 other view.
pub struct BlendOther { pub blendable: bool, pub kind: i32, pub values: Vec<f32>, pub rate: f64 }
/// 00589f00: step is scaled by (time_a + time_b * rate); both time values
/// are seam parameters. Compatibility and channel activity are seams; the
/// setter is a seam closure. Each get re-reads, as in the canon.
#[allow(clippy::too_many_arguments)]
pub fn blend_step(mine: &[f32], my_kind: i32, other: Option<&BlendOther>, step: f32, time_a: f64, time_b: f64, mut compatible: impl FnMut() -> bool, mut channel_active: impl FnMut(usize) -> bool, mut set: impl FnMut(usize, f32)) -> bool {
    let target = other.filter(|o| o.blendable);
    if step <= 0.0 || target.is_none() {
        return false;
    }
    let target = target.unwrap();
    if target.kind != my_kind {
        return false;
    }
    if target.values.len() != mine.len() {
        return false;
    }
    if !compatible() {
        return false;
    }
    let rate = target.rate;
    let step = (step as f64 * (time_a + time_b * rate)) as f32;
    for i in 0..mine.len() {
        if channel_active(i) {
            let theirs = get_at(&target.values, i);
            let diff = theirs - get_at(mine, i);
            let dist = diff.abs();
            if dist < step {
                set(i, get_at(&target.values, i));
            } else if diff < 0.0 {
                set(i, get_at(mine, i) - step);
            } else if diff > 0.0 {
                set(i, get_at(mine, i) + step);
            }
        }
    }
    true
}
