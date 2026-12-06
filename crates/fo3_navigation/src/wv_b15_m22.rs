//! Twenty-second group of the 005e0000 block: the spawn point
//! query, the pick description format, and the holder reset.

/// One search hit for the spawn point query.
pub struct SearchHit {
    pub geom: u64,
    pub tri: u32,
    pub pos: [f32; 3],
}

/// 0x005f4d90: the spawn point query: the prepare seam must pass
/// and the acquire seam (0x005fc8f0) must yield a resource and
/// index; the search seam runs with the key and the two scratch
/// arrays (capacity 0x20). The last hit's triangle vertices are
/// fetched through the geometry seam, and the pick helper chooses
/// the first vertex when the component sum of the hit position
/// and all three vertices (in canon order) is positive, else the
/// third. Scope-exit destruction of the search, the arrays, and
/// the resource is recorded (events).
pub fn spawn_point_query(
    prepare: &dyn Fn() -> bool,
    acquire: &dyn Fn() -> Option<(u64, i32)>,
    search: &dyn Fn(u64, u16) -> Option<Vec<SearchHit>>,
    triangle_vertices: &dyn Fn(u64, u32) -> [[f32; 3]; 3],
    events: &mut Vec<&'static str>,
) -> Option<[f32; 3]> {
    if !prepare() {
        return None;
    }
    let (_resource, index) = acquire()?;
    events.push("construct_search");
    let hits = search(_resource, index as u16);
    let result = match hits {
        None => None,
        Some(hits) => {
            let last = hits.last().expect("search produced no hits");
            let v = triangle_vertices(last.geom, last.tri);
            let sum = last.pos[0] + last.pos[1] + last.pos[2]
                + v[0][0] + v[0][1] + v[0][2]
                + v[1][0] + v[1][1] + v[1][2]
                + v[2][0] + v[2][1] + v[2][2];
            Some(if sum > 0.0 { v[0] } else { v[2] })
        }
    };
    events.push("destroy_search");
    events.push("release_resource");
    result
}

/// Inputs for the pick description.
pub struct PickInfo {
    pub pos: [f32; 3],
    pub has_mesh: bool,
    pub tri_field: Option<i32>,
    pub tri_index: u16,
    pub cell_name: Option<String>,
    pub world_name: Option<String>,
}

/// 0x005fd1e0: formats the pick description. With a mesh present
/// and no blocking triangle field, the leading name comes from a
/// stack buffer the canon code never initializes — indeterminate
/// bytes whose value is an input here (`buffer_contents`); the
/// computation (branch selection, argument order, formats) is the
/// canon trace: with a triangle index other than 0xffff the
/// "Tri" form is used. Without a mesh and without a world, the
/// cell form uses the cell's name or NONE. With a world, the cell
/// coordinates are the position's integer parts shifted right 12;
/// a found cell gives the bracketed form with a double space
/// before the coordinates, otherwise the plain bracketed form.
pub fn pick_description(
    info: &PickInfo,
    buffer_contents: &str,
    cell_at: &dyn Fn([f32; 3]) -> Option<String>,
) -> String {
    let [x, y, z] = info.pos;
    if info.has_mesh && (info.tri_field.is_none() || info.tri_field != Some(0)) {
        if info.tri_index != 0xffff {
            return format!(
                "{}, Tri {}, {:.2} {:.2} {:.2}",
                buffer_contents, info.tri_index, x, y, z
            );
        }
        return format!("{}, {:.2} {:.2} {:.2}", buffer_contents, x, y, z);
    }
    match &info.world_name {
        None => {
            let name = info.cell_name.as_deref().unwrap_or("NONE");
            format!("Cell {}, {:.2} {:.2} {:.2}", name, x, y, z)
        }
        Some(world) => {
            let cx = (x as i32) >> 12;
            let cy = (y as i32) >> 12;
            match cell_at(info.pos) {
                Some(cell) => format!(
                    "Cell {}[{},{}] {},  {:.2} {:.2} {:.2}",
                    world, cx, cy, cell, x, y, z
                ),
                None => format!(
                    "Cell {}[{},{}], {:.2} {:.2} {:.2}",
                    world, cx, cy, x, y, z
                ),
            }
        }
    }
}

/// 0x005e7470: the holder reset and dispatch: a present array has
/// its elements destroyed (seam event) and its storage released
/// (event), and is emptied; the object's inner value, when
/// present, goes to the dispatch body (0x005e7310) through the
/// seam; otherwise false.
pub fn holder_reset_dispatch(
    has_data: bool,
    inner: Option<u64>,
    dispatch: &dyn Fn(u64) -> bool,
    events: &mut Vec<&'static str>,
) -> bool {
    if has_data {
        events.push("destroy_elements");
        events.push("release_array");
    }
    match inner {
        Some(value) => dispatch(value),
        None => false,
    }
}
