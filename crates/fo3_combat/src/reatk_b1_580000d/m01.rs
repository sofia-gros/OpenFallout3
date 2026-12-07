//! Water-geometry build, leaf LOD build and eye attachment drafts
//! (addresses in MAPPING.md). Unidentified globals/callees are seam parameters.

// ---------- 0059e5a0 ----------
// Canon: a scoped state object is constructed first (its ctor/dtor run on
// every path). Only when the controller exists, the mode field is not 2 and
// the holder exists does the body run:
//   save basis; set basis dir=(0,0,0), up=(0,-1,0); controller time := 0.0;
//   holder yields a source (slot 0); source consistency := 0x4000, byte at
//   +0x38 := 0x11, byte at +0x39 := 1; geometry created from the source and
//   stored; alpha property (seam factory) attached only when non-null; a
//   fresh property is attached, given the extra-data pair (name seam, owner
//   field +0x34), slot100(0, global seam), slot0e4(0), then flags 0x2000 and
//   0x400000 via the flag setter (zeroes +0x38 when the bit was unset, then
//   ORs); finalize(geom, 0, 0); when shader info exists and field +0x68 is
//   in 1..=5, renderer prepares (geom, 0, 0, field +0x6c) and flushes; the
//   saved basis is restored. The state dtor runs last on all paths.
pub struct WaterGeomIn {
    pub has_controller: bool,
    pub mode: i32,
    pub has_holder: bool,
    pub alpha_present: bool,
    pub prop_flags_initial: u32,
    pub shader_info: Option<(i32, i32)>, // (field68, field6c)
}
pub struct WaterGeomOut {
    pub geom_created: bool,
    pub src_bytes: (u8, u8),
    pub prop_flags: u32,
    pub prop_field38_zeroings: u32,
    pub renderer_arg: Option<i32>,
    pub log: Vec<&'static str>,
}
pub fn build_water_geom(input: &WaterGeomIn) -> WaterGeomOut {
    let mut log = vec!["state_ctor"];
    let mut out = WaterGeomOut {
        geom_created: false,
        src_bytes: (0, 0),
        prop_flags: input.prop_flags_initial,
        prop_field38_zeroings: 0,
        renderer_arg: None,
        log: Vec::new(),
    };
    if input.has_controller && input.mode != 2 && input.has_holder {
        log.push("save_basis");
        log.push("set_basis_dir_up");
        log.push("controller_time0");
        log.push("holder_source0");
        log.push("src_consistency_4000");
        out.src_bytes = (0x11, 1);
        out.geom_created = true;
        log.push("create_geom");
        if input.alpha_present {
            log.push("attach_alpha");
        }
        log.push("attach_prop");
        log.push("prop_extra");
        log.push("prop_slot100");
        log.push("prop_slot0e4");
        for bit in [0x2000u32, 0x400000] {
            if out.prop_flags & bit == 0 {
                out.prop_field38_zeroings += 1;
            }
            out.prop_flags |= bit;
            log.push("prop_set_flag");
        }
        log.push("finalize_geom");
        if let Some((field68, field6c)) = input.shader_info {
            if (1..=5).contains(&field68) {
                out.renderer_arg = Some(field6c);
                log.push("renderer_prepare");
                log.push("renderer_flush");
            }
        }
        log.push("restore_basis");
    }
    log.push("state_dtor");
    out.log = log;
    out
}

// ---------- 0059ce80 ----------
// Canon: guard first (no runtime, no runtime data, or initialized == 2 ->
// return, nothing freed). Then the two old arrays are deleted. LOD count
// (runtime leaf count, 0 without runtime) <= 0 -> return. Texture names are
// loaded; count <= 0 -> return. mixed is set when any pair of names differs
// (string compare != 0), scanning first < other in order, never breaking.
// Fresh zeroed arrays are allocated. The shared leaf record takes self
// field +0x3c; then, when the runtime owner exists, owner fields +0x3c and
// +0x40; then, when the source exists, its two virtual float getters.
// Per LOD: the runtime fills the card record (bits 4, -1, -1, lod); a card
// count of 0 skips the LOD. Each card contributes 4 points all equal to the
// card position and 4 normals all equal to the card direction. Shade =
// ((word & 0xff00) >> 8) / 255.0, clamped to 0.99 when >= 1.0. UVs come from
// the card's 8 floats: mixed maps use (src[k*2], src[(3-k)*2+1]), otherwise
// (src[k*2], src[k*2+1]). The extra record is (card a-value, card b-byte *
// 4, slot, runtime data at [lod]) where slot = card slot-byte * 4 +
// (k+2) % 4, then += shade. Triangles per card: [p+3, p+1, p+2, p, p+1,
// p+3]. Shape data: vertices = cards*4, texture sets 1, binormal method 0,
// triangles = cards*2; extra record and level shader created, shader gets
// the shared texture seam, shape binds program 0, consistency := 0x4000,
// bytes := 0x11 / 1. After all LODs the runtime finish runs.
pub struct LeafCard {
    pub pos: [f32; 3],
    pub dir: [f32; 3],
    pub shade_word: u32,
    pub uv: [f32; 8],
    pub slot_byte: u8,
    pub a_value: f32,
    pub b_byte: u8,
}
pub struct LeafLodOut {
    pub points: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    pub extras: Vec<[f32; 4]>,
    pub triangles: Vec<u16>,
    pub consistency: u32,
    pub bytes: (u8, u8),
}
pub struct LeafBuildIn {
    pub runtime_present: bool,
    pub runtime_data_present: bool,
    pub initialized: i32,
    pub has_old_arrays: bool,
    pub map_names: Vec<String>,
    pub self_3c: f32,
    pub owner: Option<(f32, f32)>,
    pub source_floats: Option<(f32, f32)>,
    pub runtime_lod_values: Vec<f32>,
    pub lods: Vec<Vec<LeafCard>>,
}
pub struct LeafBuildOut {
    pub returned_early: &'static str,
    pub mixed: bool,
    pub shared: [f32; 5],
    pub lods: Vec<Option<LeafLodOut>>,
    pub log: Vec<&'static str>,
}
pub fn build_leaf_lods(input: &LeafBuildIn) -> LeafBuildOut {
    let mut log: Vec<&'static str> = Vec::new();
    let mut out = LeafBuildOut {
        returned_early: "",
        mixed: false,
        shared: [0.0; 5],
        lods: Vec::new(),
        log: Vec::new(),
    };
    if !input.runtime_present || !input.runtime_data_present || input.initialized == 2 {
        out.returned_early = "guard";
        out.log = log;
        return out;
    }
    if input.has_old_arrays {
        log.push("delete_old_arrays");
    }
    if input.lods.is_empty() {
        out.returned_early = "no_lods";
        out.log = log;
        return out;
    }
    if input.map_names.is_empty() {
        out.returned_early = "no_maps";
        out.log = log;
        return out;
    }
    for first in 0..input.map_names.len() {
        for other in (first + 1)..input.map_names.len() {
            if input.map_names[first] != input.map_names[other] {
                out.mixed = true;
            }
        }
    }
    log.push("alloc_arrays");
    out.shared[0] = input.self_3c;
    if let Some((a, b)) = input.owner {
        out.shared[1] = a;
        out.shared[2] = b;
        if let Some((c, d)) = input.source_floats {
            out.shared[3] = c;
            out.shared[4] = d;
        }
    }
    log.push("shared_filled");
    for (lod, cards) in input.lods.iter().enumerate() {
        log.push("fill_card_record");
        if cards.is_empty() {
            out.lods.push(None);
            continue;
        }
        let mut l = LeafLodOut {
            points: Vec::new(),
            normals: Vec::new(),
            uvs: Vec::new(),
            extras: Vec::new(),
            triangles: Vec::new(),
            consistency: 0x4000,
            bytes: (0x11, 1),
        };
        for card in cards {
            let fp = l.points.len() as u16;
            for _ in 0..4 {
                l.points.push(card.pos);
                l.normals.push(card.dir);
            }
            // Canon: shade = ((word & 0xff00) >> 8) / 255.0 — 255.0 は
            // double リテラルのため除算は double で行い float へ戻す。
            let mut shade = (((card.shade_word & 0xff00) >> 8) as f64 / 255.0) as f32;
            if shade >= 1.0 {
                shade = 0.99;
            }
            for k in 0..4usize {
                let uv = if out.mixed {
                    [card.uv[k * 2], card.uv[(3 - k) * 2 + 1]]
                } else {
                    [card.uv[k * 2], card.uv[k * 2 + 1]]
                };
                l.uvs.push(uv);
                let mut slot = (card.slot_byte as u32 * 4 + ((k + 2) % 4) as u32) as f32;
                slot += shade;
                l.extras.push([
                    card.a_value,
                    card.b_byte as f32 * 4.0,
                    slot,
                    input.runtime_lod_values[lod],
                ]);
            }
            l.triangles
                .extend_from_slice(&[fp + 3, fp + 1, fp + 2, fp, fp + 1, fp + 3]);
        }
        log.push("create_shape");
        out.lods.push(Some(l));
    }
    log.push("runtime_finish");
    out.log = log;
    out
}

// ---------- 00590860 ----------
// Canon: memory context 0x37 for the whole call; rotation is the Y rotation
// by -1.5707964 (sine/cosine seam helper). Each eye (left, then right) runs
// the same sequence when its model form exists:
//   name := "Meshes\" + model path; the sibling morph/triangle names are
//   derived by the name builders below (null path or no '.' -> null); the
//   cached loader (context 0x37; null key and null fallback -> null; cache
//   created on first use with both limits set from global seams; a cache
//   hit returns at once; otherwise, because create is true, a new model is
//   loaded and stored under the morph name, or cleared on load failure)
//   yields the model; the model morphs the face record into an eye object;
//   the eye is named FaceGenEyeLeft / FaceGenEyeRight; the texture path is
//   "Textures\" + eyes-form texture when the eyes form exists, else the
//   literal default eye texture path; the texture is loaded (false, false);
//   when it exists, property kind 3 is fetched and used as shader only
//   when its type is in 7..=11, receiving set-texture (0, 0, texture).
//   Attachment: with a skin instance, reset clears the skin, sets the
//   translate to the global origin seam and the rotate, and attaches to
//   the main node; without reset it attaches to the other node untouched.
//   Without a skin instance, rotate is set and it attaches to the main
//   node. Model/eye/texture handles are cleared after each eye.
pub fn derive_sibling_name(
    path: Option<&str>,
    index: i32,
    suffixes: &[&str],
    fmt_with_suffix: &dyn Fn(&str, &str) -> String,
    fmt_plain: &dyn Fn(&str) -> String,
) -> Option<String> {
    let path = path?;
    let dot = path.rfind('.')?;
    let base = &path[..dot];
    match index {
        0 | 1 => Some(fmt_with_suffix(base, suffixes[index as usize])),
        _ => Some(fmt_plain(base)),
    }
}

pub struct EyeIn {
    pub model_path: Option<String>,
    pub name_key_present: bool, // derived morph name non-null
    pub cache_hit: bool,
    pub load_ok: bool,
    pub morph_ok: bool,
    pub has_skin: bool,
    pub texture_present: bool,
    pub property_type: Option<i32>, // kind-3 property type; None = no property
}
pub struct EyeOut {
    pub attached: &'static str, // "none" | "node" | "other"
    pub name: &'static str,
    pub texture_path: Option<String>,
    pub texture_set: bool,
    pub skin_cleared: bool,
    pub rotate: Option<[[f32; 3]; 3]>,
    pub translate_set_to_origin: bool,
}
pub struct EyesIn {
    pub left: EyeIn, pub right: EyeIn, pub cache_exists_before: bool,
    pub has_eyes_form: bool, pub eyes_texture: String, pub reset: bool,
}
pub struct EyesOut { pub left: EyeOut, pub right: EyeOut, pub cache_created: bool, pub log: Vec<String> }
fn rotation_y(angle: f32) -> [[f32; 3]; 3] {
    let (sn, cs) = angle.sin_cos();
    [[cs, 0.0, -sn], [0.0, 1.0, 0.0], [sn, 0.0, cs]]
}
fn run_eye(eye: &EyeIn, is_left: bool, input: &EyesIn, cache_exists: &mut bool, log: &mut Vec<String>) -> EyeOut {
    let mut out = EyeOut {
        attached: "none",
        name: if is_left { "FaceGenEyeLeft" } else { "FaceGenEyeRight" },
        texture_path: None,
        texture_set: false,
        skin_cleared: false,
        rotate: None,
        translate_set_to_origin: false,
    };
    if eye.model_path.is_none() {
        return out;
    }
    log.push(format!("nif:Meshes\\{}", eye.model_path.as_ref().unwrap()));
    // Cached loader inlined trace (create = true, fallback = null).
    let model_present = if !eye.name_key_present {
        false // null key and null fallback -> null
    } else if eye.cache_hit {
        log.push("cache_hit".to_string());
        true
    } else {
        if !*cache_exists {
            *cache_exists = true;
            log.push("create_cache".to_string());
            log.push("set_limit_a".to_string());
            log.push("set_limit_b".to_string());
        }
        log.push("create_model".to_string());
        if eye.load_ok {
            log.push("store_model".to_string());
            true
        } else {
            log.push("load_fail_clear".to_string());
            false
        }
    };
    if !model_present || !eye.morph_ok {
        log.push("clear_handles".to_string());
        return out;
    }
    log.push(format!("set_name:{}", out.name));
    let tex_path = if input.has_eyes_form {
        format!("Textures\\{}", input.eyes_texture)
    } else {
        "Textures\\Characters\\Eyes\\EyeDefault.dds".to_string()
    };
    log.push(format!("load_texture:{tex_path}"));
    out.texture_path = Some(tex_path);
    if eye.texture_present {
        if let Some(t) = eye.property_type {
            if (7..=11).contains(&t) {
                out.texture_set = true;
                log.push("set_texture_0_0".to_string());
            }
        }
    }
    let rot = rotation_y(-1.5707964);
    if eye.has_skin {
        if input.reset {
            out.skin_cleared = true;
            out.translate_set_to_origin = true;
            out.rotate = Some(rot);
            out.attached = "node";
            log.push("attach_node_reset".to_string());
        } else {
            out.attached = "other";
            log.push("attach_other".to_string());
        }
    } else {
        out.rotate = Some(rot);
        out.attached = "node";
        log.push("attach_node".to_string());
    }
    log.push("clear_handles".to_string());
    out
}
pub fn attach_eyes(input: &EyesIn) -> EyesOut {
    let mut log = vec!["mem_context_37".to_string(), "rotation_y".to_string()];
    let mut cache_exists = input.cache_exists_before;
    let left = run_eye(&input.left, true, input, &mut cache_exists, &mut log);
    let right = run_eye(&input.right, false, input, &mut cache_exists, &mut log);
    EyesOut {
        left,
        right,
        cache_created: cache_exists && !input.cache_exists_before,
        log,
    }
}
