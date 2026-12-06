//! Face/body texture builder. Address (evidence): 0x005619e0.

pub struct FaceInput {
    pub is_player_npc: bool,
    pub has_npc: bool,
    pub gender: i32,          // gender seam result (0 when no npc)
    pub geometry_ok: bool,    // geometry path lookup seam
    pub geometry_loads: bool, // source load seam result (source non-null after load)
    pub texture_gate: bool,   // global texture-enabled flag
    pub texture_key_found: bool, // cached texture path lookup seam
    pub models: Vec<Option<u32>>, // model entries by gender index (model id seam)
    pub face_model_created: bool,
    pub texture_after_build: bool, // texture non-null after face build seam
    pub cache_probe_hit: bool, // build-branch cache probe seam
}

#[derive(Default, PartialEq, Debug)]
pub struct FaceEffects {
    pub source_cleared: bool,
    pub default_texture_set: bool,
    pub texture_loaded_from_cache_path: bool,
    pub cache_lookup_done: bool,
    pub saved_texture_path: bool,
    pub texture_finalised: bool,
    pub model_path_gender: Option<i32>,
}

pub fn build_face_texture(
    inp: &FaceInput,
    part: i32,
    force: bool,
    source: &mut Option<u32>,
    texture: &mut Option<u32>,
    fx: &mut FaceEffects,
) -> bool {
    let _ = part;
    *source = None;
    fx.source_cleared = true;
    if !force && !inp.is_player_npc {
        *texture = Some(0); // default form seam
        fx.default_texture_set = true;
    }
    if !inp.geometry_ok {
        return false;
    }
    *source = if inp.geometry_loads { Some(1) } else { None };
    if source.is_none() {
        return false;
    }
    if !inp.texture_gate {
        return true;
    }
    // texture key seam computed here in canon
    if inp.texture_key_found && !force {
        *texture = Some(2); // texture load from cached path seam
        fx.texture_loaded_from_cache_path = true;
    }
    if texture.is_none() || force {
        if !force && !inp.is_player_npc {
            fx.cache_lookup_done = true; // formatted cache lookup seam
        }
        let model_info = inp.models.get(inp.gender as usize).copied().flatten();
        fx.model_path_gender = Some(inp.gender);
        if model_info.is_none() {
            return false;
        }
        if !force && !inp.is_player_npc {
            // cache probe seam: may fill texture
            if inp.cache_probe_hit {
                *texture = Some(3);
                return true;
            }
        }
        // model path = base prefix + model file (260-byte buffers in canon)
        if !inp.face_model_created {
            return false;
        }
        // coordinates build seam: npc branch vs fallback branch (both seams, no observable diff here)
        let _ = inp.has_npc;
        if force {
            fx.saved_texture_path = true;
        }
        *texture = if inp.texture_after_build { Some(4) } else { None };
        if texture.is_none() {
            return false;
        }
        fx.texture_finalised = true; // fixed-string set + finalise seams
    }
    true
}
