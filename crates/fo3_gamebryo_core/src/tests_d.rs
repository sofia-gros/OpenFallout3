//! Tests for band_d. Expected values derived in MAPPING.md (band D).
use crate::band_d::*;

#[derive(Default)]
struct BuilderMock {
    fade: f32,
    tri_count: usize,
}
impl BuilderSeams for BuilderMock {
    fn fade_constant(&mut self) -> f32 {
        self.fade
    }
    fn source_triangle_count(&mut self) -> usize {
        self.tri_count
    }
}

fn builder() -> DecalBuilder {
    DecalBuilder::new(
        Vec3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
        0.25,
        0.5,
        0.75,
    )
}

fn pts() -> Vec<Vec3> {
    vec![
        Vec3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        Vec3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
        Vec3 {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        },
        Vec3 {
            x: 1.0,
            y: 1.0,
            z: 0.0,
        },
    ]
}

fn nrms() -> Vec<Vec3> {
    vec![
        Vec3 {
            x: 0.0,
            y: 0.0,
            z: 2.0,
        };
        4
    ]
}

#[test]
fn builder_capacity_guard() {
    let mut b = builder();
    b.used_vertices = 510;
    let mut m = BuilderMock {
        fade: 0.5,
        tri_count: 10,
    };
    let mut idx = [0i32, 1];
    assert!(!b.append_strip(&mut idx, &pts(), &nrms(), &mut m));
}

#[test]
fn builder_fresh_triangle_alpha() {
    let mut b = builder();
    let mut m = BuilderMock {
        fade: 0.5,
        tri_count: 10,
    };
    let mut idx = [0i32, 1, 2];
    assert!(b.append_strip(&mut idx, &pts(), &nrms(), &mut m));
    assert_eq!(b.used_vertices, 3);
    assert_eq!(b.used_triangles, 1);
    assert_eq!(&b.triangles[0..3], [0, 1, 2]);
    assert_eq!(b.colors[0].a, 1.0);
    assert_eq!(b.colors[0].r, 0.25);
    assert_eq!(idx, [0, 1, 2]);
}

#[test]
fn builder_corner_reuse() {
    let mut b = builder();
    let mut m = BuilderMock {
        fade: 0.5,
        tri_count: 10,
    };
    let mut idx = [0i32, 1, 2];
    b.append_strip(&mut idx, &pts(), &nrms(), &mut m);
    let mut idx2 = [0i32, 1, 2];
    b.append_strip(&mut idx2, &pts(), &nrms(), &mut m);
    assert_eq!(b.used_vertices, 3);
    assert_eq!(b.used_triangles, 2);
    assert_eq!(&b.triangles[3..6], [0, 1, 2]);
}

#[test]
fn builder_fan_quad() {
    let mut b = builder();
    let mut m = BuilderMock {
        fade: 0.5,
        tri_count: 10,
    };
    let mut idx = [0i32, 1, 2, 3];
    b.append_strip(&mut idx, &pts(), &nrms(), &mut m);
    assert_eq!(b.used_triangles, 2);
    assert_eq!(&b.triangles[0..6], [0, 1, 2, 0, 2, 3]);
}

#[test]
fn builder_spatial_reuse_and_append() {
    let mut b = builder();
    let mut m = BuilderMock {
        fade: 0.5,
        tri_count: 10,
    };
    let mut idx = [-1i32, -1, -1];
    let p = pts();
    b.append_strip(&mut idx, &p[0..3], &nrms(), &mut m);
    assert_eq!(b.records.len(), 3);
    assert_eq!(b.records_capacity, 4);
    assert_eq!(idx, [0, 1, 2]);
    // same points again: spatial hits, no new vertices
    let mut idx2 = [-1i32, -1, -1];
    b.append_strip(&mut idx2, &p[0..3], &nrms(), &mut m);
    assert_eq!(idx2, [0, 1, 2]);
    assert_eq!(b.records.len(), 3);
    assert_eq!(b.used_vertices, 3);
}

// ---- strip walk ----
#[derive(Default)]
struct StripMock {
    fade: f32,
    reports: Vec<String>,
    count: i32,
    strip: Vec<u16>,
    clip_result: i32,
    clip_calls: Vec<[u32; 3]>,
    append_result: bool,
    append_calls: u32,
}
impl StripSeams for StripMock {
    fn fade_constant(&mut self) -> f32 {
        self.fade
    }
    fn report_missing_normals(&mut self, name: &str) {
        self.reports.push(name.to_string());
    }
    fn triangle_count(&mut self) -> i32 {
        self.count
    }
    fn strip(&mut self) -> Vec<u16> {
        self.strip.clone()
    }
    fn clip(
        &mut self,
        indices: &mut [u32; 9],
        _p: &mut [Vec3; 9],
        _n: &mut [Vec3; 9],
    ) -> i32 {
        self.clip_calls.push([indices[0], indices[1], indices[2]]);
        self.clip_result
    }
    fn append(
        &mut self,
        _c: i32,
        _i: &mut [u32; 9],
        _p: &mut [Vec3; 9],
        _n: &mut [Vec3; 9],
    ) -> bool {
        self.append_calls += 1;
        self.append_result
    }
}

fn strip_input() -> StripInput {
    StripInput {
        name: "mesh".into(),
        has_geometry: true,
        vertices: Some(pts()),
        normals: Some(nrms()),
    }
}

#[test]
fn strip_missing_normals_reports() {
    let mut input = strip_input();
    input.normals = None;
    let mut m = StripMock {
        fade: 0.5,
        count: 1,
        strip: vec![0, 1, 2],
        ..Default::default()
    };
    strip_walk(
        &input,
        Vec3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
        &mut m,
    );
    assert_eq!(m.reports, ["mesh"]);
    assert!(m.clip_calls.is_empty());
}

#[test]
fn strip_degenerate_and_odd_swap() {
    let mut m = StripMock {
        fade: 0.5,
        count: 2,
        strip: vec![0, 0, 1, 2],
        clip_result: 3,
        append_result: true,
        ..Default::default()
    };
    let mut input = strip_input();
    input.vertices = Some(vec![
        Vec3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        Vec3 {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        },
        Vec3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
        Vec3::default(),
    ]);
    strip_walk(
        &input,
        Vec3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
        &mut m,
    );
    assert_eq!(m.clip_calls, [[1, 0, 2]]);
    assert_eq!(m.append_calls, 1);
}

#[test]
fn strip_back_face_no_clip() {
    let mut m = StripMock {
        fade: 0.5,
        count: 1,
        strip: vec![0, 1, 2],
        clip_result: 3,
        append_result: true,
        ..Default::default()
    };
    strip_walk(
        &strip_input(),
        Vec3 {
            x: 0.0,
            y: 0.0,
            z: -1.0,
        },
        &mut m,
    );
    assert!(m.clip_calls.is_empty());
}

#[test]
fn strip_clip_zero_no_append() {
    let mut m = StripMock {
        fade: 0.5,
        count: 1,
        strip: vec![0, 1, 2],
        clip_result: 0,
        append_result: true,
        ..Default::default()
    };
    strip_walk(
        &strip_input(),
        Vec3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
        &mut m,
    );
    assert_eq!(m.clip_calls.len(), 1);
    assert_eq!(m.append_calls, 0);
}

#[test]
fn strip_append_false_breaks() {
    let mut m = StripMock {
        fade: 0.5,
        count: 2,
        strip: vec![0, 1, 2, 0],
        clip_result: 3,
        append_result: false,
        ..Default::default()
    };
    strip_walk(
        &strip_input(),
        Vec3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
        &mut m,
    );
    assert_eq!(m.clip_calls.len(), 1);
}
