//! Batch C drafts.
use super::Log;

// 0x007c7990: for i in 0..count: t = i/count * sweep + phase;
// u = sin(t)*a8 + a7; v = cos(t)*a8 + a6; c = cos(u);
// dir = (sin(v)*c, cos(v)*c, -sin(u)); out[i] = center + dir * radius.
// The sweep constant is a shared double constant, passed in as a value.
pub fn fill_orbit_points(
    count: i32,
    center: [f32; 3],
    a6: f32,
    a7: f32,
    a8: f32,
    radius: f32,
    phase: f32,
    sweep: f64,
) -> Vec<[f32; 3]> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < count {
        let t = ((i as f32 / count as f32) as f64 * sweep + phase as f64) as f32;
        let u = t.sin() * a8 + a7;
        let v = t.cos() * a8 + a6;
        let c = u.cos();
        let dir = [v.sin() * c, v.cos() * c, -u.sin()];
        out.push([
            center[0] + dir[0] * radius,
            center[1] + dir[1] * radius,
            center[2] + dir[2] * radius,
        ]);
        i += 1;
    }
    out
}

// 0x007c8020: return the vector at 0x90 scaled componentwise by the double
// constant 6.999040126800537, narrowed to float per component.
pub fn scaled_vector(v: [f32; 3]) -> [f32; 3] {
    [
        (v[0] as f64 * 6.999040126800537) as f32,
        (v[1] as f64 * 6.999040126800537) as f32,
        (v[2] as f64 * 6.999040126800537) as f32,
    ]
}

// 0x007c8050: refcounted slot assignment at offset 0x114: if the stored
// object differs from the new one: decref the old (deleting at zero), store
// the new one, incref it if present. Modelled on (id, refcount) pairs.
pub fn assign_ref_slot(slot: &mut Option<(u32, i32)>, new: Option<(u32, i32)>, log: &mut Log) {
    let same = match (&*slot, &new) {
        (Some((a, _)), Some((b, _))) => a == b,
        (None, None) => true,
        _ => false,
    };
    if same {
        return;
    }
    if let Some((_, refs)) = *slot {
        if refs - 1 == 0 {
            log.rec("old_delete_this()");
        }
    }
    *slot = new.map(|(id, refs)| (id, refs + 1));
    if slot.is_some() {
        log.rec("new_incref()");
    }
}

// 0x007c8a50: copy constructor: copy all seventeen fields in offset order
// (five floats, then twelve words).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FormSnapshot {
    pub floats: [f32; 5],
    pub words: [u32; 12],
}
pub fn copy_snapshot(source: &FormSnapshot) -> FormSnapshot {
    *source
}

// 0x007c91f0: if the target is present and bit5 of flags is set:
// v = clamp_lo(clamp_hi(alpha)) where clamp_hi caps above the shared high
// constant at 1.0 and clamp_lo floors below the shared low constant at 0.0;
// target.changes += 1; target.alpha = v.
pub struct AlphaTarget {
    pub changes: i32,
    pub alpha: f32,
}
pub fn push_clamped_alpha(
    target: Option<&mut AlphaTarget>,
    flags: u32,
    alpha: f32,
    hi_const: f64,
    lo_const: f64,
) {
    let t = match target {
        None => return,
        Some(t) => t,
    };
    if ((flags >> 5) as u8 & 1) == 1 {
        let mut v = alpha;
        if (v as f64) > hi_const {
            v = 1.0;
        }
        if (v as f64) < lo_const {
            v = 0.0;
        }
        t.changes += 1;
        t.alpha = v;
    }
}

// 0x007c9260: sentinel list key lookup: walk nodes (advance before test);
// stop at a null/empty node; the first entry whose key matches is returned.
pub fn lookup_by_key(nodes: &[Option<u32>], key: u32) -> Option<u32> {
    for n in nodes {
        let entry = (*n)?;
        if entry == key {
            return Some(entry);
        }
    }
    None
}

// 0x007c9720: load: run the base load with the buffer; if the buffer version
// is >= 14, load every entry of the list in order (null data skipped).
pub fn versioned_load(version: u8, entries: &[bool], log: &mut Log) {
    log.rec("base_load(buffer)");
    if version >= 14 {
        for present in entries {
            if *present {
                log.rec("entry_load(buffer)");
            }
        }
    }
}

// 0x007c9ab0: constructor: field00 = 0, field04 = 0, position = the shared
// default position triple (passed in as a value).
pub struct DefaultPosition {
    pub field00: u32,
    pub field04: u32,
    pub position: [f32; 3],
}
pub fn default_position_new(default_position: [f32; 3]) -> DefaultPosition {
    DefaultPosition { field00: 0, field04: 0, position: default_position }
}

// 0x007c9ae0: world position: result = shared default; if a target is
// present, result = target.transform(offset); else if an object is present:
// if its record getter returns a record (called again to fetch it), result =
// *(record.position or the shared fallback position); else result =
// *object.position getter.
pub fn resolve_position(
    has_target: bool,
    transformed: [f32; 3],
    has_object: bool,
    record_position: Option<Option<[f32; 3]>>,
    object_position: [f32; 3],
    default_position: [f32; 3],
    fallback_position: [f32; 3],
    log: &mut Log,
) -> [f32; 3] {
    let mut result = default_position;
    if has_target {
        log.rec("target_transform(offset)");
        result = transformed;
    } else if has_object {
        log.rec("object_get_record()");
        if let Some(pos) = record_position {
            log.rec("object_get_record()");
            result = pos.unwrap_or(fallback_position);
        } else {
            log.rec("object_get_position()");
            result = object_position;
        }
    }
    result
}

// 0x007ca970: advance: v = field_c4; step = ((v * form.speed + (1 - v) *
// global) * field_c8); call the move helper with (f, (0, step * f, 0)).
// The shared global is passed in as a value.
pub fn advance_along_y(
    field_c4: f32,
    form_speed: f32,
    global: f32,
    field_c8: f32,
    f: f32,
    log: &mut Log,
) -> [f32; 3] {
    let v = field_c4;
    // canon: (double)(v * speed) + (1 - v) * global, all times field_c8,
    // with the two products formed in float before the double sum.
    let ptr = (((v * form_speed) as f64 + ((1.0 - v) * global) as f64) * field_c8 as f64) as f32;
    let point = [0.0f32, ptr * f, 0.0f32];
    log.rec("move_helper(f,point)");
    point
}

// 0x007cb010: copy assignment: run the base copy assignment, then
// field50 = other.field50; return this (modelled as the resulting pair).
pub fn assign_with_extra(base: &[i32; 20], extra: i32, other_base: &[i32; 20], other_extra: i32) -> ([i32; 20], i32) {
    let _ = base;
    let _ = extra;
    (*other_base, other_extra)
}

// 0x007ceff0: time check: if the first shared byte is set return 0; t = the
// second byte set ? constant_b : constant_a; if the shared time value > t
// return 1; else return 0.
pub fn time_exceeded(disabled: u8, use_b: u8, const_a: f32, const_b: f32, time_value: f32) -> i32 {
    if disabled != 0 {
        return 0;
    }
    let t = if use_b != 0 { const_b } else { const_a };
    if time_value > t {
        return 1;
    }
    0
}

// 0x007cf040: notify sub-object: if the sub-object is present: if its
// field3c == 1, call slot_b0 with (r ? r.slot116() : null); if its
// field40 == 1, call slot_d0 with (r ? r.slot116() : null); then store
// ref = r (after both calls).
pub fn notify_and_store_ref(
    sub: Option<(i32, i32)>,
    has_ref: bool,
    stored_ref: &mut bool,
    log: &mut Log,
) {
    if let Some((field3c, field40)) = sub {
        if field3c == 1 {
            log.rec(if has_ref { "slot_b0(ref_slot116())" } else { "slot_b0(null)" });
        }
        if field40 == 1 {
            log.rec(if has_ref { "slot_d0(ref_slot116())" } else { "slot_d0(null)" });
        }
    }
    *stored_ref = has_ref;
}

// 0x007cf0c0 / 0x007cf120: scale query (two sibling entry points with the
// same trace, differing only in which shared default constant is used):
// result = 1.0; if type == 4: if source present and its predicate fails,
// result stays 1.0; else if source present and source.scale > 0, result =
// source.scale; else result = the shared default. Return
// shared_a / shared_b * result, with the division evaluated before the
// multiply in the second sibling and as (a / b) * result in both final
// forms (canon computes shared_a / shared_b * result left to right).
pub fn scale_query(
    kind: i32,
    source: Option<(bool, f32)>,
    default_scale: f32,
    shared_a: f32,
    shared_b: f32,
) -> f32 {
    let mut result = 1.0f32;
    if kind == 4 {
        match source {
            Some((predicate_ok, _)) if !predicate_ok => {
                result = 1.0;
            }
            Some((_, scale)) if scale > 0.0 => {
                result = scale;
            }
            _ => {
                result = default_scale;
            }
        }
    }
    shared_a / shared_b * result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orbit_and_scale() {
        let pts = fill_orbit_points(4, [0.0; 3], 0.0, 0.0, 1.0, 2.0, 0.0, 6.283185307179586);
        assert_eq!(pts.len(), 4);
        assert!(fill_orbit_points(0, [0.0; 3], 0.0, 0.0, 0.0, 1.0, 0.0, 0.0).is_empty());
        assert_eq!(scaled_vector([1.0, 0.0, -1.0])[0], 6.999040126800537f32);
    }

    #[test]
    fn ref_slot_and_alpha() {
        let mut log = Log::default();
        let mut slot = Some((1u32, 1i32));
        assign_ref_slot(&mut slot, Some((2, 5)), &mut log);
        assert_eq!(slot, Some((2, 6)));
        assert_eq!(log.0, vec!["old_delete_this()", "new_incref()"]);
        let mut t = AlphaTarget { changes: 0, alpha: 0.0 };
        push_clamped_alpha(Some(&mut t), 1 << 5, 2.0, 1.5, 0.25);
        assert_eq!((t.changes, t.alpha), (1, 1.0));
        push_clamped_alpha(Some(&mut t), 0, 0.1, 1.5, 0.25);
        assert_eq!(t.changes, 1);
    }

    #[test]
    fn lookups_and_loads() {
        assert_eq!(lookup_by_key(&[Some(1), Some(2)], 2), Some(2));
        assert_eq!(lookup_by_key(&[Some(1), None, Some(2)], 2), None);
        let mut log = Log::default();
        versioned_load(13, &[true], &mut log);
        assert_eq!(log.0.len(), 1);
        versioned_load(14, &[true, false, true], &mut log);
        assert_eq!(log.0.len(), 4);
    }

    #[test]
    fn position_and_scale_query() {
        let mut log = Log::default();
        let r = resolve_position(false, [0.0; 3], true, Some(None), [9.0; 3], [1.0; 3], [2.0; 3], &mut log);
        assert_eq!(r, [2.0; 3]);
        assert_eq!(log.0.len(), 2);
        assert_eq!(scale_query(4, Some((true, 2.0)), 3.0, 10.0, 4.0), 5.0);
        assert_eq!(scale_query(4, Some((false, 2.0)), 3.0, 10.0, 4.0), 2.5);
        assert_eq!(scale_query(4, None, 3.0, 10.0, 4.0), 7.5);
        assert_eq!(scale_query(1, None, 3.0, 10.0, 4.0), 2.5);
        assert_eq!(time_exceeded(1, 0, 1.0, 2.0, 99.0), 0);
        assert_eq!(time_exceeded(0, 1, 1.0, 2.0, 3.0), 1);
        assert_eq!(time_exceeded(0, 0, 1.0, 2.0, 0.5), 0);
    }
}
