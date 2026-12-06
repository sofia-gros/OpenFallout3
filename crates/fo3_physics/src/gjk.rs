// GJK-style simplex step (canon VA 0x00a7e7f0), using crate::vec4 primitives.
use crate::vec4::{inverse_root, perpendicular, Vec4};
#[derive(Clone, Copy, Default)]
pub struct Support {
    pub c: Vec4,
    pub a: Vec4,
    pub b: Vec4,
    pub flag: i32,
}

#[derive(Clone, Copy, Default)]
pub struct StepResult {
    pub normal: Vec4,
    pub point: Vec4,
    pub distance: f32,
}

/// Named seams for the support-mapping callees of the solver.
pub trait SupportSeams {
    /// Support point for a direction, filling `support` (canon callee A).
    fn support_for_direction(&mut self, geom: &mut Geometry, dir: &Vec4, support: &mut Support);
    /// Commits a support point into the simplex (canon callee B).
    fn commit_support(&mut self, geom: &mut Geometry, support: &Support);
    /// Support search along a direction over the simplex (canon callee C),
    /// returns the support and writes a distance-like scalar.
    fn support_along(
        &mut self,
        geom: &mut Geometry,
        dir: &Vec4,
        simplex: &[Vec4],
        support: &mut Support,
        dist: &mut f32,
    );
    /// Barycentric weights of the origin projection on a triangle (canon callee D).
    fn triangle_weights(&mut self, k: &Vec4, a: &Vec4, b: &Vec4, c: &Vec4, weights: &mut [f32; 3]);
    /// Fallback direction used when the negated field is near zero (canon global).
    fn fallback_direction(&self) -> Vec4;
    /// Constant vector used by the triangle exit (canon global).
    fn triangle_constant(&self) -> Vec4;
}

pub struct Geometry {
    pub unk00: Vec4,
    pub unk10: Vec4,
    pub unk20: Vec4,
    pub unk30: Vec4,
    pub unk40: f32,
    pub unk44: f32,
    pub unk48: f32,
    pub unk4c: f32,
    pub unk50: f32,
    /// Support points of the first shape, parallel to `simplex`.
    pub shape_points: Vec<Vec4>,
    /// Simplex vertices.
    pub simplex: Vec<Vec4>,
    pub simplex_size: u32,
}

impl Geometry {
    fn s(&self, i: usize) -> Vec4 {
        self.simplex[i]
    }

    /// The simplex step. Returns (return_value, status written through the out param).
    pub fn simplex_step<S: SupportSeams>(
        &mut self,
        seams: &mut S,
        result: &mut StepResult,
    ) -> (i32, i32) {
        let mut best: i32 = -1;
        let mut normal = Vec4::default();
        let mut direction = Vec4::default();
        let mut support = Support::default();
        let mut support2 = Support::default();
        let mut status: i32 = 0;

        // Stage dispatch mirrors the canon switch with fallthrough-by-goto.
        #[derive(Clone, Copy, PartialEq)]
        enum Stage {
            Stage0,
            Stage1,
            Stage2,
            Stage3,
            Stage4,
            PointSupport,
            LineSupport,
            TriangleSupport,
            OutPoint,
            OutLine,
            OutTriangle,
            FailedDefault,
            Done,
        }
        let mut stage = match self.simplex_size {
            0 => Stage::Stage0,
            1 => Stage::Stage1,
            2 => Stage::Stage2,
            3 => Stage::Stage3,
            4 => Stage::Stage4,
            _ => Stage::FailedDefault,
        };
        let mut ret: i32 = 0;
        loop {
            match stage {
                Stage::Stage4 => {
                    let mut e1 = Vec4::default();
                    let mut e2 = Vec4::default();
                    let mut d = Vec4::default();
                    e1.set_sub(&self.s(0), &self.s(1));
                    e2.set_sub(&self.s(1), &self.s(2));
                    normal.set_cross(&e1, &e2);
                    let len = normal.length2();
                    d.set_sub(&self.s(3), &self.s(0));
                    let dot = normal.dot(&d);
                    let lim = self.unk50;
                    let prod = len * lim;
                    if dot * dot <= prod {
                        if best < 3 {
                            self.simplex_size = 3;
                            stage = Stage::Stage3;
                        } else {
                            status = 3;
                            ret = 1;
                            stage = Stage::Done;
                        }
                    } else {
                        status = 0;
                        ret = 0;
                        stage = Stage::Done;
                    }
                }
                Stage::Stage3 => {
                    let mut e1 = Vec4::default();
                    let mut e2 = Vec4::default();
                    e1.set_sub(&self.s(0), &self.s(1));
                    e2.set_sub(&self.s(1), &self.s(2));
                    normal.set_cross(&e1, &e2);
                    let len = normal.length2();
                    if len == 0.0 {
                        let two: i32 = 2;
                        if best < two {
                            self.simplex_size = two as u32;
                            stage = Stage::Stage2;
                        } else {
                            stage = Stage::OutLine;
                        }
                    } else {
                        stage = Stage::TriangleSupport;
                    }
                }
                Stage::Stage2 => {
                    let mut e = Vec4::default();
                    e.set_sub(&self.s(0), &self.s(1));
                    let len = e.length2();
                    if !(len <= self.unk50) {
                        stage = Stage::LineSupport;
                    } else if best < 1 {
                        self.simplex_size = 1;
                        stage = Stage::Stage1;
                    } else {
                        status = 3;
                        ret = 1;
                        stage = Stage::Done;
                    }
                }
                Stage::Stage1 => {
                    let len = self.s(0).length2();
                    if !(len <= self.unk50) {
                        stage = Stage::PointSupport;
                    } else if best < 0 {
                        self.simplex_size = 0;
                        stage = Stage::Stage0;
                    } else {
                        status = 3;
                        ret = 1;
                        stage = Stage::Done;
                    }
                }
                Stage::Stage0 => {
                    direction.set_neg(&self.unk30);
                    let lv = self.unk30.length2();
                    if lv <= self.unk50 {
                        direction = seams.fallback_direction();
                    }
                    seams.support_for_direction(self, &direction, &mut support);
                    seams.commit_support(self, &support);
                    let next_len = self.s(0).length2();
                    if next_len <= self.unk50 {
                        stage = Stage::OutPoint;
                    } else {
                        best = 0;
                        stage = Stage::Stage1;
                    }
                }
                Stage::PointSupport => {
                    let point = self.s(0);
                    best = 1;
                    seams.support_for_direction(self, &point, &mut support);
                    let mut delta = Vec4::default();
                    delta.set_sub(&support.c, &self.s(0));
                    let distance = delta.length2();
                    let mut negative = Vec4::default();
                    negative.set_neg(&point);
                    seams.support_for_direction(self, &negative, &mut support2);
                    let mut delta2 = Vec4::default();
                    delta2.set_sub(&support2.c, &self.s(0));
                    let distance2 = delta2.length2();
                    if distance >= distance2 {
                        seams.commit_support(self, &support);
                    } else {
                        seams.commit_support(self, &support2);
                    }
                    stage = Stage::Stage2;
                }
                Stage::LineSupport => {
                    let mut perp = Vec4::default();
                    let mut second = Vec4::default();
                    let mut scratch = Vec4::default();
                    scratch.set_sub(&self.s(0), &self.s(1));
                    best = 2;
                    perpendicular(&scratch, &mut perp);
                    second.set_cross(&scratch, &perp);
                    perp.normalize();
                    second.normalize_direct();
                    let mut d1 = 0.0f32;
                    let mut d2 = 0.0f32;
                    let simplex_copy = self.simplex.clone();
                    seams.support_along(self, &perp, &simplex_copy, &mut support2, &mut d1);
                    seams.support_along(self, &second, &simplex_copy, &mut support, &mut d2);
                    if d1 > d2 {
                        seams.commit_support(self, &support2);
                    } else {
                        seams.commit_support(self, &support);
                    }
                    stage = Stage::Stage3;
                }
                Stage::TriangleSupport => {
                    best = 3;
                    normal.normalize_direct();
                    let mut distance = 0.0f32;
                    let simplex_copy = self.simplex.clone();
                    seams.support_along(self, &normal, &simplex_copy, &mut support2, &mut distance);
                    if distance < self.unk40 {
                        stage = Stage::OutTriangle;
                    } else {
                        seams.commit_support(self, &support2);
                        stage = Stage::Stage4;
                    }
                }
                Stage::OutPoint => {
                    let len = self.s(0).length2().sqrt();
                    result.distance = len;
                    result.normal = direction;
                    result.point = support.a;
                    status = 0;
                    ret = 1;
                    stage = Stage::Done;
                }
                Stage::OutLine => {
                    result.distance = 0.0;
                    let mut edge = Vec4::default();
                    edge.set_sub(&self.s(0), &self.s(1));
                    perpendicular(&edge, &mut result.normal);
                    result.normal.normalize_direct();
                    let p0 = self.s(0);
                    let ab = Vec4 {
                        x: p0.x.abs(),
                        y: p0.y.abs(),
                        z: p0.z.abs(),
                        w: 0.0,
                    };
                    // Canon adds the same sum twice; both sums are kept.
                    let l0 = (ab.y + ab.x) + ab.z;
                    let l1 = (ab.y + ab.x) + ab.z;
                    let eps: f64 = 1.1920928955078125e-7;
                    let t = (l0 as f64 / (l0 as f64 + l1 as f64 + eps)) as f32;
                    let (m0, m1) = (self.shape_points[0], self.shape_points[1]);
                    result.point.set_interpolate(&m0, &m1, t);
                    status = 0;
                    ret = 1;
                    stage = Stage::Done;
                }
                Stage::OutTriangle => {
                    result.distance = 0.0;
                    result.normal = normal;
                    let mut weights = [0.0f32; 3];
                    let k = seams.triangle_constant();
                    let (a, b, c) = (self.s(0), self.s(1), self.s(2));
                    seams.triangle_weights(&k, &a, &b, &c, &mut weights);
                    let m = self.shape_points.clone();
                    let mut tmp = Vec4::default();
                    tmp.set_mul(&m[0], weights[0]);
                    tmp.add_mul(&m[1], weights[1]);
                    tmp.add_mul(&m[2], weights[2]);
                    result.point = tmp;
                    status = 0;
                    ret = 1;
                    stage = Stage::Done;
                }
                Stage::FailedDefault => {
                    status = 3;
                    ret = 1;
                    stage = Stage::Done;
                }
                Stage::Done => break,
            }
        }
        (ret, status)
    }
}
