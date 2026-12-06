//! Fourteenth group of the 005e0000 block: the handler query, the
//! gather, the out-location build, and the avoid spawn.

use crate::wv_b15_m3::boxes_overlap;

/// 0x005fe560: the handler query: an enabled owner returns true.
/// The source loads (busy bit or a null resolution fails); the
/// resource's index list for the key must match the owner's count;
/// the first index equal to the argument id answers whether the
/// owner's value at that slot is positive. The resource is released
/// on scope exit (event) whenever it loaded.
pub fn handler_query(
    enabled: bool,
    values: &[i8],
    arg_id: u16,
    load: &dyn Fn() -> Option<u64>,
    indices_of: &dyn Fn(u64) -> Vec<u16>,
    events: &mut Vec<&'static str>,
) -> bool {
    if enabled {
        return true;
    }
    let resource = match load() {
        Some(r) => r,
        None => return false,
    };
    let indices = indices_of(resource);
    let result = if indices.len() != values.len() {
        false
    } else {
        let mut found = false;
        for (i, v) in indices.iter().enumerate() {
            if *v == arg_id {
                found = values[i] > 0;
                break;
            }
        }
        found
    };
    events.push("release_resource");
    result
}

/// 0x005e7120: gathers items: the collect seam (the 0x005e6fa0
/// body) fills the group list; for each group's registry, each
/// item's bounds seam may yield a box; the box's max z is raised by
/// the global offset (through double); when the box overlaps the
/// reference box (the 0x005f1280 test), the item goes to the sink
/// (event; the item seam is fetched again, as in the original).
/// Returns true.
pub fn gather_items(
    groups: &[u64],
    collect_ok: bool,
    registry_size: &dyn Fn(u64) -> Option<u32>,
    item_bounds: &dyn Fn(u64, u32) -> Option<([f32; 3], [f32; 3])>,
    z_offset: f64,
    ref_min: [f32; 3],
    ref_max: [f32; 3],
    sink: &mut Vec<(u64, u32)>,
) -> bool {
    if collect_ok {
        for group in groups {
            if let Some(size) = registry_size(*group) {
                for j in 0..size {
                    if let Some((min, mut max)) = item_bounds(*group, j) {
                        max[2] = (max[2] as f64 + z_offset) as f32;
                        if boxes_overlap(min, max, ref_min, ref_max) {
                            sink.push((*group, j));
                        }
                    }
                }
            }
        }
    }
    true
}

/// Inputs for the out-location build.
pub struct BuildInputs {
    pub navmesh_ok: bool,
    pub flag2: bool,
    pub distance: f32,
    pub owner_float: f32,
    pub owner_point: [f32; 3],
}

/// 0x005edc00: builds an out location: the prepare seams run
/// (events) and the navmesh must be acquired (else false). With
/// flag 2: the search seam at twice the distance may find a
/// triangle; its two points and centroid combine as
/// (a + b) * 0.45 + centroid * 0.1 per component, and the out
/// location is set through the copy seam (event). Without flag 2:
/// the candidate triangles are scanned; triangles with flag 4 are
/// skipped while the owner float exceeds 150; the best selection
/// follows the canon trace exactly — the comparison uses the
/// running best, but the canon body assigns the candidate length
/// from the best instead of updating it, so the best never
/// tightens and every qualifying candidate overwrites the
/// selection. A selection sets the out location (event) and
/// returns true.
pub fn build_out_location(
    inputs: &BuildInputs,
    search: &dyn Fn(f32) -> Option<(u16, i32)>,
    tri_points: &dyn Fn(u16, i32) -> ([f32; 3], [f32; 3]),
    centroid: &dyn Fn(u16) -> [f32; 3],
    candidates: &[u16],
    tri_flag4: &dyn Fn(u16) -> bool,
    length: &dyn Fn([f32; 3], [f32; 3]) -> f32,
    events: &mut Vec<(&'static str, u16)>,
) -> Option<[f32; 3]> {
    events.push(("prepare", 0));
    if !inputs.navmesh_ok {
        return None;
    }
    events.push(("acquire_navmesh", 0));
    if inputs.flag2 {
        if let Some((w, t)) = search(inputs.distance * 2.0) {
            let (a, b) = tri_points(w, t);
            let c = centroid(w);
            let point = [
                (a[0] + b[0]) * 0.45 + c[0] * 0.1,
                (a[1] + b[1]) * 0.45 + c[1] * 0.1,
                (a[2] + b[2]) * 0.45 + c[2] * 0.1,
            ];
            events.push(("set_out", w));
            return Some(point);
        }
        return None;
    }
    let mut best: u16 = 0xffff;
    let mut ubest = f32::MAX;
    for id in candidates {
        if inputs.owner_float > 150.0 && tri_flag4(*id) {
            continue;
        }
        let point = centroid(*id);
        let len = length(point, inputs.owner_point);
        if len < ubest {
            best = *id;
        }
    }
    if best != 0xffff {
        let point = centroid(best);
        events.push(("set_out", best));
        return Some(point);
    }
    None
}

/// 0x005f3cb0: the avoid spawn: under the tag guard (0x2d, events),
/// the ground and cell come from the finder seams. With an avoid
/// set present, the centroid (the 0x005fc160 body) offsets the
/// start: the direction is normalized through the seam, scaled by
/// the radius per component, and added back. Otherwise a random
/// angle (one draw) builds the offset from the two global axis
/// seams. The ground seam may replace the z. Both the start and
/// the result are recorded through the record seam (events), the
/// out fields become 0 and 1, and the result is 1.
pub fn avoid_spawn(
    start: [f32; 3],
    radius: f32,
    avoid_count: u32,
    centroid: &dyn Fn([f32; 3]) -> [f32; 3],
    normalize: &dyn Fn([f32; 3]) -> [f32; 3],
    next_random: &dyn Fn() -> u32,
    axis_a: [f32; 3],
    axis_b: [f32; 3],
    ground: Option<u64>,
    ground_query: &dyn Fn(u64, [f32; 3]) -> Option<f32>,
    events: &mut Vec<&'static str>,
) -> ([f32; 3], i32, i32) {
    events.push("tag_enter");
    let mut result;
    if avoid_count != 0 {
        let center = centroid(start);
        let direction = normalize([start[0] - center[0], start[1] - center[1], start[2] - center[2]]);
        result = [
            start[0] + direction[0] * radius,
            start[1] + direction[1] * radius,
            start[2] + direction[2] * radius,
        ];
    } else {
        let angle = ((next_random() as f32 as f64) * 1.462918119976564e-09 - 3.1415927410125732) as f32;
        let sin_part = (angle as f64).sin() as f32 * radius;
        let cos_part = (angle as f64).cos() as f32 * radius;
        result = [
            cos_part * axis_b[0] + start[0] + sin_part * axis_a[0],
            cos_part * axis_b[1] + start[1] + sin_part * axis_a[1],
            cos_part * axis_b[2] + start[2] + sin_part * axis_a[2],
        ];
    }
    if let Some(g) = ground {
        if let Some(z) = ground_query(g, result) {
            result[2] = z;
        }
    }
    events.push("record_start");
    events.push("record_result");
    events.push("tag_exit");
    (result, 0, 1)
}
