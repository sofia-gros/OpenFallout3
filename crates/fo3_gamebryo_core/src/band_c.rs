//! Band C: proximity/range checks 0x005a6170, 0x005a7e10, 0x005a5bd0.
//! References are ids; 0 = absent. Cell interior test is flags & 1.

pub type RefId = u32;

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Point3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

// ---- 0x005a6170: package proximity ---------------------------------------
// Trace: no target -> false. Target cell nulled when present but not
// interior. Same-space: neither interior -> worlds must match; actor
// interior -> cells must equal. A location check result overrides.
// Negative radius: location radius, fallback + location ref radius,
// then the global default. Distance is the truncated 2D (x,y) length.
pub trait ProximitySeams {
    fn target_of(&mut self, actor: RefId) -> RefId;
    fn world_of(&mut self, r: RefId) -> RefId; // method on the ref
    fn actor_world(&mut self, actor: RefId) -> RefId;
    fn cell_of(&mut self, r: RefId) -> RefId;
    fn actor_cell(&mut self, actor: RefId) -> RefId;
    fn cell_interior(&mut self, cell: RefId) -> bool;
    fn has_location(&mut self) -> bool;
    fn location_check(&mut self, actor: RefId, target: RefId) -> Option<bool>;
    fn location_radius(&mut self) -> i32;
    fn radius_fallback_call(&mut self);
    fn location_ref_radius(&mut self, actor: RefId) -> Option<i32>;
    fn default_radius_setting(&mut self) -> i32;
    fn package_position(&mut self, actor: RefId) -> Point3;
    fn position_of(&mut self, r: RefId) -> Point3;
}

pub fn package_proximity<S: ProximitySeams>(actor: RefId, radius_in: f32, seams: &mut S) -> bool {
    let mut radius = radius_in;
    let target = seams.target_of(actor);
    if target == 0 {
        return false;
    }
    let target_world = seams.world_of(target);
    let mut target_cell = seams.cell_of(target);
    if target_cell != 0 && !seams.cell_interior(target_cell) {
        target_cell = 0;
    }
    let actor_world = seams.actor_world(actor);
    let actor_cell = seams.actor_cell(actor);
    let interior = actor_cell != 0 && seams.cell_interior(actor_cell);
    let mut same = false;
    if !(interior || target_cell != 0) {
        if actor_world == target_world {
            same = true;
        }
    } else if interior && actor_cell == target_cell {
        same = true;
    }
    if !same {
        return false;
    }
    if seams.has_location() {
        if let Some(loc_result) = seams.location_check(actor, target) {
            return loc_result;
        }
    }
    if radius < 0.0 {
        let mut r = seams.location_radius();
        if r == 0 {
            seams.radius_fallback_call();
            if seams.has_location() {
                if let Some(fr) = seams.location_ref_radius(actor) {
                    r = fr;
                }
            }
        }
        if r == 0 || r < 0 {
            r = seams.default_radius_setting();
        }
        radius = r as f32;
    }
    let a = seams.package_position(actor);
    let b = seams.position_of(target);
    let diff = Point3 {
        x: a.x - b.x,
        y: a.y - b.y,
        z: a.z - b.z,
    };
    let dist = (diff.y * diff.y + diff.x * diff.x).sqrt() as i32;
    dist as f32 <= radius
}

// ---- 0x005a7e10: range check ---------------------------------------------
// Trace: resolve is called twice; the offset uses the ORIGINAL target
// position before any parent-position substitution; the second parent
// block dereferences `actor` in canon even when absent (UB; the draft
// requires a present actor, divergence recorded in PLACEMENT).
pub trait RangeSeams {
    fn resolve(&mut self, source: RefId) -> RefId;
    fn is_actor(&mut self, r: RefId) -> bool;
    fn position_of(&mut self, r: RefId) -> Point3;
    fn has_alt_position(&mut self, r: RefId) -> bool;
    fn alt_position(&mut self, r: RefId) -> Point3;
    fn world_of(&mut self, r: RefId) -> RefId;
    fn cell_of(&mut self, r: RefId) -> RefId;
    fn cell_interior(&mut self, cell: RefId) -> bool;
    fn base_radius(&mut self, source: RefId) -> f32;
    fn parent_of(&mut self, r: RefId) -> RefId;
    fn parent_aux_position(&mut self, parent: RefId) -> Option<Point3>;
    fn parent_flag28(&mut self, parent: RefId) -> bool;
    fn target_flag7210(&mut self, r: RefId) -> bool;
    fn base_type(&mut self, r: RefId) -> Option<u8>;
    fn base_id(&mut self, r: RefId) -> RefId;
    fn special_base_a(&mut self) -> RefId;
    fn special_base_b(&mut self) -> RefId;
    fn player_global(&mut self) -> RefId;
    fn kind_of(&mut self, r: RefId) -> i32;
    fn radius_value(&mut self, r: RefId) -> f32;
    fn in_range(&mut self, source: RefId, pos: &Point3, radius: f32, flag: bool) -> bool;
    fn magnitude(&mut self, p: &Point3) -> f32;
    fn current_actor(&mut self) -> RefId;
    fn distance_report_check(&mut self, distance: f64) -> bool;
    fn distance_report(&mut self, radius: i32, distance: f32);
}

fn is_exterior<S: RangeSeams>(cell: RefId, seams: &mut S) -> bool {
    if cell == 0 {
        return true;
    }
    !seams.cell_interior(cell)
}

pub fn range_check<S: RangeSeams>(source: RefId, extra: i32, seams: &mut S) -> bool {
    if source == 0 || seams.resolve(source) == 0 {
        return false;
    }
    let mut actor = 0;
    if seams.is_actor(source) {
        actor = source;
    }
    let mut special = false;
    let target = seams.resolve(source);
    let mut pos = seams.position_of(target);
    if seams.has_alt_position(target) {
        pos = seams.alt_position(target);
    }
    let target_location = seams.world_of(target);
    let mut interior = seams.cell_of(target);
    if interior != 0 && !seams.cell_interior(interior) {
        interior = 0;
    }
    let source_location = seams.world_of(source);
    let source_interior = seams.cell_of(source);
    let compatible = if is_exterior(source_interior, seams) {
        interior == 0 && source_location == target_location
    } else {
        source_interior == interior
    };
    if !compatible {
        return false;
    }
    let mut radius = seams.base_radius(source) as i32;
    let mut result = false;
    let origin = seams.position_of(source);
    let offset = Point3 {
        x: pos.x - origin.x,
        y: pos.y - origin.y,
        z: 0.0,
    };
    let parent = seams.parent_of(source);
    if seams.target_flag7210(target) && parent != 0 && seams.parent_aux_position(parent).is_some() {
        if !seams.parent_flag28(parent) {
            pos = seams.parent_aux_position(parent).unwrap();
        }
        radius = 10;
        special = true;
    } else if seams.base_type(target) == Some(0x30) {
        radius = 10;
        special = true;
    } else if radius <= 20 && seams.is_actor(target) && target != seams.player_global() {
        if seams.kind_of(target) == 9 {
            radius = 90;
            special = true;
        } else if seams.kind_of(source) == 4 {
            radius = 200;
            special = true;
        } else {
            radius = seams.radius_value(target) as i32 + 20;
        }
    } else if seams.base_id(target) == seams.special_base_a()
        || seams.base_id(target) == seams.special_base_b()
    {
        radius = 20;
        special = true;
    }
    radius += extra;
    if seams.in_range(source, &pos, radius as f32, !special) {
        result = true;
    }
    let parent2 = seams.parent_of(source);
    if seams.target_flag7210(target) && parent2 != 0 && seams.parent_aux_position(parent2).is_some()
    {
        let p = seams.position_of(source);
        let delta = Point3 {
            x: pos.x - p.x,
            y: pos.y - p.y,
            z: pos.z - p.z,
        };
        // Canon dereferences actor here even when absent (UB); draft requires a present actor.
        if actor != 0
            && ((seams.magnitude(&delta) < 100.0 && seams.kind_of(actor) == 4)
                || seams.kind_of(actor) == 9)
        {
            result = true;
        }
    }
    if seams.current_actor() == actor {
        let sq = offset.x * offset.x + offset.y * offset.y;
        let distance = sq.sqrt();
        if seams.distance_report_check(distance as f64) {
            seams.distance_report(radius, distance);
        }
    }
    result
}

