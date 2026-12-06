//! m09: 0x0046b830 (decal spray / impact task update).
use crate::reatk_b1_460000e::m01::Vec3;

/// Decal color from a packed color (channels / 255).
pub fn decal_color(packed: u32) -> Vec3 {
    Vec3::new(
        ((packed & 255) as u8) as f32 / 255.0,
        (((packed as u16) >> 8) & 255) as f32 / 255.0,
        ((packed >> 16) as u8) as f32 / 255.0,
    )
}

/// One ray hit.
#[derive(Clone, Debug, Default)]
pub struct Hit {
    /// Body present.
    pub has_body: bool,
    /// Shape keys (-1 terminates the scan, max 8).
    pub keys: [i32; 8],
    /// Shape present for the body.
    pub has_shape: bool,
    /// Material for the scanned key (seam result).
    pub material: u32,
    /// Hit fraction along the ray.
    pub fraction: f32,
    /// Hit normal.
    pub normal: Vec3,
    /// Filter group (1 = landscape).
    pub filter_group: u32,
    /// Target reference present.
    pub has_target: bool,
    /// Target has a parent (landscape: replaced by parent).
    pub target_has_parent: bool,
    /// Object present (non-landscape gate).
    pub has_object: bool,
    /// Object form type allowed.
    pub object_allowed: bool,
}

/// Impact task state and seam observations.
#[derive(Clone, Debug, Default)]
pub struct ImpactState {
    /// Console visible.
    pub console_visible: bool,
    /// Start-menu flag set.
    pub start_menu: bool,
    /// Reference has parent cell.
    pub has_parent_cell: bool,
    /// Reference has 3D.
    pub has_3d: bool,
    /// Remaining sprays.
    pub remaining: i32,
    /// Impact data present.
    pub has_impact: bool,
    /// Reference age.
    pub age: f32,
    /// Reference lifetime.
    pub lifetime: f32,
    /// Finished flag.
    pub finished: bool,
    /// Direction row (unitized in the call).
    pub direction: Vec3,
    /// Origin (3D translate).
    pub origin: Vec3,
    /// Impact min/max width.
    pub width_range: (f32, f32),
    /// World present.
    pub has_world: bool,
    /// Ray distance global.
    pub ray_distance: f32,
    /// Drop global.
    pub drop_global: f32,
    /// Debug-line global (> 0 draws).
    pub debug_global: i32,
    /// Ray hits in order.
    pub hits: Vec<Hit>,
    /// Impact texture present.
    pub has_texture: bool,
    /// Packed impact color.
    pub color_packed: u32,
    /// Decals placed: (position, radius, rotation, color).
    pub placed: Vec<(Vec3, f32, u8, Vec3)>,
}

/// Floor to integer (source floor helper on a float).
pub fn floor_f(v: f32) -> f32 { v.floor() }

/// 0x0046b830 trace. `rand` is the random-float seam (min, max) -> value,
/// called in source order: radius, end jitter x/y/z, decal rotation.
pub fn update_impact(s: &mut ImpactState, log: &mut Vec<&'static str>, rand: &mut dyn FnMut(f32, f32) -> f32) {
    if s.console_visible || s.start_menu { return; }
    if !s.has_parent_cell || !s.has_3d {
        s.finished = true;
        return;
    }
    if !(s.remaining > 0 && s.has_impact && s.age <= s.lifetime) {
        s.finished = true;
        return;
    }
    let mut direction = s.direction;
    direction.unitize();
    let origin = s.origin;
    let radius = rand(s.width_range.0, s.width_range.1);
    log.push("create_splatter");
    log.push("splatter_unk_0");
    log.push("splatter_layer_8");
    log.push("splatter_layer_29");
    if !s.has_world { return; }
    log.push("splatter_set_world");
    let distance = s.ray_distance;
    let mut end = origin.add(direction.scale(distance));
    end.x += rand(-20.0, 20.0);
    end.y += rand(-20.0, 20.0);
    end.z += rand(-20.0, 20.0);
    let drop = -s.drop_global * (s.age / s.lifetime);
    end.z += drop;
    if s.debug_global > 0 { log.push("debug_line"); }
    log.push("ray_setup");
    let mut placed = false;
    for hit in s.hits.clone() {
        if placed { break; }
        if !hit.has_body { continue; }
        let mut _key: i32 = -1;
        for ki in 0..8 {
            if hit.keys[ki] == -1 { break; }
            _key = hit.keys[ki];
        }
        let _ = hit.material;
        if !hit.has_shape { continue; }
        if !s.has_texture { continue; }
        let position = origin.add(end.add(origin.scale(-1.0)).scale(hit.fraction));
        let landscape = hit.filter_group == 1;
        if !landscape && (!hit.has_object || !hit.object_allowed) { continue; }
        if !hit.has_target && landscape { continue; }
        let rotation = floor_f(rand(0.0, 4.0)) as u8;
        let color = decal_color(s.color_packed);
        s.placed.push((position, radius, rotation, color));
        log.push("add_decal");
        placed = true;
    }
    if placed { s.remaining -= 1; }
}
