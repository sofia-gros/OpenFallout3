//! 0x007841a0 knockback / explosion info build.
use crate::{Id, V3, V4};

pub const HK_TO_NI: f64 = 6.999040126800537;

#[derive(Default)]
pub struct KbState {
    pub stored_target: Id,
    pub smart: Id,
    pub range_field: f32, // +0x5a4
    pub mode_field: i32,  // +0x59c
    pub scale_field: f32, // +0x5a0
}

#[derive(Clone, Copy, Default)]
pub struct Info {
    pub position: V4,
    pub normal: V4,
    pub params: V4,
    pub second: Id,
}

pub trait KbHost {
    fn seam_global_bd80(&mut self) -> bool;
    fn is_player(&mut self, a: Id) -> bool;
    fn obj_v22c(&mut self, a: Id, x: i32) -> bool;
    fn obj_v224(&mut self, a: Id) -> bool;
    fn obj_v304(&mut self, a: Id) -> i32;
    fn obj_v318(&mut self, a: Id) -> bool;
    fn obj_flag_bit9_c0(&mut self, a: Id) -> bool;
    fn obj_field3c(&mut self, a: Id) -> Id;
    fn obj_scene(&mut self, a: Id) -> Id; // v1d0 slot
    fn scene_bound(&mut self, scene: Id) -> Id; // 0x00477e00
    fn scene_node_flags(&mut self, scene: Id) -> Option<i32>; // 0x00aa60f0, field +0x0C
    fn bound_bounds(&mut self, bound: Id) -> V4; // v58 slot
    fn scene_bounds_radius(&mut self, scene: Id) -> (V4, f32); // 0x009006b0
    fn flag_clear(&mut self, a: Id); // 0x00518df0 (0, &field+0x40, 0x80000)
    fn look_origin_dir(&mut self, mode: i32) -> (V3, V3); // 0x00701790
    fn field3c_world(&mut self, f3c: Id) -> Id; // flag bit0 path: basedata 0x00410f00
    fn field3c_flag24(&mut self, f3c: Id) -> i32;
    fn seam_global_world(&mut self) -> Id;
    fn seam_manager_bit1_244(&mut self) -> bool;
    fn check_f9490(&mut self) -> bool;
    fn seam_global_target(&mut self) -> Id;
    fn seam_global_target_pos(&mut self) -> V3; // 0x00619440
    fn seam_global_target_field08(&mut self, t: Id) -> Id;
    fn query_world(&mut self, world: Id, origin: V3, dir: V3, range: f32, group: i32) -> Option<(Id, f32)>; // returns (found scene, query field+0x40)
    fn self_filter_group(&mut self) -> i32; // via 0x00766b00 + Calc(0x24, group)
    fn found_bound_bounds(&mut self, found: Id) -> V4; // found field+0x0C v58
    fn scene_handle_actor(&mut self, found: Id) -> Id; // 0x004779d0 -> field+0x08 -> 0x004e7b90
    fn scene_offset(&mut self, scene: Id) -> V4; // field+0x68 rotation applied to seam vec 0x00f725b0
    fn bound_field08(&mut self, bound: Id) -> Id;
    fn call_f93c0(&mut self, a: i32, f: f32, target: Id);
    fn hit_field08(&mut self, hit: Id) -> Id;
    fn hit_field_d8(&mut self, hit: Id) -> i32;
    fn reach_radius(&mut self) -> Option<f32>; // 0x00764ea0 -> 0x008ea150
    fn seam_setting(&mut self, which: u8) -> f32;
    fn scene_scale(&mut self, scene: Id) -> f32; // 0x00570980
    fn hit_shapes_all11(&mut self, hit: Id) -> bool;
    fn bound_flags(&mut self, bound: Id) -> u32; // 0x00424270
    fn hit_field110(&mut self, hit: Id) -> V4;
    fn rotate_inverse(&mut self, hit: Id, rel: V4) -> V4; // matrix at hit+0xE0
    fn field3c_root(&mut self, f3c: Id) -> Id; // 0x004371b0
    fn root_v38(&mut self, r: Id);
    fn smart_store(&mut self, info: Info) -> Id; // 0x008e9650 with new info object
    fn smart_obj_v39(&mut self, obj: Id, root: Id);
    fn destroy_spring(&mut self); // 0x00780cc0
}

// 0x007841a0
pub fn build_knockback<H: KbHost>(s: &mut KbState, h: &mut H, target: Id, mode: i32, range: f32) {
    let skip = !h.seam_global_bd80() && target != 0 && h.is_player(target) && !h.obj_v22c(target, 0);
    if skip {
        return;
    }
    if target == 0 {
        return;
    }
    if h.obj_v224(target)
        && h.obj_v304(target) == 3
        && h.obj_v318(target)
        && !h.obj_flag_bit9_c0(target)
    {
        return;
    }
    let f3c = h.obj_field3c(target);
    if f3c == 0 {
        return;
    }
    let scene = h.obj_scene(target);
    let bound = h.scene_bound(scene);
    if bound != 0 {
        let nf = h.scene_node_flags(scene);
        let special = nf.map(|v| v & 8 != 0).unwrap_or(false) || h.is_player(target);
        s.stored_target = target;
        h.flag_clear(target);
        s.range_field = range;
        s.mode_field = mode;
        let mut info = Info::default();
        let bounds;
        if special && h.is_player(target) {
            let (b, _r) = h.scene_bounds_radius(scene);
            bounds = b;
        } else {
            bounds = h.bound_bounds(bound);
        }
        let (origin, direction) = h.look_origin_dir(1);
        let world = if h.field3c_flag24(f3c) & 1 != 0 {
            h.field3c_world(f3c)
        } else {
            h.seam_global_world()
        };
        let mut done = false;
        if s.mode_field == 1 && world != 0 && !h.seam_manager_bit1_244() {
            if h.check_f9490() {
                if let Some(gt) = nonzero(h.seam_global_target()) {
                    let point = h.seam_global_target_pos();
                    if !h.seam_manager_bit1_244() {
                        s.range_field = point.sub(origin).len();
                    }
                    info.position = V4 { x: point.x, y: point.y, z: point.z, w: 0.0 };
                    info.second = h.seam_global_target_field08(gt);
                    done = true;
                }
            }
            if !done {
                let group = h.self_filter_group();
                if let Some((found, q40)) = h.query_world(world, origin, direction, s.range_field, group) {
                    let actor = h.scene_handle_actor(found);
                    if found != 0 && actor == target {
                        if !special {
                            let _ = h.found_bound_bounds(found);
                        }
                        info.second = found;
                        s.range_field *= q40;
                        let p = origin.add(direction.scale(s.range_field));
                        info.position = V4 { x: p.x, y: p.y, z: p.z, w: 0.0 };
                        done = true;
                    }
                }
            }
        }
        if !done {
            info.position = bounds;
            if special {
                let offset = h.scene_offset(scene);
                info.position = info.position.add(offset);
            }
            if !h.seam_manager_bit1_244() {
                let conv = V3 {
                    x: (info.position.x as f64 * HK_TO_NI) as f32,
                    y: (info.position.y as f64 * HK_TO_NI) as f32,
                    z: (info.position.z as f64 * HK_TO_NI) as f32,
                };
                s.range_field = conv.sub(origin).len();
            }
            info.second = h.bound_field08(bound);
        }
        if s.mode_field == 1 {
            h.call_f93c0(5, 20.0, target);
        }
        let hit = info.second;
        if h.hit_field08(hit) != 0 && h.hit_field_d8(hit) != 7 && h.hit_field_d8(hit) != 6 {
            if let Some(r) = h.reach_radius() {
                let mut limit = (r as f64 * HK_TO_NI) as f32;
                limit += 5.0;
                if s.range_field < limit {
                    s.range_field = limit;
                }
            }
            if s.mode_field == 3 {
                if special {
                    info.params.x = h.seam_setting(0);
                    info.params.y = h.seam_setting(1);
                    info.params.w = h.seam_setting(2);
                    info.params.z = h.seam_setting(3);
                } else {
                    info.params.x = h.seam_setting(4);
                    info.params.y = h.seam_setting(5);
                    info.params.w = h.seam_setting(6);
                    info.params.z = h.seam_setting(7);
                }
            } else {
                let mut strength = 1.0f32;
                let mut falloff = 1.0f32;
                if h.is_player(s.stored_target) {
                    let min = h.seam_setting(8);
                    let st = h.seam_setting(9);
                    let a = h.seam_setting(10);
                    let b = h.seam_setting(11);
                    strength = st;
                    let tf = clamp_seam(strength, min_f(min, h.scene_scale(scene)));
                    strength = blend_seam(b, a, strength, min, tf);
                    if h.hit_shapes_all11(hit) {
                        falloff = 0.1;
                        strength *= 0.2;
                    }
                } else {
                    let flags = h.bound_flags(bound);
                    if flags & 0x7f == 14 {
                        falloff = 0.1;
                        strength = 0.5;
                    }
                }
                info.params.x = h.seam_setting(12);
                info.params.y = h.seam_setting(13) * falloff;
                info.params.w = h.seam_setting(14);
                info.params.z = h.seam_setting(15) * strength;
            }
            let rel = info.position.sub(h.hit_field110(hit));
            info.normal = h.rotate_inverse(hit, rel);
            let root = h.field3c_root(f3c);
            if root != 0 {
                h.root_v38(root);
            }
            let obj = h.smart_store(info);
            s.smart = obj;
            let root2 = h.field3c_root(f3c);
            h.smart_obj_v39(obj, root2);
            let root3 = h.field3c_root(f3c);
            if root3 != 0 {
                h.root_v38(root3);
            }
            let sc2 = h.obj_scene(target);
            s.scale_field = h.scene_scale(sc2);
        } else {
            h.destroy_spring();
        }
    } else if mode == 2 {
        s.stored_target = target;
        h.flag_clear(target);
        s.range_field = range;
        s.mode_field = 2;
    }
}

fn nonzero(v: Id) -> Option<Id> {
    if v != 0 { Some(v) } else { None }
}
fn min_f(a: f32, b: f32) -> f32 {
    if a < b { a } else { b }
}
// seam helpers 0x0090d870 / 0x00401e20 / 0x00475740 modelled plainly (FIN to verify)
fn clamp_seam(strength: f32, v: f32) -> f32 {
    let _ = strength;
    v
}
fn blend_seam(b: f32, a: f32, strength: f32, min: f32, tf: f32) -> f32 {
    let _ = (b, a, min, tf);
    strength
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Mock {
        calls: Vec<&'static str>,
    }
    impl KbHost for Mock {
        fn seam_global_bd80(&mut self) -> bool { true }
        fn is_player(&mut self, _a: Id) -> bool { false }
        fn obj_v22c(&mut self, _a: Id, _x: i32) -> bool { false }
        fn obj_v224(&mut self, _a: Id) -> bool { false }
        fn obj_v304(&mut self, _a: Id) -> i32 { 0 }
        fn obj_v318(&mut self, _a: Id) -> bool { false }
        fn obj_flag_bit9_c0(&mut self, _a: Id) -> bool { false }
        fn obj_field3c(&mut self, _a: Id) -> Id { 5 }
        fn obj_scene(&mut self, _a: Id) -> Id { 6 }
        fn scene_bound(&mut self, _s: Id) -> Id { 0 } // no bound
        fn scene_node_flags(&mut self, _s: Id) -> Option<i32> { None }
        fn bound_bounds(&mut self, _b: Id) -> V4 { V4::default() }
        fn scene_bounds_radius(&mut self, _s: Id) -> (V4, f32) { (V4::default(), 0.0) }
        fn flag_clear(&mut self, _a: Id) { self.calls.push("clear"); }
        fn look_origin_dir(&mut self, _m: i32) -> (V3, V3) { (V3::default(), V3::default()) }
        fn field3c_world(&mut self, _f: Id) -> Id { 0 }
        fn field3c_flag24(&mut self, _f: Id) -> i32 { 0 }
        fn seam_global_world(&mut self) -> Id { 0 }
        fn seam_manager_bit1_244(&mut self) -> bool { false }
        fn check_f9490(&mut self) -> bool { false }
        fn seam_global_target(&mut self) -> Id { 0 }
        fn seam_global_target_pos(&mut self) -> V3 { V3::default() }
        fn seam_global_target_field08(&mut self, _t: Id) -> Id { 0 }
        fn query_world(&mut self, _w: Id, _o: V3, _d: V3, _r: f32, _g: i32) -> Option<(Id, f32)> { None }
        fn self_filter_group(&mut self) -> i32 { 0 }
        fn found_bound_bounds(&mut self, _f: Id) -> V4 { V4::default() }
        fn scene_handle_actor(&mut self, _f: Id) -> Id { 0 }
        fn scene_offset(&mut self, _s: Id) -> V4 { V4::default() }
        fn bound_field08(&mut self, _b: Id) -> Id { 0 }
        fn call_f93c0(&mut self, _a: i32, _f: f32, _t: Id) {}
        fn hit_field08(&mut self, _h: Id) -> Id { 0 }
        fn hit_field_d8(&mut self, _h: Id) -> i32 { 0 }
        fn reach_radius(&mut self) -> Option<f32> { None }
        fn seam_setting(&mut self, _w: u8) -> f32 { 0.0 }
        fn scene_scale(&mut self, _s: Id) -> f32 { 0.0 }
        fn hit_shapes_all11(&mut self, _h: Id) -> bool { false }
        fn bound_flags(&mut self, _b: Id) -> u32 { 0 }
        fn hit_field110(&mut self, _h: Id) -> V4 { V4::default() }
        fn rotate_inverse(&mut self, _h: Id, r: V4) -> V4 { r }
        fn field3c_root(&mut self, _f: Id) -> Id { 0 }
        fn root_v38(&mut self, _r: Id) {}
        fn smart_store(&mut self, _i: Info) -> Id { 0 }
        fn smart_obj_v39(&mut self, _o: Id, _r: Id) {}
        fn destroy_spring(&mut self) { self.calls.push("destroy"); }
    }

    #[test]
    fn knockback_mode2_nobound() {
        let mut s = KbState::default();
        let mut h = Mock::default();
        build_knockback(&mut s, &mut h, 42, 2, 33.0);
        assert_eq!(s.stored_target, 42);
        assert_eq!(s.range_field, 33.0);
        assert_eq!(s.mode_field, 2);
        assert_eq!(h.calls, vec!["clear"]);
    }
}
