//! m05: 0x0047bc90 (cell grid texture render).
use crate::reatk_b1_460000e::m01::Vec3;

/// Grid state / globals.
#[derive(Clone, Debug, Default)]
pub struct GridState {
    /// Global manager present.
    pub global_present: bool,
    /// Dimension (cells per side).
    pub dim: u32,
    /// Renderer present.
    pub renderer_present: bool,
    /// Grid origin x.
    pub x: f32,
    /// Grid origin y.
    pub y: f32,
    /// Global flags word.
    pub flags: u32,
    /// Stored texture present at entry.
    pub has_texture: bool,
    /// Corner set by the call (x+corner, y+corner).
    pub corner: (f32, f32),
    /// Width set by the call.
    pub width: f32,
}

/// One cell observation.
#[derive(Clone, Copy, Debug, Default)]
pub struct CellInfo {
    /// Cell query result code.
    pub result: i32,
    /// Texture present.
    pub has_texture: bool,
    /// Info present.
    pub has_info: bool,
    /// Info dirty flag (cleared in place in source; recorded here).
    pub dirty: bool,
}

/// Exit branch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GridBranch {
    /// Global absent: immediate return.
    NoGlobal,
    /// dim == 0 or no renderer: flags cleared, texture 0.
    ClearedNoDim,
    /// noCells stayed true: first-texture branch.
    NoCells,
    /// noTextures stayed true: flags cleared, texture 0.
    NoTextures,
    /// Full render path completed.
    Rendered,
}

/// Output.
#[derive(Clone, Debug, Default)]
pub struct GridOutcome {
    /// Exit branch.
    pub branch: GridBranch,
    /// Strip positions in creation order.
    pub strips: Vec<Vec3>,
    /// Cells whose dirty flag was cleared, in visit order.
    pub dirty_cleared: Vec<(u32, u32)>,
    /// Ordered side-effect events of the render tail.
    pub events: Vec<&'static str>,
}

impl Default for GridBranch {
    fn default() -> Self { GridBranch::Rendered }
}

/// 0x0047bc90 trace. `cells` is indexed [i][j] as in the source loops.
pub fn build_grid(g: &mut GridState, cells: &[Vec<Option<CellInfo>>]) -> GridOutcome {
    let mut out = GridOutcome::default();
    if !g.global_present {
        out.branch = GridBranch::NoGlobal;
        return out;
    }
    let extent = ((g.dim << 12) as f32) as f32;
    let corner = 2048.0f32 - extent / 2.0;
    g.corner = (g.x + corner, g.y + corner);
    g.width = extent;
    g.flags |= 0x20;
    if g.dim == 0 || !g.renderer_present {
        g.flags &= !0x20;
        out.branch = GridBranch::ClearedNoDim;
        out.events.push("set_texture_0");
        return out;
    }
    let half = g.dim as f32 / 2.0;
    let mut position = Vec3::new(half * -1.0, half * -1.0, 0.0);
    let mut no_cells = true;
    let mut no_textures = true;
    for i in 0..g.dim {
        for j in 0..g.dim {
            let mut property = false;
            if let Some(cell) = cells.get(i as usize).and_then(|r| r.get(j as usize)).copied().flatten() {
                if cell.has_texture && cell.has_info && cell.dirty {
                    out.events.push("device_reset");
                    out.dirty_cleared.push((i, j));
                }
                if cell.result == 1 && cell.has_texture {
                    property = true;
                    no_cells = false;
                    no_textures = false;
                } else if cell.result == 2 {
                    no_textures = false;
                }
            }
            if !property {
                position.y += 1.0;
                no_cells = false;
                continue;
            }
            out.strips.push(position);
            out.events.push("make_strip");
            position.y += 1.0;
        }
        position.x += 1.0;
        position.y = half * -1.0;
    }
    if no_cells {
        out.branch = GridBranch::NoCells;
        out.events.push("set_texture_first");
        return out;
    }
    if no_textures {
        g.flags &= !0x20;
        out.branch = GridBranch::NoTextures;
        out.events.push("set_texture_0");
        return out;
    }
    // Render tail, in source order.
    out.events.push("make_camera_root");
    out.events.push("make_camera");
    out.events.push("attach_camera");
    out.events.push("move_camera_root");
    out.events.push("update_camera_root_1");
    out.events.push("camera_setup");
    out.events.push("update_camera");
    out.events.push("update_camera_root_2");
    out.events.push("set_frustum");
    out.events.push("make_light");
    out.events.push("light_colors");
    out.events.push("light_attach_root");
    out.events.push("make_material");
    out.events.push("attach_material");
    out.events.push("make_stencil");
    out.events.push("attach_stencil");
    if !g.has_texture { out.events.push("create_texture"); g.has_texture = true; }
    out.events.push("renderer_clear_color");
    out.events.push("renderer_set_background");
    out.events.push("root_update_geometry");
    out.events.push("update_root");
    out.events.push("update_camera_root_3");
    out.events.push("update_camera_2");
    out.events.push("make_cull");
    out.events.push("make_accumulator");
    out.events.push("cull_set_accumulator");
    out.events.push("accumulator_flag84_false");
    out.events.push("select_group_7");
    out.events.push("cull_render");
    out.events.push("render_accumulator");
    out.events.push("render_flush");
    out.events.push("cull_clear_accumulator");
    out.events.push("set_texture_from_texture");
    out.events.push("flag84_true");
    out.events.push("renderer_restore_background");
    out.branch = GridBranch::Rendered;
    out
}
