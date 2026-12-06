//! B061 テスト (fo3_physics 側)。期待値は台帳トレースの定数・式から独立に計算したリテラル。

use crate::b061_physics_g028::*;
use crate::b061_vec_inertia::*;

fn approx(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-5
}

#[test]
fn plane_equations_unit_triangle() {
    // tri = (0,0,0),(1,0,0),(0,1,0): e0=(-1,1,0), e1=(0,-1,0)... 検証は法線方向のみ簡易確認
    let tri = [[0.0, 0.0, 0.0, 0.0], [1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0]];
    let (plane, cols) = triangle_plane_equations_cached(&tri, 1.0, [1.0, 1.0, 1.0], 2.0);
    // n = e0 x e1, e0 = tri[2]-tri[1] = (-1,1,0), e1 = tri[0]-tri[2] = (0,-1,0)
    // cross = (1*0-0*(-1), 0*0-(-1)*0, (-1)(-1)-1*0) = (0,0,1)
    assert!(approx(plane[2], 1.0));
    assert!(approx(cols[3][0], -2.0));
    assert!(approx(cols[0][3], 0.0));
    assert!(approx(cols[2][3], 1.0));
}

#[test]
fn point_cloud_inertia_two_points() {
    // 2点 (1,0,0),(-1,0,0), mass=2: 点質量1, 重心0
    // Ixx=0, Iyy=Izz= (1^2)*1 *2 = 2
    let verts = [[1.0, 0.0, 0.0, 0.0], [-1.0, 0.0, 0.0, 0.0]];
    let p = inertia_from_point_cloud(&verts, 2.0).unwrap();
    assert!(approx(p.inertia[0][0], 0.0));
    assert!(approx(p.inertia[1][1], 2.0));
    assert!(approx(p.inertia[2][2], 2.0));
    assert!(inertia_from_point_cloud(&[], 1.0).is_none());
}

#[test]
fn triangle_thin_inertia() {
    // v0=(0,0,0) v1=(1,0,0) v2=(0,1,0), mass=12, thickness=0
    // com=(1/3,1/3,0)
    // Ixx要素 = 12/12*(9*(1/3)^2 + 0+1+0) = 1+1 = 2 (x成分の二乗和)
    // 同様 Iyy=2, Izz=0, Ixy = (9*(1/9) + 0+0+0)=1
    // it = [[Iyy+Izz, -Ixy, -Ixz],...] = [[2,-1,0],[-1,2,0],[0,0,4]]
    let shift = |_com: Vec4, _m: f32, it: Mat3| it;
    let geom = |_: &[Vec4], _: f32| MassProperties::default();
    let p = inertia_from_triangle(
        [0.0, 0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        12.0,
        0.0,
        &shift,
        &geom,
    )
    .unwrap();
    assert!(approx(p.inertia[0][0], 2.0));
    assert!(approx(p.inertia[0][1], -1.0));
    assert!(approx(p.inertia[2][2], 4.0));
    assert!(approx(p.volume, 0.0));
}

#[test]
fn capsule_params() {
    let c = capsule_element_params([0.0, 0.0, 0.0, 0.0], [0.0, 0.0, 2.0, 0.0], 1.0, 3.0, false).unwrap();
    assert!(approx(c.height, 2.0));
    assert!(!c.needs_rotation);
    assert!(approx(c.volume_of_cylinder, std::f32::consts::PI * 2.0));
    assert!(approx(c.cylinder_inertia_diag[2], 0.5));
    assert!(approx(c.cap_com_offset, 0.375));
    assert!(capsule_element_params([0.0; 4], [0.0; 4], 1.0, 1.0, true).is_none());
}

#[test]
fn segment_params_parallel() {
    // 平行な線分: A (0,0,0)-(1,0,0), B (0,1,0)-(1,1,0)
    let (t, u, _v, swapped) = segment_segment_params(
        [[0.0, 0.0, 0.0, 0.0], [1.0, 0.0, 0.0, 0.0]],
        [[0.0, 1.0, 0.0, 0.0], [1.0, 1.0, 0.0, 0.0]],
    );
    assert!(!swapped);
    assert!(approx(t, 0.0) || approx(t, 1.0));
    assert!(approx(u, 0.0) || approx(u, 1.0));
}

#[test]
fn jump_and_distance() {
    // up=(0,3,0) node_scale=1: len=3, 正規化 (0,1,0), k=2*3*2=12, ang=sqrt(12)
    let v = jump_velocity([0.0, 3.0, 0.0, 0.0], 1.0, 2.0, [1.0, 1.0, 9.0, 1.0]);
    assert!(approx(v[0], 1.0));
    assert!(approx(v[1], 1.0 - 12.0f32.sqrt()));
    assert!(approx(v[2], 0.0));
    assert!(start_distance_exceeded([0.0; 4], [10.0, 0.0, 0.0, 0.0]));
    assert!(!start_distance_exceeded([0.0; 4], [1.0, 0.0, 0.0, 0.0]));
}
