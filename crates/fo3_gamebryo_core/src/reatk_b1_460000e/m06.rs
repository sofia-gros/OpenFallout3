//! m06: 0x004730a0 (skin complexion textures), 0x00473360 (biped child transfer).

/// Skin-texture flow observations.
#[derive(Clone, Debug, Default)]
pub struct SkinInput {
    /// Lighting property found.
    pub has_property: bool,
    /// Biped object is none.
    pub biped_none: bool,
    /// Requester NPC present. Source dereferences it after the biped check;
    /// a missing NPC is recorded as an undefined-behavior note, not followed.
    pub has_npc: bool,
    /// Race texture lookup found textures.
    pub found: bool,
    /// Base texture casts to a source texture.
    pub cast_ok: bool,
    /// Source texture filename present (empty string stops the normal path).
    pub filename_nonempty: bool,
    /// Normal texture load succeeded.
    pub normal_loaded: bool,
}

/// 0x004730a0 trace; returns the event log.
pub fn adjust_skin_complexion(input: &SkinInput, force: bool) -> Vec<&'static str> {
    let mut log = Vec::new();
    if !input.has_property { return log; }
    log.push("find_property");
    log.push("get_biped_object");
    if input.biped_none { return log; }
    if !input.has_npc {
        // Source dereferences the null NPC pointer here (undefined behavior,
        // outside the matching target); recorded only.
        log.push("ub_null_npc_deref_noted");
        return log;
    }
    log.push("get_face_coord");
    log.push(if force { "get_skin_textures_force" } else { "get_skin_textures" });
    if !input.found {
        log.push("warn_missing_texture");
        return log;
    }
    log.push("set_texture_0_base");
    log.push("make_normal_filename");
    if input.cast_ok && input.filename_nonempty {
        log.push("load_normal_texture");
        if input.normal_loaded { log.push("set_normal_0"); }
    }
    log.push("set_texture_1_race");
    log.push("set_normal_1_default");
    log.push("set_flag_10_true");
    log
}

/// One child in the transfer loop of 0x00473360.
#[derive(Clone, Debug, Default)]
pub struct TransferChild {
    /// Child present.
    pub present: bool,
    /// Node test result (v18).
    pub is_node: bool,
    /// Name.
    pub name: Option<String>,
    /// Has skin.
    pub has_skin: bool,
    /// Bone names (None = missing name, logged).
    pub bone_names: Vec<Option<String>>,
    /// Bones found in the destination root (by index).
    pub bones_found: Vec<bool>,
}

/// Case-insensitive equality (source stricmp).
fn eq_ci(a: &str, b: &str) -> bool { a.eq_ignore_ascii_case(b) }
/// Case-insensitive prefix where the pattern length rules (source strnicmp with pattern length).
fn prefix_ci(name: &str, pat: &str) -> bool { name.len() >= pat.len() && name[..pat.len()].eq_ignore_ascii_case(pat) }

/// 0x00473360 trace over a snapshot of children. Patterns are seam-provided
/// strings (source globals). Returns (result child index, removed indices, log).
pub fn transfer_children(children: &[TransferChild], upper: bool, off: bool, has_destination: bool, pat_upper: &str, pat_off_on: &str, pat_off_off: &str, child_name_len_prefix: bool) -> (Option<usize>, Vec<usize>, Vec<&'static str>) {
    let _ = child_name_len_prefix;
    let mut log = Vec::new();
    let mut result: Option<usize> = None;
    let mut removed = Vec::new();
    log.push("children_begin"); log.push("children_lock");
    for (i, child) in children.iter().enumerate() {
        if !child.present || !child.is_node {
            log.push("remove_child");
            removed.push(i);
            continue;
        }
        if upper {
            if let Some(name) = &child.name {
                if prefix_ci(name, pat_upper) {
                    log.push("remove_child");
                    removed.push(i);
                    continue;
                }
            }
        }
        let pat = if off { pat_off_on } else { pat_off_off };
        if let Some(name) = &child.name {
            if eq_ci(name, pat) {
                log.push("remove_child");
                removed.push(i);
                continue;
            }
        }
        log.push("adjust_skin_complexion_child");
        if child.has_skin {
            if result.is_none() { result = Some(i); }
            for (j, bone) in child.bone_names.iter().enumerate() {
                match bone {
                    None => { log.push("log_bone_name_missing"); }
                    Some(_) => {
                        if child.bones_found.get(j).copied().unwrap_or(false) {
                            log.push("replace_bone");
                        } else if child.name.as_ref().map(|n| prefix_ci(bone.as_ref().unwrap(), n)).unwrap_or(false) {
                            // source: strnicmp(child name, bone name, strlen(child name)) == 0
                            log.push("log_bone_child_match");
                        } else {
                            log.push("log_bone_not_found");
                        }
                    }
                }
            }
            if has_destination { log.push("attach_child_to_destination"); }
        }
    }
    log.push("children_begin_again");
    log.push("trim_trailing_empty");
    (result, removed, log)
}
