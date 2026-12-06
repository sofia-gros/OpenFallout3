//! m03: 0x00469ce0 (non-skinned decal request gate / recursion).

/// Target entry of a hit node.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Target {
    /// World position.
    pub pos: [f32; 3],
    /// Radius.
    pub radius: f32,
}

/// Parent info (child array + hit scan).
#[derive(Clone, Debug, Default)]
pub struct ParentInfo {
    /// Children scanned for the kind-B hit child.
    pub children: Vec<NodeInfo>,
}

/// Node info (all fields are seam-provided observations of the source object).
#[derive(Clone, Debug, Default)]
pub struct NodeInfo {
    /// Name (prefix checks use strncmp semantics).
    pub name: Option<String>,
    /// Kind-A test result (source RTTI check).
    pub is_kind_a: bool,
    /// Culled flag.
    pub culled: bool,
    /// Flags object present.
    pub has_flags: bool,
    /// Flag 0x1a set.
    pub flag_1a: bool,
    /// Parent.
    pub parent: Option<ParentInfo>,
    /// Is a scene node (else-branch recursion).
    pub is_node_kind: bool,
    /// Children for the scene-node recursion.
    pub children: Vec<NodeInfo>,
    /// Vertex count.
    pub vertex_count: u32,
    /// Kind-B test result (hit scan in the parent loop).
    pub is_kind_b: bool,
    /// Target list (only read on the hit child).
    pub targets: Vec<Target>,
}

/// Request (mutated node pointer during recursion, as in source).
#[derive(Clone, Debug, Default)]
pub struct Request {
    /// Current node.
    pub node: Option<NodeInfo>,
    /// Distance scale.
    pub dist_scale: f32,
    /// Width.
    pub width: f32,
    /// Height.
    pub height: f32,
    /// Position.
    pub pos: [f32; 3],
    /// LOD flag.
    pub lod: bool,
    /// Add-to-list flag.
    pub add_to_list: bool,
}

/// Gate state (frame counters and globals).
#[derive(Clone, Debug, Default)]
pub struct DecalGate {
    /// Current non-skinned count this frame.
    pub count: i32,
    /// Max count.
    pub max: i32,
    /// Debug logging enabled.
    pub debug: bool,
    /// Global LOD flag.
    pub lod_global: bool,
    /// Toggling flag consumed on big-vertex decals.
    pub uc_flag: u8,
    /// Created decals recorded as (flag1a, flag1b).
    pub created: Vec<(u8, u8)>,
    /// Decals added to the list.
    pub added: Vec<(u8, u8)>,
}

fn prefix(name: &str, pat: &str) -> bool {
    // strncmp(name, pat, len(pat)) == 0
    name.len() >= pat.len() && &name[..pat.len()] == pat
}

/// 0x00469ce0 trace.
pub fn process_request(st: &mut DecalGate, req: &mut Request) -> bool {
    if st.count >= st.max {
        // debug message seam omitted: no state change besides the return
        return false;
    }
    if let Some(node) = req.node.clone() {
        if let Some(name) = &node.name {
            if prefix(name, "Decal Node") || prefix(name, "Decal") || prefix(name, "FaceGen") || prefix(name, "Bip01") || prefix(name, "Debug Decal Box") {
                return true;
            }
        }
        if node.is_kind_a && !node.culled {
            if node.has_flags && node.flag_1a {
                return true;
            }
            let parent = match &node.parent {
                Some(p) => p.clone(),
                None => return false,
            };
            let mut hit: Option<&NodeInfo> = None;
            for child in &parent.children {
                if child.is_kind_b {
                    hit = Some(child);
                    break;
                }
            }
            if let Some(hit_node) = hit {
                if req.dist_scale > 0.0 {
                    for target in &hit_node.targets {
                        let dx = req.pos[0] - target.pos[0];
                        let dy = req.pos[1] - target.pos[1];
                        let dz = req.pos[2] - target.pos[2];
                        let delta_sq = dx * dx + dy * dy + dz * dz;
                        let size = if req.width > req.height { req.width } else { req.height };
                        let reach = (size as f64 + target.radius as f64) * (size as f64 + target.radius as f64);
                        if (delta_sq as f64) <= reach / (req.dist_scale as f64) {
                            return false;
                        }
                    }
                }
            }
            st.count += 1;
            let mut decal = (0u8, 0u8);
            if node.vertex_count > 0x3e8 && st.lod_global && req.lod {
                decal.0 = 1;
                decal.1 = st.uc_flag;
                st.uc_flag = 0;
            }
            st.created.push(decal);
            if req.add_to_list {
                st.added.push(decal);
            }
        } else if node.is_node_kind {
            if node.culled {
                return true;
            }
            for child in &node.children {
                let saved = req.node.clone();
                req.node = Some(child.clone());
                let _ = process_request(st, req);
                req.node = saved;
            }
        }
    }
    true
}

