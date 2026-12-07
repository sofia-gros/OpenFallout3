//! The frustum setup and the scene graph constructor of the
//! 00aa0000 block.

use crate::wv_b27::m6::{normalized_value, Bound};

/// A frustum tile.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Frustum {
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub bottom: f32,
    pub near: f32,
    pub far: f32,
}

/// Target fields of the 00aaeaf0 frustum setup.
#[derive(Clone, Copy, Default)]
pub struct FrustumTarget {
    pub m100: f32,
    pub m104: f32,
    pub m108: f32,
    pub m10c: f32,
    pub ratio: f32,
    pub m110: f32,
}

/// Device seams for the frustum setup.
pub struct DeviceSeams<'a> {
    pub aspect_a: &'a dyn Fn() -> f32,
    pub aspect_b: &'a dyn Fn() -> f32,
    pub current: &'a dyn Fn() -> usize,
    pub other: &'a dyn Fn() -> usize,
    pub child: &'a dyn Fn() -> (f32, f32),
}

/// State of the 00aaeaf0 frustum setup.
#[derive(Default)]
pub struct FrustumState {
    pub last_fov: f32,
    pub flag_b8: bool,
}

/// 00aaeaf0: computes and applies a frustum tile: with no explicit
/// target the member target is used and an unchanged fov with a
/// clear flag returns early (after the optional reciprocal store);
/// the tile bounds come from the tangent of the scaled fov and the
/// aspect ratio, with device overrides when a device is present.
#[allow(clippy::too_many_arguments)]
pub fn frustum_setup(
    state: &mut FrustumState,
    target: &mut FrustumTarget,
    explicit_target: bool,
    fov: f32,
    flag: bool,
    arg4: bool,
    hdr_scale_a: f32,
    hdr_scale_b: f32,
    near_global: f32,
    fov_divisor: f32,
    far_plane: &dyn Fn() -> f32,
    device: Option<&DeviceSeams>,
    events: &mut Vec<&'static str>,
) -> Option<Frustum> {
    if !explicit_target {
        if !flag && state.last_fov == fov {
            if arg4 {
                target.m110 = fov / fov_divisor;
            }
            return None;
        }
        state.last_fov = fov;
    }
    let hdr = fov * hdr_scale_a * hdr_scale_b;
    let mut tile = Frustum::default();
    tile.far = far_plane();
    tile.near = near_global;
    target.ratio = tile.far / tile.near;
    let (mut start, mut len) = match device {
        Some(dev) => (
            (dev.aspect_a)() * (target.m108 - target.m10c),
            (dev.aspect_b)() * (target.m104 - target.m100),
        ),
        None => (target.m108 - target.m10c, target.m104 - target.m100),
    };
    if let Some(dev) = device {
        if (dev.current)() != 0 && (dev.current)() != (dev.other)() {
            let (field08_a, field0c) = (dev.child)();
            start = field0c;
            let (field08, _) = (dev.child)();
            len = field08;
            let _ = field08_a;
        }
    }
    let aspect = start / len;
    let size = if state.flag_b8 && !explicit_target {
        1.0
    } else {
        0.75 / aspect
    };
    let tan_hdr = hdr.tan();
    tile.left = -tan_hdr * size;
    tile.right = tan_hdr * size;
    tile.bottom = -tan_hdr * aspect * size;
    tile.top = tan_hdr * aspect * size;
    events.push("apply_frustum");
    events.push("update_target");
    if arg4 {
        target.m110 = fov / fov_divisor;
    }
    Some(tile)
}

/// Scene graph state built by the 00aaf1a0 constructor.
#[derive(Default)]
pub struct SceneGraph {
    pub enabled: bool,
    pub flags: u32,
    pub bound: Option<Bound>,
    pub reciprocal: f32,
    pub names: Vec<String>,
    pub has_camera: bool,
    pub camera_frustum: Frustum,
    pub camera_transform: [f32; 9],
    pub camera_scale: f32,
}

/// 00aaf1a0: the scene graph constructor: creates the culling
/// process, names the root, creates and names the camera node and
/// attaches it, then either adopts the given camera or builds one
/// (frustum 0/1/1/0, the swizzle matrix, unit scale, and the
/// reciprocal from the normalized-value body divided by the global),
/// runs the frustum setup and the update seam, and finishes with
/// the flag and bound initialization.
#[allow(clippy::too_many_arguments)]
pub fn scene_graph_construct(
    name: &str,
    enabled: bool,
    has_camera_arg: bool,
    norm_fixed: f32,
    norm_lo: f32,
    norm_hi: f32,
    norm_x: f32,
    norm_divisor: f32,
    frustum_global: f32,
    events: &mut Vec<&'static str>,
) -> SceneGraph {
    let mut graph = SceneGraph { enabled, ..Default::default() };
    events.push("base_construct");
    events.push("create_culling");
    graph.names.push(format!("{}Root Node", name));
    events.push("set_root_name");
    events.push("create_camera_node");
    graph.names.push(format!("{}Root CameraNode", name));
    events.push("set_node_name");
    events.push("attach_node");
    if has_camera_arg {
        events.push("adopt_camera");
        graph.has_camera = true;
    } else {
        events.push("create_camera");
        graph.has_camera = true;
        graph.names.push(format!("{}Root Camera", name));
        events.push("set_camera_name");
        graph.camera_frustum = Frustum { left: 0.0, right: 1.0, top: 1.0, bottom: 0.0, near: 0.0, far: 0.0 };
        graph.camera_transform = [0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0];
        graph.camera_scale = 1.0;
        graph.reciprocal =
            normalized_value(enabled, norm_fixed, norm_lo, norm_hi, norm_x) / norm_divisor;
        let _ = frustum_global;
        events.push("frustum_setup");
    }
    events.push("update_graph");
    graph.flags |= 0x800;
    if graph.bound.is_none() {
        events.push("alloc_bound");
        graph.bound = Some(Bound { center: [0.0; 3], radius: 0.0 });
    }
    graph.bound.as_mut().unwrap().radius = 1.0;
    graph.flags |= 0x2000;
    graph
}
