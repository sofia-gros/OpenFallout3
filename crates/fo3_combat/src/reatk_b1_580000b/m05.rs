//! Model loading and texture building (addresses in MAPPING.md).
//! Callees, loaders and globals are seams; nothing is invented.

// ---------- 005969d0 ----------
/// Child geometry seam: name, skin presence, and the mesh key read
/// through the child's mesh data.
pub struct ChildGeom {
    pub name: String,
    pub has_skin: bool,
    pub mesh_key: u16,
}
/// Loaded-node seam: the child list (None entries are null children).
pub struct LoadedNode {
    pub children: Vec<Option<ChildGeom>>,
}
/// Geometry-file seam for the stream path: load result, the geometry's
/// own key and total, and its point table.
pub struct GeomData {
    pub load_ok: bool,
    pub key: u16,
    pub total: u32,
    pub points: Vec<[f32; 3]>,
}
/// All inputs of the model load in one bundle.
pub struct LoadInput {
    pub has_input: bool,
    pub path: Option<String>,
    pub stream_path: Option<String>,
    pub mode: i32,
    pub skip: bool,
    pub loaded: Option<LoadedNode>,
    pub mode_names: Vec<String>,
    pub geometry: Option<GeomData>,
}
/// Persistent model state created by the load.
#[derive(Default)]
pub struct ModelState {
    pub main_mesh_key: Option<u16>,
    pub secondary_kind: Option<&'static str>,
    pub extra_count: u32,
    pub extra_points: Vec<[f32; 3]>,
    pub flags: u32,
}
/// Owner seam: whether the state already exists.
#[derive(Default)]
pub struct ModelOwner {
    pub state: Option<ModelState>,
}
/// 005969d0: load a model mesh and optionally a geometry stream into
/// the owner state. The thread-local tag scope (0x38) is logged at
/// entry and restored at exit. Child selection follows the body's
/// switch exactly: mode 0 with a single child falls through to the
/// default case and selects the first child unconditionally; modes 0
/// (multi-child) and 1 select the first child whose name differs from
/// the mode's table entry; other modes select the first child.
pub fn load_model(owner: &mut ModelOwner, input: &LoadInput, log: &mut Vec<String>) -> bool {
    if owner.state.is_some() || !input.has_input {
        return true;
    }
    log.push("tls_set(56)".to_string());
    let result = load_model_inner(owner, input, log);
    log.push("tls_restore".to_string());
    result
}
fn load_model_inner(owner: &mut ModelOwner, input: &LoadInput, log: &mut Vec<String>) -> bool {
    owner.state = Some(ModelState::default());
    log.push("create_state".to_string());
    log.push("init_state".to_string());
    if let Some(path) = &input.path {
        // The loader receives the path advanced by 7 characters (a
        // shorter path is canon-side undefined behaviour; the draft
        // saturates at the string end).
        let short: String = path.chars().skip(7).collect();
        log.push(format!("load({})", short));
        match &input.loaded {
            None => {
                log.push(format!("load_error({})", path));
                return false;
            }
            Some(loaded) => {
                log.push("clone(257)".to_string());
                log.push("assign_clone".to_string());
                let count = loaded.children.len();
                let mut picked: Option<&ChildGeom> = None;
                for (i, child) in loaded.children.iter().enumerate() {
                    if let Some(child) = child {
                        let take = match input.mode {
                            0 => {
                                if count != 1 {
                                    name_differs(child, input, 0)
                                } else {
                                    // case 0 with count == 1 falls
                                    // through into the default case.
                                    true
                                }
                            }
                            1 => name_differs(child, input, 1),
                            _ => true,
                        };
                        if take {
                            picked = Some(child);
                            log.push(format!("pick_child({})", i));
                        }
                    }
                    if picked.is_some() {
                        break;
                    }
                }
                if let Some(child) = picked {
                    let state = owner.state.as_mut().unwrap();
                    state.main_mesh_key = Some(child.mesh_key);
                    if !input.skip {
                        log.push("flag5".to_string());
                    }
                    log.push("setup_a".to_string());
                    log.push("setup_b".to_string());
                    if child.has_skin {
                        log.push("skin_link".to_string());
                    }
                    state.flags |= 2;
                    log.push("set_flags(2)".to_string());
                }
                log.push("detach_loaded".to_string());
                log.push("update_loaded".to_string());
            }
        }
    }
    if input.stream_path.is_some() {
        if let Some(geom) = &input.geometry {
            log.push("create_geometry".to_string());
            let main_key = owner.state.as_ref().unwrap().main_mesh_key;
            // Matching dereferences the main geometry in the canon; a
            // missing main is canon-side undefined behaviour — the
            // draft treats it as no match.
            let valid = geom.load_ok && main_key == Some(geom.key);
            if valid {
                if input.mode != -1 {
                    owner.state.as_mut().unwrap().secondary_kind = Some("hair");
                    log.push("secondary_hair".to_string());
                } else {
                    owner.state.as_mut().unwrap().secondary_kind = Some("morph");
                    log.push("secondary_morph".to_string());
                    let count = main_key.unwrap_or(0) as u32;
                    if geom.total > count {
                        let extra = geom.total - count;
                        let state = owner.state.as_mut().unwrap();
                        state.extra_count = extra;
                        for i in 0..extra {
                            let idx = (geom.key as u32 + i) as usize;
                            // Out-of-range points are canon-side undefined
                            // behaviour; the draft reads them as zero.
                            let p = geom.points.get(idx).copied().unwrap_or([0.0; 3]);
                            state.extra_points.push(p);
                        }
                        log.push(format!("extra_points({})", extra));
                    }
                }
            }
            log.push("release_geometry".to_string());
            log.push("delete_geometry".to_string());
        }
    }
    let has_main = owner.state.as_ref().map(|s| s.main_mesh_key.is_some()).unwrap_or(false);
    if has_main {
        log.push("finalize_mesh(0)".to_string());
    }
    true
}
fn name_differs(child: &ChildGeom, input: &LoadInput, mode: usize) -> bool {
    match input.mode_names.get(mode) {
        Some(want) => !child.name.eq_ignore_ascii_case(want),
        None => false,
    }
}

// ---------- 00595130 ----------
/// One data record: dimensions, stride, coefficient and 3 channels.
#[derive(Clone)]
pub struct TexRecord {
    pub width: u32,
    pub height: u32,
    pub stride: u32,
    pub coefficient: f32,
    pub channels: [Vec<i8>; 3],
}
/// Model/resource state for the texture build.
pub struct TexBuild {
    pub has_resource: bool,
    pub has_data: bool,
    pub filename_nonempty: bool,
    pub load_succeeds: bool,
    pub records: [Vec<TexRecord>; 2],
}
/// Context seam: two matrices as rows of floats (row i's first element
/// is the weight source for record i, as in the body).
pub struct TexContext {
    pub matrices: [Vec<Vec<f32>>; 2],
}
/// Build result: success flag and the produced pixels (None keeps the
/// default texture the body installs first).
pub struct TexOut {
    pub ok: bool,
    pub pixels: Option<Vec<[f32; 4]>>,
}
/// 00595130: accumulate the weighted record channels into an image.
/// `context` falls back to the context-factory seam `context_fallback`;
/// `scale256` is the global scale seam; `lo` / `format` are the
/// transform's global seams (hi 255.0 and half 0.5 are literals).
#[allow(clippy::too_many_arguments)]
pub fn build_texture(build: &mut TexBuild, context: Option<&TexContext>, context_fallback: Option<&TexContext>, limit: u32, scale256: f64, lo: f32, format: i32, log: &mut Vec<String>) -> TexOut {
    log.push("default_texture".to_string());
    let fail = TexOut { ok: false, pixels: None };
    if !build.has_resource {
        return fail;
    }
    let context = match context.or(context_fallback) {
        Some(c) => c,
        None => return fail,
    };
    log.push("lock".to_string());
    if !build.has_data {
        // The ensure-loaded callee seam: false means the body tries to
        // load the data itself from the filename.
        if !build.filename_nonempty {
            log.push("unlock".to_string());
            return fail;
        }
        log.push("load_data".to_string());
        if build.load_succeeds {
            build.has_data = true;
        }
        if !build.has_data {
            log.push("unlock".to_string());
            return fail;
        }
    }
    if build.records[0].is_empty() {
        log.push("unlock".to_string());
        return fail;
    }
    let width = build.records[0][0].width;
    let height = build.records[0][0].height;
    if width == 0 || height == 0 {
        log.push("unlock".to_string());
        return fail;
    }
    for i in 0..2 {
        if context.matrices[i].len() < build.records[i].len() {
            log.push("unlock".to_string());
            return fail;
        }
    }
    let n = (width * height) as usize;
    log.push(format!("create_image({},{})", width, height));
    let mut pixels = vec![[0.0f32; 4]; n];
    let mut accum = vec![0i32; n * 3];
    let total = build.records[0].len();
    let count = if limit != 0 { (limit as usize).min(total) } else { total };
    for i in 0..count {
        let rec = &build.records[0][i];
        if rec.width != width {
            log.push("assert(1063)".to_string());
        }
        if rec.height != height {
            log.push("assert(1064)".to_string());
        }
        let weight = (context.matrices[0][i][0] as f64 * scale256) as i32;
        if weight != 0 {
            let stride = (rec.width + rec.stride) as usize;
            for (c, channel) in rec.channels.iter().enumerate() {
                let factor = ((rec.coefficient as f64 * scale256) as i32) * weight;
                let mut src = 0usize;
                for y in 0..height as usize {
                    let row = y * width as usize;
                    for x in 0..width as usize {
                        // Out-of-range reads are canon-side undefined
                        // behaviour; the draft reads them as zero.
                        let v = channel.get(src + x).copied().unwrap_or(0) as i32;
                        accum[(row + x) * 3 + c] += v * factor;
                    }
                    src += stride;
                }
            }
        }
    }
    let scale = 1.0f64 / 65536.0;
    for c in 0..3 {
        for y in 0..height as usize {
            for x in 0..width as usize {
                let idx = x + y * width as usize;
                pixels[idx][c] = (accum[idx * 3 + c] as f64 * scale) as f32;
            }
        }
    }
    log.push("free_accum".to_string());
    log.push(format!("transform({},{},{},{})", lo, 255.0f32, 0.5f32, format));
    log.push("unlock".to_string());
    TexOut { ok: true, pixels: Some(pixels) }
}
