//! Scene assembly for the navmesh debug renderer (address in MAPPING.md).
//! Scene-graph objects are recorded as events in original call order.

use crate::reatk_b1_5c0000d::m05::{build_mesh, CoverStyle, MeshIn, Pt};

/// 005c9bf0: render one cell's navmeshes into the debug scene graph.
/// A null cell or a null mesh list returns at once. The cell node is
/// looked up in the map seam: on a hit the function returns immediately;
/// on a miss a new node sized mesh_count * 2 is created, attached to the
/// root seam node, and inserted into the map. Then per mesh (skipping
/// meshes with zero triangles): the per-mesh build (m05) runs, edge
/// arrays are copied into a line object (shader flag 0x20 cleared, line
/// shader, wireframe seam, z-buffer seam, translate z = 1), connection
/// arrays become a second line object only when their count is positive
/// (translate z = 3, no wireframe seam), triangle arrays become the
/// named triangle shape (vertex-colour seam, z-buffer seam, own shader,
/// translate z = 1), one avoid sphere per avoid entry is attached
/// (colour (0.25, 0, 0, 0.5), alpha object with flags |= 1, translate =
/// sphere centre), and the cell node receives, in order: the spheres
/// (during the sphere loop), the lines, the triangles, and the
/// connections when present; finally the two geometry-update seam calls
/// run for the cell node. After all meshes, when the update flag is set,
/// the root seam receives the (0.0, false, false) update call and then
/// the second root update call.
#[allow(clippy::too_many_arguments)]
pub fn v005c9bf0(
    cell_present: bool,
    meshes: Option<Vec<MeshIn>>,
    map_hit: bool,
    update: bool,
    show_connections: bool,
    show_cover: bool,
    style: CoverStyle,
    avoids: &[Vec<(f32, Pt)>],
    mut cover_height: impl FnMut(u16) -> f32,
    events: &mut Vec<String>,
) {
    if !cell_present {
        return;
    }
    let meshes = match meshes {
        Some(m) => m,
        None => return,
    };
    let mesh_count = meshes.len();
    events.push("map_lookup".to_string());
    if map_hit {
        return;
    }
    events.push(format!("create_node:{}", mesh_count * 2));
    events.push("attach_root".to_string());
    events.push("map_insert".to_string());
    for (mi, mesh) in meshes.iter().enumerate() {
        if mesh.tris.is_empty() {
            continue;
        }
        let out = build_mesh(mesh, show_connections, show_cover, style, &mut cover_height);
        for e in &out.cover_events {
            events.push(e.clone());
        }
        events.push(format!("lines:{}:z1", out.edges.len()));
        if !out.connections.is_empty() {
            events.push(format!("connections:{}:z3", out.connections.len()));
        }
        events.push(format!("triangles:{}:{}:z1", out.tri_vertices.len(), out.indices.len()));
        if let Some(list) = avoids.get(mi) {
            for &(radius, centre) in list {
                events.push(format!("sphere:{radius}:{centre:?}"));
            }
        }
        events.push("attach:lines".to_string());
        events.push("attach:triangles".to_string());
        if !out.connections.is_empty() {
            events.push("attach:connections".to_string());
        }
        events.push("update_geometry".to_string());
        events.push("update_bounds".to_string());
    }
    if update {
        events.push("root_update:0:false:false".to_string());
        events.push("root_update2".to_string());
    }
}
