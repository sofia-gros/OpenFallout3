//! g1h: 00559110 (eye swap), 00558640 (head attach), 0055ac50 (head packet).
use crate::common::*;

#[derive(Default, Clone)]
pub struct EyeSwapIn {
    pub face_node: bool,
    pub children: Vec<(String, bool)>,
    pub swap_texture: Option<String>,
    pub texture_loaded: bool,
    pub states: (bool, bool),
    pub shade_kinds: (Option<i32>, Option<i32>),
    pub has_prop5: (bool, bool),
    pub by_name: (bool, bool),
}

#[derive(PartialEq, Debug)]
pub enum EyeOutcome {
    NoNode,
    NoPair,
    NoTexture,
    FastPath,
    NewProperty,
}

pub fn eye_swap(inp: &EyeSwapIn) -> (Trace, EyeOutcome) {
    let mut t = Vec::new();
    if !inp.face_node {
        return (t, EyeOutcome::NoNode);
    }
    let mut left = false;
    let mut right = false;
    // Canon assigns the IsGeometry() result on EVERY name match, so a later
    // same-named non-geometry child clears the eye pointer (last match wins).
    for (name, is_geo) in &inp.children {
        if name == "FaceGenEyeLeft" {
            left = *is_geo;
        }
        if name == "FaceGenEyeRight" {
            right = *is_geo;
        }
    }
    if left && right {
        let path = match &inp.swap_texture {
            Some(tex) => format!("Data\\Textures\\{}", tex),
            None => "Data\\Textures\\Characters\\Eyes\\EyeDefault.dds".to_string(),
        };
        ev(&mut t, format!("texture:{}", path));
        if inp.texture_loaded {
            let lighting = |k: Option<i32>| matches!(k, Some(v) if (7..=11).contains(&v));
            if inp.states.0 && inp.states.1 && lighting(inp.shade_kinds.0) && lighting(inp.shade_kinds.1) {
                ev(&mut t, "set-tex:both".into());
                return (t, EyeOutcome::FastPath);
            }
            ev(&mut t, "property:new".into());
            for (i, has) in [inp.has_prop5.0, inp.has_prop5.1].iter().enumerate() {
                if *has {
                    ev(&mut t, format!("property:remove5:{}", i));
                }
                ev(&mut t, format!("property:attach:{}", i));
            }
            // Canon does NOT return here: it falls through to the
            // hide-by-name section below.
            if inp.by_name.0 {
                ev(&mut t, "hide:left".into());
            }
            if inp.by_name.1 {
                ev(&mut t, "hide:right".into());
            }
            return (t, EyeOutcome::NewProperty);
        }
        // texture missing: fall through to hide-by-name
        if inp.by_name.0 {
            ev(&mut t, "hide:left".into());
        }
        if inp.by_name.1 {
            ev(&mut t, "hide:right".into());
        }
        return (t, EyeOutcome::NoTexture);
    }
    if inp.by_name.0 {
        ev(&mut t, "hide:left".into());
    }
    if inp.by_name.1 {
        ev(&mut t, "hide:right".into());
    }
    (t, EyeOutcome::NoPair)
}

// ---------------- 00558640 ----------------

#[derive(Default, Clone)]
pub struct ModelIn {
    pub refcount: u32,
    pub children: Vec<ChildIn>,
}

#[derive(Default, Clone)]
pub struct ChildIn {
    pub is_geometry: bool,
    pub has_bone_data: bool,
    pub bone_target_ok: bool,
    pub bone_count: u32,
}

#[derive(Default, Clone)]
pub struct HeadAttachIn {
    pub gate: bool,
    pub input_present: bool,
    pub global_present: bool,
    pub owner_is_player: bool,
    pub player_gate_blocks: bool,
    pub source_root: bool,
    pub skeleton: bool,
    pub check_a: bool,
    pub check_b: bool,
    pub model_a: Option<ModelIn>,
    pub model_b: Option<ModelIn>,
    pub owner_scale: f32,
    pub has_controller_first: bool,
    pub has_controller_second: bool,
}

pub fn head_attach(inp: &HeadAttachIn) -> (Trace, bool) {
    let mut t = Vec::new();
    if !(inp.gate && inp.input_present && inp.global_present) {
        return (t, false);
    }
    if inp.owner_is_player && inp.player_gate_blocks {
        return (t, false);
    }
    if !(inp.source_root && inp.skeleton) {
        return (t, false);
    }
    let mut attached = false;
    if !inp.check_a && !inp.check_b {
        let mut first = false;
        let mut second = false;
        let mut cloned_controller = false;
        if let Some(m) = &inp.model_a {
            if m.refcount <= 1 {
                ev(&mut t, "use:first".into());
            } else {
                ev(&mut t, "clone:first".into());
            }
            let cloned = m.refcount > 1;
            for (i, ch) in m.children.iter().enumerate() {
                if ch.is_geometry && cloned {
                    ev(&mut t, format!("skin:rebind:first:{}", i));
                }
            }
            if cloned {
                ev(&mut t, "clone:controller".into());
                cloned_controller = true;
            }
            first = true;
        }
        if let Some(m) = &inp.model_b {
            if m.refcount <= 1 {
                ev(&mut t, "use:second".into());
            } else {
                ev(&mut t, "clone:second".into());
            }
            for (i, ch) in m.children.iter().enumerate() {
                if ch.is_geometry && ch.has_bone_data {
                    if ch.bone_target_ok {
                        ev(&mut t, format!("bones:copy:{}:{}", i, ch.bone_count));
                    } else {
                        ev(&mut t, "warn:bone-target".into());
                    }
                    ev(&mut t, format!("skin:partition:{}", i));
                }
            }
            if m.refcount > 1 {
                ev(&mut t, format!("controller:second:{}", if cloned_controller { "shared" } else { "own" }));
            }
            second = true;
        }
        if inp.model_a.is_none() && inp.model_b.is_none() {
            ev(&mut t, "generate:models".into());
            first = true;
            second = true;
        }
        if !first && !second {
            ev(&mut t, "warn:no-roots".into());
        }
        if first {
            if inp.has_controller_first && inp.owner_scale <= 0.0 {
                ev(&mut t, "controller:activate".into());
            }
            ev(&mut t, "attach:first".into());
            attached = true;
        }
        if second {
            ev(&mut t, format!("attach:second:flags:{}", !first));
            ev(&mut t, "attach:second".into());
            attached = true;
        }
        if inp.has_controller_first || (first == false && inp.has_controller_second) || inp.has_controller_second {
            if inp.has_controller_first || inp.has_controller_second {
                ev(&mut t, "controller:play".into());
            }
        }
    } else {
        ev(&mut t, "warn:check-failed".into());
    }
    ev(&mut t, "update:skeleton".into());
    (t, attached)
}

// ---------------- 0055ac50 ----------------

#[derive(Default, Clone)]
pub struct ChildScan {
    pub has_node: bool,
    pub key_name: Option<String>,
    pub attach_ok: bool,
}

#[derive(Default)]
pub struct HeadPacketIn {
    pub object_present: bool,
    pub global_present: bool,
    pub node_found: bool,
    pub current_present: bool,
    pub current_ready: bool,
    pub children: Vec<ChildScan>,
    pub pattern: String,
    pub references_present: bool,
    pub packet_flags: u32,
    pub ref_flags_present: bool,
    pub ref_flags_empty: bool,
    pub ref_flags_value: u32,
    pub global_flag: bool,
}

pub fn head_packet(inp: &HeadPacketIn) -> (Trace, bool) {
    let mut t = Vec::new();
    if !inp.object_present || !inp.global_present {
        return (t, false);
    }
    if !inp.node_found || !inp.current_present {
        return (t, false);
    }
    let mut ready = inp.current_ready;
    if !ready {
        for ch in &inp.children {
            if !ch.has_node {
                continue;
            }
            if let Some(name) = &ch.key_name {
                if name.len() >= 4
                    && name[..4].eq_ignore_ascii_case(&inp.pattern[..inp.pattern.len().min(4)])
                {
                    if ch.attach_ok {
                        ev(&mut t, "attach:ready".into());
                        ready = true;
                        break;
                    }
                }
            }
        }
    }
    if inp.references_present {
        let mut flags = inp.packet_flags;
        if flags == 0 && inp.ref_flags_present && !inp.ref_flags_empty {
            flags = inp.ref_flags_value;
        }
        ev(&mut t, format!("packet:flags:{}", flags));
        for k in 0..8 {
            ev(&mut t, format!("packet:add:{}", k));
            if inp.global_flag {
                ev(&mut t, format!("packet:node:{}", k));
            }
        }
        ev(&mut t, format!("packet:enabled:{}", inp.global_flag));
        ev(&mut t, "packet:apply:prev".into());
        ev(&mut t, "packet:apply:current".into());
    }
    (t, ready)
}
