//! B079 エージェント系 (マルチレイ): マルチレイ×凸の点収集とペア判定。

use crate::b079_agents2::CdBody;
use crate::b079_core::{ContactPoint, MonitorLog, ShapeRayCastInput, ShapeRayCastOutput, Transform, Vec4};

/// マルチレイ形状シーム。
pub trait MultiRayShapeSource {
    /// レイ列 ((始点, 終点) の組。始点 w がレイ長)。
    fn rays(&self) -> &[RayDef];
    /// レイ数。
    fn num_rays(&self) -> usize;
    /// 貫通距離。
    fn ray_penetration_distance(&self) -> f32;
}

/// レイ定義。
#[derive(Clone, Copy, Debug, Default)]
pub struct RayDef {
    /// 始点 (w がレイ長)。
    pub start: Vec4,
    /// 終点。
    pub end: Vec4,
}

/// 凸形状レイキャストシーム。
pub trait ConvexRayShapeSource {
    /// レイキャスト。
    fn cast_ray(&self, input: &ShapeRayCastInput, out: &mut ShapeRayCastOutput) -> bool;
}

/// マルチレイ×凸の点収集 A (ledger-G029:210)。ヒット点は成分補間で求める版。
pub fn multi_ray_convex_agent_a<MR: MultiRayShapeSource, CV: ConvexRayShapeSource>(
    body_a: &CdBody,
    body_b: &CdBody,
    rays_shape: &MR,
    convex_b: &CV,
    monitor: &mut MonitorLog,
    add_point: &mut dyn FnMut(usize, usize, &ContactPoint),
) {
    monitor.timer("multiRay-cvx");
    let b_ta = Transform::set_mul_inverse_mul(&body_a.transform, &body_b.transform);
    for ray in rays_shape.rays() {
        let mut ray_input = ShapeRayCastInput::default();
        ray_input.from = b_ta.transformed_pos(&ray.start);
        ray_input.to = b_ta.transformed_pos(&ray.end);
        let mut ray_results = ShapeRayCastOutput::default();
        if convex_b.cast_ray(&ray_input, &mut ray_results) {
            let t = ray_results.hit_fraction;
            let s = 1.0 - t;
            let hitpoint = Vec4::new(
                s * ray_input.from.x() + t * ray_input.to.x(),
                s * ray_input.from.y() + t * ray_input.to.y(),
                s * ray_input.from.z() + t * ray_input.to.z(),
                s * ray_input.from.w() + t * ray_input.to.w(),
            );
            let mut event = ContactPoint::default();
            event.position = body_b.transform.transformed_pos(&hitpoint);
            event.separating_normal = body_b.transform.rotated_dir(&ray_results.normal);
            event.set_distance((ray_results.hit_fraction - 1.0) * ray.start.w() + rays_shape.ray_penetration_distance());
            add_point(body_a.id, body_b.id, &event);
        }
    }
    monitor.timer("end");
}

/// マルチレイ×凸の点収集 B (ledger-G029:211)。ヒット点は4成分補間で求める版。
pub fn multi_ray_convex_agent_b<MR: MultiRayShapeSource, CV: ConvexRayShapeSource>(
    body_a: &CdBody,
    body_b: &CdBody,
    rays_shape: &MR,
    convex_b: &CV,
    monitor: &mut MonitorLog,
    add_point: &mut dyn FnMut(usize, usize, &ContactPoint),
) {
    monitor.timer("multiRay-cvx");
    let b_ta = Transform::set_mul_inverse_mul(&body_a.transform, &body_b.transform);
    for ray in rays_shape.rays() {
        let mut ray_input = ShapeRayCastInput::default();
        ray_input.from = b_ta.transformed_pos(&ray.start);
        ray_input.to = b_ta.transformed_pos(&ray.end);
        let mut ray_results = ShapeRayCastOutput::default();
        if convex_b.cast_ray(&ray_input, &mut ray_results) {
            let normal = ray_results.normal;
            let dist = ray_results.hit_fraction;
            let hitpoint = Vec4::interpolate4(&ray_input.from, &ray_input.to, dist);
            let mut event = ContactPoint::default();
            event.position = body_b.transform.transformed_pos(&hitpoint);
            event.separating_normal = body_b.transform.rotated_dir(&normal);
            event.set_distance((dist - 1.0) * ray.start.w() + rays_shape.ray_penetration_distance());
            add_point(body_a.id, body_b.id, &event);
        }
    }
    monitor.timer("end");
}

/// マルチレイ×凸のペア判定 (ledger-G029:212)。早期終了フラグが出るまでレイを走査する。
pub fn multi_ray_convex_pair_agent<MR: MultiRayShapeSource, CV: ConvexRayShapeSource>(
    body_a: &CdBody,
    body_b: &CdBody,
    rays_shape: &MR,
    convex_b: &CV,
    monitor: &mut MonitorLog,
    early_out: &dyn Fn() -> bool,
    add_pair: &mut dyn FnMut(usize, usize),
) {
    monitor.timer("multiRay-cnvx-getPen");
    let b_ta = Transform::set_mul_inverse_mul(&body_a.transform, &body_b.transform);
    let mut n_rays = rays_shape.num_rays();
    let rays = rays_shape.rays();
    let mut idx = 0usize;
    let mut ray_results = ShapeRayCastOutput::default();
    while n_rays > 0 && !early_out() {
        n_rays -= 1;
        let ray = &rays[idx];
        let mut ray_input = ShapeRayCastInput::default();
        ray_input.from = b_ta.transformed_pos(&ray.start);
        ray_input.to = b_ta.transformed_pos(&ray.end);
        if convex_b.cast_ray(&ray_input, &mut ray_results) {
            add_pair(body_a.id, body_b.id);
        }
        idx += 1;
    }
    monitor.timer("end");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::b079_agents::ShapeAabbSource;
    use crate::b079_agents2::{
        bv_tree_agent_query, height_field_pair_agent, height_field_point_agent, BvTreeShapeSource,
        HeightFieldCollideSource, ProcessCollisionInput, SphereRepShapeSource,
    };
    use crate::b079_core::{Aabb, Transform};

    struct BoxShape {
        half: Vec4,
    }
    impl ShapeAabbSource for BoxShape {
        fn get_aabb(&self, t: &Transform, _tol: f32, out: &mut Aabb) {
            out.min = t.transformed_pos(&self.half.neg4());
            out.max = t.transformed_pos(&self.half);
        }
    }
    impl BvTreeShapeSource for BoxShape {
        fn query_aabb(&self, _aabb: &Aabb, hit_list: &mut [u32]) -> i32 {
            hit_list[0] = 5;
            hit_list[1] = 3;
            2
        }
    }

    #[test]
    fn bv_query_non_continuous_sorts_and_terminates() {
        let a = CdBody { id: 1, ..Default::default() };
        let b = CdBody { id: 2, ..Default::default() };
        let shape = BoxShape { half: Vec4::new(1.0, 1.0, 1.0, 0.0) };
        let input = ProcessCollisionInput { use_continuous_physics: false, tolerance: 0.1, step_delta_time: 0.016 };
        let mut hits = [0u32; 8];
        let n = bv_tree_agent_query(&a, &b, &shape, &shape, &Transform::identity(), &Vec4::zero(), &input, None, &mut hits, &mut |_, _| 0);
        assert_eq!(n, 2);
        assert_eq!(hits[0], 3);
        assert_eq!(hits[1], 5);
        assert_eq!(hits[2], 0xffff_ffff);
    }

    #[test]
    fn bv_query_cached_contains_returns_minus_one() {
        let a = CdBody::default();
        let b = CdBody::default();
        let shape = BoxShape { half: Vec4::new(1.0, 1.0, 1.0, 0.0) };
        let input = ProcessCollisionInput { use_continuous_physics: false, tolerance: 0.0, step_delta_time: 0.0 };
        let mut cached = Aabb { min: Vec4::all(-10.0), max: Vec4::all(10.0) };
        let mut hits = [0u32; 4];
        let n = bv_tree_agent_query(&a, &b, &shape, &shape, &Transform::identity(), &Vec4::zero(), &input, Some(&mut cached), &mut hits, &mut |_, _| 0);
        assert_eq!(n, -1);
    }

    struct OneSphere;
    impl SphereRepShapeSource for OneSphere {
        fn num_collision_spheres(&self) -> usize {
            1
        }
        fn collision_spheres(&self) -> Vec<Vec4> {
            vec![Vec4::new(0.0, 0.0, 0.0, 1.0)]
        }
    }
    struct HfResult(f32);
    impl HeightFieldCollideSource for HfResult {
        fn collide_spheres(&self, spheres: &[Vec4], _tol: f32) -> Vec<Vec4> {
            spheres.iter().map(|_| Vec4::new(0.0, 1.0, 0.0, self.0)).collect()
        }
    }

    #[test]
    fn height_field_point_agent_generates_point() {
        let cs = CdBody { id: 1, ..Default::default() };
        let hf = CdBody { id: 2, ..Default::default() };
        let mut mon = MonitorLog::default();
        let mut got: Vec<ContactPoint> = Vec::new();
        height_field_point_agent(&cs, &hf, &OneSphere, &HfResult(-0.5), 0.1, &mut mon, &mut |_, _, p| got.push(*p));
        assert_eq!(got.len(), 1);
        // position = sphere(0,0,0,1) + out(0,1,0,-0.5) * (-1 - (-0.5)) = (0,-0.5,0,1.25)
        assert_eq!(got[0].position, Vec4::new(0.0, -0.5, 0.0, 1.25));
        assert_eq!(got[0].distance(), -0.5);
    }

    #[test]
    fn height_field_pair_agent_negative_only() {
        let cs = CdBody { id: 1, ..Default::default() };
        let hf = CdBody { id: 2, ..Default::default() };
        let mut mon = MonitorLog::default();
        let mut pairs = 0;
        height_field_pair_agent(&cs, &hf, &OneSphere, &HfResult(0.5), 0.1, &mut mon, &mut |_, _| pairs += 1);
        assert_eq!(pairs, 0);
        height_field_pair_agent(&cs, &hf, &OneSphere, &HfResult(-0.1), 0.1, &mut mon, &mut |_, _| pairs += 1);
        assert_eq!(pairs, 1);
    }

    struct TwoRays;
    impl MultiRayShapeSource for TwoRays {
        fn rays(&self) -> &[RayDef] {
            static RAYS: [RayDef; 2] = [
                RayDef { start: Vec4 { v: [0.0, 0.0, 0.0, 10.0] }, end: Vec4 { v: [0.0, 0.0, -10.0, 0.0] } },
                RayDef { start: Vec4 { v: [5.0, 0.0, 0.0, 10.0] }, end: Vec4 { v: [5.0, 0.0, -10.0, 0.0] } },
            ];
            &RAYS
        }
        fn num_rays(&self) -> usize {
            2
        }
        fn ray_penetration_distance(&self) -> f32 {
            0.25
        }
    }
    struct HitOnce;
    impl ConvexRayShapeSource for HitOnce {
        fn cast_ray(&self, input: &ShapeRayCastInput, out: &mut ShapeRayCastOutput) -> bool {
            if input.from.x() == 0.0 {
                out.hit_fraction = 0.5;
                out.normal = Vec4::new(0.0, 0.0, 1.0, 0.0);
                true
            } else {
                false
            }
        }
    }

    #[test]
    fn multi_ray_agent_b_distance() {
        let a = CdBody { id: 1, ..Default::default() };
        let b = CdBody { id: 2, ..Default::default() };
        let mut mon = MonitorLog::default();
        let mut got: Vec<ContactPoint> = Vec::new();
        multi_ray_convex_agent_b(&a, &b, &TwoRays, &HitOnce, &mut mon, &mut |_, _, p| got.push(*p));
        assert_eq!(got.len(), 1);
        // distance = (0.5 - 1) * 10 + 0.25 = -4.75
        assert_eq!(got[0].distance(), -4.75);
        // w は補間で 10→0 の中点 5.0
        assert_eq!(got[0].position, Vec4::new(0.0, 0.0, -5.0, 5.0));
    }
}
