//! WB4 core bundle, part I: the script loader file read and the
//! console mesh generator.
//!
//! Every function follows the original computation trace. Calls into
//! not-yet-ported code are seam closures; undecoded global constants
//! arrive as parameters.

/// Script loader state.
#[derive(Default)]
pub struct ScriptLoaderState {
    pub has_data: bool,
    pub has_chunk: bool,
}

/// Script file load: the file's type must be 0x11; the owner
/// initializes; chunks dispatch on their four-character codes —
/// the id chunk reads a 0x200 buffer and sets the id; the bounds
/// chunk reads bounds; the header chunk reads the header and
/// converts endianness when required; the data chunk creates and
/// reads a chunk appended to the variables; the variable-name chunk
/// names the current chunk; the compiled chunk allocates zeroed
/// storage of the chunk size and reads into it; the two reference
/// chunks read an id and append a reference (as a form pointer or a
/// form id by code); the text and header-extra chunks are skipped;
/// the name chunk reads the editor id. The loop breaks when the
/// file's continue check fails; missing compiled data raises the
/// error seam at the end.
#[allow(clippy::too_many_arguments)]
pub fn script_load_file(
    state: &mut ScriptLoaderState,
    file_type: i32,
    chunk_size: &mut dyn FnMut() -> i32,
    next_chunk: &mut dyn FnMut() -> i32,
    can_continue: &mut dyn FnMut() -> bool,
    read_bytes: &mut dyn FnMut(i32),
    set_id: &mut dyn FnMut(),
    read_bounds: &mut dyn FnMut(),
    read_header: &mut dyn FnMut(),
    endian_required: &mut dyn FnMut() -> bool,
    convert_header: &mut dyn FnMut(),
    create_chunk: &mut dyn FnMut(),
    read_chunk: &mut dyn FnMut(),
    append_variable: &mut dyn FnMut(),
    name_chunk: &mut dyn FnMut(),
    alloc_data: &mut dyn FnMut(i32),
    read_id: &mut dyn FnMut() -> u32,
    append_reference: &mut dyn FnMut(u32, bool),
    error: &mut dyn FnMut(),
) -> bool {
    if file_type != 0x11 {
        return false;
    }
    loop {
        let size = next_chunk();
        if size == 0 {
            break;
        }
        match size {
            0x4449_4445 => {
                read_bytes(0x200);
                set_id();
            }
            0x444e_424f => {
                read_bounds();
            }
            0x5248_4353 => {
                read_header();
                if endian_required() {
                    convert_header();
                }
            }
            0x4453_4c53 => {
                create_chunk();
                read_chunk();
                append_variable();
                state.has_chunk = true;
            }
            0x5256_4353 => {
                if state.has_chunk {
                    read_bytes(0x200);
                    name_chunk();
                }
            }
            0x4144_4353 => {
                let size_arg = chunk_size();
                alloc_data(size_arg);
                state.has_data = true;
            }
            0x4f52_4353 | 0x5652_4353 => {
                let id = read_id();
                append_reference(id, size == 0x4f52_4353);
            }
            0x5458_4353 | 0x4448_4353 => {}
            0x4d41_4e52 => {
                read_id();
            }
            _ => {}
        }
        if !can_continue() {
            break;
        }
    }
    if !state.has_data {
        error();
    }
    true
}

/// Mesh generator output counters.
#[derive(Default)]
pub struct MeshGenOut {
    pub verts: u32,
    pub indices: u32,
}

/// Console mesh generation: for each row with at least two passes,
/// a strip join is emitted when a previous strip exists (the two
/// indices before the current base), the row's step is fetched, and
/// each pass writes four vertices (positions 0-3 with normals 0, 0,
/// 1, 1 and v coordinates stepping) with the packed particle color
/// (a, r, g, b bytes from float-to-int of value times 255) and the
/// row alpha (or -1 without alphas), then the index pattern (first
/// index, then advancing by 3 after writing the second); after the
/// passes, the closing indices and the per-pass base pairs are
/// written. The outputs are the vertex count and the extra indices
/// plus the vertex count.
#[allow(clippy::too_many_arguments)]
pub fn mesh_generate(
    rows: u16,
    alphas: Option<&[u8]>,
    pass_count: &mut dyn FnMut(u16) -> u16,
    row_step: &mut dyn FnMut(u16) -> f32,
    strip_start: &dyn Fn(u16) -> u16,
    wrap: &mut dyn FnMut(u16) -> u16,
    element: &mut dyn FnMut(u16, u16) -> ([[f32; 4]; 4], [[f32; 4]; 2]),
    particle_color: &mut dyn FnMut(u16, u16) -> [f32; 4],
    write_vertex: &mut dyn FnMut([f32; 4], [f32; 4], u32, f32, f32, f32),
    indices_out: &mut Vec<u16>,
    out: &mut MeshGenOut,
) {
    let mut ui_verts = 0u32;
    let mut ui_extra = 0u32;
    let mut ui_index = 0u32;
    let mut effect_flag = false;
    for row in 0..rows {
        let passes = pass_count(row);
        if passes >= 2 {
            if effect_flag {
                indices_out.push((ui_index - 1) as u16);
                indices_out.push(ui_index as u16);
                ui_extra += 2;
            } else {
                effect_flag = true;
            }
            let mut fv = 0.0f32;
            let step = row_step(row);
            let mut base = (ui_index + 2) as u16;
            let mut col = strip_start(row);
            for _ in 0..passes {
                ui_verts += 4;
                let (pos, norm) = element(row, col);
                let rgba = particle_color(row, col);
                let to_byte = |x: f32| -> u32 { (x * 255.0) as i32 as u32 };
                let color = ((to_byte(rgba[3]) << 8 | to_byte(rgba[0])) << 8 | to_byte(rgba[1])) << 8
                    | to_byte(rgba[2]);
                let fw = match alphas {
                    Some(a) => a[row as usize] as f32,
                    None => -1.0,
                };
                write_vertex(pos[0], norm[0], color, fv, 0.0, fw);
                write_vertex(pos[1], norm[0], color, fv, 1.0, fw);
                write_vertex(pos[2], norm[1], color, fv, 0.0, fw);
                write_vertex(pos[3], norm[1], color, fv, 1.0, fw);
                fv += step;
                indices_out.push(ui_index as u16);
                ui_index += 1;
                indices_out.push(ui_index as u16);
                ui_index += 3;
                col = wrap(col + 1);
            }
            ui_extra += 2;
            indices_out.push((ui_index - 3) as u16);
            indices_out.push(base);
            for _ in 0..passes {
                indices_out.push(base);
                indices_out.push(base + 1);
                base += 4;
            }
        }
    }
    out.verts = ui_verts;
    out.indices = ui_extra + ui_verts;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn script_wrong_type() {
        let mut state = ScriptLoaderState::default();
        let ok = script_load_file(
            &mut state,
            0x10,
            &mut || 0,
            &mut || 0,
            &mut || false,
            &mut |_| {},
            &mut || {},
            &mut || {},
            &mut || {},
            &mut || false,
            &mut || {},
            &mut || {},
            &mut || {},
            &mut || {},
            &mut || {},
            &mut |_| {},
            &mut || 0,
            &mut |_, _| {},
            &mut || {},
        );
        assert!(!ok);
    }
}
