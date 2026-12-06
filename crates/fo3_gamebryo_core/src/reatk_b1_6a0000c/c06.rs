//! Rows 0x006b33c0, 0x006b4260, 0x006b5600, 0x006b6e50.
//! Unidentified callees and globals are received as seams.

/// 0x006b33c0: load the base part; bind the stored value; resolve the
/// name handle from the name path (0 when there is no path); read the
/// current value; when the handle is nonzero, notify the loaded value
/// (when present) and apply the name; finally adjust with
/// (field - old, read result).
pub fn load_target_b(
    value2c: i32,
    name_path: Option<i32>,
    lookup: impl Fn(i32) -> i32,
    read_result: &mut impl FnMut() -> i32,
    value_present: bool,
    field: &mut i32,
    mut apply: impl FnMut(&mut i32),
    mut event: impl FnMut(String),
) {
    event("load_base".to_string());
    event(format!("bind:{value2c}"));
    let name = match name_path {
        Some(path) => lookup(path),
        None => 0,
    };
    let result = read_result();
    let old = *field;
    if name != 0 {
        if value_present {
            event("value_notify".to_string());
        }
        event(format!("apply_name:{name}"));
        apply(field);
    }
    event(format!("adjust:{}:{result}", *field - old));
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OtherInfo {
    pub b4: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeldInfo {
    pub id: i32,
    pub flag_b4: bool,
    pub other: Option<OtherInfo>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PickState {
    pub b5: bool,
    pub b11: bool,
    pub b7: bool,
    pub has_3d: bool,
    pub mid_value: i32,
    pub held: Option<HeldInfo>,
}

/// 0x006b4260: when flag b5 or b11 is set, return none at once. When
/// a 3D node exists, return none. Otherwise look up the held object
/// by the mid value; when found: set the global flag when its b4 flag
/// holds, register it, copy the viewpoint point, store the current
/// time, initialize it, apply the secondary object when it exists and
/// its b4 holds and b7 is clear, set the owner, notify, and store
/// the absolute scale. Returns the held id or none.
pub fn pick_held(state: PickState, scale: f32, mut event: impl FnMut(String)) -> Option<i32> {
    if state.b5 || state.b11 {
        return None;
    }
    if !state.has_3d {
        if let Some(held) = state.held {
            if held.flag_b4 {
                event("set_flag1".to_string());
            }
            event("register_held".to_string());
            event("copy_point".to_string());
            event("set_time".to_string());
            event("init_held".to_string());
            if let Some(other) = held.other {
                if other.b4 && !state.b7 {
                    event("apply_other".to_string());
                }
            }
            event("set_owner".to_string());
            event("notify".to_string());
            event(format!("set_scale:{}", scale.abs()));
            return Some(held.id);
        }
    }
    None
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShaderTarget {
    pub is_player: bool,
    pub scene_true: Option<i32>,
    pub scene_false: Option<i32>,
    pub scene3d: Option<i32>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ShaderState {
    pub target: Option<ShaderTarget>,
    pub shader: Option<u32>,
    pub node: Option<i32>,
    pub property: Option<i32>,
    pub properties: Vec<i32>,
}

/// 0x006b5600: when target and shader exist and the shader id is one
/// of the two sound ids, play the sound at the target. When a node
/// exists, apply the shader to the player's two scenes (when the
/// target is the player) or to the target's scene. When a property
/// exists, apply every collected property in order. Clear the
/// property list unconditionally, reset the property, and drop the
/// property, node and target (the shader is kept).
pub fn apply_shader_hit(state: &mut ShaderState, mut event: impl FnMut(String)) {
    if let (Some(_), Some(shader)) = (state.target, state.shader) {
        if shader == 0x852fe || shader == 0x84a51 {
            event("sound".to_string());
        }
    }
    if let Some(node) = state.node {
        if let Some(target) = &state.target {
            if target.is_player {
                if let Some(scene) = target.scene_true {
                    event(format!("apply_shader:{scene}:{node}"));
                }
                if let Some(scene) = target.scene_false {
                    event(format!("apply_shader:{scene}:{node}"));
                }
            } else if let Some(scene) = target.scene3d {
                event(format!("apply_shader:{scene}:{node}"));
            }
        }
    }
    if let Some(property) = state.property {
        for value in &state.properties {
            event(format!("add_prop:{property}:{value}"));
        }
    }
    state.properties.clear();
    event("clear_props".to_string());
    if state.property.is_some() {
        event("prop_reset".to_string());
    }
    state.property = None;
    state.node = None;
    state.target = None;
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScanItem {
    pub uses_value: bool,
    pub value_type: i32,
    pub has_flag: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScanEntry {
    pub empty: bool,
    pub entry: Option<ScanItem>,
}

/// 0x006b6e50: walk the list; an empty node stops the walk, and a
/// found result stops it too. An entry sets the result when its form
/// uses a value, its value type is 0x10, and the flag check holds.
pub fn scan_flag(entries: &[ScanEntry]) -> bool {
    let mut result = false;
    for node in entries {
        if node.empty {
            break;
        }
        if result {
            break;
        }
        if let Some(entry) = &node.entry {
            if entry.uses_value && entry.value_type == 0x10 && entry.has_flag {
                result = true;
            }
        }
    }
    result
}
