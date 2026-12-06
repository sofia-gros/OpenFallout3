//! Twenty-sixth group of the 005e0000 block: the edge snap.

/// 0x005ed6c0: snaps a node to an edge: the edge is copied from
/// the input's first entry (info, triangle, edge index); its mesh
/// must resolve through the seam. The edge endpoints come from
/// the endpoint seam; the closest point on the segment to the
/// node's position comes from the closest seam. When the
/// difference's XY squared length is under the radius squared and
/// its Z is strictly between -64 and 180, the closest point moves
/// a tenth of the way toward the triangle centre (seam), the
/// output mode is set false (event), a location is constructed
/// from the point (event), and stored (event). The mesh is
/// released on scope exit (event) whenever it resolved.
pub fn snap_to_edge(
    has_mesh: bool,
    endpoints: &dyn Fn() -> ([f32; 3], [f32; 3]),
    position: [f32; 3],
    radius: f32,
    closest_on_segment: &dyn Fn([f32; 3], [f32; 3], [f32; 3]) -> [f32; 3],
    triangle_center: &dyn Fn() -> [f32; 3],
    events: &mut Vec<&'static str>,
) -> bool {
    if !has_mesh {
        return false;
    }
    let (first, second) = endpoints();
    let mut closest = closest_on_segment(position, first, second);
    let diff = [
        closest[0] - position[0],
        closest[1] - position[1],
        closest[2] - position[2],
    ];
    let xy = diff[0] * diff[0] + diff[1] * diff[1];
    let mut result = false;
    if xy < radius * radius && diff[2] > -64.0 && diff[2] < 180.0 {
        let center = triangle_center();
        closest = [
            closest[0] + (center[0] - closest[0]) * 0.1,
            closest[1] + (center[1] - closest[1]) * 0.1,
            closest[2] + (center[2] - closest[2]) * 0.1,
        ];
        events.push("set_output_mode");
        events.push("construct_location");
        events.push("store_output");
        result = true;
    }
    events.push("release_mesh");
    result
}
