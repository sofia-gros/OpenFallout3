//! Rows 0x006b0ef0, 0x006b10d0, 0x006b1c50, 0x006b3170.
//! Unidentified callees and globals are received as seams.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RefNodeB {
    pub form_id: u32,
    pub value: u8,
    pub resolved: Option<i32>,
    pub mapped: Option<u8>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RefreshState {
    pub mode: i32,
    pub sound_active: bool,
    pub light_fade: f32,
    pub light: Option<i32>,
    pub has_3d: bool,
    pub refs: Vec<RefNodeB>,
}

/// 0x006b0ef0: base update with (a, b), sub refresh, register the
/// callback; when mode != 1 and a base sound exists, stop the current
/// sound (when active) and create the new one. Preserve the old
/// light's fade, drop the light, and recreate it from the base light
/// form when a 3D node and a light form exist (init + fade). Version
/// >= 0x71: for each reference node, resolve a nonzero form id and
/// remap the index value through the mapper when present.
#[allow(clippy::too_many_arguments)]
pub fn refresh_object(
    state: &mut RefreshState,
    a: i32,
    b: i32,
    sound_id: Option<u32>,
    light_form: Option<u32>,
    version: u32,
    mapper_present: bool,
    mut event: impl FnMut(String),
) {
    event(format!("base_update:{a}:{b}"));
    event("refresh_sub".to_string());
    event("register_callback".to_string());
    if state.mode != 1 {
        if let Some(id) = sound_id {
            if state.sound_active {
                event("sound_stop".to_string());
            }
            event(format!("sound_create:{id}"));
            state.sound_active = true;
        }
    }
    let fade = state.light_fade;
    state.light = None;
    if state.has_3d {
        if let Some(form) = light_form {
            state.light = Some(0);
            event(format!("light_create:{form}"));
            event("light_init".to_string());
            event(format!("light_fade:{fade}"));
        }
    }
    if version >= 0x71 {
        for node in &mut state.refs {
            if node.form_id != 0 {
                if let Some(resolved) = node.resolved {
                    node.form_id = resolved as u32;
                }
            }
            if mapper_present {
                if let Some(mapped) = node.mapped {
                    node.value = mapped;
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AssignInfo {
    pub node_present: bool,
    pub owner_scene: bool,
    pub cast_word: Option<u32>,
    pub owner_holder_word: Option<u32>,
    pub self_holder_bits: Option<u32>,
    pub default_id: u32,
    pub target_inner: Option<u32>,
}

/// 0x006b10d0: base call with (a, b); when a node is obtained, pick
/// the high word: through the owner scene cast word, else the owner
/// scene holder word, else the global default; without an owner
/// scene, through this object's scene holder bits, else a wrapping
/// global counter (incremented, 0 replaced by 10). Write the node
/// field, compose (hi << 16) | ((b & 0xff80) | 7), store it into the
/// target inner bits when present and notify the target. Finally,
/// when the owner scene object is not the player, add the value seam
/// to the global counter.
#[allow(clippy::too_many_arguments)]
pub fn assign_sound_id(
    a: i32,
    b: i32,
    b_bits: i32,
    info: &AssignInfo,
    owner_scene_id: i32,
    player_id: i32,
    float_counter: &mut f32,
    value_seam: f32,
    id_counter: &mut u32,
    mut event: impl FnMut(String),
) -> Option<u32> {
    event(format!("base:{a}:{b}"));
    let mut result: Option<u32> = None;
    if info.node_present {
        let hi: u32;
        if info.owner_scene {
            if let Some(word) = info.cast_word {
                hi = word >> 16;
            } else if let Some(word) = info.owner_holder_word {
                hi = word >> 16;
            } else {
                hi = info.default_id;
            }
        } else if let Some(bits) = info.self_holder_bits {
            hi = bits >> 16;
        } else {
            *id_counter = (*id_counter + 1) & 65535;
            if *id_counter == 0 {
                *id_counter = 10;
            }
            hi = *id_counter;
        }
        event("set_node".to_string());
        let composed = (hi << 16) | ((b_bits as u32 & 0xff80) | 7);
        if info.target_inner.is_some() {
            event(format!("write_bits:{composed}"));
            event("target_notify".to_string());
        }
        result = Some(composed);
    }
    if owner_scene_id != player_id {
        *float_counter += value_seam;
    }
    result
}

/// 0x006b1c50: when the form flag12 and the global block flag both
/// hold, return an empty list at once. Effect A is built unless flag2
/// or the global allow flag holds; a ready A is registered and starts
/// the list, an unready A is deleted. Effect B is built unless flag1;
/// a ready B is registered and appended (returning at once when the
/// list already exists) or starts the list; an unready B is deleted.
#[allow(clippy::too_many_arguments)]
pub fn build_effect_list(
    flag12: bool,
    global_block: bool,
    flag2: bool,
    global_allow: bool,
    flag1: bool,
    ready_a: bool,
    ready_b: bool,
    mut event: impl FnMut(String),
) -> Vec<i32> {
    let mut list: Vec<i32> = Vec::new();
    if flag12 && global_block {
        return list;
    }
    if !flag2 && !global_allow {
        event("create_a".to_string());
        if ready_a {
            event("register_a".to_string());
            list = vec![1];
        } else {
            event("delete_a".to_string());
        }
    }
    if !flag1 {
        event("create_b".to_string());
        if ready_b {
            event("register_b".to_string());
            if !list.is_empty() {
                event("append_b".to_string());
                list.push(2);
                return list;
            }
            list = vec![2];
        } else {
            event("delete_b".to_string());
        }
    }
    list
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SecondInfo {
    pub v100: bool,
    pub casted: Option<Option<f32>>,
}

/// 0x006b3170: save the base part; resolve extra data from the
/// retained object and write its size as 2 bytes. When the truncated
/// size is nonzero, write the extra data with a value that defaults
/// to -1.0 and becomes the casted target's field when the second
/// argument chain (present, v100 true, first present, cast succeeds,
/// field source present) fully applies.
pub fn save_extra(
    retained: Option<i32>,
    lookup: impl Fn(i32) -> Option<i32>,
    size_of: impl Fn(i32) -> u32,
    first_present: bool,
    second: Option<SecondInfo>,
    mut event: impl FnMut(String),
) {
    event("save_base".to_string());
    let extra = match retained {
        Some(object) => lookup(object),
        None => None,
    };
    let size = match extra {
        Some(handle) => size_of(handle),
        None => 0,
    };
    event(format!("write_size:{}", size as u16));
    if (size as u16) != 0 {
        let mut val = -1.0f32;
        if let Some(second) = second {
            if second.v100 && first_present {
                if let Some(Some(field)) = second.casted {
                    val = field;
                }
            }
        }
        let handle = extra.unwrap_or(0);
        event(format!("write_extra:{handle}:{val}"));
    }
}
