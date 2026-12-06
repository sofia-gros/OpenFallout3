//! m04: 0x00466330 (build water geometry for a cell's work list).
use crate::reatk_b1_460000e::m01::Vec3;

/// Axis bounds computed by the source loop.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    /// Minimum corner.
    pub min: Vec3,
    /// Maximum corner.
    pub max: Vec3,
    /// Half extents: (max-min)*0.5, absolute value.
    pub half: Vec3,
    /// Center offset: max - half.
    pub center_offset: Vec3,
}

/// Source loop: first vertex seeds min=max; later vertices update min by
/// ternary and max by `if !(v < max) max = v`.
pub fn compute_bounds(vertices: &[Vec3]) -> Bounds {
    let mut min = Vec3::default();
    let mut max = Vec3::default();
    for (i, v) in vertices.iter().enumerate() {
        if i > 0 {
            min.x = if min.x < v.x { min.x } else { v.x };
            min.y = if min.y < v.y { min.y } else { v.y };
            min.z = if min.z < v.z { min.z } else { v.z };
            if !(v.x < max.x) { max.x = v.x; }
            if !(v.y < max.y) { max.y = v.y; }
            if !(v.z < max.z) { max.z = v.z; }
        } else {
            min = *v; max = *v;
        }
    }
    let half = Vec3::new(((max.z - min.z) * 0.5).abs(), ((max.y - min.y) * 0.5).abs(), ((max.x - min.x) * 0.5).abs());
    // source computes hz, hy, hx in that order and stores half.x=hx, half.y=hy, half.z=hz
    let half = Vec3::new(half.z, half.y, half.x);
    let center_offset = Vec3::new(max.x - half.x, max.y - half.y, max.z - half.z);
    Bounds { min, max, half, center_offset }
}

/// One work-list entry.
#[derive(Clone, Debug, Default)]
pub struct WorkItem {
    /// First object present.
    pub has_first: bool,
    /// Second (geometry) object present.
    pub has_second: bool,
    /// Geometry vertices.
    pub vertices: Vec<Vec3>,
}

/// Result of processing the list.
#[derive(Clone, Debug, Default)]
pub struct BuildOutcome {
    /// Shape placements: (center, half) per processed entry.
    pub shapes: Vec<(Vec3, Vec3)>,
    /// Indices removed from the list (processed entries), in visit order.
    pub removed: Vec<usize>,
    /// Whether the one-time update seam fired.
    pub updated_once: bool,
}

/// 0x00466330 trace: only when the global list exists; iterates with
/// next captured before processing; entries with both objects are built
/// (event order in `log`) and removed; position = (bounds x, bounds y, cell z).
pub fn build_water(list_present: bool, position: Vec3, items: &[WorkItem], global_ref_present: bool, log: &mut Vec<&'static str>) -> BuildOutcome {
    let mut out = BuildOutcome::default();
    if !list_present { return out; }
    for (idx, work) in items.iter().enumerate() {
        if work.has_first && work.has_second {
            log.push("name_first"); log.push("name_second"); log.push("make_reference");
            log.push("attach_property"); log.push("init_first"); log.push("make_material");
            log.push("attach_material"); log.push("set_reference_target"); log.push("make_root");
            log.push("set_root"); log.push("copy_position_to_root_and_reference");
            let b = compute_bounds(&work.vertices);
            let center = Vec3::new(b.center_offset.x + position.x, b.center_offset.y + position.y, b.center_offset.z + position.z);
            log.push("make_shape"); log.push("set_shape_position"); log.push("make_holder");
            log.push("make_object"); log.push("attach_object_to_root"); log.push("attach_first_to_object");
            log.push("update_root"); log.push("add_reference_to_cell"); log.push("reference_release");
            out.shapes.push((center, b.half));
            if global_ref_present && !out.updated_once {
                log.push("reference_update_once");
                out.updated_once = true;
            }
            log.push("destroy_work"); log.push("free_work"); log.push("remove_node");
            out.removed.push(idx);
        }
    }
    out
}
