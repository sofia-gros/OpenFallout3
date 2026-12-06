//! 0x00784c40 grab spring update.
use crate::{Id, V3};

pub const HK_TO_NI: f32 = 6.999040126800537;

#[derive(Default)]
pub struct GrabState {
    pub grabbed: Id,
    pub spring: Id,
    pub grab_type: i32,
    pub grab_distance: f32,
}

#[derive(Clone, Copy, Default)]
pub struct Hit {
    pub root: Id,
    pub fraction: f32,
}

pub trait GrabHost {
    fn spring_target(&mut self, spring: Id) -> Id; // 0x006bb690
    fn picked_actor(&mut self) -> Id; // 0x00764ea0
    fn actor_spring_target(&mut self, a: Id) -> Id; // 0x008e95a0
    fn actor_sit_sleep(&mut self, a: Id) -> i32;
    fn destroy_spring(&mut self); // 0x00780cc0
    fn look_origin_dir(&mut self, b: bool) -> (V3, V3); // 0x00701790
    fn spring_entity(&mut self, spring: Id) -> Id;
    fn entity_user_body(&mut self, e: Id) -> Id;
    fn body_filter_group(&mut self, body: Id) -> i32;
    fn body_filter_info(&mut self, body: Id) -> i32;
    fn body_filter_layer(&mut self, body: Id) -> u32;
    fn player_filter_group(&mut self) -> i32; // player 0x00766b00 group
    fn player(&mut self) -> Id;
    fn player_cell(&mut self) -> Id;
    fn cell_pick_ray(&mut self, cell: Id, origin: V3, end: V3, filter: i32) -> Option<Vec<Hit>>;
    fn cell_pick_target(&mut self, cell: Id, origin: V3, target: V3, filter: i32) -> Option<Id>; // returns scene id via 0x008d4070
    fn hit_ref(&mut self, root: Id) -> Id; // 0x004780d0
    fn ref_actor(&mut self, r: Id) -> Id; // 0x004e7b90
    fn ref_is_dead(&mut self, r: Id) -> bool;
    fn grabbed_node(&mut self, g: Id) -> Id;
    fn node_world_center(&mut self, n: Id) -> V3;
    fn spring_mouse_position(&mut self, spring: Id) -> V3;
    fn spring_local_position(&mut self, spring: Id) -> V3;
    fn body_transform_apply(&mut self, body: Id, v: V3) -> V3; // 0x008d28e0 with body transform
    fn entity_constraint_count(&mut self, e: Id) -> i32; // 0x0090b210
    fn entity_constraint(&mut self, e: Id, j: i32) -> Id; // 0x0090b220
    fn constraint_type(&mut self, c: Id) -> i32;
    fn constraint_entities(&mut self, c: Id) -> (Id, Id);
    fn entity_mass(&mut self, e: Id) -> f32;
    fn seam_setting(&mut self, which: u8) -> f32;
    fn collision_flag(&mut self, obj: Id, flag: u32) -> u32; // via 0x00aa60f0
    fn node_is_node(&mut self, obj: Id) -> Id;
    fn node_at0(&mut self, node: Id) -> Id;
    fn body_collidable_obj(&mut self, body_entity: Id) -> Id; // 0x004779d0 -> scene object
    fn obj_parent(&mut self, o: Id) -> Id;
    fn obj_world_scale(&mut self, obj: Id) -> f32; // 0x00570980
    fn apply_impulse(&mut self, obj: Id, impulse: V3); // 0x00570a30 (obj, &imp, 0)
    fn body_velocity(&mut self, body: Id) -> V3; // 0x004e6140
    fn body_set_velocity(&mut self, body: Id, v: V3); // 0x004e6280
    fn actor_radius(&mut self, a: Id) -> f32; // 0x008ea150
    fn spring_set_mouse_position(&mut self, spring: Id, dest: V3);
    fn lerp_seam(&mut self, a: f32, b: f32, c: f32, d: f32, e: f32) -> f32;
}

// 0x00784c40
pub fn grab_update<H: GrabHost>(s: &mut GrabState, h: &mut H, _dt: f32) {
    if s.grabbed == 0 || s.spring == 0 || h.spring_target(s.spring) == 0 {
        h.destroy_spring();
        return;
    }
    let picked = h.picked_actor();
    if picked != 0
        && h.actor_spring_target(picked) == h.spring_target(s.spring)
        && h.actor_sit_sleep(picked) == 1
    {
        h.destroy_spring();
        return;
    }
    let model_radius = 0.0f32;
    let mut pick_length = s.grab_distance + model_radius;
    let (origin, dir) = h.look_origin_dir(true);
    let entity = h.spring_entity(s.spring);
    let body = if entity != 0 { h.entity_user_body(entity) } else { 0 };
    let filter_info = h.body_filter_info(body);
    let group = h.player_filter_group();
    let _ = (filter_info, group); // filter group set on pick data in canon
    let player = h.player();
    let cell = h.player_cell();
    if let Some(hits) = h.cell_pick_ray(cell, origin, dir.scale(pick_length), filter_info) {
        let mut hit_fraction = 1.0f32;
        let mut i = 0usize;
        while hit_fraction == 1.0 && i < hits.len() {
            let hit = hits[i];
            i += 1;
            let pref = h.hit_ref(hit.root);
            if pref != 0 {
                let pactor = h.ref_actor(pref);
                if pactor != 0 && pactor != s.grabbed && pactor != player {
                    hit_fraction = hit.fraction;
                }
            }
        }
        pick_length = (hit_fraction * pick_length - model_radius).max(0.0);
        if s.grab_type == 3 {
            s.grab_distance = pick_length;
        }
    }
    if s.grab_type == 3 {
        let los_filter = h.body_filter_info(body);
        let gn = h.grabbed_node(s.grabbed);
        let center = h.node_world_center(gn);
        if cell != 0 {
            if let Some(scene) = h.cell_pick_target(cell, origin, center, los_filter) {
                let ppicked = h.ref_actor(scene);
                if ppicked != 0 && s.grabbed != ppicked && !h.ref_is_dead(ppicked) {
                    h.destroy_spring();
                    return;
                }
            }
        }
    }
    let connection = h.spring_mouse_position(s.spring);
    let spring_pos = h.spring_local_position(s.spring);
    let mut spring_point = h.body_transform_apply(body, spring_pos);
    spring_point = spring_point.sub(connection);
    let dist = spring_point.len() * HK_TO_NI;
    if s.grab_type != 3 && dist > 96.0 {
        h.destroy_spring();
        return;
    }
    let count = h.entity_constraint_count(entity);
    let mut max_mass = 0.0f32;
    for j in 0..count {
        let con = h.entity_constraint(entity, j);
        if con != 0 && h.constraint_type(con) == 11 {
            let (ea, eb) = h.constraint_entities(con);
            let other = if ea == entity { eb } else { ea };
            if other != 0 && h.entity_mass(other) > max_mass {
                max_mass = h.entity_mass(other);
            }
        }
    }
    let mass_ratio = max_mass / h.entity_mass(entity);
    if dist > h.seam_setting(0) && mass_ratio > h.seam_setting(1) {
        h.destroy_spring();
        return;
    }
    let mut obj = h.grabbed_node(s.grabbed);
    let mut complex = h.collision_flag(obj, 8) != 0;
    let keyframed = h.collision_flag(obj, 0x80) != 0;
    if h.ref_is_dead(s.grabbed) {
        let layer = h.body_filter_layer(body);
        if layer == 8 || layer == 0x1d {
            complex = false;
            let node = h.node_is_node(obj);
            if node != 0 && h.node_at0(node) != 0 {
                obj = h.node_at0(node);
            }
            let mut pav = h.body_collidable_obj(entity);
            while pav != 0 && pav != node {
                if pav == obj {
                    complex = true;
                }
                pav = h.obj_parent(pav);
            }
        }
    }
    if obj != 0 && complex && dist > h.seam_setting(2) {
        let force = (dist - h.seam_setting(2)) * h.seam_setting(3) / dist;
        let w_min = h.seam_setting(4);
        let w_max = h.seam_setting(5);
        let weight = h.obj_world_scale(obj).max(w_min).min(w_max);
        let scale = h.lerp_seam(0.0, 1.0, w_max, w_min, weight);
        let m = force * -1.0 * scale;
        spring_point = spring_point.scale(m);
        if keyframed || h.ref_is_dead(s.grabbed) {
            let impulse = V3 {
                x: spring_point.x * HK_TO_NI,
                y: spring_point.y * HK_TO_NI,
                z: spring_point.z * HK_TO_NI,
            };
            h.apply_impulse(obj, impulse);
        } else {
            let e2 = h.spring_entity(s.spring);
            if e2 != 0 {
                let pbody = h.entity_user_body(e2);
                let mut vel = V3 { x: spring_point.x, y: spring_point.y, z: spring_point.z };
                vel = vel.add(h.body_velocity(pbody));
                h.body_set_velocity(pbody, vel);
            }
        }
    }
    let mut dest = origin.add(dir.scale(pick_length));
    if picked != 0 {
        let mut step = dir.scale(pick_length);
        if dir.z < 0.0 {
            step.z = 0.0;
            let horiz = (step.x * step.x + step.y * step.y).sqrt();
            let range = h.actor_radius(picked) * HK_TO_NI + 5.0;
            if horiz < range {
                dest = dest.add(step.scale(range - horiz));
            }
        }
    }
    h.spring_set_mouse_position(s.spring, dest);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Mock {
        destroys: i32,
        mouse_set: Vec<V3>,
        spring_pos: V3,
        target: Id,
    }
    impl GrabHost for Mock {
        fn spring_target(&mut self, _s: Id) -> Id { self.target }
        fn picked_actor(&mut self) -> Id { 0 }
        fn actor_spring_target(&mut self, _a: Id) -> Id { 0 }
        fn actor_sit_sleep(&mut self, _a: Id) -> i32 { 0 }
        fn destroy_spring(&mut self) { self.destroys += 1; }
        fn look_origin_dir(&mut self, _b: bool) -> (V3, V3) { (V3::default(), V3 { x: 1.0, y: 0.0, z: 0.0 }) }
        fn spring_entity(&mut self, _s: Id) -> Id { 10 }
        fn entity_user_body(&mut self, _e: Id) -> Id { 11 }
        fn body_filter_group(&mut self, _b: Id) -> i32 { 0 }
        fn body_filter_info(&mut self, _b: Id) -> i32 { 0 }
        fn body_filter_layer(&mut self, _b: Id) -> u32 { 0 }
        fn player_filter_group(&mut self) -> i32 { 0 }
        fn player(&mut self) -> Id { 999 }
        fn player_cell(&mut self) -> Id { 5 }
        fn cell_pick_ray(&mut self, _c: Id, _o: V3, _e: V3, _f: i32) -> Option<Vec<Hit>> { None }
        fn cell_pick_target(&mut self, _c: Id, _o: V3, _t: V3, _f: i32) -> Option<Id> { None }
        fn hit_ref(&mut self, _r: Id) -> Id { 0 }
        fn ref_actor(&mut self, _r: Id) -> Id { 0 }
        fn ref_is_dead(&mut self, _r: Id) -> bool { false }
        fn grabbed_node(&mut self, _g: Id) -> Id { 20 }
        fn node_world_center(&mut self, _n: Id) -> V3 { V3::default() }
        fn spring_mouse_position(&mut self, _s: Id) -> V3 { V3::default() }
        fn spring_local_position(&mut self, _s: Id) -> V3 { self.spring_pos }
        fn body_transform_apply(&mut self, _b: Id, v: V3) -> V3 { v }
        fn entity_constraint_count(&mut self, _e: Id) -> i32 { 0 }
        fn entity_constraint(&mut self, _e: Id, _j: i32) -> Id { 0 }
        fn constraint_type(&mut self, _c: Id) -> i32 { 0 }
        fn constraint_entities(&mut self, _c: Id) -> (Id, Id) { (0, 0) }
        fn entity_mass(&mut self, _e: Id) -> f32 { 1.0 }
        fn seam_setting(&mut self, _w: u8) -> f32 { 1000.0 }
        fn collision_flag(&mut self, _o: Id, _f: u32) -> u32 { 0 }
        fn node_is_node(&mut self, _o: Id) -> Id { 0 }
        fn node_at0(&mut self, _n: Id) -> Id { 0 }
        fn body_collidable_obj(&mut self, _e: Id) -> Id { 0 }
        fn obj_parent(&mut self, _o: Id) -> Id { 0 }
        fn obj_world_scale(&mut self, _o: Id) -> f32 { 0.0 }
        fn apply_impulse(&mut self, _o: Id, _i: V3) {}
        fn body_velocity(&mut self, _b: Id) -> V3 { V3::default() }
        fn body_set_velocity(&mut self, _b: Id, _v: V3) {}
        fn actor_radius(&mut self, _a: Id) -> f32 { 0.0 }
        fn spring_set_mouse_position(&mut self, _s: Id, d: V3) { self.mouse_set.push(d); }
        fn lerp_seam(&mut self, _a: f32, _b: f32, _c: f32, _d: f32, e: f32) -> f32 { e }
    }

    #[test]
    fn grab_no_spring() {
        let mut s = GrabState { grabbed: 1, spring: 0, ..Default::default() };
        let mut h = Mock::default();
        grab_update(&mut s, &mut h, 0.016);
        assert_eq!(h.destroys, 1);
        assert!(h.mouse_set.is_empty());
    }

    #[test]
    fn grab_too_far() {
        let mut s = GrabState { grabbed: 1, spring: 2, grab_type: 1, grab_distance: 10.0, ..Default::default() };
        let mut h = Mock::default();
        h.target = 3;
        h.spring_pos = V3 { x: 20.0, y: 0.0, z: 0.0 }; // dist = 20*6.999 = 139.98 > 96
        grab_update(&mut s, &mut h, 0.016);
        assert_eq!(h.destroys, 1);
        assert!(h.mouse_set.is_empty());
    }
}
