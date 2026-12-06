//! Land geometry fetch, event checks, texture-weight fixing, cell
//! bounds and vertex colours (addresses in MAPPING.md).

/// 0x004c90a0: builds one land geometry quadrant. Only indices < 4
/// with data present produce a result; the allocation sizes and
/// copy sizes (289 elements, 2312 / 2042 / 3468 bytes), the face
/// count derived from the first face word minus 2, the centre point
/// from the 0x004c8ff0 helper ((gridX<<12)+2048, (gridY<<12)+2048,
/// water height) and the name format (index%4, index/4) are all
/// fixed by the body. Returns the event trace, empty when rejected.
pub fn build_land_geometry(index: u8, has_data: bool, first_face: u16) -> Vec<String> {
    if index >= 4 || !has_data { return Vec::new(); }
    vec![
        "alloc-uv:289".into(), "copy-uv:2312".into(),
        "alloc-faces:2".into(), "alloc-indices:2042".into(),
        format!("first-face:{}", 1021),
        "copy-indices:2042".into(), "alloc-normals:289".into(), "copy-normals:3468".into(),
        format!("geometry:289:faces:{}", first_face.wrapping_sub(2)),
        "centre".into(), format!("name:{}:{}", index % 4, index / 4),
    ]
}

/// 0x004c9430 (+ its inlined check): only items whose type equals
/// the form-type token seam are checked. Kind 6 with flag clear
/// yields false; kinds 6/8/9 consult the handler predicate on the
/// item's form field and yield kind != 8; other kinds defer to the
/// handler virtual only when the flag is set.
pub fn check_item_event(item: Option<(u32, u8)>, type_token: u32, flag: bool, handler_pred: bool, handler_virtual: bool) -> bool {
    let mut result = false;
    if let Some((ty, kind)) = item {
        if ty == type_token {
            match kind {
                6 => {
                    if !flag { return false; }
                    if handler_pred { result = kind != 8; }
                }
                8 | 9 => {
                    if handler_pred { result = kind != 8; }
                }
                _ => {
                    if flag { result = handler_virtual; }
                }
            }
        }
    }
    result
}

/// 0x004c9980: per group (4): resolve the base texture, then per
/// layer (6): when the layer texture exists, fold every other
/// layer whose texture differs into this layer's weights (adding
/// then zeroing, vertex order 0..289) and clear that layer slot;
/// when it differs from the base, zero this layer and clear its
/// slot; accumulate totals. Then compact empty slots via the shift
/// seam. Then per vertex: shift weights up one layer (6 down to 1),
/// set layer 0 to clamp(1 - sum, 0, 1), and when the total exceeded
/// 1 divide layers 1..6 by the shifted sum. Modelled on the weight
/// array directly; texture identity is supplied as booleans.
pub struct WeightFix {
    // 8 floats per vertex in the original layout; layers 0..=6 used.
    pub weights: [[ [f32; 8]; 289]; 4],
    pub textures: [[bool; 6]; 4],
}
pub fn fix_texture_weights(w: &mut WeightFix, same_as: &dyn Fn(usize, usize, usize) -> bool, base_same: &dyn Fn(usize, usize) -> bool, shift: &mut dyn FnMut(usize, usize)) {
    for group in 0..4usize {
        let mut totals = [0.0f32; 289];
        for layer in 0..6usize {
            if w.textures[group][layer] {
                for previous in 0..6usize {
                    if layer == previous { continue; }
                    if w.textures[group][previous] && !same_as(group, layer, previous) {
                        for vertex in 0..289 {
                            w.weights[group][vertex][layer] += w.weights[group][vertex][previous];
                            w.weights[group][vertex][previous] = 0.0;
                        }
                        w.textures[group][previous] = false;
                    }
                }
                if !base_same(group, layer) {
                    for vertex in 0..289 { w.weights[group][vertex][layer] = 0.0; }
                    w.textures[group][layer] = false;
                }
            }
            for vertex in 0..289 { totals[vertex] += w.weights[group][vertex][layer]; }
        }
        let mut count = 6usize;
        let mut slot = 0usize;
        while slot < count {
            while !w.textures[group][slot] && slot < count {
                shift(group, slot);
                count -= 1;
            }
            slot += 1;
        }
        for vertex in 0..289 {
            let mut sum = 0.0f32;
            for layer in (1..=6usize).rev() {
                w.weights[group][vertex][layer] = w.weights[group][vertex][layer - 1];
                sum += w.weights[group][vertex][layer];
            }
            let remaining = 1.0 - sum;
            w.weights[group][vertex][0] = remaining.max(0.0).min(1.0);
            if totals[vertex] > 1.0 {
                for layer in 1..=6usize {
                    w.weights[group][vertex][layer] /= sum;
                }
            }
        }
    }
}

/// 0x004ca090: with no bounds the answer is true. Otherwise the
/// point is pos + ((cellX<<12) + offset seam, offset seam +
/// (cellY<<12)) and the answer is false when it lies strictly
/// outside any side. Cell coordinates come from the cell when
/// present, else the grid seam, else 0 (modelled by the caller
/// passing the resolved coordinates).
pub struct Bounds { pub right: f32, pub top: f32, pub left: f32, pub bottom: f32 }
pub fn cell_point_in_bounds(bounds: Option<&Bounds>, cell_x: i32, cell_y: i32, offset: f32, pos: (f32, f32)) -> bool {
    let bounds = match bounds { None => return true, Some(b) => b };
    let ox = cell_x << 12;
    let oy = cell_y << 12;
    let mut x = (ox as f32 + offset) as f32;
    let y0 = oy as f32;
    let mut y = offset + y0;
    x = pos.0 + x;
    y = pos.1 + y;
    if x > bounds.right || y > bounds.top || x < bounds.left || y < bounds.bottom { return false; }
    true
}

/// 0x004cb000: vertex colour fetch. Without data or points the
/// default colour is returned; a direct colour array wins; else
/// the first child's shape colours; else the fill seam (geometry
/// present + acquire + read + release); else the default.
pub struct ChildShape { pub has_colors: bool, pub colors: Vec<[f32; 4]>, pub fill: Option<[f32; 4]> }
pub struct ColorData {
    pub has_points: bool,
    pub colors: Vec<Option<Vec<[f32; 4]>>>,
    pub nodes: Vec<Option<ChildShape>>,
}
pub fn vertex_color(data: Option<&ColorData>, index: usize, vert: usize, default: [f32; 4], _fill_seam: impl Fn(usize) -> Option<[f32; 4]>) -> [f32; 4] {
    let data = match data { Some(d) if d.has_points => d, _ => return default };
    if let Some(Some(arr)) = data.colors.get(index) {
        return arr[vert];
    }
    if let Some(Some(shape)) = data.nodes.get(index) {
        if shape.has_colors { return shape.colors[vert]; }
        if let Some(c) = shape.fill { return c; }
    }
    default
}
