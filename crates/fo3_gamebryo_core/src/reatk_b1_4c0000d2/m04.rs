//! 0x004d9bd0 (485 lines): load a cell: warning-state bookkeeping, name
//! release, length report, lighting template resolution, then initialise
//! every contained reference and mesh.
use crate::reatk_b1_4c0000d2::{push, Ev};

pub struct WorldInfo {
    pub form_id: u32,
    pub name: String,
}
pub struct RefState {
    pub loaded: bool,
    pub base_is_marker: bool,
    pub parent_is_self: bool,
    pub value28: f32,
}
pub struct CellState {
    pub loaded: bool,
    pub flags08: u32,
    pub cell_flags: u8,
    pub name: Option<String>,
    pub name_len: u16,
    pub name_cap: u16,
    pub form_id: u32,
    pub grid: Option<(i32, i32)>,
    pub world: Option<WorldInfo>,
    pub lighting: Option<u32>,
    pub objects: Vec<RefState>,
    pub meshes: Option<Vec<u32>>,
}
pub struct WarnState {
    pub warnings: u32,
    /// Scripted value returned by the warnings read after the load section
    /// reset it to zero (the seam for thread-local state).
    pub during: u32,
    pub global_counter: i64,
    pub tls_flags: u32,
}

fn set_warning_state(warn: &mut WarnState, on: bool, ev: &mut Ev) {
    if on {
        warn.global_counter += 1;
    } else {
        warn.global_counter -= 1;
    }
    if warn.global_counter < 0 {
        warn.global_counter = 0;
    }
    push(ev, format!("warn_state:{on}"));
}

pub fn load_cell(
    cell: &mut CellState,
    warn: &mut WarnState,
    mgr_pending: u32,
    ev: &mut Ev,
    resolve_lighting: &mut dyn FnMut(u32) -> Option<u32>,
    mgr_check: &mut dyn FnMut() -> bool,
) {
    if !cell.loaded {
        let old_warnings = warn.warnings;
        set_warning_state(warn, true, ev);
        warn.warnings = 0;
        push(ev, "data_load".into());
        if (cell.cell_flags & 1) == 0 {
            if cell.name.is_some() {
                push(ev, "name_free".into());
            }
            cell.name = None;
            cell.name_cap = 0;
            cell.name_len = 0;
        }
        push(ev, "flag_call:1".into());
        let name_text = cell.name.clone().unwrap_or_default();
        if name_text.len() > 33 {
            push(ev, format!("report_long_name:{}:{}:{}", name_text, "get_name", cell.form_id));
        }
        set_warning_state(warn, false, ev);
        let warnings = warn.during;
        push(ev, "barrier".into());
        if warnings == 0 {
            warn.warnings = old_warnings;
        } else {
            warn.warnings = old_warnings;
            let world = if (cell.cell_flags & 1) == 0 { cell.world.as_ref() } else { None };
            if (cell.cell_flags & 1) == 0 {
                if let Some(w) = world {
                    let y = cell.grid.map(|g| g.1).unwrap_or(0);
                    let x = cell.grid.map(|g| g.0).unwrap_or(0);
                    push(ev, format!("report_world:{}:{}:{}:{}:{}:{}", "get_name", cell.form_id, x, y, w.name, w.form_id));
                } else {
                    let x = cell.grid.map(|g| g.0).unwrap_or(0);
                    let y = cell.grid.map(|g| g.1).unwrap_or(0);
                    push(ev, format!("report_no_world:{}:{}:{}:{}", "get_name", cell.form_id, x, y));
                }
            } else {
                push(ev, format!("report_interior:{}:{}", "get_name", cell.form_id));
            }
        }
        if let Some(lighting_id) = cell.lighting {
            push(ev, format!("lighting_convert:{lighting_id}"));
            let resolved = resolve_lighting(lighting_id);
            cell.lighting = resolved;
            if resolved.is_none() && lighting_id != 0 {
                push(ev, format!("report_lighting:{lighting_id}:{}", cell.form_id));
            }
        }
    }

    let restore = (warn.tls_flags & 1) == 0;
    warn.tls_flags |= 1;
    let n = cell.objects.len();
    let mut current: Option<usize> = if n > 0 { Some(0) } else { None };
    let mut previous: Option<usize> = None;
    // The list terminator in the canon body is a node with no next and no
    // item; our Vec model ends at the last index.
    while let Some(cur) = current {
        let r = &cell.objects[cur];
        if !r.loaded {
            push(ev, format!("ref_init:{cur}"));
            push(ev, format!("mgr_add_ref:{cur}"));
            push(ev, format!("other_add_ref:{cur}"));
        }
        if (cell.cell_flags & 1) != 0 && r.base_is_marker {
            let value = (r.value28 as f64 * -1.0) as f32;
            push(ev, format!("data_set:{value}"));
        }
        let parent_is_self = r.parent_is_self;
        if (cell.flags08 & 0x400) == 0 && !parent_is_self {
            current = match previous {
                Some(p) => {
                    if p + 1 < n { Some(p + 1) } else { None }
                }
                None => Some(0),
            };
            // Canon note: with no previous node this re-reads the head; the
            // loop only progresses through callee side effects on the list.
            // To keep the draft terminating, a head re-read with no previous
            // and a mismatching head advances past the head in this model.
            if previous.is_none() && current == Some(0) {
                current = if n > 1 { Some(1) } else { None };
                previous = Some(0);
            }
        } else {
            previous = current;
            current = if cur + 1 < n { Some(cur + 1) } else { None };
        }
    }
    if let Some(meshes) = &cell.meshes {
        for (i, m) in meshes.iter().enumerate() {
            push(ev, format!("mesh_get:{i}"));
            push(ev, format!("mesh_init:{m}"));
            push(ev, format!("other_add_mesh:{m}"));
            push(ev, format!("mesh_release:{m}"));
        }
    }
    if !restore {
        warn.tls_flags |= 1;
    } else {
        warn.tls_flags &= !1;
    }
    if mgr_check() {
        push(ev, "mgr_add_self".into());
        if mgr_pending != 0 {
            push(ev, "mgr_process_pending".into());
            push(ev, "mgr_flush".into());
        }
    }
}
