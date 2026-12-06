//! Twenty-eighth group of the 005e0000 block: the location
//! prepare.

/// Mutable location state for the prepare.
pub struct PrepareState {
    pub location: [f32; 3],
    pub triangle: u16,
    pub info_index: Option<usize>,
    pub has_array: bool,
}

/// 0x005fcc10: prepares the location: the set body runs first
/// (event). With neither info nor array it fails; with an info and
/// a known triangle it succeeds at once. With an info alone, the
/// mesh find seam yields the triangle; a non-exact find pulls the
/// location toward the centre (hit * 0.9 + centre * 0.1, in canon
/// operand order) when the edge hit seam hits. With an array, the
/// best candidate is tracked: `below` compares the ground height
/// plus the extern double offset against the location Z (double
/// arithmetic); an exact find adopts its info and returns;
/// otherwise the closest in-range candidate wins (in-range means
/// Z difference strictly between -64 and 180, or `below`), with
/// out-of-range candidates still tracked by distance before any
/// in-range find. The adopted candidate gets the same centre pull
/// (centre * 0.1 + hit * 0.9). Mesh releases are recorded.
#[allow(clippy::too_many_arguments)]
pub fn prepare_location(
    state: &mut PrepareState,
    info_count: usize,
    ground_height: f32,
    ground_offset: f64,
    mesh_ok: &dyn Fn(usize) -> bool,
    find: &dyn Fn(usize) -> Option<(u32, bool)>,
    center: &dyn Fn(usize, u32) -> [f32; 3],
    edge_hit: &dyn Fn(usize, u32) -> Option<[f32; 3]>,
    events: &mut Vec<&'static str>,
) -> bool {
    events.push("set_location");
    if state.info_index.is_none() && !state.has_array {
        // Single-info mode is signalled by info_index; array mode
        // by has_array. The caller passes info_index = Some(0)
        // for the single-info case.
        return false;
    }
    if let Some(single) = state.info_index {
        if state.triangle != 0xffff {
            return true;
        }
        if mesh_ok(single) {
            let result = match find(single) {
                Some((tri, exact)) => {
                    state.triangle = tri as u16;
                    if !exact {
                        let c = center(single, tri);
                        if let Some(hit) = edge_hit(single, tri) {
                            state.location = [
                                hit[0] * 0.9 + c[0] * 0.1,
                                hit[1] * 0.9 + c[1] * 0.1,
                                hit[2] * 0.9 + c[2] * 0.1,
                            ];
                        }
                    }
                    true
                }
                None => false,
            };
            events.push("release_mesh");
            return result;
        }
        return false;
    }
    // Array mode.
    let mut best_dist = f32::MAX;
    let mut best_index: i64 = -1;
    let mut best_tri: u32 = 0xffff;
    let mut found = false;
    let below = ground_height as f64 + ground_offset > state.location[2] as f64;
    for i in 0..info_count {
        if mesh_ok(i) {
            match find(i) {
                None => {
                    events.push("release_mesh");
                    continue;
                }
                Some((tri, exact)) => {
                    if exact {
                        state.info_index = Some(i);
                        state.has_array = false;
                        state.triangle = tri as u16;
                        events.push("release_mesh");
                        return true;
                    }
                    let c = center(i, tri);
                    let delta = [
                        state.location[0] - c[0],
                        state.location[1] - c[1],
                        state.location[2] - c[2],
                    ];
                    let dist = delta[0] * delta[0] + delta[1] * delta[1];
                    let in_range = (below || delta[2] < 180.0) && delta[2] > -64.0;
                    if found {
                        if in_range && dist < best_dist {
                            best_dist = dist;
                            best_tri = tri;
                            best_index = i as i64;
                        }
                    } else if in_range {
                        best_dist = dist;
                        best_tri = tri;
                        best_index = i as i64;
                        found = true;
                    } else if dist < best_dist {
                        best_dist = dist;
                        best_tri = tri;
                        best_index = i as i64;
                    }
                    events.push("release_mesh");
                }
            }
        }
    }
    if best_index != -1 {
        let i = best_index as usize;
        state.info_index = Some(i);
        state.has_array = false;
        state.triangle = best_tri as u16;
        if mesh_ok(i) {
            let c = center(i, best_tri);
            if let Some(hit) = edge_hit(i, best_tri) {
                state.location = [
                    c[0] * 0.1 + hit[0] * 0.9,
                    c[1] * 0.1 + hit[1] * 0.9,
                    c[2] * 0.1 + hit[2] * 0.9,
                ];
            }
            events.push("release_mesh");
            return true;
        }
    }
    false
}
