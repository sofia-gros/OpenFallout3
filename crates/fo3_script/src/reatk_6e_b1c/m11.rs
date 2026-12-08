
pub struct OffsetEnv {
    pub root_present: bool,
    pub root_transform: Xform,
    pub thing_height: Option<f32>,
    pub process_present: bool,
    pub object_from_process: Option<Xform>,
    pub object_from_search: Option<Xform>,
}

pub fn offset_position(
    world: bool,
    env: &OffsetEnv,
    adjust: impl Fn(f32) -> f32,
) -> [f32; 3] {
    if !env.root_present {
        return [0.0; 3];
    }
    let f = match env.thing_height {
        Some(h) => adjust(h),
        None => 0.0,
    };
    let object = if env.process_present {
        env.object_from_process
    } else {
        env.object_from_search
    };
    let xf = match object {
        Some(x) => x,
        None => return [0.0; 3],
    };
    let combined = if world {
        xf
    } else {
        env.root_transform.inverse().compose(&xf)
    };
    combined.apply([0.0, f, 0.0])
}

/// Inputs for 0x006e7db0 (starting cell resolution). String emptiness is
/// precomputed by the caller in original evaluation order.
pub struct StartCellEnv {
    pub name_arg: Option<String>,
    pub starting_cell: String,
    pub starting_x: String,
    pub starting_y: String,
    pub starting_world: String,
    pub cell_by_name: Option<u32>,
    pub world_for_cell: Option<(u32, i32, i32)>,
    pub world_list: Vec<(u32, String)>,
    pub cell_at_coords: Option<u32>,
    pub containing_cell_strict: Option<u32>,
    pub containing_cell_loose: Option<u32>,
    pub interior: bool,
    pub cell_pos: (i32, i32),
    pub parent_world: u32,
}

pub fn starting_cell(env: &StartCellEnv, pos: &mut [f32; 3], log: &mut Vec<String>) {
    let mut cell: Option<u32> = None;
    let mut warn = true;
    let mut load = true;
    let name_nonempty = env.name_arg.as_ref().map(|s| !s.is_empty()).unwrap_or(false);
    if name_nonempty || !env.starting_cell.is_empty() {
        if name_nonempty {
            log.push("get_cell_by_name:arg".to_string());
            cell = env.cell_by_name;
        } else {
            log.push("get_cell_by_name:starting".to_string());
            cell = env.cell_by_name;
        }
        if cell.is_none() {
            log.push("get_world_for_cell".to_string());
            if let Some((world, ix, iy)) = env.world_for_cell {
                log.push(format!("assign_world:{world}"));
                pos[0] = ((ix << 12) as f32) + 2048.0;
                pos[1] = ((iy << 12) as f32) + 2048.0;
                pos[2] = 0.0;
                log.push(format!("set_position:{pos:?}"));
                log.push("get_containing_cell:loose".to_string());
                cell = env.containing_cell_loose;
                load = false;
            }
        }
    } else if !env.starting_x.is_empty() && !env.starting_y.is_empty() {
        let ix: i32 = atol_like(&env.starting_x);
        let iy: i32 = atol_like(&env.starting_y);
        // Default world is the first list item; walk the list comparing
        // editor ids case-insensitively with the starting world name.
        let mut world: Option<u32> = env.world_list.first().map(|(id, _)| *id);
        for (id, editor) in &env.world_list {
            if editor.eq_ignore_ascii_case(&env.starting_world) {
                world = Some(*id);
                break;
            }
        }
        if let Some(w) = world {
            log.push(format!("get_cell_at_coords:{w}:{ix}:{iy}"));
            cell = env.cell_at_coords;
            if cell.is_none() {
                log.push("get_containing_cell:strict".to_string());
                cell = env.containing_cell_strict;
            }
        }
    } else {
        warn = false;
        load = false;
    }
    if load {
        if let Some(c) = cell {
            if env.interior {
                log.push(format!("set_interior_cell:{c}"));
            } else {
                log.push(format!("assign_world:{}", env.parent_world));
                pos[0] = ((env.cell_pos.0 << 12) as f64 + 2048.0) as f32;
                pos[1] = ((env.cell_pos.1 << 12) as f64 + 2048.0) as f32;
                pos[2] = 0.0;
                log.push(format!("set_position:{pos:?}"));
            }
            load = false;
        } else if warn {
            if !env.starting_cell.is_empty() {
                log.push(format!("warn:CELLS: Could not find starting cell '{}'.", env.starting_cell));
            } else if !env.starting_x.is_empty() && !env.starting_y.is_empty() {
                if !env.starting_world.is_empty() {
                    log.push(format!("warn:CELLS: Could not find starting cell ({}, {}) in worldspace '{}'.", env.starting_x, env.starting_y, env.starting_world));
                } else {
                    log.push(format!("warn:CELLS: Could not find starting cell ({}, {}) in default Tamriel worldspace", env.starting_x, env.starting_y));
                }
            } else {
                log.push("warn:CELLS: Could not find starting cell for INI data.".to_string());
            }
        }
        log.push("handler_call:-1".to_string());
        if load {
            log.push(format!("load_area:{pos:?}:true"));
            log.push("sky_refresh".to_string());
        }
    }
}


/// 0x006e7db0: resolve the starting cell. Branch order and the bLoad /
/// bWarn flag flow follow the body exactly; side effects are logged.
/// Position writes use (coord << 12) + 2048 with z = 0.
/// C `atol`: skip leading whitespace, take an optional sign, then digits
/// up to the first non-digit; no digits yields 0.
pub fn atol_like(s: &str) -> i32 {
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() && matches!(bytes[i], b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r') {
        i += 1;
    }
    let mut sign = 1i64;
    if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
        if bytes[i] == b'-' {
            sign = -1;
        }
        i += 1;
    }
    let mut value: i64 = 0;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        value = value * 10 + (bytes[i] - b'0') as i64;
        i += 1;
    }
    (sign * value) as i32
}

// World position and starting-cell resolution. Evidence: bodies
// 006fe650 and 006e7db0.

/// 0x006fe650: when the root fetch fails, return the zero constant. The
/// height value is the thing's inner field passed through the adjust seam
/// when a thing exists, else 0.0. The object comes from the process slot
/// (with the second slot's result as argument) when a process exists,
/// else from the named-node search with (root, name seam, 1); when that
/// fails, return the zero constant. Copy the object world transform; for
/// local space, premultiply by the inverse of the root world transform.
/// Transform the point (0, height, 0) and return it. Note the original
/// reads the process pointer unconditionally after the thing fetch; that
/// is modelled by the explicit `process_present` input.
/// A full world transform (rotation rows + translation) for 0x006fe650.
/// The original transforms the point by the object's whole transform, and
/// in local space first composes the inverse of the root's whole transform
/// — rotation included (VV-143: translations alone cannot reproduce it).
#[derive(Clone, Copy)]
pub struct Xform {
    pub rotation: [[f32; 3]; 3],
    pub translation: [f32; 3],
}


impl Xform {
    pub fn identity() -> Self {
        Xform {
            rotation: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            translation: [0.0; 3],
        }
    }
    pub fn apply(&self, p: [f32; 3]) -> [f32; 3] {
        let r = self.rotation;
        [
            r[0][0] * p[0] + r[0][1] * p[1] + r[0][2] * p[2] + self.translation[0],
            r[1][0] * p[0] + r[1][1] * p[1] + r[1][2] * p[2] + self.translation[1],
            r[2][0] * p[0] + r[2][1] * p[1] + r[2][2] * p[2] + self.translation[2],
        ]
    }
    /// Inverse of a rotation+translation transform (rotation transposed).
    pub fn inverse(&self) -> Self {
        let r = self.rotation;
        let rt = [
            [r[0][0], r[1][0], r[2][0]],
            [r[0][1], r[1][1], r[2][1]],
            [r[0][2], r[1][2], r[2][2]],
        ];
        let t = self.translation;
        Xform {
            rotation: rt,
            translation: [
                -(rt[0][0] * t[0] + rt[0][1] * t[1] + rt[0][2] * t[2]),
                -(rt[1][0] * t[0] + rt[1][1] * t[1] + rt[1][2] * t[2]),
                -(rt[2][0] * t[0] + rt[2][1] * t[1] + rt[2][2] * t[2]),
            ],
        }
    }
    /// Composition: apply `inner` first, then `self`.
    pub fn compose(&self, inner: &Xform) -> Xform {
        let a = self.rotation;
        let b = inner.rotation;
        let mut rotation = [[0.0f32; 3]; 3];
        for i in 0..3 {
            for j in 0..3 {
                rotation[i][j] = a[i][0] * b[0][j] + a[i][1] * b[1][j] + a[i][2] * b[2][j];
            }
        }
        Xform {
            rotation,
            translation: self.apply(inner.translation),
        }
    }
}