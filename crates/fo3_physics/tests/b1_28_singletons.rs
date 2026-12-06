use fo3_physics::frustum::{frustums_overlap, CuboidView, FrustumSeams, Plane, Vec3};
use fo3_physics::gjk::{Geometry, StepResult, Support, SupportSeams};
use fo3_physics::vec4::Vec4;

// ---------- GJK ----------
struct GjkDouble {
    support_c: Vec4,
    along_dist: f32,
    weights: [f32; 3],
    committed: Vec<char>,
}
impl SupportSeams for GjkDouble {
    fn support_for_direction(&mut self, _g: &mut Geometry, _d: &Vec4, s: &mut Support) {
        s.c = self.support_c;
        s.a = self.support_c;
    }
    fn commit_support(&mut self, g: &mut Geometry, s: &Support) {
        self.committed.push('c');
        if g.simplex.is_empty() {
            g.simplex = vec![s.c];
            g.shape_points = vec![s.a];
        }
    }
    fn support_along(&mut self, _g: &mut Geometry, _d: &Vec4, _s: &[Vec4], sup: &mut Support, dist: &mut f32) {
        sup.c = self.support_c;
        *dist = self.along_dist;
    }
    fn triangle_weights(&mut self, _k: &Vec4, _a: &Vec4, _b: &Vec4, _c: &Vec4, w: &mut [f32; 3]) {
        *w = self.weights;
    }
    fn fallback_direction(&self) -> Vec4 {
        Vec4 { x: 1.0, y: 0.0, z: 0.0, w: 0.0 }
    }
    fn triangle_constant(&self) -> Vec4 {
        Vec4::default()
    }
}
fn geom(size: u32, simplex: Vec<Vec4>) -> Geometry {
    Geometry {
        unk00: Vec4::default(),
        unk10: Vec4::default(),
        unk20: Vec4::default(),
        unk30: Vec4::default(),
        unk40: 1.0,
        unk44: 0.0,
        unk48: 0.0,
        unk4c: 0.0,
        unk50: 0.5,
        shape_points: simplex.clone(),
        simplex,
        simplex_size: size,
    }
}
fn v(x: f32, y: f32, z: f32) -> Vec4 {
    Vec4 { x, y, z, w: 0.0 }
}

#[test]
fn t_gjk_stage4_reject() {
    let mut g = geom(4, vec![v(0., 0., 0.), v(1., 0., 0.), v(0., 1., 0.), v(0., 0., 1.)]);
    let mut d = GjkDouble { support_c: v(0., 0., 0.), along_dist: 0.0, weights: [1., 0., 0.], committed: vec![] };
    let mut r = StepResult::default();
    let (ret, status) = g.simplex_step(&mut d, &mut r);
    assert_eq!((ret, status), (0, 0));
}

#[test]
fn t_gjk_stage4_boundary_equal_descends() {
    // dot*dot == len*unk50 exactly: s3 chosen so dot = sqrt(0.5) is not exact;
    // use axis case: normal=(0,0,1) len=1, d=(0,0,1) dot=1, unk50=1.0 -> prod=1 == dot^2 -> descend.
    let mut g = geom(4, vec![v(0., 0., 0.), v(1., 0., 0.), v(0., 1., 0.), v(0., 0., 1.)]);
    g.unk50 = 1.0;
    let mut d = GjkDouble { support_c: v(0., 0., 0.), along_dist: 0.0, weights: [1., 0., 0.], committed: vec![] };
    let mut r = StepResult::default();
    let (ret, status) = g.simplex_step(&mut d, &mut r);
    // Descends to stage3 -> triangle support (dist 0 < unk40=1) -> out-triangle.
    assert_eq!((ret, status), (1, 0));
    assert_eq!(r.distance, 0.0);
    assert_eq!(r.point, v(0., 0., 0.));
}

#[test]
fn t_gjk_default_size() {
    let mut g = geom(5, vec![v(0., 0., 0.)]);
    let mut d = GjkDouble { support_c: v(0., 0., 0.), along_dist: 0.0, weights: [0.; 3], committed: vec![] };
    let mut r = StepResult::default();
    assert_eq!(g.simplex_step(&mut d, &mut r), (1, 3));
}

#[test]
fn t_gjk_stage0_out_point() {
    let mut g = geom(0, vec![]);
    g.unk50 = 0.25;
    let mut d = GjkDouble { support_c: v(0.1, 0., 0.), along_dist: 0.0, weights: [0.; 3], committed: vec![] };
    let mut r = StepResult::default();
    let (ret, status) = g.simplex_step(&mut d, &mut r);
    assert_eq!((ret, status), (1, 0));
    assert!((r.distance - 0.1).abs() < 1e-6);
    assert_eq!(r.normal, v(1., 0., 0.)); // fallback direction (unk30 is zero)
}

// ---------- Frustum ----------
struct FrustumDouble {
    planes: [Plane; 6],
}
impl FrustumSeams for FrustumDouble {
    fn build_planes(&mut self, _c: &CuboidView) -> [Plane; 6] {
        self.planes
    }
}
fn cuboid() -> CuboidView {
    CuboidView {
        position: Vec3 { x: 0.0, y: 0.0, z: 0.0 },
        basis: [1., 0., 0., 0., 1., 0., 0., 0., 1.],
        up_scale: 1.0,
        right_scale: 1.0,
        far_dist: 2.0,
        plane_source: 0,
    }
}
fn plane(nx: f32, ny: f32, nz: f32, c: f32) -> Plane {
    Plane { normal: Vec3 { x: nx, y: ny, z: nz }, constant: c }
}

#[test]
fn t_frustum_all_front_returns_1() {
    let mut d = FrustumDouble { planes: [plane(0., 0., 1., -100.); 6] };
    assert_eq!(frustums_overlap(&mut d, &cuboid(), &cuboid()), 1);
}

#[test]
fn t_frustum_all_behind_returns_0() {
    let mut d = FrustumDouble { planes: [plane(0., 0., 1., 100.); 6] };
    assert_eq!(frustums_overlap(&mut d, &cuboid(), &cuboid()), 0);
}

#[test]
fn t_frustum_edge_on_plane_returns_1() {
    // All vertices exactly on plane z=0 for verts with z=0: apex side 0.
    // Planes: five behind-planes and one z=0 plane; phase2 edge from apex
    // has r1==0; choose all planes = z=0 plane: every vertex with z!=0 is
    // side 1 or 2; apex edges: v1=apex (0), v2 far corner z=+2 -> r2=1,
    // crossing at fraction 0, point=apex, other planes side 0 != 2 -> return 1.
    let mut d = FrustumDouble { planes: [plane(0., 0., 1., 0.); 6] };
    assert_eq!(frustums_overlap(&mut d, &cuboid(), &cuboid()), 1);
}
