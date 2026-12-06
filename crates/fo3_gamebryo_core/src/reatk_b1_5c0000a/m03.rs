// Group C: walker step / random triangle point / map entry removal / narrow edges.

/// 005d7000: walker step. With no segments it fails immediately. Otherwise:
/// the last path entry and last segment are taken; circles are built from
/// the last entry's node position/radius with its index, and from the current
/// node's position/radius. The tangents seam must succeed (else fail). A
/// query is built from the previous segment's second point, the tangents'
/// first point pair, and the last entry's index; the start-location seam and
/// the validate seam must both succeed (else fail). The start location's
/// flags are set to -1. The destination is the current circle centre plus
/// the tangents' second point pair scaled by the current radius (z takes the
/// centre z plus 0.0). When the radius parameter is >= 100.0 the wide probe
/// seam is used, otherwise the narrow probe seam; only when the probe hits
/// is the scalar reset to 0.0 and the cost seam run (its failure fails the
/// step). When height adjustment is on, the height seam value replaces the
/// hit z when it is >= the hit z. The hit position is then pulled back along
/// the normalised (dest - start) direction scaled by twice the radius
/// parameter (normalisation is the vector seam). Finally the new segment
/// (tangents points, start, hit) is appended (seam) and a path entry
/// (current node, tangents side, 0.0) is appended (seam); success.
/// Note: when neither probe hits, the source continues with an indeterminate
/// hit location (uninitialised in the original) — undefined behaviour,
/// outside the match target; the draft models it as the start location and
/// MAPPING.md flags it for the verification phase.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct WPoint { pub x: f32, pub y: f32, pub z: f32 }
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct WLocation { pub node: u32, pub index: u16, pub flags: i32, pub p: WPoint, pub node_radius_key: u32 }
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct WTangents { pub x: f32, pub y: f32, pub u: f32, pub v: f32, pub side: i32 }
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct WEntry { pub node: u32, pub node_pos: WPoint, pub node_radius: f32, pub index: i32, pub val: f32 }
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct WSegment { pub first: [f32; 2], pub second: [f32; 2], pub a: WLocation, pub b: WLocation }

#[allow(clippy::too_many_arguments)]
pub fn v005d7000(
    segments: &[WSegment], entries: &[WEntry],
    current_pos: WPoint, current_radius: f32, current_node: u32,
    radius_param: f32, adjust_height: bool,
    tangents_seam: &mut impl FnMut(WPoint, f32, WPoint, f32, i32) -> Option<WTangents>,
    start_seam: &mut impl FnMut(&WLocation, [f32; 2], i32) -> Option<WLocation>,
    validate_seam: &mut impl FnMut(&WLocation, [f32; 2], i32) -> bool,
    wide_probe_seam: &mut impl FnMut(&WLocation, WPoint) -> Option<WLocation>,
    narrow_probe_seam: &mut impl FnMut(&WLocation, WPoint) -> Option<WLocation>,
    cost_seam: &mut impl FnMut(u32, u32, WPoint, WPoint) -> bool,
    height_seam: &mut impl FnMut(WPoint, u32) -> f32,
    normalise_seam: &mut impl FnMut(WPoint) -> WPoint,
    log: &mut Vec<String>,
) -> bool {
    if segments.is_empty() { return false; }
    let last = entries[entries.len() - 1];
    let prev = segments[segments.len() - 1];
    let tangents = match tangents_seam(last.node_pos, last.node_radius, current_pos, current_radius, last.index) {
        Some(t) => t, None => return false,
    };
    let query_second = [tangents.x, tangents.y];
    let mut start = match start_seam(&prev.b, query_second, last.index) { Some(s) => s, None => return false };
    if !validate_seam(&prev.b, query_second, last.index) { return false; }
    start.flags = -1;
    let offset = [tangents.u * current_radius, tangents.v * current_radius];
    let dest = WPoint { x: current_pos.x + offset[0], y: offset[1] + current_pos.y, z: current_pos.z + 0.0 };
    let mut hit: Option<WLocation> = None;
    let probe_hit = if radius_param >= 100.0 { wide_probe_seam(&start, dest) } else { narrow_probe_seam(&start, dest) };
    if let Some(h) = probe_hit {
        // scalar is reset to 0.0 before the cost call in the source; the cost
        // seam receives no scalar, so only its success matters here.
        if !cost_seam(last.node, current_node, start.p, dest) { return false; }
        hit = Some(h);
    }
    let mut hit = hit.unwrap_or(start);
    if adjust_height {
        let scalar = height_seam(hit.p, hit.node_radius_key);
        if scalar >= hit.p.z { hit.p.z = scalar; }
    }
    let mut delta = WPoint { x: dest.x - start.p.x, y: dest.y - start.p.y, z: dest.z - start.p.z };
    delta = normalise_seam(delta);
    let scalar = radius_param + radius_param;
    delta = WPoint { x: delta.x * scalar, y: delta.y * scalar, z: delta.z * scalar };
    hit.p.x -= delta.x; hit.p.y -= delta.y; hit.p.z -= delta.z;
    log.push(format!("append_segment:{}:{}", tangents.side, hit.p.x));
    log.push(format!("append_entry:{current_node}:{}:0", tangents.side));
    true
}

/// 005def10: random point in a triangle. Two unit randoms are drawn from the
/// global generator seam; when their sum exceeds 1.0 both are redrawn from
/// the fallback generator seam in a loop until the sum is <= 1.0. The result
/// is origin + firstEdge * firstWeight + secondEdge * secondWeight, with the
/// multiplications carried out in double precision and narrowed to float,
/// and the additions applied in the order: origin + first offset first, then
/// the second offset added component-wise.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct TPoint { pub x: f32, pub y: f32, pub z: f32 }

pub fn v005def10(
    origin: TPoint, second: TPoint, third: TPoint,
    global_random_seam: &mut impl FnMut() -> f32,
    fallback_random_seam: &mut impl FnMut() -> f32,
) -> TPoint {
    let first_edge = TPoint { x: second.x - origin.x, y: second.y - origin.y, z: second.z - origin.z };
    let second_x = third.x - origin.x;
    let second_y = third.y - origin.y;
    let second_z = third.z - origin.z;
    let mut first_weight = global_random_seam();
    let mut second_weight = global_random_seam();
    if first_weight + second_weight > 1.0 {
        loop {
            first_weight = fallback_random_seam();
            second_weight = fallback_random_seam();
            if first_weight + second_weight <= 1.0 { break; }
        }
    }
    let precise_second = second_weight as f64;
    let second_offset = TPoint {
        x: (second_x as f64 * precise_second) as f32,
        y: (second_y as f64 * precise_second) as f32,
        z: (second_z as f64 * precise_second) as f32,
    };
    let precise_first = first_weight as f64;
    let first_offset = TPoint {
        x: (first_edge.x as f64 * precise_first) as f32,
        y: (first_edge.y as f64 * precise_first) as f32,
        z: (first_edge.z as f64 * precise_first) as f32,
    };
    let partial = TPoint { x: origin.x + first_offset.x, y: origin.y + first_offset.y, z: origin.z + first_offset.z };
    TPoint { x: partial.x + second_offset.x, y: partial.y + second_offset.y, z: partial.z + second_offset.z }
}

/// 005da310: map entry removal. When the map seam finds no item for the key,
/// nothing happens. Otherwise, in order: the notify seam runs with the
/// entry; a smart handle is built from the entry's payload source (seam);
/// when the payload exists, its first child is fetched (seam) and, when the
/// child exists and its predicate is true, update is set; the entry cleanup
/// seam runs; the entry is freed (seam); the key is erased from the map
/// (seam); finally, when update was set, the table update seam runs with
/// (owner, true). The smart handle's release at scope exit is logged last.
pub fn v005da310(
    key: u32,
    map_find_seam: &mut impl FnMut(u32) -> Option<u32>,
    payload_of: &mut impl FnMut(u32) -> Option<u32>,
    child_pred_seam: &mut impl FnMut(u32) -> Option<bool>,
    log: &mut Vec<String>,
) {
    let entry = match map_find_seam(key) { Some(e) => e, None => return };
    log.push(format!("notify:{entry}"));
    let mut update = false;
    let payload = payload_of(entry);
    log.push(format!("smart_from:{entry}"));
    if let Some(p) = payload {
        if let Some(true) = child_pred_seam(p) { update = true; }
    }
    log.push(format!("cleanup:{entry}"));
    log.push(format!("free:{entry}"));
    log.push(format!("erase:{key}"));
    if update { log.push("table_update:true".into()); }
    if payload.is_some() { log.push("smart_release".into()); }
}

/// 005d73e0: collect narrow edges. A null output fails immediately. For each
/// edge of the internal edge list in order, its two endpoints are fetched
/// (seam), and when the squared distance between them is strictly less than
/// radius * radius * 4.0 the edge is appended to the output (seam log) and
/// the changed flag is set. Returns whether any edge was appended.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct NEdge { pub mesh: u32, pub triangle: u16, pub edge: i32 }

pub fn v005d73e0(
    output_present: bool, edges: &[NEdge], radius: f32,
    endpoints_seam: &mut impl FnMut(&NEdge) -> ([f32; 3], [f32; 3]),
    log: &mut Vec<String>,
) -> bool {
    if !output_present { return false; }
    let mut changed = false;
    for e in edges {
        let (first, second) = endpoints_seam(e);
        let dx = first[0] - second[0];
        let dy = first[1] - second[1];
        let dz = first[2] - second[2];
        let dist_sq = dx * dx + dy * dy + dz * dz;
        if dist_sq < radius * radius * 4.0 {
            log.push(format!("add:{}:{}", e.triangle, e.edge));
            changed = true;
        }
    }
    changed
}
