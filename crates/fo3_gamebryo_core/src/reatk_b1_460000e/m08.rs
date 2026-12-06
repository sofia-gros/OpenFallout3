//! m08: 0x0046a080 (skinned decal work, recursive).

/// Global gate state.
#[derive(Clone, Debug, Default)]
pub struct WorkGlobals {
    /// Scale setting value (must be > 0).
    pub scale_value: f32,
    /// Current count.
    pub count: i32,
    /// Max count (stored in the value field).
    pub max: i32,
    /// Debug flag.
    pub debug: bool,
    /// Skin-node counter.
    pub skin_count: i32,
    /// Selected-effect count limit.
    pub effect_limit: u32,
}

/// One object observation.
#[derive(Clone, Debug, Default)]
pub struct WorkObj {
    /// Name (prefix checks).
    pub name: Option<String>,
    /// Special test result (source special test).
    pub special: bool,
    /// Is geometry.
    pub is_geometry: bool,
    /// Is a scene node.
    pub is_scene_node: bool,
    /// Children (geometry search / scene-node recursion).
    pub children: Vec<WorkObj>,
    /// Property data present (geometry branch).
    pub has_data: bool,
    /// Property object present.
    pub has_prop: bool,
    /// Has an effect array.
    pub has_effect_array: bool,
    /// Effect-array children are decal nodes (first match selected).
    pub effect_children_decal: Vec<bool>,
    /// Selected effect count.
    pub effect_count: u32,
    /// Created decal vertex-stage result (> 0 proceeds).
    pub decal_stage: i32,
    /// Skin node already present on the argument.
    pub has_skin: bool,
}

/// Argument (mutated during recursion, as in source).
#[derive(Clone, Debug, Default)]
pub struct WorkArg {
    /// Parent resolves to the source-texture kind (original set).
    pub has_original: bool,
    /// Current object.
    pub object: Option<WorkObj>,
    /// Tries counter.
    pub tries: i32,
    /// Children array present (geometry sub-search).
    pub has_children: bool,
}

fn prefix(name: &str, pat: &str) -> bool { name.len() >= pat.len() && &name[..pat.len()] == pat }

/// 0x0046a080 trace. The third name pattern is a seam string (source global).
pub fn decal_work(g: &mut WorkGlobals, arg: &mut WorkArg, pat_mid: &str, log: &mut Vec<&'static str>) -> bool {
    if g.scale_value <= 0.0 { return false; }
    if g.count >= g.max {
        if g.debug { log.push("log_max_reached"); }
        return false;
    }
    if !arg.has_original { return false; }
    let obj = match arg.object.clone() { Some(o) => o, None => return true };
    if let Some(name) = &obj.name {
        if prefix(name, "Decal") || prefix(name, pat_mid) || prefix(name, "Bip01") {
            return true;
        }
    }
    if obj.special { return true; }
    if obj.is_geometry {
        if arg.tries <= 0 {
            if obj.has_data && obj.has_prop {
                let mut effect_created = false;
                if obj.has_effect_array {
                    let selected_exists = obj.effect_children_decal.iter().any(|&d| d);
                    if selected_exists {
                        if obj.effect_count >= g.effect_limit { return true; }
                    }
                    g.count += 1;
                    if g.debug { log.push("log_decal_count"); }
                    log.push("create_decal");
                    if obj.decal_stage > 0 {
                        if !obj.has_skin {
                            log.push("create_skin_node");
                            g.skin_count += 1;
                            if g.debug { log.push("log_skin_count"); }
                        }
                        log.push("attach_decal");
                        log.push("register_decal");
                        log.push("update_selected");
                        log.push("post_process_decal");
                        effect_created = true;
                    } else {
                        return true;
                    }
                }
                if arg.has_children {
                    log.push("search_child_geometry");
                    // sub-effect creation is a seam: only its existence matters here
                    let _ = effect_created;
                }
            }
            if arg.tries >= 0 { return false; }
            return true;
        }
        arg.tries -= 1;
        return true;
    } else if obj.is_scene_node {
        for child in &obj.children {
            let saved = arg.object.clone();
            arg.object = Some(child.clone());
            let result = decal_work(g, arg, pat_mid, log);
            arg.object = saved;
            if !result {
                if obj.has_skin { log.push("attach_skin_to_selected"); }
                return false;
            }
        }
    }
    true
}
