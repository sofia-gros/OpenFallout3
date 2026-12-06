// 0056dba0: reposition a physics wrapper after load. Early return when the
// wrapper is absent or its disabled flag (bit 5) is set. The refr is resolved
// from the body collidable pointer (body + 0x10) or null. The wrapper
// transform is converted (rotation via the matrix-copy seam, translation
// scaled by the f64 seam constant per component, cast to f32), a ground-snap
// seam produces pos, and offset = pos - nt.trans. A constraint scan marks the
// body constrained when any constraint type differs from 11 (scan breaks at
// the loop top once constrained). Constrained: connected entities are
// collected, their broadphase AABBs are unioned into a sentinel-initialised
// total (max included before min, per entity), offset.z grows by the total
// height, and every entity's wrapper is repositioned at the freshly fetched
// transform plus offset (appended to out first when it is not the wrapper
// itself) and given the seam z velocity and zero angular velocity. A ready
// refr then forwards its resolved value to its process. Not constrained: the
// wrapper alone is lifted by fabs(bottom) + top of its own AABB (z, scaled)
// and given the seam z velocity only.

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Vec4 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Point3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl std::ops::Add for Point3 {
    type Output = Point3;
    fn add(self, o: Point3) -> Point3 {
        Point3 { x: self.x + o.x, y: self.y + o.y, z: self.z + o.z }
    }
}

impl std::ops::Sub for Point3 {
    type Output = Point3;
    fn sub(self, o: Point3) -> Point3 {
        Point3 { x: self.x - o.x, y: self.y - o.y, z: self.z - o.z }
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Aabb {
    pub min: Vec4,
    pub max: Vec4,
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Transform4 {
    pub col0: Vec4,
    pub col1: Vec4,
    pub col2: Vec4,
    pub trans: Vec4,
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct NiTransform {
    pub rot: [f32; 9],
    pub trans: Point3,
}

/// Seam-supplied constants; values are never invented here.
#[derive(Clone, Copy)]
pub struct Consts {
    pub hk_to_ni: f64,
    pub ni_to_hk: f64,
    pub vel_z: f32,
    pub aabb_sentinel_min: f32,
    pub aabb_sentinel_max: f32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Entity {
    /// Value identifying the handle field at entity byte offset 0x24.
    pub handle: u32,
    pub user_data: Option<usize>,
}

pub struct Collected {
    pub entities: Vec<Entity>,
    /// Heap capacity (element count) when the local array left local
    /// storage; None while it stayed in local storage.
    pub heap_capacity: Option<u32>,
}

pub struct OutArray {
    pub items: Vec<Entity>,
    pub capacity: u32,
}

impl OutArray {
    pub fn new(capacity: u32) -> OutArray {
        OutArray { items: Vec::new(), capacity }
    }
}

pub trait Host {
    fn is_disabled(&mut self, w: usize) -> bool;
    fn body_of(&mut self, w: usize) -> Option<usize>;
    fn resolve_refr(&mut self, collidable_body: Option<usize>) -> Option<usize>;
    fn get_transform(&mut self, w: usize) -> Transform4;
    fn matrix_convert(&mut self, src: &Transform4) -> [f32; 9];
    fn ground_snap(&mut self, refr: Option<usize>, from: Point3) -> Point3;
    fn constraint_count(&mut self, body: usize) -> i32;
    fn constraint_type(&mut self, body: usize, index: i32) -> i32;
    fn collect_entities(&mut self, body: usize) -> Collected;
    fn broadphase_aabb(&mut self, entity_handle: u32) -> Aabb;
    fn set_position(&mut self, target: Option<usize>, v: Vec4);
    fn wrapper_body(&mut self, w: usize) -> Option<usize>;
    fn mark(&mut self, w: usize);
    fn wake(&mut self, body: usize);
    fn set_linear(&mut self, body: usize, v: Vec4);
    fn set_angular(&mut self, body: usize, v: Vec4);
    fn own_aabb(&mut self, w: usize) -> Aabb;
    fn refr_ready(&mut self, r: usize) -> bool;
    fn refr_value(&mut self, r: usize) -> i32;
    fn refr_resolve(&mut self, r: usize, value: i32) -> i32;
    fn refr_notify(&mut self, r: usize, value: i32);
    /// Grow seam for the out array; element size in bytes; returns the new
    /// capacity.
    fn grow_out(&mut self, element_size: u32) -> u32;
    /// Thread-memory free seam for the local array destructor.
    fn free_local(&mut self, bytes: u32, memory_class: u32);
}

fn havok_to_ni<H: Host>(host: &mut H, k: &Consts, src: &Transform4) -> NiTransform {
    let rot = host.matrix_convert(src);
    NiTransform {
        rot,
        trans: Point3 {
            x: (src.trans.x as f64 * k.hk_to_ni) as f32,
            y: (src.trans.y as f64 * k.hk_to_ni) as f32,
            z: (src.trans.z as f64 * k.hk_to_ni) as f32,
        },
    }
}

fn set_position_ni<H: Host>(host: &mut H, k: &Consts, target: Option<usize>, pos: Point3) {
    // Canon leaves the w component uninitialised; the model passes 0.0
    // (recorded in MAPPING.md, not reproduced).
    let v = Vec4 {
        x: (pos.x as f64 * k.ni_to_hk) as f32,
        y: (pos.y as f64 * k.ni_to_hk) as f32,
        z: (pos.z as f64 * k.ni_to_hk) as f32,
        w: 0.0,
    };
    host.set_position(target, v);
}

fn set_linear_velocity<H: Host>(host: &mut H, target: Option<usize>, v: Vec4) {
    let body = target.and_then(|w| host.wrapper_body(w));
    if let Some(body) = body {
        host.mark(target.unwrap());
        host.wake(body);
        host.set_linear(body, v);
        host.mark(target.unwrap());
    }
}

fn set_angular_velocity<H: Host>(host: &mut H, target: Option<usize>, v: Vec4) {
    let body = target.and_then(|w| host.wrapper_body(w));
    if let Some(body) = body {
        host.mark(target.unwrap());
        host.wake(body);
        host.set_angular(body, v);
        host.mark(target.unwrap());
    }
}

fn append<H: Host>(host: &mut H, out: &mut OutArray, item: Entity) {
    if out.items.len() as u32 == (out.capacity & 0x3fff_ffff) {
        out.capacity = host.grow_out(4);
    }
    out.items.push(item);
}

fn set_min4(d: &mut Vec4, a: Vec4, b: Vec4) {
    d.x = if a.x < b.x { a.x } else { b.x };
    d.y = if a.y < b.y { a.y } else { b.y };
    d.z = if a.z < b.z { a.z } else { b.z };
    d.w = if a.w < b.w { a.w } else { b.w };
}

fn set_max4(d: &mut Vec4, a: Vec4, b: Vec4) {
    d.x = if a.x > b.x { a.x } else { b.x };
    d.y = if a.y > b.y { a.y } else { b.y };
    d.z = if a.z > b.z { a.z } else { b.z };
    d.w = if a.w > b.w { a.w } else { b.w };
}

fn include_point(total: &mut Aabb, p: Vec4) {
    let (mn, mx) = (total.min, total.max);
    set_min4(&mut total.min, mn, p);
    set_max4(&mut total.max, mx, p);
}

pub fn reposition_0056dba0<H: Host>(
    host: &mut H,
    k: &Consts,
    wrapper: Option<usize>,
    out: &mut OutArray,
) {
    let Some(w) = wrapper else { return };
    if host.is_disabled(w) {
        return;
    }
    let body = host.body_of(w);
    let refr = host.resolve_refr(body);
    let t = host.get_transform(w);
    let mut nt = havok_to_ni(host, k, &t);
    let mut pos = host.ground_snap(refr, nt.trans);
    let mut offset = pos - nt.trans;
    // Canon dereferences the body here even when absent (UB, not
    // reproduced); the model treats an absent body as a count of zero.
    let count = body.map(|b| host.constraint_count(b)).unwrap_or(0);
    let mut constrained = false;
    let mut idx = 0;
    while idx < count {
        if constrained {
            break;
        }
        let ty = host.constraint_type(body.unwrap(), idx);
        constrained = ty != 11;
        idx += 1;
    }
    if constrained {
        let b = body.unwrap();
        let collected = host.collect_entities(b);
        let entities = &collected.entities;
        let mut total = Aabb {
            min: Vec4 {
                x: k.aabb_sentinel_min,
                y: k.aabb_sentinel_min,
                z: k.aabb_sentinel_min,
                w: k.aabb_sentinel_min,
            },
            max: Vec4 {
                x: k.aabb_sentinel_max,
                y: k.aabb_sentinel_max,
                z: k.aabb_sentinel_max,
                w: k.aabb_sentinel_max,
            },
        };
        for e in entities {
            let aabb = host.broadphase_aabb(e.handle);
            include_point(&mut total, aabb.max);
            include_point(&mut total, aabb.min);
        }
        offset.z += total.max.z - total.min.z;
        for e in entities {
            let t2 = host.get_transform(w);
            nt = havok_to_ni(host, k, &t2);
            let p = nt.trans + offset;
            let other = e.user_data;
            if Some(w) != other {
                append(host, out, *e);
            }
            set_position_ni(host, k, other, p);
            let lin = Vec4 { x: 0.0, y: 0.0, z: k.vel_z, w: 0.0 };
            let ang = Vec4 { x: 0.0, y: 0.0, z: 0.0, w: 0.0 };
            set_linear_velocity(host, other, lin);
            set_angular_velocity(host, other, ang);
        }
        if let Some(r) = refr {
            if host.refr_ready(r) {
                let value = host.refr_value(r);
                let resolved = host.refr_resolve(r, value);
                host.refr_notify(r, resolved);
            }
        }
        if let Some(cap) = collected.heap_capacity {
            host.free_local(cap * 4, 0x17);
        }
    }
    if !constrained {
        let aabb = host.own_aabb(w);
        let bottom = (aabb.min.z as f64 * k.hk_to_ni) as f32;
        let top = (aabb.max.z as f64 * k.hk_to_ni) as f32;
        let lift = bottom.abs() + top;
        pos.z += lift;
        set_position_ni(host, k, Some(w), pos);
        let lin = Vec4 { x: 0.0, y: 0.0, z: k.vel_z, w: 0.0 };
        set_linear_velocity(host, Some(w), lin);
    }
}
