//! m07: 0x0046ef10 (scene statistics accumulation, recursive).

/// Object kind dispatch (source: node, else geometry, else light/particles).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ObjKind {
    /// Scene node.
    Node,
    /// Geometry.
    Geometry,
    /// Other (light / particle checks).
    #[default]
    Other,
}

/// One object observation; nested children are processed recursively.
#[derive(Clone, Debug, Default)]
pub struct StatObj {
    /// Kind.
    pub kind: ObjKind,
    /// Node name equals the skip string (first-15 compare equal).
    pub name_is_skip: bool,
    /// Value-node index (None = not a value node).
    pub value_index: Option<i32>,
    /// Value table rows (index * 16 + counter).
    pub value_table: Vec<[i32; 16]>,
    /// Global value limit (manager count).
    pub value_limit: i32,
    /// Compile-time style limit (second bound).
    pub global_limit: i32,
    /// Has a reference child.
    pub has_reference: bool,
    /// Reference base form present.
    pub has_base: bool,
    /// Base form suppresses statistics.
    pub suppress: bool,
    /// Extra list item count.
    pub extra_items: i32,
    /// Base form type.
    pub base_type: u32,
    /// Base form id already known to the seen-set.
    pub id_seen: bool,
    /// Object is player-like (counter 2 gate).
    pub is_player_like: bool,
    /// Collision shape vertex count (None = no collision).
    pub collision_vertices: Option<i32>,
    /// Children (node branch).
    pub children: Vec<StatObj>,
    /// Property present (geometry branch).
    pub has_property: bool,
    /// Property usable.
    pub property_usable: bool,
    /// Parent is kind-checked or property has flag 26 / 27.
    pub textured_extra_count: bool,
    /// Textured property present.
    pub has_textured: bool,
    /// Texture iteration: (stored count) per texture; counter 13 when count+1 == target.
    pub texture_counts: Vec<u32>,
    /// Texture target value for counter 13.
    pub texture_target: u32,
    /// Triangle count (as u16 in source).
    pub triangles: u16,
    /// Data vertex count.
    pub vertex_count: i32,
    /// Has positions / colors / normals / uv.
    pub has_positions: bool,
    /// colors
    pub has_colors: bool,
    /// normals
    pub has_normals: bool,
    /// uv
    pub has_uv: bool,
    /// Additional-data byte chunks.
    pub additional_bytes: Vec<i32>,
    /// Is a light accepted by the shadow scene.
    pub is_counted_light: bool,
    /// Particle vertex count (None = not particles).
    pub particle_vertices: Option<i32>,
}

/// 0x0046ef10 trace. `counters` is the selected counter block (supplied or
/// own, chosen by the caller as in source). `parent_is_kind` is the parent
/// kind check used in the geometry branch. Every non-early-return call ends
/// with the "scene_update" seam event; the name-skip return does not.
pub fn collect_statistics(counters: &mut [i32; 16], _supplied: Option<()>, obj: &StatObj, descend_actors: bool, parent_is_kind: bool, log: &mut Vec<&'static str>) {
    match obj.kind {
        ObjKind::Node => {
            if obj.name_is_skip { return; }
            if let Some(index) = obj.value_index {
                if index >= 0 && index < obj.value_limit && index < obj.global_limit {
                    let row = &obj.value_table[index as usize];
                    for counter in 0..16usize {
                        if counter < 0 || counter > 3 {
                            counters[counter] += row[counter];
                        }
                    }
                }
            }
            let mut actor_type = false;
            let increment = 1;
            if obj.has_reference && obj.has_base && !obj.suppress {
                counters[0] += increment;
                if obj.is_player_like {
                    counters[2] += increment;
                    if !obj.id_seen {
                        counters[3] += increment;
                        log.push("mark_id_seen");
                    }
                }
                counters[14] += obj.extra_items * increment;
                if (42..=45).contains(&obj.base_type) {
                    counters[1] += increment;
                    actor_type = true;
                }
                if let Some(v) = obj.collision_vertices {
                    counters[15] += v;
                }
                if actor_type && !descend_actors {
                    log.push("scene_update");
                    return;
                }
            }
            // reference absent: source still descends (the guard wraps only the block above)
            if obj.has_reference && (!obj.has_base || obj.suppress) {
                // no counters, fall through to children
            }
            for child in &obj.children {
                collect_statistics(counters, None, child, false, false, log);
            }
        }
        ObjKind::Geometry => {
            let increment = 1;
            counters[6] += increment;
            if obj.has_property && obj.property_usable {
                log.push("visit_property");
                if parent_is_kind || obj.textured_extra_count {
                    counters[14] += increment;
                }
            }
            if obj.has_textured {
                for &count in &obj.texture_counts {
                    let new_count = count + 1;
                    if new_count == obj.texture_target {
                        counters[13] += 1;
                    }
                }
            }
            // triangle geometry is part of the geometry observation in this model
            counters[7] += obj.triangles as i32;
            let mut bytes = 0;
            if obj.has_positions { bytes = obj.vertex_count * 12; }
            if obj.has_colors { bytes += obj.vertex_count * 16; }
            if obj.has_normals { bytes += obj.vertex_count * 12; }
            if obj.has_uv { bytes += obj.vertex_count * 8; }
            counters[9] += bytes;
            for &b in &obj.additional_bytes { counters[9] += b; }
            if obj.is_counted_light { counters[12] += 1; }
            if let Some(v) = obj.particle_vertices {
                counters[5] += 1;
                counters[4] += v;
            }
        }
        ObjKind::Other => {
            if obj.is_counted_light { counters[12] += 1; }
            if let Some(v) = obj.particle_vertices {
                counters[5] += 1;
                counters[4] += v;
            }
        }
    }
    log.push("scene_update");
}
