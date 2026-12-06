//! Band A drafts (151..=250 band, group A). Seams are closures; no values invented.
//! Evidence addresses are given in comments per function.

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Point3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Vec4 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

impl Point3 {
    pub fn scaled(&self, factor: f64) -> Vec4 {
        Vec4 {
            x: (self.x as f64 * factor) as f32,
            y: (self.y as f64 * factor) as f32,
            z: (self.z as f64 * factor) as f32,
            // Canon leaves w unwritten (uninitialised); modelled as 0. See MAPPING UB notes.
            w: 0.0,
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct ResetState {
    pub scale: f32,
    pub field14: i32,
    pub field20: i32,
    pub field40: i32,
    pub field50: i32,
}

impl ResetState {
    pub fn reset(&mut self, sentinel: i32, zero: i32) {
        self.scale = 1.0;
        self.field50 = zero;
        self.field40 = zero;
        self.field14 = sentinel;
        self.field20 = sentinel;
    }
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct OtherSide {
    pub value: f32,
    pub state: ResetState,
}

impl OtherSide {
    pub fn reset(&mut self, sentinel: i32, zero: i32) {
        self.state.reset(sentinel, zero);
        self.value = 1.0;
    }
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct ApplyOwner {
    pub state: ResetState,
    pub other: OtherSide,
    pub position: Vec4,
    pub revision: u32,
}

/// Canon 0x00604200: reset both states, bump revision, place scaled point,
/// notify, then return the negation of the apply result.
pub fn apply_movement(
    owner: &mut ApplyOwner,
    point: &Point3,
    scale_factor: f64,
    argument: u32,
    notify: &mut dyn FnMut(u32),
    apply: &mut dyn FnMut() -> u8,
) -> bool {
    owner.state.reset(-1, 0);
    owner.other.reset(-1, 0);
    owner.revision = owner.revision.wrapping_add(1);
    owner.position = point.scaled(scale_factor);
    notify(argument);
    apply() == 0
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct BoundResult {
    pub center: Point3,
    pub radius: f32,
}

/// Canon 0x00611b60: min/max sweep with the exact `!(a < b)` update form,
/// span halved (double factor seam) added to lower, radius from the
/// remaining span length in double precision plus a seam extra radius.
pub fn compute_bounds(
    entries: &[Point3],
    lower_const: f32,
    upper_const: f32,
    half_factor: f64,
    extra_radius: f32,
) -> BoundResult {
    let mut lower = Point3 { x: lower_const, y: lower_const, z: lower_const };
    let mut upper = Point3 { x: upper_const, y: upper_const, z: upper_const };
    for entry in entries {
        let value = entry.x;
        if !(lower.x < value) {
            lower.x = value;
        }
        let value = entry.x;
        if !(upper.x > value) {
            upper.x = value;
        }
        let value = entry.y;
        if !(lower.y < value) {
            lower.y = value;
        }
        let value = entry.y;
        if !(upper.y > value) {
            upper.y = value;
        }
        let value = entry.z;
        if !(lower.z < value) {
            lower.z = value;
        }
        let value = entry.z;
        if !(upper.z > value) {
            upper.z = value;
        }
    }
    let span = Point3 { x: upper.x - lower.x, y: upper.y - lower.y, z: upper.z - lower.z };
    lower.x += (span.x as f64 * half_factor) as f32;
    lower.y += (span.y as f64 * half_factor) as f32;
    lower.z += (span.z as f64 * half_factor) as f32;
    let center = lower;
    let dx = (upper.x - lower.x) as f64;
    let dy = (upper.y - lower.y) as f64;
    let dz = (upper.z - lower.z) as f64;
    let squared = (dx * dx + dy * dy + dz * dz) as f32;
    BoundResult { center, radius: squared.sqrt() + extra_radius }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct SessionObject {
    pub id: usize,
    pub flag28: u8,
    pub has_values: bool,
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct SessionCfg {
    pub flag168: u8,
    pub stored: Option<usize>,
    pub alt: Option<usize>,
}

/// Canon 0x0061eb80: attach/detach a session object with the exact branch
/// and call order of the original.
#[allow(clippy::too_many_arguments)]
pub fn set_session_object(
    cfg: &mut SessionCfg,
    object: Option<SessionObject>,
    hide: &mut dyn FnMut(usize),
    show: &mut dyn FnMut(usize),
    set_values: &mut dyn FnMut(u32, f32, i32),
    detach: &mut dyn FnMut(usize, i32),
    release: &mut dyn FnMut(usize),
    disable: &mut dyn FnMut(usize, i32),
) {
    match object {
        Some(obj) => {
            if obj.flag28 == 0 {
                hide(obj.id);
            }
            show(obj.id);
            cfg.flag168 = 1;
            if obj.has_values {
                set_values(0xfa3, 0.0, 1);
            }
        }
        None => {
            if let Some(stored) = cfg.stored {
                detach(stored, 0);
                release(stored);
                if cfg.stored.is_some() && cfg.stored != cfg.alt {
                    disable(stored, 1);
                }
            }
            cfg.flag168 = 0;
        }
    }
    cfg.stored = object.map(|o| o.id);
}

/// Canon 0x00615df0: read value then key; route through the tree when a
/// node matches, otherwise optionally store the object.
pub fn route_object(
    has_tree: bool,
    save: bool,
    value: &mut dyn FnMut() -> i32,
    key: &mut dyn FnMut() -> i32,
    find: &mut dyn FnMut(i32) -> bool,
    apply: &mut dyn FnMut(i32, i32),
    add: &mut dyn FnMut(),
) {
    let value = value();
    let key = key();
    if has_tree {
        if find(key) {
            apply(value, 1);
            return;
        }
    }
    if save {
        add();
    }
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct RatioTarget {
    pub field_f0: f32,
    pub field_f4: f32,
    pub field_f8: f32,
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct RatioOwner {
    pub start50: u32,
    pub mode58: i32,
    pub has_node: bool,
    pub target: Option<RatioTarget>,
}

/// Canon 0x00616d40: elapsed-count ratio written into the node target,
/// with the mode switch producing the direction pair.
pub fn update_ratio(
    owner: &mut RatioOwner,
    axis_const: f32,
    now_global: &mut dyn FnMut() -> u32,
    read_total: &mut dyn FnMut() -> u32,
    reset: &mut dyn FnMut(),
) {
    let count = now_global().wrapping_sub(owner.start50);
    if !owner.has_node {
        return;
    }
    if owner.target.is_none() {
        return;
    }
    let total = read_total();
    if count > total {
        reset();
        return;
    }
    let pair = match owner.mode58 {
        1 => (axis_const, 0.0),
        2 => (0.0, 0.0),
        3 => (axis_const, axis_const),
        4 => (0.0, axis_const),
        _ => (0.0, 0.0),
    };
    let ratio = count as f32 / total as f32;
    let target = owner.target.as_mut().expect("checked above");
    target.field_f0 = pair.0;
    target.field_f4 = pair.1;
    target.field_f8 = ratio;
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RequestKind {
    Base,
    Cover,
    ClosePoint,
    Flee,
    Hide,
    LineOfSight,
    OptimalLocation,
    CoveredMove,
}

/// Canon 0x00601220: request factory; type 6 and unknown types yield none.
pub fn create_request(request_type: u32) -> Option<RequestKind> {
    match request_type {
        0 => Some(RequestKind::Base),
        1 => Some(RequestKind::Cover),
        2 => Some(RequestKind::ClosePoint),
        3 => Some(RequestKind::Flee),
        4 => Some(RequestKind::Hide),
        5 => Some(RequestKind::LineOfSight),
        7 => Some(RequestKind::OptimalLocation),
        8 => Some(RequestKind::CoveredMove),
        _ => None,
    }
}

/// Canon 0x0061abe0: set the thread tag to 13 for one tagged call (2, 1),
/// restoring the previous tag afterwards.
pub fn tagged_call(tag: &mut i32, call: &mut dyn FnMut(i32, i32, i32)) {
    let saved = *tag;
    *tag = 13;
    call(*tag, 2, 1);
    *tag = saved;
}
