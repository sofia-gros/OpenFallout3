//! View caster ray query. Address (evidence): 0x00574540.
use fo3_gamebryo_core::measured_d::Vec3;

pub const FLT_MAX: f32 = 3.402_823_5e38;
pub const HK2NI: f32 = 6.999_040_126_800_537;

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct V4 { pub x: f32, pub y: f32, pub z: f32, pub w: f32 }
impl V4 {
    pub fn sub(self, o: V4) -> V4 { V4 { x: self.x - o.x, y: self.y - o.y, z: self.z - o.z, w: self.w - o.w } }
    pub fn dot3(self, o: V4) -> f32 { self.x * o.x + self.y * o.y + self.z * o.z }
    pub fn length3(self) -> f32 { self.dot3(self).sqrt() }
    pub fn normalised(self) -> V4 {
        let l = self.length3();
        V4 { x: self.x / l, y: self.y / l, z: self.z / l, w: self.w / l }
    }
    pub fn scale(self, s: f32) -> V4 { V4 { x: self.x * s, y: self.y * s, z: self.z * s, w: self.w * s } }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Hit {
    pub has_collidable: bool,
    pub object: Option<u32>,       // scene object id seam
    pub ref_id: Option<u32>,       // reference resolved from object
    pub hidden: bool,              // app-culled walk seam result
    pub entity: Option<u32>,
    pub entity_user_data: u32,
    pub layer: u32,
    pub shape_type: u32,           // 0 when no shape
    pub has_shape: bool,
    pub base_is_marker: bool,      // base form == marker global seam
    pub ray_hit_fraction: Option<f32>, // shape raycast seam (None = no hit)
    pub position: V4,
    pub ref_has_node: bool,
    pub is_actor: bool,
    pub actor_state: Option<i32>,  // (process state) when process+controller mode==1, else None
    pub pick_raycast: PickOutcome,
}

#[derive(Clone, PartialEq, Debug)]
pub enum PickOutcome {
    SingleHit,
    NoHits,
    HitMatchesRef,
    HitOther,
}

#[derive(PartialEq, Debug)]
pub struct CastResult {
    pub result: Option<u32>,
    pub distance: f32,
    pub alternate: bool,
    pub alternate_hit_data: u32,
    pub marker: u32,
}

pub struct CasterInput {
    pub enabled: bool,
    pub has_shape: bool,
    pub has_caster: bool,
    pub check_alternate: bool,
    pub max_hits_setting: i32,
    pub max_targets_setting: i32,
    pub max_rays_setting: i32,
    pub hits: Vec<Hit>,            // already sorted when query-has-hits seam says so
    pub query_has_hits: bool,
    pub list_pick: Option<(u32, f32)>, // (ref id, distance) of first node-pick result seam
    pub result_base_type: Option<u8>,  // form type of result base
    pub result_base_playable: bool,
    pub player: u32,
    pub origin: Vec3,
    pub dir: Vec3,
    pub radius_param: f32,
    pub from: V4,
    pub to: V4,
}

pub fn view_cast(inp: &CasterInput) -> CastResult {
    let mut marker = 0u32;
    let mut distance = inp.distance_init();
    let mut alternate_flag = false;
    let mut result: Option<u32> = None;
    let mut alternate_hit_data = 0u32;
    if inp.enabled && inp.has_shape && inp.has_caster {
        // end = origin + dir * radius_param (canon, component-wise)
        let _end = Vec3 {
            x: inp.origin.x + inp.dir.x * inp.radius_param,
            y: inp.origin.y + inp.dir.y * inp.radius_param,
            z: inp.origin.z + inp.dir.z * inp.radius_param,
        };
        alternate_flag = false;
        distance = FLT_MAX;
        marker = 0xdad;
        let mut closest: Option<u32> = None;
        let mut f_closest = FLT_MAX;
        let mut alternate: Option<u32> = None;
        let mut f_alt_dist = FLT_MAX;
        let mut f_alt_offset = FLT_MAX;
        let mut pv_alt_hit = 0u32;
        let check = inp.check_alternate;
        let mut rays = 0i32;
        let mut hits_count = 0i32;
        let mut targets = 0i32;
        if inp.query_has_hits {
            marker = 0xdae;
            let mut last_ref: Option<u32> = None;
            let mut resolved_ref: Option<u32> = None;
            let mut last_entity: Option<u32> = None;
            for hit in &inp.hits {
                marker = 0xdaf;
                if !hit.has_collidable {
                    continue;
                }
                marker = 0xdb0;
                marker = 0xdb1;
                if hit.object.is_some() {
                    resolved_ref = hit.ref_id;
                }
                let ref_id = match resolved_ref {
                    Some(r) => r,
                    None => continue,
                };
                if ref_id == inp.player {
                    continue;
                }
                if hit.hidden {
                    continue;
                }
                let mut solid = matches!(hit.layer, 4 | 5 | 6);
                if hit.layer == 1 && hit.has_shape && hit.shape_type == 0xb {
                    solid = true;
                }
                if hit.base_is_marker {
                    solid = true;
                }
                let mut used_pick_branch = false;
                if hit.entity.is_some() && hit.entity != last_entity && solid {
                    last_entity = hit.entity;
                    if hits_count < inp.max_hits_setting {
                        hits_count += 1;
                        if let Some(frac) = hit.ray_hit_fraction {
                            if frac < f_closest {
                                closest = Some(ref_id);
                                f_closest = frac;
                            }
                        }
                    }
                } else {
                    marker = 0xdb2;
                    used_pick_branch = true;
                    if last_ref != Some(ref_id) && hit.ref_has_node && targets < inp.max_targets_setting {
                        targets += 1;
                    }
                }
                let _ = used_pick_branch;
                let mut valid = true;
                match hit.layer {
                    30 => {
                        if hit.is_actor {
                            if let Some(state) = hit.actor_state {
                                if state == 9 || state == 4 {
                                    valid = false;
                                }
                            }
                        }
                    }
                    1 | 13 | 17 | 18 => valid = false,
                    6 => {
                        if hit.entity.is_none() {
                            valid = false;
                        }
                    }
                    _ => {}
                }
                if valid && check {
                    let offset = hit.position.sub(inp.from);
                    let mut world = inp.to.sub(inp.from).normalised();
                    world = world.scale(world.dot3(offset));
                    let perp = V4 {
                        x: offset.x - world.x,
                        y: offset.y - world.y,
                        z: offset.z - world.z,
                        w: offset.w - world.w,
                    };
                    let proj = perp.length3() * HK2NI;
                    if proj < f_alt_offset && rays < inp.max_rays_setting {
                        if alternate == Some(ref_id) {
                            f_alt_dist = offset.length3() * HK2NI;
                            f_alt_offset = proj;
                        } else {
                            rays += 1;
                            match &hit.pick_raycast {
                                PickOutcome::SingleHit => {}
                                PickOutcome::NoHits => {
                                    alternate = Some(ref_id);
                                    f_alt_dist = offset.length3() * HK2NI;
                                    f_alt_offset = proj;
                                    pv_alt_hit = hit.entity.map(|_| hit.entity_user_data).unwrap_or(0);
                                }
                                PickOutcome::HitMatchesRef => {
                                    alternate = Some(ref_id);
                                    f_alt_dist = offset.length3() * HK2NI;
                                    f_alt_offset = proj;
                                    pv_alt_hit = hit.entity.map(|_| hit.entity_user_data).unwrap_or(0);
                                }
                                PickOutcome::HitOther => {}
                            }
                        }
                    }
                }
                marker = 0xdb3;
                last_ref = Some(ref_id);
            }
        }
        f_closest *= inp.radius_param;
        marker = 0xdb5;
        if let Some((list_ref, list_dist)) = inp.list_pick {
            marker = 0xdb6;
            result = Some(list_ref);
            marker = 0xdb8;
            distance = list_dist;
            marker = 0xdb9;
            if distance > f_closest {
                distance = f_closest;
                result = closest;
            }
        } else if let Some(c) = closest {
            distance = f_closest;
            result = Some(c);
        }
        marker = 0xdba;
        if check {
            let mut use_alt = true;
            if let Some(r) = result {
                let _ = r;
                if let Some(t) = inp.result_base_type {
                    use_alt = false;
                    match t {
                        0x20 | 0x21 | 0x25 => use_alt = true,
                        0x1e => {
                            if !inp.result_base_playable {
                                use_alt = true;
                            }
                        }
                        _ => {}
                    }
                }
            }
            if use_alt && alternate.is_some() && result != alternate {
                distance = f_alt_dist;
                result = alternate;
                alternate_flag = true;
                alternate_hit_data = pv_alt_hit;
            }
        }
    }
    CastResult { result, distance, alternate: alternate_flag, alternate_hit_data, marker }
}

impl CasterInput {
    fn distance_init(&self) -> f32 { FLT_MAX }
}
