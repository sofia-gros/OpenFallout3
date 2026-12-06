//! Band C drafts. Seams are closures; no values invented.
use crate::band_a::Point3;

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct LockState {
    pub count: i32,
    pub owner: i32,
}

/// Canon lock release (0x006082a0 helper type): decrement; on zero,
/// exchange owner back to 0 through the seam.
pub fn lock_unlock(lock: &mut LockState, log: &mut dyn FnMut(&str), exchange: &mut dyn FnMut(i32, i32, i32)) {
    log("unlock");
    lock.count -= 1;
    if lock.count == 0 {
        let previous = lock.owner;
        exchange(previous, 0, previous);
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct KeyEntry {
    pub id: usize,
    pub kind00: i32,
    pub state04: i32,
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct LinkTarget {
    pub flag04: u8,
    pub flag64: u8,
    pub owner_id: i32,
}

/// Canon 0x006082a0: find a matching location pair under lock, else
/// create and register a new pair.
#[allow(clippy::too_many_arguments)]
pub fn find_or_create_pair(
    target: &mut LinkTarget,
    lock: &mut LockState,
    keys: &[KeyEntry],
    acquire: &mut dyn FnMut(&mut LockState),
    unlock_log: &mut dyn FnMut(&str),
    exchange: &mut dyn FnMut(i32, i32, i32),
    near_first: &mut dyn FnMut(usize) -> bool,
    near_second: &mut dyn FnMut(usize) -> bool,
    copy_from_source: &mut dyn FnMut(usize),
    create_pair: &mut dyn FnMut(i32) -> (i32, i32),
    add_link: &mut dyn FnMut(i32),
    add_key: &mut dyn FnMut(i32, i32),
) -> i32 {
    acquire(lock);
    for key in keys {
        if key.kind00 == 2 && near_first(key.id) && near_second(key.id) {
            let mut state = key.state04;
            match state {
                0 => target.flag04 = 1,
                1 => copy_from_source(key.id),
                2 => {}
                _ => state = 2,
            }
            lock_unlock(lock, unlock_log, exchange);
            return state;
        }
    }
    let (big, small) = create_pair(target.owner_id);
    add_link(big);
    add_key(small, big);
    lock_unlock(lock, unlock_log, exchange);
    target.flag64 = 1;
    0
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct RayOutput {
    pub field50: i32,
    pub field14: i32,
    pub field40: i32,
    pub field20: i32,
    pub hit_fraction: f32,
}

impl RayOutput {
    pub fn reset(&mut self) {
        self.field50 = 0;
        self.field14 = -1;
        self.field40 = 0;
        self.field20 = -1;
        self.hit_fraction = 1.0;
    }
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct RayResult {
    pub hit: RayOutput,
    pub field04: f32,
}

impl RayResult {
    pub fn reset(&mut self) {
        self.hit.reset();
        self.field04 = 1.0;
    }
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Walker {
    pub count: i32,
    pub near8c: f32,
    pub reach90: f32,
    pub output: RayOutput,
    pub result: RayResult,
}

pub fn point_sub(a: Point3, b: Point3) -> Point3 {
    Point3 { x: a.x - b.x, y: a.y - b.y, z: a.z - b.z }
}
pub fn point_add(a: Point3, b: Point3) -> Point3 {
    Point3 { x: a.x + b.x, y: a.y + b.y, z: a.z + b.z }
}
pub fn point_scale(a: Point3, s: f32) -> Point3 {
    Point3 { x: a.x * s, y: a.y * s, z: a.z * s }
}

/// Canon conversion factor literal from the 0x00603ee0 body.
pub const CONVERT_SCALE: f32 = 0.14287673;

pub fn convert_point(p: Point3) -> crate::band_a::Vec4 {
    crate::band_a::Vec4 {
        x: (p.x as f64 * CONVERT_SCALE as f64) as f32,
        y: (p.y as f64 * CONVERT_SCALE as f64) as f32,
        z: (p.z as f64 * CONVERT_SCALE as f64) as f32,
        w: 0.0, // canon copies an uninitialised w; see MAPPING UB notes
    }
}

/// Canon 0x00603ee0: cast along from->to (both lifted by offset*reach);
/// on miss, retry downwards from `to`; on hit, interpolate the hit point.
pub fn walk_ray(
    walker: &mut Walker,
    from: &Point3,
    to: &Point3,
    offset_vec: Point3,
    hit: &mut Point3,
    set_from: &mut dyn FnMut(crate::band_a::Vec4),
    set_to: &mut dyn FnMut(Point3),
    cast: &mut dyn FnMut(&mut Walker) -> bool,
) -> bool {
    let s = walker.reach90;
    let start = point_add(*from, point_scale(offset_vec, s));
    let end = point_add(*to, point_scale(offset_vec, s));
    walker.output.reset();
    walker.result.reset();
    walker.count += 1;
    set_from(convert_point(start));
    set_to(end);
    if !cast(walker) {
        walker.count += 1;
        let down = point_sub(end, point_scale(offset_vec, walker.near8c + walker.reach90));
        walker.output.reset();
        walker.result.reset();
        set_from(convert_point(end));
        set_to(down);
        if cast(walker) {
            *hit = point_add(end, point_scale(point_sub(down, end), walker.result.hit.hit_fraction));
            return true;
        }
    }
    false
}

pub fn point_dot(a: Point3, b: Point3) -> f32 {
    a.x * b.x + a.y * b.y + a.z * b.z
}
pub fn point_cross(a: Point3, b: Point3) -> Point3 {
    Point3 { x: a.y * b.z - a.z * b.y, y: a.z * b.x - a.x * b.z, z: a.x * b.y - a.y * b.x }
}
pub fn point_length(a: Point3) -> f32 {
    (a.x * a.x + a.y * a.y + a.z * a.z).sqrt()
}
pub fn point_unitize(a: &mut Point3) {
    let len = point_length(*a);
    if len > 1e-06 {
        let recip = 1.0 / len;
        a.x *= recip;
        a.y *= recip;
        a.z *= recip;
    } else {
        *a = Point3 { x: 0.0, y: 0.0, z: 0.0 };
    }
}

/// Working set for canon 0x0060ca00 (path-smoothing corner adjustment).
pub struct Smoother<'a> {
    pub bases: &'a mut [Point3],
    pub positions: &'a mut [Point3],
    pub directions: &'a mut [Point3],
    pub infos: &'a [u32],
    pub edge_first_base: Point3,
    pub edge_second_base: Point3,
    pub bounds_active_prev: bool,
    pub bounds_active_cur: bool,
}

/// Canon 0x0060ca00: adjust one vertex; returns the next index to process
/// (index + 2 on the wide-angle branch, index + 1 otherwise).
#[allow(clippy::too_many_arguments)]
pub fn smooth_vertex(
    sm: &mut Smoother,
    index: usize,
    distance: f32,
    left_edge: bool,
    zero_const: Point3,
    up_const: Point3,
    move_vertex: &mut dyn FnMut(usize, bool, Point3, Point3),
    check_vertex: &mut dyn FnMut(Point3, Point3, u32, Point3, Point3, Point3) -> bool,
    segments_cross: &mut dyn FnMut(Point3, Point3, Point3, Point3) -> bool,
) -> usize {
    let cur = sm.bases[index];
    let mut last_vec = point_sub(sm.bases[index - 1], cur);
    let mut next_vec = point_sub(sm.bases[index + 1], cur);
    if last_vec == zero_const && index > 1 {
        last_vec = point_sub(sm.bases[index - 2], cur);
    }
    if next_vec == zero_const && index < sm.bases.len() - 2 {
        next_vec = point_sub(sm.bases[index + 2], cur);
    }
    last_vec.z = 0.0;
    next_vec.z = 0.0;
    point_unitize(&mut last_vec);
    point_unitize(&mut next_vec);
    let normal_next = point_cross(next_vec, up_const);
    let normal_last = point_cross(last_vec, up_const);
    let y = point_dot(last_vec, normal_next);
    let x = point_dot(last_vec, next_vec);
    // Canon literal 3.1415927410125732 is exactly f32 pi widened to double,
    // and canon atan2 here is the float overload: subtract in double after
    // an f32 atan2, so atan2(0, -1) cancels the constant exactly.
    let angle = ((3.1415927410125732f64 - y.atan2(x) as f64) * 0.5) as f32;
    let delta = angle.tan() * distance;
    let edge = if left_edge {
        point_sub(sm.edge_second_base, sm.edge_first_base)
    } else {
        point_sub(sm.edge_first_base, sm.edge_second_base)
    };
    if x >= 0.800000011920929f32 && point_dot(normal_last, edge) * point_dot(normal_next, edge) > 0.0 {
        let (prev_new, new_loc) = if left_edge {
            (
                point_sub(point_sub(cur, point_scale(normal_last, distance)), point_scale(last_vec, distance * 1.5)),
                point_sub(point_add(cur, point_scale(normal_next, distance)), point_scale(next_vec, distance * 1.5)),
            )
        } else {
            (
                point_sub(point_add(cur, point_scale(normal_last, distance)), point_scale(last_vec, distance * 1.5)),
                point_sub(point_sub(cur, point_scale(normal_next, distance)), point_scale(next_vec, distance * 1.5)),
            )
        };
        move_vertex(index, left_edge, prev_new, new_loc);
        return index + 2;
    }
    let direction = if left_edge {
        point_add(point_scale(next_vec, delta), point_scale(normal_next, distance))
    } else {
        point_sub(
            point_scale(Point3 { x: -next_vec.x, y: -next_vec.y, z: -next_vec.z }, delta),
            point_scale(normal_next, distance),
        )
    };
    sm.directions[index] = direction;
    let check = if sm.bounds_active_prev && sm.bounds_active_cur {
        check_vertex(cur, sm.positions[index], sm.infos[index], direction, sm.positions[index - 1], sm.bases[index + 1])
    } else {
        sm.positions[index] = point_add(cur, direction);
        true
    };
    if check && segments_cross(sm.positions[index - 1], sm.bases[index - 1], sm.positions[index], sm.bases[index]) {
        let delta2 = point_sub(sm.positions[index], sm.positions[index - 1]);
        let center = point_scale(point_add(sm.positions[index - 1], sm.positions[index]), 0.5);
        sm.positions[index - 1] = point_add(center, point_scale(delta2, 0.01));
        sm.positions[index] = point_sub(center, point_scale(delta2, 0.01));
    }
    index + 1
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct LightRig {
    pub primary: Option<usize>,
    pub secondary: Option<usize>,
}

/// Canon 0x00617d40: build a directional-light node under context 13;
/// node scale derives from the global resolution seams.
#[allow(clippy::too_many_arguments)]
pub fn build_light(
    rig: &mut LightRig,
    parent: usize,
    vertical: f32,
    first: bool,
    name_a: u32,
    name_b: u32,
    name_c: u32,
    factor_const: f32,
    double_const: f64,
    set_context: &mut dyn FnMut(i32) -> i32,
    restore_context: &mut dyn FnMut(i32),
    create_node: &mut dyn FnMut(u16) -> usize,
    create_light: &mut dyn FnMut() -> usize,
    set_name: &mut dyn FnMut(usize, u32),
    bump_field_a8: &mut dyn FnMut(usize),
    set_color: &mut dyn FnMut(usize, f32, f32, f32),
    light_attach_to: &mut dyn FnMut(usize, usize),
    attach: &mut dyn FnMut(usize, usize, bool),
    width_global: &mut dyn FnMut() -> i32,
    height_global: &mut dyn FnMut() -> i32,
    set_scale: &mut dyn FnMut(usize, f32),
    set_translation: &mut dyn FnMut(usize, f32, f32, f32),
) {
    let previous = set_context(13);
    let node = create_node(0);
    let mut vertical = vertical;
    if first {
        rig.primary = Some(node);
        set_name(node, name_a);
    } else {
        rig.secondary = Some(node);
        set_name(node, name_b);
        vertical -= 20.0;
    }
    let light = create_light();
    set_name(light, name_c);
    bump_field_a8(light);
    set_color(light, 1.0, 1.0, 1.0);
    light_attach_to(light, node);
    attach(node, light, true);
    let width = width_global() as f32;
    let mut factor = 1.0f32;
    let aspect = height_global() as f32 / width;
    if aspect != 0.75 {
        factor = factor_const;
    }
    if width != 1280.0 {
        factor = (double_const / width as f64 * factor as f64) as f32;
    }
    set_scale(node, factor.abs());
    set_translation(node, 0.0, vertical, 0.0);
    attach(parent, node, true);
    restore_context(previous);
}
