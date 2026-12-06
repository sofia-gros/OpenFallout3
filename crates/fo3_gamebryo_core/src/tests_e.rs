//! Tests for band_e. Expected values derived in MAPPING.md (band E).
use crate::band_e::*;
use crate::band_e2::*;

fn identity() -> Matrix3 {
    Matrix3 {
        m: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
    }
}

#[derive(Default)]
struct SetupMock {
    kind: bool,
    world_scale: f32,
    center: Point3,
    warnings: bool,
    reports: u32,
    create_ok: bool,
    calls: Vec<&'static str>,
}
impl DecalSetupSeams for SetupMock {
    fn is_kind(&mut self, _g: u32) -> bool {
        self.kind
    }
    fn local_rotate(&mut self, _g: u32) -> Matrix3 {
        identity()
    }
    fn world_rotate(&mut self, _g: u32) -> Matrix3 {
        identity()
    }
    fn world_translate(&mut self, _g: u32) -> Point3 {
        Point3::default()
    }
    fn world_scale(&mut self, _g: u32) -> f32 {
        self.world_scale
    }
    fn try_invert(&mut self, m: &Matrix3) -> Option<Matrix3> {
        Some(*m)
    }
    fn apply_matrix(&mut self, m: &Matrix3, p: Point3) -> Point3 {
        m.apply(p)
    }
    fn transform_center(&mut self, _i: &Matrix3, _p: Point3) -> Point3 {
        self.center
    }
    fn basis_from_direction(&mut self, _d: Point3) -> Matrix3 {
        identity()
    }
    fn sin_cos(&mut self, _a: f32) -> (f32, f32) {
        (0.0, 1.0)
    }
    fn build_strip(&mut self, _g: u32) {
        self.calls.push("build");
    }
    fn show_warnings(&mut self) -> bool {
        self.warnings
    }
    fn report_empty(&mut self, _n: &str) {
        self.reports += 1;
    }
    fn finalize_geometry(&mut self) {
        self.calls.push("finalize");
    }
    fn create_render_object(&mut self) -> bool {
        self.calls.push("create");
        self.create_ok
    }
}

fn setup_obj(mode: u8) -> DecalSetup {
    DecalSetup {
        failed: 0,
        done: 0,
        flip_u: false,
        position: Point3::default(),
        direction: Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
        center: Point3::default(),
        local_dir: Point3::default(),
        planes: [Plane::default(); 6],
        vertex_count: 1,
        triangle_count: 1,
        positions: vec![Point3 {
            x: 2.0,
            y: 0.0,
            z: 0.0,
        }],
        texcoords: vec![(0.0, 0.0)],
        angle: 0.0,
        width: 4.0,
        height: 6.0,
        depth: 8.0,
        mode,
        attach: false,
        buffers_present: [true; 5],
        owner_name: "owner".into(),
    }
}

fn setup_mock() -> SetupMock {
    SetupMock {
        kind: true,
        world_scale: 2.0,
        center: Point3::default(),
        warnings: true,
        reports: 0,
        create_ok: true,
        calls: Vec::new(),
    }
}

#[test]
fn setup_not_kind() {
    let mut d = setup_obj(0);
    let mut m = setup_mock();
    m.kind = false;
    assert!(!d.setup(1, &mut m));
    assert_eq!(d.failed, 1);
    assert!(m.calls.is_empty());
}

#[test]
fn setup_planes_and_uv_mode0() {
    let mut d = setup_obj(0);
    let mut m = setup_mock();
    assert!(d.setup(1, &mut m));
    assert_eq!(d.width, 2.0);
    assert_eq!(d.height, 3.0);
    assert_eq!(d.depth, 4.0);
    assert_eq!(d.planes[0].constant, -1.0);
    assert_eq!(d.planes[1].constant, -1.0);
    assert_eq!(d.planes[1].normal.x, -1.0);
    assert_eq!(d.planes[2].constant, -1.5);
    assert_eq!(d.planes[4].constant, -4.0);
    assert_eq!(d.planes[5].constant, -4.0);
    assert_eq!(d.texcoords[0], (0.75, 0.25));
    assert_eq!(d.done, 1);
    assert_eq!(d.buffers_present, [false; 5]);
    assert_eq!(m.calls, ["build", "finalize", "create"]);
}

#[test]
fn setup_uv_mode1() {
    let mut d = setup_obj(1);
    let mut m = setup_mock();
    d.setup(1, &mut m);
    assert_eq!(d.texcoords[0], (1.25, 0.25));
}

#[test]
fn setup_uv_mode_default() {
    let mut d = setup_obj(4);
    let mut m = setup_mock();
    d.setup(1, &mut m);
    assert_eq!(d.texcoords[0], (1.5, 0.5));
}

#[test]
fn setup_uv_flip() {
    let mut d = setup_obj(0);
    d.flip_u = true;
    let mut m = setup_mock();
    d.setup(1, &mut m);
    assert_eq!(d.texcoords[0], (0.25, 0.25));
}

#[test]
fn setup_empty_triangles_warns() {
    let mut d = setup_obj(0);
    d.triangle_count = 0;
    let mut m = setup_mock();
    assert!(!d.setup(1, &mut m));
    assert_eq!(d.failed, 1);
    assert_eq!(m.reports, 1);
}

#[test]
fn setup_create_none_keeps_buffers() {
    let mut d = setup_obj(0);
    let mut m = setup_mock();
    m.create_ok = false;
    assert!(d.setup(1, &mut m));
    assert_eq!(d.buffers_present, [true; 5]);
    assert_eq!(d.done, 1);
}

// ---- debug decal ----
#[derive(Default)]
struct DebugMock {
    template: bool,
    load_ok: bool,
    loaded_count: u32,
    calls: Vec<String>,
    verts: Vec<Point3>,
    colors: Vec<Color4>,
    zero_dir: Point3,
    facing_dir: Option<Point3>,
    geom_transform: Option<(Matrix3, Point3)>,
    shader_flags: Vec<bool>,
}
impl DebugDecalSeams for DebugMock {
    fn template_present(&mut self) -> bool {
        self.template
    }
    fn load_template(&mut self) -> bool {
        self.calls.push("load".into());
        self.load_ok
    }
    fn loaded_object_count(&mut self) -> u32 {
        self.loaded_count
    }
    fn adopt_template(&mut self) {
        self.calls.push("adopt".into());
        self.template = true;
    }
    fn rename_template(&mut self) {
        self.calls.push("rename".into());
    }
    fn clone_template(&mut self) -> u32 {
        self.calls.push("clone".into());
        10
    }
    fn find_geometry(&mut self, _b: u32) -> u32 {
        20
    }
    fn detach(&mut self, _b: u32) {
        self.calls.push("detach".into());
    }
    fn vertices_mut(&mut self, _g: u32) -> &mut Vec<Point3> {
        &mut self.verts
    }
    fn colors_mut(&mut self, _g: u32) -> &mut Vec<Color4> {
        &mut self.colors
    }
    fn zero_direction(&mut self) -> Point3 {
        self.zero_dir
    }
    fn model_local_rotate(&mut self) -> Matrix3 {
        identity()
    }
    fn model_world_rotate(&mut self) -> Matrix3 {
        identity()
    }
    fn try_invert(&mut self, m: &Matrix3) -> Option<Matrix3> {
        Some(*m)
    }
    fn facing_from_direction(&mut self, d: Point3) -> Matrix3 {
        self.facing_dir = Some(d);
        identity()
    }
    fn sin_cos(&mut self, a: f32) -> (f32, f32) {
        (a.sin(), a.cos())
    }
    fn multiply(&mut self, a: Matrix3, b: Matrix3) -> Matrix3 {
        a.multiply(b)
    }
    fn model_translate(&mut self) -> Point3 {
        Point3 {
            x: 5.0,
            y: 0.0,
            z: 0.0,
        }
    }
    fn model_rotate(&mut self) -> Matrix3 {
        identity()
    }
    fn model_scale(&mut self) -> f32 {
        1.0
    }
    fn set_box_transform(&mut self, _b: u32, _t: Point3, _r: Matrix3, _s: f32) {
        self.calls.push("box_xform".into());
    }
    fn set_geometry_transform(&mut self, _g: u32, r: Matrix3, t: Point3) {
        self.geom_transform = Some((r, t));
    }
    fn clear_properties(&mut self, _b: u32) {
        self.calls.push("clear_props".into());
    }
    fn add_alpha_property(&mut self, _b: u32) {
        self.calls.push("alpha".into());
    }
    fn add_shader_property(&mut self, _g: u32, set_flag: bool) {
        self.shader_flags.push(set_flag);
    }
    fn mark(&mut self, _g: u32) {
        self.calls.push("mark".into());
    }
    fn attach_via_holder(&mut self, _b: u32) {
        self.calls.push("holder".into());
    }
    fn timed_lookup(&mut self, _b: u32, seconds: f32) {
        assert_eq!(seconds, 30.0);
        self.calls.push("lookup".into());
    }
    fn parent_update_upward(&mut self, _b: u32) {
        self.calls.push("upward".into());
    }
    fn update_node(&mut self, _b: u32) {
        self.calls.push("update".into());
    }
}

fn decal(attach: bool) -> DebugDecal {
    DebugDecal {
        field34: Point3 {
            x: 1.0,
            y: 2.0,
            z: 3.0,
        },
        field40: Point3 {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        },
        field4c: Point3 {
            x: 4.0,
            y: 5.0,
            z: 6.0,
        },
        direction: Point3 {
            x: 0.0009,
            y: 1.0,
            z: -0.002,
        },
        model: 3,
        angle: 0.0,
        scale: Point3 {
            x: 2.0,
            y: 3.0,
            z: 4.0,
        },
        attach_to_parent: attach,
    }
}

fn debug_mock() -> DebugMock {
    DebugMock {
        template: true,
        verts: vec![Point3 {
            x: 1.0,
            y: 1.0,
            z: 1.0,
        }],
        colors: vec![Color4::default()],
        zero_dir: Point3 {
            x: 9.0,
            y: 9.0,
            z: 9.0,
        },
        ..Default::default()
    }
}

#[test]
fn debug_load_fail_returns() {
    let mut m = DebugMock {
        template: false,
        load_ok: false,
        ..Default::default()
    };
    let mut d = decal(false);
    debug_decal_build(&mut d, &Color4::default(), false, &mut m);
    assert_eq!(m.calls, ["load"]);
}

#[test]
fn debug_count_not_one_no_adopt() {
    let mut m = DebugMock {
        template: false,
        load_ok: true,
        loaded_count: 2,
        verts: vec![Point3::default()],
        colors: vec![Color4::default()],
        zero_dir: Point3 {
            x: 9.0,
            y: 9.0,
            z: 9.0,
        },
        ..Default::default()
    };
    let mut d = decal(false);
    debug_decal_build(&mut d, &Color4::default(), false, &mut m);
    assert_eq!(m.calls, ["load", "rename"]);
}

#[test]
fn debug_vertex_scaling_and_dir_snap() {
    let mut m = debug_mock();
    let mut d = decal(false);
    let color = Color4 {
        r: 1.0,
        g: 0.0,
        b: 0.0,
        a: 1.0,
    };
    debug_decal_build(&mut d, &color, true, &mut m);
    assert_eq!(
        m.verts[0],
        Point3 {
            x: 2.0,
            y: 3.0,
            z: 8.0
        }
    );
    assert_eq!(m.colors[0], color);
    assert_eq!(
        d.direction,
        Point3 {
            x: 0.0,
            y: 1.0,
            z: -0.002
        }
    );
    assert_eq!(
        m.facing_dir,
        Some(Point3 {
            x: 0.0,
            y: 1.0,
            z: -0.002
        })
    );
    assert_eq!(m.shader_flags, [true]);
    // detached: geometry translation = field34, lookup instead of holder
    assert_eq!(m.geom_transform.unwrap().1, d.field34);
    assert!(m.calls.iter().any(|c| c == "lookup"));
    assert!(!m.calls.iter().any(|c| c == "holder"));
}

#[test]
fn debug_attach_path() {
    let mut m = debug_mock();
    let mut d = decal(true);
    debug_decal_build(&mut d, &Color4::default(), false, &mut m);
    assert_eq!(m.geom_transform.unwrap().1, d.field4c);
    assert!(m.calls.iter().any(|c| c == "holder"));
    assert!(m.calls.iter().any(|c| c == "box_xform"));
}

#[test]
fn debug_zero_direction_substitution() {
    let mut m = debug_mock();
    m.zero_dir = Point3 {
        x: 0.0,
        y: 1.0,
        z: 0.0,
    };
    let mut d = decal(false);
    d.direction = Point3 {
        x: 0.0,
        y: 1.0,
        z: 0.0,
    };
    d.field40 = Point3 {
        x: 3.0,
        y: 0.0,
        z: 0.0,
    };
    debug_decal_build(&mut d, &Color4::default(), false, &mut m);
    assert_eq!(
        m.facing_dir,
        Some(Point3 {
            x: 3.0,
            y: 0.0,
            z: 0.0
        })
    );
}
