//! Path-smoother point-of-view expansion (address in MAPPING.md).
//! Geometry helpers with visible original bodies are implemented directly;
//! unmatched callees are named seams.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pt {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
impl Pt {
    pub fn sub(self, o: Pt) -> Pt { Pt { x: self.x - o.x, y: self.y - o.y, z: self.z - o.z } }
    pub fn add(self, o: Pt) -> Pt { Pt { x: self.x + o.x, y: self.y + o.y, z: self.z + o.z } }
    pub fn scale(self, s: f32) -> Pt { Pt { x: self.x * s, y: self.y * s, z: self.z * s } }
    pub fn sqr_len(self) -> f32 { self.x * self.x + self.y * self.y + self.z * self.z }
    /// Unitize in place and return the length: above 1e-06 scale by the
    /// reciprocal, otherwise zero the vector and return 0.
    pub fn unitize(&mut self) -> f32 {
        let length = self.sqr_len().sqrt();
        if length > 1e-06 {
            let recip = 1.0 / length;
            self.x *= recip;
            self.y *= recip;
            self.z *= recip;
            length
        } else {
            self.x = 0.0;
            self.y = 0.0;
            self.z = 0.0;
            0.0
        }
    }
    /// Normalise in place with the same 1e-06 threshold, returning nothing.
    pub fn normalise(&mut self) {
        let length = (self.x * self.x + self.y * self.y + self.z * self.z).sqrt();
        if length > 1e-06 {
            let recip = 1.0 / length;
            self.x *= recip;
            self.y *= recip;
            self.z *= recip;
        } else {
            self.x = 0.0;
            self.y = 0.0;
            self.z = 0.0;
        }
    }
}

/// Clamp in place: above hi becomes hi, else below lo becomes lo.
pub fn clamp_f(value: &mut f32, lo: f32, hi: f32) {
    if *value > hi {
        *value = hi;
    } else if *value < lo {
        *value = lo;
    }
}

pub const DIR_NONE: i32 = -1;
pub const DIR_CCW: i32 = 0;
pub const DIR_CW: i32 = 1;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SineCos {
    pub cos: f32,
    pub sin: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tangent {
    pub dir: i32,
    pub start: SineCos,
    pub end: SineCos,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Loc {
    pub mesh: i32,
    pub tri: u16,
    pub edge: i32,
    pub pos: Pt,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PrevNode {
    pub avoid_id: usize,
    pub avoid_type: i32,
}

#[derive(Debug, Clone, Copy)]
pub struct PovInput {
    pub pov_id: usize,
    pub current_avoid_id: usize,
    pub prev: Option<PrevNode>,
    pub underwater: bool,
    pub current_center: Pt,
    pub current_radius: f32,
    pub current_dir: i32,
    pub current_type: i32,
    pub pov_center: Pt,
    pub pov_radius: f32,
    pub pov_type: i32,
    pub pov_weight: f32,
    pub node_cost: f32,
    pub pov_key_base: u32,
    pub first_mesh: i32,
    pub first_tri: u16,
    pub path_start: Pt,
    pub incoming_end_point: Loc,
    pub incoming_end_angle: SineCos,
}

/// 005d66a0: expand one avoidance point into connection candidates.
/// Early true returns, in order: the point is the current node's own avoid
/// point; the point is the previous node's avoid point; and (when not an
/// underwater path) the squared height difference exceeds the squared XY
/// distance times 1.2000000476837158 twice. Sphere tangents come from the
/// tangent seam. With no previous node, when the centre direction's squared
/// length is below the point radius squared, the tangent list is replaced
/// by two hand-built tangents (CCW from the left direction, CW from the
/// right; both start=end), built by unitizing the flattened direction and,
/// unless the radial distance is below half the radius, offsetting by the
/// perpendicular scaled by sqrt(radius^2 - radial^2) and normalising.
/// Zero tangents return true. The per-tangent loop skips CW for type 0 and
/// CCW for type 1, applies the incoming-angle gate (previous node whose
/// avoid type is 0 or 1: CCW wraps negative radians by +2pi and skips
/// above 3.4906585216522217, CW wraps positive radians by -2pi and skips
/// below -3.4906585216522217), resolves exit (previous node only; failure
/// or |exit z - sphere centre z| >= 180 counts a failure) and entry
/// locations through seams, re-checks the arc seam (previous node, not
/// underwater), then the height gate: fail unless (entry z below the
/// ground seam OR height delta > -64) AND height delta < 180. The scale
/// seam (skipped when underwater) failing continues WITHOUT counting a
/// failure. Discount is scaled by 0.8999999761581421 and clamped to
/// [0, 1]; cost = node cost + (previous node only) arc-length seam *
/// weight * (1 - discount) + scale * weight * (1 - discount). The hash
/// seam switch mirrors the other searches: 0 = created (init seam, fall
/// through), 1 = improved: set link start/end points and angles from the
/// exit/entry locations and the tangent, and append to connections.
/// Returns tested == 0 || tested > failed.
#[allow(clippy::too_many_arguments)]
pub fn v005d66a0(
    input: &PovInput,
    mut tangents_seam: impl FnMut() -> Vec<Tangent>,
    mut angle_of_diff: impl FnMut(SineCos, SineCos, i32) -> f32,
    mut exit_seam: impl FnMut(Loc) -> Option<Loc>,
    mut entry_seam: impl FnMut(Loc, Pt, bool, bool) -> Option<(Loc, f32)>,
    mut arc_ok: impl FnMut(Loc) -> bool,
    mut scale_seam: impl FnMut(Pt, Pt) -> Option<f32>,
    mut project_z: impl FnMut(Loc) -> f32,
    mut ground: impl FnMut(Loc) -> f32,
    mut arc_len: impl FnMut(f32) -> f32,
    mut lookup: impl FnMut(u32, f32) -> (i32, usize),
    mut init_node: impl FnMut(usize, i32),
    connections: &mut Vec<(usize, Loc, Loc, SineCos, SineCos)>,
) -> bool {
    if input.pov_id == input.current_avoid_id {
        return true;
    }
    if let Some(prev) = input.prev {
        if input.pov_id == prev.avoid_id {
            return true;
        }
    }
    let center_delta = input.pov_center.sub(input.current_center);
    let xy_sq = center_delta.x * center_delta.x + center_delta.y * center_delta.y;
    let height_sq = center_delta.z * center_delta.z;
    if !input.underwater && height_sq > xy_sq * 1.2000000476837158 * 1.2000000476837158 {
        return true;
    }
    let mut tangents = tangents_seam();
    if input.prev.is_none() {
        let mut direction = input.current_center.sub(input.pov_center);
        if direction.sqr_len() < input.pov_radius * input.pov_radius {
            direction.z = 0.0;
            let radial = direction.unitize();
            let (left, right);
            if radial < input.pov_radius * 0.5 {
                left = direction;
                right = direction;
            } else {
                let tangent_len = (input.pov_radius * input.pov_radius - radial * radial).sqrt();
                let mut perp = Pt { x: -direction.y, y: direction.x, z: 0.0 };
                perp = perp.scale(tangent_len);
                let mut l = direction.scale(radial).add(perp);
                l.normalise();
                left = l;
                let mut r = direction.scale(radial).sub(perp);
                r.normalise();
                right = r;
            }
            tangents = vec![
                Tangent {
                    dir: DIR_CCW,
                    start: SineCos { cos: left.x, sin: left.y },
                    end: SineCos { cos: left.x, sin: left.y },
                },
                Tangent {
                    dir: DIR_CW,
                    start: SineCos { cos: right.x, sin: right.y },
                    end: SineCos { cos: right.x, sin: right.y },
                },
            ];
        }
    }
    if tangents.is_empty() {
        return true;
    }
    let mut tested: i32 = 0;
    let mut failed: i32 = 0;
    for t in &tangents {
        if input.pov_type == 0 && t.dir == DIR_CW {
            continue;
        }
        if input.pov_type == 1 && t.dir == DIR_CCW {
            continue;
        }
        let check_angle = match input.prev {
            Some(p) => p.avoid_type == 0 || p.avoid_type == 1,
            None => false,
        };
        if check_angle {
            let mut radians = angle_of_diff(t.start, input.incoming_end_angle, input.current_dir);
            if input.current_dir == DIR_CCW {
                if radians < 0.0 {
                    radians += 6.2831854820251465;
                }
                if radians > 3.4906585216522217 {
                    continue;
                }
            } else {
                if radians > 0.0 {
                    radians -= 6.2831854820251465;
                }
                if radians < -3.4906585216522217 {
                    continue;
                }
            }
        }
        let mut source_location: Loc;
        if input.prev.is_none() {
            source_location = Loc {
                mesh: input.first_mesh,
                tri: input.first_tri,
                edge: -1,
                pos: input.path_start,
            };
        } else {
            source_location = input.incoming_end_point;
        }
        tested += 1;
        let mut exit_location: Loc;
        if input.prev.is_none() {
            exit_location = source_location;
        } else {
            source_location.edge = -1;
            match exit_seam(source_location) {
                None => {
                    failed += 1;
                    continue;
                }
                Some(e) => {
                    exit_location = e;
                    if (exit_location.pos.z - input.current_center.z).abs() >= 180.0 {
                        failed += 1;
                        continue;
                    }
                }
            }
        }
        let destination = input.pov_center.add(Pt {
            x: t.end.cos * input.pov_radius,
            y: t.end.sin * input.pov_radius,
            z: 0.0,
        });
        exit_location.edge = -1;
        let mut discount: f32 = 0.0;
        let (entry_location, d) = match entry_seam(
            exit_location,
            destination,
            input.current_type == 2,
            input.pov_type == 3,
        ) {
            None => {
                failed += 1;
                continue;
            }
            Some(v) => v,
        };
        discount = d;
        if input.prev.is_some() {
            source_location.edge = -1;
            if !input.underwater && !arc_ok(source_location) {
                failed += 1;
                continue;
            }
        }
        let projected_z = project_z(entry_location);
        let height_delta = projected_z - input.pov_center.z;
        let gate = (entry_location.pos.z < ground(entry_location) || height_delta > -64.0)
            && height_delta < 180.0;
        if !gate {
            failed += 1;
            continue;
        }
        let mut scale_multiplier: f32 = 0.0;
        if !input.underwater {
            match scale_seam(exit_location.pos, entry_location.pos) {
                None => continue,
                Some(s) => scale_multiplier = s,
            }
        }
        discount *= 0.8999999761581421;
        clamp_f(&mut discount, 0.0, 1.0);
        let mut cost = input.node_cost;
        if input.prev.is_some() {
            cost += arc_len(input.current_radius) * input.pov_weight * (1.0 - discount);
        }
        cost += scale_multiplier * input.pov_weight * (1.0 - discount);
        let key = input.pov_key_base.wrapping_add(t.dir as u32);
        let (code, next) = lookup(key, cost);
        match code {
            0 => {
                init_node(next, t.dir);
                connections.push((next, exit_location, entry_location, t.start, t.end));
            }
            1 => {
                connections.push((next, exit_location, entry_location, t.start, t.end));
            }
            _ => {}
        }
    }
    tested == 0 || tested > failed
}
