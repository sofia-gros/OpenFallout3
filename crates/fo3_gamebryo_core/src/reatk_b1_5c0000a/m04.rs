// Group D: opacity preset / map teardown / obstacle cost.

/// 005c8890: opacity preset application. When enabled, in exact order:
/// three values are set to 0.10000000149011612, two to 0.17499999701976776,
/// five to 0.25, and one to 0.3499999940395355. When disabled: the same three
/// are set to 0.17499999701976776, the same two to 1.0, the same five to 0.5,
/// and the last to 0.75. Every set bumps that value's version counter by one
/// (the source setter stores the value then increments the version). Finally
/// the refresh seam is called with (global seam id, 0x1f, !enabled).
/// Group order mirrors the source statements: group A = offsets 0x94, 0xb0,
/// 0xb4; group B = 0xa4, 0xa8; group C = 0x50, 0x68, 0x58, 0x6c, 0x74;
/// last = 0x78.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct OpacityValue { pub value: f32, pub version: u32 }

#[derive(Debug, Default)]
pub struct OpacityOwner {
    pub f50: OpacityValue, pub f58: OpacityValue, pub f68: OpacityValue,
    pub f6c: OpacityValue, pub f74: OpacityValue, pub f78: OpacityValue,
    pub f94: OpacityValue, pub fa4: OpacityValue, pub fa8: OpacityValue,
    pub fb0: OpacityValue, pub fb4: OpacityValue,
}

fn set(v: &mut OpacityValue, new_value: f32) { v.value = new_value; v.version += 1; }

pub fn v005c8890(owner: &mut OpacityOwner, enabled: bool, log: &mut Vec<String>) {
    if enabled {
        let first = 0.10000000149011612f32;
        set(&mut owner.f94, first); set(&mut owner.fb0, first); set(&mut owner.fb4, first);
        let second = 0.17499999701976776f32;
        set(&mut owner.fa4, second); set(&mut owner.fa8, second);
        let third = 0.25f32;
        set(&mut owner.f50, third); set(&mut owner.f68, third); set(&mut owner.f58, third);
        set(&mut owner.f6c, third); set(&mut owner.f74, third);
        set(&mut owner.f78, 0.3499999940395355f32);
    } else {
        let first = 0.17499999701976776f32;
        set(&mut owner.f94, first); set(&mut owner.fb0, first); set(&mut owner.fb4, first);
        set(&mut owner.fa4, 1.0); set(&mut owner.fa8, 1.0);
        let third = 0.5f32;
        set(&mut owner.f50, third); set(&mut owner.f68, third); set(&mut owner.f58, third);
        set(&mut owner.f6c, third); set(&mut owner.f74, third);
        set(&mut owner.f78, 0.75);
    }
    log.push(format!("refresh:0x1f:{}", !enabled));
}

/// 005d9990: owner map teardown. First map: iterate from the first position;
/// each present value is cleaned up (seam) then freed (seam), in iteration
/// order. Then the first map is cleared (seam). Second map: for each inner
/// map in iteration order, each of its item objects is deleted (seam) in
/// order, then the inner map deletes itself with free = true (seam). Then
/// the second map is cleared (seam). Finally the flag setter seam runs with
/// true.
pub fn v005d9990(
    map1_values: &[Option<u32>],
    map2_inners: &[Vec<u32>],
    log: &mut Vec<String>,
) {
    for v in map1_values {
        if let Some(value) = v {
            log.push(format!("cleanup:{value}"));
            log.push(format!("free:{value}"));
        }
    }
    log.push("clear_map1".into());
    for inner in map2_inners {
        for obj in inner {
            log.push(format!("delete_obj:{obj}"));
        }
        log.push("delete_inner:true".into());
    }
    log.push("clear_map2".into());
    log.push("set_flag:true".into());
}

/// 005d3410: obstacle-aware segment cost. The cost out-parameter is first
/// set to the full 3D length of (end - start). The 2D squared length (x and
/// y only) is then compared against 0.001: when smaller, success is returned
/// at once with the length as cost. Otherwise each obstacle is tested in
/// order with the overlap seam; non-overlapping obstacles are skipped. For
/// an overlapping obstacle the hit seam classifies the intersection: types
/// 0 and 3 skip the obstacle; type 5 uses the whole segment (start, end);
/// type 4 uses both hit parameters; type 1 uses (start, start + d * t0);
/// type 2 uses (start + d * t0, end); any other type leaves p/q
/// indeterminate in the source (no assignment in the switch) — the draft
/// treats other types like the skip path and MAPPING.md flags it. When the
/// obstacle type is 5 and it is not the ignored obstacle: if the settings
/// gate flag is set and the mode value is not 2 the function fails (returns
/// false, cost left as it stands at that point); otherwise the cost is
/// multiplied by the multiplier seam constant (a double in the source).
/// Then, for every non-skipped obstacle: the sub-segment length is computed,
/// the centre distance seam is evaluated with flag false, the fraction
/// (radius - dist) / radius is clamped below at 0.0, and the cost grows by
/// (fraction * cost_factor_seam + 1.0) * sub_segment_length. Success.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct OPoint { pub x: f32, pub y: f32, pub z: f32 }
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Obstacle { pub kind: i32, pub center: OPoint, pub radius: f32, pub id: u32 }
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct HitInfo { pub kind: i32, pub t0: f32, pub t1: f32 }

fn sub(a: OPoint, b: OPoint) -> OPoint { OPoint { x: a.x - b.x, y: a.y - b.y, z: a.z - b.z } }
fn add(a: OPoint, b: OPoint) -> OPoint { OPoint { x: a.x + b.x, y: a.y + b.y, z: a.z + b.z } }
fn scale(a: OPoint, s: f32) -> OPoint { OPoint { x: a.x * s, y: a.y * s, z: a.z * s } }
fn length(a: OPoint) -> f32 { (a.x * a.x + a.y * a.y + a.z * a.z).sqrt() }

#[allow(clippy::too_many_arguments)]
pub fn v005d3410(
    mode: i32, ignore_id: Option<u32>, start: OPoint, end: OPoint,
    obstacles: &[Obstacle], gate_flag: bool,
    multiplier_seam: f64, cost_factor_seam: f32,
    overlap_seam: &mut impl FnMut(&Obstacle, OPoint, OPoint) -> bool,
    hit_seam: &mut impl FnMut(&Obstacle, OPoint, OPoint) -> HitInfo,
    centre_dist_seam: &mut impl FnMut(OPoint, OPoint, OPoint) -> f32,
) -> (bool, f32) {
    let mut cost = length(sub(end, start));
    let d = sub(end, start);
    let len_sq = d.x * d.x + d.y * d.y;
    if len_sq < 0.001 { return (true, cost); }
    for obj in obstacles {
        if overlap_seam(obj, start, end) {
            let hit = hit_seam(obj, start, end);
            let (p, q) = match hit.kind {
                0 | 3 => continue,
                5 => (start, end),
                4 => (add(start, scale(sub(end, start), hit.t0)), add(start, scale(sub(end, start), hit.t1))),
                1 => (start, add(start, scale(sub(end, start), hit.t0))),
                2 => (add(start, scale(sub(end, start), hit.t0)), end),
                _ => continue,
            };
            if obj.kind == 5 && Some(obj.id) != ignore_id {
                if gate_flag && mode != 2 { return (false, cost); }
                cost = (cost as f64 * multiplier_seam) as f32;
            }
            let seg_len = length(sub(q, p));
            let dist = centre_dist_seam(obj.center, p, q);
            let mut frac = (obj.radius - dist) / obj.radius;
            if frac < 0.0 { frac = 0.0; }
            cost += (frac * cost_factor_seam + 1.0) * seg_len;
        }
    }
    (true, cost)
}
