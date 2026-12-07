//! Face LOD replacement, node animation update and tree build drafts
//! (addresses in MAPPING.md). Unidentified globals/callees are seam
//! parameters or seam result tokens; nothing is invented.

// ---------- 0058f8e0 ----------
// Canon: per child in order: null children and non-"FaceGenFace" names
// skip. The sample model comes from the child's geometry extra data
// (canon dereferences it unchecked; missing = abort here, see MAPPING).
// Coord record copied, base name derived (seam), LOD switch picks the
// high name for 0 / low name for 1 (other LODs leave it null). A null
// name or missing file RETURNS from the whole function; a failed morph
// or missing shape RETURNS too. The shape is named "FaceGenFace", takes
// translate/rotate and the absolute scale, is finalized (false, false),
// and its kind-3 property is replaced by a clone (process 0x101) of the
// child's, its extra-data pointers first set from the new property.
// Skin is copied; locked data with a live iterator recomputes bounds;
// a kind-2 shineness < 1.0 becomes 4.0; the slot is replaced, the shape
// updated, skin instances fixed, LOD flag set (0 -> low 1, 1 -> low 0).
pub struct FaceChild {
    pub name: String,
    pub sample_file: Option<String>, // None also models a null child via present=false
    pub present: bool,
    pub translate: [f32; 3],
    pub rotate: [[f32; 3]; 3],
    pub scale: f32,
    pub skin: i32,
}
pub struct FaceLodIn {
    pub children: Vec<FaceChild>,
    pub lod: i32,
    pub base_name: Option<String>,
    pub hi_name: Option<String>,
    pub lo_name: Option<String>,
    pub file_exists: bool,
    pub model_present: bool,
    pub morph_ok: bool,
    pub shape_present: bool,
    pub data_locks: bool,
    pub iter_present: bool,
    pub mat_shine: Option<f32>,
}
pub struct FaceLodOut {
    pub replaced: Vec<bool>,
    pub shine_after: Option<f32>,
    pub scale_applied: Vec<Option<f32>>,
    pub low_lod: Option<u8>,
    pub aborted: &'static str,
    pub log: Vec<&'static str>,
}
pub fn replace_face_lod(input: &FaceLodIn) -> FaceLodOut {
    let mut out = FaceLodOut {
        replaced: vec![false; input.children.len()],
        shine_after: input.mat_shine,
        scale_applied: vec![None; input.children.len()],
        low_lod: None,
        aborted: "",
        log: Vec::new(),
    };
    for (i, child) in input.children.iter().enumerate() {
        if !child.present {
            continue;
        }
        if child.name != "FaceGenFace" {
            continue;
        }
        if child.sample_file.is_none() {
            out.aborted = "null_sample";
            return out;
        }
        out.log.push("copy_coord");
        out.log.push("derive_base");
        let name = match input.lod {
            0 => &input.hi_name,
            1 => &input.lo_name,
            _ => &None,
        };
        if name.is_none() || !input.file_exists {
            out.aborted = "name_or_file";
            return out;
        }
        out.log.push("load_model");
        if !input.model_present || !input.morph_ok || !input.shape_present {
            out.aborted = "morph";
            return out;
        }
        out.log.push("name_shape");
        out.log.push("copy_transform");
        out.scale_applied[i] = Some(child.scale.abs());
        out.log.push("finalize");
        out.log.push("clone_prop101");
        out.log.push("replace_prop");
        out.log.push("copy_skin");
        if input.data_locks {
            out.log.push("lock_data");
            if input.iter_present {
                out.log.push("recompute_bounds");
            }
        }
        if let Some(s) = input.mat_shine {
            if s < 1.0 {
                out.shine_after = Some(4.0);
                out.log.push("set_shine4");
            }
        }
        out.replaced[i] = true;
        out.log.push("set_at");
        out.log.push("update_shape");
        out.log.push("fix_skin");
        match input.lod { 0 => out.low_lod = Some(1), 1 => out.low_lod = Some(0), _ => {} }
    }
    out
}

// ---------- 00599f90 ----------
// Canon (order is the trace): hidden (flags bit 0) -> return at once.
// The dead check runs (result never used again). Global flag set, e1
// clear and time > 0.0 -> refresh(-1). Missing animation, or (disabled
// AND no update needed), returns. Time field := update time. Animation
// mode: set-updated(false), update with 0.0 under pause, else with
// time-scale-global * frame-global (that product order); morph mode
// runs update-morphs instead. The tracking step needs all of: animation
// mode, actor, process, package, tracking flag, rotate flag, list byte
// 0, active (bit 1) — short-circuit in this order; argument 0.0 under
// pause else the time-scale-global (plus days); result ORs into
// changed. When changed or dirty: under active, update is set by dead /
// list check (count 10) / actor-is-player / global check, then by a
// second test (actor, field check false, arrested, combat target is
// the player; canon dereferences the process unchecked, see MAPPING).
// update or dirty -> apply-update(changed); else pending and dirty are
// both set true. Tracking is set true; eC with an actor -> face apply.
pub struct AnimUpdateIn {
    pub flags: u32,
    pub e1: bool,
    pub ec: bool,
    pub pending: bool,
    pub dirty: bool,
    pub animation_mode: bool,
    pub rotate: bool,
    pub days: u32,
    pub update_enabled: bool,
    pub update_time: f32,
    pub global_flag: bool,
    pub global_pause: bool,
    pub time_scale_global: f32,
    pub frame_global: f32,
    pub anim_present: bool,
    pub anim_needs_update: bool,
    pub anim_dead: bool,
    pub anim_tracking: bool,
    pub update_anim_result: bool,
    pub update_morphs_result: bool,
    pub track_result: bool,
    pub has_actor: bool,
    pub has_process: bool,
    pub has_package: bool,
    pub list_byte_zero: bool,
    pub list_check_result: bool,
    pub actor_is_player: bool,
    pub global_check_result: bool,
    pub actor_field_nonzero: bool,
    pub arrested: bool,
    pub combat_target_is_player: bool, // false also when no combat target
}
pub struct AnimUpdateOut {
    pub time_field: Option<f32>,
    pub pending: bool,
    pub dirty: bool,
    pub tracking_after: bool,
    pub changed: bool,
    pub anim_arg: Option<f32>,
    pub track_arg: Option<f32>,
    pub log: Vec<&'static str>,
}
pub fn node_anim_update(input: &AnimUpdateIn) -> AnimUpdateOut {
    let mut out = AnimUpdateOut {
        time_field: None,
        pending: input.pending,
        dirty: input.dirty,
        tracking_after: input.anim_tracking,
        changed: false,
        anim_arg: None,
        track_arg: None,
        log: Vec::new(),
    };
    if input.flags & 1 != 0 {
        return out;
    }
    out.log.push("is_dead_unused");
    if input.global_flag && !input.e1 && input.update_time > 0.0 {
        out.log.push("refresh_neg1");
    }
    if !input.anim_present || (!input.update_enabled && !input.anim_needs_update) {
        return out;
    }
    out.time_field = Some(input.update_time);
    let active = (input.flags >> 1) & 1 != 0;
    if input.animation_mode {
        out.log.push("set_updated_false");
        let arg = if input.global_pause { 0.0 } else { input.time_scale_global * input.frame_global };
        out.anim_arg = Some(arg);
        out.changed = input.update_anim_result;
        out.log.push("update_animation");
    } else {
        out.changed = input.update_morphs_result;
        out.log.push("update_morphs");
    }
    if input.animation_mode
        && input.has_actor
        && input.has_process
        && input.has_package
        && input.anim_tracking
        && input.rotate
        && input.list_byte_zero
        && active
    {
        let arg = if input.global_pause { 0.0 } else { input.time_scale_global };
        out.track_arg = Some(arg);
        out.log.push("track_step");
        out.changed = out.changed || input.track_result;
    }
    if out.changed || out.dirty {
        let mut update = false;
        if active {
            if input.anim_dead || input.list_check_result || input.actor_is_player || input.global_check_result {
                update = true;
            }
            out.log.push("active_checks");
            if input.has_actor && !input.actor_field_nonzero && input.has_process && input.arrested && input.combat_target_is_player {
                update = true;
            }
        }
        if update || out.dirty {
            out.log.push("apply_update");
        } else {
            out.pending = true;
            out.dirty = true;
            out.log.push("defer_pending");
        }
    }
    out.tracking_after = true;
    out.log.push("tracking_true");
    if input.ec && input.has_actor {
        out.log.push("face_apply");
    }
    out
}

// ---------- 0059e860 ----------
// Canon: scope tag 30 first. No runtime model -> return null. Radius
// over 64.0: scale == 1.0 reuses the collision object, else a scaled
// collision is built with (scale * radius, scale * height *
// height-factor seam) (second product in double precision, narrowed).
// The tree is created with (model, shape). Branches run only when both
// geometry and properties exist: count from the runtime (0 without),
// effect seam 4, branch list fetched (unused). Per index: missing
// geometry skips; alpha (when present) is set no-sorter(0) and
// attached; a present property refreshes/attaches and creates the
// vertex shader when missing; LOD2 (field +0x08 == 2) sets the effect.
// Non-LOD2 second pass: stored geometries get the extra-data pair
// (name seam, extra object) from their property (canon unchecked, see
// MAPPING), finalize(0, 0), a created shader, and a renderer prepare
// when the pixel shader is missing. Leaves mirror this with effect 6,
// minus the no-sorter call; set-leaf/effect/prepare run per built leaf.
// Finally: leaf list fetched (unused), billboard set when present,
// bounds update, zero-time update, transform apply (runtime, scale).
pub struct TreeSide {
    pub geom_present: Vec<bool>,
    pub prop_present: Vec<bool>,
    pub no_vertex_shader: Vec<bool>,
    pub no_pixel_shader: Vec<bool>,
}
pub struct TreeBuildIn {
    pub model_present: bool,
    pub runtime_present: bool,
    pub radius: f32,
    pub height: f32,
    pub scale: f32,
    pub height_factor: f64,
    pub is_lod2: bool,
    pub collision_present: bool,
    pub branches: Option<TreeSide>,
    pub leaves: Option<TreeSide>,
    pub alpha_present: bool,
    pub billboard_present: bool,
}
pub struct TreeBuildOut {
    pub tree_created: bool,
    pub shape_kind: &'static str, // "none" | "collision" | "scaled"
    pub scaled_args: Option<(f32, f32)>,
    pub branches_built: Vec<bool>,
    pub leaves_built: Vec<bool>,
    pub second_pass_ran: bool,
    pub ub_missing_prop: bool,
    pub log: Vec<&'static str>,
}
pub fn build_tree(input: &TreeBuildIn) -> TreeBuildOut {
    let mut out = TreeBuildOut {
        tree_created: false,
        shape_kind: "none",
        scaled_args: None,
        branches_built: Vec::new(),
        leaves_built: Vec::new(),
        second_pass_ran: false,
        ub_missing_prop: false,
        log: vec!["scope30"],
    };
    if !input.model_present {
        return out;
    }
    if input.radius > 64.0 {
        if input.scale == 1.0 {
            out.shape_kind = "collision";
            out.log.push("shape_collision");
        } else {
            out.shape_kind = "scaled";
            out.scaled_args = Some((
                input.scale * input.radius,
                ((input.scale * input.height) as f64 * input.height_factor) as f32,
            ));
            out.log.push("shape_scaled");
        }
    }
    out.tree_created = true;
    out.log.push("create_tree");
    let count = |side: &TreeSide| if input.runtime_present { side.geom_present.len() } else { 0 };
    if let Some(br) = &input.branches {
        let n = count(br);
        out.log.push("effect4");
        out.log.push("get_branches");
        let mut stored: Vec<bool> = vec![false; n];
        for i in 0..n {
            if !br.geom_present[i] {
                out.branches_built.push(false);
                continue;
            }
            out.log.push("branch_geom");
            if input.alpha_present {
                out.log.push("alpha_no_sorter0");
            }
            if br.prop_present[i] {
                out.log.push("branch_prop");
                if br.no_vertex_shader[i] {
                    out.log.push("create_vertex_shader");
                }
            }
            if input.is_lod2 {
                out.log.push("set_effect");
            }
            stored[i] = true;
            out.branches_built.push(true);
        }
        if !input.is_lod2 {
            out.second_pass_ran = true;
            for i in 0..n {
                if !stored[i] {
                    continue;
                }
                if !br.prop_present[i] {
                    out.ub_missing_prop = true;
                    out.log.push("ub_prop_deref");
                    continue;
                }
                out.log.push("branch_extra");
                out.log.push("finalize");
                out.log.push("create_shader");
                if br.no_pixel_shader[i] {
                    out.log.push("renderer_prepare");
                }
            }
        }
    }
    if let Some(lf) = &input.leaves {
        let n = count(lf);
        out.log.push("effect6");
        for i in 0..n {
            if !lf.geom_present[i] {
                out.leaves_built.push(false);
                continue;
            }
            out.log.push("leaf_geom");
            if input.alpha_present {
                out.log.push("alpha_attach");
            }
            if lf.prop_present[i] {
                out.log.push("leaf_prop");
            }
            out.log.push("set_leaf_effect_prepare");
            out.leaves_built.push(true);
        }
    }
    out.log.push("get_leaves");
    if input.billboard_present {
        out.log.push("set_billboard");
    }
    out.log.push("bounds_update");
    out.log.push("update_zero");
    out.log.push("apply_transform");
    out
}
