//! Eighteenth group of the 005e0000 block: the hinted location
//! construction and the table store.

/// Hint fields for the location construction.
#[derive(Clone, Copy)]
pub struct LocationHint {
    pub mesh_info: Option<u64>,
    pub cell: Option<u64>,
    pub world: Option<u64>,
    pub pathing_flags: u32,
}

/// The constructed location's resolved fields.
pub struct ConstructedLocation {
    pub triangle: u16,
    pub mesh_info: Option<u64>,
    pub info_array: Option<u64>,
    pub cell: Option<u64>,
    pub world: Option<u64>,
    pub pathing_flags: u32,
    pub via_set: bool,
}

/// 0x005fd570: constructs a location from a point and a hint: the
/// vtable is installed (event); the point is stored, the flags
/// clear, and the triangle starts at 0xffff. The hint's mesh
/// resolves through the resolve seam (the hint must carry mesh
/// info whose busy bit is clear — modelled by the seam); a found
/// triangle other than 0xffff adopts the hint's mesh info, cell,
/// world, and pathing flags (the info array clears) and returns.
/// Otherwise the cell falls back to the world's cell seam keyed by
/// the hint's pathing flags, and the set body (0x005fcac0) runs
/// through the seam (event). The mesh reference is released on
/// scope exit (event) whenever it resolved.
pub fn construct_location_with_hint(
    hint: &LocationHint,
    resolve_mesh: &dyn Fn() -> Option<u64>,
    find_triangle: &dyn Fn(u64) -> u16,
    cell_from_world: &dyn Fn(u64, u32) -> Option<u64>,
    events: &mut Vec<&'static str>,
) -> ConstructedLocation {
    events.push("install_vtable");
    let mesh = resolve_mesh();
    let mut triangle = 0xffffu16;
    if let Some(m) = mesh {
        triangle = find_triangle(m);
        if triangle != 0xffff {
            events.push("release_mesh");
            return ConstructedLocation {
                triangle,
                mesh_info: hint.mesh_info,
                info_array: None,
                cell: hint.cell,
                world: hint.world,
                pathing_flags: hint.pathing_flags,
                via_set: false,
            };
        }
    }
    let mut cell = hint.cell;
    if cell.is_none() {
        if let Some(w) = hint.world {
            cell = cell_from_world(w, hint.pathing_flags);
        }
    }
    events.push("set_location");
    if mesh.is_some() {
        events.push("release_mesh");
    }
    ConstructedLocation {
        triangle,
        mesh_info: None,
        info_array: None,
        cell,
        world: hint.world,
        pathing_flags: hint.pathing_flags,
        via_set: true,
    }
}

/// 0x005fe3c0: stores the value table (the counterpart of
/// 0x005fe990): the grid seam resolves the source key to a table
/// (missing returns false); the mesh loads and its index list must
/// exist (failures return false). A non-empty array writes its
/// bytes into the table at the listed indices, up to the shorter
/// length. An empty but valid array writes 3 at every listed
/// index. An empty invalid array clears table bytes of 0x7f at the
/// listed indices. The mesh is released on scope exit (event)
/// whenever it loaded. Returns true.
pub fn store_value_table(
    table: Option<&mut [u8]>,
    array: &[u8],
    valid: bool,
    load: &dyn Fn() -> Option<u64>,
    indices_of: &dyn Fn(u64) -> Option<Vec<u16>>,
    events: &mut Vec<&'static str>,
) -> bool {
    let table = match table {
        Some(t) => t,
        None => return false,
    };
    let mesh = match load() {
        Some(m) => m,
        None => return false,
    };
    let list = match indices_of(mesh) {
        Some(l) => l,
        None => {
            events.push("release_mesh");
            return false;
        }
    };
    if !array.is_empty() {
        let n = array.len().min(list.len());
        for i in 0..n {
            table[list[i] as usize] = array[i];
        }
    } else if valid {
        for index in &list {
            table[*index as usize] = 3;
        }
    } else {
        for index in &list {
            if table[*index as usize] == 0x7f {
                table[*index as usize] = 0;
            }
        }
    }
    events.push("release_mesh");
    true
}
