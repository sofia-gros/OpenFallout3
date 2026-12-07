//! B079 形状系 (後半): 形状基底・平面速度判定・移動面/速度射影ヘルパ。

use crate::b079_core::{ContactPoint, Vec4};

/// 形状基底の構築 (ledger-G029:26): フラグ0化・所有ポインタ格納・回転単位化・ベクトル0化。
#[derive(Clone, Copy, Debug, Default)]
pub struct ShapeBase {
    /// フラグ領域 (構築時に 0)。
    pub flag08: i32,
    /// 回転 (構築時に単位化)。
    pub rotation: [f32; 4],
    /// ベクトル (構築時に 0 化)。
    pub vec: Vec4,
    /// 所有オブジェクト識別子 (引数そのまま)。
    pub owner: usize,
}

/// 形状基底を構築する。
pub fn shape_base_new(owner: usize) -> ShapeBase {
    ShapeBase { flag08: 0, rotation: [0.0, 0.0, 0.0, 1.0], vec: Vec4::zero(), owner }
}

/// 平面 (点 + 法線)。
#[derive(Clone, Copy, Debug, Default)]
pub struct PlaneVec {
    /// 平面上の点。
    pub point: Vec4,
    /// 法線。
    pub normal: Vec4,
}

/// 平面に対する速度の接近判定 (ledger-G029:28): 相対速度の法線成分が -0.001 未満なら真。
pub fn plane_velocity_approaching(plane: &PlaneVec, velocity: &Vec4) -> bool {
    let relative = Vec4::new(
        velocity.v[0] - plane.point.v[0],
        velocity.v[1] - plane.point.v[1],
        velocity.v[2] - plane.point.v[2],
        0.0,
    );
    let plane_velocity =
        plane.normal.v[0] * relative.v[0] + plane.normal.v[1] * relative.v[1] + plane.normal.v[2] * relative.v[2];
    if plane_velocity >= -0.001 {
        return false;
    }
    true
}

/// 移動面モディファイア (ledger-G029:11)。
#[derive(Clone, Copy, Debug, Default)]
pub struct MovingSurfaceModifier {
    /// 面の速度。
    pub velocity: Vec4,
}

/// 移動面の速度射影を vel_out へ加算する。
/// vel = velocity; vel -= (vel・法線) * vel; vel_out += vel の順序をそのまま写す。
pub fn moving_surface_apply(modifier: &MovingSurfaceModifier, cp: &ContactPoint, vel_out: &mut Vec4) {
    let mut vel = modifier.velocity;
    let s = vel.dot3(&cp.separating_normal);
    vel = vel.sub_mul(&vel, s);
    *vel_out = vel_out.add(&vel);
}

/// 接触速度射影ヘルパの所有者 (ledger-G029:12)。
#[derive(Clone, Copy, Debug, Default)]
pub struct VelocityProjectionOwner {
    /// 射影元ベクトル。
    pub vec: Vec4,
}

/// 法線方向成分を除いたベクトルを out から引く: v = vec - (n・v)v; out -= v。
pub fn velocity_projection_apply(owner: &VelocityProjectionOwner, normal: &Vec4, out: &mut Vec4) {
    let mut v = owner.vec;
    let d = normal.dot3(&v);
    let t = v.mul_scalar(d);
    v = v.sub(&t);
    *out = out.sub(&v);
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::b079_core::{MonitorLog, ShapeRayCastInput, ShapeRayCastOutput};
    use crate::b079_shapes::{
        capsule_cast_ray, line_segment_support, segment_segment_closest, triangle_cast_ray, CapsuleShape,
        LineSegment, TriangleShape, EXTRA_HIT_BODY,
    };

    fn tri() -> TriangleShape {
        TriangleShape {
            vertices: [Vec4::new(0.0, 0.0, 0.0, 0.0), Vec4::new(1.0, 0.0, 0.0, 0.0), Vec4::new(0.0, 1.0, 0.0, 0.0)],
        }
    }

    #[test]
    fn triangle_hit_center() {
        let input = ShapeRayCastInput { from: Vec4::new(0.25, 0.25, 1.0, 0.0), to: Vec4::new(0.25, 0.25, -1.0, 0.0) };
        let mut out = ShapeRayCastOutput::default();
        let mut mon = MonitorLog::default();
        assert!(triangle_cast_ray(&tri(), &input, &mut out, &mut mon));
        assert_eq!(out.hit_fraction, 0.5);
        assert_eq!(out.normal, Vec4::new(0.0, 0.0, 1.0, 0.0));
        assert_eq!(out.key, 0xffff_ffff);
    }

    #[test]
    fn triangle_miss_outside_and_parallel() {
        let mut mon = MonitorLog::default();
        let input = ShapeRayCastInput { from: Vec4::new(2.0, 2.0, 1.0, 0.0), to: Vec4::new(2.0, 2.0, -1.0, 0.0) };
        let mut out = ShapeRayCastOutput::default();
        assert!(!triangle_cast_ray(&tri(), &input, &mut out, &mut mon));
        // 平面と平行 (両端とも z=1)
        let input2 = ShapeRayCastInput { from: Vec4::new(0.25, 0.25, 1.0, 0.0), to: Vec4::new(0.5, 0.25, 1.0, 0.0) };
        assert!(!triangle_cast_ray(&tri(), &input2, &mut out, &mut mon));
    }

    #[test]
    fn segment_support_index() {
        let seg = LineSegment { start: Vec4::new(0.0, 0.0, 0.0, 0.0), end: Vec4::new(2.0, 0.0, 0.0, 0.0) };
        let mut out = Vec4::zero();
        line_segment_support(&seg, &Vec4::new(1.0, 0.0, 0.0, 0.0), &mut out);
        assert_eq!(out.x(), 2.0);
        assert_eq!(out.int24w(), 0x10);
        line_segment_support(&seg, &Vec4::new(-1.0, 0.0, 0.0, 0.0), &mut out);
        assert_eq!(out.x(), 0.0);
        assert_eq!(out.int24w(), 0);
    }

    #[test]
    fn segment_segment_parallel_lines() {
        // 平行な2線分: 方向 (1,0,0) 同士、オフセット (0,3,0) → 距離二乗 9
        let (dsq, t, u, p, q) = segment_segment_closest(
            &Vec4::new(0.0, 0.0, 0.0, 0.0),
            &Vec4::new(1.0, 0.0, 0.0, 0.0),
            &Vec4::new(0.0, 3.0, 0.0, 0.0),
            &Vec4::new(1.0, 0.0, 0.0, 0.0),
        );
        assert_eq!(dsq, 9.0);
        assert_eq!(t, 0.0);
        assert_eq!(u, 0.0);
        assert_eq!(p, Vec4::new(0.0, 0.0, 0.0, 0.0));
        assert_eq!(q, Vec4::new(0.0, 3.0, 0.0, 0.0));
    }

    #[test]
    fn segment_segment_crossing() {
        // x軸線分と、それを横切る y 方向線分 (交点は原点付近)
        let (dsq, t, u, _, _) = segment_segment_closest(
            &Vec4::new(-1.0, 0.0, 0.0, 0.0),
            &Vec4::new(1.0, 0.0, 0.0, 0.0),
            &Vec4::new(0.0, -1.0, 0.0, 0.0),
            &Vec4::new(0.0, 1.0, 0.0, 0.0),
        );
        assert_eq!(dsq, 0.0);
        assert_eq!(t, 1.0);
        assert_eq!(u, 1.0);
    }

    #[test]
    fn plane_velocity_threshold() {
        let plane = PlaneVec { point: Vec4::zero(), normal: Vec4::new(0.0, 0.0, 1.0, 0.0) };
        assert!(plane_velocity_approaching(&plane, &Vec4::new(0.0, 0.0, -0.002, 0.0)));
        assert!(!plane_velocity_approaching(&plane, &Vec4::new(0.0, 0.0, -0.001, 0.0)));
        assert!(!plane_velocity_approaching(&plane, &Vec4::new(0.0, 0.0, 1.0, 0.0)));
    }

    #[test]
    fn moving_surface_projection() {
        // velocity=(2,0,0), normal=(1,0,0): vel・n=2 → vel -= 2*vel = (-2,0,0)
        let m = MovingSurfaceModifier { velocity: Vec4::new(2.0, 0.0, 0.0, 0.0) };
        let cp = ContactPoint { position: Vec4::zero(), separating_normal: Vec4::new(1.0, 0.0, 0.0, 0.0) };
        let mut out = Vec4::new(1.0, 1.0, 1.0, 1.0);
        moving_surface_apply(&m, &cp, &mut out);
        assert_eq!(out, Vec4::new(-1.0, 1.0, 1.0, 1.0));
    }

    #[test]
    fn velocity_projection() {
        // vec=(1,2,3), n=(0,0,1): d=3, t=d*vec=(3,6,9), v=vec-t=(-2,-4,-6); out=(10,10,10)-v=(12,14,16)
        let owner = VelocityProjectionOwner { vec: Vec4::new(1.0, 2.0, 3.0, 0.0) };
        let mut out = Vec4::new(10.0, 10.0, 10.0, 0.0);
        velocity_projection_apply(&owner, &Vec4::new(0.0, 0.0, 1.0, 0.0), &mut out);
        assert_eq!(out, Vec4::new(12.0, 14.0, 16.0, 0.0));
    }

    #[test]
    fn capsule_body_hit() {
        // 軸は x 方向 (0..2, y=z=0)、半径1。レイは y=0.5 を x 方向へ直進 → 円柱部ヒット
        let shape = CapsuleShape { vertices: [Vec4::new(0.0, 0.0, 0.0, 0.0), Vec4::new(2.0, 0.0, 0.0, 0.0)], radius: 1.0 };
        let input = ShapeRayCastInput { from: Vec4::new(1.0, 0.5, -3.0, 0.0), to: Vec4::new(1.0, 0.5, 3.0, 0.0) };
        let mut out = ShapeRayCastOutput::default();
        let mut mon = MonitorLog::default();
        let closest = |p: &Vec4, a: &Vec4, b: &Vec4| {
            let ab = b.sub(a);
            let t = (p.sub(a).dot3(&ab) / ab.length_squared3()).clamp(0.0, 1.0);
            Vec4::interpolate4(a, b, t)
        };
        let sphere = |_r: f32, _i: &ShapeRayCastInput, _o: &mut ShapeRayCastOutput| false;
        assert!(capsule_cast_ray(&shape, &input, &mut out, &mut mon, &closest, &sphere));
        assert_eq!(out.extra_info, EXTRA_HIT_BODY);
        // 侵入割合: z=-3 から円柱表面 z=-sqrt(1-0.25) まで
        let expect = (3.0 - (0.75_f32).sqrt()) / 6.0;
        assert!((out.hit_fraction - expect).abs() < 1e-6, "{} vs {}", out.hit_fraction, expect);
    }
}
